#!/usr/bin/env python3
"""Ask reflow2 0.105.0 what a claim comes to that rests on a record of another design, and keep what it answered:
crates/host/tests/captured/premises_elsewhere.json.

    python3 tools/reflow2-tests/premises_elsewhere.py <the reflow2-mcp 0.105.0 program>

The designs are made up, and served over HTTP as the members of a hub behind a stand-in for the trusted gateway, then
with no gateway, and the hub alone over the program's input and output. The hub is a bakery, whose claims rest one by one
on what a mill holds: what holds there, fails, is contested, gone, withdrawn, conditional or evidence alone; on a store
the caller may not read, on a yard that is not served, on a field whose claims rest on the bakery's own, and on what it
holds itself.
"""

import datetime
import json
import sys

from program import Folder, Hosted, Session, written
from reasoning_designs import Written
from reflow2_source import CAPTURED

OUT = CAPTURED.parents[2] / "host/tests/captured/premises_elsewhere.json"
BAKERY = "aaaaaaaaaaaaaaaa"
MILL = "1111111111111111"
FIELD = "2222222222222222"
APART = "3333333333333333"
YARD = "6666666666666666"
STORE = "7777777777777777"
ROOM = 20_000_000

# What the mill holds, by the word the bakery's claim on it is named by.
AT_THE_MILL = (
    "given proven shown refuted contested conditional supported unknown withdrawn dropped passing failing "
    "accepted rejected objected step part gone"
).split()


def mirror(d, design, record, kind="Requirement"):
    """A reference to a record of another design, once."""
    name = f"xref:{design}:{record}"
    if all(node["node_id"] != name for node in d.nodes):
        d.node("Resource", name, name=f"{record} of another design", resource_type="design-node-reference",
               design_graph_id=design, design_node_id=record, design_node_type=kind)
    return name


def signed(who="who:ann"):
    return {"confirmed_how": "person", "confirmed_by": who}


def mill():
    d = Written("mill", [], [], [])
    d.person("who:ann")
    d.given("req:the-wheel-turns", "req:the-grain-is-dry")
    d.given("req:given")
    d.step("inf:proven", d.req("req:proven"), "req:the-wheel-turns", **signed())
    d.step("inf:shown", d.req("req:shown"), "req:the-wheel-turns", "req:the-grain-is-dry")
    d.step("inf:refuted", d.req("req:refuted"), "req:the-wheel-turns")
    d.ver("ver:the-stone-broke")
    d.against("ver:the-stone-broke", "req:refuted")
    d.step("inf:contested", d.req("req:contested"), "req:the-wheel-turns")
    d.req("req:the-river-may-freeze")
    d.against("req:the-river-may-freeze", "req:contested")
    d.req("req:no-flood", statement_kind="hypothesis")
    d.step("inf:conditional", d.req("req:conditional"), "req:the-wheel-turns", assumed=("req:no-flood",), **signed())
    d.req("req:it-was-seen", statement_kind="evidence", source_reliability="A", information_credibility="1")
    d.art("art:the-log", artifact_type="document", location="docs/the-log.md",
          checksum="sha256:" + "f" * 64)
    d.link("DOCUMENTS", "art:the-log", "req:it-was-seen")
    d.step("inf:supported", d.req("req:supported"), "req:it-was-seen", **signed())
    d.req("req:unknown")
    d.given("req:withdrawn", "req:its-heir")
    d.link("OBSOLETES", "req:its-heir", "req:withdrawn")
    d.given("req:dropped", status="dropped")
    d.ver("ver:passing")
    d.ver("ver:failing", "failing")
    d.dec("dec:accepted")
    d.dec("dec:rejected", "rejected")
    d.given("req:objected")
    d.against("ver:the-stone-broke", "req:objected")
    d.component("cmp:part")
    return d


# The kinds of what the mill holds, where it is not a requirement.
KINDS = {"passing": ("ver", "Verification"), "failing": ("ver", "Verification"), "accepted": ("dec", "Decision"),
         "rejected": ("dec", "Decision"), "step": ("inf", "Inference"), "part": ("cmp", "Component")}


