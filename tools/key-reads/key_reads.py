#!/usr/bin/env python3
"""Ask a design the key reads, and compare what two designs answer: a design before a copy of it is made and after the
copy is restored, or before it is exported and after the file is imported somewhere else.

    python3 -I tools/key-reads/key_reads.py ask DESIGN --to ANSWERS.json [--as ANSWERS.json]
    python3 -I tools/key-reads/key_reads.py compare BEFORE AFTER --carried WAY
    python3 -I tools/key-reads/key_reads.py calls EXPORT.json

DESIGN is a design's address on a program that is running, `http://127.0.0.1:PORT/g/ID/`, or the folder of its store,
`graph`, which `flo2-core` opens as for a session on a person's own machine (`--program` names another path to it).
BEFORE and AFTER are each a design or a file `ask` wrote. Nothing is written in either design. A copy is asked once it is
restored, and not where it lies among the copies: opening it makes its text index beside it.

The reads are the ones of `reads.json` beside this file, and are chosen from the design's own records; asked `--as`
an earlier file, the calls are that file's, which `compare` does by itself. `calls` prints them for an export.

WAY is how the second came from the first: `copy` (a copy made on SIGUSR1, restored), `import` (an export with its times,
imported), `import-without-times` (an export as it is made unless asked, imported) or `start` (the same store, served
again). `reads.json` says for each what is rightly otherwise, and why; anything else is a difference.

`compare` says three things apart: whether the data is whole, whether what came in is valid, and whether the answers
agree. It prints counts, hashes, and the names of reads and of fields, and nothing a design says. It ends with 0 when
all three are so, with 1 when one is not, and with 2 when it could not ask. A file `ask` writes holds the design's words,
as a backup does, and only its owner may read it.
"""

import argparse
import collections
import contextlib
import http.client
import json
import os
import queue
import re
import subprocess
import sys
import threading
import urllib.parse

HERE = os.path.dirname(os.path.abspath(__file__))
OPENING = {
    "protocolVersion": "2025-06-18",
    "capabilities": {},
    "clientInfo": {"name": "key-reads", "version": "0"},
}
# How long one answer may take, in seconds: longer than the longest read is given.
LIMIT = 900
# The most records a word searched for is held by: all of them fit in one answer.
MANY = 20
WAYS = ("copy", "import", "import-without-times", "start")


class NotAsked(Exception):
    """A design that could not be asked, with why."""


def the_list():
    with open(os.path.join(HERE, "reads.json"), encoding="utf-8") as file:
        return json.load(file)


class AtAddress:
    """A design at its address on a program that serves over HTTP."""

    def __init__(self, address):
        where = urllib.parse.urlsplit(address)
        self.connection = http.client.HTTPConnection(where.hostname, where.port, timeout=LIMIT)
        self.path = where.path.rstrip("/") + "/"
        self.session, self.asked = None, 0
        # What the trusted gateway sends with a call, for a program that is told of one: the design may be read.
        self.meta = {"reflow2/readable_graph_ids": [self.path.rstrip("/").rsplit("/", 1)[-1]]}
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
        self.connection.request("POST", self.path, json.dumps(message).encode(), headers)
        reply = self.connection.getresponse()
        text = reply.read().decode()
        self.session = reply.getheader("mcp-session-id") or self.session
        if reply.status not in (200, 202):
            raise NotAsked(f"the program answered {reply.status}: {text[:300]}")
        messages = [line[5:] for line in text.splitlines() if line.startswith("data:")]
        for one in messages or [text]:
            if one.strip() and json.loads(one).get("id") == message.get("id"):
                return json.loads(one)
        return None

    def ask(self, method, params):
        self.asked += 1
        return self._post({"jsonrpc": "2.0", "id": self.asked, "method": method, "params": params})

    def call(self, tool, args):
        return self.ask("tools/call", {"name": tool, "arguments": args, "_meta": self.meta})

    def close(self):
        self.connection.close()


class AtStore:
    """The design in a store, as a session on a person's own machine reaches it."""

    def __init__(self, program, store):
        self.process = subprocess.Popen(
            [program, "--graph-path", os.path.abspath(store)],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
        )
        self.lines, self.asked = queue.Queue(), 0
        threading.Thread(target=self._read, daemon=True).start()
        self.ask("initialize", OPENING)
        self._send({"jsonrpc": "2.0", "method": "notifications/initialized"})

    def _read(self):
        for line in self.process.stdout:
            self.lines.put(line)
        self.lines.put(None)

    def _send(self, message):
        self.process.stdin.write((json.dumps(message) + "\n").encode())
        self.process.stdin.flush()

    def ask(self, method, params):
        self.asked += 1
        self._send({"jsonrpc": "2.0", "id": self.asked, "method": method, "params": params})
        while True:
            line = self.lines.get(timeout=LIMIT)
            if line is None:
                raise NotAsked("the program ended without an answer; what it said is above")
            answer = json.loads(line)
            if answer.get("id") == self.asked:
                return answer

    def call(self, tool, args):
        return self.ask("tools/call", {"name": tool, "arguments": args})

    def close(self):
        with contextlib.suppress(OSError):
            self.process.stdin.close()
        try:
            self.process.wait(timeout=60)
        except subprocess.TimeoutExpired:
            self.process.kill()


