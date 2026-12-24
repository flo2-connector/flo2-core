//! A function a write left built with no requirement behind it, on stand-ins: the reading behind the member
//! `built_with_no_requirement` of a write's `increment` (interface 6, section 3; interface 10, section 11; detailed
//! design 7, "A function built with no requirement behind it").
//!
//! One design holds a function for each line of the reading's table. It is read two ways here, as the tools read
//! it: by the gap check `unmotivated_capabilities` in a run, of every function, and by the reading after a write,
//! of the functions a list of changes names. The two are made with one function, and one test holds them together:
//! handed an entry for every function, the reading answers exactly the built functions among the run's open
//! findings. The stand-in counts each ask, so what the reading costs after a write is held ask by ask.

use checks::reports::functions::{BuiltFunction, built_with_no_requirement};
use checks::{Check, FindingName, Until, run_checks, set_acknowledged_apart};
use graph::stand_in::StandInReader;
use graph::{Change, Properties, ReadKind, Reader, props};
use schema::names::{link, record};
use views::stand_in::StandInKept;

/// The marker the adopt skill records for a part whose intent is recovered later.
const DEFERRAL: &str = "deferred_derivation";

/// What withdraws a record, as `kinds` hands it to `views` when a design is put together.
fn withdrawn_by() -> views::Withdrawn {
    kinds::common::definitions::view_definitions().withdrawn
}

/// This design with one more function, at this status when one is given, named after its id.
fn function(design: StandInReader, id: &str, status: Option<&str>) -> StandInReader {
    let properties = match status {
        Some(status) => props! {"name" => format!("The function {id}"), "status" => status},
        None => props! {"name" => format!("The function {id}")},
    };
    design.with_record(record::CAPABILITY, id, properties)
}

fn requirement(design: StandInReader, id: &str) -> StandInReader {
    design.with_record(
        record::REQUIREMENT,
        id,
        props! {"name" => format!("The requirement {id}"), "status" => "accepted"},
    )
}

fn decision(design: StandInReader, id: &str, status: &str) -> StandInReader {
    design.with_record(
        record::DECISION,
        id,
        props! {"name" => format!("The decision {id}"), "status" => status},
    )
}

fn linked(design: StandInReader, link_type: &str, from: &str, to: &str) -> StandInReader {
    design.with_link(link_type, from, to, Properties::new())
}

/// This design with one more marker of this kind about `subject`, closed on a date when one is given, and the
/// paired link the store draws from the subject to the marker.
fn marker(
    design: StandInReader,
    id: &str,
    fact_type: &str,
    subject: &str,
    valid_to: Option<&str>,
) -> StandInReader {
    let properties = match valid_to {
        Some(date) => {
            props! {"fact_type" => fact_type, "subject_id" => subject, "valid_to" => date}
        }
        None => props! {"fact_type" => fact_type, "subject_id" => subject},
    };
    let design = design.with_record(record::TEMPORAL_FACT, id, properties);
    linked(design, link::HAS_TEMPORAL_FACT, subject, id)
}

/// The built functions the design says nothing to leave alone, in order of id: what the reading answers when it
/// is handed every function.
const ANSWERED: [&str; 10] = [
    "cap:ack-deleted",
    "cap:ack-taken-back",
    "cap:built",
    "cap:checked",
    "cap:deferral-closed",
    "cap:deferral-invalidated",
    "cap:not-withdrawn",
    "cap:other-fact",
    "cap:padded ",
    "cap:replaced",
];

/// Every function of the design.
const FUNCTIONS: [(&str, Option<&str>); 18] = [
    ("cap:ack-deleted", Some("realized")),
    ("cap:ack-taken-back", Some("realized")),
    ("cap:acknowledged", Some("realized")),
    ("cap:behind", Some("realized")),
    ("cap:behind-two", Some("verified")),
    ("cap:built", Some("realized")),
    ("cap:checked", Some("verified")),
    ("cap:deferral-closed", Some("realized")),
    ("cap:deferral-invalidated", Some("realized")),
    ("cap:deferred", Some("realized")),
    ("cap:new", Some("planned")),
    ("cap:not-withdrawn", Some("realized")),
    ("cap:other-fact", Some("realized")),
    ("cap:padded ", Some("realized")),
    ("cap:replaced", Some("realized")),
    ("cap:under-way", Some("in_progress")),
    ("cap:unstated", None),
    ("cap:withdrawn", Some("verified")),
];

