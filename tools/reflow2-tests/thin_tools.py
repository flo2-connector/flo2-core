#!/usr/bin/env python3
"""Make crates/tools/tests/captured/thin_tools.json: what reflow2 0.105.0 answers to calls of the tools the earlier
captures were thin on.

    python3 tools/reflow2-tests/thin_tools.py <the reflow2-mcp 0.105.0 program>

Each tool's ordinary use, each argument that changes its answer, an empty design, and the refusals a client can cause;
then, for every kept tool, what it says of arguments of the wrong type, of values outside their lists and of items with
nothing in them; a null for each field of each constructor; tools there are not; and a program started for reading only.
"""

import json
import sys
from pathlib import Path

from program import Folder, Session, as_kept, written
from reflow2_source import CAPTURED, REPOSITORY

ABOUT = (
    "What reflow2 0.105.0 answered on 2026-12-22 to calls of the tools the earlier captures were "
    "thin on (tools/reflow2-tests/thin_tools.py): each tool's ordinary use, each argument that "
    "changes its answer, an empty design, and the refusals a client can cause. A design starts from "
    "`export`, a document of the test's own, or empty. Each answer is the protocol's own, `result` "
    "or `error`; the text beside the data, which reflow2 shapes by the client, is left out, and so "
    "are the texts of the skills and of the instructions and a tool's published schema in "
    "`find_tools`."
)


def record(record_type, id, **properties):
    return {"node_type": record_type, "node_id": id, "properties": properties}


def link(link_type, start, end, **properties):
    return {"edge_type": link_type, "from_id": start, "to_id": end, "properties": properties}


WORK = [
    record("Project", "proj:mill", name="The water mill", description="A made-up mill."),
    record("Contributor", "who:ann", name="Ann", kind="person"),
    record("Contributor", "who:bo", name="Bo", kind="person"),
    record("Contributor", "who:bot", name="An agent", kind="automated_agent"),
    record(
        "Requirement",
        "req:grind",
        name="The mill grinds flour",
        statement="The mill grinds forty kilos of flour an hour.",
        status="accepted",
    ),
    record(
        "Requirement",
        "req:stop",
        name="The wheel stops on demand",
        statement="The wheel stops within ten seconds of the lever.",
    ),
    record(
        "Requirement",
        "req:lever",
        name="The lever is in reach",
        statement="One person reaches the lever from the stone floor.",
    ),
    record(
        "Requirement",
        "req:quiet",
        name="The mill is quiet at night",
        statement="No gear turns after nine in the evening.",
    ),
    record(
        "Capability",
        "cap:grind",
        name="Grind grain",
        description="Two stones turn against each other.",
        status="planned",
    ),
    record(
        "Capability",
        "cap:brake",
        name="Brake the wheel",
        description="A shoe presses the rim.",
        status="in_progress",
    ),
    record("Component", "comp:stones", name="The stones", purpose="Turns grain to flour."),
    record(
        "Decision",
        "dec:stone",
        name="Granite stones",
        decision="The stones are granite.",
        status="accepted",
    ),
    record(
        "Decision",
        "dec:gear",
        name="Oak or iron gears",
        decision="Which the gears are made of.",
        status="proposed",
    ),
    record(
        "Decision", "dec:oak", name="Oak gears", decision="The gears are oak.", status="proposed"
    ),
    record(
        "Artifact",
        "art:drawing",
        name="The drawing of the wheel",
        artifact_type="document",
        location="wheel.svg",
    ),
    record(
        "Artifact",
        "art:plan",
        name="The plan of the floor",
        artifact_type="document",
        location="floor.svg",
        status="verified",
    ),
    record(
        "Verification", "ver:turn", name="The wheel turns by hand", method="test", status="passing"
    ),
    record(
        "DesignEpoch",
        "ep:one",
        name="The wheel turns",
        epoch_type="milestone",
        sequence=1,
        status="arrived",
    ),
    record(
        "DesignEpoch",
        "ep:two",
        name="The stones grind",
        epoch_type="milestone",
        sequence=2,
        status="planned",
    ),
    record(
        "DesignEpoch",
        "ep:shut",
        name="The dam",
        epoch_type="milestone",
        sequence=3,
        status="dropped",
        closed_because="No room for one.",
    ),
    record("Release", "rel:first", name="First flour", version="1", status="planned"),
    record(
        "TemporalFact",
        "fact:slip",
        name="The belt slips when wet",
        fact_type="defect",
        subject_id="cap:grind",
        statement="The belt slips when it is wet.",
    ),
    record(
        "TemporalFact",
        "fact:creak",
        name="The axle creaks",
        fact_type="observation",
        subject_id="comp:stones",
        statement="The axle creaks in frost.",
    ),
    record(
        "ChangeEvent",
        "chg:belt",
        name="A dry belt",
        change_type="defect_fix",
        summary="The belt runs under a roof.",
        detected_at="2026-12-01",
    ),
    record(
        "ChangeEvent",
        "chg:brake",
        name="A wider shoe",
        change_type="refactor",
        summary="The shoe is wider.",
        detected_at="2026-12-02",
    ),
]
LINKS = [
    link("SATISFIES", "cap:grind", "req:grind"),
    link("SATISFIES", "cap:brake", "req:stop"),
    link("DECOMPOSES", "req:stop", "req:lever"),
    link("ALLOCATED_TO", "cap:grind", "comp:stones"),
    link("GOVERNED_BY", "cap:grind", "dec:stone"),
    link("SCHEDULED_FOR", "req:quiet", "ep:two"),
    link("SCHEDULED_FOR", "cap:brake", "ep:two"),
    link("REALIZES", "art:plan", "comp:stones", completeness="complete", conformance="verified"),
    link("HAS_TEMPORAL_FACT", "cap:grind", "fact:slip"),
    link("HAS_TEMPORAL_FACT", "comp:stones", "fact:creak"),
    link("CHANGED", "chg:belt", "cap:grind", action="modified"),
    link("CHANGED", "chg:brake", "cap:brake", action="modified"),
    link("AT_EPOCH", "rel:first", "ep:two"),
    link("PRECEDES", "ep:one", "ep:two"),
]
MILL = {"nodes": WORK, "edges": LINKS}
DESIGNS = []


