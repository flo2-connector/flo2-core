#!/usr/bin/env python3
"""Make crates/tools/tests/captured/reflow2s_own_tests.json: what reflow2 0.105.0 answers to the calls its own server
tests make.

    python3 tools/reflow2-tests/own_tests.py <a clone of reflow2> <the reflow2-mcp 0.105.0 program>

Each test function that calls a kept tool is followed on the program (`follow.py`). Its calls of kept tools are kept with
their answers, by design. A call of a tool flo2-core does not keep cannot be made there, so where one wrote to the design
the calls after it are kept as on another design, which starts from the export of what the first had become.

What is left out: the tests that ask for a line of reasoning to be judged, which flo2-core does not do; a design whose
every call was answered alike on another; the few designs of hundreds of records, whose size the reports' own
captures hold; and the few that hold a real person's words. Whatever would be said twice is said once.
Where a test names a real person, a made-up one is put in the name's place before it is followed.
"""

import json
import re
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from follow import Follower, TestFile
from program import Folder, written
from reflow2_source import CAPTURED, Source, all_tools, kept_tools, tests

ABOUT = (
    "What reflow2 0.105.0 answered to the calls its own server tests make: each test function was read from its source at "
    "the tag v0.105.0 and followed, call by call, on the program (tools/reflow2-tests/own_tests.py). A design starts "
    "empty, or from `export`: the design as it stood once the test had called a tool flo2-core does not keep. `test` is the "
    "function a design's calls come from, and a call answered alike elsewhere is kept once. Said once: an object "
    '`{"#": n}` stands for `parts[n]`. The texts of the skills and of the instructions are left out, and so is a tool\'s '
    "published schema in `find_tools`."
)

# The tools whose use makes a test one of the reasoning evaluator's, or of a session's own `writes_for`.
NOT_FOLLOWED = {"add_inference", "derived_report", "reasoning_report", "writes_for"}
# Designs of hundreds of records, or of the reasoning tests' own proofs.
LARGE = {
    "a_change_touching_every_part_fits_and_names_its_silent_seeds_once",
    "a_premise_that_stops_holding_makes_the_decisions_support_visibly_broken",
    "a_single_node_larger_than_the_budget_is_still_returned",
    "derived_covers_the_owners_words_chosen_through_a_decision",
    "every_governed_requirement_reads_its_reason_to_exist",
    "every_shape_of_the_composed_reply_holds_every_budget_and_keeps_its_counts",
    "every_statement_of_the_proof_trial_is_written_with_no_distinct_from",
    "the_default_stops_growing_with_the_check_count_and_the_roll_does_not",
    "the_every_budget_read_is_bounded",
    "the_served_recipe_says_how_alpha_is_spent",
}
# It asks what a session finds from its client's name, which flo2-core does not look for.
BY_THE_CLIENTS_NAME = "the_clients_own_name_finds_its_agent_and_never_mints_one"
# Each makes the same four calls two hundred times over, to measure; the first few are kept.
MEASUREMENTS = {"probe_a_node_creating_write", "probe_b_property_only_write"}
AT_MOST = 150_000
REAL = re.compile(r"claude\.ai/code|\bAnthony\b|\bajs\b")
# The tests whose answers turn on when a record was made keep the times in the designs they start from.
BY_THE_TIMES = ("every_open_increment", "an_increment_is_closed", "a_prediction_reads")


class Context:
    def __init__(self, source, program, folder):
        self.source, self.program, self.folder = source, program, folder
        self.tools, self.kept, self.reads = all_tools(), kept_tools(), set()
        for path in source.files_named("tools/toolsnaps/", ".json"):
            entry = json.loads(source.read(path))
            if entry.get("annotations", {}).get("readOnlyHint"):
                self.reads.add(entry["name"])


