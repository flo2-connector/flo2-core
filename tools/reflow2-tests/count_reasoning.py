#!/usr/bin/env python3
"""Count how many captured answers on lines of reasoning hold each value reflow2 0.105.0 can give a worked-out field.

    python3 tools/reflow2-tests/count_reasoning.py

It reads crates/tools/tests/captured/reasoning/ (`lines_of_reasoning.py` makes it). A value is looked for where it
stands: `field` or `holder.field`. The script exits 1 when a value is in no answer and `NOT_REACHED` does not say why.
"""

import json
import re
import sys

from reflow2_source import CAPTURED

STATUSES = "proven shown conditional supported contested claimed withdrawn superseded unproven"
# Each field with the values the source can give it (crates/reflow2-core/src/inference.rs, reasoning.rs, equivalence.rs,
# hypothesis.rs, reason_to_exist.rs and failed_route.rs at the tag v0.105.0).
VALUES = (
    ("Truth of a premise", "premises.truth", "holds fails unknown"),
    ("Truth of a claim", "claims.truth", "holds conditional supported fails unknown"),
    ("ProofStatus", "proof_status.status", STATUSES),
    ("Standing of an objection", "objections.standing", "refutes stands answered conceded"),
    ("Verdict of a step", "inference_reading.verdict", "holds fails unknown"),
    ("How a step's verdict holds", "inference_reading.holds_as", "conditional supported"),
    ("Objection to a step", "inference_reading.objected", "defeated contested answered conceded"),
    ("Rule of a step", "inference_reading.rule", "all any k_of_n immediate"),
    ("Confirmation of a step", "confirmation.confirmed_how", "person checker unconfirmed"),
    ("What a premise is read as", "premises.reads_as", "intent delivery"),
    ("How often a premise is used", "premises.uses", "2"),
    ("How an assumption is held", "assumptions.held_as", "supposition principle model"),
    ("Reading of a statement", "statement_reading.reads", STATUSES + " stated inconsistent false failed_route answered "
     "concedes conceded refutes answers stands refuted bridge taken_as_given discharged assumed not_assumed "
     "evidence_unverified cited_as_evidence cited_unverified cited open"),
    ("Reading of a condition", "conditions.reads", "holds conditional refuted contested unsupported"),
    ("Reading of a test", "test_reading.reads", "supported not_rejected unknown"),
    ("Reason to exist", "reason_to_exist.reads", "stands stands_on_acceptance_alone not_settled lost"),
    ("What a decision lends", "governed_by.support", "accepted accepted_and_its_chain_holds "
     "accepted_without_a_holding_chain contested not_settled refuted withdrawn"),
    ("Argument of a link", "argument.reads", "argued argued_conditionally argued_from_evidence refuted unsupported "
     "circular missing"),
    ("Equivalence", "equivalent_to.reads", "asserted conditional holds refuted unsupported"),
    ("What a change does to a step", "inferences.impact", "weakened broken unsupported unknown"),
    ("What a conclusion was", "inferences.conclusion_was", "holds conditional contested refuted unsupported claimed"),
    ("What a conclusion becomes", "inferences.conclusion_reads", "still_supported accepted_without_a_holding_chain "
     "refuted contested claimed open unsupported"),
    ("A part of a conclusion", "parts.reads", "stands refuted unsupported"),
    ("An objection that returns", "objections_returning.now", "stands refutes"),
    ("Order of a prediction", "prediction_order.order", "order_not_recorded imported_not_recorded_here "
     "stated_before_the_result stated_after_the_result revised_after_the_result changed_after_the_result"),
)
# What a step's reading says beside its verdict: a field that is there (and not false or empty) ...
WARNINGS = (
    "circular lines_capped holds_under_any_of withdrawn status_over_time claimed_by assumes "
    "rests_on_bridges rests_on_unverified rests_on_tests conclusion_form establishes rule_node cases generalization "
    "independence"
).split()
# ... or words in its `note`.
NOTES = (
    "it states no k",
    "discontinued by an accepted decision",
    "refuted supposition",
    "is deeper than 64",
    "on its own conclusion",
)
# What the design owes of its reasoning, counted in `loop_status` and `graph_report`: an answer counts when it is not 0.
DEBTS = (
    "unconfirmed_steps uncited_premises stated_foundations shown_not_proven unverified_citations "
    "undischarged_assumptions assumptions_held_on_purpose held_on_the_owners_word awaiting_the_owners_word "
    "generalizations_not_holding independence_not_borne_out cases_not_declared_exhaustive inconsistencies "
    "reasons_lost premises_withdrawn decisions_without_a_holding_chain stale_checks rulings"
).split()
NOT_REACHED = {
    "refutes, of an objection that returns": "a reply the change takes away reads unknown, and an unknown reply still "
    "contests its objection, so the objection stands and never holds again",
    "stated_before_the_result": "it turns on when this store recorded each record, and an import says another store did",
    "stated_after_the_result": "as stated_before_the_result",
    "revised_after_the_result": "as stated_before_the_result",
    "changed_after_the_result": "as stated_before_the_result",
    "is deeper than 64": "said of the step at the end of 64 others, which is evaluated beneath the one asked for and "
    "whose note no answer carries; that one reads unknown",
    "on its own conclusion": "a circle of steps is refused by every write, import_graph included",
}