class Design:
    """A design asked, in order: `design(label, tool, **arguments)`, or `raw` where an argument's name is one of these."""

    def __init__(s, key, export=None):
        s.d = {"key": key, "export": export, "calls": []}
        DESIGNS.append(s.d)

    def raw(s, label, tool, a):
        s.d["calls"].append({"label": label, "tool": tool, "args": a})
        return s

    def __call__(s, label, tool, **a):
        s.d["calls"].append({"label": label, "tool": tool, "args": a})
        return s


def refusals(c, tool, good, needed):
    c(f"{tool}: nothing sent", tool)
    c(f"{tool}: an argument it does not take", tool, **good, colour="green")
    for k in needed:
        if k in good:
            g = dict(good)
            g[k] = 7
            c(f"{tool}: {k} is a number", tool, **g)
            g = dict(good)
            g[k] = None
            c(f"{tool}: {k} is null", tool, **g)
    c(f"{tool}: echo is no value of it", tool, **good, echo="loud")


read = lambda c, i, label=None: c(label or f"{i} read back", "get_node", id=i, include_edges=True)
c = Design("one property of a record", MILL)
for l in ("derived", "decomposed", "original"):
    c(f"lineage {l}", "set_requirement_lineage", requirement_id="req:quiet", lineage=l)
c("lineage as it is", "set_requirement_lineage", requirement_id="req:quiet", lineage="original")
c(
    "lineage, the record whole",
    "set_requirement_lineage",
    requirement_id="req:lever",
    lineage="decomposed",
    echo="node",
)
c(
    "lineage of a record that is not there",
    "set_requirement_lineage",
    requirement_id="req:none",
    lineage="derived",
)
c(
    "lineage of a capability",
    "set_requirement_lineage",
    requirement_id="cap:grind",
    lineage="derived",
)
c("lineage of an empty id", "set_requirement_lineage", requirement_id="", lineage="derived")
c(
    "lineage outside the list",
    "set_requirement_lineage",
    requirement_id="req:quiet",
    lineage="borrowed",
)
refusals(
    c,
    "set_requirement_lineage",
    {"requirement_id": "req:quiet", "lineage": "derived"},
    ["requirement_id", "lineage"],
)
read(c, "req:quiet")
for t in (
    "reliability",
    "performance",
    "maintainability",
    "security",
    "scalability",
    "observability",
    "testability",
    "coupling",
    "maturity",
):
    c(f"target {t}", "set_quality_target", decision_id="dec:gear", quality_target=t)
c("target as it is", "set_quality_target", decision_id="dec:gear", quality_target="maturity")
c(
    "target on an accepted decision",
    "set_quality_target",
    decision_id="dec:stone",
    quality_target="performance",
    echo="node",
)
c(
    "target on a decision that is not there",
    "set_quality_target",
    decision_id="dec:none",
    quality_target="security",
)
c(
    "target on a requirement",
    "set_quality_target",
    decision_id="req:quiet",
    quality_target="security",
)
refusals(
    c,
    "set_quality_target",
    {"decision_id": "dec:gear", "quality_target": "coupling"},
    ["decision_id", "quality_target"],
)
read(c, "dec:gear")
for s in ("in_progress", "realized", "verified", "planned"):
    c(f"capability {s}", "set_capability_status", capability_id="cap:grind", status=s)
