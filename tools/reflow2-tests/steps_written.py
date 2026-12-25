#!/usr/bin/env python3
"""Make crates/tools/tests/captured/steps_written.json: what reflow2 0.105.0 answers when a step of a line of reasoning
is written in one call, `add_inference`.

    python3 tools/reflow2-tests/steps_written.py <a clone of reflow2> <the reflow2-mcp 0.105.0 program>

The designs are of two kinds. Each of reflow2's own server tests that writes a step is followed on the program, and its
calls of kept tools are made again on a new design, or on the design as it stood once the test had called a tool
flo2-core does not keep. The made-up ones reach what those tests do not: each argument, each refusal and which of two
comes first, what a second call on the same step changes, and what a null does. After every step that is taken, it is
read back with its links; after every refusal on a made-up design, the step it named is asked for.

Left out of the followed ones: a design whose every step was answered alike on another, where its test has one here
already; the few of a great size; and those a test loads from the record of a real one.
"""

import json
import sys
from pathlib import Path

from follow import TestFile
from lines_of_reasoning import Watcher, loads_a_real_design, plain, with_stand_ins
from own_tests import AT_MOST, REAL, Context, designs_of, said
from program import Folder, Once, Session, as_kept, compact, written
from reflow2_source import CAPTURED, Source, tests

ABOUT = (
    "What reflow2 0.105.0 answered when a step of a line of reasoning was written in one call, `add_inference` "
    "(tools/reflow2-tests/steps_written.py). `test` is the reflow2 server test a design's calls come from; a design "
    "with a name in `design` is made up. A design starts empty, or from `export`: the design as it stood once the test "
    "had called a tool flo2-core does not keep. The calls labelled `read back` are the script's own, after each step "
    'that was taken and each that was refused. Said once: an object `{"#": n}` stands for `parts[n]`.'
)
STEP = "add_inference"
DESIGNS = []


class Made:
    """A made-up design: its calls in order. The subject is a small orchard with a cider press."""

    def __init__(self, name):
        self.name, self.calls = name, []
        DESIGNS.append(self)

    def __call__(self, label, tool, **args):
        self.calls.append({"label": label, "tool": tool, "args": args})

    def step(self, label, premises, conclusion, id="inf:s", rule="all", meta=None, **args):
        self(label, STEP, id=id, rule=rule, premises=premises, conclusion=conclusion, **args)
        if meta:
            self.calls[-1]["meta"] = meta

    def say(self, *names, **fields):
        """Statements, each by the name after its `req:`."""
        for name in names:
            plain_name = name.replace("-", " ").capitalize()
            self(f"it is said: {name}", "add_requirement", id=f"req:{name}", name=plain_name,
                 statement=f"{plain_name}.", **fields)

    def given(self, *names):
        self.say(*names, statement_kind="proposition", taken_as_given=True)

    def check(self, name, status="passing"):
        self(f"a check: {name}", "add_verification", id=f"ver:{name}", name=name.capitalize(), method="test",
             status=status, last_run_at="2026-06-01", findings="It was looked at.")

    def decide(self, name, status="proposed"):
        self(f"a choice: {name}", "add_decision", id=f"dec:{name}", name=name.capitalize(),
             decision=f"Take {name}.", status=status)


PQ = ["req:ripe", "req:dry"]

c = Made("each rule")
c.given("ripe", "dry")
c.say("pick", "wait", "open", "grasp", "bare")
c.check("scales")
c.check("barrel", "failing")
c.step("all", PQ, "req:pick")
c.step("any", ["ver:scales", "ver:barrel"], "req:open", "inf:any", "any")
c.step("k of n", ["req:ripe", "ver:scales", "ver:barrel"], "req:wait", "inf:k", "k_of_n", k=2)
c.step("immediate, with no premise", [], "req:bare", "inf:bare", "immediate")
c.step("immediate, with one", ["req:ripe"], "req:grasp", "inf:grasp", "immediate")
c.step("a step is a premise", ["inf:s", "inf:any"], "req:wait", "inf:over")
c("the claim of the first", "get_node", id="req:pick", include_edges={"limit": 100})
c("read back whole", "reasoning_report")
c("what the first says is changed", "propagate_from", seed_ids=["req:ripe"])
c("the gaps", "detect_gaps")

