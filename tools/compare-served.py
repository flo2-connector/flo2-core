#!/usr/bin/env python3
"""Set five of flo2-core's served tools beside reflow2 0.105.0's, on the same design files: `repair_report`,
`choices_in_doubt`, `coverage_report`, `reconcile_artifacts` and `reconcile_verification` (build 5, steps 10 and
13 to 15). None writes: the two reconcile tools are asked to look only.

For each export file given: reflow2 0.105.0 imports it into a design held in memory; flo2-core imports it into a
new store in a folder that is removed after, and is then asked over its input and output as a client asks it.
Both are sent the same calls. What the outside is said to have seen is made up from the design's own records, the
same for both: for every registered file in turn the same checksum, another checksum, gone, and not measured; for
every check in turn passed, failed, skipped and blocked; a sweep of every second registered location and three
paths nothing claims. Each reply is compared whole after the design's id is masked and reflow2's own version in a
sentence is said as flo2-core's (the two things the tests of these tools also set aside). A refusal is compared by
its words.

Two of the five are tools that write, and flo2-core's call path may put a field of its own on a write's reply
(interface 10, section 11): `increment` on a design that holds an open increment, and the fields that say what a
write left unanswered or left with no module. Those fields are read from the one place they are kept, the list
`on_every_write` of crates/tools/tests/shared/added.json, and taken off the top of each reply of the two that write,
`WRITES` below, before it is compared; reflow2 gives none of them. They are not taken off a read's reply, so one
that came to hold such a field would differ. The fields flo2-core adds to one tool's reply are in the same file's
list `fields`, and those of the tool called are taken off the same way: none of the five holds one today, and the
list is read all the same, so the comparison stands when a compared tool comes to hold one. Nothing else is taken
off, so a field nobody named still differs.

It prints COUNTS ONLY, never a record's id or words, so it can be run on real designs: for each file, the first 12
hex digits of its SHA-256, how many files and checks it holds, and for each call whether it matched or differed,
with the names of the reply's own top fields that differ (names of the tool's fields, not of anything in the
design). It exits 1 when any call differs.

    python3 -I tools/compare-served.py <reflow2-mcp 0.105.0> <flo2-core> <export.json>...

Build the program first: `cargo build --release -p host`; it is `target/release/flo2-core`. A design that holds no
registered file sends an empty list of observations, which both refuse in the same words (`same_refusal`).
"""
import collections
import hashlib
import json
import os
import subprocess
import sys
import tempfile

ROOM = 100_000_000

# The two of the five that write, whose replies alone the call path may add a field of `on_every_write` to.
WRITES = ("reconcile_artifacts", "reconcile_verification")


def added_on_every_write():
    """The top fields flo2-core's call path puts on every write's reply, from the one place they are kept: the list
    `on_every_write` of crates/tools/tests/shared/added.json, which the tests read too."""
    kept = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "crates", "tools", "tests", "shared",
                        "added.json")
    with open(kept, encoding="utf-8") as f:
        return [row["field"] for row in json.load(f)["on_every_write"]]


def added_to(tool):
    """The top fields flo2-core adds to the reply of `tool`, from the same file's list `fields`."""
    kept = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "crates", "tools", "tests", "shared",
                        "added.json")
    with open(kept, encoding="utf-8") as f:
        return [row["field"] for row in json.load(f)["fields"] if row["tool"] == tool]


def without_added(reply, added):
    """flo2-core's reply with the fields it adds taken off the top: what is left is what reflow2 answers. A
    refusal's words and a reply that is not an object are left as they are."""
    if isinstance(reply, dict):
        return {k: v for k, v in reply.items() if k not in added}
    return reply


class Program:
    """A program speaking MCP over its input and output."""

    def __init__(self, command, cwd, home):
        self.p = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                                  text=True, bufsize=1, cwd=cwd, env={**os.environ, "RUST_LOG": "warn", "HOME": home})
        self.n = 0
        self.rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                                "clientInfo": {"name": "compare-served", "version": "0"}})
        self.rpc("notifications/initialized", {}, notify=True)

    def rpc(self, method, params=None, notify=False):
        m = {"jsonrpc": "2.0", "method": method}
        if params is not None:
            m["params"] = params
        if not notify:
            self.n += 1
            m["id"] = self.n
        self.p.stdin.write(json.dumps(m) + "\n")
        self.p.stdin.flush()
        return None if notify else json.loads(self.p.stdout.readline())

    def call(self, name, args):
        """(refused, reply): a refusal's words, or the reply's data."""
        r = self.rpc("tools/call", {"name": name, "arguments": args})
        if "error" in r:
            return True, r["error"].get("message")
        res = r["result"]
        if res.get("isError"):
            return True, " ".join(c.get("text", "") for c in res.get("content", []))
        if res.get("structuredContent") is not None:
            return False, res["structuredContent"]
        return False, json.loads(res["content"][0]["text"])

    def close(self):
        self.p.stdin.close()
        self.p.wait(timeout=120)


def settle(v, version):
    """The reply with the design's id masked and reflow2's version said as flo2-core's."""
    if isinstance(v, dict):
        return {k: ("<design>" if k == "graph_id" else settle(x, version)) for k, x in v.items()}
    if isinstance(v, list):
        return [settle(x, version) for x in v]
    if isinstance(v, str):
        return v.replace("this server (0.105.0)", f"this server ({version})")
    return v