def opened(design, program):
    if design.startswith("http://"):
        return AtAddress(design)
    if not os.path.isdir(design):
        raise NotAsked(f"{design} is neither an address, a file of answers nor the folder of a store")
    return AtStore(program, design)


def answered(message):
    """An answer: its data, or the words it was refused with."""
    if "error" in message:
        return {"refused": message["error"]["message"]}
    result = message["result"]
    text = " ".join(part.get("text", "") for part in result.get("content", []))
    if result.get("isError"):
        return {"refused": text}
    return {"reply": result.get("structuredContent", {"text": text})}


def words_of(text):
    return re.findall(r"[^\W_]+", text.lower())


def calls_for(export, alone=True):
    """The calls the key reads are on a design, from its export: the name of the read, the tool, the arguments. Without
    `alone`, the ones reflow2 0.105.0 can be asked too."""
    links, by_type = collections.Counter(), collections.defaultdict(list)
    ends = {}
    for edge in export["edges"]:
        links.update([edge["from_id"], edge["to_id"]])
        ends.setdefault(edge["edge_type"], [edge["from_id"], edge["to_id"]])
    for node in export["nodes"]:
        by_type[node["node_type"]].append(node)
    # The record of each type with the most links; the first by its id among as many.
    chosen = {t: min(of, key=lambda n: (-links[n["node_id"]], n["node_id"])) for t, of in sorted(by_type.items())}
    records = [node["node_id"] for node in chosen.values()] + [id for t in sorted(ends) for id in ends[t]]
    held_by = collections.Counter()
    for node in export["nodes"]:
        said = " ".join(str(value) for value in node["properties"].values())
        held_by.update(set(words_of(said)))
    words = []
    for node in chosen.values():
        named = (node["properties"].get(name) for name in ("name", "title", "question"))
        name = next((name for name in named if isinstance(name, str) and words_of(name)), None)
        rarest = min(words_of(name), key=lambda word: (held_by[word], word)) if name else None
        # A word so many records hold that an answer would be cut says nothing sure of which ones it leaves out.
        if name and held_by[rarest] <= MANY:
            words.append(rarest)
    each = {"$type": sorted(by_type), "$record": list(dict.fromkeys(records)), "$words": list(dict.fromkeys(words))}

    def filled(value, token, by):
        if isinstance(value, dict):
            return {name: filled(inner, token, by) for name, inner in value.items()}
        if isinstance(value, list):
            return [filled(inner, token, by) for inner in value]
        return by if value == token else value

    calls = []
    for read in the_list()["reads"]:
        if read.get("flo2_core_alone") and not alone:
            continue
        text = json.dumps(read["args"])
        token = next(iter(re.findall(r'"(\$\w+)"', text)), None)
        if token in each:
            values = each[token]
        elif token:
            values = [chosen[token[1:]]["node_id"]] if token[1:] in chosen else []
        else:
            values = [None]
        calls += [{"read": read["name"], "tool": read["tool"], "args": filled(read["args"], token, v)} for v in values]
    return calls


def asked(design, program, like=None):
    """The answers of a design to the key reads, or to the calls of an earlier file of answers."""
    at = opened(design, program)
    try:
        if like:
            calls = [{name: one[name] for name in ("read", "tool", "args")} for one in like["answers"]]
        else:
            whole = answered(at.call("export_graph", {}))
            if "refused" in whole:
                raise NotAsked(f"the design was not read: {whole['refused']}")
            calls = calls_for(whole["reply"])
        return {"answers": [{**call, **answered(at.call(call["tool"], call["args"]))} for call in calls]}
    except (OSError, queue.Empty, http.client.HTTPException) as why:
        raise NotAsked(f"the program did not answer: {why!r}") from why
    finally:
        at.close()


def answers_of(given, program, like=None):
    """The answers in a file, or a design's own when an address or a store is given."""
    if os.path.isfile(given):
        with open(given, encoding="utf-8") as file:
            return json.load(file)
    return asked(given, program, like)