c = Made("every field of a step")
c.given("ripe", "dry", "either")
c.say("pick", "lemma", "other-lemma")
c.say("suppose-late", "suppose-early", statement_kind="hypothesis")
c.say("rule-of-the-barn", statement_kind="axiom")
c("somebody", "create_node", node_type="Contributor", id="who:mo", properties={"name": "Mo"})
c.step("the late branch", ["req:ripe"], "req:pick", "inf:late", assumed=["req:suppose-late"], held_as="supposition")
c.step("the early branch", ["req:dry"], "req:pick", "inf:early", assumed=["req:suppose-early"])
c.step("refused: a case with a space before it", ["inf:late", "inf:early"], "req:lemma", "inf:cases",
       cases=[" req:suppose-early"])
c.step("both together, with everything said", ["inf:late", "inf:early"], "req:lemma", "inf:cases",
       rule_name="  proof by cases ", warrant="Late or early, it is picked.", name="Both branches",
       confirmed_by="who:mo", confirmed_how="person", confirmed_at="2026-06-01T10:00:00Z",
       cases=["req:suppose-late", "req:suppose-early", "req:suppose-late"], cases_exhaustive=" req:either ",
       rule_node=" req:rule-of-the-barn ", establishes="derivability", conclusion_form="conjunction",
       generalizes_over=["tree", " bough", "tree"], independent_of=["inf:late"], independent_except=["req:other-lemma"],
       claimed_by="The Barn Society")
c.step("only what changes it", ["inf:late"], "req:lemma", "inf:cases", warrant="Said again.")
c.step("each list and each reference emptied", ["inf:late"], "req:lemma", "inf:cases", cases=[], cases_exhaustive="",
       rule_node="", generalizes_over=[], independent_of=[], independent_except=[], discharges=[])
c.step("each text empty", ["inf:late"], "req:lemma", "inf:cases", rule_name="", warrant="", confirmed_by="",
       confirmed_at="", claimed_by="", name="")
c.step("nobody confirmed it", ["inf:late"], "req:lemma", "inf:cases", confirmed_how="unconfirmed")
c.step("a checker did", ["inf:late"], "req:lemma", "inf:cases", confirmed_how="checker", confirmed_by="the abacus")
c.step("by truth, of two halves", ["inf:late"], "req:lemma", "inf:cases", establishes="entailment",
       conclusion_form="biconditional")
c("read back whole", "reasoning_report")

c = Made("the same step again")
c.given("ripe", "dry", "still", "cool")
c.say("pick")
c.check("scales")
c.step("first", ["req:ripe"], "req:pick")
c.step("a premise is added", ["req:dry"], "req:pick")
c.step("nothing new", ["req:dry", "req:ripe"], "req:pick")
c.step("no premise named", [], "req:pick", warrant="Now with a warrant.")
c.step("another rule, and a count", [], "req:pick", rule="k_of_n", k=1)
c.step("another count, and a third premise", ["ver:scales"], "req:pick", rule="k_of_n", k=3)
c.step("the count goes with its rule", [], "req:pick", rule="any")
c.step("a name of its own", [], "req:pick", name="Why we pick")
c.step("the name is kept", ["req:still"], "req:pick")
c.step("the name is null, so it is made again", [], "req:pick", name=None)
c("a premise is taken away", "delete_edge", edge_type="PREMISE_OF", from_id="req:ripe", to_id="inf:s")
c.step("the name follows", ["req:cool"], "req:pick")
c.step("an ordinary premise is now assumed", [], "req:pick", assumed=["req:dry"])
c.step("an assumed premise stays assumed", ["req:dry"], "req:pick")
c.step("how it is held is said later", [], "req:pick", assumed=["req:dry"], held_as="model")
c.step("the same said again", [], "req:pick", assumed=["req:dry"], held_as="model")
c.step("and otherwise", [], "req:pick", assumed=["req:dry"], held_as="principle")
c.step("a receipt alone", ["req:ripe"], "req:pick", echo="receipt")
c.step("the whole record", ["req:ripe"], "req:pick", echo="node")

