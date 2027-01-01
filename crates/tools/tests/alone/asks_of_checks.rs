//! What the tools ask of `checks`: each reading is asked with what the call says, and one that fails is the failure of the
//! call in its words, never a reply with a part of the answer in it.

use checks::plans::Open;
use checks::reports::closure::{ClosurePhase, ClosureReading, ClosureReport, ClosureVerdict};
use checks::reports::doubt::DoubtReport;
use checks::reports::loop_status::{LoopStatus, OpenIncrements};
use checks::reports::propagate::{Arriving, BlastRadius};
use checks::reports::repair::RepairReport;
use checks::reports::unclaimed::UnclaimedFindings;
use checks::reports::what_next::WhatNext;
use graph::props;
use graph::stand_in::StandInReader;
use planning::arrival::{ArrivalDelta, BaselineSource, ScheduleOutcome, ScheduledItem};
use serde_json::{Value, json};
use tools::answer::{Answer, Reply};
use tools::assemble::Assembled;

use crate::stand_in_for_checks::STOPPED;
use crate::stand_ins::{
    StandsIn, answers, asked, call, data, fails, holding, no_answer, no_longer_fails,
};

/// A design with a need and what meets it, a moment, a recorded change and a person.
pub fn small() -> StandInReader {
    StandInReader::new()
        .with_record("Requirement", "req:a", props! {"name" => "A"})
        .with_record("Capability", "cap:b", props! {"name" => "B"})
        .with_record("DesignEpoch", "epoch:a", props! {"name" => "First"})
        .with_record("ChangeEvent", "chg:a", props! {"name" => "A change"})
        .with_link("SATISFIES", "cap:b", "req:a", props! {})
}

/// A closure report that says nothing closes.
pub fn closure() -> ClosureReport {
    ClosureReport {
        project_id: None,
        phase: ClosurePhase::Build,
        criterion: None,
        legs: vec![],
        verdict: ClosureVerdict::DoesNotClose,
        first_hole: None,
        note: "as read".into(),
        design: ClosureReading {
            phase: ClosurePhase::Design,
            legs: vec![],
            verdict: ClosureVerdict::Closes,
            first_hole: None,
            note: String::new(),
        },
    }
}

fn scheduled(id: &str) -> ScheduledItem {
    ScheduledItem {
        item_type: "Requirement".into(),
        item_id: id.into(),
        modality: "planned".into(),
        outcome: ScheduleOutcome::Outstanding,
        withdrawn: false,
        dropped: false,
    }
}

/// What arrived at `epoch:a`: one item of the plan, and one put on it later.
pub fn arrived() -> ArrivalDelta {
    ArrivalDelta {
        target_type: "DesignEpoch".into(),
        target_id: "epoch:a".into(),
        status: Some("planned".into()),
        baseline: BaselineSource::LiveEdges,
        items: vec![scheduled("req:a")],
        added_after_baseline: vec![scheduled("req:late")],
        movement: vec![],
        missed_obligations: vec![],
        required_count: 1,
        ready_to_cut: false,
        notes: vec![],
    }
}

/// What to settle next: nothing, of three that are open.
pub fn nothing_next() -> WhatNext {
    WhatNext {
        marked: vec![],
        ranked: vec![],
        unexplored: None,
        open_total: 3,
        not_shown: 3,
        unranked_pool: 0,
        rotation: 0,
        note: "as read".into(),
        shaping: vec![],
    }
}

fn doubt() -> DoubtReport {
    DoubtReport {
        decisions: vec![],
        evidence: Default::default(),
        evidence_found: Default::default(),
        evidence_reaching_no_decision: vec!["fact:a".into()],
        note: "as read".into(),
    }
}

fn repairs() -> RepairReport {
    RepairReport {
        repairs: 2,
        corrected_cause: 1,
        contained_symptom: 1,
        unstated: 0,
        unstated_recalled: 0,
        standing: vec![],
        note: "as read".into(),
    }
}

