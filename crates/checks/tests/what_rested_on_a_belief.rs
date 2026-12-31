//! What rested on a belief that stopped being true (detailed design 7, "A belief that stops being true"), on stand-ins: a small
//! bakery that counts on the mill down the road.

use checks::Until;
use checks::reports::beliefs::{Ended, answered, ended_by_the_write, still_rested_on};
use graph::stand_in::StandInReader;
use graph::{Change, Properties, props};
use schema::names::{link, record};
use views::stand_in::StandInKept;

const MILL: &str = "fact:the-mill-grinds";

fn belief(more: Properties) -> Properties {
    let mut held = props! {"name" => "The mill keeps grinding", "fact_type" => "belief",
    "statement" => "The mill down the road grinds rye all year.", "source" => "The miller", "subject_id" => "proj:bakery"};
    held.extend(more);
    held
}

/// The bakery buys its flour each day because the mill grinds; a store room is left out for that, and an oven is no part of it.
fn bakery(held: Properties) -> StandInReader {
    StandInReader::new()
        .with_record(record::TEMPORAL_FACT, MILL, held)
        .with_record(
            record::DECISION,
            "dec:fresh",
            props! {"name" => "Flour is bought each day", "status" => "accepted"},
        )
        .with_link(link::DEPENDS_ON, "dec:fresh", MILL, props! {})
        .with_record(
            record::COMPONENT,
            "cmp:shelf",
            props! {"name" => "One small shelf"},
        )
        .with_link(link::GOVERNED_BY, "cmp:shelf", "dec:fresh", props! {})
        .with_record(
            record::REQUIREMENT,
            "req:rye",
            props! {"name" => "Rye bread every morning", "status" => "accepted"},
        )
        .with_link(link::DEPENDS_ON, "req:rye", MILL, props! {})
        .with_record(
            record::CAPABILITY,
            "cap:bake",
            props! {"name" => "Bake rye"},
        )
        .with_link(link::SATISFIES, "cap:bake", "req:rye", props! {})
        .with_record(record::COMPONENT, "cmp:oven", props! {"name" => "The oven"})
}

fn ended() -> Properties {
    belief(props! {"valid_to" => "2026-12-01"})
}

fn the_day_changed() -> [Change; 1] {
    [Change::RecordChanged {
        record_type: record::TEMPORAL_FACT.into(),
        id: MILL.into(),
        properties: vec!["valid_to".into()],
    }]
}

/// Each record named, with what it rests on the belief through.
fn named(of: &Ended) -> Vec<(&str, Option<&str>)> {
    of.first
        .iter()
        .map(|r| (r.node_id.as_str(), r.through.as_deref()))
        .collect()
}

fn still(d: &StandInReader) -> Vec<Ended> {
    let kept =
        StandInKept::over(d).with_withdrawn_by(kinds::common::definitions::withdrawn_definition());
    still_rested_on(d, &kept, Until::none()).unwrap()
}

#[test]
fn the_write_that_ends_it_names_everything_that_rested_on_it_and_nothing_else() {
    let (before, after) = (bakery(belief(props! {})), bakery(ended()));
    let found = ended_by_the_write(&before, &after, &the_day_changed()).unwrap();
    assert_eq!(found.len(), 1);
    let one = &found[0];
    assert_eq!(
        (one.belief.as_str(), one.since.as_deref()),
        (MILL, Some("2026-12-01"))
    );
    assert_eq!((one.rested_on_it, one.directly, one.or_more), (4, 2, false));
    assert_eq!(
        named(one),
        [
            ("dec:fresh", None),
            ("req:rye", None),
            ("cap:bake", Some("req:rye")),
            ("cmp:shelf", Some("dec:fresh")),
        ]
    );
}

/// It is said once, by the write that ended it, and only of a belief.
#[test]
fn a_write_that_ends_no_belief_says_nothing() {
    let after = bakery(ended());
    let again = ended_by_the_write(&after, &after, &the_day_changed()).unwrap();
    assert!(again.is_empty(), "it had ended already");
    let holds = bakery(belief(props! {}));
    let reworded = ended_by_the_write(&holds, &holds, &the_day_changed()).unwrap();
    assert!(reworded.is_empty(), "it is still true");
    let finding = |more: Properties| {
        let mut held = belief(more);
        held.insert("fact_type".into(), "finding".into());
        bakery(held)
    };
    let (before, after) = (
        finding(props! {}),
        finding(props! {"valid_to" => "2026-12-01"}),
    );
    let found = ended_by_the_write(&before, &after, &the_day_changed()).unwrap();
    assert!(found.is_empty(), "a finding that closes is no belief");
    assert!(still(&after).is_empty());
    let on_nothing = StandInReader::new().with_record(record::TEMPORAL_FACT, MILL, ended());
    let made = [Change::RecordCreated {
        record_type: record::TEMPORAL_FACT.into(),
        id: MILL.into(),
    }];
    let found = ended_by_the_write(&StandInReader::new(), &on_nothing, &made).unwrap();
    assert!(found.is_empty(), "nothing rested on it");
}