c = Made("a premise used more than once")
c.given("ripe", "dry")
c.say("pick", "wait")
c.step("twice", ["req:ripe", "req:ripe"], "req:pick")
c.step("three times on a step that has it", ["req:ripe", "req:ripe", "req:ripe"], "req:pick")
c.step("in both lists", ["req:dry", "req:dry"], "req:wait", "inf:both", assumed=["req:dry", "req:dry"])
c.step("k counts each once", ["req:ripe", "req:ripe"], "req:wait", "inf:k", "k_of_n", k=2)

c = Made("what a premise is read as")
c.say("wanted", "dropped")
c("it is accepted", "set_requirement_status", requirement_id="req:wanted", status="accepted")
c.given("ripe")
c.say("pick")
c.say("kinded", statement_kind="proposition")
c.decide("the-press")
c("a function", "add_capability", id="cap:press", name="Press", description="It presses.")
c("a place it is joined", "add_interface", id="ifc:chute", name="Chute", description="Where the apples fall.")
c.step("for a choice", ["req:wanted", "cap:press", "ifc:chute"], "dec:the-press", "inf:choice")
c.step("the choice rests on what is there", [], "dec:the-press", "inf:choice", as_delivery=["req:wanted", "cap:press"])
c.step("and then on what is wanted", [], "dec:the-press", "inf:choice", as_intent=["req:wanted"])
c.step("the same said again", [], "dec:the-press", "inf:choice", as_intent=["req:wanted"])
c.step("for a claim, as intent", ["req:wanted", "req:ripe"], "req:pick", "inf:claim", as_intent=["req:wanted"])
c.step("for a claim, as delivery, with a use", ["cap:press", "cap:press"], "req:pick", "inf:claim", as_delivery=["cap:press"])
c.step("its use is kept when it is marked anew", [], "req:pick", "inf:claim", as_intent=["cap:press"])
c.step("named twice in one list", [], "req:pick", "inf:claim", as_intent=["cap:press", "cap:press"])
for label, premises, args in (
    ("no premise of the step", [], {"as_intent": ["req:dropped"]}),
    ("no record at all", [], {"as_delivery": ["req:nowhere"]}),
    ("an assumed one", [], {"assumed": ["req:dropped"], "as_intent": ["req:dropped"]}),
    ("one taken as given", [], {"as_intent": ["req:ripe"]}),
    ("one of a kind", ["req:kinded"], {"as_delivery": ["req:kinded"]}),
    ("a step", ["inf:choice"], {"as_delivery": ["inf:choice"]}),
    ("read both ways", [], {"as_intent": ["req:wanted"], "as_delivery": ["req:wanted"]}),
):
    c.step(f"refused: {label}", premises, "req:pick", "inf:claim", **args)
c.step("assumed", [], "req:pick", "inf:claim", assumed=["cap:press"])
c.step("refused: one assumed before", [], "req:pick", "inf:claim", as_intent=["cap:press"])

c = Made("assumptions and their discharge")
c.given("ripe")
c.say("suppose-rain", statement_kind="hypothesis")
c.say("suppose-frost", "wet", "cold", "so-not", "all-told")
c.step("taken up", ["req:ripe"], "req:wet", "inf:up", assumed=["req:suppose-rain"])
c.step("held as a model", ["req:wet"], "req:cold", "inf:model", assumed=["req:suppose-frost"], held_as="model")
c.step("refused: held in no known way", ["req:ripe"], "req:so-not", assumed=["req:suppose-frost"], held_as="hope")
c.step("refused: held and nothing assumed", ["req:ripe"], "req:so-not", held_as="principle")
c.step("refused: a hypothesis held as a principle", ["req:ripe"], "req:so-not", assumed=["req:suppose-rain"],
       held_as="principle")
c.step("a hypothesis held as a supposition", ["req:ripe"], "req:so-not", "inf:sup", assumed=["req:suppose-rain"],
       held_as="supposition")
