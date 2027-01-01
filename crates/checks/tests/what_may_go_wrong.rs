//! What may go wrong and what did (detailed design 7, "What may go wrong, and what did"), on stand-ins: a small street festival
//! that may lose its power, and may be rained on.

use checks::Until;
use checks::reports::risks::{
    AnsweredOfARisk, Lack, Risks, ToAsk, Watched, answered_of_a_risk, happened_by_the_write, risks,
};
use graph::stand_in::StandInReader;
use graph::{Change, Properties, props};
use schema::names::{link, record};
use views::stand_in::StandInKept;

const POWER: &str = "risk:the-generator-fails";
const NOW: &str = "epoch:the-evening";

fn risk(more: Properties) -> Properties {
    let mut held =
        props! {"name" => "The generator fails", "status" => "open", "owner" => "The electrician"};
    held.extend(more);
    held
}

/// The generator feeds the lights, the stage is lit by them, and the stage plan rests on that; the bakery stall needs neither.
fn festival(held: Properties) -> StandInReader {
    StandInReader::new()
        .with_record(record::RISK, POWER, held)
        .with_record(
            record::COMPONENT,
            "cmp:lights",
            props! {"name" => "The lights"},
        )
        .with_link(link::RISKS, POWER, "cmp:lights", props! {})
        .with_record(
            record::DECISION,
            "dec:evening",
            props! {"name" => "The band plays after dark", "status" => "accepted"},
        )
        .with_link(link::DEPENDS_ON, "dec:evening", "cmp:lights", props! {})
        .with_record(
            record::COMPONENT,
            "cmp:stage",
            props! {"name" => "The stage"},
        )
        .with_link(link::GOVERNED_BY, "cmp:stage", "dec:evening", props! {})
        .with_record(
            record::COMPONENT,
            "cmp:stall",
            props! {"name" => "The bread stall"},
        )
        .with_record(
            record::DESIGN_EPOCH,
            NOW,
            props! {"name" => "The evening", "status" => "planned"},
        )
}

/// The same, with a second generator that answers it.
fn answered(held: Properties) -> StandInReader {
    festival(held)
        .with_record(
            record::COMPONENT,
            "cmp:spare",
            props! {"name" => "A second generator"},
        )
        .with_link(link::MITIGATES, "cmp:spare", POWER, props! {})
}

fn happened() -> Properties {
    risk(props! {"status" => "happened", "happened_at" => "2026-08-14"})
}

fn the_risk_changed() -> [Change; 1] {
    [Change::RecordChanged {
        record_type: record::RISK.into(),
        id: POWER.into(),
        properties: vec!["status".into()],
    }]
}

fn read(d: &StandInReader, increment: Option<&str>) -> Risks {
    let kept =
        StandInKept::over(d).with_withdrawn_by(kinds::common::definitions::withdrawn_definition());
    risks(d, &kept, increment, Until::none()).unwrap()
}

/// A person's answer, kept as `acknowledge_gaps` keeps one.
fn with_answer(d: StandInReader, answer_under: &str) -> StandInReader {
    let id = format!(
        "decision:ack:{}",
        answer_under.strip_prefix("gap:").unwrap()
    );
    d.with_record(
        record::DECISION,
        &id,
        props! {"name" => "Answered", "status" => "accepted"},
    )
}

fn lacks(one: &ToAsk) -> Vec<Lack> {
    one.lacks.keys().copied().collect()
}

#[test]
fn the_write_that_says_it_happened_names_what_it_threatened_the_nearest_first() {
    let (before, after) = (festival(risk(props! {})), festival(happened()));
    let found = happened_by_the_write(&before, &after, &the_risk_changed()).unwrap();
    assert_eq!(found.len(), 1);
    let one = &found[0];
    assert_eq!(
        (one.risk.as_str(), one.happened_at.as_deref()),
        (POWER, Some("2026-08-14"))
    );
    assert_eq!((one.threatened, one.directly, one.or_more), (3, 1, false));
    let named: Vec<_> = one
        .first
        .iter()
        .map(|r| (r.node_id.as_str(), r.through.as_deref()))
        .collect();
    assert_eq!(
        named,
        [
            ("cmp:lights", None),
            ("dec:evening", Some("cmp:lights")),
            ("cmp:stage", Some("dec:evening")),
        ]
    );
}

