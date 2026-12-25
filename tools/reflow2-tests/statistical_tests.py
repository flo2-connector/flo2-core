#!/usr/bin/env python3
"""Make crates/tools/tests/captured/statistical_tests.json: what reflow2 0.105.0 answers when a statistical test is
recorded in one block, `add_verification`'s `hypothesis_block`.

    python3 tools/reflow2-tests/statistical_tests.py <a clone of reflow2> <the reflow2-mcp 0.105.0 program>

The designs are of two kinds. Each of reflow2's own server tests that sends a block is followed on the program, and its
calls of kept tools are made again on a new design, or on the design as it stood once the test had called a tool
flo2-core does not keep. The made-up ones reach what those tests do not: each way a block is refused and what is refused
before it, what the second recording of a test does to what the first stored, and each thing the level can come from.
After every block that is taken, the check and each assumption written for it are read back with their links.
"""

import copy
import json
import sys
from pathlib import Path

from follow import TestFile
from lines_of_reasoning import Watcher, plain, with_stand_ins
from own_tests import Context, designs_of
from program import Folder, Once, Session, as_kept, compact, written
from reflow2_source import CAPTURED, Source, tests

ABOUT = (
    "What reflow2 0.105.0 answered to a statistical test recorded in one block, `add_verification`'s "
    "`hypothesis_block` (tools/reflow2-tests/statistical_tests.py). `test` is the reflow2 server test a design's calls "
    "come from; a design with a name in `design` is made up. A design starts empty, or from `export`: the design as it "
    "stood once the test had called a tool flo2-core does not keep. The calls labelled `read back` are the script's own, "
    'after each block that was taken. Said once: an object `{"#": n}` stands for `parts[n]`.'
)
BLOCK = "hypothesis_block"

# --- the made-up designs ----------------------------------------------------------------------------------------------

# A test of two mean yields, as flo2-calc's record holds one under a tested value's `hypothesis_test`.
BEANS = {
    "test": "t_test_two_sample",
    "title": "two-sample t-test of two means",
    "h0": "the two mean yields are equal",
    "h1": "the second mean yield is greater",
    "alternative": "less",
    "sidedness": "one-sided",
    "alpha": {"node": "alpha", "value": "0.05", "source": {"design_node": "con:level"}},
    "n": ["12", 11],
    "statistic": {"name": "t", "value": "-2.51"},
    "dof": {"value": "20.4", "exact": "102/5"},
    "p_value": {"value": "0.0103870700936790691686242761159", "rounded": {"digits": 30, "error_at_most": 5e-32}},
    "p_value_method": "from the t distribution",
    "assumptions": ["the pots are independent", "the yields of each bed are normal"],
    "decision": "reject H0 at α = 0.05",
    "reject_h0": True,
    "variance": "unequal",
}
RUN = {"status": "passing", "last_run_at": "2026-06-01", "findings": "The kept record beans.calc.json."}
NAMED = {"name": "The two beds compared", "method": "analysis"}
DESIGNS = []


def beans(**changes):
    """The block with each named part put in its place, a dotted path with `__` for its dots, or taken out for `...`."""
    block = copy.deepcopy(BEANS)
    for path, value in changes.items():
        *way, last = path.split("__")
        at = block
        for part in way:
            at = at[part]
        if value is ...:
            del at[last]
        else:
            at[last] = value
    return block


class Made:
    """A made-up design: its calls in order."""

    def __init__(self, name):
        self.name, self.calls = name, []
        DESIGNS.append(self)

    def __call__(self, label, tool, **args):
        self.calls.append({"label": label, "tool": tool, "args": args})

    def block(self, label, check="ver:beds", block=BEANS, **args):
        self(label, "add_verification", id=check, **args, hypothesis_block=block)

    def bed(self, limit=0.05, **level):
        """What a test is designed on: the claim, the level, the planned check and the file its record is kept in."""
        self("the claim", "add_requirement", id="req:more-beans", name="The second bed yields more",
             statement="The mean yield of the second bed is greater than that of the first.")
        given = {} if limit is None else {"limit": limit}
        self("the level", "add_constraint", id="con:level", name="The level", **given, **level,
             statement="A false alarm is taken one time in twenty.")
        self("the planned check", "add_verification", id="ver:beds", **NAMED,
             verifies=[{"target_id": "req:more-beans"}])
        self("its record", "add_artifact", id="art:beans", name="beans.calc.json", artifact_type="data",
             location="beans.calc.json", checksum="sha256:00be")