c.step("refused: held as a blank", ["req:ripe"], "req:so-not", assumed=["req:suppose-frost"], held_as=" ")
c.step("refused: nothing is assumed beneath", ["req:ripe"], "req:so-not", discharges=["req:suppose-rain"])
c.step("refused: another is", ["req:wet"], "req:so-not", discharges=["req:ripe"])
c.step("refused: two are", ["req:cold"], "req:so-not", discharges=["req:suppose-rain", "req:nowhere"])
c.step("refused: a case that is none", ["req:wet"], "req:so-not", cases=["req:nowhere"])
c.step("discharged two steps up", ["req:cold"], "req:all-told", "inf:done", discharges=["req:suppose-rain"])
c.step("its own", ["req:cold"], "req:all-told", "inf:own", assumed=["req:suppose-rain"], discharges=["req:suppose-rain"])
c.step("one a premise that is a step takes up", ["inf:up"], "req:all-told", "inf:through", discharges=["req:suppose-rain"])
c.step("discharged by a call that names no premise", [], "req:all-told", "inf:through", discharges=[])
c.step("and again", [], "req:all-told", "inf:through", discharges=["req:suppose-rain"])
c("the claim", "get_node", id="req:all-told", include_edges={"limit": 100})
c("the gaps", "detect_gaps")

c = Made("a split into cases")
c.given("odd-or-even")
c.say("odd", "even", "either-supposed", statement_kind="hypothesis")
c.say("holds", "both")
c.step("odd", [], "req:holds", "inf:odd", assumed=["req:odd"])
c.step("even", [], "req:holds", "inf:even", assumed=["req:even"])
c.step("with nothing to say they are all", ["req:holds"], "req:both", "inf:split", cases=["req:odd", "req:even"])
c.step("with a supposition that says so", [], "req:both", "inf:split", cases_exhaustive="req:either-supposed")
c.step("with a record that says so", [], "req:both", "inf:split", cases_exhaustive="req:odd-or-even")
c.step("the same again", [], "req:both", "inf:split", cases_exhaustive="req:odd-or-even")
c.step("one that is a premise too", ["req:holds", "req:odd-or-even"], "req:both", "inf:split2",
       cases=["req:odd", "req:even"], cases_exhaustive="req:odd-or-even")
c.step("refused: the step says it of itself", ["req:holds"], "req:both", "inf:split", cases_exhaustive="inf:split")
c.step("refused: the conclusion does", ["req:holds"], "req:both", "inf:split", cases_exhaustive="req:both")
c.step("refused: nothing holds it", ["req:holds"], "req:both", "inf:split", cases_exhaustive="req:nowhere")