def taken_out(value, at):
    """Take out what is at `at`, a path as `a.b[].c`, and answer it: a list of what was there."""
    name, _, rest = at.partition(".")
    if name.endswith("[]"):
        inner = value.get(name[:-2]) if isinstance(value, dict) else None
        return [taken_out(one, rest) for one in inner] if isinstance(inner, list) else []
    if not isinstance(value, dict) or name not in value:
        return []
    return taken_out(value[name], rest) if rest else [value.pop(name)]


def section_taken_out(value, at, heading):
    """Take a section out of the page at `at`, from its heading to the next, and answer it."""
    page = value.get(at) if isinstance(value, dict) else None
    if not isinstance(page, str) or f"\n{heading}" not in page:
        return []
    start = page.index(f"\n{heading}")
    end = page.find("\n## ", start + 1)
    end = len(page) if end < 0 else end
    value[at] = page[:start] + page[end:]
    return [page[start:end]]


def put_in_order(value, name):
    """Put the records of the list `name` in order of their ids, and answer the order they were in."""
    rows = value.get(name) if isinstance(value, dict) else None
    if not isinstance(rows, list):
        return []
    order = [row["node_id"] for row in rows]
    rows.sort(key=lambda row: (row["node_id"], row["node_type"]))
    return order


def listed(value):
    return value if isinstance(value, list) else [value]


def held_to(way, before, after, met):
    """The two answers of one call without what is rightly otherwise `way`, which `met` counts where it was otherwise."""
    pair = json.loads(json.dumps([before, after]))
    for row in the_list()["rightly_otherwise"]:
        if way in row["carried"] and before["tool"] in listed(row["tool"]):
            were = [[], []]
            for one, was in zip(pair, were):
                if "order" in row:
                    was.append(put_in_order(one.get("reply"), row["order"]))
                if "section" in row:
                    was.append(section_taken_out(one.get("reply"), row["at"], row["section"]))
                else:
                    was += [taken_out(one.get("reply"), at) for at in listed(row["at"])]
            met[row["name"]] += were[0] != were[1]
    return pair


def differences(a, b, at=""):
    """The places two values differ, by the names of the fields. A name that could be a design's own is a star."""
    if isinstance(a, dict) and isinstance(b, dict):
        found = []
        for name in sorted(a.keys() | b.keys()):
            said = name if re.fullmatch(r"[a-z][a-z_0-9]*", name) else "*"
            if name in a and name in b:
                found += differences(a[name], b[name], f"{at}.{said}".lstrip("."))
            else:
                found.append(f"{at}.{said}".lstrip(".") + (": only before" if name in a else ": only after"))
        return found
    if isinstance(a, list) and isinstance(b, list):
        if len(a) != len(b):
            return [f"{at}: {len(a)} before, {len(b)} after"]
        return [found for x, y in zip(a, b) for found in differences(x, y, f"{at}[]")]
    return [] if a == b and type(a) is type(b) else [at or "the answer"]


def whole_of(answers):
    """The export a set of answers holds."""
    for one in answers["answers"]:
        if one["tool"] == "export_graph" and "reply" in one:
            return one["reply"]
    raise NotAsked("the answers hold no export of the design")


def data_is_whole(a, b, with_times):
    """Whether both hold the same records and links, and what to say of it. Worked out from the exports themselves."""

    def counted(export):
        records = collections.Counter(node["node_type"] for node in export["nodes"])
        links = collections.Counter(edge["edge_type"] for edge in export["edges"])
        return records, links

    def items(export):
        def held(properties):
            kept = properties.items()
            return {k: v for k, v in kept if with_times or not k.startswith("server_")}

        nodes = {(n["node_type"], n["node_id"]): held(n["properties"]) for n in export["nodes"]}
        edges = collections.defaultdict(list)
        for e in export["edges"]:
            edges[e["edge_type"], e["from_id"], e["to_id"]].append(e["properties"])
        return nodes, dict(edges)

    (nodes_a, edges_a), (nodes_b, edges_b) = items(a), items(b)
    said = []
    for what, x, y in (("records", nodes_a, nodes_b), ("links", edges_a, edges_b)):
        lost, more = len(x.keys() - y.keys()), len(y.keys() - x.keys())
        changed = sum(x[key] != y[key] for key in x.keys() & y.keys())
        if lost or more or changed:
            said.append(f"{lost} {what} lost, {more} more, {changed} otherwise")
    if a["graph_id"] != b["graph_id"]:
        said.append("the design's id is another")
    if with_times and not said and a["content_hash"] != b["content_hash"]:
        said.append("the content hash is another")
    records, links = counted(b)
    held = f"{sum(records.values())} records of {len(records)} types, {sum(links.values())} links of {len(links)} types"
    return not said, "; ".join(said) or f"{held}, content hash {b['content_hash']}"


