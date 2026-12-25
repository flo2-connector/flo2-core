#!/usr/bin/env python3
"""Make crates/tools/tests/captured/reasoning/: what reflow2 0.105.0 answers on designs that hold lines of reasoning.

    python3 tools/reflow2-tests/lines_of_reasoning.py <a clone of reflow2> <the reflow2-mcp 0.105.0 program>

The designs are of two kinds. reflow2's own server tests that ask for reasoning to be judged, which `own_tests.py`
leaves out, are followed on the program, and the design is exported as it stood at each read that came after a change.
`reasoning_designs.py` holds made-up ones, a rule or two each, for what those tests do not reach. Every design is then
brought into a new session with `import_graph` and the reads of a line of reasoning are asked of it (`asked_of`).

A followed design is kept while it adds an answer unlike in kind to those of the designs before it (`kinds`), the
made-up ones being first and the small ones before the large. Left out before that: the designs a test loads from the
record of a real one, and the few of hundreds of records. A real person's or company's name that a test uses is
replaced by a made-up one in the design, before reflow2 is asked.
"""

import datetime
import json
import re
import sys
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from follow import NONE, Design, Follower, TestFile
from own_tests import REAL, Context, without
from program import Folder, Session, as_kept, compact, written
from reasoning_designs import MADE
from reflow2_source import CAPTURED, Source, tests

ABOUT = (
    "What reflow2 0.105.0 answered on designs that hold lines of reasoning (tools/reflow2-tests/lines_of_reasoning.py). "
    "`export` is the design as reflow2 exported it, which was imported into the session that was asked. `from` is the "
    "reflow2 server test that built it, or `made`. `answers` are what the program said, each with its `tool` and "
    "`args`: of `get_node` only the worked-out fields, and under `arguments` the `argument` of each link that names "
    "one; of the other tools the whole answer. A record of which nothing is worked out is not listed. "
    "The defects are in the order of their text, reflow2's own changing from one asking to the next. Said once: an "
    'object `{"#": n}` stands for `parts[n]`.'
)
HERE = CAPTURED / "reasoning"

# A test is followed when it calls one of these tools, or reads one of these fields of an answer.
JUDGES = {"add_inference", "reasoning_report"}
JUDGED = (
    "inference_reading statement_reading foundations proof_status foundations_and_proof failed_route reason_to_exist "
    "test_reading check_conditions now_refuted hypothesis_block argued_by conclusion_does_not_follow "
    "unconfirmed_reasoning reasoning_not_as_stated inferences rulings_lost checks_gone_stale objections_returning "
    "arguments_lost reasons_to_exist_lost equivalents_reached reasoning"
).split()
# What reflow2's authors recorded of a real design has no place here. A test that loads one of these is left out, and
# made-up designs cover the rules it asks about.
OF_A_REAL_DESIGN = re.compile(
    r'const (\w+): &str =\s*include_str!\(\s*"[^"]*/(?:proof_trial|argument_trial|poc_case|split_capstone)'
)
AT_MOST_RECORDS = 400
# Names of people and of a company that the tests take from the world, and the made-up ones put in their place.
STAND_INS = (
    ("Satterthwaite", "Sanderling"),
    ("Bonferroni", "Bramblewick"),
    ("Lindemann, Math. Ann. 20 (1882) 213–225", "Linnetby, Orchard Notes 3 (1902) 11–14"),
    ("Lindemann", "Linnetby"),
    ("Euclid", "Eustace"),
    ("Student's", "Starling's"),
    ("OpenAI", "Openfield"),
    ("Welch", "Wrenley"),
)

# What `get_node` works out of a record from a line of reasoning.
WORKED_OUT = (
    "inference_reading statement_reading foundations proof_status foundations_and_proof failed_route reason_to_exist "
    "test_reading check_conditions"
).split()
ROOM = 20_000_000
WHOLE = (
    ("loop_status", {"budget_chars": ROOM, "time_budget_ms": 60_000}),
    ("detect_gaps", {"budget_chars": ROOM}),
    ("detect_defects", {"budget_chars": ROOM}),
    ("graph_report", {"budget_chars": ROOM}),
    ("closure_report", {}),
    ("reasoning_report", {"budget_chars": ROOM, "limit": 500}),
)
# What differs from one asking to the next, or turns on the session or the time of day.
PASSING = {"content_hash", "cues", "loop_hint", "_meta", "elapsed_ms", "time_budget", "session", "served_by"}


# --- the designs the server tests build -------------------------------------------------------------------------------