c = Made("each way a step is refused")
c.given("ripe", "dry")
c.say("pick", "wait")
c.say("no-way", statement_kind="failed_route")
c("a rule of the barn", "add_requirement", id="req:rule", name="The rule", statement="So it goes.", statement_kind="axiom")
c("one id under two types", "create_node", node_type="Capability", id="two:held", properties={"name": "One", "description": "It is one."})
c("and the other", "create_node", node_type="Component", id="two:held", properties={"name": "Other", "purpose": "It is another."})
c.step("a step to revise", ["req:ripe"], "req:pick", "inf:there")
for label, premises, conclusion, args in (
    ("a rule there is not", PQ, "req:wait", {"rule": "most"}),
    ("a rule in capitals", PQ, "req:wait", {"rule": "ALL"}),
    ("a blank id", PQ, "req:wait", {"id": " "}),
    ("an empty id", PQ, "req:wait", {"id": ""}),
    ("an id another type holds", PQ, "req:wait", {"id": "req:pick"}),
    ("an id two types hold", PQ, "req:wait", {"id": "two:held"}),
    ("no such conclusion", PQ, "req:nowhere", {}),
    ("a conclusion two types hold", PQ, "two:held", {}),
    ("no such premise", ["req:ripe", "req:nowhere"], "req:wait", {}),
    ("a premise two types hold", ["two:held"], "req:wait", {}),
    ("no such assumption", ["req:ripe"], "req:wait", {"assumed": ["req:nowhere"]}),
    ("no premise", [], "req:wait", {}),
    ("no premise by any", [], "req:wait", {"rule": "any"}),
    ("a failed route concluded", PQ, "req:no-way", {}),
    ("a failed route a premise", ["req:no-way"], "req:wait", {}),
    ("a failed route assumed", ["req:ripe"], "req:wait", {"assumed": ["req:no-way"]}),
    ("a failed route the rule", ["req:ripe"], "req:wait", {"rule_node": "req:no-way"}),
    ("a failed route says the cases are all", ["req:ripe"], "req:wait", {"cases_exhaustive": "req:no-way"}),
    ("another conclusion", PQ, "req:wait", {"id": "inf:there"}),
    ("its conclusion a premise", ["req:wait"], "req:wait", {}),
    ("itself a premise", ["inf:s"], "req:wait", {}),
    ("itself assumed", ["req:ripe"], "req:wait", {"assumed": ["inf:s"]}),
    ("k of n with no k", PQ, "req:wait", {"rule": "k_of_n"}),
    ("k of n with a null k", PQ, "req:wait", {"rule": "k_of_n", "k": None}),
    ("k is 0", PQ, "req:wait", {"rule": "k_of_n", "k": 0}),
    ("k is 3 of 2", PQ, "req:wait", {"rule": "k_of_n", "k": 3}),
    ("k on another rule", PQ, "req:wait", {"rule": "any", "k": 1}),
    ("k with no premise to count", [], "req:wait", {"rule": "immediate", "k": 1}),
    ("an empty variable", PQ, "req:wait", {"generalizes_over": ["tree", " "]}),
    ("an empty lemma", PQ, "req:wait", {"independent_except": [""]}),
    ("an empty other step", PQ, "req:wait", {"independent_of": [""]}),
    ("an empty discharge", PQ, "req:wait", {"discharges": [""]}),
    ("an empty case", PQ, "req:wait", {"cases": [""]}),
    ("independent of itself", PQ, "req:wait", {"independent_of": ["inf:s"]}),
    ("independent of no step", PQ, "req:wait", {"independent_of": ["req:pick"]}),
    ("a lemma there is not", PQ, "req:wait", {"independent_of": ["inf:there"], "independent_except": ["req:nowhere"]}),
    ("a relation there is not", PQ, "req:wait", {"establishes": "truth"}),
    ("a form there is not", PQ, "req:wait", {"conclusion_form": "sum"}),
    ("its own rule", PQ, "req:wait", {"rule_node": "inf:s"}),
    ("its conclusion the rule", PQ, "req:wait", {"rule_node": "req:wait"}),
    ("a premise the rule", PQ, "req:wait", {"rule_node": "req:dry"}),
    ("no such rule", PQ, "req:wait", {"rule_node": "req:nowhere"}),
    ("a rule two types hold", PQ, "req:wait", {"rule_node": "two:held"}),
    ("confirmed in no known way", PQ, "req:wait", {"confirmed_how": "hearsay"}),
    ("a null rule", PQ, "req:wait", {"rule": None}),
    ("a null conclusion", PQ, None, {}),
    ("null premises", None, "req:wait", {}),
    ("a premise that is null", [None], "req:wait", {}),
    ("an argument there is not", PQ, "req:wait", {"because": "so"}),
):
    c.step(f"refused: {label}", premises, conclusion, **args)
c("a premise is concluded by nothing", "get_node", id="req:wait", include_edges={"limit": 100})
c("no step was written", "scan_nodes", node_type="Inference")

c = Made("which refusal comes first")
c.given("ripe", "dry")
c.say("pick", "wait")
c.say("suppose", statement_kind="hypothesis")
c.say("no-way", statement_kind="failed_route")
c.step("a step to revise", ["req:ripe"], "req:pick", "inf:there")
WRONG = {"id": "", "rule": "k_of_n", "k": 9, "conclusion": "req:nowhere", "premises": ["req:nowhere", "req:wait"],
         "assumed": ["req:suppose", "req:no-way"], "held_as": "principle", "as_intent": ["req:nowhere"],
         "discharges": ["req:nowhere"], "generalizes_over": [""], "independent_of": ["req:pick"],
         "cases_exhaustive": "req:nowhere", "rule_node": "req:nowhere", "independent_except": ["req:nowhere"]}
