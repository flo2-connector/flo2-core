//! What a record's own text names by exact id, and no link joins to it (detailed design 7, "What a record's text names"), on
//! stand-ins: a small pump, a leak found in it, and the change that will mend it.

use checks::reports::named_in_text::{
    Named, Names, of_the_design, of_the_record, of_the_write, that_name,
    that_name_the_design_pinned, written_as_ids,
};
use checks::reports::pull_requests::{Repositories, asked};
use checks::{ChecksError, Until, is_an_acknowledgement};
use graph::stand_in::StandInReader;
use graph::{Change, Reader, props};
use kinds::common::pin::Pin;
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
        design: None,
        pull_requests: vec![],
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

const MOTOR: &str = "dep:motor";

/// The pump's design, which pins the motor's: a change here names two pull requests of the motor's repository.
fn pump_with_a_motor() -> StandInReader {
    with_text()
        .with_fulltext(record::RESOURCE, &["name", "description"])
        .with_record(
            record::RESOURCE,
            MOTOR,
            props! {"name" => "The motor's design", "resource_type" => "design-dependency",
            "provider" => "https://github.com/works/motor", "dependency_graph_id" => "a-motor",
            "description" => "Taken as works/motor#1 left it."},
        )
        .with_record(
            record::CHANGE_EVENT,
            MEND,
            props! {"name" => "A wider seal", "change_type" => "defect_fix",
            "summary" => "After motor#12 and works/motor#9; see https://github.com/works/motor/pull/12. Not pipe#3."},
        )
}

/// A pull request is of a repository, and the pin of the design that is of it is what the record is shown with.
#[test]
fn a_pull_request_names_the_design_pinned_for_its_repository() {
    let d = pump_with_a_motor();
    let requests = vec!["works/motor#12".to_string(), "works/motor#9".to_string()];
    let motor = Named {
        node_id: MOTOR.into(),
        node_type: record::RESOURCE.into(),
        name: "The motor's design".into(),
        design: Some("a-motor".into()),
        pull_requests: requests.clone(),
    };
    // The pin names a pull request of its own design, which is no news.
    let found = of_the_design(&d, Until::none()).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].names, [motor]);
    let by = that_name_the_design_pinned(&d, MOTOR, Until::none()).unwrap();
    assert_eq!(by.len(), 1);
    assert_eq!((by[0].node_id.as_str(), &by[0].design), (MEND, &None));
    assert_eq!(by[0].pull_requests, requests);
}

/// What a review found names its pull request as the source, which no search reads: it is read all the same, and a write
/// that says it is told.
#[test]
fn a_pull_request_given_as_the_source_of_a_finding_is_read() {
    let d = pump_with_a_motor().with_record(
        record::TEMPORAL_FACT,
        LEAK,
        props! {"name" => "The seal leaks", "source" => "A review of works/motor#12"},
    );
    let wrote = |property: &str| {
        let change = Change::RecordChanged {
            record_type: record::TEMPORAL_FACT.into(),
            id: LEAK.into(),
            properties: vec![property.into()],
        };
        of_the_write(&d, &[change]).unwrap()
    };
    let said = wrote("source");
    assert_eq!(said.len(), 1);
    assert_eq!(said[0].names[0].pull_requests, ["works/motor#12"]);
    assert_eq!(wrote("valid_from"), []);
}

/// A link to the pin, or to any record of the design it names, says how the two hang together.
#[test]
fn a_link_to_the_design_or_to_a_record_of_it_ends_it() {
    for (to, ends) in [
        (MOTOR, true),
        ("xref:a-motor:chg:more-torque", true),
        ("xref:a-motor-2:chg:more-torque", false),
        ("xref:a-lamp:chg:brighter", false),
    ] {
        let d = pump_with_a_motor();
        let d = if to == MOTOR {
            d
        } else {
            d.with_record(record::RESOURCE, to, props! {"name" => "Another's record"})
        };
        let d = d.with_link(link::DEPENDS_ON, MEND, to, props! {});
        let named = usize::from(!ends);
        assert_eq!(
            of_the_design(&d, Until::none()).unwrap().len(),
            named,
            "{to}"
        );
        assert_eq!(
            that_name_the_design_pinned(&d, MOTOR, Until::none())
                .unwrap()
                .len(),
            named,
            "{to}"
        );
    }
}

#[test]
fn a_reading_stopped_gives_no_part_of_the_answer() {
    let past = Until(Some(std::time::Instant::now()));
    assert!(matches!(
        of_the_design(&pump(), past),
        Err(ChecksError::Stopped)
    ));
}

/// What a text names is kept apart from whose it is: a reader who does not know the repositories hands it to one who does.
#[test]
fn a_pull_request_a_text_names_is_matched_where_the_repositories_are_known() {
    let pin = |of: &str| Pin {
        id: format!("dep:{of}"),
        source: format!("https://example.org/valley/{of}"),
        graph_id: Some(of.into()),
        ..Pin::default()
    };
    let named =
        asked("After valley/farm#7 and dam#12, as bridge#3 was; not #4, and nothing twice.");
    let all = Repositories::of(&[pin("dam"), pin("farm")]);
    let whose: Vec<_> = named.iter().map(|one| all.design_of(one)).collect();
    assert_eq!(
        whose,
        [
            Some(("farm", "valley/farm#7".to_string())),
            Some(("dam", "valley/dam#12".to_string())),
            None
        ]
    );
    let twice = Repositories::of(&[
        pin("dam"),
        Pin {
            graph_id: Some("another".into()),
            id: "dep:another".into(),
            ..pin("dam")
        },
    ]);
    assert_eq!(twice.design_of(&named[1]), None, "either could be meant");
    assert_eq!(asked("none at all"), []);
}

/// What is written as an id is told from the rest of a sentence, and an accepted finding's id from another decision's.
#[test]
fn an_id_is_told_by_how_it_is_written() {
    assert_eq!(
        written_as_ids("see req:a, and (dec:b)."),
        ["req:a", "dec:b"]
    );
    assert!(is_an_acknowledgement("decision:ack:0a1b"));
    assert!(!is_an_acknowledgement("decision:the-gate-is-oak"));
}
