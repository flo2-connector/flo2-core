//! A number a decision states is named until a record joined to the decision gives it, or a person said that it needs no
//! origin (detailed design 7, "A decision's number with no origin"), on stand-ins: a small bridge, and what was decided of it.

use checks::Until;
use checks::reports::numbers_with_no_origin::{answered, of_the_design, of_the_write};
use graph::stand_in::StandInReader;
use graph::{Change, Properties, props};
use schema::names::{link, record};
use views::stand_in::StandInKept;

/// A decision about the deck, with the numbers it states.
fn decided(status: &str, kind: &str) -> Properties {
    props! {"name" => "A deck of oak", "status" => status, "kind" => kind,
        "decision" => "The deck spans 12 feet on boards of 38 mm, laid on 2026-05-04.",
        "rationale" => "It carries 3.6 times itself, about 20% more than asked, in 3 parts; the span is 12 ft."}
}

fn bridge() -> StandInReader {
    StandInReader::new().with_record(
        record::DECISION,
        "dec:deck",
        decided("accepted", "architecture"),
    )
}

/// The decisions named, each with its numbers.
fn named(d: &StandInReader) -> Vec<(String, Vec<String>)> {
    let kept =
        StandInKept::over(d).with_withdrawn_by(kinds::common::definitions::withdrawn_definition());
    let found = of_the_design(d, &kept, Until::none()).unwrap().into_iter();
    found
        .map(|one| {
            let numbers = one.numbers.into_iter().map(|n| n.number).collect();
            (one.decision, numbers)
        })
        .collect()
}

fn numbers(d: &StandInReader) -> Vec<String> {
    let mut named = named(d);
    assert!(named.len() < 2, "{named:?}");
    named.pop().map(|(_, numbers)| numbers).unwrap_or_default()
}

#[test]
fn each_quantity_is_named_once_and_a_date_a_share_and_a_count_are_not() {
    assert_eq!(numbers(&bridge()), ["12 ft", "38 mm"]);
}

/// Whatever holds the number gives it: a quantity, a kept calculation, what somebody measured.
#[test]
fn a_record_joined_to_the_decision_that_gives_the_number_is_its_origin() {
    let span = bridge()
        .with_record(
            record::CONSTRAINT,
            "con:span",
            props! {"name" => "The span", "limit" => 12.0, "unit" => "ft"},
        )
        .with_link(link::DEPENDS_ON, "dec:deck", "con:span", props! {});
    assert_eq!(numbers(&span), ["38 mm"]);
    let both = span
        .with_record(
            record::TEMPORAL_FACT,
            "fact:boards",
            props! {"name" => "The boards", "statement" => "Measured at the yard: 38.2 mm thick."},
        )
        .with_link(link::DEPENDS_ON, "dec:deck", "fact:boards", props! {});
    assert!(numbers(&both).is_empty());
    // The same number in another unit is not the one the decision states, and a record nobody joined to it gives nothing.
    let apart = bridge()
        .with_record(
            record::CONSTRAINT,
            "con:gap",
            props! {"name" => "A gap", "limit" => 12.0, "unit" => "mm"},
        )
        .with_link(link::DEPENDS_ON, "dec:deck", "con:gap", props! {})
        .with_record(
            record::CONSTRAINT,
            "con:board",
            props! {"name" => "A board", "limit" => 38.0, "unit" => "mm"},
        );
    assert_eq!(numbers(&apart), ["12 ft", "38 mm"]);
    let worked_out = bridge()
        .with_record(
            record::ARTIFACT,
            "art:calculation:dec:deck:span",
            props! {"name" => "span", "description" => "{\"result\":{\"value\":\"12 ft\"}}"},
        )
        .with_link(
            link::DOCUMENTS,
            "art:calculation:dec:deck:span",
            "dec:deck",
            props! {},
        );
    assert_eq!(numbers(&worked_out), ["38 mm"]);
}

/// Another decision that says the same number is no origin: its number would need one too.
#[test]
fn another_decision_is_no_origin() {
    let d = bridge()
        .with_record(
            record::DECISION,
            "dec:river",
            props! {"name" => "The river is 12 ft wide here", "status" => "superseded"},
        )
        .with_link(link::DEPENDS_ON, "dec:deck", "dec:river", props! {});
    assert_eq!(numbers(&d), ["12 ft", "38 mm"]);
}

#[test]
fn only_what_decides_something_is_asked() {
    let with = |status: &str, kind: &str| {
        StandInReader::new().with_record(record::DECISION, "dec:deck", decided(status, kind))
    };
    assert_eq!(numbers(&with("proposed", "architecture")).len(), 2);
    assert!(numbers(&with("proposed", "exploratory")).is_empty());
    assert!(numbers(&with("superseded", "architecture")).is_empty());
    let withdrawn = bridge()
        .with_record(
            record::DECISION,
            "dec:steel",
            props! {"name" => "Steel after all", "status" => "accepted"},
        )
        .with_link(link::OBSOLETES, "dec:steel", "dec:deck", props! {});
    assert!(numbers(&withdrawn).is_empty());
}

/// A person's answer is about one number: the other is still named, and so is the first once it is another number.
#[test]
fn a_persons_answer_is_kept_for_its_one_number() {
    let kept = |d: &StandInReader| {
        let kept = StandInKept::over(d)
            .with_withdrawn_by(kinds::common::definitions::withdrawn_definition());
        of_the_design(d, &kept, Until::none()).unwrap()
    };
    let asked = kept(&bridge()).remove(0);
    let under = &asked.numbers[0].answer_under;
    let named = ["cmp:pier".to_string(), "dec:deck".to_string()];
    assert_eq!(
        answered(&bridge(), under, &named).unwrap(),
        Some(("dec:deck".into(), "12 ft".into()))
    );
    assert_eq!(answered(&bridge(), "gap:other", &named).unwrap(), None);
    let said = |d: StandInReader| {
        d.with_record(
            record::DECISION,
            &format!("decision:ack:{}", under.strip_prefix("gap:").unwrap()),
            props! {"name" => "Said", "status" => "accepted", "rationale" => "The owner paced it: 12 ft."},
        )
    };
    assert_eq!(numbers(&said(bridge())), ["38 mm"]);
    let longer = StandInReader::new().with_record(
        record::DECISION,
        "dec:deck",
        props! {"name" => "A deck of oak", "status" => "accepted", "decision" => "It spans 14 ft."},
    );
    assert_eq!(numbers(&said(longer)), ["14 ft"]);
}

/// A write names the decisions it touched and no other: the one it changed, and the one a link of it was drawn to or taken
/// from.
#[test]
fn a_write_names_the_decisions_it_touched() {
    let d = bridge().with_record(
        record::DECISION,
        "dec:rail",
        props! {"name" => "A rail 1.1 m high", "status" => "accepted"},
    );
    let of = |changes: &[Change]| {
        let found = of_the_write(&d, changes).unwrap().into_iter();
        found.map(|one| one.decision).collect::<Vec<_>>()
    };
    let changed = |record_type: &str, id: &str| Change::RecordChanged {
        record_type: record_type.into(),
        id: id.into(),
        properties: vec!["status".into()],
    };
    assert!(of(&[]).is_empty());
    assert_eq!(of(&[changed(record::DECISION, "dec:rail")]), ["dec:rail"]);
    assert!(of(&[changed(record::COMPONENT, "cmp:pier")]).is_empty());
    let link = Change::LinkDeleted {
        link_type: link::DEPENDS_ON.into(),
        from: "dec:deck".into(),
        to: "con:span".into(),
    };
    assert_eq!(of(&[link]), ["dec:deck"]);
}