def bakery():
    d = Written("bakery", [], [], [])
    d.person("who:ann")
    d.node("Project", "proj:bakery", name="The bakery", description="Made up.", mode="flexible", status="active")
    d.given("req:the-oven-is-hot")
    for word in AT_THE_MILL:
        prefix, kind = KINDS.get(word, ("req", "Requirement"))
        there = "inf:proven" if word == "step" else f"{prefix}:{word}"
        d.step(f"inf:by-{word}", d.req(f"req:by-{word}", status="accepted"), mirror(d, MILL, there, kind), **signed())
    proven, shown = mirror(d, MILL, "req:proven"), mirror(d, MILL, "req:shown")
    refuted, unknown = mirror(d, MILL, "req:refuted"), mirror(d, MILL, "req:unknown")
    # Beside premises of its own, under each rule, and further on.
    d.step("inf:both", d.req("req:both"), "req:the-oven-is-hot", proven, **signed())
    d.step("inf:either", d.req("req:either"), refuted, shown, rule="any")
    d.step("inf:two-of-three", d.req("req:two-of-three"), proven, refuted, shown, rule="k_of_n", k=2)
    d.step("inf:further", d.req("req:further"), "req:both", **signed())
    d.step("inf:unsigned", d.req("req:unsigned"), proven)
    d.step("inf:supposed", d.req("req:supposed"), "req:the-oven-is-hot", assumed=(unknown,), **signed())
    d.dec("dec:bake-at-night")
    d.step("inf:ruling", "dec:bake-at-night", proven, **signed())
    # An objection that another design holds.
    for word, there in (("answered", refuted), ("standing", proven), ("open", unknown)):
        d.given(f"req:doubted-{word}")
        d.against(there, f"req:doubted-{word}")
    # What the caller may not read, what is not served, and what rests on this design's own.
    for word, design, record in (
        ("kept-shut", STORE, "req:the-secret-recipe"),
        ("not-served", YARD, "req:the-carts-are-here"),
        ("a-circle", FIELD, "req:there-is-seed"),
        ("the-field", FIELD, "req:the-field-is-ploughed"),
        ("itself", BAKERY, "req:the-oven-is-hot"),
    ):
        d.step(f"inf:by-{word}", d.req(f"req:by-{word}"), mirror(d, design, record), **signed())
    # A reference no reasoning rests on, and one that does not say which record it stands for.
    mirror(d, FIELD, "req:the-gate-is-shut")
    d.node("Resource", f"xref:{MILL}:req:unsaid", name="Unsaid", resource_type="design-node-reference",
           design_graph_id=MILL)
    d.step("inf:by-unsaid", d.req("req:by-unsaid"), f"xref:{MILL}:req:unsaid", **signed())
    # What a check of this design refutes, for the answer to a change.
    d.ver("ver:the-taste", "planned")
    d.step("inf:tasted", d.req("req:the-bread-is-good"), proven, "ver:the-taste", **signed())
    return d


def field():
    d = Written("field", [], [], [])
    d.person("who:ann")
    d.given("req:the-field-is-ploughed", "req:the-gate-is-shut")
    d.step("inf:seed", d.req("req:there-is-seed"), mirror(d, BAKERY, "req:by-a-circle"), **signed())
    d.step("inf:straw", d.req("req:there-is-straw"), mirror(d, BAKERY, "req:both"), **signed())
    return d


def apart():
    """A member whose reasoning rests on nothing elsewhere."""
    d = Written("apart", [], [], [])
    d.given("req:the-hive-is-full")
    d.step("inf:honey", d.req("req:there-is-honey"), "req:the-hive-is-full")
    return d


def store():
    d = Written("store", [], [], [])
    d.given("req:the-secret-recipe")
    d.step("inf:secret", d.req("req:a-second-secret"), mirror(d, BAKERY, "req:both"))
    return d


DESIGNS = (("bakery", BAKERY, bakery), ("mill", MILL, mill), ("field", FIELD, field), ("apart", APART, apart),
           ("store", STORE, store))
MEMBERS = [MILL, FIELD, APART]


class Hub(Hosted):
    """The designs, each at its own id."""

    @staticmethod
    def id(place):
        return DESIGNS[place][1]


def meta(readable, view=MEMBERS):
    lists = {"reflow2/seat": "s-1", "reflow2/writes_for": "who:ann"}
    if readable is not None:
        lists["reflow2/readable_graph_ids"] = readable
    if view is not None:
        lists["reflow2/view_graph_ids"] = view
    return lists


