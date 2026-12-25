#!/usr/bin/env python3
"""The load that "100 people at once" means (docs/checks.md, section 5), driven against a flo2-core that is running
behind the trusted gateway's header. It starts no server and stops none: whoever runs it does.

    python3 -I tools/load/load.py designs DOCS
        write the 25 made-up designs as documents in the folder DOCS, and what the callers need to know of each
    python3 -I tools/load/load.py make DOCS ROOT --program flo2-core
        import each into a folder of designs, ROOT, which must hold none of them
    python3 -I tools/load/load.py reasoning DOCUMENT
        write one more made-up design, of lines of reasoning alone, as the file DOCUMENT; no run makes its calls on it
    python3 -I tools/load/load.py run DOCS OUT --address http://127.0.0.1:PORT [--pid N] [--cgroup DIR] [--disk ROOT]
        100 connections, each making one call every 5 seconds for 10 minutes, and every second what the program holds;
        what was measured is written into OUT, a folder that must not be there
    python3 -I tools/load/load.py verdict OUT
        judge a run: each tool that has a time limit on its own 95%, then all of them; refusals; memory at its highest
    python3 -I tools/load/load.py check OUT --address ...
        read every design back and say whether every write the program acknowledged is there
    python3 -I tools/load/load.py exports DOCS OUT --address ...
        a burst of whole exports, and what the memory does while it lasts and for the two minutes after

It prints counts, times and sizes, and nothing a design says. What the program answered to a call it refused is kept in
OUT/refused.jsonl. The calls are made by several processes, so that reading a large answer in one does not hold up a
time taken in another, and the time of a call is taken before its answer is read as JSON. How late the calls left, and
how long the program's own liveness address took to answer beside them, say whether the harness kept the pace.
"""

import argparse
import collections
import http.client
import json
import math
import multiprocessing
import os
import random
import re
import subprocess
import sys
import threading
import time
import urllib.parse

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import callers  # noqa: E402
import designs  # noqa: E402

VERSION = "2025-06-18"
OPENING = {"protocolVersion": VERSION, "capabilities": {}, "clientInfo": {"name": "load", "version": "0"}}
# The longest one answer is waited for, in seconds: past the 300 a call may run.
LIMIT = 320
# How often a call told "busy" is made again, after the wait it is told.
TRIES = 6
# Connections broken one after another, with no answer between, after which a process takes the program to be gone and ends.
GONE = 10
# How many times in a row the liveness address may fail to answer before the run is ended.
SILENT = 5
# An answer larger than this is not read as JSON while the load runs; whether it is a refusal is read from its bytes.
READ_WHOLE = 4 << 20
MIB = 1 << 20


def mix():
    with open(os.path.join(HERE, "mix.json"), encoding="utf-8") as file:
        return json.load(file)


def read_json(*path):
    with open(os.path.join(*path), encoding="utf-8") as file:
        return json.load(file)


def write_json(value, *path):
    with open(os.path.join(*path), "w", encoding="utf-8") as file:
        json.dump(value, file)


# ---- the designs -----------------------------------------------------------------------------------------------


def make_documents(docs):
    os.makedirs(docs)
    pools = []
    for number, size in enumerate(designs.SIZES):
        document = designs.design(number, size)
        write_json(document, docs, f"{number:02d}.json")
        pools.append(callers.pools_of(document))
        print(f"design {number:02d}: {pools[-1]['records']} records, {pools[-1]['links']} links")
    write_json(pools, docs, "pools.json")


def import_documents(docs, root, program):
    for number in range(len(designs.SIZES)):
        folder = os.path.join(root, f"load-{number:02d}", ".reflow2")
        os.makedirs(folder)
        started = time.monotonic()
        done = subprocess.run(
            [program, "--graph-path", os.path.join(folder, "graph"), "--import", os.path.join(docs, f"{number:02d}.json")],
            stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True, timeout=600)
        if done.returncode:
            sys.exit(f"design {number:02d} was not made: {done.stderr[:600]}")
        print(f"design {number:02d} imported in {time.monotonic() - started:.1f} s")


# ---- one connection --------------------------------------------------------------------------------------------


class Refused(Exception):
    """The program answered, and not with what was asked for."""