class Watched(Design):
    """A design that is exported at each read that follows a change, and as it stood at the end."""

    def __init__(self, *arguments):
        super().__init__(*arguments)
        self.changed, self.states = False, []

    def look(self):
        if self.changed and self.session:
            answer = self.session.call("export_graph", {"stamps": True})
            self.states.append(answer["result"]["structuredContent"])
            self.changed = False

    def call(self, tool, args, meta=None):
        reads = tool in self.context.reads
        if reads and tool != "export_graph":
            self.look()
        answer = super().call(tool, args, meta)
        self.changed = self.changed or not reads
        return answer

    def stop(self):
        try:
            self.look()
        finally:
            super().stop()


class Watcher(Follower):
    """Follows a test on watched designs."""

    def new(self):
        design = Watched(len(self.srv), self.log, self.context)
        self.srv.append(design)
        return design

    def m2(self, value, name, args):
        if name == "find_map" and isinstance(value, (list, tuple, range)):
            for item in value:
                found = self.clo(args[-1], [item])
                if found is not NONE and found is not None:
                    return found
            return NONE
        return super().m2(value, name, args)


def body_of(text, name):
    """The text of one function of a Rust file, or nothing when the file has none of the name."""
    start = re.search(rf"^ *(?:pub )?(?:async )?fn {name}\b", text, re.M)
    if not start:
        return ""
    indent = re.match(r" *", start.group(0)).group(0)
    end = re.search(rf"^{indent}\}}", text[start.start() :], re.M)
    return text[start.start() :][: end.end() if end else None]


def reached(source, test):
    """The text of a test and of the functions of its file it calls."""
    _, path, name, _ = test
    text, said, waiting, seen = source.read(path), "", [name], set()
    while waiting:
        function = waiting.pop()
        if function not in seen:
            seen.add(function)
            body = body_of(text, function)
            said += body
            waiting += re.findall(r"\b([a-z_0-9]+)\(", body)
    return said


def asks_for_a_judgement(source, test):
    """Whether a test, or a function of its file it calls, asks for reasoning to be judged."""
    named = "|".join(JUDGED)
    return bool(test[3] & JUDGES or re.search(rf"\"(?:{named})\"|\b(?:{named}):", reached(source, test)))


def loads_a_real_design(source, test):
    loaded = OF_A_REAL_DESIGN.findall(source.read(test[1]))
    return any(re.search(rf"\b{name}\b", reached(source, test)) for name in loaded)


def followed_designs(context):
    """Each distinct design of the server tests that ask for a judgement, and how the following of each test ended."""
    source = context.source
    asked = [test for test in tests(source) if asks_for_a_judgement(source, test)]
    files = {path: TestFile(source, path) for path in {test[1] for test in asked}}

    def follow(test):
        follower = Watcher(files[test[1]], [], context)
        try:
            ended = follower.run(test[2])
        except (TypeError, KeyError, ValueError, AttributeError) as fault:
            ended = f"not followed on: {fault}"
        return ended, [state for design in follower.srv for state in design.states]

    with ThreadPoolExecutor(6) as workers:
        done = list(workers.map(follow, asked))
    told, found, seen = [], [], set()
    for (_, path, name, _), (ended, states) in zip(asked, done):
        test = f"{Path(path).stem}::{name}"
        real = loads_a_real_design(source, (test, path, name, None))
        told.append({"test": test, "ended": ended, "real": real})
        for place, state in enumerate(states):
            export = plain(state)
            if compact(export) not in seen and is_judged(export):
                seen.add(compact(export))
                name_of_state, rules = f"{test}#{place + 1}", [name.replace("_", " ")]
                found.append({"name": name_of_state, "from": test, "rules": rules, "export": export, "real": real})
    return told, found


def is_judged(export):
    """Whether a design holds a step, or a test whose outcome is read."""
    return any(n["node_type"] == "Inference" or "hypothesis_test" in n["properties"] for n in export["nodes"])


TODAY = re.compile(
    "(?:" + "|".join(str(datetime.date.today() + datetime.timedelta(days)) for days in (-1, 0, 1)) + ")"
    r"(?:T[0-9:.]+(?:Z|\+00:00)?)?"
)


def with_stand_ins(text):
    """A text with each name a test takes from the world replaced by the made-up one."""
    for real, made_up in STAND_INS:
        for one, other in ((real, made_up), (real.lower(), made_up.lower())):
            text = text.replace(one, other)
    return text