def calls_for(doc):
    files = sorted((n for n in doc["nodes"] if n["node_type"] == "Artifact"), key=lambda n: n["node_id"])
    checks = sorted((n for n in doc["nodes"] if n["node_type"] == "Verification"), key=lambda n: n["node_id"])
    seen = []
    for i, n in enumerate(files):
        kind = i % 4
        recorded = n["properties"].get("checksum")
        if kind == 0:
            seen.append({"artifact_id": n["node_id"], "present": True,
                         "checksum": recorded if isinstance(recorded, str) and recorded else "sha256:" + "1" * 64})
        elif kind == 1:
            seen.append({"artifact_id": n["node_id"], "present": True, "checksum": "sha256:" + "0" * 64})
        elif kind == 2:
            seen.append({"artifact_id": n["node_id"], "present": False})
        else:
            seen.append({"artifact_id": n["node_id"], "present": True})
    outcomes = ["passed", "failed", "skipped", "blocked"]
    ran = [{"verification_id": n["node_id"], "outcome": outcomes[i % 4]} for i, n in enumerate(checks)]
    places = sorted({n["properties"]["location"] for n in checks + files
                     if isinstance(n["properties"].get("location"), str) and n["properties"]["location"]})
    by_file = [{"location": p, "outcome": outcomes[(i + 1) % 4]} for i, p in enumerate(places)]
    swept = [{"path": n["properties"]["location"], "mass": 10 + i} for i, n in enumerate(files)
             if i % 2 == 0 and isinstance(n["properties"].get("location"), str) and n["properties"]["location"]]
    swept += [{"path": "made-up/one.txt", "mass": 500}, {"path": "made-up/deep/two.txt"},
              {"path": "elsewhere.txt", "mass": 3}]
    when = "2026-12-15T00:00:00Z"
    calls = [
        ("repair_report", {}),
        ("choices_in_doubt", {}),
        ("choices_in_doubt:whole", {"budget_chars": ROOM}),
        ("coverage_report", {"observed": swept}),
        ("coverage_report:dated", {"observed": swept, "swept_at": when, "exclusions": ["made-up/"]}),
        ("reconcile_artifacts", {"observed": seen, "record_events": False}),
        ("reconcile_artifacts:whole", {"observed": seen, "record_events": False, "exhaustive": True,
                                       "detected_at": when, "budget_chars": ROOM}),
        ("reconcile_verification", {"observed": ran, "record_events": False}),
        ("reconcile_verification:whole", {"observed": ran, "record_events": False, "exhaustive": True,
                                          "detected_at": when}),
        ("reconcile_verification:by_file", {"observed_by_file": by_file, "record_events": False}),
    ]
    return calls, len(files), len(checks)


def main():
    if len(sys.argv) < 4:
        print(__doc__)
        return 2
    reflow2, flo2core, paths = sys.argv[1], sys.argv[2], sys.argv[3:]
    version = subprocess.run([flo2core, "--version"], capture_output=True, text=True).stdout.split()[-1]
    added = added_on_every_write()
    differs = False
    for path in paths:
        path = os.path.abspath(path)
        digest = hashlib.sha256(open(path, "rb").read()).hexdigest()[:12]
        calls, files, checks = calls_for(json.load(open(path)))
        counts, fields = collections.Counter(), {}
        with tempfile.TemporaryDirectory(prefix="served-") as where:
            for folder in ("fc", "r2", "home"):
                os.makedirs(os.path.join(where, folder))
            store = os.path.join(where, "fc", "graph")
            made = subprocess.run([flo2core, "--graph-path", store, "--import", path], cwd=os.path.join(where, "fc"),
                                  stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            if made.returncode != 0:
                print(json.dumps({"file": digest, "flo2_core_import": "failed"}))
                differs = True
                continue
            ours = Program([flo2core, "--graph-path", store], os.path.join(where, "fc"), os.path.join(where, "home"))
            theirs = Program([reflow2, "--ephemeral"], os.path.join(where, "r2"), os.path.join(where, "home"))
            refused, _ = theirs.call("import_graph", {"path": path})
            if refused:
                print(json.dumps({"file": digest, "reflow2_import": "refused"}))
                differs = True
                ours.close()
                theirs.close()
                continue
            for label, args in calls:
                tool = label.split(":")[0]
                a_refused, a = ours.call(tool, args)
                a = without_added(a, (added if tool in WRITES else []) + added_to(tool))
                b_refused, b = theirs.call(tool, args)
                a, b = settle(a, version), settle(b, version)
                if a_refused != b_refused:
                    counts[label + ":one_refuses"] += 1
                    fields[label] = ["flo2-core refuses" if a_refused else "reflow2 refuses"]
                elif a == b:
                    counts[label + (":same_refusal" if a_refused else ":match")] += 1
                else:
                    counts[label + ":differ"] += 1
                    if isinstance(a, dict) and isinstance(b, dict):
                        fields[label] = sorted(k for k in set(a) | set(b) if a.get(k) != b.get(k))
                    else:
                        fields[label] = ["the refusal's words" if a_refused else "the whole reply"]
            ours.close()
            theirs.close()
        ok = not fields
        differs |= not ok
        print(json.dumps({"file": digest, "registered_files": files, "checks": checks,
                          "counts": dict(sorted(counts.items())), "differing_fields": fields, "ok": ok}))
    return 1 if differs else 0


if __name__ == "__main__":
    sys.exit(main())