def answers():
    for path in sorted((CAPTURED / "reasoning").glob("*.json")):
        held = json.loads(path.read_text())
        parts = held.get("parts")
        if parts is None:
            continue

        def whole(value, parts=parts):
            if isinstance(value, dict):
                if set(value) == {"#"}:
                    return whole(parts[value["#"]])
                return {name: whole(inner) for name, inner in value.items()}
            return [whole(inner) for inner in value] if isinstance(value, list) else value

        for design in held["designs"]:
            for answer in design["answers"]:
                yield whole(answer)["says"]


def told(value, holder=""):
    """Each (holder, field, value) an answer holds, the holder being the nearest field above that is not a list's."""
    if isinstance(value, dict):
        for name, inner in value.items():
            yield holder, name, inner
            yield from told(inner, name)
    elif isinstance(value, list):
        for inner in value:
            yield from told(inner, holder)


def main():
    sys.setrecursionlimit(20000)
    counts, total = {}, 0
    for answer in answers():
        total += 1
        seen = set()
        for holder, name, value in told(answer):
            if isinstance(value, (str, int)):
                value = str(value)
                seen.add((f"{holder}.{name}", value))
                if name == "note" and holder in ("inference_reading", "support"):
                    seen.update(("note", words) for words in NOTES if words in value)
            if holder in ("inference_reading", "support") and name in WARNINGS and value:
                seen.add(("warning", name))
            if holder == "reasoning" and name in DEBTS and value:
                seen.add(("debt", name))
        for one in seen:
            counts[one] = counts.get(one, 0) + 1
    print(f"{total} answers")
    missing = []

    def line(title, pairs):
        said = []
        for value, count, reason in pairs:
            said.append(f"{value} {count}")
            if not count and reason not in NOT_REACHED:
                missing.append(f"{title}: {value}")
        print(f"{title}: {', '.join(said)}")

    for title, where, values in VALUES:
        returning = where == "objections_returning.now"
        line(title, [(v, counts.get((where, v), 0), f"{v}, of an objection that returns" if returning else v)
                     for v in values.split()])
    line("Beside a step's verdict", [(name, counts.get(("warning", name), 0), name) for name in WARNINGS])
    line("In a step's note", [(f"“{words}”", counts.get(("note", words), 0), words) for words in NOTES])
    line("Owed", [(name, counts.get(("debt", name), 0), name) for name in DEBTS])
    for value, reason in NOT_REACHED.items():
        print(f"not reached: {value}: {reason}")
    for value in missing:
        print(f"IN NO ANSWER: {value}")
    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main())
