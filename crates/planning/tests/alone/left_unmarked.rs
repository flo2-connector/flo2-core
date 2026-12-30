//! A session going on from an increment that is finished and not marked, on the stand-in: a garden's groundwork, then its
//! floor. The same through the program's own tools is in `crates/host/tests/an_increment_is_marked_first.rs`.

use graph::stand_in::StandInReader;
use graph::{ReadKind, props};
use planning::leaving::{Unmarked, left_unmarked};
use schema::names::{link, record};

use crate::stand_in::*;

const GROUND: &str = "epoch:a-ground";
const FLOOR: &str = "epoch:b-floor";

/// The ground's one step as `reads` says it, and the floor's still open.
fn garden(reads: &str) -> StandInReader {
    let d = increment(StandInReader::new(), GROUND, 1);
    let d = increment(d, FLOOR, 2);
    let d = step(d, "req:drains", reads, GROUND);
    step(d, "req:laid", "", FLOOR)
}

/// A question about the ground, put to `who`.
fn asked(d: StandInReader, status: &str, who: &str) -> StandInReader {
    let p = props! {"question" => "Is it dry?", "status" => status, "asked_of" => who};
    let d = put(d, record::QUESTION, "q:dry", p);
    d.with_link(link::ASKS_ABOUT, "q:dry", GROUND, props! {})
}

fn left(d: &StandInReader, from: &str, to: &str) -> Option<Unmarked> {
    left_unmarked::<Told>(d, from, to).unwrap()
}

#[test]
fn a_finished_increment_is_left_only_once_it_is_marked() {
    let d = garden("delivered");
    let found = left(&d, GROUND, FLOOR).expect("it is finished and says so nowhere");
    assert_eq!(
        (found.increment.epoch_id.as_str(), found.steps_done),
        (GROUND, 1)
    );

    assert_eq!(left(&d, GROUND, GROUND), None, "it is not left");
    assert_eq!(left(&d, FLOOR, GROUND), None, "a step is open");
    assert_eq!(
        left(&d, GROUND, "epoch:none"),
        None,
        "nothing is gone on to"
    );
    assert_eq!(left(&d, "epoch:none", FLOOR), None);
    assert_eq!(left(&garden(""), GROUND, FLOOR), None);
}

#[test]
fn a_question_put_to_a_person_and_not_answered_marks_it_as_waiting() {
    let person = |d| {
        put(
            d,
            record::CONTRIBUTOR,
            "who:owner",
            props! {"name" => "O", "kind" => "person"},
        )
    };
    let agent = |d| {
        let p = props! {"name" => "A", "kind" => "automated_agent"};
        put(d, record::CONTRIBUTOR, "who:agent", p)
    };
    let d = || agent(person(garden("delivered")));
    assert_eq!(left(&asked(d(), "asked", "who:owner"), GROUND, FLOOR), None);
    assert!(left(&asked(d(), "answered", "who:owner"), GROUND, FLOOR).is_some());
    assert!(left(&asked(d(), "asked", "who:agent"), GROUND, FLOOR).is_some());
}

#[test]
fn a_design_that_cannot_be_read_is_a_failure() {
    let gone = garden("delivered").failing(ReadKind::RecordsByProperty, None, "the disk is gone");
    assert!(left_unmarked::<Told>(&gone, GROUND, FLOOR).is_err());
}