/// The design with a function for each line of the table, before any finding is acknowledged.
fn unacknowledged() -> StandInReader {
    let mut d = StandInReader::new();
    for (id, status) in FUNCTIONS {
        d = function(d, id, status);
    }
    // Two requirements, so the gap check is not silent, and a part that is no function.
    d = requirement(d, "req:need");
    d = requirement(d, "req:other");
    d = d.with_record(record::COMPONENT, "cmp:part", props! {"name" => "A part"});
    // A requirement behind a function, and two behind another.
    d = linked(d, link::SATISFIES, "cap:behind", "req:need");
    d = linked(d, link::SATISFIES, "cap:behind-two", "req:need");
    d = linked(d, link::SATISFIES, "cap:behind-two", "req:other");
    // Withdrawn by an accepted decision; named by one that is only proposed, which withdraws nothing; and replaced
    // by another function, which withdraws nothing either.
    d = decision(d, "dec:drops", "accepted");
    d = decision(d, "dec:maybe", "proposed");
    d = linked(d, link::OBSOLETES, "dec:drops", "cap:withdrawn");
    d = linked(d, link::OBSOLETES, "dec:maybe", "cap:not-withdrawn");
    d = linked(d, link::OBSOLETES, "cap:new", "cap:replaced");
    // Under an open deferral; under one closed on a date; under one invalidated; and named by a fact of another
    // kind.
    d = marker(d, "fact:open", DEFERRAL, "cap:deferred", None);
    d = marker(
        d,
        "fact:closed",
        DEFERRAL,
        "cap:deferral-closed",
        Some("2026-12-01"),
    );
    d = marker(
        d,
        "fact:invalidated",
        DEFERRAL,
        "cap:deferral-invalidated",
        None,
    );
    d = linked(d, link::INVALIDATES, "dec:drops", "fact:invalidated");
    d = marker(d, "fact:other", "status", "cap:other-fact", None);
    // A function whose id ends in a space, with an open marker that names it as stored. A run reads the marker's
    // subject with the spaces taken off, so it does not leave this function out, and neither does the reading.
    d = marker(d, "fact:padded", DEFERRAL, "cap:padded ", None);
    d
}

/// The id of the decision that acknowledges the finding `unmotivated_capability` about `function`, made as a
/// client makes it: from the id of the finding a run answers.
fn acknowledges(function: &str) -> String {
    let design = unacknowledged();
    let finding = the_gaps_findings(&design)
        .into_iter()
        .find(|f| f.affected_ids == [function.to_string()])
        .unwrap_or_else(|| panic!("no finding about {function}"));
    format!(
        "decision:ack:{}",
        finding.id.strip_prefix("gap:").expect("a finding's id")
    )
}

/// The design: [`unacknowledged`], with the finding about `cap:acknowledged` acknowledged, and the one about
/// `cap:ack-taken-back` acknowledged by a decision that reads `rejected` now. The acknowledgement of
/// `cap:ack-deleted` is deleted, with its link.
fn the_design() -> StandInReader {
    let mut d = unacknowledged();
    for (function, status) in [
        ("cap:acknowledged", "accepted"),
        ("cap:ack-taken-back", "rejected"),
    ] {
        let by = acknowledges(function);
        d = decision(d, &by, status);
        d = linked(d, link::GOVERNED_BY, function, &by);
    }
    d
}

/// The findings `unmotivated_capability` of a run of the gap check on `design`.
fn the_gaps_findings(design: &StandInReader) -> Vec<checks::Finding> {
    let check: Vec<&'static dyn Check> = checks::gaps::ALL
        .iter()
        .copied()
        .filter(|c| c.name() == "unmotivated_capabilities")
        .collect();
    assert_eq!(check.len(), 1, "the gap check is in the list");
    let kept = StandInKept::over(design).with_withdrawn_by(withdrawn_by());
    let found = run_checks(design, &kept, &check, Until::none(), "detect_gaps").unwrap();
    assert_eq!(found.not_computed, Vec::new());
    found
        .findings
        .into_iter()
        .filter(|f| f.gap_source == FindingName::UnmotivatedCapability)
        .collect()
}

