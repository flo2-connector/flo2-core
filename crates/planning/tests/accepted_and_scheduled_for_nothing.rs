//! What is accepted and scheduled for nothing, on stand-ins: the reading behind the member `accepted_unscheduled` of
//! a write's `increment` and behind the field of that name on `loop_status`'s and `graph_report`'s replies
//! (interface 18, section 2; interface 10, section 11; detailed design 15, "What is accepted and scheduled for
//! nothing").
//!
//! One design holds a record for each line of the reading's table. It is read two ways here, as the tools read
//! it: the whole design, with the withdrawn set the design keeps, and record by record after a write, with each
//! record's own links. Both are asked of the same records and must name the same ones: a record a write asks about
//! is a record the reports list. The stand-in counts each ask, so what the reading costs after a write is held ask
//! by ask.

#[path = "shared/as_it_runs.rs"]
mod as_it_runs;
use std::time::Instant;

use checks::Until;
use checks::plans::Open;
use graph::stand_in::StandInReader;
use graph::{Properties, ReadKind, props};
use planning::unscheduled::{AcceptedUnscheduled, UnscheduledItem};
use schema::names::{link, record};
use views::stand_in::StandInKept;

use as_it_runs::{accepted_unscheduled, unscheduled_among};

const OPEN: &str = "epoch:open";

/// What withdraws a record, as `kinds` hands it to `views` when a design is put together.
fn withdrawn_by() -> views::Withdrawn {
    kinds::common::definitions::withdrawn_definition()
}

/// The kept results of a design, with the withdrawn set worked out from `kinds`' definition.
fn kept(design: &StandInReader) -> StandInKept<'_> {
    StandInKept::over(design).with_withdrawn_by(withdrawn_by())
}

fn epoch(design: StandInReader, id: &str, status: Option<&str>) -> StandInReader {
    let properties = match status {
        Some(status) => props! {"name" => format!("The increment {id}"), "status" => status},
        None => props! {"name" => format!("The increment {id}")},
    };
    design.with_record(record::DESIGN_EPOCH, id, properties)
}

fn release(design: StandInReader, id: &str, status: Option<&str>) -> StandInReader {
    let properties = match status {
        Some(status) => props! {"name" => id, "status" => status},
        None => props! {"name" => id},
    };
    design.with_record(record::RELEASE, id, properties)
}

/// This design with one more requirement, at this status when one is given.
fn requirement(design: StandInReader, id: &str, status: Option<&str>) -> StandInReader {
    let properties = match status {
        Some(status) => props! {"name" => format!("The requirement {id}"), "status" => status},
        None => props! {"name" => format!("The requirement {id}")},
    };
    design.with_record(record::REQUIREMENT, id, properties)
}

/// This design with one more decision, of this kind when one is given.
fn decision(design: StandInReader, id: &str, kind: Option<&str>, status: &str) -> StandInReader {
    let properties = match kind {
        Some(kind) => {
            props! {"name" => format!("The decision {id}"), "kind" => kind, "status" => status}
        }
        None => props! {"name" => format!("The decision {id}"), "status" => status},
    };
    design.with_record(record::DECISION, id, properties)
}

fn capability(design: StandInReader, id: &str) -> StandInReader {
    design.with_record(
        record::CAPABILITY,
        id,
        props! {"name" => format!("The capability {id}")},
    )
}

fn linked(design: StandInReader, link_type: &str, from: &str, to: &str) -> StandInReader {
    design.with_link(link_type, from, to, Properties::new())
}

/// This design with the record parked by an accepted ruling.
fn parked(design: StandInReader, id: &str) -> StandInReader {
    design.with_link(
        link::GOVERNED_BY,
        id,
        "dec:parks",
        props! {"ruling" => "parks"},
    )
}

fn open_increments(ids: &[&str]) -> Vec<Open> {
    ids.iter()
        .map(|id| Open {
            epoch_id: (*id).to_string(),
            name: format!("The increment {id}"),
            name_cut: false,
        })
        .collect()
}