c("capability as it is", "set_capability_status", capability_id="cap:grind", status="planned")
c(
    "capability, the record whole",
    "set_capability_status",
    capability_id="cap:brake",
    status="realized",
    echo="node",
)
c(
    "capability that is not there",
    "set_capability_status",
    capability_id="cap:none",
    status="realized",
)
c(
    "a component as a capability",
    "set_capability_status",
    capability_id="comp:stones",
    status="realized",
)
refusals(
    c,
    "set_capability_status",
    {"capability_id": "cap:grind", "status": "realized"},
    ["capability_id", "status"],
)
read(c, "cap:brake")
c = Design("a requirement settled", MILL)
c(
    "accepted with nobody named",
    "set_requirement_status",
    requirement_id="req:stop",
    status="accepted",
)
c(
    "accepted by a name nobody has",
    "set_requirement_status",
    requirement_id="req:stop",
    status="accepted",
    approver="who:none",
)
c(
    "accepted by a name and not an id",
    "set_requirement_status",
    requirement_id="req:stop",
    status="accepted",
    approver="Ann",
)
c(
    "accepted by an agent",
    "set_requirement_status",
    requirement_id="req:quiet",
    status="accepted",
    approver="who:bot",
)
c(
    "accepted by the owner, on a day",
    "set_requirement_status",
    requirement_id="req:stop",
    status="accepted",
    approver="who:ann",
    acted_at="2026-12-01",
)
read(c, "req:stop", "the signature")
c(
    "accepted again",
    "set_requirement_status",
    requirement_id="req:stop",
    status="accepted",
    approver="who:bo",
)
for s in ("deferred", "dropped", "met", "proposed"):
    c(
        f"{s} by the owner",
        "set_requirement_status",
        requirement_id="req:lever",
        status=s,
        approver="who:ann",
    )
