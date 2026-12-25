#!/usr/bin/env python3
"""Make crates/tools/tests/captured/reasoning/read_back.json: what reflow2 0.105.0's `reasoning_report` answers a page at a
time, held to a size, of one claim, of a claim in parts, and of what is not there.

    python3 tools/reflow2-tests/reasoning_read_back.py <a clone of reflow2> <the reflow2-mcp 0.105.0 program>

`lines_of_reasoning.py` keeps the whole report of every design; this keeps what a caller who names a size, a page or a claim
is answered. The calls are of three kinds. Those of reflow2's own server tests of the report, each made on the design as the
test had it then. The same questions, over and over, of a few of the made-up designs that `made_designs.json` holds, and of
two made here: one of more claims than a read goes through, and one with no name on it. And the calls of `ORDERS`, which
write a prediction and a result one after the other, since which came first is read from the times the program itself
recorded, and an imported design has none of its own.
"""

import json
import re
import sys
from bisect import bisect
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timezone
from pathlib import Path

from lines_of_reasoning import HERE, SaidOnce, Watched, Watcher, loads_a_real_design, plain
from own_tests import REAL, Context
from program import Folder, Session, as_kept, compact, written
from reflow2_source import Source, tests

ABOUT = (
    "What reflow2 0.105.0's `reasoning_report` answered (tools/reflow2-tests/reasoning_read_back.py). A design is held in "
    "`export`, or is the one of that name in made_designs.json. `from` is the reflow2 server test that asked, or `made`. "
    "`asked` are the calls, each with its `args` and what it `says`, or the words it was `refused` with. `orders` are made "
    "by `calls` on an empty design, and in what they say each time is put as the place of the call it was recorded in. Said once: an "
    'object `{"#": n}` stands for `parts[n]`.'
)
TOOL = "reasoning_report"


# --- what reflow2's own tests ask -------------------------------------------------------------------------------------


class Asked(Watched):
    """A design that also keeps each call of the report, with the design as it stood."""

    def __init__(self, *arguments):
        super().__init__(*arguments)
        self.asks = []

    def call(self, tool, args, meta=None):
        if tool == TOOL and self.session and "map" not in args:
            self.changed = self.changed or not self.states
            self.look()
            self.asks.append((self.states[-1], json.loads(json.dumps(args))))
        return super().call(tool, args, meta)


class Asker(Watcher):
    def new(self):
        design = Asked(len(self.srv), self.log, self.context)
        self.srv.append(design)
        return design


def asked_by_the_tests(context):
    """Each design a server test asked the report of, and what it asked."""
    from follow import TestFile

    source = context.source
    asking = [t for t in tests(source) if TOOL in t[3] and not loads_a_real_design(source, t)]
    files = {path: TestFile(source, path) for path in {t[1] for t in asking}}

    def follow(test):
        follower = Asker(files[test[1]], [], context)
        try:
            ended = follower.run(test[2])
        except (TypeError, KeyError, ValueError, AttributeError) as fault:
            ended = f"not followed on: {fault}"
        return ended, [ask for design in follower.srv for ask in design.asks]

    with ThreadPoolExecutor(6) as workers:
        done = list(workers.map(follow, asking))
    found = {}
    for (_, path, name, _), (ended, asks) in zip(asking, done):
        test = f"{Path(path).stem}::{name}"
        if ended != "ran":
            print(f"  {test}: {ended[:160]} ({len(asks)} calls)")
        for state, args in asks:
            export = plain(state)
            if REAL.search(compact(export)):
                continue
            kept = found.setdefault((test, compact(export)), {"from": test, "export": export, "asked": []})
            if args not in kept["asked"]:
                kept["asked"].append(args)
    return list(found.values())


# --- what is asked of the made-up designs -----------------------------------------------------------------------------

SIZES = (500, 1_500, 3_000, 5_000, 8_000, 12_000, 20_000)
# The designs, each with the claims it is asked about.
OF_THE_MADE = {
    "failed_routes": 3,
    "many_lines": 2,
    "long_lists_of_debt": 1,
    "objections": 2,
    "objections_to_a_step": 1,
    "graded_evidence": 1,
    "cited_results": 1,
    "contested_decisions": 3,
    "rulings_given_a_model": 1,
    "independence": 1,
    "falsum": 1,
    "no_reasoning": 0,
}


def grid(claims):
    """The same questions of every design, and of the claims named."""
    asked = [{}, {"limit": 1}, {"limit": 0}, {"limit": 4, "offset": 3}, {"offset": 100_000}, {"claim": "req:nowhere"}]
    asked += [{"budget_chars": size} for size in SIZES]
    asked += [{"budget_chars": 4_000, "offset": 2}, {"budget_chars": 1_500, "part_offset": 0}, {"part_offset": 0}]
    for claim in claims:
        asked += [{"claim": claim}, {"claim": claim, "limit": 2}]
        asked += [{"claim": claim, "budget_chars": size} for size in SIZES[1:5]]
        asked += [{"claim": claim, "budget_chars": 3_000, "part_offset": part} for part in (0, 1, 2, 99)]
        asked += [{"claim": claim, "part_offset": 1}, {"claim": claim, "limit": 2, "offset": 1, "part_offset": 0}]
    return asked


