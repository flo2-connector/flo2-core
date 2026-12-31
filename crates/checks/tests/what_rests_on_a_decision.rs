//! What rests directly on a decision a write settles (detailed design 7, "What rests on a decision"), on stand-ins: a small
//! house, whose foundation carries what was decided and built after it.

use checks::reports::rests_on::{ASKED_FROM, RestsOn, settled};
use graph::stand_in::StandInReader;
use graph::{Change, props};
use schema::names::{link, record};

fn decision(d: StandInReader, id: &str, status: &str) -> StandInReader {
    d.with_record(
        record::DECISION,
        id,
        props! {"name" => id, "status" => status},
    )
}

/// The house while the decision on its foundation reads `status`: walls drawn and checked, a roof planned and not drawn, a
/// need the drawn walls meet, a drawing, and two decisions made on it, one of them withdrawn since.
fn house(status: &str) -> StandInReader {
    let mut d = decision(StandInReader::new(), "dec:slab", status);
    for (record_type, id) in [
        (record::COMPONENT, "cmp:walls"),
        (record::COMPONENT, "cmp:roof"),
        (record::CAPABILITY, "cap:carry"),
        (record::REQUIREMENT, "req:dry"),
        (record::ARTIFACT, "art:walls-drawing"),
        (record::ARTIFACT, "art:slab-drawing"),
    ] {
        d = d.with_record(record_type, id, props! {"name" => id});
    }
    for id in ["cmp:walls", "cmp:roof", "req:dry", "art:slab-drawing"] {
        d = d.with_link(link::GOVERNED_BY, id, "dec:slab", props! {});
    }
    d = d
        .with_link(link::REALIZES, "art:walls-drawing", "cmp:walls", props! {})
        .with_link(link::REALIZES, "art:walls-drawing", "cap:carry", props! {})
        .with_link(link::SATISFIES, "cap:carry", "req:dry", props! {})
        .with_record(
            record::VERIFICATION,
            "ver:walls",
            props! {"name" => "The walls stand", "status" => "passing"},
        )
        .with_link(link::VERIFIES, "ver:walls", "cmp:walls", props! {});
    d = decision(d, "dec:oak-frame", "accepted");
    d = decision(d, "dec:stone-porch", "accepted");
    d = decision(d, "dec:no-porch", "accepted");
    d.with_link(link::DEPENDS_ON, "dec:oak-frame", "dec:slab", props! {})
        .with_link(link::DEPENDS_ON, "dec:stone-porch", "dec:slab", props! {})
        .with_link(
            link::OBSOLETES,
            "dec:no-porch",
            "dec:stone-porch",
            props! {},
        )
}

fn status_changed(id: &str) -> Vec<Change> {
    vec![Change::RecordChanged {
        record_type: record::DECISION.into(),
        id: id.into(),
        properties: vec!["status".into()],
    }]
}

fn one(before: &StandInReader, after: &StandInReader, changes: &[Change]) -> RestsOn {
    let mut found = settled(before, after, changes).unwrap();
    assert_eq!(found.len(), 1, "{found:?}");
    found.remove(0)
}

#[test]
fn accepting_a_decision_counts_what_is_built_and_decided_on_it() {
    let changes = status_changed("dec:slab");
    let found = one(&house("proposed"), &house("accepted"), &changes);
    // The walls, the need they meet and the drawing. The roof is not built, and the porch was given up.
    assert_eq!((found.built, found.checked, found.decisions), (3, 1, 1));
    let first: Vec<&str> = found.first.iter().map(|r| r.node_id.as_str()).collect();
    assert_eq!(
        first,
        ["dec:oak-frame", "art:slab-drawing", "cmp:walls", "req:dry"]
    );
    assert!(!found.is_much());
    let more = |d: StandInReader| {
        decision(d, "dec:cellar", "proposed").with_link(
            link::GOVERNED_BY,
            "dec:cellar",
            "dec:slab",
            props! {},
        )
    };
    let found = one(&more(house("proposed")), &more(house("accepted")), &changes);
    assert_eq!(found.built + found.decisions, ASKED_FROM);
    assert!(found.is_much());
}

#[test]
fn a_write_that_settles_nothing_says_nothing() {
    let changes = status_changed("dec:slab");
    let none = |before: &StandInReader, after: &StandInReader, changes: &[Change]| {
        settled(before, after, changes).unwrap().is_empty()
    };
    // It read accepted before; it is put forward, not settled; nothing was changed; and nothing rests on this one.
    assert!(none(&house("accepted"), &house("accepted"), &changes));
    assert!(none(&house("accepted"), &house("proposed"), &changes));
    assert!(none(&house("proposed"), &house("accepted"), &[]));
    let with = |status| decision(house("accepted"), "dec:gate", status);
    let gate = status_changed("dec:gate");
    assert!(none(&with("proposed"), &with("accepted"), &gate));
}

/// What a person said of a finding is a decision too, and settles nothing.
#[test]
fn an_answer_to_a_finding_is_not_asked_about() {
    let said = |d: StandInReader| {
        decision(d, "decision:ack:0123456789abcdef", "accepted").with_link(
            link::GOVERNED_BY,
            "cmp:walls",
            "decision:ack:0123456789abcdef",
            props! {},
        )
    };
    let made = [Change::RecordCreated {
        record_type: record::DECISION.into(),
        id: "decision:ack:0123456789abcdef".into(),
    }];
    let after = said(house("accepted"));
    assert!(
        settled(&house("accepted"), &after, &made)
            .unwrap()
            .is_empty()
    );
    // Nor does it count as a decision made on another.
    let on = after.with_link(
        link::DEPENDS_ON,
        "decision:ack:0123456789abcdef",
        "dec:slab",
        props! {},
    );
    let found = one(&house("proposed"), &on, &status_changed("dec:slab"));
    assert_eq!(found.decisions, 1);
}

/// A decision that replaces an accepted one settles what becomes of that one's work, whether it is accepted later or the link
/// is drawn later; one that was replaced already is not told of again.
#[test]
fn what_rested_on_the_decision_it_replaces_is_counted_with_it() {
    let piles = |status: &str, replaces: bool| {
        let d = decision(house("accepted"), "dec:piles", status);
        match replaces {
            true => d.with_link(link::OBSOLETES, "dec:piles", "dec:slab", props! {}),
            false => d,
        }
    };
    let accepted = one(
        &piles("proposed", true),
        &piles("accepted", true),
        &status_changed("dec:piles"),
    );
    assert_eq!((accepted.built, accepted.decisions), (3, 1));
    assert_eq!(accepted.replaces, ["dec:slab"]);
    let drawn = [Change::LinkCreated {
        link_type: link::OBSOLETES.into(),
        from: "dec:piles".into(),
        to: "dec:slab".into(),
    }];
    let later = one(&piles("accepted", false), &piles("accepted", true), &drawn);
    assert_eq!(later, accepted);
    let again = settled(
        &piles("accepted", true),
        &piles("accepted", true),
        &status_changed("dec:piles"),
    );
    assert!(again.unwrap().is_empty());
}