c(
    "dropped with nobody named",
    "set_requirement_status",
    requirement_id="req:quiet",
    status="dropped",
)
c("met with nobody named", "set_requirement_status", requirement_id="req:grind", status="met")
c(
    "proposed with nobody named",
    "set_requirement_status",
    requirement_id="req:grind",
    status="proposed",
)
c(
    "a requirement that is not there",
    "set_requirement_status",
    requirement_id="req:none",
    status="accepted",
    approver="who:ann",
)
c(
    "a decision as a requirement",
    "set_requirement_status",
    requirement_id="dec:gear",
    status="accepted",
    approver="who:ann",
)
c(
    "a day that is no day",
    "set_requirement_status",
    requirement_id="req:quiet",
    status="accepted",
    approver="who:ann",
    acted_at="soon",
)
c(
    "the record whole",
    "set_requirement_status",
    requirement_id="req:grind",
    status="accepted",
    approver="who:bo",
    echo="node",
)
refusals(
    c,
    "set_requirement_status",
    {"requirement_id": "req:grind", "status": "accepted"},
    ["requirement_id", "status"],
)
read(c, "req:lever", "every signature")
c = Design("a decision settled", MILL)
c("accepted with nobody named", "set_decision_status", decision_id="dec:gear", status="accepted")
c(
    "deferred by the owner",
    "set_decision_status",
    decision_id="dec:gear",
    status="deferred",
    approver="who:ann",
)
c("back to proposed", "set_decision_status", decision_id="dec:gear", status="proposed")
c("contested", "set_decision_status", decision_id="dec:oak", status="contested")
c(
    "accepted, with what was chosen and a new name",
    "set_decision_status",
    decision_id="dec:gear",
    status="accepted",
    approver="who:ann",
    acted_at="2026-12-01",
    chose="Oak, since the smith is far away.",
    name="Oak gears it is",
)
read(c, "dec:gear")
c(
    "accepted already",
    "set_decision_status",
    decision_id="dec:gear",
    status="accepted",
    approver="who:ann",
)
c("rejected", "set_decision_status", decision_id="dec:oak", status="rejected")
c("superseded", "set_decision_status", decision_id="dec:stone", status="superseded")
c(
    "an empty name",
    "set_decision_status",
    decision_id="dec:stone",
    status="accepted",
    approver="who:ann",
    name="",
)
c(
    "chosen on a decision still open",
    "set_decision_status",
    decision_id="dec:oak",
    status="proposed",
    chose="Nothing yet.",
)
c(
    "a decision that is not there",
    "set_decision_status",
    decision_id="dec:none",
    status="accepted",
    approver="who:ann",
)
refusals(
    c,
    "set_decision_status",
    {"decision_id": "dec:oak", "status": "accepted"},
    ["decision_id", "status"],
)
LATER = {"reflow2_version": "9.0.0", "schema_version": 99, "node_types": 28, "edge_types": 71}
SMALL = {
    "graph_id": "1234567890abcdef",
    "nodes": [
        record("Requirement", "req:in", name="Brought in", statement="This came from a file."),
        record("Capability", "cap:in", name="Came along", description="It came with it."),
    ],
    "edges": [link("SATISFIES", "cap:in", "req:in")],
}
c = Design("a design brought in")
c("an empty design written out", "export_graph")
c("looked at first", "import_graph", document=SMALL, check_only=True)
c("nothing was written", "scan_nodes", node_type="Requirement")
c("brought in", "import_graph", document=SMALL)
c("written out", "export_graph")
c("the same again", "import_graph", document=SMALL)
MORE = json.loads(json.dumps(SMALL))
MORE["nodes"][0]["properties"]["statement"] = "This came from another file."
MORE["nodes"].append(
    record(
        "Requirement",
        "req:new",
        name="New",
        statement="Only the second file has this.",
        status="accepted",
    )
)
c("only what is new, looked at", "import_graph", document=MORE, add_only=True, check_only=True)
c("only what is new", "import_graph", document=MORE, add_only=True)
c("only proposals", "import_graph", document=MORE, proposals_only=True)
ONLY = {
    "nodes": [
        record("Requirement", "req:third", name="Third", statement="A third thing is wanted.")
    ],
    "edges": [],
}
c("only what is new, all of it new", "import_graph", document=ONLY, add_only=True)
ONLY2 = {
    "nodes": [
        record("Requirement", "req:fourth", name="Fourth", statement="A fourth thing is wanted.")
    ],
    "edges": [],
}
c("only proposals, all of them so", "import_graph", document=ONLY2, proposals_only=True)
c("put together", "import_graph", document=MORE, merge=True)
c("put in place", "import_graph", document=MORE)
c("written out after", "export_graph")
c("written out with the stamps", "export_graph", stamps=True)
c("no document and no path", "import_graph")
c("both", "import_graph", document=SMALL, path="x.json")
c("a document that is a list", "import_graph", document=[1])
c("a document with nothing in it", "import_graph", document={})
c("a document with no records", "import_graph", document={"nodes": [], "edges": []})
c(
    "a type there is not",
    "import_graph",
    document={"nodes": [record("Gadget", "g:1", name="A gadget")], "edges": []},
)
c(
    "a link with no end",
    "import_graph",
    document={
        "nodes": [record("Requirement", "req:solo", name="Alone", statement="It is alone.")],
        "edges": [link("SATISFIES", "cap:gone", "req:solo")],
    },
)
c(
    "a required property left out",
    "import_graph",
    document={"nodes": [record("Requirement", "req:bare", name="Bare")], "edges": []},
)
c(
    "a value outside its list",
    "import_graph",
    document={
        "nodes": [
            record(
                "Requirement",
                "req:odd",
                name="Odd",
                statement="Its status is odd.",
                status="wished",
            )
        ],
        "edges": [],
    },
)
c("from a later program", "import_graph", document=dict(SMALL, stamp=LATER))
c(
    "from a later program, on purpose",
    "import_graph",
    document=dict(SMALL, stamp=LATER),
    accept_newer=True,
)
c("a file that is not there", "import_graph", path="no/such/file.json")
c("an argument it does not take", "import_graph", document=SMALL, force=True)
c("written out with an argument it does not take", "export_graph", format="yaml")
c("stamps that are words", "export_graph", stamps="yes")
LINE = {
    "nodes": [
        record("Requirement", "req:holds", name="It holds", statement="The dam holds the water."),
        record(
            "Constraint",
            "con:thick",
            name="It is thick",
            statement="The dam is three metres thick.",
        ),
        record("Inference", "inf:step", name="Thick, so it holds", rule="all"),
    ],
    "edges": [
        link("PREMISE_OF", "con:thick", "inf:step"),
        link("CONCLUDES", "inf:step", "req:holds"),
    ],
}
c("a line of reasoning, looked at first", "import_graph", document=LINE, check_only=True)
c("a line of reasoning brought in", "import_graph", document=LINE)
c("a type there is not", "scan_nodes", node_type="Gizmo")