/// It is said once, by the write that says so; a risk made as one that happened is told too, since nothing said it before.
#[test]
fn it_is_said_by_the_write_that_says_so_and_by_no_other() {
    let after = festival(happened());
    let again = happened_by_the_write(&after, &after, &the_risk_changed()).unwrap();
    assert!(again.is_empty(), "it had happened already");
    let open = festival(risk(props! {}));
    let reworded = happened_by_the_write(&open, &open, &the_risk_changed()).unwrap();
    assert!(reworded.is_empty(), "it is open still");
    let made = [Change::RecordCreated {
        record_type: record::RISK.into(),
        id: POWER.into(),
    }];
    let first = happened_by_the_write(&StandInReader::new(), &after, &made).unwrap();
    assert_eq!(first.len(), 1);
}

#[test]
fn what_it_threatened_directly_is_owed_until_a_person_answers_for_it() {
    let d = festival(happened());
    let found = read(&d, None);
    assert_eq!(
        (found.open, found.to_ask.len()),
        (0, 0),
        "it is open no more"
    );
    let one = &found.happened[0];
    assert_eq!((one.threatened, one.first.len()), (1, 1));
    assert_eq!(one.first[0].node_id, "cmp:lights");
    let under = one.first[0].answer_under.clone().unwrap();
    assert_eq!(read(&with_answer(d, &under), None), Risks::default());
}

/// What was thrown away for it is no longer named.
#[test]
fn a_thing_that_was_replaced_is_owed_no_answer() {
    let d = festival(happened())
        .with_record(
            record::DECISION,
            "dec:candles",
            props! {"name" => "Lanterns instead", "status" => "accepted"},
        )
        .with_link(link::OBSOLETES, "dec:candles", "cmp:lights", props! {});
    assert_eq!(read(&d, None), Risks::default());
}

#[test]
fn an_open_risk_is_asked_about_while_nobody_owns_it_nothing_answers_it_or_it_threatens_nothing() {
    let bare = StandInReader::new().with_record(record::RISK, POWER, props! {"name" => "It rains"});
    let found = read(&bare, None);
    assert_eq!(found.open, 1);
    assert_eq!(lacks(&found.to_ask[0]), Lack::ALL);

    // An owner who is said, and an answer that stands.
    assert_eq!(
        lacks(&read(&festival(risk(props! {})), None).to_ask[0]),
        [Lack::Answer]
    );
    let looked_after = read(&answered(risk(props! {})), None);
    assert!(looked_after.to_ask.is_empty());
    // It is named still: it is open, and who watches it is said.
    let watched: Vec<&Watched> = looked_after.watched.iter().collect();
    assert_eq!((looked_after.open, watched.len()), (1, 1));
    assert_eq!(
        (watched[0].risk.as_str(), watched[0].owner.is_some()),
        (POWER, true)
    );
    assert!(read(&festival(risk(props! {})), None).watched.is_empty());
    // An owner joined to it serves as well as one written on it, and an empty word is nobody.
    let nobody = answered(risk(props! {"owner" => " "}));
    assert_eq!(lacks(&read(&nobody, None).to_ask[0]), [Lack::Owner]);
    let joined = nobody
        .with_record(record::CONTRIBUTOR, "who:e", props! {"name" => "E"})
        .with_link(link::OWNED_BY, POWER, "who:e", props! {});
    let found = read(&joined, None);
    assert!(found.to_ask.is_empty());
    assert_eq!(found.watched[0].owner.as_deref(), Some("who:e"));
    // One that can no longer happen asks nothing.
    assert_eq!(
        read(&festival(risk(props! {"status" => "retired"})), None),
        Risks::default()
    );
}