def calls():
    """Each call as (label, tool, arguments, what the gateway sends)."""
    whole = meta([BAKERY, *MEMBERS, YARD])
    here = {"member": BAKERY}
    claims = [n["node_id"] for n in bakery().nodes if n["node_type"] in ("Requirement", "Resource", "Inference", "Decision")]
    asked = [(f"what {name} comes to", "get_node", {"node_id": name, **here}, whole) for name in claims]
    big = {"budget_chars": ROOM}
    reports = [("loop_status", {"budget_chars": ROOM, "time_budget_ms": 60_000}), ("detect_gaps", big),
               ("graph_report", big), ("closure_report", {}), ("reasoning_report", {**big, "limit": 500})]
    asked += [(f"{tool} of the hub", tool, {**args, **here}, whole) for tool, args in reports]
    asked += [(f"{tool} of every design", tool, args, whole) for tool, args in reports[1:]]
    for label, args in (
        ("a page of the reasoning of every design", {"budget_chars": ROOM, "limit": 3}),
        ("the reasoning under a claim one design holds, asked of every design", {"claim": "req:proven"}),
        ("the reasoning under a claim that rests on another design's", {"claim": "req:further", **here}),
        ("the reasoning of the field", {"member": FIELD}),
        ("the reasoning under a claim no design holds", {"claim": "req:nowhere", **here}),
    ):
        asked.append((label, "reasoning_report", args, whole))
    for name in ("req:there-is-seed", "req:there-is-straw", f"xref:{BAKERY}:req:both"):
        asked.append((f"what the field's {name} comes to", "get_node", {"node_id": name, "member": FIELD}, whole))
    asked.append(("a member that rests on nothing elsewhere", "get_node",
                  {"node_id": "req:there-is-honey", "member": APART}, whole))
    proven = f"xref:{MILL}:req:proven"
    for label, args in (
        ("from what a claim rests on here", {"seed_ids": ["req:the-oven-is-hot"], **here}),
        ("from the reference itself", {"seed_ids": [proven], **here}),
        ("from what the mill proves", {"seed_ids": ["req:proven"], "member": MILL}),
        ("from what the mill proves, one step on", {"seed_ids": ["req:proven"], "member": MILL, "max_depth": 1}),
        ("from the ground of it", {"seed_ids": ["req:the-wheel-turns"], "member": MILL}),
        ("from the ploughed field", {"seed_ids": ["req:the-field-is-ploughed"], "member": FIELD}),
        ("from every design", {"seed_ids": ["req:proven"]}),
    ):
        asked.append((label, "propagate_from", args, whole))
    # The same questions by what the caller may read, and by which designs the hub names.
    some = ["req:by-proven", "req:by-a-circle", "req:by-kept-shut", "req:either", "req:further", proven]
    for words, sent in (
        ("who may read the hub alone", meta([BAKERY])),
        ("who may read the store too", meta([BAKERY, *MEMBERS, STORE])),
        ("sent no list of what may be read", meta(None)),
        ("at a design that names no members", meta([BAKERY, *MEMBERS], None)),
        ("again, who may read them all", whole),
    ):
        aimed = here if "reflow2/view_graph_ids" in sent else {}
        asked += [(f"{name}, {words}", "get_node", {"node_id": name, **aimed}, sent) for name in some]
        asked.append((f"a walk, {words}", "propagate_from", {"seed_ids": ["req:the-oven-is-hot"], **aimed}, sent))
        asked.append((f"the reasoning, {words}", "reasoning_report", {"budget_chars": ROOM, "limit": 500, **aimed}, sent))
    # Held to a size, and a change, whose answer says what it refutes.
    asked.append(("the gaps held to a size", "detect_gaps", {"budget_chars": 3000, **here}, whole))
    asked.append(("a check that fails", "set_verification_status",
                  {"id": "ver:the-taste", "status": "failing", **here}, whole))
    asked.append(("what rested on it", "get_node", {"node_id": "req:the-bread-is-good", **here}, whole))
    # A step written whole, on what another design holds: one some step rests on already, one none does, one that may not
    # be read, and one of each beside a premise that fails; then the step as a read gives it.
    unread = f"xref:{FIELD}:req:the-gate-is-shut"
    for n, (words, premises) in enumerate((
        ("on what the mill proves", [proven]),
        ("on a reference nothing rests on", [unread]),
        ("on the same, named again", [unread]),
        ("on what may not be read", [f"xref:{STORE}:req:the-secret-recipe"]),
        ("on what the mill refutes, and on what it proves", [f"xref:{MILL}:req:refuted", proven]),
    )):
        id = "inf:written-1" if n == 2 else f"inf:written-{n}"
        asked.append((f"a step {words}", "add_inference",
                      {"id": id, "rule": "all", "premises": premises, "conclusion": "req:unsigned", **here}, whole))
        asked.append((f"what the step {words} reads", "get_node", {"node_id": id, **here}, whole))
    # A change in the mill is read by the next call on the bakery.
    asked.append(("a check of the mill's that fails", "set_verification_status",
                  {"id": "ver:passing", "status": "failing", "member": MILL}, whole))
    asked.append(("what rested on it in the bakery", "get_node", {"node_id": "req:by-passing", **here}, whole))
    return asked