c = Design("a design written out whole", MILL)
c("written out", "export_graph")
c("with the stamps", "export_graph", stamps=True)
c = Design("plans and releases", MILL)
c("a plan", "plan_epoch", id="ep:new", name="The roof is on", epoch_type="milestone", sequence=4)
c("the plan revised", "plan_epoch", id="ep:new", description="Before the snow.")
c(
    "a plan with every field",
    "plan_epoch",
    id="ep:full",
    name="Bread is sold",
    description="At the gate.",
    epoch_type="release_cut",
    sequence=5,
    checksum="sha256:ab",
)
c("a plan with no sequence", "plan_epoch", id="ep:loose", name="Some day")
c("a plan of an id with no name", "plan_epoch", id="ep:bare")
c("a plan over one that arrived", "plan_epoch", id="ep:one", description="It turned.")
c(
    "a plan of a kind there is not",
    "plan_epoch",
    id="ep:odd",
    name="Odd",
    epoch_type="party",
    sequence=9,
)
c("the sequence taken", "plan_epoch", id="ep:twin", name="Twin", epoch_type="milestone", sequence=2)
c("the record whole", "plan_epoch", id="ep:new", name="The roof is on", echo="node")
refusals(c, "plan_epoch", {"id": "ep:new"}, ["id"])
c(
    "a moment",
    "add_epoch",
    id="ep:now",
    name="Frost",
    epoch_type="revision",
    sequence=6,
    status="arrived",
)
c("a planned one arrives", "add_epoch", id="ep:two", status="arrived")
c("one set aside arrives", "add_epoch", id="ep:shut", status="arrived")
c("one set aside is planned again", "add_epoch", id="ep:shut", status="planned")
c("a moment with no sequence", "add_epoch", id="ep:odd", name="Odd")
refusals(c, "add_epoch", {"id": "ep:now"}, ["id"])
c(
    "a release",
    "add_release",
    id="rel:new",
    name="Bread",
    version="2",
    unit_type="package",
    status="built",
    description="A dozen loaves.",
)
c("revised", "add_release", id="rel:new", status="deployed")
c("with no name", "add_release", id="rel:bare")
c("of a kind there is not", "add_release", id="rel:odd", name="Odd", unit_type="crate")
c("of an id another type holds", "add_release", id="ep:one", name="Taken")
c("the release whole", "add_release", id="rel:first", version="1.1", echo="node")
refusals(c, "add_release", {"id": "rel:new"}, ["id"])
c("what a release could hold", "release_includes_all", release_id="rel:first")
c("all but one", "release_includes_all", release_id="rel:first", exclude=["art:drawing"])
c("all but a function", "release_includes_all", release_id="rel:first", exclude=["cap:brake"])
c(
    "all but one that is not there",
    "release_includes_all",
    release_id="rel:first",
    exclude=["cap:none"],
)
c("put in", "release_includes_all", release_id="rel:first", apply=True)
read(c, "rel:first")
c("put in again", "release_includes_all", release_id="rel:first", apply=True)
c("a release that is not there", "release_includes_all", release_id="rel:none")
refusals(c, "release_includes_all", {"release_id": "rel:first"}, ["release_id"])
c = Design("links and signatures", MILL)
c("a file realizes a function", "realizes", artifact_id="art:drawing", target_id="cap:brake")
c(
    "as a stub, reviewed",
    "realizes",
    artifact_id="art:drawing",
    target_id="cap:brake",
    completeness="stub",
    conformance="reviewed",
)
c("drawn again bare", "realizes", artifact_id="art:drawing", target_id="cap:brake")
c(
    "a part, its type said",
    "realizes",
    artifact_id="art:drawing",
    target_id="comp:stones",
    target_type="Component",
)
c(
    "the wrong type said",
    "realizes",
    artifact_id="art:drawing",
    target_id="comp:stones",
    target_type="Capability",
)
c("a target that is not there", "realizes", artifact_id="art:drawing", target_id="cap:none")
c("a file that is not there", "realizes", artifact_id="art:none", target_id="cap:brake")
c("the link whole", "realizes", artifact_id="art:plan", target_id="cap:grind", echo="node")
refusals(
    c,
    "realizes",
    {"artifact_id": "art:plan", "target_id": "cap:grind"},
    ["artifact_id", "target_id"],
)
read(c, "art:drawing")
c("an author", "authored_by", from_id="req:quiet", contributor_id="who:bo")
c(
    "a reviewer, on a day",
    "authored_by",
    from_id="req:quiet",
    contributor_id="who:bo",
    role="reviewer",
    acted_at="2026-12-01",
)
c("an approver", "authored_by", from_id="dec:oak", contributor_id="who:ann", role="approver")
c(
    "an approver of a file",
    "authored_by",
    from_id="art:plan",
    contributor_id="who:ann",
    role="approver",
)
c("nobody by that id", "authored_by", from_id="req:quiet", contributor_id="who:none")
refusals(
    c,
    "authored_by",
    {"from_id": "req:quiet", "contributor_id": "who:ann"},
    ["from_id", "contributor_id"],
)
read(c, "req:quiet")
c("governed", "governed_by", from_id="req:quiet", to_id="dec:gear")
c(
    "parked, with a note",
    "governed_by",
    from_id="req:quiet",
    to_id="dec:stone",
    ruling="parks",
    note="Until spring.",
)
c("held", "governed_by", from_id="cap:brake", to_id="dec:stone", ruling="held")
c("by a requirement", "governed_by", from_id="cap:brake", to_id="req:stop")
refusals(c, "governed_by", {"from_id": "cap:brake", "to_id": "dec:stone"}, ["from_id", "to_id"])
c("what two changes answer", "unclaimed_findings", change_event_ids=["chg:belt", "chg:brake"])
c("one change", "unclaimed_findings", change_event_ids=["chg:brake"])
c("no change", "unclaimed_findings", change_event_ids=[])
c("a change that is not there", "unclaimed_findings", change_event_ids=["chg:none"])
c("changes that are one word", "unclaimed_findings", change_event_ids="chg:belt")
refusals(c, "unclaimed_findings", {"change_event_ids": ["chg:belt"]}, ["change_event_ids"])
for key, ex in (("finding, on a design", MILL), ("finding, on an empty design", None)):
    c = Design(key, ex)
    for q in (
        "accept a requirement",
        "close an increment",
        "which file is out of date",
        "SATISFIES",
        "xyzzy",
        "",
    ):
        c(f"tools for {q!r}", "find_tools", query=q)
    c("three tools", "find_tools", query="write a decision down", limit=3)
    c("no tools", "find_tools", query="write a decision down", limit=0)
    c("a limit that is a word", "find_tools", query="x", limit="few")
    refusals(c, "find_tools", {"query": "plan"}, ["query"])
    for q in ("wheel", "flour stones", "xyzzy"):
        c(f"records for {q!r}", "search_design", query=q)
    c("of one type", "search_design", query="wheel", node_type="Artifact")
    c("of a type there is not", "search_design", query="wheel", node_type="Gadget")
    c("two at most", "search_design", query="the", limit=2)
    c("of a type", "scan_nodes", node_type="Decision")
    c("of a type, in brief", "scan_nodes", node_type="Requirement", brief=True)
    c("a page", "scan_nodes", node_type="Requirement", limit=2, offset=1)
    c("past the end", "scan_nodes", node_type="Requirement", offset=50)
    c("a record", "get_node", id="req:quiet")
    c("no such record", "get_node", id="req:none")
    refusals(c, "scan_nodes", {"node_type": "Decision"}, ["node_type"])
    refusals(c, "search_design", {"query": "wheel"}, ["query"])
    c("what next", "what_next")
    c("one of what is next", "what_next", limit=1)
    refusals(c, "what_next", {}, [])
    c("the questions", "open_questions")
    c("one person's", "open_questions", asked_of="who:ann")
    refusals(c, "open_questions", {}, [])
    c("who this is", "design_identity")
    refusals(c, "design_identity", {}, [])