for label, change in (
    ("everything is wrong", {}),
    ("the id is said", {"id": "inf:there"}),
    ("and the conclusion is there", {"conclusion": "req:wait"}),
    ("and nothing is a failed route", {"assumed": ["req:suppose"]}),
    ("and it concludes nothing yet", {"id": "inf:new"}),
    ("and its conclusion is no premise", {"premises": ["req:nowhere", "req:ripe"]}),
    ("and every premise is there", {"premises": ["req:pick", "req:ripe"]}),
    ("and what is read as intent is a premise", {"as_intent": ["req:pick"]}),
    ("and it is held as what it is", {"held_as": "supposition"}),
    ("and its k is one", {"k": 1}),
    ("and the discharge is assumed", {"discharges": ["req:suppose"]}),
    ("and the variable is named", {"generalizes_over": ["tree"]}),
    ("and it is independent of a step", {"independent_of": ["inf:there"]}),
    ("and a record says the cases are all", {"cases_exhaustive": "req:dry"}),
    ("and a record is its rule", {"rule_node": "req:dry"}),
    ("and the lemma is there", {"independent_except": ["req:pick"]}),
):
    WRONG.update(change)
    c(label, STEP, **WRONG)

c = Made("no line is a circle")
c.given("ripe", "if-picked-pressed", "if-pressed-drunk", "if-drunk-picked")
c.say("picked", "pressed", "drunk")
c.step("picked, so pressed", ["req:picked"], "req:pressed", "inf:1")
c.step("pressed, so drunk", ["req:pressed"], "req:drunk", "inf:2")
c.step("refused: drunk, so picked", ["req:drunk"], "req:picked", "inf:3")
c.step("refused: a step over them", ["req:ripe", "inf:2"], "req:picked", "inf:3")
c.step("refused: assumed, it is one too", ["req:ripe"], "req:picked", "inf:3", assumed=["req:drunk"])
c.step("refused: added to a step that stands", ["req:drunk"], "req:pressed", "inf:1")
c("two are the same claim", "create_edge", edge_type="DUPLICATES", from_type="Requirement", from_id="req:drunk",
  to_type="Requirement", to_id="req:ripe", props={"basis": "asserted"})
c.step("through an equivalent", ["req:ripe"], "req:picked", "inf:5")
c("what it reads", "get_node", id="req:drunk", include_edges={"limit": 100})
c.step("each implication a statement", ["req:drunk", "req:if-drunk-picked"], "req:ripe", "inf:6")

c = Made("a step that turns a claim refuted")
c.given("sweet", "tasted")
c.say("sound", "sour")
c.say("not-sound", statement_kind="objection")
c.step("the claim is shown", ["req:sweet"], "req:sound", "inf:for")
c("the claim is contradicted", "create_edge", edge_type="CONTRADICTS", from_type="Requirement", from_id="req:not-sound",
  to_type="Requirement", to_id="req:sound", props={"alignment": "opposing", "evidence": "A bite."})
c("before", "get_node", id="req:sound")
c.step("the objection is shown", ["req:tasted"], "req:not-sound", "inf:against")
c("after", "get_node", id="req:sound")
c("the step that showed the claim", "get_node", id="inf:for")
c("whom the objection tells against", "create_edge", edge_type="CONTRADICTS", from_type="Requirement",
  from_id="req:sour", to_type="Inference", to_id="inf:for", props={"alignment": "opposing", "evidence": "Another."})
c.step("and one to the step itself", ["req:tasted"], "req:sour", "inf:sour")
c("the step then", "get_node", id="inf:for")