fn made(record_type: &str, id: &str) -> Change {
    Change::RecordCreated {
        record_type: record_type.into(),
        id: id.into(),
    }
}

fn changed(record_type: &str, id: &str, properties: &[&str]) -> Change {
    Change::RecordChanged {
        record_type: record_type.into(),
        id: id.into(),
        properties: properties.iter().map(|p| p.to_string()).collect(),
    }
}

fn gone(record_type: &str, id: &str) -> Change {
    Change::RecordDeleted {
        record_type: record_type.into(),
        id: id.into(),
    }
}

fn drawn(link_type: &str, from: &str, to: &str) -> Change {
    Change::LinkCreated {
        link_type: link_type.into(),
        from: from.into(),
        to: to.into(),
    }
}

fn undrawn(link_type: &str, from: &str, to: &str) -> Change {
    Change::LinkDeleted {
        link_type: link_type.into(),
        from: from.into(),
        to: to.into(),
    }
}

/// The ids the reading answers for these entries, in its order.
fn answered(design: &StandInReader, entries: &[Change]) -> Vec<String> {
    built_with_no_requirement(design, entries)
        .unwrap()
        .map(|found| found.functions.into_iter().map(|f| f.id).collect())
        .unwrap_or_default()
}

fn ids(of: &[&str]) -> Vec<String> {
    of.iter().map(|id| id.to_string()).collect()
}

/// An entry for every function: each one's `status` changed.
fn every_function() -> Vec<Change> {
    FUNCTIONS
        .iter()
        .map(|(id, _)| changed(record::CAPABILITY, id, &["status"]))
        .collect()
}

#[test]
fn each_line_of_the_table_is_read_as_the_table_says() {
    let design = the_design();
    let found = built_with_no_requirement(&design, &every_function())
        .unwrap()
        .expect("some are built with nothing behind them");
    let named: Vec<&str> = found.functions.iter().map(|f| f.id.as_str()).collect();
    assert_eq!(named, ANSWERED);
    // Each is answered with its name and the status it reads.
    assert_eq!(
        found.functions[2],
        BuiltFunction {
            id: "cap:built".into(),
            name: Some("The function cap:built".into()),
            name_cut: false,
            status: "realized".into(),
        }
    );
    assert_eq!(found.functions[3].status, "verified");
    // The same entry twice, and the entries in another order, answer the same: each id once, in order of id.
    let mut twice = every_function();
    twice.reverse();
    twice.extend(every_function());
    assert_eq!(answered(&design, &twice), ids(&ANSWERED));
}

/// The two ways of asking are one reading: handed an entry for every function, the reading answers exactly the
/// built functions among the open findings of a run of the gap check, id for id.
#[test]
fn the_reading_answers_the_built_functions_the_gap_lists_as_open() {
    let design = the_design();
    let apart = set_acknowledged_apart(&design, the_gaps_findings(&design)).unwrap();
    let acknowledged: Vec<&str> = apart
        .acknowledged
        .iter()
        .map(|(f, _)| f.affected_ids[0].as_str())
        .collect();
    assert_eq!(acknowledged, ["cap:acknowledged"]);
    let built = |id: &str| {
        FUNCTIONS
            .iter()
            .any(|(held, status)| *held == id && matches!(status, Some("realized" | "verified")))
    };
    let mut listed: Vec<String> = apart
        .open
        .iter()
        .map(|f| f.affected_ids[0].clone())
        .filter(|id| built(id))
        .collect();
    listed.sort();
    assert_eq!(listed, ids(&ANSWERED));
    assert_eq!(answered(&design, &every_function()), listed);
    // The gap lists the functions that are not built too, and the reading does not name them.
    let open: Vec<&str> = apart
        .open
        .iter()
        .map(|f| f.affected_ids[0].as_str())
        .collect();
    for not_built in ["cap:new", "cap:under-way", "cap:unstated"] {
        assert!(open.contains(&not_built), "{not_built}");
    }
}