c = Design("claims", MILL)
c("a seat", "mint_seat")
c("another seat", "mint_seat")
c("a seat with an argument", "mint_seat", who="me")
c("a seat, echoed", "mint_seat", echo="node")
c(
    "claimed under a seat",
    "claim_region",
    contributor_id="who:ann",
    seed_id="cap:grind",
    seat="agent-7",
)
c("let go", "release_claim", contributor_id="who:ann", seed_id="cap:grind")
c("let go again", "release_claim", contributor_id="who:ann", seed_id="cap:grind")
c("by nobody", "release_claim", contributor_id="who:none", seed_id="cap:grind")
refusals(
    c,
    "release_claim",
    {"contributor_id": "who:ann", "seed_id": "cap:grind"},
    ["contributor_id", "seed_id"],
)
c = Design("an empty design")
for t in (
    "graph_report",
    "loop_status",
    "detect_gaps",
    "arrival_delta",
    "closure_report",
    "choices_in_doubt",
    "repair_report",
    "what_next",
    "open_questions",
    "upstream_status",
    "coverage_report",
    "propagate_from",
    "gap_to_prompt",
    "snapshot_before_change",
    "close_increment",
    "reconcile_artifacts",
    "reconcile_verification",
    "acknowledge_gaps",
    "answer_question",
    "ask_question",
    "create_edges",
    "draw_edges",
    "create_nodes",
    "delete_edge",
    "delete_node",
    "replace_text",
    "record_finding",
    "review_relations",
    "set_artifact_checksums",
    "set_closure_criterion",
    "set_interface_spec",
    "set_verification_status",
    "link_artifact",
    "get_instructions",
    "get_skill",
    "describe_schema",
    "external_dependency",
    "receive_from_design",
    "send_to_design",
):
    c(f"{t}: nothing sent", t)
    c(f"{t}: an argument it does not take", t, colour="green")