c = Made("a null for each argument")
c.given("ripe", "dry", "all-of-them")
c.say("pick", "lemma")
c.say("suppose", statement_kind="hypothesis")
c.step("another line", ["req:ripe"], "req:pick", "inf:other")
FULL = {"rule_name": "by cases", "warrant": "So.", "name": "The step", "confirmed_by": "who:mo", "confirmed_how": "person",
        "confirmed_at": "2026-06-01", "assumed": ["req:suppose"], "held_as": "supposition",
        "discharges": ["req:suppose"], "generalizes_over": ["tree"], "cases": ["req:suppose"],
        "cases_exhaustive": "req:all-of-them", "rule_node": "req:lemma", "establishes": "entailment",
        "conclusion_form": "conjunction", "independent_of": ["inf:other"], "independent_except": ["req:lemma"],
        "claimed_by": "The Barn Society"}
c.step("with everything", ["req:dry"], "req:pick", **FULL)
for name in [*FULL, "k", "as_intent", "as_delivery", "echo"]:
    c.step(f"{name} is null", ["req:dry"], "req:pick", **{name: None})
c.step("with everything again", ["req:dry"], "req:pick", **FULL)
c.step("many null at once", ["req:dry"], "req:pick", **{name: None for name in FULL})
c.step("a new step with nulls", ["req:dry"], "req:pick", "inf:new", **{name: None for name in FULL})

c = Made("a refusal with a null name")
c.given("ripe")
c.say("pick")
c.step("a step with a name", ["req:ripe"], "req:pick", name="Why we pick")
c.step("refused: no such premise, and the name null", ["req:nowhere"], "req:pick", name=None)

c = Made("a circle through what says the cases are all")
c.given("ripe")
c.say("picked", "pressed")
c.step("picked, so pressed", ["req:picked"], "req:pressed", "inf:1")
c.step("refused: pressed says the cases are all", ["req:ripe"], "req:picked", "inf:2", cases_exhaustive="req:pressed")

c = Made("records of every kind")
c.given("ripe")
c.check("scales")
c.decide("the-press")
c("a limit", "add_constraint", id="con:weight", name="Weight", statement="No more than a ton.", limit=1.0, unit="t",
  direction="maximum")
c("a file", "add_artifact", id="art:log", name="The log", artifact_type="document", location="log.txt")
c("what was found", "create_node", node_type="TemporalFact", id="fact:f", properties={"name": "F", "statement": "It rained.",
  "subject_id": "req:ripe"})
c("a question", "ask_question", id="question:q", text="Is it ripe?")
c("one of another design", "create_node", node_type="Resource", id="xref:0123456789abcdef:req:far", properties={
  "name": "A record of another design", "resource_type": "design-node-reference",
  "design_graph_id": "0123456789abcdef", "design_node_id": "req:far"})
c.say("pick", "far-too")
c.step("a premise of each", ["ver:scales", "dec:the-press", "con:weight", "art:log", "fact:f"], "req:pick", "inf:each")
c.step("a premise in another design", ["xref:0123456789abcdef:req:far"], "req:far-too", "inf:far")
c.step("a choice is concluded", ["req:pick"], "dec:the-press", "inf:choice2")
c.step("a check is concluded", ["req:ripe"], "ver:scales", "inf:check")
c.step("a step is concluded", ["req:ripe"], "inf:far", "inf:meta")
c.step("a limit is concluded", ["req:ripe"], "con:weight", "inf:limit")
c.step("an id with no prefix", ["req:ripe"], "req:far-too", "plain")
c("the gaps", "detect_gaps")
c("where it stands", "loop_status", budget_chars=20_000_000, time_budget_ms=60_000)

c = Made("in a plan")
c.given("ripe")
c.say("pick")
c("an increment", "plan_epoch", id="epoch:one", name="One")
c("the claim is in it", "draw_edges", edges=[{"tool": "scheduled_for", "arguments": {"node_id": "req:pick", "epoch_id": "epoch:one"}}])
c.step("while it is worked on", ["req:ripe"], "req:pick", "inf:s")

c = Made("what the call says of itself")
c("somebody", "create_node", node_type="Contributor", id="who:mo", properties={"name": "Mo"})
c.given("ripe")
c.say("pick")
c.step("an argument it does not take", ["req:ripe"], "req:pick", check_only=True)
c.step("written for somebody", ["req:ripe"], "req:pick", meta={"reflow2/writes_for": "who:mo"})
c("what stands against the step", "review_relations", node_id="inf:s", note="Nothing does.")
c.step("written for nobody there is", ["req:ripe"], "req:pick", warrant="So.", meta={"reflow2/writes_for": "who:none"})