/// The design with a record for each line of the table.
fn the_design() -> StandInReader {
    let mut d = StandInReader::new();
    // The moments: one open, one deferred, one that arrived, one dropped, one that states no status (it reads
    // `arrived`), a planned release, a built one, and one that states no status (it reads `planned`).
    d = epoch(d, OPEN, Some("planned"));
    d = epoch(d, "epoch:put-off", Some("deferred"));
    d = epoch(d, "epoch:done", Some("arrived"));
    d = epoch(d, "epoch:dropped", Some("dropped"));
    d = epoch(d, "epoch:unstated", None);
    d = release(d, "rel:planned", Some("planned"));
    d = release(d, "rel:built", Some("built"));
    d = release(d, "rel:unstated", None);
    // Two accepted rulings: one parks, one withdraws. Neither states a kind, so neither is an idea.
    d = decision(d, "dec:parks", None, "accepted");
    d = decision(d, "dec:drops", None, "accepted");

    // Requirements, accepted.
    d = requirement(d, "req:bare", Some("accepted"));
    for (id, moment) in [
        ("req:held", OPEN),
        ("req:held-deferred", "epoch:put-off"),
        ("req:held-release", "rel:planned"),
        ("req:held-release-unstated", "rel:unstated"),
        ("req:passed", "epoch:done"),
        ("req:dropped-with", "epoch:dropped"),
        ("req:unstated-epoch", "epoch:unstated"),
        ("req:built-release", "rel:built"),
    ] {
        d = requirement(d, id, Some("accepted"));
        d = linked(d, link::SCHEDULED_FOR, id, moment);
    }
    // Carried by a capability that is scheduled; and by one that is scheduled and withdrawn, which carries nothing.
    d = requirement(d, "req:by-capability", Some("accepted"));
    d = capability(d, "cap:carries");
    d = linked(d, link::SATISFIES, "cap:carries", "req:by-capability");
    d = linked(d, link::SCHEDULED_FOR, "cap:carries", OPEN);
    d = requirement(d, "req:by-withdrawn-capability", Some("accepted"));
    d = capability(d, "cap:withdrawn-carrier");
    d = linked(
        d,
        link::SATISFIES,
        "cap:withdrawn-carrier",
        "req:by-withdrawn-capability",
    );
    d = linked(d, link::SCHEDULED_FOR, "cap:withdrawn-carrier", OPEN);
    d = linked(d, link::OBSOLETES, "dec:drops", "cap:withdrawn-carrier");
    // Satisfied by a capability that is scheduled for nothing and not built: nothing carries it.
    d = requirement(d, "req:by-idle-capability", Some("accepted"));
    d = capability(d, "cap:idle");
    d = linked(d, link::SATISFIES, "cap:idle", "req:by-idle-capability");
    // Split: into a requirement that is scheduled; two deep; and into one that is scheduled and withdrawn.
    d = requirement(d, "req:split", Some("accepted"));
    d = requirement(d, "req:child", None);
    d = linked(d, link::DECOMPOSES, "req:child", "req:split");
    d = linked(d, link::SCHEDULED_FOR, "req:child", OPEN);
    d = requirement(d, "req:split-deep", Some("accepted"));
    d = requirement(d, "req:mid", None);
    d = requirement(d, "req:leaf", None);
    d = linked(d, link::DECOMPOSES, "req:mid", "req:split-deep");
    d = linked(d, link::DECOMPOSES, "req:leaf", "req:mid");
    d = linked(d, link::SCHEDULED_FOR, "req:leaf", "epoch:put-off");
    d = requirement(d, "req:split-withdrawn", Some("accepted"));
    d = requirement(d, "req:child-withdrawn", None);
    d = linked(
        d,
        link::DECOMPOSES,
        "req:child-withdrawn",
        "req:split-withdrawn",
    );
    d = linked(d, link::SCHEDULED_FOR, "req:child-withdrawn", OPEN);
    d = linked(d, link::OBSOLETES, "dec:drops", "req:child-withdrawn");
    // Delivered: a capability built and checked satisfies it, and nothing is scheduled.
    d = requirement(d, "req:delivered", Some("accepted"));
    d = capability(d, "cap:built");
    d = linked(d, link::SATISFIES, "cap:built", "req:delivered");
    d = d
        .with_record(record::ARTIFACT, "art:built", props! {"name" => "A file"})
        .with_record(
            record::VERIFICATION,
            "ver:built",
            props! {"name" => "A check", "status" => "passing"},
        );
    d = linked(d, link::REALIZES, "art:built", "cap:built");
    d = linked(d, link::VERIFIES, "ver:built", "cap:built");
    // Left alone as the check for requirements nothing satisfies leaves it: parked, concluded, a statement.
    d = requirement(d, "req:parked", Some("accepted"));
    d = parked(d, "req:parked");
    d = requirement(d, "req:concluded", Some("accepted"));
    d = linked(d, link::CONCLUDES, "step:one", "req:concluded");
    d = d.with_record(
        record::REQUIREMENT,
        "req:statement",
        props! {"name" => "A statement", "status" => "accepted", "statement_kind" => "premise"},
    );
    // Withdrawn by an accepted decision.
    d = requirement(d, "req:withdrawn", Some("accepted"));
    d = linked(d, link::OBSOLETES, "dec:drops", "req:withdrawn");
    // Not accepted: never listed.
    d = requirement(d, "req:proposed", Some("proposed"));
    d = requirement(d, "req:unstated", None);
    d = requirement(d, "req:met", Some("met"));

    // Ideas, accepted.
    d = decision(d, "dec:idea", Some("exploratory"), "accepted");
    d = decision(d, "dec:idea-held", Some("exploratory"), "accepted");
    d = linked(d, link::SCHEDULED_FOR, "dec:idea-held", OPEN);
    // What an idea became answers for it: when that is scheduled, and when it has landed.
    d = decision(d, "dec:idea-became-held", Some("exploratory"), "accepted");
    d = linked(d, link::EVOLVES_INTO, "dec:idea-became-held", "req:child");
    d = decision(d, "dec:idea-landed", Some("exploratory"), "accepted");
    d = linked(d, link::EVOLVES_INTO, "dec:idea-landed", "req:bare");
    // It became a requirement that is still proposed and scheduled for nothing: nothing answers for it.
    d = decision(
        d,
        "dec:idea-became-proposed",
        Some("exploratory"),
        "accepted",
    );
    d = linked(
        d,
        link::EVOLVES_INTO,
        "dec:idea-became-proposed",
        "req:proposed",
    );
    // It became a requirement that is accepted and withdrawn: a withdrawn record answers for nothing.
    d = decision(
        d,
        "dec:idea-became-withdrawn",
        Some("exploratory"),
        "accepted",
    );
    d = linked(
        d,
        link::EVOLVES_INTO,
        "dec:idea-became-withdrawn",
        "req:withdrawn",
    );
    d = decision(d, "dec:idea-parked", Some("exploratory"), "accepted");
    d = parked(d, "dec:idea-parked");
    d = decision(d, "dec:idea-withdrawn", Some("exploratory"), "accepted");
    d = linked(d, link::OBSOLETES, "dec:drops", "dec:idea-withdrawn");
    // Not an accepted idea: never listed.
    d = decision(d, "dec:idea-proposed", Some("exploratory"), "proposed");
    d = decision(d, "dec:choice", Some("choice"), "accepted");
    d
}

