#!/usr/bin/env python3
"""Set flo2-core's gap checks beside reflow2 0.105.0's `detect_gaps` on the same design files.

For each export file given: reflow2 0.105.0 imports it into a design held in memory and answers `detect_gaps` with
room for everything; flo2-core's `findings` example imports it and runs the gap checks brought over so far. The two are
compared on the finding names flo2-core's checks can raise.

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

# reflow2's words that flo2-core says otherwise in a finding, each a named difference (interface 10, section 8); kept
# the same as SAID_OTHERWISE in crates/tools/tests/reflow2_findings.rs.
SAID_OTHERWISE = [
    ("One `allocate` call (this capability -> its component)",
     "One `draw_edges` item `allocate` (this capability -> its component)"),
    (" `propose_allocation` mechanises the PERFORMANCE answer only, and clusters capability-to-capability "
     "`DEPENDS_ON`, which most designs have never declared — check it has edges to work with before trusting "
     "it, and `evaluate_allocation` reports `modularity: null` when it has nothing to run on.",
     ""),
    ("Say which element complies (complies_with, carrying the evidence when it was demonstrated), or flag what "
     "does not (violates_rule).",
     "Say which element complies (a `draw_edges` item `complies_with`, carrying the evidence when it was "
     "demonstrated), or flag what does not (a `draw_edges` item `violates_rule`)."),
    ("For each, either complies_with the standard",
     "For each, either a `draw_edges` item `complies_with` to the standard"),
    ("or violates_rule saying what format",
     "or a `draw_edges` item `violates_rule` saying what format"),
    ("constrains with `unit` for a contribution",
     "a `draw_edges` item `constrains` with `unit` for a contribution"),
    ("Record it with add_environment_rule (rule_type `standard`, with `authority`, `reference` and `checker`) "
     "and say the Project complies_with it.",
     "Record it with create_node with type `EnvironmentRule` (rule_type `standard`, with `authority`, "
     "`reference` and `checker`) and say the Project complies with it (a `draw_edges` item `complies_with`)."),
    ("Triage it with set_violation_status: `confirmed`",
     "Triage it by drawing the link again with create_edge, its `status` set and its other properties sent "
     "again: `confirmed`"),
    ("constrains with `source` beside the contribution",
     "a `draw_edges` item `constrains` with `source` beside the contribution"),
    ("and `documents` to the Project",
     "and a `draw_edges` item `documents` to the Project"),
    ("(deploy_to with the true status)",
     "(a `draw_edges` item `deploy_to` with the true status)"),
    (" Until then closure_report reads 'no closure criterion stated' and offers no verdict; it never "
     "closes on silence and never supplies a default.",
     ""),
    (" From then on the design can say the adapter exists and reconcile_artifacts notices when it drifts.",
     ""),
    ("a consumer mirroring this design gets contracts",
     "a consumer of this design gets contracts"),
    ("`export_surface` carries published Interfaces, the artifacts that specify them, published "
     "Requirements and the Project. ",
     ""),
    ("so everything a consumer mirrors is structure",
     "so what it offers a consumer is structure"),
    (" Measured on reflow2 itself 2026-09-22, a real consumer's mirror held 22 nodes and not one "
     "Requirement, Capability or Decision.",
     ""),
    ("with `set_requirement_designation` —",
     "with `create_node` (type `Requirement`, its id, `designation: published`) —"),
    (" (the establish-taxonomy skill)",
     ""),
    ("get_skill and the tool list carry a rule ONLY",
     "get_skill, and describe_schema asked about one tool, carry a rule ONLY"),
    ("(add_design_rule again with the same id)",
     "(create_node with type `DesignRule` and the same id, which keeps what it does not name)"),
    ("adopt, link-artifacts, root-cause, ci-gate —",
     "adopt, link-artifacts, root-cause —"),
    (" or fix the deployment, then reconcile_deployment again.",
     " or fix the deployment."),
    (", or fix the thing under test, then reconcile_verification again.",
     ", or fix the thing under test."),
    ("so release_report answers with an empty manifest and “does",
     "so “does"),
    ("Move each one with `add_component` — its id and `status`",
     "Move each one with `create_node` — type `Component`, its id and `status`"),
    # `add_interface` is not kept: an interface is recorded with `create_node`, its links with `draw_edges` items.
    ('Record it with add_interface plus provides/consumes, or',
     'Record it with create_node (type `Interface`) and the `draw_edges` items `provides` and `consumes`, or'),
    # `contains` is run here only as a `draw_edges` item.
    ('contain it under the Project with `contains` —',
     'contain it under the Project with a `draw_edges` item `contains` —'),
    # `analyze_alternatives` and `collapse_decision` are not kept (the owner's word of 2026-12-13).
    ('Compare them with analyze_alternatives, then collapse_decision to settle it.',
     'Compare them, then settle it: set_decision_status to accepted, and draw OBSOLETES from the chosen alternative to each other one with review_relations.'),
    # The link-ideas skill and `relation_candidates` are not kept (the owner's word of 2026-12-13).
    ('with the link-ideas skill (relation_candidates, then review_relations),',
     'with review_relations,'),
    # `budget_report` is not kept.
    ("budget_report('",
     "The budget of '"),
    ("') = Exceeded:",
     "' reads Exceeded:"),
    # `invalidates` is run here only as a `draw_edges` item.
    ('(the `invalidates` tool)',
     '(a `draw_edges` item `invalidates`)'),
    ('— the `invalidates` tool —',
     '— a `draw_edges` item `invalidates` —'),
    # `set_violation_status` is not kept: the link is written again with `create_edge` (the owner's word of 2026-12-13).
    ('call `set_violation_status` with `status` `rejected` and `resolved_at` (the date it was fixed):',
     'write the VIOLATES_RULE link again with `create_edge`, its `props` carrying `status` `rejected` and `resolved_at` (the date it was fixed) beside every property it already has, since a link written again keeps none it is not given:'),
    ('`set_violation_status` `confirmed` records',
     '`status` `confirmed` written the same way records'),
    # `what_next` is kept and not served yet: it is left out until it is.
    ('(search results, what_next, a hub,',
     '(search results, a hub,'),
    # `constrains` is run here only as a `draw_edges` item.
    ('a Constraint can `constrains` what it binds',
     'a Constraint can CONSTRAIN what it binds'),
    ('and draw `constrains` to what it binds',
     'and join it to what it binds with a `draw_edges` item `constrains`'),
    # `set_artifact_intent`, `set_interface_designation` and `set_interface_spec` are not kept: the property is set with `create_node`.
    ('`set_artifact_intent(audience: consumer)`',
     '`create_node` (type `Artifact`, its id, `audience: consumer`)'),
    ('with set_interface_designation, or',
     'with create_node (type `Interface`, its id, `designation: published`), or'),
    ('published surface, set_interface_designation says so.',
     'published surface, create_node (type `Interface`, its id, `designation: internal`) says so.'),
    ('with set_interface_spec.',
     'with create_node (type `Interface`, its id, and each axis).'),
]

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