L = json.loads((REPOSITORY / "crates/tools/list.json").read_text())["tools"]
# The one argument of reflow2's that flo2-core does not take: what is said of its type is not asked.
NOT_TAKEN = ("reasoning_report", "map")
c = Design("what each tool refuses of its arguments")
for t in L:
    s = t["inputSchema"]
    p = {k: v for k, v in s.get("properties", {}).items() if (t["name"], k) != NOT_TAKEN}
    defs = s.get("$defs", {})

    def types(v):
        x = v.get("type")
        x = x if isinstance(x, list) else [x]
        return [y for y in x + [z.get("type") for z in v.get("anyOf", [])] if y]

    wrong = {k: 7 if "string" in types(v) or v.get("enum") else "words" for k, v in p.items()}
    if wrong:
        c.raw(f"{t['name']}: every argument of the wrong type", t["name"], dict(wrong, colour=1))
    enum = {
        k: "none of them"
        for k, v in p.items()
        if v.get("enum") and "string" in (types(v) or ["string"])
    }
    if enum:
        c(f"{t['name']}: values outside their lists", t["name"], **enum)
    items = [
        k
        for k, v in p.items()
        if "array" in types(v)
        and ("$ref" in v.get("items", {}) or v.get("items", {}).get("type") == "object")
    ]
    if items:
        c.raw(f"{t['name']}: an item with nothing in it", t["name"], {k: [{}] for k in items})
        c.raw(
            f"{t['name']}: an item with a field there is not",
            t["name"],
            {k: [{"bogus": 1}] for k in items},
        )
REASONED = {
    "nodes": WORK
    + [
        record("Requirement", "req:oil", name="The oil is fresh", statement="The oil is this year's."),
        record("Requirement", "req:quiet-stones", name="Oiled stones run quiet", statement="Oiled stones run quiet."),
        record("Inference", "inf:quiet", name="Oil quiets the stones", rule="all", warrant="Oil keeps stone off stone."),
        record("Requirement", "req:creak", name="They creaked", statement="The stones creaked.",
               statement_kind="objection"),
    ],
    "edges": [
        link("PREMISE_OF", "req:oil", "inf:quiet"),
        link("CONCLUDES", "inf:quiet", "req:quiet-stones"),
        link("CONTRADICTS", "req:creak", "req:quiet-stones"),
    ],
}
c = Design("a line of reasoning read back", REASONED)
c("the whole of it", "reasoning_report")
c("under one claim", "reasoning_report", claim="req:quiet-stones")
c("under a claim nobody argues for", "reasoning_report", claim="req:grind")
c("under a step", "reasoning_report", claim="inf:quiet")
c("under a claim that is not there", "reasoning_report", claim="req:none")
c("one claim a page", "reasoning_report", limit=1)
c("the next page", "reasoning_report", limit=1, offset=1)
c("past the end", "reasoning_report", offset=99)
c("a page of none", "reasoning_report", limit=0)
c("held to a size", "reasoning_report", budget_chars=2500)
c("a claim's parts", "reasoning_report", claim="req:quiet-stones", part_offset=1)
c("the map of a proof search", "reasoning_report", claim="req:quiet-stones", map=True)
c = Design("a null for each field", MILL)
AT = {
    "add_requirement": ("id", "req:quiet"),
    "add_decision": ("id", "dec:gear"),
    "add_capability": ("id", "cap:brake"),
    "add_component": ("id", "comp:stones"),
    "add_artifact": ("id", "art:plan"),
    "add_verification": ("id", "ver:turn"),
    "add_change_event": ("id", "chg:brake"),
    "add_epoch": ("id", "ep:one"),
    "plan_epoch": ("id", "ep:two"),
    "add_release": ("id", "rel:first"),
}
made = [
    (
        "add_interface",
        dict(id="ifc:rim", name="The rim", description="Where the shoe meets the wheel."),
    ),
    (
        "add_constraint",
        dict(
            id="con:flour",
            name="Flour an hour",
            statement="At least forty kilos an hour.",
            quantity="flour",
            unit="kg/h",
            limit=40.0,
            direction="minimum",
            priority="high",
            limit_basis="asserted",
        ),
    ),
]
for t, a in made:
    c(f"{t}: made", t, **a)
    AT[t] = ("id", a["id"])
for t in L:
    if t["name"] in AT:
        k, i = AT[t["name"]]
        for f in t["inputSchema"]["properties"]:
            if f in (k, "echo"):
                continue
            c.raw(f"{t['name']}: {f} is null", t["name"], {k: i, f: None})
        read(c, i, f"{t['name']}: read back")