/// The records of the design that are accepted and scheduled for nothing, in order of id.
const LISTED: [(&str, &str); 11] = [
    ("dec:idea", "Decision"),
    ("dec:idea-became-proposed", "Decision"),
    ("dec:idea-became-withdrawn", "Decision"),
    ("req:bare", "Requirement"),
    ("req:built-release", "Requirement"),
    ("req:by-idle-capability", "Requirement"),
    ("req:by-withdrawn-capability", "Requirement"),
    ("req:dropped-with", "Requirement"),
    ("req:passed", "Requirement"),
    ("req:split-withdrawn", "Requirement"),
    ("req:unstated-epoch", "Requirement"),
];

/// Every requirement and decision the design holds, by type and id, as a write that touched them all would name
/// them.
const EVERY: [(&str, &str); 37] = [
    ("Decision", "dec:parks"),
    ("Decision", "dec:drops"),
    ("Requirement", "req:bare"),
    ("Requirement", "req:held"),
    ("Requirement", "req:held-deferred"),
    ("Requirement", "req:held-release"),
    ("Requirement", "req:held-release-unstated"),
    ("Requirement", "req:passed"),
    ("Requirement", "req:dropped-with"),
    ("Requirement", "req:unstated-epoch"),
    ("Requirement", "req:built-release"),
    ("Requirement", "req:by-capability"),
    ("Requirement", "req:by-withdrawn-capability"),
    ("Requirement", "req:by-idle-capability"),
    ("Requirement", "req:split"),
    ("Requirement", "req:child"),
    ("Requirement", "req:split-deep"),
    ("Requirement", "req:mid"),
    ("Requirement", "req:leaf"),
    ("Requirement", "req:split-withdrawn"),
    ("Requirement", "req:child-withdrawn"),
    ("Requirement", "req:delivered"),
    ("Requirement", "req:parked"),
    ("Requirement", "req:concluded"),
    ("Requirement", "req:statement"),
    ("Requirement", "req:withdrawn"),
    ("Requirement", "req:proposed"),
    ("Requirement", "req:unstated"),
    ("Requirement", "req:met"),
    ("Decision", "dec:idea"),
    ("Decision", "dec:idea-held"),
    ("Decision", "dec:idea-became-held"),
    ("Decision", "dec:idea-landed"),
    ("Decision", "dec:idea-became-proposed"),
    ("Decision", "dec:idea-became-withdrawn"),
    ("Decision", "dec:idea-parked"),
    ("Decision", "dec:idea-withdrawn"),
];