class Connection:
    """One connection and the session on it, at one design's address."""

    def __init__(self, address, design):
        where = urllib.parse.urlsplit(address)
        self.host, self.port, self.path = where.hostname, where.port, f"/g/{design}/"
        self.http, self.session, self.asked, self.opened = None, None, 0, 0

    def post(self, message):
        """Send one message: the status, the wait asked for, the body, and the seconds until the body was whole."""
        body = json.dumps(message).encode()
        headers = {"Content-Type": "application/json", "Accept": "application/json, text/event-stream",
                   "MCP-Protocol-Version": VERSION}
        if self.session:
            headers["Mcp-Session-Id"] = self.session
        started = time.monotonic()
        if self.http is None:
            self.http = http.client.HTTPConnection(self.host, self.port, timeout=LIMIT)
        try:
            self.http.request("POST", self.path, body, headers)
            reply = self.http.getresponse()
            got = reply.read()
        except (OSError, http.client.HTTPException):
            self.http.close()
            self.http = None
            raise
        seconds = time.monotonic() - started
        if reply.status == 200 and "initialize" == message.get("method"):
            self.session = reply.getheader("mcp-session-id")
        return reply.status, reply.getheader("retry-after"), got, seconds

    def open(self):
        """A session, opened as a client opens one; a "busy" is waited out."""
        for _ in range(TRIES):
            self.session = None
            status, wait, _, _ = self.post({"jsonrpc": "2.0", "id": "opening", "method": "initialize", "params": OPENING})
            if status == 200:
                self.opened += 1
                self.post({"jsonrpc": "2.0", "method": "notifications/initialized"})
                return
            if status != 503:
                break
            time.sleep(float(wait or 1))
        raise Refused(f"no session: {status}")

    def call(self, tool, args, meta):
        self.asked += 1
        return self.asked, self.post({
            "jsonrpc": "2.0", "id": self.asked, "method": "tools/call",
            "params": {"name": tool, "arguments": args, "_meta": meta}})


def answer_in(body, id):
    """The message that answers `id` in an event stream, or in a body of one message."""
    for line in body.split(b"\n"):
        text = line[5:].strip() if line.startswith(b"data:") else line.strip()
        if text.startswith(b"{"):
            message = json.loads(text)
            if message.get("id") == id:
                return message
    return {}


def data_of(answer):
    """The data of a tool's answer, or why it was refused."""
    if answer.get("error"):
        raise Refused(f"{answer['error'].get('code')} {answer['error'].get('message')}")
    result = answer.get("result")
    if result is None:
        raise Refused("no answer in what was sent back")
    text = "".join(c.get("text", "") for c in result.get("content") or [])
    if result.get("isError"):
        raise Refused(text)
    if isinstance(result.get("structuredContent"), dict):
        return result["structuredContent"]
    try:
        return json.loads(text)
    except ValueError:
        return {"text": text}


# ---- the callers -----------------------------------------------------------------------------------------------


def deal(connections, minutes, every, seed):
    """Every call of the run, dealt to the connections: each tool's share of the calls is its share of real use, and each
    is called at least once. A call that carries a gap on is dealt just after the reading that finds gaps."""
    calls = mix()["calls"]
    slots = connections * int(minutes * 60 / every)
    counted = sum(calls.values())
    wanted = {tool: max(1, round(slots * n / counted)) for tool, n in calls.items()}
    most = max(wanted, key=wanted.get)
    wanted[most] += slots - sum(wanted.values())
    if wanted[most] < 1:
        sys.exit("the run is too short to call every tool")
    after = {tool: wanted.pop(tool) for tool in ("gap_to_prompt", "acknowledge_gaps")}
    each = slots // connections
    dealt = [[None] * each for _ in range(connections)]
    maker = random.Random(seed)
    # The readings that find gaps first, each with what follows from it, then the rest anywhere.
    groups = [["detect_gaps"] for _ in range(wanted.pop("detect_gaps"))]
    follow = [tool for tool, n in after.items() for _ in range(n)]
    for i, tool in enumerate(follow):
        groups[i % len(groups)].append(tool)
    for group in sorted(groups, key=len, reverse=True):
        while True:
            line, at = dealt[maker.randrange(connections)], maker.randrange(max(1, each - len(group) + 1))
            if len(group) > each or all(one is None for one in line[at : at + len(group)]):
                break
        line[at : at + len(group)] = group[:each]
    rest = [tool for tool, n in wanted.items() for _ in range(n)]
    maker.shuffle(rest)
    for line in dealt:
        for at in range(each):
            if line[at] is None:
                line[at] = rest.pop()
    return dealt