/// Which entries make the reading look at a function: the write changed something the reading reads of it.
#[test]
fn a_function_is_looked_at_when_the_write_changed_something_the_reading_reads_of_it() {
    let design = the_design();
    let built = ids(&["cap:built"]);
    for entries in [
        vec![made(record::CAPABILITY, "cap:built")],
        vec![changed(
            record::CAPABILITY,
            "cap:built",
            &["name", "status"],
        )],
        vec![undrawn(link::SATISFIES, "cap:built", "req:need")],
        vec![undrawn(link::OBSOLETES, "dec:gone", "cap:built")],
        vec![undrawn(link::HAS_TEMPORAL_FACT, "cap:built", "fact:gone")],
    ] {
        assert_eq!(answered(&design, &entries), built, "{entries:?}");
    }
    // What can only set a function aside, or changes nothing the reading reads, is answered from the list alone.
    for entries in [
        Vec::new(),
        vec![changed(
            record::CAPABILITY,
            "cap:built",
            &["description", "name"],
        )],
        vec![gone(record::CAPABILITY, "cap:built")],
        vec![drawn(link::SATISFIES, "cap:built", "req:need")],
        vec![drawn(link::HAS_TEMPORAL_FACT, "cap:built", "fact:new")],
        vec![undrawn(link::INVALIDATES, "dec:drops", "fact:invalidated")],
        vec![undrawn(link::DEPENDS_ON, "cap:built", "cap:checked")],
        vec![undrawn(link::GOVERNED_BY, "cap:built", "dec:drops")],
        vec![made(record::REQUIREMENT, "req:new")],
        vec![made(record::DECISION, "dec:new")],
        vec![made(record::TEMPORAL_FACT, "fact:new")],
        vec![changed(record::REQUIREMENT, "req:need", &["name"])],
        vec![changed(record::DECISION, "dec:drops", &["rationale"])],
        vec![changed(record::TEMPORAL_FACT, "fact:open", &["statement"])],
    ] {
        let design = the_design();
        assert_eq!(answered(&design, &entries), ids(&[]), "{entries:?}");
        assert_eq!(design.counter().total(), 0, "{entries:?}");
    }
    // What may have taken a requirement from behind a function is read as far as whether it did: here it did not.
    for entry in [
        drawn(link::OBSOLETES, "dec:drops", "cap:built"),
        drawn(link::OBSOLETES, "dec:maybe", "req:need"),
        changed(record::REQUIREMENT, "req:need", &["status"]),
    ] {
        let design = the_design();
        assert_eq!(
            answered(&design, std::slice::from_ref(&entry)),
            ids(&[]),
            "{entry:?}"
        );
        assert_eq!(design.counter().total(), 1, "{entry:?}");
    }
}

/// The write that takes the requirement out from behind a built function names it: the last link deleted, and a
/// requirement deleted, whose links are entries of the list before its own.
#[test]
fn the_last_requirement_taken_from_behind_a_built_function_names_it() {
    // `req:need` is deleted: it stood alone behind `cap:behind`, and beside `req:other` behind `cap:behind-two`.
    // A function that is not built, and a part, lose their links too.
    let mut after = StandInReader::new();
    for (id, status) in [
        ("cap:behind", Some("realized")),
        ("cap:behind-two", Some("verified")),
        ("cap:alone", Some("verified")),
        ("cap:under-way", Some("in_progress")),
    ] {
        after = function(after, id, status);
    }
    after = requirement(after, "req:other");
    after = after.with_record(record::COMPONENT, "cmp:part", props! {"name" => "A part"});
    after = linked(after, link::SATISFIES, "cap:behind-two", "req:other");
    let entries = [
        undrawn(link::SATISFIES, "cap:under-way", "req:need"),
        undrawn(link::SATISFIES, "cmp:part", "req:need"),
        undrawn(link::SATISFIES, "cap:behind-two", "req:need"),
        undrawn(link::SATISFIES, "cap:behind", "req:need"),
        undrawn(link::SATISFIES, "cap:alone", "req:need"),
        gone(record::REQUIREMENT, "req:need"),
    ];
    assert_eq!(
        answered(&after, &entries),
        ids(&["cap:alone", "cap:behind"])
    );
    // One of two links deleted says nothing.
    assert_eq!(
        answered(
            &after,
            &[undrawn(link::SATISFIES, "cap:behind-two", "req:need")]
        ),
        ids(&[])
    );
}