fn pairs(of: &[(&str, &str)]) -> Vec<(String, String)> {
    of.iter()
        .map(|(record_type, id)| (record_type.to_string(), id.to_string()))
        .collect()
}

fn named(items: &[UnscheduledItem]) -> Vec<(&str, &str)> {
    items
        .iter()
        .map(|i| (i.item_id.as_str(), i.item_type.as_str()))
        .collect()
}

fn whole(design: &StandInReader, show: usize) -> AcceptedUnscheduled {
    accepted_unscheduled(design, &kept(design), show, Until::none())
        .unwrap()
        .expect("an open increment")
}

// =================================================================================================================
// What is listed
// =================================================================================================================

#[test]
fn each_line_of_the_table_is_read_as_the_table_says_for_the_whole_design() {
    let design = the_design();
    let found = whole(&design, usize::MAX);
    assert_eq!(named(&found.items), LISTED);
    assert_eq!(found.count, LISTED.len());
    assert!(!found.not_computed);
    // Each is named as an increment's item is named.
    assert_eq!(
        found.items[0],
        UnscheduledItem {
            item_id: "dec:idea".into(),
            item_type: "Decision".into(),
            name: Some("The decision dec:idea".into()),
            name_cut: false,
        }
    );
}

#[test]
fn the_records_a_write_names_are_read_one_by_one_to_the_same_answer() {
    let design = the_design();
    let after_a_write =
        unscheduled_among(&design, &pairs(&EVERY), &open_increments(&[OPEN])).unwrap();
    assert_eq!(named(&after_a_write), LISTED);
    // After a write the withdrawn set is not built: no type is read through, and the index is not asked. The one ask of a
    // type is whether the design holds a step of reasoning, which could deliver a requirement: it stops at the first.
    assert_eq!(design.counter().get(ReadKind::RecordsOfType), 1);
    assert_eq!(design.counter().get(ReadKind::RecordsByProperty), 0);
    // The two readings name the same records in the same words: a record a write asks about is a record the
    // reports list.
    assert_eq!(after_a_write, whole(&design, usize::MAX).items);

    // A record named twice, under its type, is read and listed once; one named under a type that does not hold it
    // is passed over; and a record of another type is never read.
    let design = the_design();
    let named_twice = pairs(&[
        ("Requirement", "req:bare"),
        ("Requirement", "req:bare"),
        ("Decision", "req:bare"),
        ("Capability", "cap:idle"),
    ]);
    let found = unscheduled_among(&design, &named_twice, &open_increments(&[OPEN])).unwrap();
    assert_eq!(named(&found), [("req:bare", "Requirement")]);
}

/// The fix of 2026-12-17: a capability that is scheduled and that an accepted decision has withdrawn carries
/// nothing, and neither does a requirement the record was split into. The same records, with the decision that
/// withdraws them not accepted, carry.
#[test]
fn a_withdrawn_carrier_carries_nothing() {
    let listed = |design: &StandInReader| -> Vec<String> {
        let whole = whole(design, usize::MAX);
        let one_by_one =
            unscheduled_among(design, &pairs(&EVERY), &open_increments(&[OPEN])).unwrap();
        assert_eq!(whole.items, one_by_one);
        whole.items.into_iter().map(|i| i.item_id).collect()
    };
    let withdrawn = listed(&the_design());
    assert!(withdrawn.contains(&"req:by-withdrawn-capability".to_string()));
    assert!(withdrawn.contains(&"req:split-withdrawn".to_string()));

    // The decision is proposed now: it withdraws nothing, and each carrier carries.
    let design = the_design().with_record(
        record::DECISION,
        "dec:drops",
        props! {"name" => "The decision dec:drops", "status" => "proposed"},
    );
    let carried = listed(&design);
    assert!(!carried.contains(&"req:by-withdrawn-capability".to_string()));
    assert!(!carried.contains(&"req:split-withdrawn".to_string()));
    // What it withdrew itself is listed again, and the idea that became it is answered for again.
    assert!(carried.contains(&"req:withdrawn".to_string()));
    assert!(!carried.contains(&"dec:idea-became-withdrawn".to_string()));
}

