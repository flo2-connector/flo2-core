#!/usr/bin/env python3
"""Set flo2-core's open defects beside reflow2 0.105.0's `detect_defects`, on the same design files.

For each export file given: flo2-core's `defects` example imports it and runs the defect checks,
printing the open defects; reflow2 0.105.0 imports it into a design held in memory and answers `detect_defects`. The
rows of the kinds brought over are compared whole (id, kind, severity, words, records, hubs, repair), reflow2's
repair put back on each row from the one it sends per kind, and its parking sentence read as flo2-core gives it
(crates/tools/tests/shared/parks_held.rs). Two rows can share an id, so they are compared as two collections.

Counted apart as EXPLAINED, because in a line of reasoning
the owner's rules of 2026-12-23 and 24 read some of it otherwise (what counts as delivered, what an accepted decision
has withdrawn, a claim more than 64 steps above its ground; docs/differences-from-reflow2.md): a row only
flo2-core gives, of a contradiction or a set-up not followed through, that names a record in a line of reasoning; and a
row only reflow2 gives, of a single point of failure in one. Each such row of the captured designs is named one by one in
`checks`' own tests. Explained too is a row only flo2-core gives of a file that
nothing says the purpose of, when it is linked to its author: reflow2 counts that link as one that says it (the owner's
word of 2026-12-23). Every other difference counts.

It prints COUNTS ONLY, never a record's id or words, so it can be run on real designs: for each file, the first 12 hex
digits of its SHA-256, the rows each side gives, how many match, how many are explained, and how many differ, by kind.
It exits 1 when any row differs unexplained.

    python3 -I tools/compare-defects.py <reflow2-mcp 0.105.0> <flo2-core's defects example> <export.json>...

Build the example first: `cargo build --release -p tools --example defects`; it is
`target/release/examples/defects`.
"""

import collections
import hashlib
import json
import os
import subprocess
import sys
import tempfile


def said_otherwise(*lists):
    """reflow2's words that flo2-core says otherwise, from the one place they are kept, in the order given: the named
    lists of crates/tools/tests/shared/said_otherwise.json, which the tests read too."""
    kept = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "crates", "tools", "tests", "shared",
                        "said_otherwise.json")
    with open(kept, encoding="utf-8") as f:
        held = json.load(f)["lists"]
    return [(pair["theirs"], pair["ours"]) for name in lists for pair in held[name]["pairs"]]


PARKS_HELD = said_otherwise("parks_held")
A_FILE_AND_ITS_AUTHOR = said_otherwise("a file and its author")
KINDS_THAT_READ_REASONING = {"contradiction", "unresolved_setup"}
# The words of a single point of failure in a line of reasoning, which the owner's rules can leave out here.
REASONING_SINGLE_POINT = "every line of reasoning concluding "
# Room for every row whole: with less, reflow2 shortens the words of its rows to fit, and they no longer compare.
ROOM = 100_000_000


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
                                "clientInfo": {"name": "compare-defects", "version": "0"}})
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

    def close(self):
        self.p.stdin.close()
        self.p.wait(timeout=60)
        self.home.cleanup()


def canon(row):
    return json.dumps(row, sort_keys=True, ensure_ascii=False)


def main():
    if len(sys.argv) < 4:
        print(__doc__)
        return 2
    binary, example, files = sys.argv[1], sys.argv[2], sys.argv[3:]
    differs = False
    for path in files:
        digest = hashlib.sha256(open(path, "rb").read()).hexdigest()[:12]
        ours = json.loads(subprocess.run([example, path], check=True, capture_output=True, text=True).stdout)
        kinds = set(ours["categories"])
        try:
            r2 = Reflow2(binary, path)
            reply = r2.call("detect_defects", {"budget_chars": ROOM})
            r2.close()
        except SystemExit as e:
            print(json.dumps({"file": digest, "reflow2": str(e)}))
            differs = True
            continue
        per_kind = reply.get("repair_is_a_judgement") or {}
        theirs = []
        for row in reply["defects"]:
            if row["category"] not in kinds:
                continue
            row = dict(row)
            # Only on a row offering no fix: no row of reflow2's has both, and one kind can mix the two.
            if "repair_is_a_judgement" not in row and row.get("suggested_fix_type") is None \
                    and row["category"] in per_kind:
                row["repair_is_a_judgement"] = per_kind[row["category"]]
            if isinstance(row.get("repair_is_a_judgement"), str):
                for reflow2s, flo2s in PARKS_HELD:
                    row["repair_is_a_judgement"] = row["repair_is_a_judgement"].replace(reflow2s, flo2s)
            for reflow2s, flo2s in A_FILE_AND_ITS_AUTHOR:
                row["message"] = row["message"].replace(reflow2s, flo2s)
            theirs.append(row)
        reasoning = {}
        mine = []
        for row in ours["defects"]:
            touches = row.pop("touches_reasoning")
            reasoning[canon(row)] = touches
            mine.append(row)
        a = collections.Counter(canon(r) for r in mine)
        b = collections.Counter(canon(r) for r in theirs)
        matched = sum((a & b).values())
        with open(path, encoding="utf-8") as f:
            authored = {e["from_id"] for e in json.load(f)["edges"] if e["edge_type"] == "AUTHORED_BY"}
        explained = 0
        unexplained = collections.Counter()
        for c, n in (a - b).items():
            row = json.loads(c)
            kind = row["category"]
            of_a_file = kind == "orphan_node" and row["message"].startswith("Artifact ")
            if kind in KINDS_THAT_READ_REASONING and reasoning[c] or of_a_file and authored.issuperset(row["affected_ids"]):
                explained += n
            else:
                unexplained["ours_only:" + kind] += n
        for c, n in (b - a).items():
            row = json.loads(c)
            if row["category"] == "single_point_of_failure" and row["message"].startswith(REASONING_SINGLE_POINT):
                explained += n
            else:
                unexplained["theirs_only:" + row["category"]] += n
        ok = not unexplained and not ours["not_computed"]
        differs |= not ok
        print(json.dumps({
            "file": digest,
            "ours": len(mine),
            "theirs": len(theirs),
            "match": matched,
            "explained": explained,
            "differ": dict(sorted(unexplained.items())),
            "not_computed": len(ours["not_computed"]),
            "ok": ok,
        }))
    return 1 if differs else 0


if __name__ == "__main__":
    sys.exit(main())
