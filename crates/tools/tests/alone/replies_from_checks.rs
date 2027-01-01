//! What the tools make of the answers of `checks`: what stands in a reply beside what was read, what a reply is without,
//! and what a write says once it is done.

use std::sync::Arc;

use checks::plans::{IncrementsReached, Open};
use checks::reports::behind::{RecordedAnswer, Unanswered, UnansweredItem};
use checks::reports::beliefs::{Ended, Rested};
use checks::reports::causes_not_looked_for::Owed;
use checks::reports::functions::{BuiltFunction, BuiltWithNoRequirement, WithNoModule};
use checks::reports::loop_status::{LoopStatus, OpenIncrements};
use checks::reports::many_functions::{ManyFunctions, OneBox};
use checks::reports::not_said_of_requirements::{NotSaid, Unexplained, Unsaid};
use checks::reports::not_tied::NotTied;
use checks::reports::numbers_with_no_origin::{NoOrigin, NumberAsked};
use checks::reports::open_now::{AtWork, Item, Listed, OpenNow};
use checks::reports::propagate::{Arriving, BlastRadius, EdgeProseReport, StaleEdgeEvidence};
use checks::reports::questions::AskedRecord;
use checks::reports::risks::{Happened, InThisIncrement, Lack, Risks, ToAsk, Watched};
use checks::reports::said_of_delivery::{APart, HandedToAPart, SaidOfDelivery, Withdrawn};
use checks::reports::what_checks_show::{Claimed, NoLongerShown, ShownOrClaimed, Unshown};
use checks::reports::work_elsewhere::{Elsewhere, WorkElsewhere, WorkedElsewhere};
use checks::reports::works_within::{Called, FunctionAt, InterfaceOf, PartAt, WorksWithin};
use checks::{Finding, FindingName, Found, NotComputed, Scope};
use graph::{Change, ChangeList, CommitNumber, props};
use hub::place::{OpenAcross, OpenIn, Places, Says};
use kinds::common::pin::Pin;
use planning::increment::{Current, NextInCurrent, NextItem, NotOpen, Scheduled};
use planning::unscheduled::{AcceptedUnscheduled, UnscheduledItem};
use serde_json::{Value, json};
use tools::answer::Answer;
use tools::assemble::Assembled;
use tools::increment::{Held, Said, Wrote};
use tools::{increment, left_unanswered, with_no_module};

use crate::asks_of_checks::{first, nothing_next, small};
use crate::stand_in_for_checks::STOPPED;
use crate::stand_ins::{
    StandsIn, Way, a_pin, answers, asked, call, call_by, data, fails, holding, no_answer,
    no_longer_fails,
};

fn ids(of: &[&str]) -> Vec<String> {
    of.iter().map(ToString::to_string).collect()
}

/// `source`, whose words changed, with these behind it that have not answered.
fn unanswered(source: &str, items: &[&str]) -> Unanswered {
    let item = |id: &&str| UnansweredItem {
        record_type: "Verification".into(),
        id: id.to_string(),
        answered: None,
        gap_id: format!("gap:of-{id}"),
    };
    Unanswered {
        source_type: "Requirement".into(),
        source: source.into(),
        words: "2026-12-27T10:00:00Z".into(),
        wording_only_gap_id: format!("gap:words-of-{source}"),
        items: items.iter().map(item).collect(),
        more: false,
    }
}

/// A requirement that reads as it does for a function that was withdrawn.
fn withdrawn(requirement: &str) -> Withdrawn {
    Withdrawn {
        requirement: requirement.into(),
        name: None,
        name_cut: false,
        functions: ids(&["cap:gone"]),
        checks: vec![],
        files: vec![],
        parts: vec![],
        pieces: vec![],
        dropped_pieces: vec![],
    }
}

/// What stands unanswered, and what a withdrawn function leaves, are said beside `loop_status` and keep it from reading
/// clean; `detect_gaps` of a part of the design says only what is behind that part.
#[test]
fn what_stands_unanswered_is_said_and_only_where_it_applies() {
    let open = holding(small());
    answers(
        "loop_status_for",
        LoopStatus {
            clean: true,
            ..LoopStatus::default()
        },
    );
    let two = [
        unanswered("req:a", &["ver:a", "ver:b"]),
        unanswered("req:far", &["ver:far"]),
    ];
    answers("unanswered_in_design", Arc::new(two.to_vec()));
    let of_delivery = SaidOfDelivery {
        withdrawn: vec![withdrawn("req:a"), withdrawn("req:far")],
        ..SaidOfDelivery::default()
    };
    answers("said_of_delivery", Arc::new(of_delivery));

    let whole = data(call(&open, "loop_status", json!({})));
    let field = &whole["unanswered"];
    assert_eq!(field["source_count"], 2, "{field}");
    assert_eq!(field["item_count"], 3, "{field}");
    assert_eq!(field["sources"][0]["source"], "req:a");
    assert_eq!(
        field["sources"][0]["items"][1],
        json!({"id": "ver:b", "type": "Verification", "answered_at": null, "gap_id": "gap:of-ver:b"})
    );
    assert_eq!(field["reads_clean"], false);
    assert_eq!(whole["clean"], false);
    assert_eq!(
        whole["delivery_standing"]["withdrawn"]["count"], 2,
        "{whole}"
    );

    answers(
        "region_around",
        std::collections::BTreeSet::from(["ver:far".to_string(), "req:a".to_string()]),
    );
    answers("holds_a_record", true);
    let part = data(call(&open, "detect_gaps", json!({"scope": "req:a"})));
    assert_eq!(
        part["unanswered"]["source_count"], 2,
        "one source is in the region, and one item behind the other: {part}"
    );
    assert_eq!(part["delivery_standing"]["withdrawn"]["count"], 1, "{part}");
    answers(
        "region_around",
        std::collections::BTreeSet::from(["cap:b".to_string()]),
    );
    let part = data(call(&open, "detect_gaps", json!({"scope": "cap:b"})));
    assert!(part.get("unanswered").is_none(), "{part}");
    assert!(part.get("delivery_standing").is_none(), "{part}");

    let left_out = data(call(&open, "export_graph", json!({})));
    assert!(
        left_out.as_object().unwrap().values().any(|field| {
            field["source_count"] == 2 && field["item_count"] == 3 && field["how"].is_string()
        }),
        "{left_out}"
    );
}

/// A requirement handed to a part is one row, with the part, how many functions it has and the first five; and the question
/// with it.
#[test]
fn a_requirement_handed_to_a_part_is_a_question_with_the_functions_it_has() {
    let open = holding(small());
    let row = HandedToAPart {
        requirement: "req:dry".into(),
        name: Some("It keeps the rain out".into()),
        name_cut: false,
        parts: vec![APart {
            id: "cmp:roof".into(),
            functions: (1..=7).map(|n| format!("cap:{n}")).collect(),
        }],
    };
    let of_delivery = SaidOfDelivery {
        which_function: vec![row],
        ..SaidOfDelivery::default()
    };
    answers("said_of_delivery", Arc::new(of_delivery));
    let reply = data(call(&open, "detect_gaps", json!({})));
    let asked = &reply["delivery_standing"]["which_function"];
    assert_eq!(asked["count"], 1, "{reply}");
    assert_eq!(
        asked["items"],
        json!([{
            "requirement_id": "req:dry",
            "name": "It keeps the rain out",
            "parts": [{
                "component_id": "cmp:roof",
                "function_count": 7,
                "function_ids": ["cap:1", "cap:2", "cap:3", "cap:4", "cap:5"],
            }],
        }])
    );
    let ask = asked["ask"].as_str().unwrap();
    assert!(
        ask.contains("which function of that part meets it?"),
        "{ask}"
    );
}

/// A finding is listed as it was found, one on a part of the design only when it is about that part; a check that did not
/// run is named, and a design is never said to have no gap when one did not.
#[test]
fn a_check_that_did_not_run_is_named_and_not_read_as_nothing_found() {
    let open = holding(small());
    let nothing = data(call(&open, "detect_gaps", json!({})));
    assert!(
        nothing["empty_because"]
            .as_str()
            .unwrap()
            .starts_with("no open gap"),
        "{nothing}"
    );
    let not_run = NotComputed {
        section: "gaps".into(),
        what: "a check".into(),
        fields: vec![],
        call: "detect_gaps".into(),
        why: "the call's time was up".into(),
        started: false,
        stopped_at: String::new(),
    };
    answers(
        "run_checks",
        Found {
            findings: vec![],
            not_computed: vec![not_run.clone()],
            looked: looked(),
        },
    );
    let reply = data(call(&open, "detect_gaps", json!({})));
    assert_eq!(reply["not_computed"], json!([not_run]));
    // And whether each of the others looked, which is no finding: an empty list with this beside it is not "none of them".
    assert_eq!(reply["looked"], looked_as_said(), "{reply}");
    let because = reply["empty_because"].as_str().unwrap();
    assert!(because.contains("1 check(s) did not run"), "{because}");

    let about = |id: &str| {
        Finding::new(
            FindingName::UnsatisfiedRequirement,
            Scope::Capability,
            0.7,
            format!("Nothing meets {id}"),
            "It would not be built.",
            ids(&[id]),
            2,
            "",
        )
    };
    answers(
        "run_checks",
        Found {
            findings: vec![about("req:a"), about("req:far")],
            not_computed: vec![],
            looked: looked(),
        },
    );
    asked();
    let all = data(call(&open, "detect_gaps", json!({})));
    assert_eq!(all["count"], 2, "{all}");
    let apart = format!(
        "set_acknowledged_apart {:?}",
        [about("req:a").id, about("req:far").id]
    );
    assert!(
        asked().contains(&apart),
        "what was found is what is set apart"
    );
    answers(
        "region_around",
        std::collections::BTreeSet::from(["req:a".to_string()]),
    );
    let part = data(call(&open, "detect_gaps", json!({"scope": "req:a"})));
    assert_eq!(part["looked"], looked_as_said(), "{part}");
    let text = part.to_string();
    assert!(text.contains(&about("req:a").id), "{part}");
    assert!(!text.contains(&about("req:far").id), "{part}");
}