#[test]
fn the_count_is_whole_and_the_items_are_the_first_asked_for() {
    let design = the_design();
    let found = whole(&design, 3);
    assert_eq!(found.count, LISTED.len());
    assert_eq!(named(&found.items), LISTED[..3]);
    let none_shown = whole(&design, 0);
    assert_eq!(none_shown.count, LISTED.len());
    assert!(none_shown.items.is_empty());
}

#[test]
fn a_name_is_cut_as_an_increments_is_and_left_out_when_there_is_none() {
    let long = "A requirement whose name runs on for a good deal longer than the seventy-six characters shown";
    let mut design = epoch(StandInReader::new(), OPEN, Some("planned"));
    design = design
        .with_record(
            record::REQUIREMENT,
            "req:long",
            props! {"name" => long, "status" => "accepted"},
        )
        .with_record(
            record::REQUIREMENT,
            "req:nameless",
            props! {"status" => "accepted"},
        )
        .with_record(
            record::REQUIREMENT,
            "req:blank",
            props! {"name" => "   ", "status" => "accepted"},
        );
    let found = whole(&design, usize::MAX);
    assert_eq!(found.count, 3);
    let by_id = |id: &str| found.items.iter().find(|i| i.item_id == id).unwrap();
    let cut = by_id("req:long");
    assert!(cut.name_cut);
    let shown = cut.name.as_deref().unwrap();
    assert!(
        shown.ends_with('…') && shown.chars().count() <= 77,
        "{shown}"
    );
    assert!(long.starts_with(shown.trim_end_matches('…')));
    for id in ["req:nameless", "req:blank"] {
        assert_eq!(
            (by_id(id).name.as_deref(), by_id(id).name_cut),
            (None, false)
        );
    }
}

// =================================================================================================================
// A design with no open increment, and what the reading costs
// =================================================================================================================

#[test]
fn a_design_with_no_open_increment_is_asked_nothing() {
    // The same records, with the one open increment marked arrived: a deferred increment and a planned release
    // are not open increments.
    let design = epoch(the_design(), OPEN, Some("arrived"));
    assert_eq!(
        accepted_unscheduled(&design, &kept(&design), usize::MAX, Until::none()).unwrap(),
        None
    );
    assert_eq!(design.counter().get(ReadKind::RecordsByProperty), 1);
    assert_eq!(design.counter().total(), 1, "one ask, which finds nothing");

    // After a write, handed no open increment, nothing is read at all; and neither is it with nothing accepted.
    let design = the_design();
    assert!(
        unscheduled_among(&design, &pairs(&EVERY), &[])
            .unwrap()
            .is_empty()
    );
    assert!(
        unscheduled_among(&design, &[], &open_increments(&[OPEN]))
            .unwrap()
            .is_empty()
    );
    assert_eq!(design.counter().total(), 0);
}

