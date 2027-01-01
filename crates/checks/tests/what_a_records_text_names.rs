//! What a record's own text names by exact id, and no link joins to it (detailed design 7, "What a record's text names"), on
//! stand-ins: a small pump, a leak found in it, and the change that will mend it.

use checks::reports::named_in_text::{
    Named, Names, of_the_design, of_the_record, of_the_write, that_name,
};
use checks::{ChecksError, Until};
use graph::stand_in::StandInReader;
use graph::{Change, Reader, props};
use schema::names::{link, record};

const LEAK: &str = "fact:the-seal-leaks-2026-05-04";
const MEND: &str = "chg:a-wider-seal";

/// The properties that hold each type's text, as the schema says them.
fn with_text() -> StandInReader {
    StandInReader::new()
        .with_fulltext(record::CHANGE_EVENT, &["name", "summary", "rationale"])
        .with_fulltext(record::TEMPORAL_FACT, &["name", "statement"])
        .with_fulltext(record::DECISION, &["name", "decision", "rationale"])
}

fn pump() -> StandInReader {
    with_text()
        .with_record(record::COMPONENT, "cmp:seal", props! {"name" => "Seal"})
        .with_record(
            record::TEMPORAL_FACT,
            LEAK,
            props! {"name" => "The seal leaks", "statement" => "Two drops an hour at the seal."},
        )
        .with_record(
            record::CHANGE_EVENT,
            MEND,
            props! {"name" => "A wider seal", "change_type" => "defect_fix",
            "summary" => "When merged it answers fact:the-seal-leaks-2026-05-04. Not chg:a-wider-seal itself, \
                          nor req:nobody-wrote-this, and fact:the-seal-leaks-2026-05-04 once more."},
        )
}

fn leak() -> Named {
    Named {
        node_id: LEAK.into(),
        node_type: record::TEMPORAL_FACT.into(),
        name: "The seal leaks".into(),
    }
}

fn mend() -> Names {
    Names {
        node_id: MEND.into(),
        node_type: record::CHANGE_EVENT.into(),
        names: vec![leak()],
    }
}

/// Only a record that is there is named, once, and never the record itself.
#[test]
fn a_record_that_names_another_by_its_id_is_found_from_both_ends() {
    let d = pump();
    assert_eq!(of_the_design(&d, Until::none()).unwrap(), [mend()]);
    let change = d.record(record::CHANGE_EVENT, MEND).unwrap().unwrap();
    assert_eq!(of_the_record(&d, &change).unwrap(), Some(mend()));
    let found = d.record(record::TEMPORAL_FACT, LEAK).unwrap().unwrap();
    assert_eq!(of_the_record(&d, &found).unwrap(), None);
    // What an index found for the id is read: one that only shares its words names nothing.
    let candidates = [
        (record::CHANGE_EVENT.to_string(), MEND.to_string()),
        (record::COMPONENT.to_string(), "cmp:seal".to_string()),
        (record::TEMPORAL_FACT.to_string(), LEAK.to_string()),
        (record::DECISION.to_string(), "dec:gone".to_string()),
    ];
    let by: Vec<String> = that_name(&d, LEAK, &candidates)
        .unwrap()
        .into_iter()
        .map(|n| n.node_id)
        .collect();
    assert_eq!(by, [MEND]);
}

/// Whatever the link's type and whichever way it runs, whoever drew it said what the relation is.
#[test]
fn a_link_between_the_two_ends_it() {
    for (from, to) in [(MEND, LEAK), (LEAK, MEND)] {
        let d = pump().with_link(link::MITIGATES, from, to, props! {});
        assert_eq!(of_the_design(&d, Until::none()).unwrap(), []);
        let candidates = [(record::CHANGE_EVENT.to_string(), MEND.to_string())];
        assert_eq!(that_name(&d, LEAK, &candidates).unwrap(), []);
    }
}

/// A write is asked of what it wrote: a new record, or one whose text changed, and no other.
#[test]
fn a_write_is_told_of_the_text_it_wrote() {
    let d = pump();
    let changed = |property: &str| Change::RecordChanged {
        record_type: record::CHANGE_EVENT.into(),
        id: MEND.into(),
        properties: vec![property.into()],
    };
    let made = Change::RecordCreated {
        record_type: record::CHANGE_EVENT.into(),
        id: MEND.into(),
    };
    assert_eq!(of_the_write(&d, &[made]).unwrap(), [mend()]);
    assert_eq!(of_the_write(&d, &[changed("summary")]).unwrap(), [mend()]);
    assert_eq!(of_the_write(&d, &[changed("commits")]).unwrap(), []);
    let joined = Change::LinkCreated {
        link_type: link::CHANGED.into(),
        from: MEND.into(),
        to: "cmp:seal".into(),
    };
    assert_eq!(of_the_write(&d, &[joined]).unwrap(), []);
}

/// A snapshot repeats the words of the record it keeps, and an acknowledgement names what it was given: neither speaks.
#[test]
fn a_kept_copy_and_an_acknowledgement_name_nothing() {
    let says = props! {"name" => "About fact:the-seal-leaks-2026-05-04",
    "decision" => "fact:the-seal-leaks-2026-05-04 is known.", "status" => "accepted"};
    let d = with_text()
        .with_record(
            record::TEMPORAL_FACT,
            LEAK,
            props! {"name" => "The seal leaks"},
        )
        .with_record(record::DECISION, "decision:ack:gap:1", says.clone());
    assert_eq!(of_the_design(&d, Until::none()).unwrap(), []);
    // A decision of the same words that is none of these does.
    let d = d.with_record(record::DECISION, "dec:known", says);
    assert_eq!(of_the_design(&d, Until::none()).unwrap().len(), 1);
}

#[test]
fn a_reading_stopped_gives_no_part_of_the_answer() {
    let past = Until(Some(std::time::Instant::now()));
    assert!(matches!(
        of_the_design(&pump(), past),
        Err(ChecksError::Stopped)
    ));
}
