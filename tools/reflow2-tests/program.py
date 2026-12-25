"""reflow2 0.105.0's program as a client reaches it: over its input and output, and served over HTTP behind a stand-in
for the trusted gateway. Every design is in a folder of the script's own, under a machine named `box-a`, so no answer
holds a path, a user or a machine of the one it runs on.
"""

import http.client
import json
import os
import queue
import re
import shutil
import subprocess
import tempfile
import threading
from concurrent.futures import ThreadPoolExecutor

OPENING = {
    "protocolVersion": "2025-06-18",
    "capabilities": {},
    "clientInfo": {"name": "t", "version": "0"},
}
GATEWAY = "flo2.io"


class Folder:
    """A folder of its own for the program's files, and the settings it is started with."""

    def __enter__(self):
        self.path = tempfile.mkdtemp(prefix="reflow2-tests-")
        os.makedirs(f"{self.path}/run")
        self.settings = {
            "PATH": os.environ["PATH"],
            "HOME": self.path,
            "HOSTNAME": "box-a",
            "XDG_RUNTIME_DIR": f"{self.path}/run",
            "RUST_LOG": "error",
        }
        return self

    def __exit__(self, *_):
        shutil.rmtree(self.path, ignore_errors=True)


def call_of(tool, args, meta=None):
    params = {"name": tool, "arguments": args}
    if meta:
        params["_meta"] = meta
    return params


class Session:
    """A design held in memory, or in a folder, over the program's input and output."""

    def __init__(self, program, folder, *flags, kept_in=None):
        where = ["--graph-path", kept_in] if kept_in else ["--ephemeral"]
        self.process = subprocess.Popen(
            [program, *where, *flags],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            env=folder.settings,
            cwd=folder.path,
        )
        self.lines = queue.Queue()
        reader = threading.Thread(target=self._read, daemon=True)
        reader.start()
        self.asked = 0
        self.ask("initialize", OPENING)
        self._send({"jsonrpc": "2.0", "method": "notifications/initialized"})

    def _read(self):
        for line in self.process.stdout:
            self.lines.put(line)

    def _send(self, message):
        self.process.stdin.write((json.dumps(message) + "\n").encode())
        self.process.stdin.flush()

    def ask(self, method, params):
        self.asked += 1
        self._send({"jsonrpc": "2.0", "id": self.asked, "method": method, "params": params})
        while True:
            answer = json.loads(self.lines.get(timeout=60))
            if answer.get("id") == self.asked:
                return answer

    def call(self, tool, args, meta=None):
        return self.ask("tools/call", call_of(tool, args, meta))

    def stop(self):
        self.process.kill()
        self.process.wait()


class AtAddress:
    """A session at a design's address on a program that serves a folder of designs over HTTP."""

    def __init__(self, port, design):
        self.connection = http.client.HTTPConnection("127.0.0.1", port, timeout=120)
        self.path, self.session, self.asked = f"/g/{design}/", None, 0
        self.ask("initialize", OPENING)
        self._post({"jsonrpc": "2.0", "method": "notifications/initialized"})

    def _post(self, message):
        headers = {
            "Content-Type": "application/json",
            "Accept": "application/json, text/event-stream",
            "MCP-Protocol-Version": OPENING["protocolVersion"],
        }
        if self.session:
            headers["Mcp-Session-Id"] = self.session
        body = json.dumps(message).encode()
        self.connection.request("POST", self.path, body=body, headers=headers)
        reply = self.connection.getresponse()
        text = reply.read().decode()
        self.session = reply.getheader("mcp-session-id") or self.session
        if reply.status not in (200, 202):
            raise RuntimeError(f"{reply.status}: {text[:200]}")
        for line in text.splitlines():
            if line.startswith("data:") and line[5:].strip():
                answer = json.loads(line[5:])
                if answer.get("id") == message.get("id"):
                    return answer
        return json.loads(text) if text.strip().startswith("{") else None

    def ask(self, method, params):
        self.asked += 1
        return self._post({"jsonrpc": "2.0", "id": self.asked, "method": method, "params": params})

    def call(self, tool, args, meta=None):
        return self.ask("tools/call", call_of(tool, args, meta))