fn question(id: &str) -> AskedRecord {
    AskedRecord {
        question_id: id.into(),
        gap_id: String::new(),
        origin: "asker",
        question: "Which".into(),
        context_setter: String::new(),
        asked_at: String::new(),
        rephrase_degraded: false,
        status: "open".into(),
        answer: String::new(),
        asked_of: Some("who:a".into()),
        answered_by: None,
        answered_via: None,
        batch: None,
        batch_position: None,
        evidence: vec![],
        answered_in: vec![],
    }
}

/// An empty list of questions says whether anything else is owed: an all-clear only when nothing is, by reflow2's count and by
/// flo2-core's own. A list is answered row by row with nothing said of the loop.
#[test]
fn no_open_question_is_an_all_clear_only_when_nothing_is_owed() {
    let open = holding(small());
    let hint = || {
        let reply = data(call(&open, "open_questions", json!({})));
        assert_eq!(reply["count"], 0);
        reply["loop_hint"].as_str().unwrap().to_string()
    };
    let clean = LoopStatus {
        clean: true,
        ..LoopStatus::default()
    };
    answers("loop_status_for", clean.clone());
    assert!(
        hint().contains("all-clear, not an empty list"),
        "{}",
        hint()
    );
    answers(
        "unanswered_in_design",
        Arc::new(vec![unanswered("req:a", &["ver:a"])]),
    );
    assert!(hint().contains("not an all-clear"), "{}", hint());
    assert!(hint().contains("what a change of words left unanswered"));
    no_answer("unanswered_in_design");
    answers(
        "loop_status_for",
        LoopStatus {
            clean: false,
            unsurfaced_gaps: Some(7),
            ..clean
        },
    );
    assert!(
        hint().contains("loop owes: 7 gap(s) never asked"),
        "{}",
        hint()
    );

    answers(
        "open_questions_for",
        vec![question("ques:a"), question("ques:b")],
    );
    let reply = data(call(&open, "open_questions", json!({})));
    assert_eq!(reply["count"], 2);
    assert_eq!(reply["items"][1]["question_id"], "ques:b");
    assert!(reply.get("loop_hint").is_none(), "{reply}");
    asked();
    let reply = data(call(&open, "open_questions", json!({"asked_of": "who:a"})));
    assert_eq!(reply["asked_of"], "who:a");
    assert_eq!(reply["not_put_to_them"], 0, "{reply}");
    let mut asks = asked();
    asks.retain(|ask| ask.starts_with("open_questions_for"));
    assert_eq!(asks, ["open_questions_for who:a", "open_questions_for"]);
}

/// `what_next` says what is next in the current increment, how it became the current one, and why none is.
#[test]
fn what_is_next_in_the_increment_is_said_beside_what_to_settle() {
    let open = holding(small());
    answers("what_next", nothing_next());
    let said = |next: NextInCurrent| {
        answers("next_in_current", next);
        data(call(&open, "what_next", json!({})))["current_increment"].clone()
    };
    let current = Current {
        open: vec![first()],
        current: Some("epoch:a".into()),
        ..Current::default()
    };
    let scheduled = Scheduled {
        delivered: 2,
        withdrawn: 1,
        dropped: 1,
        unfinished: 3,
        next: vec![NextItem {
            item_id: "req:a".into(),
            item_type: "Requirement".into(),
            name: Some("A".into()),
            name_cut: false,
            not_said: true,
        }],
        circle: ids(&["req:b", "req:c"]),
    };
    let field = said(NextInCurrent {
        current: current.clone(),
        scheduled: Some(scheduled.clone()),
    });
    assert_eq!(field["epoch_id"], "epoch:a", "{field}");
    assert_eq!(field["by"], "worked_out");
    let counts = [
        "scheduled",
        "delivered",
        "withdrawn",
        "dropped",
        "shown",
        "not_shown",
    ];
    let counts: Vec<u64> = counts.iter().map(|n| field[n].as_u64().unwrap()).collect();
    assert_eq!(counts, [7, 2, 1, 1, 1, 2]);
    assert_eq!(
        field["items"],
        json!([{"item_id": "req:a", "item_type": "Requirement", "name": "A", "not_said": true}])
    );
    let circle = field["needs_in_a_circle"].as_str().unwrap();
    assert!(circle.contains("'req:c' needs 'req:b'"), "{circle}");
    let by_session = said(NextInCurrent {
        current: Current {
            by_session: true,
            ..current.clone()
        },
        scheduled: Some(scheduled),
    });
    assert_eq!(by_session["by"], "session");
    let none = said(NextInCurrent {
        current: Current {
            current: None,
            ..current
        },
        scheduled: None,
    });
    let because = none["none_because"].as_str().unwrap();
    assert!(because.contains("none of the 1 open"), "{because}");
}

/// The answers a person gave in words to what was acknowledged are named beside it: of one item, of all of a source, or that
/// the functions of a requirement are all of it together.
#[test]
fn an_acknowledgement_that_answers_says_what_it_answers() {
    let open = holding(small());
    answers("record_acknowledgement", "dec:ack".to_string());
    let gap = json!({"gap_id": "gap:a", "affected_ids": ["req:a"], "reason": "It is fine.", "approver": "who:a"});
    let answered = || {
        let reply = data(call(&open, "acknowledge_gaps", json!({"gaps": [gap]})));
        reply.get("recorded_answers").cloned()
    };
    assert_eq!(answered(), None);
    let mut recorded = RecordedAnswer {
        source_type: "Requirement".into(),
        source: "req:a".into(),
        item: Some("ver:a".into()),
        words: "2026-12-27T10:00:00Z".into(),
    };
    answers("recorded_answer", recorded.clone());
    let mut row = json!({
        "decision_id": "dec:ack", "source": "req:a", "words_changed_at": "2026-12-27T10:00:00Z", "item": "ver:a",
    });
    assert_eq!(answered(), Some(json!([row])));
    recorded.item = None;
    answers("recorded_answer", recorded);
    row.as_object_mut().unwrap().remove("item");
    row["all"] = json!(true);
    assert_eq!(answered(), Some(json!([row])));
    no_answer("recorded_answer");
    answers(
        "together_answer",
        ("req:a".to_string(), ids(&["cap:a", "cap:b"])),
    );
    assert_eq!(
        answered(),
        Some(json!([{
            "decision_id": "dec:ack", "requirement_id": "req:a", "together_all_of_it": ["cap:a", "cap:b"],
        }]))
    );
    no_answer("together_answer");
    answers("still_planned_answer", "cap:a".to_string());
    assert_eq!(
        answered(),
        Some(json!([{"decision_id": "dec:ack", "capability_id": "cap:a", "still_planned": true}]))
    );
}

/// An empty reach says when it is empty because nothing is linked, or because the change names nothing it changed.
#[test]
fn an_empty_reach_says_that_nobody_could_look() {
    let open = holding(small());
    let from = |seeds: &[&str], unlinked: &[&str]| BlastRadius {
        seeds: ids(seeds),
        unlinked_seeds: ids(unlinked),
        design: "0123456789abcdef".into(),
        ..BlastRadius::default()
    };
    let walk = |args: Value| data(call(&open, "propagate_from", args));
    answers("propagate_from", from(&["req:a", "cap:b"], &["cap:b"]));
    let reply = walk(json!({"seed_ids": ["req:a", "cap:b"]}));
    assert_eq!(reply["did_not_look"]["of"], json!(["cap:b"]), "{reply}");
    assert!(reply.get("unlinked_seeds").is_none(), "{reply}");
    answers("propagate_from", from(&["req:a"], &[]));
    let reply = walk(json!({"seed_ids": ["req:a"]}));
    assert!(reply.get("did_not_look").is_none(), "{reply}");
    // A change named beside others is walked as a record, and the reply has its own words for that.
    answers("propagate_from", from(&["chg:a", "cap:b"], &["chg:a"]));
    let reply = walk(json!({"seed_ids": ["chg:a", "cap:b"]}));
    assert!(reply.get("did_not_look").is_none(), "{reply}");
    assert!(reply["change_seeds_walked_as_nodes"].is_object(), "{reply}");
    answers("change_seeds", ids(&[]));
    answers("propagate_from", from(&[], &[]));
    let reply = walk(json!({"seed_ids": ["chg:a"]}));
    assert_eq!(reply["did_not_look"]["of"], json!(["chg:a"]), "{reply}");
    let because = reply["did_not_look"]["because"].as_str().unwrap();
    assert!(because.contains("`add_change_event`"), "{because}");
}

