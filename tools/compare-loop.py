#!/usr/bin/env python3
"""Set flo2-core's `loop_status` beside reflow2 0.105.0's, on the same design files.

For each export file given: flo2-core's `loop` example imports it and prints its answers; reflow2 0.105.0 imports it
into a design held in memory and answers `loop_status` for the whole design and for each contributor, with the same
time and room. Each answer is compared whole, after what flo2-core says otherwise is applied to reflow2's, each a
named difference (interface 10, section 8): the blocks flo2-core does not carry are left out, the program is named as
flo2-core, the session's block and its line are left out of both (each server counts its own calls), the time spent is
left out, the pointers to tools not kept or not served are reworded or left out. What the reasoning owes, and its
line in `next`, are left out of both: crates/tools/tests/reflow2_reasoning.rs compares them whole.

reflow2 also appends to `next` one line for each finding of its blocks on other designs (`received_waiting`,
`cross_design_links`, `upstream_moved`), which flo2-core does not carry: an answer whose every other field is equal, and
whose `next` is reflow2's with only lines left out from the end's own (the lines of `members_unlinked`, which flo2-core
does carry, stand among them), on a reply holding one of those blocks, is counted as `other_designs`, apart.

On a design that holds steps of reasoning, the owner's rules of 2026-12-23 and 24 read some of it otherwise than reflow2
(what counts as delivered, what an accepted decision has withdrawn, a claim more than 64 steps above its ground;
docs/differences-from-reflow2.md): an answer that differs there is counted as `reasoning`, apart, with the fields it differs in. Every other difference counts.

The hints each reply offers are compared with the rest: the example puts on its replies the block stage 9 of the
call path puts on them. reflow2's block is made from its reply's hint fields, and two of them are said otherwise
here: `nudge`, a block flo2-core does not carry, and `next`, whose lines are said as flo2-core says them. Where
reflow2's reply holds `nudge` (each of the thirty in crates/tools/tests/captured/loop_status.json does), or a line
of `next` is said otherwise, its block cannot be flo2-core's and is left out of both, and the answer is counted
under `hints_not_compared`; the crate's tests hold the ranking that makes the block to every block reflow2 gave
(crates/tools/tests/reflow2_hints.rs). A hint to a skill says the size of the
skill's text, and the texts here are not reflow2's: the example prints each skill's size, and reflow2's is said as
flo2-core's.

flo2-core adds a field of its own to `loop_status`'s reply on a design that holds an open increment (interface 10,
section 11). The fields it adds to a tool's reply are read from the one place they are kept, the list `fields` of
crates/tools/tests/shared/added.json, and taken off the top of each answer of flo2-core's before it is compared;
reflow2 gives none of them. The example asks the tool itself, so on such a design the field is there to take off.
Some of them make `clean` false while they are there, and the list says which (`makes_false`; the owner's settled choice
of 2026-12-17, built on 2026-12-24): where flo2-core's answer holds one, `clean` is compared in neither answer, and the
answer is counted under `clean_not_compared`.

A design with a file that only its author is linked to differs in how many defects it has, since flo2-core finds that
such a file serves nothing (the owner's word of 2026-12-23): `compare-defects.py` counts those files, as explained.

A design with links that do not say how much of a requirement they cover differs in what reads delivered, since flo2-core
reads such a link as not said (the owner's word of 2026-12-23): run this on the copy `say-full.py` makes of it, where
nothing may differ for that.

It prints COUNTS ONLY, never a record's id or words, so it can be run on real designs: for each file, the first 12 hex
digits of its SHA-256 and, for each answer, whether it matched or differed, with the names of the fields that differ
(reflow2's field names, never the design's). It exits 1 when any answer differs on a design with no reasoning.

    python3 -I tools/compare-loop.py <reflow2-mcp 0.105.0> <flo2-core's loop example> <export.json>...

Build the example first: `cargo build --release -p tools --example loop`; it is `target/release/examples/loop`.
"""

import collections
import hashlib
import json
import os
import subprocess
import sys
import tempfile

NOT_CARRIED = ["behind_record", "repaired_on_open", "identity_on_open", "search_index_rebuilt_on_open", "auto_export",
               "artifacts", "nudge", "nudge_advisory", "since_export", "since_export_unavailable", "received_waiting",
               "cross_design_links", "upstream_moved", "sync", "record_moved", "unexported",
               "unexported_unavailable", "export_standing", "ahead_of_export", "served_by", "session"]


def said_otherwise(*lists):
    """reflow2's words that flo2-core says otherwise, from the one place they are kept, in the order given: the named
    lists of crates/tools/tests/shared/said_otherwise.json, which the tests read too."""
    kept = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "crates", "tools", "tests", "shared",
                        "said_otherwise.json")
    with open(kept, encoding="utf-8") as f:
        held = json.load(f)["lists"]
    return [(pair["theirs"], pair["ours"]) for name in lists for pair in held[name]["pairs"]]


SAID_OTHERWISE = said_otherwise("loop_status", "the program calls itself flo2-core")


def added_to(tool):
    """The top fields flo2-core adds to the reply of `tool`, from the one place they are kept: the list `fields` of
    crates/tools/tests/shared/added.json, which the tests read too."""
    kept = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "crates", "tools", "tests", "shared",
                        "added.json")
    with open(kept, encoding="utf-8") as f:
        return [row["field"] for row in json.load(f)["fields"] if row["tool"] == tool]


def makes_false(tool, field):
    """The added fields of `tool` that make reflow2's `field` false while they are there, from the same list."""
    kept = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "crates", "tools", "tests", "shared",
                        "added.json")
    with open(kept, encoding="utf-8") as f:
        return [row["field"] for row in json.load(f)["fields"]
                if row["tool"] == tool and row.get("makes_false") == field]