c = Made("each way a block is refused")
c("a claim", "add_requirement", id="req:claim", name="A claim", statement="It is so.")
for label, block in (
    ("no test", beans(test=...)),
    ("a test that is no text", beans(test=3)),
    ("a blank test", beans(test="  ")),
    ("no alpha", beans(alpha=...)),
    ("alpha a number", beans(alpha__value=0.05)),
    ("alpha a text of its own", beans(alpha="0.05")),
    ("alpha that is no number", beans(alpha__value="five in a hundred")),
    ("alpha 0", beans(alpha__value="0")),
    ("alpha 1", beans(alpha__value="1")),
    ("alpha not a number at all", beans(alpha__value="NaN")),
    ("no p-value", beans(p_value=...)),
    ("a p-value above 1", beans(p_value__value="1.2")),
    ("a p-value below 0", beans(p_value__value="-0.1")),
    ("no decision", beans(decision=...)),
    ("a blank decision", beans(decision=" ")),
    ("no reject_h0", beans(reject_h0=...)),
    ("reject_h0 a text", beans(reject_h0="true")),
    ("no n", beans(n=...)),
    ("n empty", beans(n=[])),
    ("n a number", beans(n=12)),
    ("n with a blank", beans(n=["12", " "])),
    ("n with an object", beans(n=[12, {"of": 11}])),
    ("assumptions a text", beans(assumptions="normal")),
    ("assumptions null", beans(assumptions=None)),
    ("a blank assumption", beans(assumptions=["normal", ""])),
    ("an assumption that is no text", beans(assumptions=[7])),
    ("nothing in it", {}),
    ("a text", "the test"),
    ("a list", [BEANS]),
    ("two things missing: the first is said", beans(test=..., reject_h0=...)),
    ("the level is read after the assumptions", beans(alpha__value="2", assumptions=[1])),
    ("a field of the whole record", {"hypothesis_test": BEANS}),
):
    c.block(f"refused: {label}", "ver:refused", block, **NAMED)
c.block("refused: no name, before the block", "ver:refused", beans(test=...))
c.block("refused: findings with no status, before the block", "ver:refused", beans(test=...), **NAMED, findings="It ran.")
c.block("refused: a null name, before the block", "ver:refused", beans(test=...), name=None)
c.block("refused: the block, before what it verifies", "ver:refused", beans(test=...), **NAMED,
        verifies=[{"target_id": "req:nowhere"}])
c.block("refused: what it verifies", "ver:refused", **NAMED, verifies=[{"target_id": "req:nowhere"}])
c.block("refused: a method there is not", "ver:refused", name="N", method="guess")
c.block("refused: a blank variable", "ver:refused", **NAMED, variables=[" "])
c.block("refused: a null status", "ver:refused", **NAMED, status=None)
c("nothing was written: the check", "get_node", id="ver:refused")
c("nothing was written: the assumption", "get_node", id="con:refused-assumption-1")
c("nothing was written: any constraint", "scan_nodes", node_type="Constraint")

c = Made("a block taken, and the same one again")
c.bed()
c.block("the data come", **RUN, location="beans.calc.json")
c("the claim, read back", "get_node", id="req:more-beans")
c("the level, read back", "get_node", id="con:level", include_edges={"limit": 100})
c.block("the same again", **RUN, location="beans.calc.json")
c("only its wording", "add_verification", id="ver:beds", description="Two beds, one summer.")
c("the check, read back", "get_node", id="ver:beds", include_edges={"limit": 100})
c("the gaps", "detect_gaps")

c = Made("recorded again with other data")
c.bed()
c.block("three assumptions", block=beans(assumptions=["independent", "normal", "one summer"]), **RUN,
        location="beans.calc.json")
c("the third is argued with", "add_requirement", id="req:two-summers", name="It was two summers",
  statement="The second bed was sown a year later.")
c("and contradicted", "create_edge", edge_type="CONTRADICTS", from_id="req:two-summers", to_id="con:beds-assumption-3")
c.block("one assumption, reworded, and another level", last_run_at="2026-07-01", status="passing",
        block=beans(assumptions=["independent pots"], alpha__value="0.1", h1=..., variance="equal"))