/// What a change reaches is walked from what it changed, with the wording it left behind and the open increments it touches; a
/// change arriving from another design says how it came in, or that it does not.
#[test]
fn a_walk_says_where_it_set_out_and_what_it_touches() {
    let open = holding(small());
    let from = |seeds: &[&str]| BlastRadius {
        seeds: ids(seeds),
        design: "0123456789abcdef".into(),
        ..BlastRadius::default()
    };
    let walk = |args: Value| data(call(&open, "propagate_from", args));
    answers("change_seeds", ids(&["req:a", "cap:b"]));
    answers("propagate_from", from(&["req:a", "cap:b"]));
    let reached = IncrementsReached {
        reached: vec![first()],
        records_in_radius: 4,
    };
    answers("increments_reached", reached);
    let old_words = StaleEdgeEvidence {
        edge_type: "SATISFIES".into(),
        other_id: "cap:b".into(),
        direction: "in",
        field: "note".into(),
        prose: "the old roof".into(),
        absent_terms: ids(&["old"]),
    };
    let wording = EdgeProseReport {
        findings: vec![old_words],
        edges_with_prose: 1,
        coverage_note: None,
        caveat: "as read",
        no_prior_state: false,
    };
    answers("stale_edge_evidence", wording.clone());
    asked();
    let reply = walk(json!({"seed_ids": ["chg:a"]}));
    assert_eq!(reply["seeded_by_change"], "chg:a", "{reply}");
    assert_eq!(reply["seeds"], json!(["req:a", "cap:b"]));
    assert_eq!(reply["increments_reached"]["count"], 1, "{reply}");
    assert_eq!(reply["increments_reached"]["records_in_radius"], 4);
    assert_eq!(
        reply["stale_edge_evidence"],
        json!({"req:a": wording, "cap:b": wording})
    );
    let asks = asked();
    let set_out = asks
        .iter()
        .find(|a| a.starts_with("propagate_from "))
        .unwrap();
    assert!(set_out.contains("[\"req:a\", \"cap:b\"]"), "{set_out}");
    let of_wording = asks
        .iter()
        .filter(|a| a.starts_with("stale_edge_evidence "));
    assert_eq!(of_wording.count(), 2, "{asks:?}");

    // Beside others, a recorded change is a record like them.
    let reply = walk(json!({"seed_ids": ["chg:a", "req:a"]}));
    assert_eq!(
        reply["change_seeds_walked_as_nodes"]["ids"],
        json!(["chg:a"])
    );
    assert!(reply.get("seeded_by_change").is_none(), "{reply}");
    let asks = asked();
    assert!(
        !asks.iter().any(|a| a.starts_with("change_seeds")),
        "{asks:?}"
    );

    let arriving = json!({"arriving_from": "far"});
    let reply = walk(arriving.clone());
    assert_eq!(reply["arrived"], false, "{reply}");
    assert!(reply["note"].as_str().unwrap().contains("none were given"));
    answers(
        "propagate_arriving",
        Arriving {
            arrivals: vec![],
            radius: from(&["req:a"]),
        },
    );
    let reply = walk(arriving);
    assert_eq!(reply["arrived"], true, "{reply}");
    assert_eq!(reply["arrived_via"], json!([]));
    assert_eq!(reply["seeds"], json!(["req:a"]));
    assert_eq!(reply["increments_reached"]["count"], 1);
}

/// What is accepted and scheduled for nothing is read only when an increment is open, and listed whole when every open
/// increment is.
#[test]
fn what_is_scheduled_for_nothing_is_said_when_an_increment_is_open() {
    let open = holding(small());
    let item = UnscheduledItem {
        item_id: "req:a".into(),
        item_type: "Requirement".into(),
        name: Some("A".into()),
        name_cut: false,
    };
    answers(
        "accepted_unscheduled",
        AcceptedUnscheduled {
            count: 3,
            items: vec![item],
            not_computed: false,
        },
    );
    let reply = data(call(&open, "graph_report", json!({})));
    assert!(reply.get("accepted_unscheduled").is_none(), "{reply}");
    asked();
    let counts = OpenIncrements {
        open: 1,
        ..OpenIncrements::default()
    };
    answers("open_increments", counts);
    let reply = data(call(&open, "graph_report", json!({})));
    let field = &reply["accepted_unscheduled"];
    assert_eq!(field["count"], 3, "{reply}");
    assert_eq!(field["not_shown"], 2);
    assert_eq!(
        field["items"],
        json!([{"item_id": "req:a", "item_type": "Requirement", "name": "A"}])
    );
    let whole = json!({"include_open_increments": true, "include_verifications": true});
    asked();
    let _ = data(call(&open, "graph_report", whole));
    let asks = asked();
    let every_one = format!("accepted_unscheduled {}", usize::MAX);
    assert!(asks.contains(&every_one), "{asks:?}");
    assert!(
        !asks
            .iter()
            .any(|a| a.starts_with("invalidated_verifications")),
        "each check is listed, so which are out of date is not read apart: {asks:?}"
    );
    answers(
        "accepted_unscheduled",
        AcceptedUnscheduled {
            not_computed: true,
            ..AcceptedUnscheduled::default()
        },
    );
    let reply = data(call(&open, "graph_report", json!({})));
    assert!(
        reply["accepted_unscheduled"]["not_computed"].is_string(),
        "{reply}"
    );
}

/// What a write that is done changed.
fn wrote(entries: Vec<Change>) -> Wrote {
    Wrote::Changes(ChangeList {
        before: CommitNumber::ZERO,
        after: CommitNumber::new(1),
        entries,
    })
}

fn accepted(id: &str) -> Change {
    Change::RecordChanged {
        record_type: "Requirement".into(),
        id: id.into(),
        properties: vec!["status".into()],
    }
}

