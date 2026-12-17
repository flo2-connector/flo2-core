#!/usr/bin/env python3
"""Set flo2-core's `what_next`, `unclaimed_findings` and open questions beside reflow2 0.105.0's, on the same design
files.

For each export file given: flo2-core's `next` example imports it and prints its answers; reflow2 0.105.0 imports it
into a design held in memory and answers `what_next` (no limit given, and a limit past every band),
`unclaimed_findings` for every recorded change, and `open_questions` whole and for each contributor, with room for
every question whole. The answers are compared whole; of `open_questions`, the questions listed.

Counted apart as EXPLAINED: a `what_next` answer that differs on a design holding decisions an accepted decision has
withdrawn, when reflow2 gives flo2-core's answer on the same design with those decisions and their links removed
(choice C6 and the owner's choice of 2026-12-13: a withdrawn decision is in no band and counts toward nothing). Every
other difference counts.

flo2-core adds one field to `what_next`'s reply, `current_increment`, on a design that holds an open increment
(interface 10, section 11). The fields it adds to a tool's reply are read from the one place they are kept, the list
`fields` of crates/tools/tests/shared/added.json, and taken off the top of each `what_next` answer of flo2-core's
before it is compared; reflow2 gives none of them. The example asks the bands of the module that makes them, which
holds no such field, so today nothing is taken off: the list is read all the same, so that the comparison stands if
the example comes to ask the tool itself.

It prints COUNTS ONLY, never a record's id or words, so it can be run on real designs: for each file, the first 12 hex
digits of its SHA-256 and, for each answer, whether it matched, was explained or differed. It exits 1 when any answer
differs unexplained.

    python3 -I tools/compare-next.py <reflow2-mcp 0.105.0> <flo2-core's next example> <export.json>...

Build the example first: `cargo build --release -p tools --example next`; it is `target/release/examples/next`.
"""

import collections
import hashlib
import json
import os
import subprocess
import sys
import tempfile

# Room for every question whole.
ROOM = 100_000_000


def added_to(tool):
    """The top fields flo2-core adds to the reply of `tool`, from the one place they are kept: the list `fields` of
    crates/tools/tests/shared/added.json, which the tests read too."""
    kept = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "crates", "tools", "tests", "shared",
                        "added.json")
    with open(kept, encoding="utf-8") as f:
        return [row["field"] for row in json.load(f)["fields"] if row["tool"] == tool]


def without_added(reply, added):
    """flo2-core's reply with the fields it adds taken off the top: what is left is what reflow2 answers."""
    if isinstance(reply, dict):
        return {k: v for k, v in reply.items() if k not in added}
    return reply


class Reflow2:
    """reflow2 0.105.0 over stdio, on a design held in memory, in a folder of its own that is removed after."""

    def __init__(self, binary, path):
        self.home = tempfile.TemporaryDirectory(prefix="r2-")
        self.p = subprocess.Popen(
            [binary, "--ephemeral"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
            bufsize=1,
            env={**os.environ, "RUST_LOG": "warn", "HOME": self.home.name},
        )
        self.n = 0
        self.rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                                "clientInfo": {"name": "compare-next", "version": "0"}})
        self.rpc("notifications/initialized", {}, notify=True)
        self.call("import_graph", {"path": os.path.abspath(path)})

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
        r = self.rpc("tools/call", {"name": name, "arguments": args})
        if "error" in r or r["result"].get("isError"):
            raise SystemExit(f"reflow2 refused {name}")
        res = r["result"]
        return res.get("structuredContent") or json.loads(res["content"][0]["text"])

    def what_next(self, limit):
        return [self.call("what_next", {}), self.call("what_next", {"limit": limit})]

    def close(self):
        self.p.stdin.close()
        self.p.wait(timeout=60)
        self.home.cleanup()


def without(path, ids, where):
    """The export at `path` with the records `ids` and every link touching them removed, written in `where`."""
    doc = json.load(open(path))
    doc["nodes"] = [n for n in doc["nodes"] if n["node_id"] not in ids]
    doc["edges"] = [e for e in doc["edges"] if e["from_id"] not in ids and e["to_id"] not in ids]
    out = os.path.join(where, "without.json")
    json.dump(doc, open(out, "w"))
    return out


def main():
    if len(sys.argv) < 4:
        print(__doc__)
        return 2
    binary, example, files = sys.argv[1], sys.argv[2], sys.argv[3:]
    differs = False
    added = added_to("what_next")
    for path in files:
        digest = hashlib.sha256(open(path, "rb").read()).hexdigest()[:12]
        ours = json.loads(subprocess.run([example, path], check=True, capture_output=True, text=True).stdout)
        counts = collections.Counter()
        try:
            r2 = Reflow2(binary, path)
            theirs_next = r2.what_next(ours["no_limit"])
            theirs_unclaimed = r2.call("unclaimed_findings", {"change_event_ids": ours["change_events"]})
            theirs_all = r2.call("open_questions", {"budget_chars": ROOM})["items"]
            theirs_by = {who: r2.call("open_questions", {"asked_of": who, "budget_chars": ROOM})["items"]
                         for who in ours["open_questions_by_contributor"]}
            r2.close()
            ours_next = [without_added(ours["what_next"], added), without_added(ours["what_next_whole"], added)]
            if ours_next == theirs_next:
                counts["what_next:match"] += 2
            elif ours["withdrawn_decisions"]:
                with tempfile.TemporaryDirectory(prefix="next-") as where:
                    r2 = Reflow2(binary, without(path, set(ours["withdrawn_decisions"]), where))
                    again = r2.what_next(ours["no_limit"])
                    r2.close()
                for o, t, a in zip(ours_next, theirs_next, again):
                    counts["what_next:" + ("match" if o == t else "explained" if o == a else "differ")] += 1
            else:
                counts["what_next:differ"] += sum(o != t for o, t in zip(ours_next, theirs_next))
                counts["what_next:match"] += sum(o == t for o, t in zip(ours_next, theirs_next))
            counts["unclaimed:" + ("match" if ours["unclaimed_findings"] == theirs_unclaimed else "differ")] += 1
            counts["questions:" + ("match" if ours["open_questions"] == theirs_all else "differ")] += 1
            for who, asked in ours["open_questions_by_contributor"].items():
                counts["questions_to_one:" + ("match" if asked == theirs_by[who] else "differ")] += 1
        except SystemExit as e:
            print(json.dumps({"file": digest, "reflow2": str(e)}))
            differs = True
            continue
        ok = not any(k.endswith(":differ") for k in counts)
        differs |= not ok
        print(json.dumps({
            "file": digest,
            "change_events": len(ours["change_events"]),
            "candidates": ours["unclaimed_findings"]["count"],
            "open_questions": len(ours["open_questions"]),
            "withdrawn_decisions": len(ours["withdrawn_decisions"]),
            "counts": dict(sorted(counts.items())),
            "ok": ok,
        }))
    return 1 if differs else 0


if __name__ == "__main__":
    sys.exit(main())