def kept(answer):
    """An answer as the comparisons keep one: the text beside the data as a mark, or the sentence that says it is a part."""
    if "error" in answer:
        return {"error": {name: answer["error"][name] for name in ("code", "message")}}
    result = dict(answer["result"])
    if not result.get("isError"):
        first = result["content"][0]["text"].split("\n\n")[0]
        result["content"] = [first if first.startswith("This reply is a VIEW") else "<the data>"]
    return {"result": result}


def play(ask, asked):
    return [{"label": label, "tool": tool, "args": args, "meta": sent, **kept(ask(tool, args, sent))}
            for label, tool, args, sent in asked]


def main():
    program = sys.argv[1]
    documents = [make().document() for _, _, make in DESIGNS]
    everything = calls()
    alone = [(f"what {name} comes to", "get_node", {"node_id": name}, meta([BAKERY, *MEMBERS]))
             for name in ("req:by-proven", "req:by-kept-shut", "req:further", f"xref:{MILL}:req:proven")]
    alone.append(("a walk", "propagate_from", {"seed_ids": ["req:the-oven-is-hot"]}, meta([BAKERY, *MEMBERS])))
    alone.append(("the reasoning", "reasoning_report", {"budget_chars": ROOM, "limit": 500}, meta([BAKERY, *MEMBERS])))
    runs, exports, stamp = [], {}, None
    for name, way, asked in (("hub", "gateway", everything), ("no gateway", "nobody", alone)):
        with Folder() as folder:
            hosted = Hub(program, folder, documents, gateway=way == "gateway")
            try:
                if name == "hub":
                    for place, (word, design, _) in enumerate(DESIGNS):
                        sent = {"reflow2/readable_graph_ids": [design]}
                        answer = hosted.open(place).call("export_graph", {}, sent)
                        export = answer["result"]["structuredContent"]
                        stamp = stamp or export.pop("stamp")
                        exports[word] = {part: export[part] for part in ("content_hash", "edges", "graph_id", "nodes")}
                session = hosted.open(0)
                runs.append({"run": name, "way": way, "calls": play(session.call, asked)})
            finally:
                hosted.stop()
    with Folder() as folder:
        with open(f"{folder.path}/in.json", "w") as file:
            json.dump(dict(exports["bakery"], stamp=stamp), file)
        session = Session(program, folder, kept_in=f"{folder.path}/graph")
        try:
            taken = session.call("import_graph", {"path": f"{folder.path}/in.json"})
            assert not taken["result"].get("isError"), taken
            runs.append({"run": "own machine", "way": "own", "calls": play(session.call, alone)})
        finally:
            session.stop()
    today = datetime.date.today().isoformat()
    with open(OUT, "w") as file:
        file.write(f'{{\n"captured": "reflow2-mcp 0.105.0, on made-up designs, on {today}",\n"designs": {{\n')
        file.write(",\n".join(f"{written(word)}: {written(export)}" for word, export in exports.items()))
        file.write('\n},\n"runs": [\n')
        for n, run in enumerate(runs):
            file.write(f'{{"run": {written(run["run"])}, "way": {written(run["way"])}, "calls": [\n')
            file.write(",\n".join(map(written, run["calls"])))
            file.write("\n]}" + (",\n" if n + 1 < len(runs) else "\n"))
        file.write(f'],\n"stamp": {written(stamp)}\n}}\n')
    print({run["run"]: len(run["calls"]) for run in runs})


if __name__ == "__main__":
    main()