# --- asking -----------------------------------------------------------------------------------------------------------


def followed(context):
    """The calls of kept tools each server test that writes a step makes, by design."""
    source = context.source
    asked = [test for test in tests(source) if test[1].startswith("crates/reflow2-mcp/tests/")]
    files = {test[1] for test in asked if STEP in source.read(test[1])}
    found, told = [], []
    for test in [test for test in asked if test[1] in files]:
        _, path, name, _ = test
        log = []
        try:
            ended = Watcher(TestFile(source, path), log, context).run(name)
        except (TypeError, KeyError, ValueError, AttributeError) as fault:
            ended = f"not followed on: {fault}"
        designs = [d for d in designs_of(f"{Path(path).stem}::{name}", log, context.kept) if wrote(d)]
        real = loads_a_real_design(source, test)
        told.append((test, ended, len(designs), real))
        found += [] if real else designs
    return told, found


def wrote(design):
    return any(call["tool"] == STEP for call in design["calls"])


def chosen(found):
    """Each design that holds a write of a step answered as in no other, the ones of most calls first, and at least one of
    each test."""
    kept, seen, held = [], set(), set()
    for design in sorted(found, key=lambda design: -len(design["calls"])):
        text = compact([design["export"], design["calls"]])
        if len(text) > AT_MOST or REAL.search(text):
            continue
        new = {said(call) for call in design["calls"] if call["tool"] == STEP} - seen
        if new or design["test"] not in held:
            seen |= new
            held.add(design["test"])
            kept.append(design)
    return sorted(kept, key=lambda design: design["test"])


def left_out(call):
    """What flo2-core does not take: a page of a proof search, and a round of one. And an export with the moments of the
    program's own clock."""
    tool, args = call["tool"], call["args"]
    return (tool == "reasoning_report" and "map" in args or tool == "export_graph" and "stamps" in args
            or tool == "record_finding" and args.get("fact_type") == "search_round")


def asked(program, folder, export, calls):
    """The calls made on a new design, each with its answer, and each step written read back after it."""
    session, done = Session(program, folder), []

    def ask(call):
        call = {name: call[name] for name in ("label", "tool", "args", "meta") if name in call}
        call.update(as_kept(call["tool"], session.call(call["tool"], call["args"], call.get("meta"))))
        done.append(call)

    calls = [call for call in calls if not left_out(call)]
    if export:
        taken = session.call("import_graph", {"document": export})
        if "error" in taken or taken["result"].get("isError"):
            raise RuntimeError(f"not imported: {json.dumps(taken)[:2000]}")
    for call in calls:
        ask(call)
        id = call["args"].get("id")
        if call["tool"] == STEP and id:
            ask({"label": f"{call['label']}: read back", "tool": "get_node",
                 "args": {"id": id, "include_edges": {"limit": 100}}})
    session.stop()
    return done


def main():
    sys.setrecursionlimit(20000)
    source, program = Source(sys.argv[1]), str(Path(sys.argv[2]).resolve())
    kept = []
    with Folder() as folder:
        told, found = followed(Context(source, program, folder))
        for (_, path, name, _), ended, designs, real in told:
            print(f"{Path(path).stem}::{name}: {ended}, {designs} designs{', of a real design' if real else ''}")
        for design in chosen(found):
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
    with open(CAPTURED / "steps_written.json", "w") as file:
        file.write(f'{{\n"about": {written(ABOUT)},\n"stamp": {written(stamp)},\n"parts": [\n')
        file.write(",\n".join(map(compact, once.parts)) + '\n],\n"designs": [\n')
        file.write(",\n".join(map(compact, lines)) + "\n]\n}\n")
    steps = sum(call["tool"] == STEP for design in kept for call in design["calls"])
    print(f"{len(kept)} designs, {sum(len(design['calls']) for design in kept)} calls, {steps} of a step")


if __name__ == "__main__":
    main()
