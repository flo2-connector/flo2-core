//! `repair_report` and `choices_in_doubt`, beside reflow2 0.105.0's, on the same designs (build 5 step 15).
//!
//! `captured/doubt_and_repair.json` holds eight designs reflow2 made in memory on 2026-12-15, each exported before
//! any call, and its reply or refusal to every call made on it, in order. Both tools are asked on each:
//!
//! - nothing recorded: the two empty answers; an argument `repair_report` does not take, twice; and
//!   `choices_in_doubt` with a small budget, a budget of nothing, two budgets that are not a count, and an argument
//!   it does not take;
//! - repairs nobody labelled, none told after the fact, and some; repairs labelled every way (corrected, contained
//!   with and without the fix it stands in for, unstated, a change that is no repair, a repair an accepted decision
//!   withdrew and one a proposed decision names); and every repair labelled;
//! - bad news of every kind reaching choices every way: a failed run, a check recorded failing, both at once, an
//!   unresolved drift on one file and on two, an open defect finding by its name, by its statement and bare; news
//!   two and three hops from a choice, by two roads, on a governed check itself, under a proposed, a rejected and a
//!   superseded choice, and under none; closed findings, a resolved drift and a drift about nothing; and checks a
//!   run found passing under each choice; asked whole, and at three budgets;
//! - bad news with no accepted choice anywhere, and only good news.
//!
//! Here each export is imported and each call made in the same order. Every reply and every refusal must be
//! reflow2's, field for field. No difference from reflow2 shows in a reply.

use serde_json::{Value, json};
use tools::list::Access;
use tools::served::{Handler, find};

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{call, captured, design_named, difference, imported, masked, said_as_here};

const CAPTURED: &str = include_str!("captured/doubt_and_repair.json");
const REPAIRS: &str = "repair_report";
const DOUBT: &str = "choices_in_doubt";

#[test]
fn both_reports_answer_as_reflow2_does() {
    let captured = captured(CAPTURED);
    let (mut repairs, mut doubts, mut refusals) = (0, 0, 0);
    for d in captured["designs"].as_array().unwrap() {
        let name = d["design"].as_str().unwrap();
        let open = imported(&captured["stamp"], &d["export"]);
        for (i, c) in d["calls"].as_array().unwrap().iter().enumerate() {
            let label = c["label"].as_str().unwrap();
            let tool = c["tool"].as_str().unwrap();
            let at = format!("{name}, call {i} ({label})");
            let called = call(&open, tool, &c["args"]);
            assert!(!called.committed, "{at}: nothing is written");
            if let Some(Value::String(words)) = c.get("refused") {
                assert_eq!(called.answer, Err(said_as_here(words)), "{at}");
                assert_eq!(called.reads, 0, "{at}: refused before the design is read");
                refusals += 1;
                continue;
            }
            let ours = masked(
                called
                    .answer
                    .unwrap_or_else(|w| panic!("{at} refused: {w}")),
            );
            let mut theirs = masked(c["reply"].clone());
            // reflow2's hints on what to call next come later here, with `callpath`'s.
            if let Some(o) = theirs.as_object_mut() {
                o.remove("cues");
            }
            assert!(ours == theirs, "{at}: {:?}", difference(&ours, &theirs, ""));
            if tool == REPAIRS {
                repairs += 1;
            } else {
                assert_eq!(tool, DOUBT);
                doubts += 1;
            }
        }
    }
    assert_eq!((repairs, doubts, refusals), (8, 13, 5));
}

#[test]
fn the_choices_come_in_id_order_whatever_stands_behind_each() {
    let captured = captured(CAPTURED);
    let open = design_named(&captured, "bad news of every kind");
    let reply = call(&open, DOUBT, &json!({})).answer.unwrap();
    let listed: Vec<(&str, usize)> = reply["decisions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            (
                d["decision_id"].as_str().unwrap(),
                d["evidence"].as_array().unwrap().len(),
            )
        })
        .collect();
    assert_eq!(
        listed,
        [("dec:a", 11), ("dec:b", 11), ("dec:c", 2)],
        "in id order: the one with the least behind it is not moved"
    );
    // Each piece of news is stated once, however many choices it reaches.
    let stated = reply["evidence"].as_object().unwrap();
    for d in reply["decisions"].as_array().unwrap() {
        for e in d["evidence"].as_array().unwrap() {
            let id = e["evidence_id"].as_str().unwrap();
            assert!(stated.contains_key(id), "{id}");
            assert_eq!(e["via"][0], id, "the walk begins at the news");
            assert!(e.get("says").is_none() && e.get("kind").is_none());
        }
    }
    // News under a proposed, a rejected or a superseded choice reaches none, and is named apart.
    let unreached = reply["evidence_reaching_no_decision"].as_array().unwrap();
    for id in [
        "ver:to-proposed",
        "ver:to-rejected",
        "ver:far",
        "ver:nothing",
    ] {
        assert!(unreached.contains(&json!(id)), "{id}");
        assert!(!stated.contains_key(id), "{id}");
    }
}