/// An answer that was itself dropped answers nothing.
#[test]
fn what_no_longer_stands_answers_no_risk() {
    let d = festival(risk(props! {}))
        .with_record(
            record::REQUIREMENT,
            "req:spare",
            props! {"name" => "A second generator stands by", "status" => "dropped"},
        )
        .with_link(link::MITIGATES, "req:spare", POWER, props! {});
    assert_eq!(lacks(&read(&d, None).to_ask[0]), [Lack::Answer]);
}

/// However well it is answered, a risk to something of now is asked about once in that increment.
#[test]
fn a_risk_to_what_is_done_now_is_asked_about_once_for_each_increment() {
    let d = answered(risk(props! {})).with_link(link::SCHEDULED_FOR, "cmp:lights", NOW, props! {});
    assert!(read(&d, None).to_ask.is_empty(), "no increment is current");
    assert!(read(&d, Some("epoch:the-clearing-up")).to_ask.is_empty());
    let found = read(&d, Some(NOW));
    let one = &found.to_ask[0];
    assert!(one.lacks.is_empty());
    let now = one.in_this_increment.as_ref().unwrap();
    assert_eq!(
        (now.threatens.as_slice(), now.increment.as_str()),
        (&["cmp:lights".to_string()][..], NOW)
    );
    let named = [POWER.to_string(), NOW.to_string()];
    assert_eq!(
        answered_of_a_risk(&now.answer_under, &named),
        Some(AnsweredOfARisk::TakenInto(POWER.into(), NOW.into()))
    );
    let under = now.answer_under.clone();
    assert!(read(&with_answer(d, &under), Some(NOW)).to_ask.is_empty());
}

#[test]
fn an_answer_is_about_one_risk_and_one_thing_it_lacks() {
    let d = StandInReader::new().with_record(record::RISK, POWER, props! {"name" => "It rains"});
    let found = read(&d, None);
    let under = found.to_ask[0].lacks[&Lack::Answer].clone();
    assert_eq!(
        answered_of_a_risk(&under, &[POWER.into()]),
        Some(AnsweredOfARisk::NeedsNo(POWER.into(), Lack::Answer))
    );
    assert_eq!(answered_of_a_risk(&under, &["risk:another".into()]), None);
    let after = read(&with_answer(d, &under), None);
    assert_eq!(
        lacks(&after.to_ask[0]),
        [Lack::Owner, Lack::WhatItThreatens]
    );
}

/// The worse first, and then the likelier; one nobody has judged stands before one that was judged low.
#[test]
fn the_open_ones_are_named_by_what_a_person_said_of_them() {
    let one = |d: StandInReader, id: &str, more: Properties| {
        let mut held = props! {"name" => id};
        held.extend(more);
        d.with_record(record::RISK, id, held)
    };
    let mut d = StandInReader::new();
    d = one(
        d,
        "risk:a-small",
        props! {"consequence" => "low", "likelihood" => "high"},
    );
    d = one(d, "risk:b-unjudged", props! {});
    d = one(
        d,
        "risk:c-grave",
        props! {"consequence" => "critical", "likelihood" => "low"},
    );
    d = one(
        d,
        "risk:d-grave-and-likely",
        props! {"consequence" => "critical", "likelihood" => "high"},
    );
    let named: Vec<_> = read(&d, None).to_ask.into_iter().map(|r| r.risk).collect();
    assert_eq!(
        named,
        [
            "risk:d-grave-and-likely",
            "risk:c-grave",
            "risk:b-unjudged",
            "risk:a-small"
        ]
    );
}

/// A part of the answer would read as the whole.
#[test]
fn a_reading_past_its_time_is_stopped() {
    let d = festival(risk(props! {}));
    let past = Until(Some(std::time::Instant::now()));
    let refused = risks(&d, &StandInKept::over(&d), None, past);
    assert!(
        matches!(refused, Err(checks::ChecksError::Stopped)),
        "{refused:?}"
    );
}