class Hosted:
    """The program serving each of `documents` at its own address, behind the gateway it trusts, or with none named. A
    design's id is its place in the list."""

    def __init__(self, program, folder, documents, gateway=True):
        self.root = f"{folder.path}/designs"

        def make(numbered):
            place, document = numbered
            design = f"{self.root}/{place}/.reflow2"
            os.makedirs(design)
            with open(f"{design}/in.json", "w") as file:
                json.dump(dict(document, graph_id=self.id(place)), file)
            command = [program, "--graph-path", f"{design}/graph"]
            command += ["--import", f"{design}/in.json"]
            subprocess.run(command, env=folder.settings, check=True, capture_output=True)
            # Taken away: reflow2 reads a file beside the store as the saved copy of the design.
            os.remove(f"{design}/in.json")

        with ThreadPoolExecutor(2) as workers:
            list(workers.map(make, enumerate(documents)))
        self.process = subprocess.Popen(
            [program, "--http", "127.0.0.1:0", "--registry-root", self.root]
            + ["--registry-max-open", "2000"],
            stdin=subprocess.DEVNULL,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.PIPE,
            text=True,
            env=dict(folder.settings, RUST_LOG="info", **({"REFLOW2_TRUSTED_GATEWAY": GATEWAY} if gateway else {})),
        )
        for line in self.process.stderr:
            listening = re.search(r"http://127\.0\.0\.1:(\d+)", line)
            if listening:
                self.port = int(listening.group(1))
                break
        # Read to its end, so that a full pipe never holds the program up.
        threading.Thread(target=self.process.stderr.read, daemon=True).start()

    @staticmethod
    def id(place):
        return f"{0x1000 + place:016x}"

    def open(self, place):
        return AtAddress(self.port, self.id(place))

    def stop(self):
        self.process.kill()
        self.process.wait()


def as_kept(tool, answer):
    """An answer as the captures keep one: `result` or `error`, without the text beside the data, which reflow2 shapes
    by the client; without the texts of the skills and of the instructions, which are flo2-core's own here; and without
    each tool's published schema in `find_tools`, which `toolsnaps/` holds."""
    if "error" in answer:
        kept = ("code", "message")
        return {"error": {name: answer["error"][name] for name in kept}}
    result = dict(answer["result"])
    if "structuredContent" in result:
        result.pop("content", None)
        data = result["structuredContent"]
        for text in ("body", "instructions"):
            if tool in ("get_skill", "get_instructions") and isinstance(data.get(text), str):
                data[text] = "<its text>"
        if tool == "find_tools":
            for item in data.get("items", []):
                item.pop("input_schema", None)
    if not result.get("isError"):
        result.pop("isError", None)
    return {"result": result}


def written(value):
    """One line of JSON, as the captures are written."""
    return json.dumps(value, ensure_ascii=False)


def compact(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"))


class Once:
    """Whatever a file would say twice, said once."""

    def __init__(self):
        self.parts, self.places = [], {}

    def _part(self, value):
        key = compact(value)
        if key not in self.places:
            self.places[key] = len(self.parts)
            self.parts.append(value)
        return {"#": self.places[key]}

    def fold(self, value):
        if isinstance(value, dict):
            folded = {name: self.fold(inner) for name, inner in value.items()}
            record = "properties" in value and ("node_id" in value or "edge_type" in value)
            long = len(folded) > 1 and len(compact(folded)) > 260
            return self._part(folded) if record or long else folded
        if isinstance(value, list):
            return [self.fold(inner) for inner in value]
        if isinstance(value, str) and len(value) > 200:
            return self._part(value)
        return value