def largest(design, how_many):
    """The ids of the claims that take the most to say, largest first."""
    whole = next(a for a in design["answers"] if a["tool"] == TOOL and "claim" not in a["args"])
    claims = sorted(whole["says"]["claims"], key=lambda claim: (-len(compact(claim)), claim["id"]))
    return [claim["id"] for claim in claims[:how_many]]


def record(kind, node, **said):
    return {"node_type": kind, "node_id": node, "properties": said}


def link(kind, one, other, **said):
    return {"edge_type": kind, "from_id": one, "to_id": other, "properties": said}


def past_what_is_read():
    """More statements than a read goes through."""
    stones = [
        record("Requirement", f"req:stone-{n:03}", name="A stone", statement="It lies here.", statement_kind="lemma")
        for n in range(512)
    ]
    return {"graph_id": "past-what-is-read", "nodes": stones, "edges": []}


def of_many_parts():
    """One claim with many steps, routes and objections, whose premises have long reasons, beneath another."""
    nodes = [
        record("Requirement", "req:the-bridge-holds", name="The bridge holds",
               statement="The old bridge carries a loaded cart. " * 6, statement_kind="theorem"),
        record("Requirement", "req:the-road-is-open", name="The road is open", statement="A cart can reach the mill.",
               statement_kind="theorem"),
        record("Inference", "inf:the-road", rule="all", warrant="The bridge is the only narrow place."),
    ]
    edges = [link("PREMISE_OF", "req:the-bridge-holds", "inf:the-road"), link("CONCLUDES", "inf:the-road", "req:the-road-is-open")]
    for n in range(7):
        given, step = f"req:beam-{n}-is-sound", f"inf:by-beam-{n}"
        nodes.append(record("Requirement", given, name=f"Beam {n} is sound", statement=f"Beam {n} was tapped. " * (n + 1),
                            statement_kind="theorem", taken_as_given=True))
        nodes.append(record("Inference", step, rule="all", warrant=f"Beam {n} carries it alone. " * (n + 2)))
        edges += [link("PREMISE_OF", given, step), link("CONCLUDES", step, "req:the-bridge-holds")]
    for n in range(5):
        nodes.append(record("Requirement", f"req:by-prop-{n}", name=f"Prop {n}", statement=f"Set a prop at pier {n}. " * 4,
                            statement_kind="failed_route", route_to="req:the-bridge-holds",
                            fails_at="where the prop meets the bed", fails_because="The bed is sand. " * (2 * n + 1)))
        nodes.append(record("Requirement", f"req:doubt-{n}", name=f"Doubt {n}", statement=f"Pier {n} leans. " * 5,
                            statement_kind="objection"))
        edges.append(link("CONTRADICTS", f"req:doubt-{n}", "req:the-bridge-holds", alignment="opposing",
                          evidence="It was seen from the bank."))
    return {"graph_id": "of-many-parts", "nodes": nodes, "edges": edges}


MADE_HERE = (
    ("past_what_is_read", past_what_is_read, [{"limit": 1}, {"limit": 2, "offset": 499}, {"limit": 1, "budget_chars": 3_000}]),
    ("of_many_parts", of_many_parts, None),
)


# --- which came first -------------------------------------------------------------------------------------------------

PREDICTION = ("add_requirement", {"id": "req:it-falls", "name": "It falls", "statement": "With the gate shut the water falls.",
                                  "statement_kind": "proposition"})
CLAIM = ("add_requirement", {"id": "req:the-gate-leaks", "name": "The gate leaks", "statement": "The gate leaks at its foot.",
                             "statement_kind": "conjecture"})
RESULT = ("add_constraint", {"id": "con:it-fell", "name": "It fell", "statement": "The water fell by a hand.",
                             "statement_kind": "evidence", "source_reliability": "B", "information_credibility": "2",
                             "reported_at": "1999-01-01"})
STEP = (
    ("create_node", {"node_type": "Inference", "id": "inf:it-bears", "props": {
        "name": "It bears on it", "rule": "all", "warrant": "A fall was foretold and a fall was seen."}}),
    ("create_edge", {"edge_type": "PREMISE_OF", "from_id": "con:it-fell", "to_id": "inf:it-bears"}),
    ("create_edge", {"edge_type": "PREMISE_OF", "from_id": "req:it-falls", "to_id": "inf:it-bears"}),
    ("create_edge", {"edge_type": "CONCLUDES", "from_id": "inf:it-bears", "to_id": "req:the-gate-leaks"}),
)
AGAINST = ("create_edge", {"edge_type": "CONTRADICTS", "from_id": "con:it-fell", "to_id": "req:it-falls",
                           "props": {"alignment": "opposing", "evidence": "It fell too far."}})