/// A write that is done says which open increment it touched, what it left accepted and scheduled for nothing, and what it left
/// built for no need. Three in a row that touch none are asked about once.
#[test]
fn a_write_says_which_increment_it_touched() {
    let view = small();
    let write = wrote(vec![accepted("req:a")]);
    let said = |tool: &str, write: &Wrote, sent: &Said, held: &Held| {
        let (field, held) =
            increment::after_a_write::<StandsIn>(&view, None, tool, write, sent, held);
        (field.map(Value::Object), held)
    };
    let nothing = Said::Nothing;
    assert_eq!(
        said("add_requirement", &write, &nothing, &Held::default()).0,
        None,
        "a design with no open increment"
    );
    assert_eq!(
        asked(),
        ["current_increment None None"],
        "nothing more is read"
    );

    let second = Open {
        epoch_id: "epoch:b".into(),
        name: "Second".into(),
        name_cut: false,
    };
    let current = Current {
        open: vec![first(), second],
        current: Some("epoch:a".into()),
        ..Current::default()
    };
    answers("current_increment", current.clone());
    let touched = |ids: &[&str]| {
        let ids: std::collections::BTreeSet<String> = ids.iter().map(ToString::to_string).collect();
        answers("increments_touched", ids);
    };
    touched(&["epoch:a", "epoch:b"]);
    answers(
        "unscheduled_among",
        vec![UnscheduledItem {
            item_id: "req:a".into(),
            item_type: "Requirement".into(),
            name: None,
            name_cut: false,
        }],
    );
    answers(
        "built_with_no_requirement",
        BuiltWithNoRequirement {
            functions: vec![BuiltFunction {
                id: "cap:b".into(),
                name: None,
                name_cut: false,
                status: "realized".into(),
            }],
        },
    );
    let (field, held) = said("add_change_event", &write, &nothing, &Held::default());
    let field = field.unwrap();
    assert_eq!(
        (&field["epoch_id"], &field["by"], &field["touched"]),
        (&json!("epoch:a"), &json!("worked_out"), &json!(true))
    );
    assert_eq!(field["also_touched"], json!(["epoch:b"]));
    assert_eq!(field["change_touches"].as_array().unwrap().len(), 2);
    assert_eq!(field["accepted_unscheduled"]["count"], 1, "{field}");
    assert_eq!(
        field["accepted_unscheduled"]["open"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        field["built_with_no_requirement"]["items"][0]["item_id"],
        "cap:b"
    );
    let among = "unscheduled_among [(\"Requirement\", \"req:a\")]".to_string();
    assert!(asked().contains(&among));

    // An open increment with nothing left to do is asked about once.
    answers("nothing_left", vec![("epoch:b".to_string(), 3usize)]);
    let (field, held) = said("add_change_event", &write, &nothing, &held);
    let field = field.unwrap();
    assert_eq!(field["nothing_left"][0]["epoch_id"], "epoch:b", "{field}");
    assert_eq!(field["nothing_left"][0]["steps_done"], 3);
    assert!(field["nothing_left"][0]["ask"].is_string());
    let (field, held) = said("add_change_event", &write, &nothing, &held);
    assert!(field.unwrap().get("nothing_left").is_none());
    answers("nothing_left", Vec::<(String, usize)>::new());

    touched(&[]);
    let mut held = held;
    let mut asks = Vec::new();
    for _ in 0..4 {
        let (field, next) = said("add_requirement", &write, &nothing, &held);
        asks.push(field.unwrap().get("ask").is_some());
        held = next;
    }
    assert_eq!(asks, [false, false, true, false]);

    let id = Said::Id("epoch:b".into());
    answers(
        "current_increment",
        Current {
            sent_not_open: Some(NotOpen::Reads("arrived".into())),
            ..current
        },
    );
    asked();
    let (field, after) = said("add_requirement", &Wrote::Nothing, &id, &held);
    let not_taken = field.unwrap()["not_taken"].as_str().unwrap().to_string();
    assert!(not_taken.contains("arrived"), "{not_taken}");
    assert_eq!(after.said(), None);
    assert_eq!(
        asked(),
        [
            "current_increment Some(\"epoch:b\") None",
            "increment_told_by_the_design epoch:a"
        ],
        "asked only of an increment that was worked out and not touched"
    );

    for ask in [
        "current_increment",
        "increments_touched",
        "unscheduled_among",
        "built_with_no_requirement",
    ] {
        fails(ask, "the disk is gone");
        let (field, after) = said("add_requirement", &write, &nothing, &held);
        let field = field.unwrap();
        assert!(
            field["not_read"]
                .as_str()
                .unwrap()
                .contains("the disk is gone"),
            "{ask}: {field}"
        );
        assert_eq!(after, held, "{ask}: the session is as it was");
        no_longer_fails(ask);
    }
}

/// A session that goes on from an increment is asked about it, also when it cleared what it said, and the answer in place of
/// the call says how to mark it. Nothing is read for any other call.
#[test]
fn going_on_from_a_finished_increment_is_answered_with_how_to_mark_it() {
    let view = small();
    let ground = Open {
        epoch_id: "epoch:ground".into(),
        name: "The ground drains".into(),
        name_cut: false,
    };
    let now = Current {
        open: vec![ground.clone()],
        current: Some("epoch:ground".into()),
        by_session: true,
        ..Current::default()
    };
    answers("current_increment", now);
    let after = |sent: &Said, held: &Held| {
        increment::after_a_write::<StandsIn>(&view, None, "a_tool", &Wrote::Nothing, sent, held).1
    };
    let on = after(&Said::Id("epoch:ground".into()), &Held::default());
    let cleared = after(&Said::Nothing, &after(&Said::Clear, &on));
    assert_eq!((on.said(), cleared.said()), (Some("epoch:ground"), None));

    let refused = |sent: &Said, held: &Held| increment::refused::<StandsIn>(&view, sent, held);
    let to = Said::Id("epoch:trees".into());
    asked();
    assert!(refused(&to, &on).is_none(), "it may be left");
    assert_eq!(asked(), ["left_unmarked epoch:ground epoch:trees"]);
    assert!(refused(&to, &Held::default()).is_none());
    assert!(refused(&Said::Nothing, &on).is_none());
    assert!(refused(&Said::Clear, &on).is_none());
    assert_eq!(asked(), Vec::<String>::new());

    let left = planning::leaving::Unmarked {
        increment: ground,
        steps_done: 3,
    };
    answers("left_unmarked", left);
    for held in [&on, &cleared] {
        let Some(Answer::Refusal(words)) = refused(&to, held) else {
            panic!("refused");
        };
        for said in [
            "The ground drains",
            "'epoch:trees'",
            "(3)",
            "`arrived`",
            "ask_question",
        ] {
            assert!(words.contains(said), "{said}: {words}");
        }
    }
    fails("left_unmarked", "the disk is gone");
    let Some(Answer::Failure(words)) = refused(&to, &on) else {
        panic!("a failure");
    };
    assert!(words.contains("the disk is gone"));
    no_longer_fails("left_unmarked");
}

/// A write that is done says what it left unanswered, and the functions it left in no part; what cannot be read after it is
/// said, and does not undo it.
#[test]
fn a_write_says_what_it_left_unanswered_and_in_no_part() {
    let view = small();
    let write = wrote(vec![accepted("req:a")]);
    let left = |write: &Wrote| left_unanswered::after_a_write::<StandsIn>(&view, write);
    let apart = |write: &Wrote| with_no_module::after_a_write::<StandsIn>(&view, write);
    for quiet in [Wrote::Nothing, Wrote::NotRead] {
        assert_eq!(apart(&quiet), None);
    }
    assert_eq!(left(&Wrote::Nothing), (None, 0));
    let (field, took) = left(&Wrote::NotRead);
    assert!(field.unwrap()["not_read"].is_string());
    assert_eq!(took, 0);
    assert!(asked().is_empty(), "nothing is read for either");

    assert_eq!(left(&write), (None, 0));
    assert_eq!(apart(&write), None);
    answers(
        "sources_changed",
        vec![
            ("Requirement".to_string(), "req:a".to_string()),
            ("Requirement".to_string(), "req:b".to_string()),
        ],
    );
    asked();
    assert_eq!(left(&write).0, None, "every one behind them has answered");
    assert_eq!(
        asked(),
        [
            "sources_changed",
            "unanswered_behind Requirement req:a",
            "unanswered_behind Requirement req:b"
        ]
    );
    let items = ["ver:a", "ver:b", "ver:c", "ver:d", "ver:e", "ver:f"];
    answers("unanswered_behind", unanswered("req:a", &items));
    let field = left(&write).0.unwrap();
    assert_eq!(field["sources"][0]["count"], 6);
    assert_eq!(field["sources"][0]["items"].as_array().unwrap().len(), 5);
    assert!(field["how"].is_string());
    answers(
        "with_no_module",
        WithNoModule {
            functions: ids(&["cap:b"]),
            ..WithNoModule::default()
        },
    );
    assert_eq!(apart(&write).unwrap()["ids"], json!(["cap:b"]));

    for ask in ["sources_changed", "unanswered_behind"] {
        fails(ask, "the disk is gone");
        let (field, took) = left(&write);
        let words = field.unwrap()["not_read"].as_str().unwrap().to_string();
        assert!(words.contains("the disk is gone"), "{ask}: {words}");
        assert!(took > 0, "the whole allowance is counted");
        no_longer_fails(ask);
    }
    fails("with_no_module", "the disk is gone");
    let field = apart(&write).unwrap();
    assert!(
        field["not_read"]
            .as_str()
            .unwrap()
            .contains("the disk is gone")
    );
}

/// What a write made is told from its list of changes alone, read in the design that holds it, and looked for in another by
/// that one's own index; the field names what is held there, or who was not asked, or is not there at all.
#[test]
fn a_write_says_what_another_design_holds_already() {
    use hub::twice::{HeldElsewhere, HeldIn, HoldsAlike};
    use kinds::common::held_elsewhere::{HeldAlike, Written};
    use tools::held_elsewhere::{LOOKED_FOR, Made, field, written};
    use tools::served::Opened;
    let created = |record_type: &str, id: String| Change::RecordCreated {
        record_type: record_type.into(),
        id,
    };
    let write = wrote(vec![
        created("Requirement", "req:new".into()),
        created("Component", "cmp:new".into()),
        accepted("req:a"),
    ]);
    let made = Made::by(&write);
    assert_eq!(made.0, [("Requirement".to_string(), "req:new".to_string())]);
    for quiet in [Wrote::Nothing, Wrote::NotRead] {
        assert_eq!(Made::by(&quiet), Made::default());
    }
    assert!(asked().is_empty(), "nothing is read for it");
    let view = small();
    let new = Written {
        id: "req:new".into(),
        ..Written::default()
    };
    answers("written", Some(new.clone()));
    assert_eq!(
        written::<StandsIn>(&view, &made),
        std::slice::from_ref(&new)
    );
    assert_eq!(asked(), ["written Requirement req:new"]);
    fails("written", "the disk is gone");
    assert!(
        written::<StandsIn>(&view, &made).is_empty(),
        "the write stands"
    );
    no_longer_fails("written");

    let alike = HeldAlike {
        written: "req:new".into(),
        node_id: "req:same".into(),
        node_type: "Requirement".into(),
        name: "The same".into(),
        status: Some("accepted".into()),
        close: 0.8,
    };
    answers("held_alike", vec![alike.clone()]);
    let open = holding(small());
    let view = open.seen(graph::StopSignal::default(), None);
    asked();
    assert_eq!(
        open.held_alike(&view, "H", &[new]).unwrap(),
        vec![alike.clone()]
    );
    assert_eq!(asked(), ["held_alike 0123456789abcdef H [\"req:new\"]"]);

    let plain = |id: &str| id.to_string();
    let none = HeldElsewhere::default();
    assert_eq!(field(&none, &made, &plain), None);
    let held = HeldIn {
        design: "dam".into(),
        called: "the dam".into(),
        alike,
    };
    let found = HeldElsewhere {
        held: vec![held; 8],
        not_read: Vec::new(),
    };
    let said = field(&found, &made, &|id| format!("mill:{id}")).unwrap();
    assert_eq!(
        (&said["count"], said["records"].as_array().unwrap().len()),
        (&json!(8), 6)
    );
    assert_eq!(
        said["records"][0],
        json!({"written": "mill:req:new", "other_design": "dam", "called": "the dam", "other_id": "req:same",
            "node_type": "Requirement", "name": "The same", "status": "accepted"})
    );
    assert!(said.get("not_asked").is_none() && said.get("written_not_looked_for").is_none());

    let unread = HeldElsewhere {
        held: Vec::new(),
        not_read: (0..7).map(|n| (format!("d{n}"), "late".into())).collect(),
    };
    let many = (0..LOOKED_FOR + 3).map(|n| created("Capability", format!("cap:{n}")));
    let made = Made::by(&wrote(many.collect()));
    let said = field(&unread, &made, &plain).unwrap();
    assert_eq!(said["not_asked"]["count"], 7);
    assert_eq!(said["not_asked"]["designs"].as_array().unwrap().len(), 5);
    assert_eq!(said["written_not_looked_for"], 3);
    assert_ne!(said["note"], field(&found, &made, &plain).unwrap()["note"]);
}

/// The walk another design of the hub asks of this one is the walk of this design, with the open increments it touches.
#[test]
fn a_walk_another_design_asks_for_is_this_designs_own() {
    use hub::walk::Walkable;
    use tools::served::Opened;
    let open = holding(small());
    let view = open.seen(graph::StopSignal::default(), None);
    asked();
    let walked = open.walk(&view, &ids(&["req:a"]), 3).unwrap();
    assert_eq!(walked.radius, BlastRadius::default());
    assert!(walked.increments.is_none());
    assert_eq!(
        asked(),
        [
            "propagate_from 0123456789abcdef [\"req:a\"] 3",
            "increments_reached"
        ]
    );
    fails("increments_reached", "the disk is gone");
    assert!(open.walk(&view, &ids(&["req:a"]), 3).is_err());
}

/// What a record says of its part in a line of reasoning stands among its fields, and what the claim behind a link reads
/// beside the link.
#[test]
fn a_record_and_a_link_are_read_with_what_the_reasoning_says() {
    let open = holding(small());
    answers("reasoning_of_a_record", json!({"standing": "contested"}));
    answers("reasoning_of_a_link", json!({"reads": "sound"}));
    let args = json!({"id": "req:a", "include_edges": true});
    let reply = data(call(&open, "get_node", args));
    assert_eq!(reply["node"]["standing"], "contested", "{reply}");
    assert!(
        reply
            .to_string()
            .contains("\"argument\":{\"reads\":\"sound\"}"),
        "{reply}"
    );
    let listed = data(call(
        &open,
        "scan_nodes",
        json!({"node_type": "Requirement"}),
    ));
    assert!(
        listed.to_string().contains("\"standing\":\"contested\""),
        "{listed}"
    );
    asked();
    let brief = json!({"node_type": "Requirement", "brief": true});
    let listed = data(call(&open, "scan_nodes", brief));
    assert!(!listed.to_string().contains("standing"), "{listed}");
    assert!(
        !asked().contains(&"reasoning_of".to_string()),
        "a read in brief makes no reasoning"
    );
}

fn says(design: &str, name: &str, parts: &[&str], uses: &[&str]) -> Says {
    let ids = |of: &[&str]| of.iter().map(ToString::to_string).collect();
    Says {
        design: design.into(),
        name: name.into(),
        parts: ids(parts),
        uses: ids(uses),
        ..Says::default()
    }
}

const HERE: &str = "0123456789abcdef";
const ANOTHER: &str = "fedcba9876543210";
const THIRD: &str = "1111111111111111";

fn a_clean_loop() -> Assembled<StandsIn> {
    let open = holding(small());
    answers(
        "loop_status_for",
        LoopStatus {
            clean: true,
            ..LoopStatus::default()
        },
    );
    open
}

fn standing(open: &Assembled<StandsIn>, places: Places) -> Value {
    let way = Way {
        places: Some(places),
        ..Way::default()
    };
    data(call_by(open, "loop_status", json!({}), &way))
}

/// A defect whose cause nobody has looked for keeps the loop from reading clean, and an empty list of questions from being an
/// all-clear. The count is whole and five are shown.
#[test]
fn a_cause_not_looked_for_keeps_the_loop_from_reading_clean() {
    let open = a_clean_loop();
    let status = || data(call(&open, "loop_status", json!({})));
    let reply = status();
    assert_eq!(reply["clean"], true, "{reply}");
    assert!(reply.get("causes_not_looked_for").is_none(), "{reply}");

    let owed = |i: usize| Owed {
        finding_id: format!("fact:{i}"),
        name: None,
        subject_id: "cap:a".into(),
    };
    answers(
        "causes_not_looked_for",
        (0..7).map(owed).collect::<Vec<_>>(),
    );
    let reply = status();
    let field = &reply["causes_not_looked_for"];
    assert_eq!(reply["clean"], false, "{reply}");
    assert_eq!(
        (&field["count"], &field["not_shown"]),
        (&json!(7), &json!(2))
    );
    assert_eq!(field["items"].as_array().unwrap().len(), 5);
    assert_eq!(
        field["items"][0],
        json!({"finding_id": "fact:0", "subject_id": "cap:a"})
    );
    let questions = data(call(&open, "open_questions", json!({})));
    let hint = questions["loop_hint"].as_str().unwrap();
    assert!(hint.contains("not an all-clear"), "{hint}");
}

/// A hub's loop names each design no other names, in `next` and in its own field, and is not clean until each is answered;
/// a design named by another is told by which.
#[test]
fn a_design_of_a_hub_with_no_place_is_named_and_keeps_the_loop_from_reading_clean() {
    let open = a_clean_loop();
    let mut places = Places {
        hub: Some(HERE.into()),
        said: vec![
            says(HERE, "The mill", &[ANOTHER], &[]),
            says(ANOTHER, "The dam", &[], &[]),
            says(THIRD, "The farm", &[], &[HERE]),
        ],
        may_not_read: vec!["2222222222222222".into()],
        ..Places::default()
    };
    let reply = standing(&open, places.clone());
    assert_eq!(reply["clean"], false, "{reply}");
    let field = &reply["stands_to_others"];
    let id = checks::belongs_to_nothing_id(THIRD);
    assert_eq!(
        field["not_placed"],
        json!([{"design": THIRD, "name": "The farm", "answer_under": id}])
    );
    assert_eq!(field["not_placed_count"], 1);
    let way = Way {
        places: Some(places.clone()),
        ..Way::default()
    };
    let empty = data(call_by(&open, "open_questions", json!({}), &way));
    let hint = empty["loop_hint"].as_str().unwrap();
    assert!(
        hint.contains("loop owes: a design of this hub with no place yet"),
        "{hint}"
    );
    assert_eq!(field["answer_in"], HERE);
    assert_eq!(field["may_not_read"], json!(["2222222222222222"]));
    assert_eq!(field["reads_clean"], false);
    assert_eq!(
        field["named_by"],
        json!([{"design": THIRD, "name": "The farm", "relation": ["uses"]}])
    );
    let next = reply["next"].as_array().unwrap();
    let line = next.last().unwrap().as_str().unwrap();
    assert!(line.starts_with(
        "NO PLACE IN THE HUB YET: no other design names 'The farm' (1111111111111111) as"
    ));

    // Answered: nothing is owed, and who names it is still told.
    places.belong_to_nothing.insert(THIRD.into());
    let reply = standing(&open, places.clone());
    assert_eq!(reply["clean"], true, "{reply}");
    let field = reply["stands_to_others"].as_object().unwrap();
    assert_eq!(
        field.keys().collect::<Vec<_>>(),
        ["named_by", "named_by_count"]
    );
    assert_eq!(reply["next"], json!([]));

    // One not read: whether any has no place is not known.
    places.not_read = vec![("3333333333333333".into(), "it is moving".into())];
    let reply = standing(&open, places.clone());
    assert_eq!(reply["clean"], false, "{reply}");
    let field = &reply["stands_to_others"];
    assert_eq!(field["not_read"][0]["why"], "it is moving");
    assert!(
        field["clean_note"]
            .as_str()
            .unwrap()
            .starts_with("Not every design")
    );

    // The rows a person is asked about are all there, the line names ten, and both say how many there are.
    places.not_read.clear();
    for n in 0..102 {
        places
            .said
            .push(says(&format!("{n:016}"), "One more", &[], &[]));
    }
    let reply = standing(&open, places);
    let field = &reply["stands_to_others"];
    assert_eq!(field["not_placed_count"], 102);
    assert_eq!(field["not_placed"].as_array().unwrap().len(), 100);
    let line = reply["next"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .as_str()
        .unwrap();
    assert!(
        line.contains("no other design names 102 designs ('One more'")
            && line.contains("and 92 more) as a part of it"),
        "{line}"
    );

    // Nothing to say, and no other design reached: no field.
    let alone = Places {
        said: vec![says(ANOTHER, "The dam", &[], &[])],
        ..Places::default()
    };
    let reply = standing(&open, alone);
    assert!(reply.get("stands_to_others").is_none() && reply["clean"] == true);
    let reply = data(call(&open, "loop_status", json!({})));
    assert!(reply.get("stands_to_others").is_none(), "{reply}");
}

/// A pinned design whose relation nobody stated is named as reflow2 names it, and `clean` stays; unless another design says
/// the pinned one is a part of it.
#[test]
fn a_pin_that_does_not_say_how_its_design_stands_is_named_unless_another_design_says_it() {
    let open = a_clean_loop();
    let unsaid = Pin {
        relation: Vec::new(),
        ..a_pin()
    };
    answers("pins", vec![unsaid]);
    let reply = data(call(&open, "loop_status", json!({})));
    let said = reply["members_unlinked"][0].as_str().unwrap();
    assert!(
        said.contains("does not say how it stands to this design"),
        "{said}"
    );
    assert_eq!(reply["next"], json!([said]));
    assert_eq!(reply["clean"], true);

    let answered = |parts: &[&str]| Places {
        said: vec![says(THIRD, "The farm", parts, &[ANOTHER])],
        ..Places::default()
    };
    let reply = standing(&open, answered(&[]));
    assert_eq!(reply["members_unlinked"].as_array().unwrap().len(), 1);
    let reply = standing(&open, answered(&[ANOTHER]));
    assert!(reply.get("members_unlinked").is_none(), "{reply}");
    // One with no place at all is asked about once, by the line that says so.
    let no_place = Places {
        hub: Some(HERE.into()),
        said: vec![says(ANOTHER, "The dam", &[], &[])],
        ..Places::default()
    };
    let reply = standing(&open, no_place);
    assert!(reply.get("members_unlinked").is_none(), "{reply}");
    assert_eq!(reply["next"].as_array().unwrap().len(), 1, "{reply}");
}

/// A design that is a part of this one, and that no part here is said to be, is asked about whatever else is reached.
#[test]
fn a_part_with_a_design_of_its_own_is_asked_about_and_the_answer_that_none_is_it_is_said_back() {
    let open = a_clean_loop();
    answers(
        "not_tied",
        vec![NotTied {
            design: ANOTHER.into(),
            name: "The dam".into(),
            dependency: "dep:dam".into(),
        }],
    );
    let reply = data(call(&open, "loop_status", json!({})));
    assert_eq!(reply["clean"], false, "{reply}");
    let id = checks::no_part_is_it_id(ANOTHER);
    let field = &reply["stands_to_others"];
    assert_eq!(
        field["not_tied"],
        json!([{"design": ANOTHER, "name": "The dam", "dependency": "dep:dam", "answer_under": id}])
    );
    assert_eq!(field["reads_clean"], false);
    let line = reply["next"][0].as_str().unwrap();
    assert!(
        line.starts_with("A PART WITH A DESIGN OF ITS OWN: no part here is said to be 'The dam'"),
        "{line}"
    );
    let empty = data(call(&open, "open_questions", json!({})));
    let hint = empty["loop_hint"].as_str().unwrap();
    assert!(hint.contains("not said to be any part here"), "{hint}");

    let open = holding(small());
    answers("record_acknowledgement", "dec:ack".to_string());
    let item = json!({"gap_id": id, "affected_ids": [ANOTHER], "reason": "None of them is it."});
    let reply = data(call(&open, "acknowledge_gaps", json!({"gaps": [item]})));
    assert_eq!(
        reply["recorded_answers"],
        json!([{"decision_id": "dec:ack", "design": ANOTHER, "no_part_is_it": true}])
    );
}

/// Before a change the reply hands on the function's part, what it may use and its interfaces; it is outside the size the
/// reply is held to, and what is stored of an interface is left out, the last first, where the field would grow too large.
#[test]
fn a_walk_hands_on_what_the_change_is_to_keep_within() {
    let open = holding(small());
    let called = |id: &str, name: &str| Called {
        id: id.into(),
        name: name.into(),
    };
    let interface = |id: &str, spec: Option<&str>, by: Vec<Called>| InterfaceOf {
        interface: called(id, id),
        provided_by: by,
        stored: spec.map_or_else(Default::default, |s| props! {"spec" => s}),
    };
    let long = "x".repeat(400);
    let roof = PartAt {
        part: called("cmp:roof", "The roof"),
        may_use: vec![called("cmp:frame", "The frame")],
        provides: vec![interface("ifc:hinge", Some("Two pins."), vec![])],
        uses: vec![
            interface("ifc:outlet", None, vec![called("cmp:gutter", "The gutter")]),
            interface("ifc:seat", Some(&long), vec![]),
        ],
    };
    let function = |id: &str, parts: &[&str]| FunctionAt {
        function: called(id, "It does one thing"),
        parts: ids(parts),
    };
    answers(
        "works_within",
        WorksWithin {
            functions: vec![
                function("cap:rain", &["cmp:roof"]),
                function("cap:heat", &[]),
            ],
            parts: vec![roof],
        },
    );
    let walk = |args: Value| data(call(&open, "propagate_from", args));
    let reply = walk(json!({"seed_ids": ["cap:rain"]}));
    let field = &reply["works_within"];
    assert_eq!(
        field["functions"],
        json!([{"node_id": "cap:rain", "name": "It does one thing", "given_to": ["cmp:roof"]}])
    );
    assert_eq!(
        field["given_to_no_part"][0]["node_id"], "cap:heat",
        "{field}"
    );
    let part = &field["parts"][0];
    assert_eq!(
        part["may_use"],
        json!([{"node_id": "cmp:frame", "name": "The frame"}])
    );
    assert_eq!(part["provides"][0]["stored"], json!({"spec": "Two pins."}));
    assert_eq!(part["uses"][0]["nothing_said"], true, "{field}");
    assert_eq!(part["uses"][0]["provided_by"][0]["node_id"], "cmp:gutter");
    assert_eq!(part["uses"][1]["stored"]["spec"], long.as_str());
    let how = field["how"].as_str().unwrap();
    for said in [
        "Keep the work inside",
        "belong to no part yet",
        "hold no word",
    ] {
        assert!(how.contains(said), "{how}");
    }

    // Held to its share, the last interface's words go first; each keeps its id.
    let small = Way {
        budget: Some(6000),
        ..Way::default()
    };
    let args = json!({"seed_ids": ["cap:rain"]});
    let reply = data(call_by(&open, "propagate_from", args, &small));
    let part = &reply["works_within"]["parts"][0];
    assert_eq!(part["uses"][1]["spec_left_out"], true, "{reply}");
    assert_eq!(part["uses"][1]["node_id"], "ifc:seat");

    // A change that starts from nothing that belongs to a part holds none, and neither does one that arrives.
    answers("works_within", WorksWithin::default());
    let reply = walk(json!({"seed_ids": ["req:a"]}));
    assert!(reply.get("works_within").is_none(), "{reply}");
}

/// A function whose work sits in other parts is put to the person by both replies, what could not be read is counted, and the
/// answer that it is meant is said back with the part it was given for.
#[test]
fn a_function_whose_work_sits_elsewhere_is_a_question_and_no_defect() {
    let open = a_clean_loop();
    let mast = Elsewhere {
        id: "cmp:mast".into(),
        name: "The mast".into(),
        by: ids(&["art:tiller"]),
    };
    let steer = WorkedElsewhere {
        id: "cap:steer".into(),
        name: "Steers the boat".into(),
        given_to: ids(&["cmp:rudder"]),
        some_at_home: false,
        elsewhere: vec![mast],
    };
    let found = WorkElsewhere {
        functions: vec![steer],
        read: 4,
        not_readable: 3,
    };
    answers("work_elsewhere", found);
    let id = checks::meant_to_be_in_id("cap:steer", "cmp:mast");
    for tool in ["loop_status", "detect_gaps"] {
        let reply = data(call(&open, tool, json!({})));
        if tool == "loop_status" {
            assert_eq!(reply["clean"], true, "{reply}");
        }
        let field = &reply["work_elsewhere"];
        assert_eq!(
            field["functions"],
            json!([{"node_id": "cap:steer", "name": "Steers the boat", "given_to": ["cmp:rudder"],
                "some_at_home": false, "elsewhere": [{"node_id": "cmp:mast", "name": "The mast", "things": 1,
                    "by": ["art:tiller"], "answer_under": id}]}])
        );
        let counts = ["count", "none_at_home", "read", "not_readable"].map(|of| field[of].as_u64());
        assert_eq!(counts, [Some(1), Some(1), Some(4), Some(3)], "{field}");
        let how = field["how"].as_str().unwrap();
        assert!(
            how.contains("some spread is meant") && how.contains("it is not known"),
            "{how}"
        );
    }

    // With nothing to ask, what could not be read is still said; with that read too, there is no field.
    let unread = WorkElsewhere {
        not_readable: 3,
        ..WorkElsewhere::default()
    };
    answers("work_elsewhere", unread);
    let reply = data(call(&open, "loop_status", json!({})));
    assert_eq!(reply["work_elsewhere"]["count"], 0, "{reply}");
    assert!(
        reply["work_elsewhere"].get("functions").is_none(),
        "{reply}"
    );
    answers("work_elsewhere", WorkElsewhere::default());
    let reply = data(call(&open, "loop_status", json!({})));
    assert!(reply.get("work_elsewhere").is_none(), "{reply}");

    let open = holding(small());
    answers("record_acknowledgement", "dec:ack".to_string());
    let item = json!({"gap_id": id, "affected_ids": ["cmp:mast", "cap:steer"], "reason": "It is reached from there."});
    let reply = data(call(&open, "acknowledge_gaps", json!({"gaps": [item]})));
    assert_eq!(
        reply["recorded_answers"],
        json!([{"decision_id": "dec:ack", "capability_id": "cap:steer", "meant_to_be_in": "cmp:mast"}])
    );
}

/// A part given many functions is put to the person by both replies, breaks nothing, and the answer is said back.
#[test]
fn a_part_given_many_functions_is_a_question_and_no_defect() {
    let open = a_clean_loop();
    let part = |id: &str, functions| ManyFunctions {
        id: id.into(),
        name: "The deck".into(),
        functions,
    };
    let mut parts = vec![part("cmp:deck", 12)];
    let found = |parts: &[ManyFunctions]| OneBox {
        parts: parts.to_vec(),
        given: 30,
    };
    answers("many_functions", found(&parts));
    let reply = data(call(&open, "loop_status", json!({})));
    assert_eq!(reply["clean"], true, "{reply}");
    let id = checks::one_box_is_right_id("cmp:deck");
    let field = &reply["one_box"];
    assert_eq!(
        field["parts"],
        json!([{"node_id": "cmp:deck", "name": "The deck", "functions": 12, "answer_under": id}])
    );
    assert_eq!(
        (&field["count"], &field["functions_given_to_parts"]),
        (&json!(1), &json!(30))
    );
    assert!(
        field["how"]
            .as_str()
            .unwrap()
            .contains("one box is what they want")
    );

    // The gap list says the same; the first five are listed, and the count is whole.
    parts.extend((0..6).map(|n| part(&format!("cmp:{n}"), 11)));
    answers("many_functions", found(&parts));
    let reply = data(call(&open, "detect_gaps", json!({})));
    assert_eq!(reply["one_box"]["count"], 7, "{reply}");
    assert_eq!(reply["one_box"]["parts"].as_array().unwrap().len(), 5);
    answers("many_functions", OneBox::default());
    let reply = data(call(&open, "loop_status", json!({})));
    assert!(reply.get("one_box").is_none(), "{reply}");

    let open = holding(small());
    answers("record_acknowledgement", "dec:ack".to_string());
    let item = json!({"gap_id": id, "affected_ids": ["cmp:deck"], "reason": "It is cast in one."});
    let reply = data(call(&open, "acknowledge_gaps", json!({"gaps": [item]})));
    assert_eq!(
        reply["recorded_answers"],
        json!([{"decision_id": "dec:ack", "component_id": "cmp:deck", "one_box_is_right": true}])
    );
}

/// What a failed run took back keeps the design from reading clean; what is only claimed is a count beside it.
#[test]
fn what_a_failed_run_took_back_is_said_and_what_is_only_claimed_is_counted() {
    let open = a_clean_loop();
    let unshown = |n: usize| Unshown {
        node_id: format!("cap:{n}"),
        node_type: "Capability".into(),
        name: "Ring the bell".into(),
    };
    let failed = |n: usize| NoLongerShown {
        check: format!("ver:{n}"),
        name: "The drill".into(),
        failed_on: Some("2026-12-05".into()),
        no_longer_shown: (0..7).map(unshown).collect(),
    };
    let claimed = |n: usize| Claimed {
        function: format!("cap:{n}"),
        name: "Light the stairs".into(),
        check: "ver:lamp".into(),
    };
    answers(
        "shown_or_claimed",
        ShownOrClaimed {
            checked: 9,
            shown: 3,
            claimed: (0..6).map(claimed).collect(),
        },
    );
    for tool in ["loop_status", "graph_report"] {
        let reply = data(call(&open, tool, json!({})));
        let field = &reply["shown_or_claimed"];
        assert_eq!(
            (
                &field["functions_checked"],
                &field["shown"],
                &field["claimed"]
            ),
            (&json!(9), &json!(3), &json!(6))
        );
        assert_eq!(field["first_claimed"].as_array().unwrap().len(), 5);
        assert!(reply.get("no_longer_shown").is_none(), "{reply}");
        assert_ne!(reply.get("clean"), Some(&json!(false)), "{reply}");
    }
    answers("no_longer_shown", (0..6).map(failed).collect::<Vec<_>>());
    for tool in ["loop_status", "graph_report"] {
        let reply = data(call(&open, tool, json!({})));
        let field = &reply["no_longer_shown"];
        assert_eq!(field["checks"], 6);
        assert_eq!(field["first"].as_array().unwrap().len(), 5);
        let row = &field["first"][0];
        assert_eq!(
            (&row["check"], &row["takes_back"], &row["failed_on"]),
            (&json!("ver:0"), &json!(7), &json!("2026-12-05"))
        );
        assert_eq!(row["first"].as_array().unwrap().len(), 5);
        assert_ne!(reply.get("clean"), Some(&json!(true)), "{reply}");
    }
    let Answer::Reply(tools::answer::Reply::Prose(document)) =
        call(&open, "graph_report", json!({"format": "markdown"}))
    else {
        panic!("a document");
    };
    assert!(document.contains("**The drill** failed when it last ran, on 2026-12-05"));
    assert!(document.contains("; and 2 more.") && document.contains("- and 1 more checks"));
}

/// What still rests on a belief that is true no longer is counted whole and named in part, and the design does not read clean.
#[test]
fn what_rests_on_a_belief_that_ended_keeps_the_design_from_reading_clean() {
    let open = a_clean_loop();
    let rested = |n: usize| Rested {
        node_id: format!("dec:{n}"),
        node_type: "Decision".into(),
        name: "The ferry burns oil".into(),
        through: None,
        answer_under: Some(format!("gap:{n}")),
    };
    let ended = |n: usize| Ended {
        belief: format!("fact:{n}"),
        name: "Oil stays cheap".into(),
        since: None,
        rested_on_it: 7,
        directly: 7,
        or_more: false,
        first: (0..7).map(rested).collect(),
    };
    answers("still_rested_on", (0..6).map(ended).collect::<Vec<_>>());
    let reply = data(call(&open, "loop_status", json!({})));
    assert_eq!(reply["clean"], false, "{reply}");
    let field = &reply["rests_on_what_ended"];
    assert_eq!(
        (&field["count"], &field["on_beliefs"]),
        (&json!(42), &json!(6))
    );
    let beliefs = field["beliefs"].as_array().unwrap();
    assert_eq!(
        (beliefs.len(), beliefs[0]["first"].as_array().unwrap().len()),
        (5, 5)
    );
    assert_eq!(
        beliefs[0]["first"][0],
        json!({"node_id": "dec:0", "node_type": "Decision", "name": "The ferry burns oil", "answer_under": "gap:0"})
    );
    answers("still_rested_on", Vec::<Ended>::new());
    let reply = data(call(&open, "loop_status", json!({})));
    assert_eq!(reply["clean"], true, "{reply}");
    assert!(reply.get("rests_on_what_ended").is_none(), "{reply}");
}

/// What the accepted requirements do not say is counted whole and named in part, with the id each answer is given under; it
/// breaks nothing.
#[test]
fn what_requirements_do_not_say_is_counted_and_breaks_nothing() {
    let open = a_clean_loop();
    let one = |n: usize, what: &[Unsaid]| Unexplained {
        requirement: format!("req:{n}"),
        name: "The ferry runs at night".into(),
        not_said: what
            .iter()
            .map(|w| (*w, format!("gap:{n}-{}", w.name())))
            .collect(),
    };
    let found = NotSaid {
        read: 9,
        requirements: (0..7)
            .map(|n| match n {
                0 => one(n, &[Unsaid::Reason, Unsaid::Check]),
                6 => one(n, &[Unsaid::Check, Unsaid::Origin]),
                _ => one(n, &[Unsaid::Check]),
            })
            .collect(),
        states_no_need: None,
    };
    answers("not_said_of_requirements", found);
    let reply = data(call(&open, "loop_status", json!({})));
    assert_eq!(reply["clean"], true, "{reply}");
    let field = &reply["not_said_of_requirements"];
    assert_eq!(
        (&field["of"], &field["no_check"], &field["no_reason"]),
        (&json!(9), &json!(7), &json!(1))
    );
    assert_eq!(field["no_origin"], 1, "{field}");
    for absent in ["no_source", "no_need", "states_no_need"] {
        assert!(field.get(absent).is_none(), "{field}");
    }
    assert_eq!(field["first"].as_array().unwrap().len(), 5);
    assert_eq!(
        field["first"][0],
        json!({"requirement": "req:0", "name": "The ferry runs at night",
            "not_said": {"reason": "gap:0-reason", "check": "gap:0-check"}})
    );

    let asked_once = NotSaid {
        read: 1,
        requirements: Vec::new(),
        states_no_need: Some("gap:need".into()),
    };
    answers("not_said_of_requirements", asked_once);
    let field = &data(call(&open, "loop_status", json!({})))["not_said_of_requirements"];
    assert_eq!(field["states_no_need"]["answer_under"], "gap:need");
    assert!(field.get("first").is_none(), "{field}");
    answers("not_said_of_requirements", NotSaid::default());
    let reply = data(call(&open, "loop_status", json!({})));
    assert!(reply.get("not_said_of_requirements").is_none(), "{reply}");
}

/// A number a decision states with no origin is named by `loop_status`, with the id the answer is given under; it breaks
/// nothing, and an answer to it is said to be one.
#[test]
fn a_number_with_no_origin_is_named_and_breaks_nothing() {
    let open = a_clean_loop();
    let stated = |decision: &str| NoOrigin {
        decision: decision.into(),
        name: "The span stays".into(),
        numbers: vec![NumberAsked {
            number: "12 ft".into(),
            answer_under: "gap:12ft".into(),
        }],
    };
    let found: Vec<_> = (0..7).map(|n| stated(&format!("dec:{n}"))).collect();
    answers("numbers_with_no_origin", found);
    let reply = data(call(&open, "loop_status", json!({})));
    assert_eq!(reply["clean"], true, "{reply}");
    let field = &reply["numbers_with_no_origin"];
    assert_eq!(
        (&field["count"], &field["in_decisions"]),
        (&json!(7), &json!(7))
    );
    assert_eq!(field["decisions"].as_array().unwrap().len(), 5);
    assert_eq!(
        field["decisions"][0],
        json!({"decision": "dec:0", "name": "The span stays",
            "numbers": [{"number": "12 ft", "answer_under": "gap:12ft"}]})
    );
    answers("numbers_with_no_origin", Vec::<NoOrigin>::new());
    let reply = data(call(&open, "loop_status", json!({})));
    assert!(reply.get("numbers_with_no_origin").is_none(), "{reply}");

    let open = holding(small());
    answers("record_acknowledgement", "dec:ack".to_string());
    let about = ("dec:0".to_string(), "12 ft".to_string());
    answers("answered_of_a_number", Some(about));
    let item = json!({"gap_id": "gap:12ft", "affected_ids": ["dec:0"], "reason": "The owner measured it."});
    let reply = data(call(&open, "acknowledge_gaps", json!({"gaps": [item]})));
    assert_eq!(
        reply["recorded_answers"],
        json!([{"decision_id": "dec:ack", "of_decision": "dec:0", "number": "12 ft", "origin_is_answered": true}])
    );
}

/// An open risk asks and breaks nothing; what one that happened threatened keeps the design from reading clean. The counts are
/// whole and five of each are shown. A design with no risk is not read for one.
#[test]
fn an_open_risk_only_asks_and_one_that_happened_keeps_the_design_from_reading_clean() {
    let open = a_clean_loop();
    fails("risks", STOPPED);
    let reply = data(call(&open, "loop_status", json!({})));
    assert!(reply.get("risks").is_none(), "{reply}");

    let open = holding(small().with_record("Risk", "risk:rain", props! {"name" => "It rains"}));
    let clean = LoopStatus {
        clean: true,
        ..LoopStatus::default()
    };
    answers("loop_status_for", clean);
    let reply = data(call(&open, "loop_status", json!({})));
    assert_eq!(reply["clean"], false, "{reply}");
    assert!(reply["risks"]["not_computed"].is_string(), "{reply}");
    no_longer_fails("risks");

    let to_ask = |n: usize| ToAsk {
        risk: format!("risk:{n}"),
        name: "It rains".into(),
        likelihood: Some("high".into()),
        consequence: None,
        lacks: [(Lack::Owner, format!("gap:{n}"))].into(),
        in_this_increment: Some(InThisIncrement {
            threatens: ids(&["cap:b"]),
            increment: "epoch:a".into(),
            answer_under: format!("gap:in-{n}"),
        }),
    };
    let asked_of = Risks {
        open: 9,
        to_ask: (0..7).map(to_ask).collect(),
        ..Risks::default()
    };
    answers("risks", asked_of.clone());
    let reply = data(call(&open, "loop_status", json!({})));
    assert_eq!(reply["clean"], true, "{reply}");
    let field = &reply["risks"];
    assert_eq!(
        (&field["open"], &field["to_ask"]["count"]),
        (&json!(9), &json!(7))
    );
    assert_eq!(field["to_ask"]["first"].as_array().unwrap().len(), 5);
    assert_eq!(
        field["to_ask"]["first"][0],
        json!({"risk": "risk:0", "name": "It rains", "likelihood": "high", "lacks": {"owner": "gap:0"},
            "in_this_increment": {"threatens": ["cap:b"], "increment": "epoch:a", "answer_under": "gap:in-0"}})
    );

    let threatened = |n: usize| Rested {
        node_id: format!("cap:{n}"),
        node_type: "Capability".into(),
        name: "The stage stands outside".into(),
        through: None,
        answer_under: Some(format!("gap:{n}")),
    };
    let happened = |n: usize| Happened {
        risk: format!("risk:{n}"),
        name: "It rained".into(),
        happened_at: Some("2026-12-30".into()),
        threatened: 8,
        directly: 7,
        or_more: false,
        first: (0..7).map(threatened).collect(),
    };
    let with_one = Risks {
        happened: (0..6).map(happened).collect(),
        ..asked_of
    };
    answers("risks", with_one);
    let reply = data(call(&open, "loop_status", json!({})));
    assert_eq!(reply["clean"], false, "{reply}");
    let field = &reply["risks"]["happened"];
    assert_eq!(
        (&field["count"], &field["of_risks"]),
        (&json!(42), &json!(6))
    );
    let risks = field["risks"].as_array().unwrap();
    assert_eq!(
        (risks.len(), risks[0]["first"].as_array().unwrap().len()),
        (5, 5)
    );

    // One with nothing to ask is named while it is open, and the design is no less clean for it.
    let watched = |n: usize| Watched {
        risk: format!("risk:{n}"),
        name: "It rains".into(),
        likelihood: None,
        consequence: Some("low".into()),
        owner: Some("who:a".into()),
    };
    let looked_after = Risks {
        open: 6,
        watched: (0..6).map(watched).collect(),
        ..Risks::default()
    };
    answers("risks", looked_after);
    let reply = data(call(&open, "loop_status", json!({})));
    assert_eq!(reply["clean"], true, "{reply}");
    let field = &reply["risks"];
    assert!(field.get("to_ask").is_none(), "{reply}");
    assert_eq!(
        (&field["open"], &field["watched"]["count"]),
        (&json!(6), &json!(6))
    );
    assert_eq!(field["watched"]["first"].as_array().unwrap().len(), 5);
    assert_eq!(
        field["watched"]["first"][0],
        json!({"risk": "risk:0", "name": "It rains", "consequence": "low", "owner": "who:a"})
    );

    answers("risks", Risks::default());
    let reply = data(call(&open, "loop_status", json!({})));
    assert!(reply.get("risks").is_none(), "none is open: {reply}");
}

fn an_item(id: &str, name: &str) -> Item {
    Item {
        id: id.into(),
        name: Some(name.into()),
    }
}

/// What is open in a design: its increment, and a leak nobody mended.
fn a_leak() -> OpenNow {
    OpenNow {
        at_work: Some(AtWork {
            increment: an_item("epoch:valve", "The valve"),
            done: 1,
            left: 2,
            next: vec![an_item("cap:seal", "The seal")],
        }),
        broken: Listed {
            count: 4,
            first: vec![an_item("fact:leak", "It leaks")],
        },
        ..OpenNow::default()
    }
}

/// A design says what is open in it, asked with the increment the session works on; it owes nothing for that.
#[test]
fn what_is_open_now_is_a_row_beside_the_loop_and_clean_stays() {
    let open = a_clean_loop();
    let reply = data(call(&open, "loop_status", json!({})));
    assert!(reply.get("open_now").is_none(), "{reply}");
    answers("open_now", a_leak());
    let reply = data(call(&open, "loop_status", json!({})));
    assert_eq!(
        (&reply["clean"], &reply["next"]),
        (&json!(true), &json!([]))
    );
    let rows = reply["open_now"]["designs"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["design"], HERE);
    assert_eq!(
        rows[0]["increment"],
        json!({"id": "epoch:valve", "name": "The valve", "steps_done": 1, "steps_left": 2,
               "next": [{"id": "cap:seal", "name": "The seal"}]})
    );
    assert_eq!(
        rows[0]["broken"],
        json!({"count": 4, "first": [{"id": "fact:leak", "name": "It leaks"}]})
    );
    assert!(asked().contains(&"open_now".to_string()), "{:?}", asked());

    // A reading that ran out of time says so, and the loop is answered.
    fails("open_now", STOPPED);
    let reply = data(call(&open, "loop_status", json!({})));
    assert!(reply["open_now"]["not_computed"].is_string(), "{reply}");
    assert_eq!(reply["clean"], true);
}

/// On a hub itself each design with something open has a row, its ids as a caller of the hub passes them back; how many have
/// nothing is told, and one not read is named. Held to its size it names fewer things, and then says which rows are not
/// there.
#[test]
fn on_a_hub_what_is_open_in_each_of_its_designs_is_one_row() {
    let open = a_clean_loop();
    let of = |design: &str, name: &str, open: OpenNow| OpenIn {
        design: design.into(),
        name: name.into(),
        open,
    };
    let across = OpenAcross {
        read: vec![
            of(HERE, "The mill", a_leak()),
            of(ANOTHER, "The dam", a_leak()),
            of(THIRD, "The farm", OpenNow::default()),
        ],
        not_read: vec![("2222222222222222".into(), "it is moving".into())],
    };
    let places = |across: OpenAcross| Places {
        hub: Some(HERE.into()),
        said: vec![says(HERE, "The mill", &[ANOTHER, THIRD], &[])],
        open: Some(across),
        ..Places::default()
    };
    let field = standing(&open, places(across.clone()))["open_now"].take();
    let rows = field["designs"].as_array().unwrap();
    assert_eq!(rows.len(), 2, "{field}");
    assert_eq!(rows[0]["increment"]["id"], "epoch:valve");
    assert_eq!(rows[1]["increment"]["id"], format!("{ANOTHER}:epoch:valve"));
    assert_eq!(
        rows[1]["broken"]["first"][0]["id"],
        format!("{ANOTHER}:fact:leak")
    );
    assert_eq!(field["nothing_open_in"], 1);
    assert_eq!(
        field["not_read"],
        json!([{"design": "2222222222222222", "why": "it is moving"}])
    );
    assert!(
        !asked().contains(&"open_now".to_string()),
        "the hub's own row was read with the others"
    );

    let mut many = across;
    for n in 0..200 {
        many.read
            .push(of(&format!("{n:016}"), "One more", a_leak()));
    }
    let field = standing(&open, places(many))["open_now"].take();
    let rows = field["designs"].as_array().unwrap();
    assert!(rows[0]["broken"].get("first").is_none(), "{}", rows[0]);
    assert_eq!(rows[0]["broken"]["count"], 4);
    let not_shown = field["not_shown"].as_array().unwrap();
    assert_eq!(rows.len() + not_shown.len(), 202);
    assert_eq!(not_shown.last().unwrap(), "0000000000000199");
}

/// Accepting that a design belongs to nothing says back which design it is of.
#[test]
fn an_answer_that_a_design_belongs_to_nothing_is_said_back() {
    let open = holding(small());
    answers("record_acknowledgement", "dec:ack".to_string());
    let ack = |gap: String, design: &str| {
        let item =
            json!({"gap_id": gap, "affected_ids": [design], "reason": "It stands by itself."});
        data(call(&open, "acknowledge_gaps", json!({"gaps": [item]})))
    };
    let reply = ack(checks::belongs_to_nothing_id(THIRD), THIRD);
    let row = &reply["recorded_answers"][0];
    assert_eq!(
        (&row["design"], &row["belongs_to_nothing"]),
        (&json!(THIRD), &json!(true)),
        "{reply}"
    );
    let reply = ack(checks::belongs_to_nothing_id(THIRD), ANOTHER);
    assert!(reply.get("recorded_answers").is_none(), "{reply}");
}

/// A run of four checks: one looked, one had nothing to look at, one cannot know, and one was stopped.
fn looked() -> checks::WhetherLooked {
    let one = |because: &str, check: &str| {
        std::collections::BTreeMap::from([(because.to_string(), vec![check.to_string()])])
    };
    checks::WhetherLooked {
        checks: 4,
        looked: 1,
        did_not_look: one("the boat has no mast", "rigging"),
        cannot_know: one("no crew list says who sails", "crew"),
    }
}

fn looked_as_said() -> serde_json::Value {
    json!({
        "checks": 4,
        "looked": 1,
        "did_not_look": {"the boat has no mast": ["rigging"]},
        "cannot_know": {"no crew list says who sails": ["crew"]},
        "not_finished": 1,
    })
}

/// The report of what is owed and the rolled up one say it as `detect_gaps` does, and the document says it in a section of its
/// own. Nobody owes anything for it.
#[test]
fn three_reports_say_which_checks_looked() {
    let open = holding(small());
    answers(
        "loop_status_for",
        LoopStatus {
            clean: true,
            ..LoopStatus::default()
        },
    );
    answers(
        "run_checks",
        Found {
            findings: vec![],
            not_computed: vec![],
            looked: looked(),
        },
    );
    for tool in ["loop_status", "graph_report", "detect_gaps"] {
        let reply = data(call(&open, tool, json!({})));
        assert_eq!(reply["looked"], looked_as_said(), "{tool}: {reply}");
        if tool == "loop_status" {
            assert_eq!(reply["clean"], true, "{reply}");
            assert_eq!(reply["next"], json!([]), "{reply}");
        }
    }
    let Answer::Reply(tools::answer::Reply::Prose(document)) =
        call(&open, "graph_report", json!({"format": "markdown"}))
    else {
        panic!("a document");
    };
    for words in [
        "1 of the 4 gap checks looked.",
        "- the boat has no mast: rigging",
        "- no crew list says who sails: crew",
        "- stopped or failed: 1",
    ] {
        assert!(document.contains(words), "{words}: {document}");
    }

    // Where every check looked the field says so, and the document has nothing to add.
    answers(
        "run_checks",
        Found {
            looked: checks::WhetherLooked {
                checks: 4,
                looked: 4,
                ..checks::WhetherLooked::default()
            },
            ..Found::default()
        },
    );
    let reply = data(call(&open, "detect_gaps", json!({})));
    assert_eq!(reply["looked"], json!({"checks": 4, "looked": 4}));
    let Answer::Reply(tools::answer::Reply::Prose(document)) =
        call(&open, "graph_report", json!({"format": "markdown"}))
    else {
        panic!("a document");
    };
    assert!(!document.contains("did not look"), "{document}");
}