for t, (k, i) in AT.items():
    c(f"{t}: {i} as it is after them", "get_node", id=i)
    c(f"{t}: only an id nothing holds", t, **{k: i.split(":")[0] + ":none-yet"})

c = Design("each property of a link, drawn otherwise than it is unsaid")
c("one end", "add_requirement", id="req:from", name="from", statement="The need called from.")
for relation, field, value in (
    ("CONTRADICTS", "alignment", "supporting"),
    ("DEPENDS_ON", "optional", True),
    ("DEPENDS_ON", "weight_basis", "evidence"),
    ("CAUSES", "basis", "observed"),
    ("CAUSES", "validation_status", "hypothesis"),
    ("DUPLICATES", "basis", "asserted"),
):
    far = f"req:to-{relation.lower()}-{field}"
    need = f"The need called {relation} {field}."
    c(
        f"the other end of {relation} with {field}",
        "add_requirement",
        id=far,
        name=far,
        statement=need,
    )
    said = {
        "relation": relation,
        "other_id": far,
        "evidence": "drawn to be read back",
        field: value,
    }
    c(f"{relation} with {field} {value}", "review_relations", node_id="req:from", links=[said])
    way = {"direction": "out", "edge_types": [relation]}
    c(f"{relation} with {field}, read back", "get_node", id="req:from", include_edges=way)
c(
    "a capability with its tier",
    "add_capability",
    id="cap:accept",
    name="Accept a sample",
    description="takes a sample into the queue",
    tier="operational",
)
for flag in ("is_entry_point", "is_exit_point"):
    words = {"id": "cap:x", "name": "X", "description": "x", flag: True}
    c(f"a capability with {flag}, which there is no longer", "add_capability", **words)
for option in ("dry_run", "checkOnly"):
    document = {
        "nodes": [record("Requirement", "req:kept-out", name="n", statement="s")],
        "edges": [],
    }
    c(
        f"an import with {option}, which there is not",
        "import_graph",
        document=document,
        **{option: True},
    )
c("and nothing was imported", "get_node", id="req:kept-out")
c = Design("a tool there is not")
for n in (
    "update_node",
    "update",
    "set_node",
    "update_requirement",
    "add_temporal_fact",
    "record_fact",
    "add_fact",
    "no_such_tool",
    "",
):
    c.raw(f"asked for {n!r}", n, {"id": "x"})
c = Design("started for reading only")
c.d["read_only"] = True
c("a requirement", "add_requirement", id="req:x", name="X", statement="It is wanted.")
c("any record", "create_node", node_type="Actor", id="act:x", props={"name": "X"})
c(
    "a list of links",
    "draw_edges",
    edges=[{"tool": "allocate", "arguments": {"from_id": "cap:x", "to_id": "comp:x"}}],
)
c("a write with nothing sent", "add_decision")
c("an import", "import_graph", document=SMALL)
c("an import looked at", "import_graph", document=SMALL, check_only=True)
c("a look at files", "reconcile_artifacts", observed=[{"artifact_id": "art:x", "present": True}])
c("a file written out", "export_graph", path="out.json")
c("written out", "export_graph")
c("a list", "scan_nodes", node_type="Requirement")
c("a search", "search_design", query="x")
c("the gaps", "detect_gaps")
c("the loop", "loop_status")
c("a seat", "mint_seat")
c("a record", "get_node", id="req:x")


def main():
    program = str(Path(sys.argv[1]).resolve())
    with Folder() as folder:
        for design in DESIGNS:
            flags = ["--read-only"] if design.get("read_only") else []
            session = Session(program, folder, *flags)
            if design["export"]:
                taken = session.call("import_graph", {"document": design["export"]})
                assert not taken["result"].get("isError"), taken
            for call in design["calls"]:
                call.update(as_kept(call["tool"], session.call(call["tool"], call["args"])))
            session.stop()
    with open(CAPTURED / "thin_tools.json", "w") as file:
        listed = []
        for design in DESIGNS:
            started = ', "read_only": true' if design.get("read_only") else ""
            calls = ",\n".join(written(call) for call in design["calls"])
            start = f'{{"design": {written(design["key"])}{started}, "export": {written(design["export"])}'
            listed.append(f'{start}, "calls": [\n{calls}\n]}}')
        file.write(
            f'{{\n"about": {written(ABOUT)},\n"designs": [\n' + ",\n".join(listed) + "\n]\n}\n"
        )
    print(f"{len(DESIGNS)} designs, {sum(len(design['calls']) for design in DESIGNS)} calls")


if __name__ == "__main__":
    main()