def faults(export):
    """What does not hold together in a design by itself, each with how many: an end of a link that no record is, a
    record that is there twice, a type the schema does not declare."""
    stamp, held = export["stamp"], {node["node_id"] for node in export["nodes"]}
    records = collections.Counter((node["node_type"], node["node_id"]) for node in export["nodes"])
    kinds = sum(node["node_type"] not in stamp["node_type_names"] for node in export["nodes"])
    return {
        "ends of links that no record is": sum(
            end not in held for edge in export["edges"] for end in (edge["from_id"], edge["to_id"])
        ),
        "records that are there twice": len(export["nodes"]) - len(records),
        "records and links of a type the schema does not declare": kinds
        + sum(edge["edge_type"] not in stamp["edge_type_names"] for edge in export["edges"]),
    }


def came_in_valid(a, b):
    """Whether the second design holds together, but for what did not in the first, under the same schema version."""
    first, second = faults(a), faults(b)
    said = [f"{n} {what} ({first[what]} before)" for what, n in second.items() if n]
    versions = a["stamp"]["schema_version"], b["stamp"]["schema_version"]
    said.append(f"schema version {versions[1]}" + (f", {versions[0]} before" if versions[0] != versions[1] else ""))
    well = versions[0] == versions[1] and all(n <= first[what] for what, n in second.items())
    return well, "; ".join(said if len(said) > 1 else ["both ends of every link are there", *said])


def compare(before, after, way):
    """Print the three verdicts; whether all are so."""
    met, otherwise = collections.Counter(), []
    pairs = list(zip(before["answers"], after["answers"]))
    same_calls = [(x["tool"], x["args"]) for x in before["answers"]] == [
        (x["tool"], x["args"]) for x in after["answers"]
    ]
    if not same_calls:
        raise NotAsked("the two were not asked the same calls: ask the second `--as` the first")
    for a, b in pairs:
        x, y = held_to(way, a, b, met)
        found = differences(x, y)
        if found:
            otherwise.append((a, list(dict.fromkeys(found))))
    exports = whole_of(before), whole_of(after)
    whole, of_the_data = data_is_whole(*exports, way != "import-without-times")
    valid, of_what_came = came_in_valid(*exports)
    yes = {True: "yes", False: "NO"}
    print(f"the data is whole: {yes[whole]}: {of_the_data}")
    print(f"what came in is valid: {yes[valid]}: {of_what_came}")
    agree = f"{len(pairs) - len(otherwise)} of {len(pairs)} answers to {len(the_list()['reads'])} key reads"
    print(f"the answers agree: {yes[not otherwise]}: {agree}")
    for call, found in otherwise:
        more = f" and {len(found) - 6} more" if len(found) > 6 else ""
        print(f"  otherwise: {call['read']} ({call['tool']}): {', '.join(found[:6])}{more}")
    for row in the_list()["rightly_otherwise"]:
        if met[row["name"]]:
            print(f"  rightly otherwise: {row['name']}: {met[row['name']]} answers: {row['why']}")
    return whole and valid and not otherwise


def main():
    said = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    acts = said.add_subparsers(dest="act", required=True)
    ask = acts.add_parser("ask")
    ask.add_argument("design")
    ask.add_argument("--to", required=True)
    ask.add_argument("--as", dest="like")
    both = acts.add_parser("compare")
    both.add_argument("before")
    both.add_argument("after")
    both.add_argument("--carried", required=True, choices=WAYS)
    for act in (ask, both):
        act.add_argument("--program", default="flo2-core")
    acts.add_parser("calls").add_argument("export")
    given = said.parse_args()
    try:
        if given.act == "calls":
            with open(given.export, encoding="utf-8") as file:
                print(json.dumps(calls_for(json.load(file))))
            return 0
        if given.act == "ask":
            like = answers_of(given.like, given.program) if given.like else None
            answers = asked(given.design, given.program, like)
            with open(os.open(given.to, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600), "w", encoding="utf-8") as file:
                json.dump(answers, file, ensure_ascii=False)
            refused = sum("refused" in one for one in answers["answers"])
            print(f"{len(answers['answers'])} answers, {refused} of them refusals")
            return 0
        before = answers_of(given.before, given.program)
        return 0 if compare(before, answers_of(given.after, given.program, before), given.carried) else 1
    except (NotAsked, OSError, ValueError, KeyError) as why:
        print(f"could not ask: {why}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