def without_added(reply, added):
    """flo2-core's reply with the fields it adds taken off the top: what is left is what reflow2 answers."""
    if isinstance(reply, dict):
        return {k: v for k, v in reply.items() if k not in added}
    return reply


OTHER_CALL = "loop_status with a larger `time_budget_ms` (no other call computes it)"
SECTION_CALLS = {"confirmation_ledger": OTHER_CALL, "detect_defects": OTHER_CALL}

# reflow2's blocks on other designs, each of whose findings it appends to `next`.
OTHER_DESIGNS = ["received_waiting", "cross_design_links", "upstream_moved"]

# Lines that are about the session or the program, which each server says of itself.
OWN_LINES = ("THIS SESSION:", "THE SERVER ANSWERING THIS", "This server CANNOT TELL", "THE REASONING OWES")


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
                                "clientInfo": {"name": "compare-loop", "version": "0"}})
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


# What reflow2 adds to a pin with no interface to follow: a tool and a skill flo2-core does not have (MIRROR_SURFACE in
# crates/tools/tests/reflow2_pins.rs).
MIRROR_SURFACE = " (`mirror_surface`, the link-projects skill)"


def said_as_here(s):
    for theirs, ours in SAID_OTHERWISE:
        s = s.replace(theirs, ours)
    s = s.replace(MIRROR_SURFACE, "")
    for theirs, ours in SECTION_CALLS.items():
        s = s.replace(f"Call {theirs} on its own", f"Call {ours} on its own")
    return s


def common(v):
    """What both servers say of the design: the blocks of their own and the time left out."""
    v = json.loads(json.dumps(v))
    for k in NOT_CARRIED:
        v.pop(k, None)
    v.get("time_budget", {}).pop("elapsed_ms", None)
    v.pop("reasoning", None)
    v["next"] = [said_as_here(l) for l in v.get("next", []) if not l.startswith(OWN_LINES)]
    if "members_unlinked" in v:
        v["members_unlinked"] = [said_as_here(l) for l in v["members_unlinked"]]
    if isinstance(v.get("lens"), str):
        v["lens"] = said_as_here(v["lens"])
    for nc in v.get("not_computed", []):
        nc["call"] = SECTION_CALLS.get(nc.get("call"), nc.get("call"))
    return v


def hints_comparable(t):
    """Whether reflow2's block of hints can be flo2-core's: its reply holds no `nudge`, and every line of `next` it
    says is said here as it is."""
    return "nudge" not in t and common(t)["next"] == t.get("next", [])


def sizes_as_here(v, sizes):
    """reflow2's reply with each hint to a skill saying the size of the skill's text here."""
    for item in v.get("cues", {}).get("items", []):
        name = item.get("args", {}).get("name")
        if "size_chars" in item and name in sizes:
            item["size_chars"] = sizes[name]
    return v


def differing(a, b):
    return sorted(k for k in set(a) | set(b) if a.get(k) != b.get(k))


def main():
    if len(sys.argv) < 4:
        print(__doc__)
        return 2
    binary, example, files = sys.argv[1], sys.argv[2], sys.argv[3:]
    added = added_to("loop_status")
    not_clean = makes_false("loop_status", "clean")
    differs = False
    for path in files:
        digest = hashlib.sha256(open(path, "rb").read()).hexdigest()[:12]
        ours = json.loads(subprocess.run([example, path], check=True, capture_output=True, text=True).stdout)
        args = {"time_budget_ms": ours["time_ms"], "budget_chars": ours["room"]}
        reasoning = ours["steps_of_reasoning"] > 0
        counts = collections.Counter()
        fields = collections.Counter()
        not_computed = 0
        try:
            r2 = Reflow2(binary, path)
            pairs = [(ours["whole"], r2.call("loop_status", args))]
            for who, reply in ours["by_contributor"].items():
                pairs.append((reply, r2.call("loop_status", {**args, "contributor_id": who})))
            r2.close()
        except SystemExit as e:
            print(json.dumps({"file": digest, "reflow2": str(e)}))
            differs = True
            continue
        for o, t in pairs:
            not_computed += len(o.get("not_computed", [])) + len(t.get("not_computed", []))
            theirs = sizes_as_here(json.loads(json.dumps(t)), ours["skill_sizes"])
            a, b = common(without_added(o, added)), common(theirs)
            if not hints_comparable(t):
                a.pop("cues", None)
                b.pop("cues", None)
                counts["hints_not_compared"] += 1
            if any(o.get(field) for field in not_clean):
                a.pop("clean", None)
                b.pop("clean", None)
                counts["clean_not_compared"] += 1
            if a == b:
                counts["match"] += 1
                continue
            rest = {k: x for k, x in a.items() if k != "next"} == {k: x for k, x in b.items() if k != "next"}
            carried = set(b.get("members_unlinked", []))
            shared = [line for line in a["next"] if line not in carried]
            own = [line for line in b["next"] if line not in carried]
            ending = len(own) > len(shared) and own[:len(shared)] == shared
            if rest and ending and any(t.get(k) for k in OTHER_DESIGNS):
                counts["other_designs"] += 1
                continue
            counts["reasoning" if reasoning else "differ"] += 1
            fields.update(differing(a, b))
        ok = counts["differ"] == 0 and not_computed == 0
        differs |= not ok
        print(json.dumps({
            "file": digest,
            "answers": len(pairs),
            "steps_of_reasoning": ours["steps_of_reasoning"],
            "not_computed": not_computed,
            "counts": dict(sorted(counts.items())),
            "fields_differing": dict(sorted(fields.items())),
            "ok": ok,
        }))
    return 1 if differs else 0


if __name__ == "__main__":
    sys.exit(main())
