//! When a step of an increment reads done, and what one that does not is missing (detailed design 15, "When a step of an
//! increment reads done"), on stand-ins.

#[path = "shared/as_it_runs.rs"]
mod as_it_runs;
use std::collections::BTreeSet;

use graph::stand_in::StandInReader;
use graph::{Properties, Value, props};
use planning::step::Missing;
use schema::names::{link, record};

use as_it_runs::{nothing_left, steps_not_named, steps_read};

const WALL: &str = "epoch:wall";

fn linked(d: StandInReader, link_type: &str, from: &str, to: &str) -> StandInReader {
    d.with_link(link_type, from, to, Properties::new())
}

/// A record scheduled for the wall, with the fields given.
fn step(d: StandInReader, t: &str, id: &str, fields: &[(&str, &str)]) -> StandInReader {
    let mut held = props! {"name" => id};
    for (field, value) in fields {
        held.insert((*field).into(), Value::from(*value));
    }
    linked(d.with_record(t, id, held), link::SCHEDULED_FOR, id, WALL)
}

fn epoch(d: StandInReader, id: &str, status: &str) -> StandInReader {
    d.with_record(
        record::DESIGN_EPOCH,
        id,
        props! {"name" => id, "status" => status, "sequence" => 1},
    )
}

/// A file that realizes `of`.
fn built(d: StandInReader, of: &str) -> StandInReader {
    let file = format!("art:{of}");
    let d = d.with_record(record::ARTIFACT, &file, props! {"name" => "A file"});
    linked(d, link::REALIZES, &file, of)
}

/// A check that passes and verifies `of`.
fn checked(d: StandInReader, of: &str) -> StandInReader {
    let check = format!("ver:{of}");
    let d = d.with_record(
        record::VERIFICATION,
        &check,
        props! {"name" => "A check", "status" => "passing"},
    );
    linked(d, link::VERIFIES, &check, of)
}

fn wall() -> StandInReader {
    epoch(StandInReader::new(), WALL, "planned")
}

/// What the one step is missing.
fn missing(d: &StandInReader, id: &str) -> Vec<Missing> {
    let read = steps_read(d, &[id.to_string()]).unwrap();
    assert_eq!(read.len(), 1, "{id}: {read:?}");
    assert_eq!(read[0].epoch_id, WALL);
    read[0].missing.clone()
}

fn left(d: &StandInReader) -> Vec<(String, usize)> {
    nothing_left(d, &BTreeSet::from([WALL.to_string()])).unwrap()
}

#[test]
fn a_function_is_missing_what_is_not_there() {
    let none = step(wall(), record::CAPABILITY, "cap:lay", &[]);
    assert_eq!(
        missing(&none, "cap:lay"),
        [
            Missing::Built("cap:lay".into()),
            Missing::Checked("cap:lay".into())
        ]
    );
    let half = built(none, "cap:lay");
    assert_eq!(
        missing(&half, "cap:lay"),
        [Missing::Checked("cap:lay".into())]
    );
    assert!(left(&half).is_empty());
    let whole = checked(half, "cap:lay");
    assert_eq!(missing(&whole, "cap:lay"), []);
    assert_eq!(left(&whole), [(WALL.to_string(), 1)]);
}

#[test]
fn a_check_a_question_and_a_decision_read_by_their_status() {
    for (t, fields, wants) in [
        (
            record::VERIFICATION,
            &[][..],
            Some(Missing::Passing("it".into(), "planned".into())),
        ),
        (
            record::VERIFICATION,
            &[("status", "failing")],
            Some(Missing::Passing("it".into(), "failing".into())),
        ),
        (record::VERIFICATION, &[("status", "passing")], None),
        (
            record::QUESTION,
            &[("status", "open")],
            Some(Missing::Answered("it".into())),
        ),
        (record::QUESTION, &[("status", "answered")], None),
        (
            record::DECISION,
            &[("kind", "choice")],
            Some(Missing::Settled("it".into(), "proposed".into())),
        ),
        (
            record::DECISION,
            &[("kind", "choice"), ("status", "accepted")],
            None,
        ),
        // One that does not say what it is, is a ruling as well.
        (record::DECISION, &[("status", "accepted")], None),
        // Nothing is owed for one that was turned down or replaced, whatever it is.
        (record::DECISION, &[("status", "rejected")], None),
        (
            record::DECISION,
            &[("kind", "exploratory"), ("status", "superseded")],
            None,
        ),
    ] {
        let d = step(wall(), t, "it", fields);
        assert_eq!(
            missing(&d, "it"),
            wants.into_iter().collect::<Vec<_>>(),
            "{t} {fields:?}"
        );
    }
}

