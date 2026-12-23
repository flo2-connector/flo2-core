#!/usr/bin/env python3
"""Set flo2-core's gap checks beside reflow2 0.105.0's `detect_gaps` on the same design files.

For each export file given: reflow2 0.105.0 imports it into a design held in memory and answers `detect_gaps` with
room for everything; flo2-core's `findings` example imports it and runs the gap checks brought over so far. The two are
compared on the finding names flo2-core's checks can raise.

flo2-core's side is the example's own reading, not the tool's reply, so the fields flo2-core adds to the reply of
`detect_gaps` (the list `fields` of crates/tools/tests/shared/added.json) are not compared here. The script reads
that list and holds that reflow2's reply has none of them, as the tests do.

A design with links that do not say how much of a requirement they cover differs in what reads delivered, since flo2-core
reads such a link as not said (the owner's word of 2026-12-23): run this on the copy `say-full.py` makes of it, where
nothing may differ for that.

It prints COUNTS ONLY, never a record's id or words, so it can be run on real designs: for each file, the first 12
hex digits of its SHA-256, how many findings each side has, how many rows are equal field for field (by id, and whether all are in place), how many ids only
one side has, and the names of the findings that differ (names of checks, not of anything in the design). It exits 1
when any row differs.

    python3 -I tools/compare-findings.py <reflow2-mcp 0.105.0> <flo2-core's findings example> <export.json>...

Build the example first: `cargo build --release -p tools --example findings`; it is
`target/release/examples/findings`.
"""

import hashlib
import json
import os
import subprocess
import sys
import tempfile
from collections import Counter

ROOM = 100_000_000


def said_otherwise(*lists):
    """reflow2's words that flo2-core says otherwise, from the one place they are kept, in the order given: the named
    lists of crates/tools/tests/shared/said_otherwise.json, which the tests read too."""
    kept = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "crates", "tools", "tests", "shared",
                        "said_otherwise.json")
    with open(kept, encoding="utf-8") as f:
        held = json.load(f)["lists"]
    return [(pair["theirs"], pair["ours"]) for name in lists for pair in held[name]["pairs"]]


def added_to(tool):
    """The top fields flo2-core adds to the reply of `tool`, from the one place they are kept: the list `fields` of
    crates/tools/tests/shared/added.json, which the tests read too."""
    kept = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "crates", "tools", "tests", "shared",
                        "added.json")
    with open(kept, encoding="utf-8") as f:
        return [row["field"] for row in json.load(f)["fields"] if row["tool"] == tool]


# reflow2's words that flo2-core says otherwise in a finding, each a named difference (interface 10, section 8).
SAID_OTHERWISE = said_otherwise("findings", "the program calls itself flo2-core")

# The names whose rows reflow2's `detect_gaps` marks `parks: true` (`heal::PARKING_READERS`); the mark is the tool's,
# not a check's, and is taken off before rows are compared. Kept the same as PARKS_MARKED in the test.
PARKS_MARKED = {
    "decision_overtaken_by_promotion", "defect_overtaken_by_change", "fix_without_recorded_cause", "open_breach",
    "orphan_node", "prohibition_in_prose", "settled_decision_named_open", "unallocated_component",
    "unlinked_intent", "unreviewed_ideas", "unsatisfied_requirement",
}


def as_flo2_core_says(row):
    row = dict(row)
    marked = row.pop("parks", None) is True
    if marked != (row.get("gap_source") in PARKS_MARKED):
        raise SystemExit("a row's parks mark is not as expected; nothing more is printed about it")
    for field in ("title", "description", "evidence"):
        if isinstance(row.get(field), str):
            for theirs, ours in SAID_OTHERWISE:
                row[field] = row[field].replace(theirs, ours)
    return row