def plain(export, stamps=False):
    """An export with the names replaced, and without what the program wrote of the moment it was made at, unless its
    `stamps` are the design's own."""
    export = {part: export[part] for part in ("graph_id", "nodes", "edges") if part in export}
    text = with_stand_ins(compact(export if stamps else without(export, lambda name: name.startswith("server_"))))
    return json.loads(TODAY.sub(lambda at: "2026-06-01" + "T12:00:00Z" * ("T" in at.group(0)), text))


# --- what is asked ----------------------------------------------------------------------------------------------------


def records_asked(export):
    """The records a line of reasoning says something of, and its premises."""
    chosen = {n["node_id"] for n in export["nodes"] if n["node_type"] in ("Inference", "Verification")}
    chosen |= {n["node_id"] for n in export["nodes"] if n["properties"].get("statement_kind")}
    premises = set()
    for edge in export["edges"]:
        kind, ends = edge["edge_type"], (edge["from_id"], edge["to_id"])
        if kind == "PREMISE_OF":
            premises.add(ends[0])
        elif kind == "CONCLUDES":
            chosen.add(ends[1])
        elif kind == "CONTRADICTS":
            chosen.update(ends)
        elif kind == "GOVERNED_BY" or edge["properties"].get("argued_by"):
            chosen.add(ends[0])
    return sorted(chosen | premises), sorted(premises)


def data_of(tool, answer):
    """What the program said, without what passes. A refusal is a fault here: every read is of what is there."""
    kept = as_kept(tool, answer).get("result", {})
    if "structuredContent" not in kept or kept.get("isError"):
        raise RuntimeError(f"{tool}: {json.dumps(answer)[:400]}")
    data = without(kept["structuredContent"], lambda name: name in PASSING or name.startswith("server_"))
    if tool == "detect_defects":
        # reflow2 gives two defects of one kind now in one order and now in the other.
        data["defects"].sort(key=compact)
    return data


def asked_of(program, folder, document, stamps=False, seeds=None):
    """The design as the program holds it after importing `document`, and what it answers of it."""
    first = Session(program, folder)
    said = first.call("import_graph", {"document": document})
    if "error" in said or said["result"].get("isError"):
        raise RuntimeError(f"not imported: {json.dumps(said)[:2000]}")
    export = plain(first.call("export_graph", {"stamps": True})["result"]["structuredContent"], stamps)
    first.stop()
    session = Session(program, folder)
    session.call("import_graph", {"document": export})
    ids, premises = records_asked(export)
    answers = []
    for name in ids:
        args = {"id": name, "include_edges": {"limit": 1000}, "budget_chars": ROOM}
        data = data_of("get_node", session.call("get_node", args))
        said = {field: data["node"][field] for field in WORKED_OUT if field in data["node"]}
        links = [link for link in data["edges"]["items"] if "argument" in link]
        if links:
            fields = ("edge_type", "from_id", "to_id", "argument")
            said["arguments"] = [{field: link[field] for field in fields} for link in links]
        if said:
            answers.append({"tool": "get_node", "args": {"id": name}, "says": said})
    calls = list(WHOLE)
    decisions = [n for n in export["nodes"] if n["node_type"] == "Decision"]
    held = sorted(n["node_id"] for n in decisions if n["properties"].get("status") == "contested")
    calls += [("reasoning_report", {"budget_chars": ROOM, "limit": 500, "claim": name}) for name in held]
    calls += [("propagate_from", {"seed_ids": [name], "budget_chars": ROOM}) for name in seeds or premises]
    for tool, args in calls:
        answers.append({"tool": tool, "args": args, "says": data_of(tool, session.call(tool, args))})
    session.stop()
    return export, answers


def kinds(export, answers):
    """The kinds of thing said: each value with where it stands in its answer, every id, name and number masked."""
    ids = sorted({n["node_id"] for n in export["nodes"]}, key=len, reverse=True)
    names = {n["properties"].get("name") for n in export["nodes"]} - {None, ""}
    theirs = re.compile("|".join(map(re.escape, ids + sorted(names, key=len, reverse=True))) or "$^")
    said = {text for n in export["nodes"] for text in n["properties"].values() if isinstance(text, str)}
    found = set()

    def walk(where, value):
        if isinstance(value, dict):
            for name, inner in value.items():
                walk(where + (theirs.sub("<id>", name),), inner)
        elif isinstance(value, list):
            for inner in value:
                walk(where, inner)
        elif isinstance(value, str):
            masked = "<its text>" if value in said and " " in value else theirs.sub("<id>", value)
            masked = re.sub(r"<id>(?:[,;] <id>)+", "<ids>", re.sub(r"[0-9.]+", "0", masked))
            found.add((where, masked if len(where) < 9 and len(masked) < 400 else "text"))
        else:
            found.add((where, str(value) if isinstance(value, bool) or not value else "some"))

    for answer in answers:
        walk((answer["tool"],), answer["says"])
    return found