/// An idea is accepted before anything of it is built: it reads done by what it became for the same moment.
#[test]
fn an_accepted_idea_reads_done_by_what_it_became() {
    let kept = &[("kind", "exploratory"), ("status", "accepted")];
    let idea = step(wall(), record::DECISION, "dec:a-gate", kept);
    assert_eq!(
        missing(&idea, "dec:a-gate"),
        [Missing::Became("dec:a-gate".into())]
    );

    // What it became that is due elsewhere is not asked about, and does not stand for it either.
    let d = idea.with_record(
        record::CAPABILITY,
        "cap:latch",
        props! {"name" => "A latch"},
    );
    let d = linked(d, link::EVOLVES_INTO, "dec:a-gate", "cap:latch");
    assert_eq!(
        missing(&d, "dec:a-gate"),
        [Missing::Became("dec:a-gate".into())]
    );

    let d = step(d, record::CAPABILITY, "cap:gate", &[]);
    let d = built(
        linked(d, link::EVOLVES_INTO, "dec:a-gate", "cap:gate"),
        "cap:gate",
    );
    assert_eq!(
        missing(&d, "dec:a-gate"),
        [Missing::Checked("cap:gate".into())]
    );
    assert!(left(&d).is_empty());
    let d = checked(d, "cap:gate");
    assert_eq!(missing(&d, "dec:a-gate"), []);
    assert_eq!(left(&d), [(WALL.to_string(), 2)]);
}

/// A step is read for the open increments it is scheduled for, and for no other.
#[test]
fn a_step_is_read_for_open_increments_alone() {
    let d = epoch(
        epoch(wall(), "epoch:roof", "planned"),
        "epoch:old",
        "arrived",
    );
    let mut d = d.with_record(record::CAPABILITY, "cap:lay", props! {"name" => "Lay"});
    for to in [WALL, "epoch:old", "epoch:roof"] {
        d = linked(d, link::SCHEDULED_FOR, "cap:lay", to);
    }
    let of: Vec<String> = steps_read(&d, &["cap:lay".to_string()])
        .unwrap()
        .into_iter()
        .map(|s| s.epoch_id)
        .collect();
    assert_eq!(of, ["epoch:roof", WALL]);
}

/// A change is asked about each open step it touches, itself or through what delivers it, that it did not name.
#[test]
fn a_change_is_asked_about_the_open_steps_it_touches() {
    let kept = &[("kind", "exploratory"), ("status", "accepted")];
    let d = step(wall(), record::CAPABILITY, "cap:lay", &[]);
    let d = step(d, record::CAPABILITY, "cap:point", &[]);
    let d = step(d, record::CAPABILITY, "cap:gate", &[]);
    let d = step(d, record::DECISION, "dec:a-gate", kept);
    let d = linked(d, link::EVOLVES_INTO, "dec:a-gate", "cap:gate");
    let d = checked(
        built(built(built(d, "cap:lay"), "cap:point"), "cap:gate"),
        "cap:point",
    )
    .with_record(record::CHANGE_EVENT, "chg:a", props! {"name" => "A change"});
    let d = linked(d, link::CHANGED, "chg:a", "art:cap:lay");
    let d = linked(d, link::CHANGED, "chg:a", "cap:point");
    let d = linked(d, link::CHANGED, "chg:a", "cap:gate");
    let asked = |named: &[&str]| -> Vec<String> {
        let named = named.iter().map(ToString::to_string).collect();
        steps_not_named(&d, "chg:a", &named)
            .unwrap()
            .into_iter()
            .map(|s| s.item_id)
            .collect()
    };
    // The step that reads done is not asked about.
    assert_eq!(asked(&[]), ["cap:gate", "cap:lay"]);
    assert_eq!(asked(&["cap:lay"]), ["cap:gate"]);
    // Naming the idea named what it became.
    assert_eq!(asked(&["cap:lay", "dec:a-gate"]), Vec::<String>::new());
}

/// An increment with no step has not been carried out, and one whose every step is wanted no more has nothing done.
#[test]
fn an_increment_with_nothing_done_is_not_asked_about() {
    assert!(left(&wall()).is_empty());
    let d = step(
        wall(),
        record::DECISION,
        "dec:no",
        &[("status", "rejected")],
    );
    assert!(left(&d).is_empty());
}