def compact(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"))


def without(value, dropped):
    """`value` without each member `dropped` says yes to."""
    if isinstance(value, dict):
        return {k: without(v, dropped) for k, v in value.items() if not dropped(k)}
    if isinstance(value, list):
        return [without(inner, dropped) for inner in value]
    return value


def designs_of(name, log, kept):
    """A test's calls of kept tools, by design."""
    by_program = {}
    for event in log:
        by_program.setdefault(event["svc"], []).append(event)
    found = []
    for events in by_program.values():
        design = {"test": name, "export": None, "calls": []}
        for event in events:
            if "export" in event:
                if design["calls"]:
                    found.append(design)
                export = without(event["export"], lambda k: False)
                for left_out in ("stamp", "content_hash", "note"):
                    export.pop(left_out, None)
                design = {"test": name, "export": export, "calls": []}
            elif event["tool"] in kept:
                fields = ("tool", "args", "meta", "result", "error")
                design["calls"].append({k: event[k] for k in fields if k in event})
        if design["calls"]:
            found.append(design)
    return found


def said(call):
    """What a call asks and is answered, without what differs from one asking to the next."""
    noise = ("content_hash", "cues", "loop_hint", "_meta")
    answer = {k: call[k] for k in ("result", "error") if k in call}
    answer = without(answer, lambda k: k in noise or k.startswith("server_"))
    return compact([call["tool"], call["args"], answer])


def names_a_person(design):
    """Whether a design holds the words of a real person or of a real session, as some of reflow2's fixtures do: the
    captures hold made-up designs only. The schema's own texts name who decided them, and are the same in flo2-core.
    """
    asked = [call for call in design["calls"] if call["tool"] != "describe_schema"]
    return bool(REAL.search(compact([design["export"], asked])))


def chosen(found):
    """The designs kept: each that holds a call answered as in no other, the ones of most calls first."""
    kept, seen = [], set()
    for design in sorted(found, key=lambda design: -len(design["calls"])):
        function = design["test"].split("::")[1]
        large = function in LARGE or len(json.dumps(design)) > AT_MOST
        unread = '"fnname"' in json.dumps(design["calls"])
        if large or unread or function == BY_THE_CLIENTS_NAME or names_a_person(design):
            continue
        if function in MEASUREMENTS:
            design["calls"] = design["calls"][:20]
        new = {said(call) for call in design["calls"]} - seen
        if new:
            seen |= new
            kept.append(design)
    return sorted(kept, key=lambda design: design["test"])


class Once:
    """Whatever a file would say twice, said once."""

    def __init__(self):
        self.parts, self.places = [], {}

    def _part(self, value):
        key = compact(value)
        if key not in self.places:
            self.places[key] = len(self.parts)
            self.parts.append(value)
        return {"#": self.places[key]}

    def fold(self, value):
        if isinstance(value, dict):
            folded = {name: self.fold(inner) for name, inner in value.items()}
            record = "properties" in value and ("node_id" in value or "edge_type" in value)
            long = len(folded) > 1 and len(compact(folded)) > 260
            return self._part(folded) if record or long else folded
        if isinstance(value, list):
            return [self.fold(inner) for inner in value]
        if isinstance(value, str) and len(value) > 200:
            return self._part(value)
        return value


def main():
    sys.setrecursionlimit(20000)
    source, program = Source(sys.argv[1]), str(Path(sys.argv[2]).resolve())
    with Folder() as folder:
        context = Context(source, program, folder)
        asked = [test for test in tests(source) if test[3] & context.kept]
        asked = [test for test in asked if test[1].startswith("crates/reflow2-mcp/tests/")]
        files = {path: TestFile(source, path) for path in {test[1] for test in asked}}
        stamps = []

        def followed(test):
            _, path, name, _ = test
            log = []
            try:
                ended = Follower(files[path], log, context).run(name)
            except (TypeError, KeyError, ValueError, AttributeError) as fault:
                # What the reading did not foresee: the calls made so far are kept.
                ended = f"not followed on: {fault}"
            if NOT_FOLLOWED & {event.get("tool") for event in log}:
                return ended, []
            stamps.extend(event["export"]["stamp"] for event in log if "export" in event)
            return ended, designs_of(f"{Path(path).stem}::{name}", log, context.kept)

        with ThreadPoolExecutor(6) as workers:
            done = list(workers.map(followed, asked))
    found = [design for _, designs in done for design in designs]
    kept, once, designs = chosen(found), Once(), []
    for design in kept:
        if design["export"] and not design["test"].startswith(BY_THE_TIMES):
            design["export"] = without(design["export"], lambda k: k.startswith("server_"))
        export = once.fold(design["export"]) if design["export"] else None
        calls = [once.fold(call) for call in design["calls"]]
        designs.append({"test": design["test"], "export": export, "calls": calls})
    with open(CAPTURED / "reflow2s_own_tests.json", "w") as file:
        file.write(f'{{\n"about": {written(ABOUT)},\n"stamp": {written(stamps[0])},\n"parts": [\n')
        file.write(",\n".join(map(compact, once.parts)) + '\n],\n"designs": [\n')
        file.write(",\n".join(map(compact, designs)) + "\n]\n}\n")
    ended = sum(1 for how, _ in done if how == "ran")
    calls = sum(len(design["calls"]) for design in kept)
    print(f"{len(asked)} tests, {ended} followed to their end, {len(found)} designs")
    print(f"kept: {len(kept)} designs, {calls} calls")


if __name__ == "__main__":
    main()