/// A run fed back through `reconcile_verification` puts the choice above the check in doubt, and a later run that
/// passes takes it out again and counts as what held up (interface 17, section 11: a check stamped here changes
/// what the reports say about a real result).
#[test]
fn a_failed_run_recorded_here_puts_its_choice_in_doubt_until_a_run_passes() {
    let captured = captured(CAPTURED);
    let open = design_named(&captured, "only good news");
    let before = call(&open, DOUBT, &json!({})).answer.unwrap();
    assert_eq!(before["decisions"], json!([]));
    assert_eq!(before["evidence_found"], json!({}));

    let run = |outcome: &str, at: &str| {
        let called = call(
            &open,
            "reconcile_verification",
            &json!({"observed": [{"verification_id": "ver:held", "outcome": outcome}],
                    "record_events": true, "detected_at": at}),
        );
        assert!(called.answer.is_ok(), "{:?}", called.answer);
        assert!(called.committed);
    };
    run("failed", "2026-12-15T10:00:00Z");
    let doubted = call(&open, DOUBT, &json!({})).answer.unwrap();
    assert_eq!(
        doubted["evidence_found"],
        json!({"drift": 1, "failed_run": 1})
    );
    let decisions = doubted["decisions"].as_array().unwrap();
    assert_eq!(decisions.len(), 1);
    assert_eq!(decisions[0]["decision_id"], "dec:a");
    assert_eq!(decisions[0]["held_up"], 0);
    assert_eq!(
        decisions[0]["evidence"][0],
        json!({"evidence_id": "ver:held", "via": ["ver:held", "req:1"]})
    );
    assert_eq!(doubted["evidence"]["ver:held"]["kind"], "failed_run");
    let drift = decisions[0]["evidence"][1]["via"].as_array().unwrap();
    assert_eq!(drift[1..], [json!("ver:held"), json!("req:1")]);

    run("passed", "2026-12-15T11:00:00Z");
    let after = call(&open, DOUBT, &json!({})).answer.unwrap();
    assert_eq!(after["decisions"], json!([]), "the run agrees again");
    assert_eq!(after["evidence_found"], json!({}));
    assert_eq!(after["note"], before["note"]);
}

/// A repair labelled through `add_change_event` is counted, and a containment is listed with what it stands in
/// for.
#[test]
fn a_repair_labelled_here_is_counted_and_a_patch_is_listed() {
    let captured = captured(CAPTURED);
    let open = design_named(&captured, "nothing recorded");
    let nothing = call(&open, REPAIRS, &json!({})).answer.unwrap();
    assert_eq!(nothing["repairs"], 0);
    assert!(
        nothing["note"]
            .as_str()
            .unwrap()
            .starts_with("NOTHING TO EXAMINE")
    );

    for args in [
        json!({"id": "chg:patch", "name": "The pump is restarted by a timer", "change_type": "defect_fix",
               "summary": "A timer restarts the pump.", "rationale": "The stall is not understood yet.",
               "repair": "contained_symptom", "stands_in_for": "Find why the pump stalls.", "answers": []}),
        json!({"id": "chg:fix", "name": "The valve seat is recut", "change_type": "test_failure_fix",
               "summary": "The seat was recut.", "rationale": "The seat was the cause.",
               "repair": "corrected_cause", "answers": []}),
        json!({"id": "chg:quiet", "name": "The gauge is swapped", "change_type": "defect_fix",
               "summary": "A new gauge.", "rationale": "The old one stuck.", "answers": []}),
    ] {
        let called = call(&open, "add_change_event", &args);
        assert!(called.answer.is_ok(), "{:?}", called.answer);
    }
    let report = call(&open, REPAIRS, &json!({})).answer.unwrap();
    assert_eq!(
        (
            &report["repairs"],
            &report["corrected_cause"],
            &report["contained_symptom"],
            &report["unstated"],
            &report["unstated_recalled"],
        ),
        (&json!(3), &json!(1), &json!(1), &json!(1), &json!(0))
    );
    assert_eq!(
        report["standing"],
        json!([{"change_event_id": "chg:patch", "name": "The pump is restarted by a timer",
                "change_type": "defect_fix", "stands_in_for": "Find why the pump stalls."}])
    );
    // The same two counts are on `loop_status`' repairs line, which points here for the list.
    let status = call(&open, "loop_status", &json!({})).answer.unwrap();
    let pointer = "repair_report lists each patch with the proper fix it stands in for";
    assert!(status.to_string().contains(pointer));
    assert!(
        status
            .to_string()
            .contains("1 standing patch(es), 1 repair(s) nobody labelled")
    );
}

