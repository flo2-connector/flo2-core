//! A finding that says the cause of a defect was not looked for is owed one, until its steps are walked (detailed design 6,
//! "Whether the cause of a defect was looked for"), on stand-ins.

use checks::Until;
use checks::reports::causes_not_looked_for::{Owed, causes_not_looked_for};
use graph::props;
use graph::stand_in::StandInReader;
use schema::names::{link, record};
use views::stand_in::StandInKept;

const NOT_YET: &str = r#"{"looked_for":false}"#;
const WALKED: &str = r#"{"looked_for":true,"candidates":[]}"#;

fn owed(d: &StandInReader) -> Vec<Owed> {
    let kept =
        StandInKept::over(d).with_withdrawn_by(kinds::common::definitions::withdrawn_definition());
    causes_not_looked_for(d, &kept, Until::none()).unwrap()
}

fn design() -> StandInReader {
    let mut d = StandInReader::new()
        .with_record(record::COMPONENT, "cmp:pump", props! {"name" => "The pump"})
        .with_record(
            record::COMPONENT,
            "cmp:gone",
            props! {"name" => "The old pump"},
        )
        .with_record(
            record::DECISION,
            "dec:no-old-pump",
            props! {"name" => "No old pump", "status" => "accepted"},
        )
        .with_link(link::OBSOLETES, "dec:no-old-pump", "cmp:gone", props! {});
    for (id, subject, answer, ended) in [
        ("fact:b-owed", "cmp:pump", Some(NOT_YET), false),
        ("fact:a-owed", "cmp:pump", Some(NOT_YET), false),
        ("fact:walked", "cmp:pump", Some(WALKED), false),
        ("fact:never-asked", "cmp:pump", None, false),
        ("fact:unreadable", "cmp:pump", Some("no"), false),
        ("fact:ended", "cmp:pump", Some(NOT_YET), true),
        ("fact:of-what-is-gone", "cmp:gone", Some(NOT_YET), false),
    ] {
        let mut held = props! {"name" => id, "subject_id" => subject, "fact_type" => "defect"};
        if let Some(answer) = answer {
            held.extend(props! {"root_cause" => answer});
        }
        if ended {
            held.extend(props! {"valid_to" => "2026-12-28"});
        }
        d = d.with_record(record::TEMPORAL_FACT, id, held);
    }
    d
}

#[test]
fn only_one_that_says_so_and_still_stands_is_owed() {
    let of = |id: &str| Owed {
        finding_id: id.into(),
        name: Some(id.into()),
        subject_id: "cmp:pump".into(),
    };
    assert_eq!(owed(&design()), vec![of("fact:a-owed"), of("fact:b-owed")]);
}

/// A change that answers the finding says what was done and not why it broke.
#[test]
fn one_a_change_answered_is_owed_still() {
    let d = design()
        .with_record(
            record::CHANGE_EVENT,
            "chg:patch",
            props! {"name" => "A patch"},
        )
        .with_link(link::INVALIDATES, "chg:patch", "fact:a-owed", props! {});
    assert_eq!(owed(&d).len(), 2);
}