c("the second assumption stays, tied to nothing", "get_node", id="con:beds-assumption-2", include_edges={"limit": 100})
c("so does the third", "get_node", id="con:beds-assumption-3", include_edges={"limit": 100})
c("the gaps", "detect_gaps")
c.block("three again", block=beans(assumptions=["a", "b", "c"]))
c.block("none", block=beans(assumptions=...))
c.block("none, and none before", block=beans(assumptions=[]))

c = Made("what the level comes from")
c.bed(limit=None)
c.block("a level with no limit", **RUN, location="beans.calc.json")
c("a budget with a unit", "add_constraint", id="con:budget", name="The family's level", limit=0.05, unit="chance",
  statement="At most one false alarm in twenty over all the tests.", composition="sum")
of_the_budget = beans(alpha__source={"design_node": "con:budget"}, alpha__value="0.02 (a share)")
c.block("a share of a budget", "ver:share", of_the_budget, **NAMED)
c.block("the same share again", "ver:share", of_the_budget)
c("a share drawn first", "draw_edges", edges=[{"tool": "constrains", "arguments": {
  "constraint_id": "con:budget", "target_id": "ver:beds", "contribution": 0.01, "basis": "estimated", "source": "who"}}])
c.block("more than its share", block=of_the_budget, **RUN, location="beans.calc.json")
c.block("no source", "ver:no-source", beans(alpha__source=...), **NAMED)
c.block("a source that is a text", "ver:text-source", beans(alpha__source="agreed"), **NAMED)
c.block("an id nothing holds", "ver:nowhere", beans(alpha__source={"design_node": "con:none"}), **NAMED)
c.block("a claim, and no constraint", "ver:claimed", beans(alpha__source={"design_node": "req:more-beans"}), **NAMED)

c = Made("in one call, with everything")
c.bed()
c("the test chosen", "add_decision", id="dec:test", name="The test", decision="Compare the two means, one-sided.",
  status="proposed")
c("which governs it", "governed_by", from_id="ver:beds", to_id="dec:test")
c.block("a new check", "ver:new", block=beans(
    p_value__value="0.0000123", n=["1e2"], title=..., h0=..., n_of_beds=2, share=0.1, tiny=1e-7, big=12345678901234567890,
    nested={"z": [1.0, None, {"b": 1, "a": "é\n\"q\""}], "a": -0.0}), **NAMED, **RUN, location="beans.calc.json",
    verifies=[{"target_id": "req:more-beans"}], variables=["bed"], fixes=["n=12"], level="system", computed=False)
c.block("with no data's date", **{"status": "passing", "location": "beans.calc.json"})
c.block("a date later: the lock stays", **RUN)
c("the test chosen is changed", "add_decision", id="dec:test", decision="Compare the medians.")
c("a claim added after the data", "add_requirement", id="req:late", name="A later claim", statement="It is late too.")
c("which it verifies", "add_verification", id="ver:beds", verifies=[{"target_id": "req:late"}])
c("the check, read back", "get_node", id="ver:beds", include_edges={"limit": 100})
c.block("a planned one", "ver:planned", **NAMED)
c.block("no record is kept of it", "ver:unkept", **NAMED, **RUN)
c.block("it did not reject", "ver:kept", beans(reject_h0=False, p_value__value="0"), **NAMED, **RUN,
        location="beans.calc.json")
c.block("the same, with h0 unsaid", "ver:kept", beans(reject_h0=False, p_value__value="0.5", h0=...))
c.block("an id with no prefix", "beds", **NAMED)
c.block("an id with two", "ver:a:b", **NAMED)

c = Made("with a null beside it")
c.bed()
c("a null block is a block left out", "add_verification", id="ver:beds", hypothesis_block=None)
c.block("the data come", **RUN, location="beans.calc.json")
c("a null block again", "add_verification", id="ver:beds", hypothesis_block=None)
c.block("computed is null", computed=None)
c.block("its place is null", location=None)
c.block("its findings are null", findings=None)

c = Made("an assumption's id is taken")
c.bed()
c("a constraint of its name", "add_constraint", id="con:beds-assumption-1", name="Dry weather", limit=3,
  statement="No more than three wet days.", taken_as_given=False)
c("and one of the third's", "add_constraint", id="con:beds-assumption-3", name="Good seed",
  statement="All of one packet.")