REVISED = ("replace_text", {"node_id": "req:it-falls", "field": "statement", "old": "falls", "new": "falls by a hand"})
KEPT = (
    ("add_epoch", {"id": "epoch:now", "name": "Now", "epoch_type": "revision", "sequence": 1}),
    ("snapshot_before_change", {"epoch_id": "epoch:now", "change_event_id": "chg:exact", "name": "It is made exact",
                                "target_id": "req:it-falls", "change_type": "scope_change", "action": "modified"}),
)
ORDERS = {
    "stated_before": (PREDICTION, CLAIM, RESULT, *STEP),
    "stated_after": (RESULT, PREDICTION, CLAIM, *STEP),
    "revised_after": (PREDICTION, CLAIM, RESULT, *STEP, REVISED),
    "revised_after_with_its_wording_kept": (PREDICTION, CLAIM, RESULT, *STEP, *KEPT, REVISED),
    "against_a_claim": (PREDICTION, RESULT, AGAINST),
}
A_TIME = re.compile(r"20\d\d-\d\d-\d\dT[0-9:.]+Z")


def by_place(says, began):
    """What was said with each time as the place, among the calls whose times are said, of the call it was recorded in; and
    a day named in an id taken out. reflow2 stamps what one call makes at more than one time, a moment apart."""
    text = compact(says)
    of_call = {time: bisect(began, moment(time)) for time in A_TIME.findall(text)}
    places = {call: f"<time {place}>" for place, call in enumerate(sorted(set(of_call.values())))}
    text = A_TIME.sub(lambda found: places[of_call[found.group(0)]], text)
    return json.loads(re.sub(r"20\d\d-\d\d-\d\d(?!T)", "<day>", text))


def moment(time):
    return datetime.fromisoformat(re.sub(r"(\.\d{6})\d+", r"\1", time).replace("Z", "+00:00"))


def order(program, folder, calls):
    session = Session(program, folder)
    began = []
    for tool, args in calls:
        began.append(datetime.now(timezone.utc))
        answer = session.call(tool, args)
        if "error" in answer or answer["result"].get("isError"):
            raise RuntimeError(f"{tool}: {json.dumps(answer)[:600]}")
    says = said_of(session, {})
    session.stop()
    return by_place(says["says"], began)


# --- what is kept -----------------------------------------------------------------------------------------------------


def said_of(session, args):
    kept = as_kept(TOOL, session.call(TOOL, args))
    if "error" in kept:
        return {"args": args, "refused": kept["error"]}
    result = kept["result"]
    if result.get("isError"):
        return {"args": args, "refused": result}
    data = result["structuredContent"]
    for passing in ("cues", "loop_hint", "_meta"):
        data.pop(passing, None)
    return {"args": args, "says": data}


def whole(value, parts):
    if isinstance(value, dict):
        if list(value) == ["#"]:
            return whole(parts[value["#"]], parts)
        return {name: whole(inner, parts) for name, inner in value.items()}
    return [whole(inner, parts) for inner in value] if isinstance(value, list) else value


def main():
    sys.setrecursionlimit(20000)
    source, program = Source(sys.argv[1]), str(Path(sys.argv[2]).resolve())
    held = json.loads((HERE / "made_designs.json").read_text())
    made = {d["name"]: whole(d, held["parts"]) for d in held["designs"]}
    designs = []
    for name, how_many in OF_THE_MADE.items():
        asked = grid(largest(made[name], how_many))
        designs.append({"name": name, "from": "made", "export": made[name]["export"], "asked": asked})
    for name, export, asked in MADE_HERE:
        asked = asked or grid(["req:the-bridge-holds", "req:the-road-is-open"])
        designs.append({"name": name, "from": "made", "export": export(), "asked": asked})
    with Folder() as folder:
        followed = asked_by_the_tests(Context(source, program, folder))
        followed.sort(key=lambda design: (design["from"], compact(design["export"])))
        for place, design in enumerate(followed):
            designs.append({"name": f"{design['from']}#{place + 1}", **design})

        def ask(design):
            first = Session(program, folder)
            answer = first.call("import_graph", {"document": design["export"]})
            if "error" in answer or answer["result"].get("isError"):
                raise RuntimeError(f"{design['name']}: not imported: {json.dumps(answer)[:800]}")
            asked = [said_of(first, args) for args in design["asked"]]
            first.stop()
            return dict(design, asked=asked)

        with ThreadPoolExecutor(6) as workers:
            designs = list(workers.map(ask, designs))
        orders = [
            {"name": name, "calls": [{"tool": tool, "args": args} for tool, args in calls], "says": order(program, folder, calls)}
            for name, calls in ORDERS.items()
        ]
    for design in designs:
        if design["name"] in made:
            del design["export"]
    once = SaidOnce([designs, orders])
    lines = [once.fold(design) for design in designs]
    orders = [once.fold(one) for one in orders]
    with open(HERE / "read_back.json", "w") as file:
        file.write(f'{{"about": {written(ABOUT)},\n"parts": [\n' + ",\n".join(map(written, once.parts)))
        file.write('\n],\n"orders": [\n' + ",\n".join(map(written, orders)))
        file.write('\n],\n"designs": [\n' + ",\n".join(map(written, lines)) + "\n]}\n")
    print(f"{len(designs)} designs, {sum(len(d['asked']) for d in designs)} calls, {len(orders)} orders")


if __name__ == "__main__":
    main()