/// What only an import brings, since reflow2's writers and these refuse each: a name that is empty, a finding
/// whose subject is gone or is empty, and a finding with neither a name nor a statement. (An import refuses a
/// record with no name at all, a label outside the two and a change with no type, as the writers do.) reflow2 made
/// no such design to answer on, so what is expected here is read from its source (`doubt.rs`, `repair.rs`): what
/// was found is said, and nothing is guessed.
#[test]
fn what_only_an_import_brings_is_reported_as_found() {
    let captured = captured(CAPTURED);
    let good = captured["designs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["design"] == "only good news")
        .unwrap();
    let mut export = good["export"].clone();
    let node = |id: &str, node_type: &str, properties: Value| json!({"node_id": id, "node_type": node_type, "properties": properties});
    let edge = |from: &str, edge_type: &str, to: &str| json!({"edge_type": edge_type, "from_id": from, "properties": {}, "to_id": to});
    export["nodes"].as_array_mut().unwrap().extend([
        node(
            "ver:empty-name",
            "Verification",
            json!({"method": "test", "name": "", "status": "passing", "last_reconciled_outcome": "failed"}),
        ),
        node(
            "ver:empty-too",
            "Verification",
            json!({"method": "test", "name": "", "status": "failing"}),
        ),
        node("drift:bare", "DriftEvent", json!({"name": "", "summary": ""})),
        node(
            "fact:bare",
            "TemporalFact",
            json!({"fact_type": "defect", "subject_id": "req:1"}),
        ),
        node(
            "fact:lost",
            "TemporalFact",
            json!({"fact_type": "defect", "subject_id": "comp:gone", "statement": "Its part is gone."}),
        ),
        node(
            "fact:empty-subject",
            "TemporalFact",
            json!({"fact_type": "defect", "subject_id": "", "statement": "About nothing."}),
        ),
        node(
            "chg:empty-name",
            "ChangeEvent",
            json!({"change_type": "defect_fix", "name": "", "repair": "contained_symptom", "stands_in_for": ""}),
        ),
    ]);
    export["edges"].as_array_mut().unwrap().extend([
        edge("ver:empty-name", "VERIFIES", "req:1"),
        edge("ver:empty-too", "VERIFIES", "req:1"),
        edge("drift:bare", "DEPENDS_ON", "req:1"),
    ]);
    let open = imported(&captured["stamp"], &export);

    let doubt = call(&open, DOUBT, &json!({})).answer.unwrap();
    assert_eq!(
        doubt["evidence_found"],
        json!({"defect_finding": 2, "drift": 1, "failed_run": 1, "recorded_failing": 1}),
        "a finding with an empty subject is not news about anything"
    );
    assert_eq!(doubt["evidence_reaching_no_decision"], json!(["fact:lost"]));
    assert_eq!(
        doubt["evidence"],
        json!({
            "drift:bare": {"kind": "drift", "says": "drift:bare"},
            "fact:bare": {"kind": "defect_finding", "says": "fact:bare"},
            "ver:empty-name": {"kind": "failed_run", "says": "ver:empty-name"},
            "ver:empty-too": {"kind": "recorded_failing", "says": "ver:empty-too"},
        }),
        "a record with an empty name is said by its id"
    );
    let decisions = doubt["decisions"].as_array().unwrap();
    assert_eq!(decisions.len(), 1);
    assert_eq!(decisions[0]["held_up"], 1);
    assert_eq!(
        decisions[0]["evidence"],
        json!([
            {"evidence_id": "ver:empty-name", "via": ["ver:empty-name", "req:1"]},
            {"evidence_id": "ver:empty-too", "via": ["ver:empty-too", "req:1"]},
            {"evidence_id": "drift:bare", "via": ["drift:bare", "req:1"]},
            {"evidence_id": "fact:bare", "via": ["fact:bare", "req:1"]},
        ]),
        "checks, then drift, then findings, each in id order"
    );

    let repairs = call(&open, REPAIRS, &json!({})).answer.unwrap();
    assert_eq!(repairs["repairs"], 1);
    assert_eq!(
        repairs["standing"],
        json!([{"change_event_id": "chg:empty-name", "name": "", "change_type": "defect_fix",
                "stands_in_for": ""}]),
        "an empty sentence is what was recorded, and is shown as it is"
    );
}

#[test]
fn both_are_reading_tools() {
    for name in [REPAIRS, DOUBT] {
        let tool = find(name).unwrap();
        assert_eq!(tool.access(), Access::Reads, "{name}");
        assert!(matches!(tool.handler, Handler::Reads(_)), "{name}");
    }
}