fn unclaimed() -> UnclaimedFindings {
    UnclaimedFindings {
        candidates: vec![],
        subjects_examined: 4,
        unknown_events: vec!["chg:none".into()],
        changed_nothing_named: vec!["chg:bare".into()],
    }
}

/// `epoch:a`, as an open increment is named.
pub fn first() -> Open {
    Open {
        epoch_id: "epoch:a".into(),
        name: "First".into(),
        name_cut: false,
    }
}

/// Counts that say an increment is open, which is when what is scheduled for none is read.
fn one_open() -> OpenIncrements {
    OpenIncrements {
        open: 1,
        ..OpenIncrements::default()
    }
}

/// Write out every report that has no empty one.
fn every_report() {
    answers("closure_report", closure());
    answers("choices_in_doubt", doubt());
    answers("repair_report", repairs());
    answers("arrival_delta", arrived());
    answers("unclaimed_findings_near", unclaimed());
    answers("what_next", nothing_next());
    answers("reasoning_report", json!({"claims": []}));
    answers("open_increments", one_open());
    answers(
        "loop_status_for",
        LoopStatus {
            open_increments: one_open(),
            ..LoopStatus::default()
        },
    );
    answers(
        "propagate_arriving",
        Arriving {
            arrivals: vec![],
            radius: BlastRadius::default(),
        },
    );
}