def reflow2_findings(binary, path):
    """detect_gaps of reflow2 0.105.0 after importing `path`, in a folder of its own that is removed after."""
    with tempfile.TemporaryDirectory(prefix="r2-") as home:
        p = subprocess.Popen(
            [binary, "--ephemeral"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
            bufsize=1,
            env={**os.environ, "RUST_LOG": "warn", "HOME": home},
        )
        n = 0

        def rpc(method, params=None, notify=False):
            nonlocal n
            m = {"jsonrpc": "2.0", "method": method}
            if params is not None:
                m["params"] = params
            if not notify:
                n += 1
                m["id"] = n
            p.stdin.write(json.dumps(m) + "\n")
            p.stdin.flush()
            return None if notify else json.loads(p.stdout.readline())

        def call(name, args):
            r = rpc("tools/call", {"name": name, "arguments": args})
            if "error" in r or r["result"].get("isError"):
                raise SystemExit(f"reflow2 refused {name}; nothing more is printed about it")
            res = r["result"]
            return res.get("structuredContent") or json.loads(res["content"][0]["text"])

        rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                           "clientInfo": {"name": "compare-findings", "version": "0"}})
        rpc("notifications/initialized", {}, notify=True)
        call("import_graph", {"path": os.path.abspath(path)})
        reply = call("detect_gaps", {"budget_chars": ROOM})
        p.stdin.close()
        p.wait(timeout=60)
    assert reply["budget"]["detail"] == "full" and reply["budget"]["listed"] == reply["count"]
    assert not [k for k in added_to("detect_gaps") if k in reply], "reflow2's reply holds a field flo2-core adds"
    return reply["items"]


def flo2_core_findings(example, path):
    out = subprocess.run([example, path], check=True, capture_output=True, text=True).stdout
    return json.loads(out)


def row(finding):
    """A finding as reflow2's reply gives it with room for everything: at most 8 affected ids, and how many."""
    r = dict(finding)
    ids = r.get("affected_ids", [])
    r["affected_total"] = len(ids)
    if len(ids) > 8:
        r["affected_withheld"] = len(ids) - 8
        r["affected_ids"] = ids[:8]
    for k in ("description", "evidence"):
        if r.get(k) == "":
            del r[k]
    return r


def main():
    if len(sys.argv) < 4:
        print(__doc__)
        return 2
    binary, example, files = sys.argv[1], sys.argv[2], sys.argv[3:]
    differs = False
    for path in files:
        digest = hashlib.sha256(open(path, "rb").read()).hexdigest()[:12]
        ours = flo2_core_findings(example, path)
        names = set(ours["names_raised"])
        theirs = [as_flo2_core_says(i) for i in reflow2_findings(binary, path) if i["gap_source"] in names]
        mine = [row(f) for f in ours["open"]]
        by_id_theirs = {i["id"]: i for i in theirs}
        by_id_mine = {i["id"]: i for i in mine}
        same = sum(1 for k, v in by_id_mine.items() if by_id_theirs.get(k) == v)
        only_theirs = set(by_id_theirs) - set(by_id_mine)
        only_mine = set(by_id_mine) - set(by_id_theirs)
        unequal = [k for k in set(by_id_mine) & set(by_id_theirs) if by_id_mine[k] != by_id_theirs[k]]
        in_order = [i["id"] for i in theirs] == [i["id"] for i in mine]
        # Rows compared in place too: two findings can share an id (one pair found by both duplicate checks).
        in_place = len(theirs) == len(mine) and all(a == b for a, b in zip(theirs, mine))
        names_off = Counter(
            [by_id_theirs[k]["gap_source"] for k in only_theirs]
            + [by_id_mine[k]["gap_source"] for k in only_mine]
            + [by_id_mine[k]["gap_source"] for k in unequal]
        )
        ok = in_place and not only_theirs and not only_mine and not unequal and not ours["not_computed"]
        differs |= not ok
        print(json.dumps({
            "file": digest,
            "reflow2": len(theirs),
            "flo2_core": len(mine),
            "equal_rows": same,
            "only_reflow2": len(only_theirs),
            "only_flo2_core": len(only_mine),
            "unequal_rows": len(unequal),
            "same_order": in_order,
            "equal_in_place": in_place,
            "not_computed": len(ours["not_computed"]),
            "names_that_differ": dict(sorted(names_off.items())),
            "match": ok,
        }))
    return 1 if differs else 0


if __name__ == "__main__":
    sys.exit(main())