def spread_over(connections, how):
    """Which design each connection is on."""
    share = mix()["designs"][how]
    on = [design for design, n in enumerate(share) for _ in range(n)]
    on = [on[i * len(on) // connections] for i in range(connections)]
    random.Random(7).shuffle(on)
    return on


class Working:
    """The connections of one process."""

    def __init__(self, asked, mine, running):
        self.asked, self.mine, self.running = asked, mine, running
        self.lock, self.failed = threading.Lock(), 0
        name = f"{min(mine):03d}"
        self.calls = open(os.path.join(asked["out"], f"calls-{name}.jsonl"), "w", encoding="utf-8")
        self.refused = open(os.path.join(asked["out"], f"refused-{name}.jsonl"), "w", encoding="utf-8")
        self.ledgers = {}
        self.pools = read_json(asked["docs"], "pools.json")

    def work(self):
        threads = [threading.Thread(target=self.connection, args=(n,)) for n in self.mine]
        for one in threads:
            one.start()
        for one in threads:
            one.join()
        write_json(self.ledgers, self.asked["out"], f"wrote-{min(self.mine):03d}.json")
        self.calls.close()
        self.refused.close()

    def moved(self, by):
        with self.running.get_lock():
            self.running.value += by

    def connection(self, number):
        asked = self.asked
        on = asked["on"][number]
        pool = self.pools[on]
        others = [p["id"] for p in self.pools if p["id"] != pool["id"]][:3]
        connection = Connection(asked["address"], pool["id"])
        planned = [0.0]
        making = {"tool": None}

        def call(tool, args):
            return self.one_call(connection, caller, on, number, planned[0], making["tool"], tool, args)

        caller = callers.Caller(number, pool, others, asked["seed"], call)
        step = asked["every"] / asked["connections"]
        for at, tool in enumerate(asked["dealt"][number]):
            due = asked["starts"] + at * asked["every"] + number * step
            time.sleep(max(0.0, due - time.time()))
            if self.failed >= GONE:
                self.note(number, on, tool, "ended", "the program is gone")
                break
            planned[0], making["tool"] = due, tool
            try:
                caller.make(tool)
            except Exception as failed:  # the harness's own failure is a failure of the run, and is counted as one
                self.note(number, on, tool, "harness", f"{type(failed).__name__}: {failed}")
        with self.lock:
            self.ledgers[str(number)] = {"design": on, "records": caller.ledger.records, "links": caller.ledger.links}

    def note(self, number, on, tool, kind, why):
        with self.lock:
            self.refused.write(json.dumps([time.time(), number, on, tool, kind, str(why)[:1500]]) + "\n")
            self.refused.flush()

    def one_call(self, connection, caller, on, number, due, asked_for, tool, args):
        """One call, made again when it is told "busy", and what became of it."""
        began, waits, outcome, size, last = time.time(), 0, "ok", 0, 0.0
        data = None
        self.moved(1)
        started = time.monotonic()
        try:
            while True:
                if connection.session is None:
                    connection.open()
                    began, started = time.time(), time.monotonic()
                id, (status, wait, body, last) = connection.call(tool, args, caller.meta())
                size = len(body)
                if status == 503 and waits < TRIES:
                    waits += 1
                    self.note(number, on, tool, "busy", body.decode(errors="replace"))
                    time.sleep(float(wait or 1))
                    continue
                if status == 404 and waits < TRIES:
                    waits += 1
                    connection.session = None
                    self.note(number, on, tool, "session", body.decode(errors="replace"))
                    continue
                seconds = time.monotonic() - started
                if status != 200:
                    raise Refused(f"{status} {body.decode(errors='replace')[:300]}")
                if size > READ_WHOLE:
                    if b'"isError":true' in body[-4096:] or b'"isError":true' in body[:4096]:
                        raise Refused("a large answer that is a refusal")
                    data = {}
                else:
                    data = data_of(answer_in(body, id))
                break
        except Refused as why:
            seconds, outcome = time.monotonic() - started, "refused"
            self.note(number, on, tool, "refused", why)
        except (OSError, http.client.HTTPException) as why:
            seconds, outcome = time.monotonic() - started, "broken"
            self.note(number, on, tool, "broken", f"{type(why).__name__}: {why}")
            self.failed += 1
        else:
            self.failed = 0
        finally:
            self.moved(-1)
        line = {"at": round(began - self.asked["starts"], 3), "late": round(began - due, 3) if tool == asked_for else 0,
                "s": round(seconds, 4), "last": round(last, 4), "on": on, "by": number, "tool": tool,
                "bytes": size, "waits": waits, "is": outcome}
        if tool != asked_for:
            line["for"] = asked_for
        with self.lock:
            self.calls.write(json.dumps(line) + "\n")
        return data


def work(asked, mine, running):
    Working(asked, mine, running).work()


# ---- what the program holds ------------------------------------------------------------------------------------


def lines_of(path):
    try:
        with open(path, encoding="utf-8") as file:
            return file.read()
    except OSError:
        return ""


class Watching:
    """What the program holds, read from outside it: its memory as the machine and as a container count it, its open files,
    what it has written, the processor time it took, and what its readiness address says."""

    def __init__(self, given):
        self.pid, self.cgroup, self.disk = given.pid, given.cgroup, given.disk
        where = urllib.parse.urlsplit(given.address)
        self.host, self.port = where.hostname, where.port
        self.tick = os.sysconf("SC_CLK_TCK")

    def ask(self, path):
        started = time.monotonic()
        connection = http.client.HTTPConnection(self.host, self.port, timeout=5)
        try:
            connection.request("GET", path)
            text = connection.getresponse().read().decode()
        except (OSError, http.client.HTTPException):
            return None, ""
        finally:
            connection.close()
        return time.monotonic() - started, text

    def now(self):
        seen = {}
        if self.pid:
            status = dict(re.findall(r"^(\w+):\s+(\d+)", lines_of(f"/proc/{self.pid}/status"), re.M))
            for name, key in (("VmRSS", "held"), ("RssAnon", "anon"), ("VmHWM", "held_highest")):
                if name in status:
                    seen[key] = int(status[name]) * 1024
            seen["threads"] = int(status.get("Threads", 0))
            written = re.search(r"^write_bytes: (\d+)", lines_of(f"/proc/{self.pid}/io"), re.M)
            if written:
                seen["written"] = int(written[1])
            parts = lines_of(f"/proc/{self.pid}/stat").rsplit(")", 1)[-1].split()
            if len(parts) > 13:
                seen["cpu"] = (int(parts[11]) + int(parts[12])) / self.tick
        if self.cgroup:
            for name, key in (("memory.current", "counted"), ("memory.peak", "counted_highest")):
                text = lines_of(os.path.join(self.cgroup, name)).strip()
                if text.isdigit():
                    seen[key] = int(text)
            stat = dict(line.split() for line in lines_of(os.path.join(self.cgroup, "memory.stat")).splitlines())
            if stat:
                # What `docker stats` shows: what is counted, less the files' pages that can be let go at once.
                seen["docker"] = seen.get("counted", 0) - int(stat.get("inactive_file", 0))
                seen["cgroup_anon"] = int(stat.get("anon", 0))
            events = dict(line.split() for line in lines_of(os.path.join(self.cgroup, "memory.events")).splitlines())
            seen["at_the_cap"], seen["killed"] = int(events.get("max", 0)), int(events.get("oom_kill", 0))
            cpu = dict(line.split() for line in lines_of(os.path.join(self.cgroup, "cpu.stat")).splitlines())
            seen["held_back"] = int(cpu.get("throttled_usec", 0)) / 1e6
        alive, _ = self.ask("/healthz")
        ready, text = self.ask("/readyz")
        seen["alive_s"], seen["ready_s"] = alive, ready
        for key, pattern in (("files", r"open files: (\d+)"), ("views", r"views held: (\d+)"),
                             ("designs", r"designs open: (\d+)"), ("answering", r"calls being answered: (\d+)"),
                             ("waiting", r"(\d+) waiting for room"), ("stores", r"memory the stores share: (\d+)")):
            found = re.search(pattern, text)
            if found:
                seen[key] = int(found[1]) * (MIB if key == "stores" else 1)
        load = lines_of("/proc/loadavg").split()
        seen["load"] = float(load[0]) if load else None
        if self.disk:
            held = os.statvfs(self.disk)
            seen["disk_free"] = held.f_bavail * held.f_frsize
        return seen


def watch(watching, out, starts, until, in_flight):
    """Once a second until `until()` says so, what the program holds, as one line of a file."""
    with open(os.path.join(out, "held.jsonl"), "w", encoding="utf-8") as file:
        second = silent = 0
        # A program that is killed can leave its connections hanging with nothing to say that it is gone.
        while not until() and silent < SILENT:
            seen = watching.now()
            seen["at"], seen["in_flight"] = round(time.time() - starts, 2), in_flight()
            silent = 0 if seen["alive_s"] is not None else silent + 1
            file.write(json.dumps(seen) + "\n")
            file.flush()
            second += 1
            time.sleep(max(0.0, starts + second - time.time()) if time.time() > starts else 1.0)


# ---- a run -----------------------------------------------------------------------------------------------------


def run(given):
    os.makedirs(given.out)
    context = multiprocessing.get_context("spawn")
    asked = {
        "docs": os.path.abspath(given.docs), "out": os.path.abspath(given.out), "address": given.address,
        "connections": given.connections, "every": given.every, "minutes": given.minutes, "seed": given.seed,
        "spread": given.spread, "on": spread_over(given.connections, given.spread),
        "dealt": deal(given.connections, given.minutes, given.every, given.seed),
        "starts": time.time() + 3, "note": given.note,
    }
    asked["load_before"] = os.getloadavg()[0]
    asked["program_at_rest"] = Watching(given).now()
    write_json(asked, given.out, "asked.json")
    counters = [context.Value("i", 0) for _ in range(given.processes)]
    working = [
        context.Process(target=work, args=(asked, list(range(n, given.connections, given.processes)), counters[n]))
        for n in range(given.processes)
    ]
    for one in working:
        one.start()
    try:
        watch(Watching(given), given.out, asked["starts"], lambda: not any(p.is_alive() for p in working),
              lambda: sum(c.value for c in counters))
    finally:
        cut_off = any(one.is_alive() for one in working)
        for one in working:
            if one.is_alive():
                one.terminate()
            one.join()
    if cut_off:
        sys.exit("the program does not answer: the run was ended, and nothing of it is judged")
    if any(one.exitcode for one in working):
        sys.exit("a process of the harness ended with a failure")
    print("the run is over")
    verdict(given)


def records(out, name):
    for file in sorted(os.listdir(out)):
        if file.startswith(name) and file.endswith(".jsonl"):
            with open(os.path.join(out, file), encoding="utf-8") as lines:
                yield from map(json.loads, lines)


def at(times, share):
    """The time `share` of the calls took at most."""
    times = sorted(times)
    return times[max(0, math.ceil(len(times) * share - 1e-9) - 1)] if times else 0.0


def verdict(given):
    out = given.out
    asked, limits = read_json(out, "asked.json"), mix()["limits"]
    calls = list(records(out, "calls-"))
    held = list(records(out, "held"))
    refused = list(records(out, "refused-"))
    by_tool = collections.defaultdict(list)
    for call in calls:
        by_tool[call["tool"]].append(call)
    never = sorted(set(mix()["calls"]) - set(by_tool))
    print(f"{asked['note'] or 'a run'}: {len(calls)} calls in {asked['minutes']:g} minutes over {asked['connections']} "
          f"connections, {len(by_tool)} tools, spread {asked['spread']}")
    print(f"the machine's load before it {asked['load_before']:.1f}, at the end {held[-1]['load']:.1f}")
    passed, within_all, limited = True, 0, 0
    print(f"{'tool with a limit':20} {'limit':>5} {'calls':>6} {'within':>7} {'half':>7} {'95%':>7} {'99%':>7} {'most':>7}"
          f" {'95% on the largest':>19}")
    for tool, limit in limits.items():
        times = [c["s"] for c in by_tool[tool]]
        within = sum(t <= limit for t in times)
        within_all, limited = within_all + within, limited + len(times)
        good = bool(times) and within >= 0.95 * len(times)
        passed &= good
        largest = [c["s"] for c in by_tool[tool] if c["on"] == 0]
        print(f"{tool:20} {limit:>4}s {len(times):>6} {100 * within / max(1, len(times)):>6.1f}% {at(times, 0.5):>7.3f} "
              f"{at(times, 0.95):>7.3f} {at(times, 0.99):>7.3f} {max(times, default=0):>7.3f} {at(largest, 0.95):>19.3f}"
              f"{'' if good else '   NOT MET'}")
    times = [c["s"] for c in calls]
    good = within_all >= 0.95 * max(1, limited)
    passed &= good
    print(f"every call with a limit: {100 * within_all / max(1, limited):.1f}% within its own; every call: half "
          f"{at(times, 0.5):.3f} s, 95% {at(times, 0.95):.3f} s, 99% {at(times, 0.99):.3f} s, most {max(times):.3f} s")
    slow = sorted(((at([c["s"] for c in v], 0.95), max(c["s"] for c in v), len(v), t) for t, v in by_tool.items()
                   if t not in limits), reverse=True)[:8]
    print("the slowest without a limit, 95% and most: "
          + ", ".join(f"{t} {a:.2f} {b:.2f} ({n})" for a, b, n, t in slow))
    # Refusals.
    kinds = collections.Counter(call["is"] for call in calls)
    busy = [c for c in calls if c["waits"]]
    lost = [c for c in calls if c["is"] != "ok"]
    passed &= not lost and not never and not any(r[4] in ("harness", "ended") for r in refused)
    print(f"answered as asked: {kinds['ok']}; refused: {kinds['refused']}; connection broken: {kinds['broken']}; told busy "
          f"and tried again: {len(busy)}, of which answered then: {sum(c['is'] == 'ok' for c in busy)}")
    for (tool, kind), n in collections.Counter((r[3], r[4]) for r in refused).most_common(12):
        print(f"   {kind}: {tool}, {n}")
    if never:
        print("never called:", ", ".join(never))
    # What the program held.
    show = lambda key, scale=MIB, unit="MiB": (
        (lambda top: f"{top[key] / scale:.0f} {unit} at {top['at']:.0f} s")(max((h for h in held if key in h), key=lambda h: h[key]))
        if any(key in h for h in held) else "not read")
    print(f"memory: held {show('held')}, its own {show('anon')}; counted for its container {show('counted')}, as docker "
          f"shows it {show('docker')}; shared by the stores {show('stores')}; times at the cap "
          f"{held[-1].get('at_the_cap', 'not read')}, ended for memory {held[-1].get('killed', 'not read')}")
    key = "docker" if any("docker" in h for h in held) else "held"
    tops = [h for h in held if key in h]
    if tops:
        top = max(tops, key=lambda h: h[key])
        then = collections.Counter(c["tool"] for c in calls if c["at"] <= top["at"] <= c["at"] + c["s"])
        large = sorted((c for c in calls if top["at"] - 60 <= c["at"] + c["s"] <= top["at"]), key=lambda c: -c["bytes"])[:5]
        print(f"at its highest: {top.get('in_flight')} calls in flight ({', '.join(f'{t} {n}' for t, n in then.most_common(6))}); "
              f"the largest answers of the minute before: "
              + ", ".join(f"{c['tool']} {c['bytes'] / MIB:.1f} MiB" for c in large))
    most = lambda key: max((h[key] for h in held if h.get(key) is not None), default="not read")
    print(f"at most: {most('files')} files open, {most('designs')} designs open, {most('in_flight')} calls in flight, "
          f"{most('answering')} being answered, {most('waiting')} waiting for room, {most('threads')} threads")
    first, last = held[0], held[-1]
    if "written" in last:
        print(f"written to the disk: {(last['written'] - first.get('written', 0)) / MIB:.0f} MiB")
    if "cpu" in last:
        spent = last["cpu"] - first.get("cpu", 0)
        print(f"processor time: {spent:.0f} s, {spent / (last['at'] - first['at']):.2f} processors in the middle; held back "
              f"by its share for {last.get('held_back', 0) - first.get('held_back', 0):.0f} s")
    late = [c["late"] for c in calls if "for" not in c]
    alive = [h["alive_s"] for h in held if h.get("alive_s") is not None]
    print(f"the harness: a call left {at(late, 0.5) * 1000:.0f} ms after its time in the middle, 95% {at(late, 0.95) * 1000:.0f} "
          f"ms, most {max(late):.1f} s; the liveness address answered it in {at(alive, 0.5) * 1000:.1f} ms in the middle, 95% "
          f"{at(alive, 0.95) * 1000:.1f} ms")
    print("THE PASS MARK IS MET" if passed else "THE PASS MARK IS NOT MET")


# ---- every write is there ----------------------------------------------------------------------------------------


def whole(address, number):
    """A design's whole export, and how many bytes the answer was."""
    connection = Connection(address, designs.id_of(number))
    connection.open()
    meta = {"reflow2/readable_graph_ids": [designs.id_of(number)], "reflow2/writes_for": "who:made-up-0"}
    id, (status, _, body, seconds) = connection.call("export_graph", {}, meta)
    if status != 200:
        raise Refused(f"{status}")
    connection.http.close()
    return data_of(answer_in(body, id)), len(body), seconds


def check(given):
    asked = read_json(given.out, "asked.json")
    wrote = collections.defaultdict(list)
    for name in sorted(os.listdir(given.out)):
        if name.startswith("wrote-"):
            for one in read_json(given.out, name).values():
                wrote[one["design"]].append(one)
    missing, records_seen, links_seen = [], 0, 0
    for number in sorted(wrote):
        answer, _, _ = whole(given.address, number)
        document = answer.get("graph") or answer.get("document") or answer
        nodes = {n["node_id"]: n["properties"] for n in document["nodes"]}
        links = {f"{e['edge_type']} {e['from_id']} {e['to_id']}" for e in document["edges"]}
        # An export leaves a file's checksum off its record while it equals the one its last change accepted, and writes it
        # on the link from that change.
        accepted = collections.defaultdict(set)
        for e in document["edges"]:
            accepted[e["to_id"]].update(v for v in (e.get("properties") or {}).values() if isinstance(v, str))
        for one in wrote[number]:
            for id, values in one["records"].items():
                records_seen += 1
                if values is None:
                    if id in nodes:
                        missing.append([number, id, "deleted and there"])
                elif id not in nodes:
                    missing.append([number, id, "not there"])
                else:
                    for name, value in values.items():
                        if name == "checksum" and name not in nodes[id] and value in accepted[id]:
                            continue
                        if nodes[id].get(name) != value:
                            missing.append([number, id, f"{name} is otherwise", nodes[id].get(name), value])
            for link, there in one["links"].items():
                links_seen += 1
                if (link in links) != there:
                    missing.append([number, link, "not there" if there else "deleted and there"])
        ends = {end for e in document["edges"] for end in (e["from_id"], e["to_id"])}
        if ends - set(nodes):
            missing.append([number, "", f"{len(ends - set(nodes))} links with an end that is not there"])
    write_json(missing, given.out, "missing.json")
    print(f"{asked['note'] or 'a run'}: {records_seen} records and {links_seen} links written, over {len(wrote)} designs: "
          f"{len(missing)} not as they were acknowledged")
    for (what, n) in collections.Counter(m[2] for m in missing).most_common(8):
        print(f"   {n}: {what}")
    if missing:
        sys.exit(1)


# ---- a burst of whole exports -------------------------------------------------------------------------------------


def exports(given):
    """`given.count` whole exports, `given.together` at a time, of the design named, and the memory until two minutes after."""
    os.makedirs(given.out)
    starts, over = time.time() + 2, threading.Event()
    watching = threading.Thread(target=watch, args=(Watching(given), given.out, starts, over.is_set, lambda: 0))
    watching.start()
    time.sleep(3)
    left, lock, took = list(range(given.count)), threading.Lock(), []

    def some():
        connection = Connection(given.address, designs.id_of(given.design))
        connection.open()
        meta = {"reflow2/readable_graph_ids": [designs.id_of(given.design)], "reflow2/writes_for": "who:made-up-0"}
        while True:
            with lock:
                if not left:
                    return
                left.pop()
            try:
                _, (status, _, body, seconds) = connection.call("export_graph", {}, meta)
            except (OSError, http.client.HTTPException) as why:
                with lock:
                    took.append((type(why).__name__, 0, 0.0))
                return
            with lock:
                took.append((status, len(body), seconds))

    burst = [threading.Thread(target=some) for _ in range(given.together)]
    for one in burst:
        one.start()
    for one in burst:
        one.join()
    ended = time.time() - starts
    time.sleep(given.after)
    over.set()
    watching.join()
    held = list(records(given.out, "held"))
    key = "docker" if any("docker" in h for h in held) else "held"
    before = next(h[key] for h in held if key in h)
    top = max((h for h in held if key in h), key=lambda h: h[key])
    good = [t for t in took if t[0] == 200]
    print(f"{given.note or 'a burst'}: {len(good)} of {given.count} exports of {good[0][1] / MIB if good else 0:.1f} MiB, "
          f"{given.together} at a time, in {ended:.0f} s, each {at([t[2] for t in good], 0.5):.2f} s in the middle and "
          f"{max((t[2] for t in good), default=0):.2f} at most; other answers: "
          f"{dict(collections.Counter(t[0] for t in took if t[0] != 200))}")
    then = lambda after: next((h[key] for h in held if key in h and h["at"] >= ended + after), held[-1].get(key, 0))
    print(f"   memory: {before / MIB:.0f} MiB before, {top[key] / MIB:.0f} at its highest ({top['at']:.0f} s), "
          + ", ".join(f"{then(s) / MIB:.0f} after {s} s" for s in (5, 30, 65, 110) if s <= given.after)
          + f"; ended for memory: {held[-1].get('killed', 'not read')}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ways = parser.add_subparsers(dest="way", required=True)
    one = ways.add_parser("designs")
    one.add_argument("docs")
    one = ways.add_parser("reasoning")
    one.add_argument("document")
    one = ways.add_parser("make")
    one.add_argument("docs")
    one.add_argument("root")
    one.add_argument("--program", default="flo2-core")
    for name in ("run", "exports"):
        one = ways.add_parser(name)
        one.add_argument("docs")
        one.add_argument("out")
        one.add_argument("--address", required=True)
        one.add_argument("--pid", type=int, help="the program's process, when its files under /proc can be read")
        one.add_argument("--cgroup", help="the folder of its control group: its container's")
        one.add_argument("--disk", help="a folder on the disk the designs are on")
        one.add_argument("--note", default="", help="a line that says which run this is")
        if name == "run":
            one.add_argument("--connections", type=int, default=100)
            one.add_argument("--every", type=float, default=5.0)
            one.add_argument("--minutes", type=float, default=10.0)
            one.add_argument("--spread", choices=("measured", "even"), default="measured")
            one.add_argument("--processes", type=int, default=4)
            one.add_argument("--seed", type=int, default=1, help="another seed makes other calls and other ids")
        else:
            one.add_argument("--design", type=int, default=1)
            one.add_argument("--count", type=int, default=20)
            one.add_argument("--together", type=int, default=4)
            one.add_argument("--after", type=int, default=120)
    one = ways.add_parser("verdict")
    one.add_argument("out")
    one = ways.add_parser("check")
    one.add_argument("out")
    one.add_argument("--address", required=True)
    given = parser.parse_args()
    if given.way == "designs":
        make_documents(given.docs)
    elif given.way == "reasoning":
        write_json(designs.lines_of_reasoning(), given.document)
    elif given.way == "make":
        import_documents(given.docs, given.root, given.program)
    else:
        {"run": run, "verdict": verdict, "check": check, "exports": exports}[given.way](given)


if __name__ == "__main__":
    main()