/// The write that takes back what set a function aside names it: the function is in the gap's list again.
#[test]
fn the_write_that_takes_back_what_set_a_function_aside_names_it() {
    let design = the_design();
    // A decision whose status moved: the records it is drawn OBSOLETES to are looked at. One that withdraws still
    // names nothing; one that does not withdraw names its function.
    assert_eq!(
        answered(
            &design,
            &[changed(record::DECISION, "dec:drops", &["status"])]
        ),
        ids(&[])
    );
    assert_eq!(
        answered(
            &design,
            &[changed(record::DECISION, "dec:maybe", &["status"])]
        ),
        ids(&["cap:not-withdrawn"])
    );
    // A withdrawing decision deleted: its link is deleted before it, and is an entry of the list.
    assert_eq!(
        answered(
            &design,
            &[
                undrawn(link::OBSOLETES, "dec:gone", "cap:built"),
                gone(record::DECISION, "dec:gone"),
            ]
        ),
        ids(&["cap:built"])
    );
    // A deferral closed on a date, and one that is another kind of fact now: the fact's subject is looked at. An
    // open one still sets its function aside.
    for (fact, names) in [
        ("fact:closed", vec!["cap:deferral-closed"]),
        ("fact:other", vec!["cap:other-fact"]),
        ("fact:open", Vec::new()),
    ] {
        for property in ["valid_to", "fact_type"] {
            assert_eq!(
                answered(
                    &design,
                    &[changed(record::TEMPORAL_FACT, fact, &[property])]
                ),
                ids(&names),
                "{fact} {property}"
            );
        }
    }
    // A deferral invalidated by a link drawn to it.
    assert_eq!(
        answered(
            &design,
            &[drawn(link::INVALIDATES, "dec:drops", "fact:invalidated")]
        ),
        ids(&["cap:deferral-invalidated"])
    );
    // A marker deleted, or pointed at another record: the paired link from the function is deleted.
    assert_eq!(
        answered(
            &design,
            &[
                undrawn(link::HAS_TEMPORAL_FACT, "cap:checked", "fact:gone"),
                gone(record::TEMPORAL_FACT, "fact:gone"),
            ]
        ),
        ids(&["cap:checked"])
    );
    // An acknowledgement taken back: the decision's status moved away from `accepted`. The decision of a finding
    // still acknowledged names nothing.
    let taken_back = acknowledges("cap:ack-taken-back");
    assert_eq!(
        answered(
            &design,
            &[changed(record::DECISION, &taken_back, &["status"])]
        ),
        ids(&["cap:ack-taken-back"])
    );
    let standing = acknowledges("cap:acknowledged");
    assert_eq!(
        answered(
            &design,
            &[changed(record::DECISION, &standing, &["status"])]
        ),
        ids(&[])
    );
    // An acknowledgement deleted: its governing link is deleted before it. The same link from another record, or
    // to another decision, makes nothing looked at.
    let deleted = acknowledges("cap:ack-deleted");
    assert_eq!(
        answered(
            &design,
            &[
                undrawn(link::GOVERNED_BY, "cap:ack-deleted", &deleted),
                gone(record::DECISION, &deleted),
            ]
        ),
        ids(&["cap:ack-deleted"])
    );
    let design = the_design();
    assert_eq!(
        answered(
            &design,
            &[undrawn(link::GOVERNED_BY, "cap:built", &deleted)]
        ),
        ids(&[])
    );
    assert_eq!(design.counter().total(), 0);
}