/// It ends as well when something invalidates it, or when an accepted decision takes its place.
#[test]
fn a_belief_ends_whichever_way_it_is_said() {
    let before = bakery(belief(props! {}));
    let closed = bakery(belief(props! {}))
        .with_record(
            record::CHANGE_EVENT,
            "chg:closed",
            props! {"name" => "The mill closed"},
        )
        .with_link(link::INVALIDATES, "chg:closed", MILL, props! {});
    let drawn = |link_type: &str, from: &str| {
        [Change::LinkCreated {
            link_type: link_type.into(),
            from: from.into(),
            to: MILL.into(),
        }]
    };
    let found =
        ended_by_the_write(&before, &closed, &drawn(link::INVALIDATES, "chg:closed")).unwrap();
    assert_eq!((found[0].rested_on_it, &found[0].since), (4, &None));
    let replaced = bakery(belief(props! {}))
        .with_record(
            record::DECISION,
            "dec:own-mill",
            props! {"name" => "We grind it ourselves", "status" => "accepted"},
        )
        .with_link(link::OBSOLETES, "dec:own-mill", MILL, props! {});
    let found =
        ended_by_the_write(&before, &replaced, &drawn(link::OBSOLETES, "dec:own-mill")).unwrap();
    assert_eq!(found[0].rested_on_it, 4);
    let settled = [Change::RecordChanged {
        record_type: record::DECISION.into(),
        id: "dec:own-mill".into(),
        properties: vec!["status".into()],
    }];
    let found = ended_by_the_write(&before, &replaced, &settled).unwrap();
    assert_eq!(found[0].rested_on_it, 4, "the decision was settled later");
}

/// What still rests on it is named until a person said that it stands without it, or it was replaced.
#[test]
fn what_still_rests_on_it_is_named_until_it_is_answered() {
    assert!(still(&bakery(belief(props! {}))).is_empty());
    let found = still(&bakery(ended()));
    assert_eq!(found.len(), 1);
    assert_eq!(
        named(&found[0]),
        [("dec:fresh", None), ("req:rye", None)],
        "those that rest on it directly: the rest goes with them"
    );
    let under = found[0].first[0].answer_under.clone().unwrap();
    let both = ["dec:fresh".to_string(), MILL.to_string()];
    assert_eq!(answered(&under, &both), Some(("dec:fresh", MILL)));
    assert_eq!(answered(&under, &both[..1]), None);

    let said = bakery(ended()).with_record(
        record::DECISION,
        &under.replace("gap:", "decision:ack:"),
        props! {"name" => "Answered", "status" => "accepted", "rationale" => "Another mill delivers."},
    );
    assert_eq!(named(&still(&said)[0]), [("req:rye", None)]);
    let dropped = said.with_record(
        record::REQUIREMENT,
        "req:rye",
        props! {"name" => "Rye bread every morning", "status" => "dropped"},
    );
    assert!(still(&dropped).is_empty());
}

/// A circle ends, and past what is looked at the count says that there may be more.
#[test]
fn a_circle_and_a_crowd_are_counted_and_end() {
    let circle =
        |held| bakery(held).with_link(link::DEPENDS_ON, "dec:fresh", "cmp:shelf", props! {});
    let found = ended_by_the_write(
        &circle(belief(props! {})),
        &circle(ended()),
        &the_day_changed(),
    )
    .unwrap();
    assert_eq!(found[0].rested_on_it, 4);

    let crowd = |held| {
        let mut d = bakery(held);
        for n in 0..600 {
            let id = format!("cmp:{n:03}");
            d = d
                .with_record(record::COMPONENT, &id, props! {"name" => "A tin"})
                .with_link(link::DEPENDS_ON, &id, "cmp:shelf", props! {})
                .with_record(
                    record::COMPONENT,
                    &format!("{id}-lid"),
                    props! {"name" => "A lid"},
                )
                .with_link(link::DEPENDS_ON, &format!("{id}-lid"), &id, props! {});
        }
        d
    };
    let found = ended_by_the_write(
        &crowd(belief(props! {})),
        &crowd(ended()),
        &the_day_changed(),
    )
    .unwrap();
    assert!(found[0].or_more && found[0].rested_on_it >= 500);
    assert_eq!(found[0].first.len(), 25);
}

/// A part of the answer would read as the whole.
#[test]
fn a_reading_that_is_stopped_gives_nothing() {
    let d = bakery(ended());
    let kept =
        StandInKept::over(&d).with_withdrawn_by(kinds::common::definitions::withdrawn_definition());
    let past = Until(Some(std::time::Instant::now()));
    assert_eq!(
        still_rested_on(&d, &kept, past),
        Err(checks::ChecksError::Stopped)
    );
}