# --- what is kept -----------------------------------------------------------------------------------------------------


def main():
    sys.setrecursionlimit(20000)
    source, program = Source(sys.argv[1]), str(Path(sys.argv[2]).resolve())
    with Folder() as folder:
        told, found = followed_designs(Context(source, program, folder))
        left = {"real": [], "large": [], "alike": []}
        for design in list(found):
            real = design.pop("real") or REAL.search(compact(design["export"]))
            if real or len(design["export"]["nodes"]) > AT_MOST_RECORDS:
                left["real" if real else "large"].append(design["name"])
                found.remove(design)
        found.sort(key=lambda design: (len(design["export"]["nodes"]), design["name"]))
        mine = []
        for d in MADE:
            told_of = {"name": d.name, "from": "made", "rules": d.rules}
            mine.append({**told_of, "export": d.document(), "stamps": d.stamps, "seeds": d.seeds})

        def ask(design):
            try:
                export, answers = asked_of(program, folder, design["export"], *map(design.get, ("stamps", "seeds")))
            except RuntimeError as fault:
                raise RuntimeError(f"{design['name']}: {fault}") from fault
            return dict(design, export=export, answers=answers, kinds=kinds(export, answers))

        with ThreadPoolExecutor(6) as workers:
            asked = list(workers.map(ask, mine + found))
    kept, seen = [], set()
    for design in asked:
        new = design.pop("kinds") - seen
        if design["from"] == "made" or new:
            seen |= new
            kept.append(design)
        else:
            left["alike"].append(design["name"])
    write(kept)
    followed = sum(1 for test in told if test["ended"] == "ran")
    print(f"{len(told)} tests ask for a judgement, {followed} followed to their end")
    for test in told:
        if test["ended"] != "ran":
            print(f"  {test['test']}: {test['ended'][:160]}")
    print(f"{len(mine)} made-up designs, {len(kept) - len(mine)} of the tests' kept")
    for why, names in left.items():
        print(f"left out, {why}: {len(names)}")
        for name in names:
            print(f"  {name}")


class SaidOnce:
    """Whatever the designs of a file would say twice, said once: each is counted first, so that what is said a single
    time stays where it is said."""

    def __init__(self, whole):
        self.parts, self.places, self.times = [], {}, Counter()
        self._count(whole)

    def _count(self, value):
        if isinstance(value, (dict, list, str)) and value:
            key = compact(value)
            self.times[key] += len(key) > 40
            if self.times[key] < 2 and not isinstance(value, str):
                for inner in value.values() if isinstance(value, dict) else value:
                    self._count(inner)

    def fold(self, value):
        key = compact(value)
        if key in self.places:
            return {"#": self.places[key]}
        if isinstance(value, dict):
            folded = {name: self.fold(inner) for name, inner in value.items()}
        elif isinstance(value, list):
            folded = [self.fold(inner) for inner in value]
        else:
            folded = value
        if self.times[key] < 2:
            return folded
        self.places[key] = len(self.parts)
        self.parts.append(folded)
        return {"#": self.places[key]}


def write(kept):
    """The designs in two files, by where they come from, and an index of what each is there for."""
    HERE.mkdir(exist_ok=True)
    index = []
    for file_name, made in (("made_designs.json", True), ("reflow2s_reasoning_tests.json", False)):
        ours = [design for design in kept if (design["from"] == "made") == made]
        once, lines = SaidOnce([[design["export"], design["answers"]] for design in ours]), []
        for design in ours:
            export = design["export"]
            lines.append({"name": design["name"], "from": design["from"], "export": once.fold(export),
                          "answers": [once.fold(answer) for answer in design["answers"]]})
            index.append({
                "name": design["name"],
                "file": file_name,
                "rules": design["rules"],
                "records": len(export["nodes"]),
                "steps": sum(1 for n in export["nodes"] if n["node_type"] == "Inference"),
                "answers": len(design["answers"]),
            })
        with open(HERE / file_name, "w") as file:
            file.write(f'{{\n"about": {written(ABOUT)},\n"parts": [\n')
            file.write(",\n".join(map(compact, once.parts)) + '\n],\n"designs": [\n')
            file.write(",\n".join(map(compact, lines)) + "\n]\n}\n")
    with open(HERE / "index.json", "w") as file:
        file.write('{\n"designs": [\n' + ",\n".join(map(written, index)) + "\n]\n}\n")


if __name__ == "__main__":
    main()