c("which the check rests on", "create_edge", edge_type="DEPENDS_ON", from_id="ver:beds", to_id="con:beds-assumption-3")
c.block("the data come", **RUN, location="beans.calc.json")
c("the third is let go", "get_node", id="con:beds-assumption-3", include_edges={"limit": 100})

c = Made("a level that is withdrawn")
c.bed()
c("who decides", "create_node", node_type="Contributor", id="who:ann", props={"name": "Ann", "kind": "person"})
c("it is given up", "add_decision", id="dec:no-level", name="No level for the beds",
  decision="No level is agreed for the beds.")
c("which withdraws it", "create_edge", edge_type="OBSOLETES", from_id="dec:no-level", to_id="con:level")
c("and is accepted", "set_decision_status", id="dec:no-level", status="accepted", approver="who:ann")
c.block("the data come", **RUN, location="beans.calc.json")
c.block("the same again", **RUN, location="beans.calc.json")
c("the withdrawal is taken back", "set_decision_status", id="dec:no-level", status="rejected", approver="who:ann")
c.block("the same once more", **RUN, location="beans.calc.json")


# --- asking -----------------------------------------------------------------------------------------------------------


def followed(context):
    """The calls of kept tools each server test that sends a block makes, by design."""
    source = context.source
    sending = {path for path in source.files_named("crates/reflow2-mcp/tests/", ".rs") if f'"{BLOCK}"' in source.read(path)}
    found = []
    for _, path, name, _ in [test for test in tests(source) if test[1] in sending]:
        log = []
        ended = Watcher(TestFile(source, path), log, context).run(name)
        designs = designs_of(f"{Path(path).stem}::{name}", log, context.kept)
        designs = [d for d in designs if BLOCK in compact(d) or "hypothesis_test" in compact(d)]
        found += designs
        print(f"{Path(path).stem}::{name}: {ended}, {len(designs)} designs")
    return found


def asked(program, folder, export, calls):
    """The calls made on a new design, each with its answer, and what a block wrote read back after it."""
    session, done = Session(program, folder), []

    def ask(call):
        call = {name: call[name] for name in ("label", "tool", "args", "meta") if name in call}
        call.update(as_kept(call["tool"], session.call(call["tool"], call["args"], call.get("meta"))))
        done.append(call)
        return call.get("result", {}).get("structuredContent") or {}

    if export:
        taken = session.call("import_graph", {"document": export})
        if "error" in taken or taken["result"].get("isError"):
            raise RuntimeError(f"not imported: {json.dumps(taken)[:2000]}")
    for call in calls:
        said = ask(call).get("hypothesis_test_recorded")
        for id in [call["args"]["id"], *(a["id"] for a in said["assumptions"])] if said else []:
            ask({"label": f"{call['label']}: read back {id}", "tool": "get_node",
                 "args": {"id": id, "include_edges": {"limit": 100}}})
    session.stop()
    return done


def main():
    sys.setrecursionlimit(20000)
    source, program = Source(sys.argv[1]), str(Path(sys.argv[2]).resolve())
    kept, stamp = [], None
    with Folder() as folder:
        for design in followed(Context(source, program, folder)):
            export = plain(design["export"]) if design["export"] else None
            calls = json.loads(with_stand_ins(compact(design["calls"])))
            for place, call in enumerate(calls):
                call["label"] = f"{place + 1}: {call['tool']}"
            kept.append({"test": design["test"], "export": export, "calls": asked(program, folder, export, calls)})
        for design in DESIGNS:
            kept.append({"design": design.name, "export": None, "calls": asked(program, folder, None, design.calls)})
        session = Session(program, folder)
        stamp = session.call("export_graph", {})["result"]["structuredContent"]["stamp"]
        session.stop()
    once = Once()
    lines = [{name: once.fold(value) for name, value in design.items()} for design in kept]
    with open(CAPTURED / "statistical_tests.json", "w") as file:
        file.write(f'{{\n"about": {written(ABOUT)},\n"stamp": {written(stamp)},\n"parts": [\n')
        file.write(",\n".join(map(compact, once.parts)) + '\n],\n"designs": [\n')
        file.write(",\n".join(map(compact, lines)) + "\n]\n}\n")
    print(f"{len(kept)} designs, {sum(len(design['calls']) for design in kept)} calls")


if __name__ == "__main__":
    main()