/// A tool, the arguments of a call of it, and what it asks of `checks`, each ask with what it is told.
type Asking = (&'static str, Value, &'static [&'static str]);

/// Every tool that reads a report, with all it asks.
fn every_reading() -> Vec<Asking> {
    vec![
        (
            "get_node",
            json!({"id": "req:a", "include_edges": true}),
            &[
                "reasoning_of",
                "reasoning_of_a_record req:a",
                "reasoning_of_a_link req:a",
            ],
        ),
        (
            "scan_nodes",
            json!({"node_type": "Requirement"}),
            &["reasoning_of", "reasoning_of_a_record req:a"],
        ),
        (
            "graph_report",
            json!({}),
            &[
                "graph_report",
                "invalidated_verifications []",
                "open_increments",
                "accepted_unscheduled 10",
                "said_of_delivery",
                "run_checks detect_gaps",
            ],
        ),
        (
            "graph_report",
            json!({"format": "markdown"}),
            &["graph_report", "run_checks detect_gaps"],
        ),
        (
            "closure_report",
            json!({}),
            &["closure_report", "said_of_delivery"],
        ),
        (
            "loop_status",
            json!({"contributor_id": "who:a"}),
            &[
                "loop_status_for who:a",
                "invalidated_verifications []",
                "not_tied",
                "lives_lower",
                "accepted_unscheduled 10",
                "unanswered_in_design",
                "causes_not_looked_for",
                "run_checks detect_gaps",
                "said_of_delivery",
                "many_functions",
                "work_elsewhere",
                "open_now",
            ],
        ),
        (
            "open_questions",
            json!({}),
            &[
                "open_questions_for",
                "loop_status_for",
                "unanswered_in_design",
                "causes_not_looked_for",
                "not_tied",
            ],
        ),
        ("choices_in_doubt", json!({}), &["choices_in_doubt"]),
        ("repair_report", json!({}), &["repair_report"]),
        (
            "arrival_delta",
            json!({"target_id": "epoch:a"}),
            &[
                "arrival_delta DesignEpoch epoch:a",
                "said_of_delivery_of [\"req:a\", \"req:late\"]",
            ],
        ),
        (
            "what_next",
            json!({"limit": 4}),
            &["what_next 4", "next_in_current None 4"],
        ),
        (
            "unclaimed_findings",
            json!({"change_event_ids": ["chg:a", "chg:none"]}),
            &["unclaimed_findings_near [\"chg:a\", \"chg:none\"]"],
        ),
        (
            "reasoning_report",
            json!({"claim": "req:a", "limit": 2, "offset": 1}),
            &["reasoning_report Some(\"req:a\") Some(2) Some(1)"],
        ),
        (
            "detect_gaps",
            json!({}),
            &[
                "run_checks detect_gaps",
                "set_acknowledged_apart []",
                "unanswered_in_design",
                "many_functions",
                "work_elsewhere",
                "said_of_delivery",
            ],
        ),
        (
            "detect_gaps",
            json!({"scope": "req:a", "depth": 3}),
            &[
                "holds_a_record req:a",
                "run_checks detect_gaps",
                "set_acknowledged_apart []",
                "region_around req:a 3",
                "unanswered_in_design",
                "said_of_delivery",
                "many_functions",
                "work_elsewhere",
            ],
        ),
        (
            "propagate_from",
            json!({"seed_ids": ["req:a", "cap:b"], "max_depth": 2}),
            &[
                "propagate_from 0123456789abcdef [\"req:a\", \"cap:b\"] 2",
                "increments_reached",
                "works_within []",
            ],
        ),
        (
            "propagate_from",
            json!({"seed_ids": ["chg:a"], "max_depth": 2}),
            &[
                "change_seeds chg:a",
                "propagate_from 0123456789abcdef [\"chg:a\"] 2",
                "increments_reached",
                "works_within []",
            ],
        ),
        (
            "propagate_from",
            json!({"arriving_from": "far", "interfaces": ["ifc:a"], "max_depth": 2}),
            &[
                "propagate_arriving 0123456789abcdef far [\"ifc:a\"] 2",
                "increments_reached",
            ],
        ),
        ("export_graph", json!({}), &["unanswered_in_design"]),
        (
            "gap_to_prompt",
            json!({"gap": {"id": "gap:none"}}),
            &["run_checks detect_gaps", "set_acknowledged_apart []"],
        ),
    ]
}

/// The name of an ask, without what it was told.
fn name(ask: &'static str) -> &'static str {
    ask.split(' ').next().unwrap()
}

/// Every reading is asked with what the call says, in one order; and each one that fails is the answer of the call. Nothing is
/// asked after it.
#[test]
fn every_reading_is_asked_with_what_the_call_says_and_its_failure_is_the_calls() {
    every_report();
    for (tool, args, asks) in every_reading() {
        let open = holding(small());
        let _ = call(&open, tool, args.clone());
        let all = asked();
        let mut rest = all.iter();
        for ask in asks {
            assert!(
                rest.any(|said| said == ask),
                "{tool} {args} asks {ask}, in this order: {all:?}"
            );
        }
        for ask in asks {
            fails(name(ask), "the disk is gone");
            match call(&open, tool, args.clone()) {
                Answer::Failure(words) => {
                    assert!(words.contains("the disk is gone"), "{tool} {ask}: {words}");
                }
                other => panic!("{tool} without {ask}: {other:?}"),
            }
            let last = asked()
                .into_iter()
                .rfind(|said| said != "discard")
                .unwrap_or_default();
            assert_eq!(&last, ask, "{tool}: nothing is read after a failure");
            no_longer_fails(name(ask));
        }
    }
}

/// What a report is held to when the call's time is up: the fields flo2-core puts beside reflow2's say they were not
/// worked out, and the design does not read clean for it. A report of its own that is stopped is a failure.
#[test]
fn a_reading_that_is_stopped_says_it_was_not_worked_out() {
    let open = holding(small());
    answers(
        "loop_status_for",
        LoopStatus {
            clean: true,
            ..LoopStatus::default()
        },
    );
    let clean = data(call(&open, "loop_status", json!({})));
    assert_eq!(clean["clean"], true, "{clean}");
    assert!(clean.get("unanswered").is_none(), "{clean}");
    assert!(clean.get("delivery_standing").is_none(), "{clean}");
    for ask in [
        "unanswered_in_design",
        "causes_not_looked_for",
        "said_of_delivery",
        "many_functions",
        "work_elsewhere",
        "numbers_with_no_origin",
        "named_in_text",
        "not_said_of_requirements",
        "still_rested_on",
        "no_longer_shown",
        "shown_or_claimed",
    ] {
        fails(ask, STOPPED);
    }
    for tool in ["loop_status", "detect_gaps"] {
        let reply = data(call(&open, tool, json!({})));
        for field in [
            "unanswered",
            "delivery_standing",
            "one_box",
            "work_elsewhere",
        ] {
            assert!(
                reply[field]["not_computed"].is_string(),
                "{tool} {field}: {reply}"
            );
        }
        if tool == "loop_status" {
            assert_eq!(reply["clean"], false, "{reply}");
            let field = &reply["causes_not_looked_for"];
            assert!(field["not_computed"].is_string(), "{reply}");
            let field = &reply["numbers_with_no_origin"];
            assert!(field["not_computed"].is_string(), "{reply}");
            for name in ["no_longer_shown", "shown_or_claimed"] {
                let field = &reply[name];
                assert!(field["not_computed"].is_string(), "{name}: {reply}");
            }
            let field = &reply["named_in_text"];
            assert!(field["not_computed"].is_string(), "{reply}");
            let field = &reply["rests_on_what_ended"];
            assert!(field["not_computed"].is_string(), "{reply}");
            let field = &reply["not_said_of_requirements"];
            assert!(field["not_computed"].is_string(), "{reply}");
        }
    }
    let Answer::Failure(_) = call(&open, "export_graph", json!({})) else {
        panic!("an export says what it leaves out, or fails");
    };
    fails("graph_report", STOPPED);
    let Answer::Failure(words) = call(&open, "graph_report", json!({})) else {
        panic!("a report that was stopped is no report");
    };
    assert_eq!(words, checks::ChecksError::Stopped.to_string());
}

/// The reader's lens is a reminder: when it cannot be read, the loop is answered without it.
#[test]
fn a_lens_that_cannot_be_read_is_left_out() {
    let open = holding(small());
    let reply = data(call(&open, "loop_status", json!({})));
    assert!(reply.get("lens").is_some(), "{reply}");
    fails("reader_lens", "the disk is gone");
    let reply = data(call(&open, "loop_status", json!({})));
    assert!(reply.get("lens").is_none(), "{reply}");
}

/// What a call may not ask is refused before anything is read.
#[test]
fn what_may_not_be_asked_is_refused_with_nothing_read() {
    let open = holding(small());
    for (tool, args, words) in [
        ("graph_report", json!({"format": "prose"}), "markdown"),
        (
            "graph_report",
            json!({"format": "markdown", "include_verifications": true}),
            "Nothing was read",
        ),
        ("propagate_from", json!({}), "seed_ids"),
        (
            "propagate_from",
            json!({"seed_ids": ["req:a"], "arriving_from": "far"}),
            "not both",
        ),
        (
            "propagate_from",
            json!({"seed_ids": ["req:a"], "offset": 5}),
            "full: true",
        ),
        (
            "arrival_delta",
            json!({"target_id": "req:a"}),
            "a DesignEpoch or a Release",
        ),
        (
            "arrival_delta",
            json!({"target_id": "req:none"}),
            "req:none",
        ),
    ] {
        let of = json!([tool, args]);
        match call(&open, tool, args) {
            Answer::BadArguments(said) => assert!(said.contains(words), "{of}: {said}"),
            other => panic!("{of}: {other:?}"),
        }
        let asks = asked();
        assert!(
            asks.iter().all(|a| a.starts_with("first_type_holding")),
            "{of}: {asks:?}"
        );
    }
    answers("holds_a_record", false);
    let Answer::BadArguments(words) = call(&open, "detect_gaps", json!({"scope": "req:none"}))
    else {
        panic!("a scope that is not there is refused");
    };
    assert!(words.contains("req:none"), "{words}");
    assert_eq!(asked(), ["holds_a_record req:none"]);
}

fn reply(open: &Assembled<StandsIn>, tool: &str, args: Value) -> Value {
    data(call(open, tool, args))
}

/// Each report is answered as it was read: nothing in it is worked out again here.
#[test]
fn a_report_is_answered_as_it_was_read() {
    let open = holding(small());
    every_report();
    assert_eq!(reply(&open, "closure_report", json!({})), json!(closure()));
    assert_eq!(reply(&open, "choices_in_doubt", json!({})), json!(doubt()));
    assert_eq!(reply(&open, "repair_report", json!({})), json!(repairs()));
    assert_eq!(
        reply(&open, "arrival_delta", json!({"target_id": "epoch:a"})),
        json!(arrived())
    );
    assert_eq!(reply(&open, "what_next", json!({})), json!(nothing_next()));
    let unclaimed = reply(
        &open,
        "unclaimed_findings",
        json!({"change_event_ids": ["chg:none"]}),
    );
    assert_eq!(
        unclaimed,
        json!({
            "count": 0, "candidates": [], "subjects_examined": 4, "unknown_events": ["chg:none"],
            "did_not_look": {"of": ["chg:bare"], "because": unclaimed["did_not_look"]["because"]},
        })
    );
    let because = unclaimed["did_not_look"]["because"].as_str().unwrap();
    assert!(because.contains("`add_change_event`"), "{because}");
    let markdown = call(&open, "graph_report", json!({"format": "markdown"}));
    assert_eq!(
        markdown,
        Answer::Reply(Reply::Prose(checks::reports::graph_report::markdown(
            &Default::default()
        )))
    );
    no_answer("reasoning_report");
    match call(&open, "reasoning_report", json!({"claim": "req:none"})) {
        Answer::Failure(words) => assert!(words.contains("no single node"), "{words}"),
        other => panic!("{other:?}"),
    }
}

/// The readings of a write fail the write, and leave nothing of it.
#[test]
fn a_reading_in_a_write_that_fails_fails_the_write() {
    let open = holding(small());
    answers("record_acknowledgement", "dec:ack".to_string());
    let gap = json!({"gap_id": "gap:a", "affected_ids": ["req:a"], "reason": "It is fine.", "approver": "who:a"});
    let args = json!({"gaps": [gap]});
    let close = json!({"epoch_id": "epoch:a", "how": "deferred", "reason": "Later."});
    for (tool, args, ask) in [
        (
            "acknowledge_gaps",
            &args,
            "recorded_answer gap:a [\"req:a\"]",
        ),
        (
            "acknowledge_gaps",
            &args,
            "together_answer gap:a [\"req:a\"]",
        ),
        (
            "acknowledge_gaps",
            &args,
            "still_planned_answer gap:a [\"req:a\"]",
        ),
        ("close_increment", &close, "unfinished_items epoch:a"),
    ] {
        fails(name(ask), "the disk is gone");
        match call(&open, tool, args.clone()) {
            Answer::Failure(words) => assert!(words.contains("the disk is gone"), "{ask}: {words}"),
            other => panic!("{tool} without {ask}: {other:?}"),
        }
        let asks = asked();
        assert_eq!(asks[asks.len() - 2], ask, "{asks:?}");
        assert_eq!(asks.last().unwrap(), "discard", "{asks:?}");
        no_longer_fails(name(ask));
    }
    let _ = reply(&open, "acknowledge_gaps", args);
    let asks = asked();
    for ask in [
        "recorded_answer gap:a [\"req:a\"]",
        "together_answer gap:a [\"req:a\"]",
        "still_planned_answer gap:a [\"req:a\"]",
        "commit",
    ] {
        assert!(asks.contains(&ask.to_string()), "{ask}: {asks:?}");
    }
}