#[test]
fn a_name_is_cut_as_an_increments_is_and_left_out_when_there_is_none() {
    let long = "A function whose name runs on well past the seventy-six characters an item's name is shown in";
    let design = StandInReader::new()
        .with_record(
            record::CAPABILITY,
            "cap:long",
            props! {"name" => long, "status" => "realized"},
        )
        .with_record(
            record::CAPABILITY,
            "cap:blank",
            props! {"name" => "  ", "status" => "realized"},
        )
        .with_record(
            record::CAPABILITY,
            "cap:nameless",
            props! {"status" => "verified"},
        );
    let found = built_with_no_requirement(
        &design,
        &[
            made(record::CAPABILITY, "cap:long"),
            made(record::CAPABILITY, "cap:blank"),
            made(record::CAPABILITY, "cap:nameless"),
        ],
    )
    .unwrap()
    .unwrap();
    let by_id = |id: &str| {
        found
            .functions
            .iter()
            .find(|f| f.id == id)
            .unwrap_or_else(|| panic!("{id}"))
    };
    let cut = by_id("cap:long");
    assert!(cut.name_cut);
    let shown = cut.name.as_deref().unwrap();
    assert!(shown.ends_with('…'), "{shown}");
    assert!(shown.chars().count() <= 77, "{shown}");
    assert!(long.starts_with(shown.trim_end_matches('…')));
    for id in ["cap:blank", "cap:nameless"] {
        assert_eq!(by_id(id).name, None, "{id}");
        assert!(!by_id(id).name_cut, "{id}");
    }
}

/// What the reading reads for one function is a fixed few asks, and a function is read no further than the first
/// test that settles it.
#[test]
fn what_a_write_reads_for_one_function_is_a_fixed_few_asks() {
    let one = |design: &StandInReader, id: &str| -> usize {
        answered(design, &[changed(record::CAPABILITY, id, &["status"])]).len()
    };

    // Built, nothing behind it and nothing setting it aside: the record; its SATISFIES links out; the OBSOLETES
    // links into it; the index, for the facts that name it; and the record that would acknowledge its finding.
    let design = the_design();
    assert_eq!(one(&design, "cap:built"), 1);
    let counter = design.counter();
    assert_eq!(counter.get(ReadKind::Record), 2);
    assert_eq!(counter.get(ReadKind::LinksOut), 1);
    assert_eq!(counter.get(ReadKind::LinksIn), 1);
    assert_eq!(counter.get(ReadKind::RecordsByProperty), 1);
    assert_eq!(counter.get(ReadKind::RecordsOfType), 0);
    assert_eq!(counter.total(), 5);

    // A requirement behind it: the record, the one ask for its links, and the two that say the requirement is wanted.
    let design = the_design();
    assert_eq!(one(&design, "cap:behind"), 0);
    assert_eq!(design.counter().get(ReadKind::Record), 2);
    assert_eq!(design.counter().get(ReadKind::LinksOut), 1);
    assert_eq!(design.counter().get(ReadKind::LinksIn), 1);
    assert_eq!(design.counter().total(), 4);

    // Not built, and an id that is no function: the one read.
    for id in [
        "cap:under-way",
        "cap:new",
        "cap:unstated",
        "cmp:part",
        "cap:no-such",
    ] {
        let design = the_design();
        assert_eq!(one(&design, id), 0, "{id}");
        assert_eq!(design.counter().total(), 1, "{id}");
    }

    // Withdrawn: the record, its links out, the links into it and the decision at the other end. No further.
    let design = the_design();
    assert_eq!(one(&design, "cap:withdrawn"), 0);
    assert_eq!(design.counter().get(ReadKind::Record), 2);
    assert_eq!(design.counter().get(ReadKind::RecordsByProperty), 0);
    assert_eq!(design.counter().total(), 4);

    // Under an open deferral: the index answers the marker, and the links that would invalidate or withdraw it are
    // asked.
    let design = the_design();
    assert_eq!(one(&design, "cap:deferred"), 0);
    assert_eq!(design.counter().get(ReadKind::Record), 1);
    assert_eq!(design.counter().get(ReadKind::LinksIn), 3);
    assert_eq!(design.counter().get(ReadKind::RecordsByProperty), 1);
    assert_eq!(design.counter().total(), 6);

    // Acknowledged: as for a function nothing sets aside; the last read finds the decision, and what withdraws it is
    // asked.
    let design = the_design();
    assert_eq!(one(&design, "cap:acknowledged"), 0);
    assert_eq!(design.counter().total(), 6);

    // An id that has a space at an end is never a deferral's subject as a run reads one: the index is not asked.
    let design = the_design();
    assert_eq!(one(&design, "cap:padded "), 1);
    assert_eq!(design.counter().get(ReadKind::RecordsByProperty), 0);
    assert_eq!(design.counter().total(), 4);
}