#[test]
fn what_a_write_reads_for_one_record_is_a_fixed_few_asks() {
    let open = open_increments(&[OPEN]);
    let one = |design: &StandInReader, record_type: &str, id: &str| -> usize {
        unscheduled_among(design, &pairs(&[(record_type, id)]), &open)
            .unwrap()
            .len()
    };

    // A requirement nothing carries: the record, its SCHEDULED_FOR and GOVERNED_BY links out, and the links into
    // it that satisfy it, split it, conclude it and withdraw it. Seven asks.
    let design = the_design();
    assert_eq!(one(&design, "Requirement", "req:bare"), 1);
    let counter = design.counter();
    assert_eq!(counter.get(ReadKind::Record), 1);
    assert_eq!(counter.get(ReadKind::LinksOut), 2);
    assert_eq!(counter.get(ReadKind::LinksIn), 4);
    assert_eq!(counter.total(), 7);

    // An idea that became nothing: the record, its SCHEDULED_FOR, EVOLVES_INTO and GOVERNED_BY links out, and the
    // links into it that withdraw it. Five asks.
    let design = the_design();
    assert_eq!(one(&design, "Decision", "dec:idea"), 1);
    let counter = design.counter();
    assert_eq!(counter.get(ReadKind::Record), 1);
    assert_eq!(counter.get(ReadKind::LinksOut), 3);
    assert_eq!(counter.get(ReadKind::LinksIn), 1);
    assert_eq!(counter.total(), 5);

    // A record scheduled for an open increment in hand: the record and its schedule links, and the increment is
    // not read again.
    let design = the_design();
    assert_eq!(one(&design, "Requirement", "req:held"), 0);
    assert_eq!(design.counter().total(), 2);

    // A record scheduled for a moment that is not among the open increments in hand: that moment is read, once, and
    // what withdraws it.
    let design = the_design();
    assert_eq!(one(&design, "Requirement", "req:held-deferred"), 0);
    assert_eq!(design.counter().get(ReadKind::RecordById), 1);
    assert_eq!(design.counter().get(ReadKind::LinksIn), 1);
    assert_eq!(design.counter().total(), 4);

    // A record that is not accepted, and a decision that is not an idea: the record, and nothing more.
    for (record_type, id) in [
        ("Requirement", "req:proposed"),
        ("Requirement", "req:unstated"),
        ("Decision", "dec:choice"),
        ("Decision", "dec:idea-proposed"),
        ("Decision", "dec:parks"),
    ] {
        let design = the_design();
        assert_eq!(one(&design, record_type, id), 0, "{id}");
        assert_eq!(design.counter().total(), 1, "{id}");
    }
}

#[test]
fn the_whole_design_is_found_by_four_asks_of_the_index_and_no_type_is_read_through() {
    // With nothing withdrawn told or worked out, the reading itself reads no type through: the open increments, the
    // accepted requirements and the ideas each come from one ask of the index, and so does which requirements are
    // marked `dropped`, asked once however many are looked at and kept with the view.
    let design = the_design();
    let told = StandInKept::over(&design).with_withdrawn(&[
        "cap:withdrawn-carrier",
        "req:child-withdrawn",
        "req:withdrawn",
        "dec:idea-withdrawn",
    ]);
    let found = accepted_unscheduled(&design, &told, usize::MAX, Until::none())
        .unwrap()
        .unwrap();
    assert_eq!(named(&found.items), LISTED);
    assert_eq!(design.counter().get(ReadKind::RecordsByProperty), 4);
    assert_eq!(design.counter().get(ReadKind::RecordsOfType), 0);
    assert_eq!(design.counter().get(ReadKind::LinksOfType), 0);
}

// =================================================================================================================
// The call's time, and a read that fails
// =================================================================================================================

#[test]
fn when_the_calls_time_is_used_the_answer_says_so_and_counts_nothing() {
    let design = the_design();
    let used = Until(Some(Instant::now()));
    let found = accepted_unscheduled(&design, &kept(&design), usize::MAX, used)
        .unwrap()
        .expect("an open increment");
    assert_eq!(
        found,
        AcceptedUnscheduled {
            count: 0,
            items: Vec::new(),
            not_computed: true,
        }
    );
    // With nothing accepted there is nothing to look at, so the answer is whole whatever the time.
    let empty = epoch(StandInReader::new(), OPEN, Some("planned"));
    let found = accepted_unscheduled(&empty, &kept(&empty), usize::MAX, used)
        .unwrap()
        .unwrap();
    assert_eq!(found, AcceptedUnscheduled::default());
}

#[test]
fn a_read_that_fails_fails_the_reading_with_the_storage_failures_words() {
    let failing =
        || the_design().failing(ReadKind::LinksIn, Some(link::SATISFIES), "the disk is gone");
    let design = failing();
    let whole = accepted_unscheduled(&design, &kept(&design), usize::MAX, Until::none());
    assert!(
        whole
            .as_ref()
            .is_err_and(|e| e.to_string().contains("the disk is gone")),
        "{whole:?}"
    );
    let design = failing();
    let one_by_one = unscheduled_among(
        &design,
        &pairs(&[("Requirement", "req:bare")]),
        &open_increments(&[OPEN]),
    );
    assert!(
        one_by_one
            .as_ref()
            .is_err_and(|e| e.to_string().contains("the disk is gone")),
        "{one_by_one:?}"
    );
}