/// What the entries that name no function cost: one narrow ask for a decision whose status moved, one more when
/// its id is an acknowledgement's, and one record for a marker.
#[test]
fn what_is_read_to_find_the_functions_a_decision_or_a_marker_names() {
    // A decision that is drawn OBSOLETES to nothing: the one ask.
    let design = decision(the_design(), "dec:plain", "accepted");
    assert_eq!(
        answered(
            &design,
            &[changed(record::DECISION, "dec:plain", &["status"])]
        ),
        ids(&[])
    );
    assert_eq!(design.counter().get(ReadKind::LinksOut), 1);
    assert_eq!(design.counter().total(), 1);

    // An acknowledging decision: the ask for its OBSOLETES links, the ask for the links that say what it governs,
    // and then the function, which is read to its last test: five asks more.
    let taken_back = acknowledges("cap:ack-taken-back");
    let design = the_design();
    assert_eq!(
        answered(
            &design,
            &[changed(record::DECISION, &taken_back, &["status"])]
        ),
        ids(&["cap:ack-taken-back"])
    );
    assert_eq!(design.counter().get(ReadKind::LinksOut), 2);
    assert_eq!(design.counter().get(ReadKind::LinksIn), 2);
    assert_eq!(design.counter().total(), 7);

    // A marker whose `valid_to` changed: the marker is read for its subject, and then the function.
    let design = the_design();
    assert_eq!(
        answered(
            &design,
            &[changed(record::TEMPORAL_FACT, "fact:closed", &["valid_to"])]
        ),
        ids(&["cap:deferral-closed"])
    );
    // The marker; the function; its SATISFIES links; the OBSOLETES links into it; the index, which answers the
    // closed marker, so no INVALIDATES link is asked; and the acknowledgement.
    assert_eq!(design.counter().get(ReadKind::Record), 3);
    assert_eq!(design.counter().get(ReadKind::LinksIn), 1);
    assert_eq!(design.counter().total(), 6);

    // A marker that is gone by the time it is read names nothing.
    let design = the_design();
    assert_eq!(
        answered(
            &design,
            &[drawn(link::INVALIDATES, "dec:drops", "fact:no-such")]
        ),
        ids(&[])
    );
    assert_eq!(design.counter().total(), 1);
}

#[test]
fn a_read_that_fails_fails_the_reading_with_the_storage_failures_words() {
    let entries = [changed(record::CAPABILITY, "cap:built", &["status"])];
    for (read, of) in [
        (ReadKind::Record, record::CAPABILITY),
        (ReadKind::LinksOut, link::SATISFIES),
        (ReadKind::LinksIn, link::OBSOLETES),
        (ReadKind::RecordsByProperty, record::TEMPORAL_FACT),
        (ReadKind::Record, record::DECISION),
    ] {
        let design = the_design().failing(read, Some(of), "the disk is gone");
        let told = built_with_no_requirement(&design, &entries);
        assert!(
            told.as_ref()
                .is_err_and(|e| e.to_string().contains("the disk is gone")),
            "{of}: {told:?}"
        );
    }
    // A reader that is not asked cannot fail the reading: a list that names no function reads nothing.
    let design: &dyn Reader = &the_design().failing(ReadKind::Record, None, "the disk is gone");
    assert_eq!(
        built_with_no_requirement(design, &[made(record::REQUIREMENT, "req:new")]).unwrap(),
        None
    );
}
