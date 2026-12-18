//! What stands unanswered behind a source, on stand-ins: the reading of step 1 of the increment "a change leaves
//! something owed" (interface 6, section 3; detailed design 7, "What stands unanswered behind a source").
//!
//! One made-up design holds a record for each line of the reading's table. It is read two ways here, as the tools
//! read it: over the whole design, and one source at a time within an allowance. One test holds the two together.
//! The stand-in counts each ask, so what a reading costs is held ask by ask, and it holds whatever times it is
//! given, so no clock runs.
//!
//! The last part of the file holds step 2 of the increment: the two answers a person gives in words, each an
//! accepted acknowledgement under an id the reading makes, which the reading looks up and nothing marks.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

use checks::reports::behind::{
    Allowance, RecordedAnswer, Unanswered, item_answer_id, recorded_answer, sources_changed,
    unanswered_behind, unanswered_in_design, wording_only_answer_id,
};
use checks::{ChecksError, Until};
use graph::stand_in::StandInReader;
use graph::{Change, ChangeList, Properties, ReadKind, StampOrigin, Stamps, props};
use kinds::common::definitions::{DIRECT_THREAD, ThreadItem, ThreadRow, ThreadSource};
use schema::names::{link, record};
use views::stand_in::StandInKept;

/// What withdraws a record, as `kinds` hands it to `views` when a design is put together.
fn withdrawn_by() -> views::Withdrawn {
    kinds::common::definitions::view_definitions().withdrawn
}

/// A time `graph` writes: `n` seconds into one made-up minute.
fn at(n: u32) -> String {
    format!("2026-12-17T09:00:{n:02}.000000Z")
}

/// This design with one more record of `record_type`, whose words last changed at `words` and which last answered
/// at `answered`, each a count of seconds or none.
fn held(
    design: StandInReader,
    record_type: &str,
    id: &str,
    properties: Properties,
    words: Option<u32>,
    answered: Option<u32>,
) -> StandInReader {
    design.with_record(record_type, id, properties).with_stamps(
        record_type,
        id,
        Stamps {
            created: None,
            changed: None,
            words: words.map(at),
            answered: answered.map(at),
            origin: StampOrigin::Written,
        },
    )
}

/// A requirement at this status, whose words last changed at `words`.
fn requirement(design: StandInReader, id: &str, status: &str, words: Option<u32>) -> StandInReader {
    held(
        design,
        record::REQUIREMENT,
        id,
        props! {"name" => id, "status" => status},
        words,
        None,
    )
}

fn decision(design: StandInReader, id: &str, status: &str, words: Option<u32>) -> StandInReader {
    held(
        design,
        record::DECISION,
        id,
        props! {"name" => id, "status" => status},
        words,
        None,
    )
}

/// A function. It holds a words time of its own, which the reading never reads.
fn function(design: StandInReader, id: &str) -> StandInReader {
    held(
        design,
        record::CAPABILITY,
        id,
        props! {"name" => id, "status" => "realized"},
        Some(1),
        None,
    )
}

/// A file that last answered at `answered`.
fn file(design: StandInReader, id: &str, answered: Option<u32>) -> StandInReader {
    held(
        design,
        record::ARTIFACT,
        id,
        props! {"name" => id},
        Some(1),
        answered,
    )
}

/// A check at this status that last answered at `answered`.
fn check(design: StandInReader, id: &str, status: &str, answered: Option<u32>) -> StandInReader {
    held(
        design,
        record::VERIFICATION,
        id,
        props! {"name" => id, "status" => status},
        Some(1),
        answered,
    )
}

fn linked(design: StandInReader, link_type: &str, from: &str, to: &str) -> StandInReader {
    design.with_link(link_type, from, to, Properties::new())
}

/// The made-up design: one record for each line of the table. Every source's words last changed at second 10
/// unless its line says otherwise.
fn the_design() -> StandInReader {
    let mut d = StandInReader::new();

    // ---- behind a requirement
    d = requirement(d, "req:r", "accepted", Some(10));
    d = function(d, "cap:f");
    d = linked(d, link::SATISFIES, "cap:f", "req:r");
    // A file of the function: answered later, at the same instant, earlier, and never.
    for (id, answered) in [
        ("art:late", Some(20)),
        ("art:tie", Some(10)),
        ("art:early", Some(5)),
        ("art:never", None),
    ] {
        d = file(d, id, answered);
        d = linked(d, link::REALIZES, id, "cap:f");
    }
    // A check on the function, on a file of it, and drawn straight to the requirement; one that ran since.
    d = check(d, "ver:on-function", "planned", None);
    d = linked(d, link::VERIFIES, "ver:on-function", "cap:f");
    d = check(d, "ver:on-file", "passing", Some(9));
    d = linked(d, link::VERIFIES, "ver:on-file", "art:late");
    d = check(d, "ver:straight", "failing", None);
    d = linked(d, link::VERIFIES, "ver:straight", "req:r");
    d = check(d, "ver:ran", "passing", Some(11));
    d = linked(d, link::VERIFIES, "ver:ran", "cap:f");
    // A check that was replaced, a file that was withdrawn, and a file behind a withdrawn function: no items.
    d = check(d, "ver:superseded", "superseded", None);
    d = linked(d, link::VERIFIES, "ver:superseded", "cap:f");
    d = file(d, "art:withdrawn", None);
    d = linked(d, link::REALIZES, "art:withdrawn", "cap:f");
    d = function(d, "cap:withdrawn");
    d = linked(d, link::SATISFIES, "cap:withdrawn", "req:r");
    d = file(d, "art:behind-withdrawn", None);
    d = linked(d, link::REALIZES, "art:behind-withdrawn", "cap:withdrawn");
    // A function with no file, and a link left from a file the design does not hold.
    d = function(d, "cap:bare");
    d = linked(d, link::SATISFIES, "cap:bare", "req:r");
    d = linked(d, link::REALIZES, "art:gone", "cap:f");
    // A file that documents the requirement itself: behind it, by the direct hop. One that documented it and
    // answered since.
    d = file(d, "art:doc", None);
    d = linked(d, link::DOCUMENTS, "art:doc", "req:r");
    d = file(d, "art:doc-kept-up", Some(12));
    d = linked(d, link::DOCUMENTS, "art:doc-kept-up", "req:r");
    // A file that specifies the function and one that documents it, the file a check is written in, and a file a
    // check's run leaves: not the direct hop, and not behind the requirement.
    d = file(d, "art:spec-of-function", None);
    d = linked(d, link::SPECIFIES, "art:spec-of-function", "cap:f");
    d = file(d, "art:doc-of-function", None);
    d = linked(d, link::DOCUMENTS, "art:doc-of-function", "cap:f");
    d = file(d, "art:test", None);
    d = linked(d, link::IMPLEMENTS, "art:test", "ver:ran");
    d = file(d, "art:left-by-a-run", None);
    d = linked(d, link::PRODUCES, "ver:straight", "art:left-by-a-run");

    // ---- a requirement by its standing: each has one function with one file that never answered
    for (id, status, words) in [
        ("req:untimed", "accepted", None),
        ("req:dropped", "dropped", Some(10)),
        ("req:proposed", "proposed", Some(10)),
        ("req:deferred", "deferred", Some(10)),
        ("req:met", "met", Some(10)),
        ("req:withdrawn", "accepted", Some(10)),
    ] {
        let name = id.trim_start_matches("req:");
        d = requirement(d, id, status, words);
        d = function(d, &format!("cap:of-{name}"));
        d = linked(d, link::SATISFIES, &format!("cap:of-{name}"), id);
        d = file(d, &format!("art:of-{name}"), None);
        d = linked(
            d,
            link::REALIZES,
            &format!("art:of-{name}"),
            &format!("cap:of-{name}"),
        );
    }

    // ---- behind a decision
    d = decision(d, "dec:accepted", "accepted", Some(10));
    // It governs a file and a check themselves, a function, and a requirement.
    d = file(d, "art:governed", None);
    d = check(d, "ver:governed", "planned", None);
    d = check(d, "ver:on-governed-file", "planned", None);
    d = linked(d, link::VERIFIES, "ver:on-governed-file", "art:governed");
    d = function(d, "cap:governed");
    d = file(d, "art:of-governed", Some(3));
    d = linked(d, link::REALIZES, "art:of-governed", "cap:governed");
    d = check(d, "ver:of-governed", "planned", None);
    d = linked(d, link::VERIFIES, "ver:of-governed", "cap:governed");
    d = check(d, "ver:on-file-of-governed", "planned", None);
    d = linked(
        d,
        link::VERIFIES,
        "ver:on-file-of-governed",
        "art:of-governed",
    );
    d = requirement(d, "req:governed", "accepted", None);
    d = function(d, "cap:delivers-governed");
    d = linked(d, link::SATISFIES, "cap:delivers-governed", "req:governed");
    d = file(d, "art:far", None);
    d = linked(d, link::REALIZES, "art:far", "cap:delivers-governed");
    d = check(d, "ver:far", "planned", None);
    d = linked(d, link::VERIFIES, "ver:far", "cap:delivers-governed");
    d = check(d, "ver:far-on-file", "planned", None);
    d = linked(d, link::VERIFIES, "ver:far-on-file", "art:far");
    d = check(d, "ver:on-governed-requirement", "planned", None);
    d = linked(
        d,
        link::VERIFIES,
        "ver:on-governed-requirement",
        "req:governed",
    );
    for governed in [
        "art:governed",
        "ver:governed",
        "cap:governed",
        "req:governed",
    ] {
        d = linked(d, link::GOVERNED_BY, governed, "dec:accepted");
    }
    // A file that documents the decision itself is behind it; one that documents the requirement it governs is
    // behind that requirement and not behind the decision.
    d = file(d, "art:doc-of-decision", None);
    d = linked(d, link::DOCUMENTS, "art:doc-of-decision", "dec:accepted");
    d = file(d, "art:doc-of-governed", None);
    d = linked(d, link::DOCUMENTS, "art:doc-of-governed", "req:governed");
    // A decision that is not accepted governs a file that never answered.
    for status in [
        "proposed",
        "deferred",
        "contested",
        "superseded",
        "rejected",
    ] {
        let id = format!("dec:{status}");
        d = decision(d, &id, status, Some(10));
        d = file(d, &format!("art:under-{status}"), None);
        d = linked(d, link::GOVERNED_BY, &format!("art:under-{status}"), &id);
    }
    // An acknowledging decision is accepted and is drawn to as a governing one is.
    d = decision(d, "decision:ack:unrealized:cap:f", "accepted", Some(10));
    d = file(d, "art:acknowledged", None);
    d = linked(
        d,
        link::GOVERNED_BY,
        "art:acknowledged",
        "decision:ack:unrealized:cap:f",
    );

    // ---- behind an interface
    d = held(
        d,
        record::INTERFACE,
        "if:i",
        props! {"name" => "if:i"},
        Some(10),
        None,
    );
    for (part, by) in [
        ("comp:provides", link::PROVIDES),
        ("comp:consumes", link::CONSUMES),
    ] {
        d = held(
            d,
            record::COMPONENT,
            part,
            props! {"name" => part},
            Some(1),
            None,
        );
        d = linked(d, by, part, "if:i");
    }
    d = file(d, "art:of-interface", None);
    d = linked(d, link::REALIZES, "art:of-interface", "if:i");
    d = check(d, "ver:of-interface", "planned", None);
    d = linked(d, link::VERIFIES, "ver:of-interface", "if:i");
    d = check(d, "ver:on-file-of-interface", "planned", Some(10));
    d = linked(
        d,
        link::VERIFIES,
        "ver:on-file-of-interface",
        "art:of-interface",
    );
    d = file(d, "art:of-provider", None);
    d = linked(d, link::REALIZES, "art:of-provider", "comp:provides");
    d = check(d, "ver:on-file-of-provider", "planned", None);
    d = linked(
        d,
        link::VERIFIES,
        "ver:on-file-of-provider",
        "art:of-provider",
    );
    d = check(d, "ver:of-consumer", "planned", None);
    d = linked(d, link::VERIFIES, "ver:of-consumer", "comp:consumes");
    d = file(d, "art:of-consumer", Some(30));
    d = linked(d, link::REALIZES, "art:of-consumer", "comp:consumes");
    // A file that documents the interface itself and one that specifies it are behind it; a file that specifies a
    // part at one end is not.
    d = file(d, "art:doc-of-interface", None);
    d = linked(d, link::DOCUMENTS, "art:doc-of-interface", "if:i");
    d = file(d, "art:spec-of-interface", Some(2));
    d = linked(d, link::SPECIFIES, "art:spec-of-interface", "if:i");
    d = file(d, "art:spec-of-part", None);
    d = linked(d, link::SPECIFIES, "art:spec-of-part", "comp:provides");
    // A function given to a part, with a file: the thread does not go from a part to its functions.
    d = function(d, "cap:allocated");
    d = linked(d, link::ALLOCATED_TO, "cap:allocated", "comp:provides");
    d = file(d, "art:of-allocated", None);
    d = linked(d, link::REALIZES, "art:of-allocated", "cap:allocated");

    // ---- what withdraws: an accepted decision that holds no words time, so it is no source itself
    d = decision(d, "dec:withdraws", "accepted", None);
    for gone in ["art:withdrawn", "cap:withdrawn", "req:withdrawn"] {
        d = linked(d, link::OBSOLETES, "dec:withdraws", gone);
    }
    d
}

/// What the table says the whole design reads: each source with at least one item, and its items in order.
fn the_table() -> Vec<(&'static str, Vec<&'static str>)> {
    vec![
        (
            "req:r",
            vec![
                "art:doc",
                "art:early",
                "art:never",
                "art:tie",
                "ver:on-file",
                "ver:on-function",
                "ver:straight",
            ],
        ),
        ("req:deferred", vec!["art:of-deferred"]),
        ("req:met", vec!["art:of-met"]),
        ("req:proposed", vec!["art:of-proposed"]),
        (
            "dec:accepted",
            vec![
                "art:doc-of-decision",
                "art:far",
                "art:governed",
                "art:of-governed",
                "ver:far",
                "ver:far-on-file",
                "ver:governed",
                "ver:of-governed",
                "ver:on-file-of-governed",
                "ver:on-governed-file",
                "ver:on-governed-requirement",
            ],
        ),
        (
            "if:i",
            vec![
                "art:doc-of-interface",
                "art:of-interface",
                "art:of-provider",
                "art:spec-of-interface",
                "ver:of-consumer",
                "ver:of-interface",
                "ver:on-file-of-interface",
                "ver:on-file-of-provider",
            ],
        ),
    ]
}

/// A reading as the table writes one: each source's id with the ids of its items.
fn as_table(found: &[Unanswered]) -> Vec<(&str, Vec<&str>)> {
    found
        .iter()
        .map(|u| {
            (
                u.source.as_str(),
                u.items.iter().map(|i| i.id.as_str()).collect(),
            )
        })
        .collect()
}

/// The whole design read by `kinds`' table.
fn whole(design: &StandInReader) -> Arc<Vec<Unanswered>> {
    let kept = StandInKept::over(design).with_withdrawn_by(withdrawn_by());
    unanswered_in_design(design, &kept, &DIRECT_THREAD, Until::none()).unwrap()
}

/// One source read by `kinds`' table, within an allowance nothing here comes near.
fn one(design: &StandInReader, source_type: &str, id: &str) -> Option<Unanswered> {
    unanswered_behind(
        design,
        &withdrawn_by(),
        &DIRECT_THREAD,
        source_type,
        id,
        &mut Allowance::of(usize::MAX),
    )
    .unwrap()
}

/// The source `id`, a requirement, read within an allowance of this many stored items: what was found, and what
/// is left of the allowance afterwards.
fn within(design: &StandInReader, id: &str, stored_items: usize) -> (Option<Unanswered>, usize) {
    let mut allowance = Allowance::of(stored_items);
    let found = unanswered_behind(
        design,
        &withdrawn_by(),
        &DIRECT_THREAD,
        record::REQUIREMENT,
        id,
        &mut allowance,
    )
    .unwrap();
    (found, allowance.left())
}

/// The whole design is read as the table says, source by source and item by item. The sources come in the order
/// of the kinds of source and then of id, a source with nothing unanswered behind it is not there, only a file and
/// a check is ever listed, and each item says when it last answered.
#[test]
fn each_line_of_the_table_is_read_as_the_table_says() {
    let design = the_design();
    let found = whole(&design);
    let mut expected = the_table();
    // Requirements first, in order of id, then decisions, then interfaces.
    expected[..4].sort();
    assert_eq!(as_table(&found), expected);
    for unanswered in found.iter() {
        assert_eq!(unanswered.words, at(10), "{}", unanswered.source);
        assert!(!unanswered.more);
        for item in &unanswered.items {
            assert!(
                [record::ARTIFACT, record::VERIFICATION].contains(&item.record_type.as_str()),
                "{} is a file or a check",
                item.id
            );
        }
    }
    let behind_r = &found.iter().find(|u| u.source == "req:r").unwrap().items;
    let answered: BTreeMap<&str, Option<String>> = behind_r
        .iter()
        .map(|i| (i.id.as_str(), i.answered.clone()))
        .collect();
    assert_eq!(answered["art:tie"], Some(at(10)));
    assert_eq!(answered["art:early"], Some(at(5)));
    assert_eq!(answered["art:never"], None);
    assert_eq!(answered["ver:on-file"], Some(at(9)));
}

/// The rule itself, on one file behind one requirement: unanswered when it never answered, when it answered before
/// the words changed and when it answered at the same instant; answered one microsecond later.
#[test]
fn a_tie_reads_unanswered_and_one_microsecond_later_does_not() {
    let words = "2026-12-17T09:00:10.000000Z";
    for (answered, unanswered) in [
        (None, true),
        (Some("2026-12-17T09:00:09.999999Z"), true),
        (Some(words), true),
        (Some("2026-12-17T09:00:10.000001Z"), false),
        (Some("2027-01-01T00:00:00.000000Z"), false),
    ] {
        let stamps = |words: Option<&str>, answered: Option<&str>| Stamps {
            created: None,
            changed: None,
            words: words.map(str::to_string),
            answered: answered.map(str::to_string),
            origin: StampOrigin::Written,
        };
        let design = StandInReader::new()
            .with_record(
                record::REQUIREMENT,
                "req:r",
                props! {"status" => "accepted"},
            )
            .with_stamps(record::REQUIREMENT, "req:r", stamps(Some(words), None))
            .with_record(record::CAPABILITY, "cap:f", Properties::new())
            .with_link(link::SATISFIES, "cap:f", "req:r", Properties::new())
            .with_record(record::ARTIFACT, "art:a", Properties::new())
            .with_stamps(record::ARTIFACT, "art:a", stamps(None, answered))
            .with_link(link::REALIZES, "art:a", "cap:f", Properties::new());
        let found = one(&design, record::REQUIREMENT, "req:r");
        assert_eq!(found.is_some(), unanswered, "{answered:?}");
        assert_eq!(
            whole(&design).len(),
            usize::from(unanswered),
            "{answered:?}"
        );
    }
}

/// A source that holds no words time has nothing unanswered behind it, whatever stands there, and costs the one
/// ask for its times. So does an id the design does not hold, and a type the table names no source of costs
/// nothing.
#[test]
fn a_source_with_no_words_time_has_nothing_behind_it_and_costs_one_ask() {
    for id in ["req:untimed", "req:no-such"] {
        let design = the_design();
        assert_eq!(one(&design, record::REQUIREMENT, id), None, "{id}");
        assert_eq!(design.counter().get(ReadKind::Stamps), 1, "{id}");
        assert_eq!(design.counter().total(), 1, "{id}");
    }
    let design = the_design();
    assert_eq!(one(&design, record::CAPABILITY, "cap:f"), None);
    assert_eq!(one(&design, record::ARTIFACT, "art:never"), None);
    // An acknowledging decision is told by its id, before anything is read.
    assert_eq!(
        one(&design, record::DECISION, "decision:ack:unrealized:cap:f"),
        None
    );
    assert_eq!(design.counter().total(), 0);
}

/// Read one source at a time, the design answers what the whole reading answers: the same sources, each
/// with the same items. Here what withdraws is read from each record's own links, and there from the kept set.
#[test]
fn the_whole_design_and_one_source_at_a_time_answer_alike() {
    let design = the_design();
    let found = whole(&design);
    let mut one_at_a_time = Vec::new();
    for source in &DIRECT_THREAD {
        let ids: Vec<String> = graph::Reader::records_of_type(&design, source.record_type)
            .unwrap()
            .map(|r| r.unwrap().id)
            .collect();
        for id in ids {
            one_at_a_time.extend(one(&design, source.record_type, &id));
        }
    }
    assert_eq!(one_at_a_time, *found);
    assert_eq!(one_at_a_time.len(), the_table().len());
}

/// A decision is a source only while it is accepted, a requirement at every standing but dropped, and a record an
/// accepted decision withdrew is none: the same file behind each, read one source at a time.
#[test]
fn a_source_is_read_by_its_standing() {
    let design = the_design();
    for status in [
        "proposed",
        "deferred",
        "contested",
        "superseded",
        "rejected",
    ] {
        assert_eq!(
            one(&design, record::DECISION, &format!("dec:{status}")),
            None,
            "{status}"
        );
    }
    for (id, is_source) in [
        ("req:proposed", true),
        ("req:deferred", true),
        ("req:met", true),
        ("req:dropped", false),
        ("req:withdrawn", false),
    ] {
        assert_eq!(
            one(&design, record::REQUIREMENT, id).is_some(),
            is_source,
            "{id}"
        );
    }
    // The same decision, accepted: the file it governs is unanswered behind it.
    let accepted = decision(the_design(), "dec:rejected", "accepted", Some(10));
    let found = one(&accepted, record::DECISION, "dec:rejected").unwrap();
    assert_eq!(
        as_table(&[found]),
        [("dec:rejected", vec!["art:under-rejected"])]
    );
}

/// One file behind two requirements is read against each requirement's own words time: unanswered behind the one
/// whose words changed after it answered, and not behind the other.
#[test]
fn an_item_behind_two_sources_is_read_against_each_sources_own_time() {
    let mut d = StandInReader::new();
    d = requirement(d, "req:before", "accepted", Some(10));
    d = requirement(d, "req:after", "accepted", Some(20));
    d = function(d, "cap:f");
    d = linked(d, link::SATISFIES, "cap:f", "req:before");
    d = linked(d, link::SATISFIES, "cap:f", "req:after");
    d = file(d, "art:a", Some(15));
    d = linked(d, link::REALIZES, "art:a", "cap:f");
    assert_eq!(as_table(&whole(&d)), [("req:after", vec!["art:a"])]);
    assert_eq!(whole(&d)[0].words, at(20));
}

/// A requirement with `functions` functions, each with one file that never answered.
fn wide(functions: usize) -> StandInReader {
    let mut d = requirement(StandInReader::new(), "req:wide", "accepted", Some(10));
    for n in 0..functions {
        let (function_id, file_id) = (format!("cap:{n:03}"), format!("art:{n:03}"));
        d = function(d, &function_id);
        d = linked(d, link::SATISFIES, &function_id, "req:wide");
        d = file(d, &file_id, None);
        d = linked(d, link::REALIZES, &file_id, &function_id);
    }
    d
}

/// The walk for one source reads no more stored items than its allowance holds, counted as the store counts them:
/// one for a record or its times that is there, none for one that is not, and one for each far end of a link. It
/// makes no ask whose most it could not pay for, says `more` where that ended it, hands back what is left, and
/// makes the same asks whether ten functions stand behind the source or a hundred.
#[test]
fn the_walk_for_one_source_ends_where_its_allowance_does_and_says_more() {
    let read = |design: &StandInReader, stored_items: usize| {
        let (found, left) = within(design, "req:wide", stored_items);
        let found = found.unwrap();
        (found.items.len(), found.more, left)
    };
    // Five functions with a file each cost the source's times and its record, the five functions' ends, each
    // function's one file's end and each file's times: 2 + 3 * 5. One item more is what it takes to learn that
    // nothing else is there, since an ask that finds nothing could have found one.
    assert_eq!(read(&wide(5), 18), (5, false, 1));
    // With one fewer the fifth file's times are read, and then whether it is withdrawn cannot be asked: an ask is
    // made only with one stored item left to pay for it, even one that finds nothing. So it is not listed.
    assert_eq!(read(&wide(5), 17), (4, true, 0));
    assert_eq!(read(&wide(5), 1_000), (5, false, 1_000 - 17));
    // With 16, the fifth function's file is passed over as the one key that says there is more, and its
    // times are not read.
    let (found, left) = within(&wide(5), "req:wide", 16);
    let found = found.unwrap();
    assert_eq!((found.items.len(), found.more, left), (4, true, 0));
    assert_eq!(
        found
            .items
            .iter()
            .map(|i| i.id.as_str())
            .collect::<Vec<_>>(),
        ["art:000", "art:001", "art:002", "art:003"]
    );
    // Ended before the first item, the source is answered with no item and more to read: after its times alone,
    // and after the first three of its functions' ends.
    assert_eq!(read(&wide(5), 1), (0, true, 0));
    assert_eq!(read(&wide(5), 3), (0, true, 0));
    // With nothing left it reads nothing and answers nothing: the caller says the source was not read.
    let design = wide(5);
    assert_eq!(within(&design, "req:wide", 0), (None, 0));
    assert_eq!(design.counter().total(), 0);

    // The asks are held by the allowance: the same behind ten functions and behind a hundred.
    let asks = |functions: usize| {
        let design = wide(functions);
        assert_eq!(read(&design, 12), (0, true, 0));
        let counter = design.counter();
        (
            counter.get(ReadKind::Stamps),
            counter.get(ReadKind::Record),
            counter.get(ReadKind::LinksIn),
            counter.total(),
        )
    };
    assert_eq!(asks(10), asks(100));
    // The source's times and its record. Then the ends into the source, four times: what withdraws it, the checks
    // drawn to it, the files that document it, and the functions that deliver it, of which nine are taken and one
    // more passed over. Nothing is left to ask a function with.
    assert_eq!(asks(10), (1, 1, 4, 6));
}

/// One allowance handed on from source to source holds the readings of one write together: what the first leaves
/// is what the second may read.
#[test]
fn one_allowance_is_handed_on_from_source_to_source() {
    let design = two_sources(10);
    let mut allowance = Allowance::of(40);
    let mut read = |id: &str| {
        let found = unanswered_behind(
            &design,
            &withdrawn_by(),
            &DIRECT_THREAD,
            record::REQUIREMENT,
            id,
            &mut allowance,
        )
        .unwrap()
        .unwrap();
        (found.items.len(), found.more, allowance.left())
    };
    // The first source: its times and record, the check drawn straight to it with its times and standing, the
    // function, its two files with their times, and its check with its times and standing: 2 + 3 + 1 + 4 + 3.
    assert_eq!(read("req:r"), (4, false, 40 - 13));
    // The second: its times and record, the function, its two files and its check, as before: 2 + 1 + 4 + 3.
    assert_eq!(read("req:other"), (3, false, 40 - 13 - 10));
}

/// In one reading of the whole design the links into a record are asked once for each link type, however many
/// sources and rows cross it, and a record's times once: ten requirements delivered by one function with one file.
#[test]
fn each_records_links_and_times_are_asked_once_in_a_reading() {
    let sources = 10;
    let mut d = StandInReader::new();
    d = function(d, "cap:f");
    d = file(d, "art:a", None);
    d = linked(d, link::REALIZES, "art:a", "cap:f");
    for n in 0..sources {
        let id = format!("req:{n}");
        d = requirement(d, &id, "accepted", Some(10));
        d = linked(d, link::SATISFIES, "cap:f", &id);
    }
    // Nothing is withdrawn and the stand-in is told so, so asking costs no read.
    let kept = StandInKept::over(&d);
    let found = unanswered_in_design(&d, &kept, &DIRECT_THREAD, Until::none()).unwrap();
    assert_eq!(found.len(), sources);
    let counter = d.counter();
    // One pass over the requirements and one over the interfaces; one ask of the index for accepted decisions.
    assert_eq!(counter.get(ReadKind::RecordsOfType), 2);
    assert_eq!(counter.get(ReadKind::RecordsByProperty), 1);
    // Each source's times, and the file's once.
    assert_eq!(counter.get(ReadKind::Stamps), sources as u64 + 1);
    // Into each source: the checks drawn to it, the files that document it, and the functions that deliver it.
    // Into the function, once: its files, and its checks. Into the file, once: its checks.
    assert_eq!(counter.get(ReadKind::LinksIn), 3 * sources as u64 + 3);
    // The answers in words, which are each source's own: one record asked for the source and one for the file
    // behind it.
    assert_eq!(counter.get(ReadKind::Record), 2 * sources as u64);
    assert_eq!(
        counter.total(),
        3 + (sources as u64 + 1) + (3 * sources as u64 + 3) + 2 * sources as u64
    );
}

/// The whole-design reading is kept with the view it was read from, through the trait the kept results are asked
/// by: a second ask reads nothing and answers the same result. A reading by another table is not answered from it.
#[test]
fn the_whole_reading_is_kept_for_its_view_and_a_second_ask_reads_nothing() {
    let design = the_design();
    let kept = StandInKept::over(&design).with_withdrawn_by(withdrawn_by());
    let first = unanswered_in_design(&design, &kept, &DIRECT_THREAD, Until::none()).unwrap();
    let read = design.counter().total();
    assert!(read > 0);
    let second = unanswered_in_design(&design, &kept, &DIRECT_THREAD, Until::none()).unwrap();
    assert!(Arc::ptr_eq(&first, &second));
    assert_eq!(design.counter().total(), read);
    // The same table handed as another slice is the same table.
    let copy = DIRECT_THREAD.to_vec();
    let third = unanswered_in_design(&design, &kept, &copy, Until::none()).unwrap();
    assert!(Arc::ptr_eq(&first, &third));
    // Requirements alone: read again, and what is kept stays what was kept first.
    let requirements_only = &DIRECT_THREAD[..1];
    let narrow = unanswered_in_design(&design, &kept, requirements_only, Until::none()).unwrap();
    assert!(design.counter().total() > read);
    assert_eq!(narrow.len(), 4);
    let again = unanswered_in_design(&design, &kept, &DIRECT_THREAD, Until::none()).unwrap();
    assert!(Arc::ptr_eq(&first, &again));
    // Other kept results over the same design hold nothing of it.
    let other = StandInKept::over(&design).with_withdrawn_by(withdrawn_by());
    let fresh = unanswered_in_design(&design, &other, &DIRECT_THREAD, Until::none()).unwrap();
    assert!(!Arc::ptr_eq(&first, &fresh));
    assert_eq!(first, fresh);
}

/// The reading names no record type and no link type of its own: handed a table of made-up types over a design of
/// made-up records, it reads that table. A wish is a source while it is `kept`; a proof answers, unless it is
/// `void`; a proof BACKS a step, and a step SERVES a wish.
#[test]
fn the_reading_follows_whatever_table_it_is_handed() {
    const A_PROOF: ThreadItem = ThreadItem {
        record_type: "Proof",
        never_while: &["void"],
    };
    let table = [ThreadSource {
        record_type: "Wish",
        property: "state",
        only_while: &["kept"],
        never_while: &[],
        rows: &[
            ThreadRow {
                item: A_PROOF,
                steps: &[&["BACKS"]],
            },
            ThreadRow {
                item: A_PROOF,
                steps: &[&["BACKS"], &["SERVES", "HELPS"]],
            },
        ],
    }];
    let mut d = StandInReader::new();
    d = held(
        d,
        "Wish",
        "wish:kept",
        props! {"state" => "kept"},
        Some(10),
        None,
    );
    d = held(
        d,
        "Wish",
        "wish:let-go",
        props! {"state" => "let go"},
        Some(10),
        None,
    );
    d = held(d, "Step", "step:one", Properties::new(), None, None);
    d = held(d, "Step", "step:two", Properties::new(), None, None);
    d = linked(d, "SERVES", "step:one", "wish:kept");
    d = linked(d, "HELPS", "step:two", "wish:kept");
    for (id, state, answered, to) in [
        ("proof:straight", "open", None, "wish:kept"),
        ("proof:of-one", "open", Some(4), "step:one"),
        ("proof:of-two", "open", None, "step:two"),
        ("proof:done", "open", Some(11), "step:one"),
        ("proof:void", "void", None, "step:one"),
        ("proof:of-let-go", "open", None, "wish:let-go"),
    ] {
        d = held(d, "Proof", id, props! {"state" => state}, None, answered);
        d = linked(d, "BACKS", id, to);
    }
    // A step is drawn BACKS to the wish as a proof is: it holds no record of the item's type, so it is no item.
    d = linked(d, "BACKS", "step:one", "wish:kept");
    let kept = StandInKept::over(&d);
    let found = unanswered_in_design(&d, &kept, &table, Until::none()).unwrap();
    assert_eq!(
        as_table(&found),
        [(
            "wish:kept",
            vec!["proof:of-one", "proof:of-two", "proof:straight"]
        )]
    );
    assert_eq!(found[0].source_type, "Wish");
    assert_eq!(found[0].items[0].record_type, "Proof");
    // By the real table the made-up design holds no source at all.
    let none = unanswered_in_design(&d, &StandInKept::over(&d), &DIRECT_THREAD, Until::none());
    assert!(none.unwrap().is_empty());
}

/// A read that fails fails the reading with the storage failure's words; a view that is stopped, or a call whose
/// time is used, fails it as stopped; and a reading that failed is not kept.
#[test]
fn a_read_that_fails_or_is_stopped_fails_the_reading_and_nothing_is_kept() {
    for (read, of) in [
        (ReadKind::RecordsOfType, record::REQUIREMENT),
        (ReadKind::RecordsByProperty, record::DECISION),
        (ReadKind::Stamps, record::REQUIREMENT),
        (ReadKind::Stamps, record::ARTIFACT),
        (ReadKind::LinksIn, link::SATISFIES),
        (ReadKind::Record, record::VERIFICATION),
    ] {
        let design = the_design().failing(read, Some(of), "the disk is gone");
        let kept = StandInKept::over(&design).with_withdrawn_by(withdrawn_by());
        let told = unanswered_in_design(&design, &kept, &DIRECT_THREAD, Until::none());
        assert!(
            told.as_ref()
                .is_err_and(|e| e.to_string().contains("the disk is gone")),
            "{read:?} {of}: {told:?}"
        );
    }
    // One source at a time, where what withdraws is read from each record's own links.
    for (read, of) in [
        (ReadKind::Stamps, record::REQUIREMENT),
        (ReadKind::Record, record::REQUIREMENT),
        (ReadKind::LinksIn, link::OBSOLETES),
        (ReadKind::LinksIn, link::REALIZES),
        // The answers in words are looked up as records of the acknowledging type.
        (ReadKind::Record, record::DECISION),
    ] {
        let design = the_design().failing(read, Some(of), "the disk is gone");
        let told = unanswered_behind(
            &design,
            &withdrawn_by(),
            &DIRECT_THREAD,
            record::REQUIREMENT,
            "req:r",
            &mut Allowance::of(25),
        );
        assert!(
            told.as_ref()
                .is_err_and(|e| e.to_string().contains("the disk is gone")),
            "{read:?} {of}: {told:?}"
        );
    }

    // The call's time is used before the first source: stopped, and the next ask reads the design.
    let design = the_design();
    let kept = StandInKept::over(&design).with_withdrawn_by(withdrawn_by());
    let late = unanswered_in_design(&design, &kept, &DIRECT_THREAD, Until(Some(Instant::now())));
    assert_eq!(late, Err(ChecksError::Stopped));
    let before = design.counter().total();
    let found = unanswered_in_design(&design, &kept, &DIRECT_THREAD, Until::none()).unwrap();
    assert!(design.counter().total() > before);
    assert_eq!(found.len(), the_table().len());

    // The view is stopped while it is read.
    let design = the_design();
    design.stop();
    let kept = StandInKept::over(&design);
    let stopped = unanswered_in_design(&design, &kept, &DIRECT_THREAD, Until::none());
    assert_eq!(stopped, Err(ChecksError::Stopped));
}

// =================================================================================================================
// Step 3: which records of a write's list of changes are sources to read
// =================================================================================================================

/// From a commit's list of changes, the sources to read are the records of a kind of source that the write
/// created, or changed in its words or in the standing a source is told by: the changed first, then the created,
/// each in the order of the list and once. A property that is neither, a record of no kind of source, a record
/// deleted, a link and an acknowledging decision name none, and nothing of the design is read for it.
#[test]
fn a_writes_sources_are_named_from_its_list_of_changes() {
    let design = StandInReader::new()
        .with_fulltext(record::REQUIREMENT, &["name", "statement"])
        .with_fulltext(record::DECISION, &["name", "decision", "rationale"])
        .with_fulltext(record::ARTIFACT, &["name"]);
    let created = |record_type: &str, id: &str| Change::RecordCreated {
        record_type: record_type.into(),
        id: id.into(),
    };
    let changed = |record_type: &str, id: &str, properties: &[&str]| Change::RecordChanged {
        record_type: record_type.into(),
        id: id.into(),
        properties: properties.iter().map(|p| p.to_string()).collect(),
    };
    let list = ChangeList {
        entries: vec![
            created(record::REQUIREMENT, "req:new"),
            changed(record::REQUIREMENT, "req:words", &["statement"]),
            // A property that is neither its words nor its standing.
            changed(record::REQUIREMENT, "req:priority", &["priority"]),
            // The standing a source is told by: a decision made accepted.
            changed(record::DECISION, "dec:accepted", &["status"]),
            created(record::DECISION, "decision:ack:0123456789abcdef"),
            created(record::ARTIFACT, "art:new"),
            changed(record::ARTIFACT, "art:renamed", &["name"]),
            Change::RecordDeleted {
                record_type: record::REQUIREMENT.into(),
                id: "req:gone".into(),
            },
            Change::LinkCreated {
                link_type: link::REALIZES.into(),
                from: "art:new".into(),
                to: "cap:f".into(),
            },
            // Changed twice over in one list: named once, among the changed.
            changed(record::REQUIREMENT, "req:new", &["name", "status"]),
            created(record::INTERFACE, "ifc:new"),
        ],
        ..ChangeList::default()
    };
    let named = sources_changed(&design, &DIRECT_THREAD, &list).unwrap();
    let named: Vec<(&str, &str)> = named
        .iter()
        .map(|(t, id)| (t.as_str(), id.as_str()))
        .collect();
    assert_eq!(
        named,
        [
            (record::REQUIREMENT, "req:words"),
            (record::DECISION, "dec:accepted"),
            (record::REQUIREMENT, "req:new"),
            (record::INTERFACE, "ifc:new"),
        ]
    );
    // Only the types' full-text property names were asked for, which are the schema's and read nothing.
    let counter = design.counter();
    assert_eq!(counter.total(), counter.get(ReadKind::FulltextProperties));
    assert!(
        sources_changed(&design, &DIRECT_THREAD, &ChangeList::default())
            .unwrap()
            .is_empty()
    );
}

// =================================================================================================================
// Step 2: the two answers a person gives in words
// =================================================================================================================

/// The id of the decision that acknowledges `gap_id`, as reflow2 makes it.
fn acknowledging(gap_id: &str) -> String {
    format!(
        "decision:ack:{}",
        gap_id
            .strip_prefix("gap:")
            .expect("an id made as a finding's is")
    )
}

/// This design with an acknowledgement under `gap_id`, its decision at this status.
fn answered_in_words(design: StandInReader, gap_id: &str, status: &str) -> StandInReader {
    decision(design, &acknowledging(gap_id), status, Some(30))
}

/// Two requirements delivered by one function, with two files and a check behind it and a check drawn straight to
/// the first. The first requirement's words last changed at `words`, the second's at second 10, and nothing behind
/// them has answered since.
fn two_sources(words: u32) -> StandInReader {
    let mut d = StandInReader::new();
    d = requirement(d, "req:r", "accepted", Some(words));
    d = requirement(d, "req:other", "accepted", Some(10));
    d = function(d, "cap:f");
    d = linked(d, link::SATISFIES, "cap:f", "req:r");
    d = linked(d, link::SATISFIES, "cap:f", "req:other");
    d = file(d, "art:a", None);
    d = linked(d, link::REALIZES, "art:a", "cap:f");
    d = file(d, "art:b", Some(5));
    d = linked(d, link::REALIZES, "art:b", "cap:f");
    d = check(d, "ver:on-function", "planned", None);
    d = linked(d, link::VERIFIES, "ver:on-function", "cap:f");
    d = check(d, "ver:straight", "planned", None);
    d = linked(d, link::VERIFIES, "ver:straight", "req:r");
    d
}

/// The ids listed behind `source` when the whole design is read, and when that source is read alone: the two must
/// agree.
fn listed(design: &StandInReader, source: &str) -> Vec<String> {
    let ids = |found: Option<&Unanswered>| -> Vec<String> {
        found
            .map(|u| u.items.iter().map(|i| i.id.clone()).collect())
            .unwrap_or_default()
    };
    let whole = whole(design);
    let in_whole = ids(whole.iter().find(|u| u.source == source));
    let alone = one(design, record::REQUIREMENT, source);
    assert_eq!(ids(alone.as_ref()), in_whole, "{source}");
    in_whole
}

/// Each row of the reading carries the id its answer is recorded under: an item's, made from the source, the item
/// and the source's words time, and the source's, made from the source and its words time. Each is made as a
/// finding's id is, and no two are alike.
#[test]
fn each_row_carries_the_id_its_answer_is_recorded_under() {
    let design = two_sources(10);
    let found = whole(&design);
    let mut ids = std::collections::BTreeSet::new();
    for unanswered in found.iter() {
        assert_eq!(
            unanswered.wording_only_gap_id,
            wording_only_answer_id(&unanswered.source, &unanswered.words)
        );
        assert!(ids.insert(unanswered.wording_only_gap_id.clone()));
        for item in &unanswered.items {
            assert_eq!(
                item.gap_id,
                item_answer_id(&unanswered.source, &item.id, &unanswered.words)
            );
            assert!(ids.insert(item.gap_id.clone()), "{}", item.gap_id);
        }
    }
    assert_eq!(ids.len(), 2 + 4 + 3);
    for id in &ids {
        let hex = id.strip_prefix("gap:").expect("`gap:` first");
        assert!(
            hex.len() == 16 && hex.chars().all(|c| c.is_ascii_hexdigit()),
            "{id}"
        );
    }
    // The id is of the pair, in that order, and of the time.
    assert_ne!(
        item_answer_id("req:r", "art:a", &at(10)),
        item_answer_id("art:a", "req:r", &at(10))
    );
    assert_ne!(
        item_answer_id("req:r", "art:a", &at(10)),
        item_answer_id("req:r", "art:a", &at(11))
    );
    assert_ne!(
        wording_only_answer_id("req:r", &at(10)),
        wording_only_answer_id("req:r", &at(11))
    );
}

/// "Looked at, no change needed" clears the one item behind the one source it was given for. The same item still
/// stands unanswered behind the other source, and the other items behind the first.
#[test]
fn looked_at_clears_one_item_behind_one_source_and_no_other() {
    let before = two_sources(10);
    assert_eq!(
        listed(&before, "req:r"),
        ["art:a", "art:b", "ver:on-function", "ver:straight"]
    );
    assert_eq!(
        listed(&before, "req:other"),
        ["art:a", "art:b", "ver:on-function"]
    );
    let design = answered_in_words(
        two_sources(10),
        &item_answer_id("req:r", "art:a", &at(10)),
        "accepted",
    );
    assert_eq!(
        listed(&design, "req:r"),
        ["art:b", "ver:on-function", "ver:straight"]
    );
    assert_eq!(
        listed(&design, "req:other"),
        ["art:a", "art:b", "ver:on-function"]
    );
    // The file's own times are as they were: nothing marked it.
    assert_eq!(
        graph::Reader::stamps(&design, record::ARTIFACT, "art:a")
            .unwrap()
            .unwrap()
            .answered,
        None
    );
    // Every item behind a source answered one by one: the source is no longer listed.
    let mut all = two_sources(10);
    for item in ["art:a", "art:b", "ver:on-function", "ver:straight"] {
        all = answered_in_words(all, &item_answer_id("req:r", item, &at(10)), "accepted");
    }
    assert!(listed(&all, "req:r").is_empty());
    assert_eq!(whole(&all).len(), 1);
}

/// "Wording only" clears every item behind the source until its words next change, a file drawn behind it
/// afterwards included; the other source is as it was.
#[test]
fn wording_only_clears_every_item_behind_the_source_and_a_file_drawn_later() {
    let answer = wording_only_answer_id("req:r", &at(10));
    let design = answered_in_words(two_sources(10), &answer, "accepted");
    assert!(listed(&design, "req:r").is_empty());
    assert_eq!(
        listed(&design, "req:other"),
        ["art:a", "art:b", "ver:on-function"]
    );
    // A file drawn behind the function afterwards, and a check drawn straight to the requirement.
    let mut later = answered_in_words(two_sources(10), &answer, "accepted");
    later = file(later, "art:new", None);
    later = linked(later, link::REALIZES, "art:new", "cap:f");
    later = check(later, "ver:new", "planned", None);
    later = linked(later, link::VERIFIES, "ver:new", "req:r");
    assert!(listed(&later, "req:r").is_empty());
    assert_eq!(
        listed(&later, "req:other"),
        ["art:a", "art:b", "art:new", "ver:on-function"]
    );
    // Within an allowance that reaches the answer it answers nothing too, whatever it left unread: the source's
    // times and record, the two checks drawn to it, the first one's times and standing, and the answer.
    assert_eq!(within(&later, "req:r", 7), (None, 0));
    // One that ends before the answer is read says only that there may be more.
    let (found, _) = within(&later, "req:r", 6);
    let found = found.unwrap();
    assert_eq!((found.items.len(), found.more), (0, true));
}

/// An answer holds for the words it was given on. With the source's words changed again the same decisions stand
/// in the design, nothing deleted, and everything behind the source reads unanswered: the reading looks for the
/// ids of the new time.
#[test]
fn an_answer_lapses_when_the_words_change_again_and_nothing_is_deleted() {
    let answers = [
        wording_only_answer_id("req:r", &at(10)),
        item_answer_id("req:r", "art:a", &at(10)),
    ];
    for answer in &answers {
        let given = answered_in_words(two_sources(10), answer, "accepted");
        assert!(!listed(&given, "req:r").contains(&"art:a".to_string()));
        // The words changed one second later.
        let after = answered_in_words(two_sources(11), answer, "accepted");
        assert_eq!(
            listed(&after, "req:r"),
            ["art:a", "art:b", "ver:on-function", "ver:straight"]
        );
        assert!(
            graph::Reader::record(&after, record::DECISION, &acknowledging(answer))
                .unwrap()
                .is_some()
        );
        // The same answer given again, on the new words, clears again.
        let renewed = if answer == &answers[0] {
            wording_only_answer_id("req:r", &at(11))
        } else {
            item_answer_id("req:r", "art:a", &at(11))
        };
        let again = answered_in_words(after, &renewed, "accepted");
        assert!(!listed(&again, "req:r").contains(&"art:a".to_string()));
    }
}

/// A decision that recorded an answer and is no longer accepted stops clearing.
#[test]
fn an_answer_whose_decision_is_no_longer_accepted_does_not_clear() {
    for status in [
        "proposed",
        "deferred",
        "contested",
        "superseded",
        "rejected",
    ] {
        for answer in [
            wording_only_answer_id("req:r", &at(10)),
            item_answer_id("req:r", "art:a", &at(10)),
        ] {
            let design = answered_in_words(two_sources(10), &answer, status);
            assert_eq!(
                listed(&design, "req:r"),
                ["art:a", "art:b", "ver:on-function", "ver:straight"],
                "{status}"
            );
        }
    }
}

/// What looking the answers up costs, counted: nothing for a source with nothing unanswered behind it; one record
/// for a source answered "wording only"; and otherwise one for the source and one for each item that would be
/// listed.
#[test]
fn the_answers_are_looked_up_only_for_what_would_be_listed() {
    let records = |design: &StandInReader| {
        let before = design.counter().get(ReadKind::Record);
        let found = one(design, record::REQUIREMENT, "req:r");
        (
            found.map_or(0, |u| u.items.len()),
            design.counter().get(ReadKind::Record) - before,
        )
    };
    // Everything behind the source answered after its words changed: the source's own record, for its standing.
    let mut clean = StandInReader::new();
    clean = requirement(clean, "req:r", "accepted", Some(10));
    clean = function(clean, "cap:f");
    clean = linked(clean, link::SATISFIES, "cap:f", "req:r");
    clean = file(clean, "art:a", Some(20));
    clean = linked(clean, link::REALIZES, "art:a", "cap:f");
    assert_eq!(records(&clean), (0, 1));
    // Four items unanswered, two of them checks whose standing is read: the source's record, one ask for "wording
    // only", four for the items, two for the checks.
    assert_eq!(records(&two_sources(10)), (4, 1 + 1 + 4 + 2));
    // One of the files answered in words: it is asked, and not listed.
    let one_answered = answered_in_words(
        two_sources(10),
        &item_answer_id("req:r", "art:a", &at(10)),
        "accepted",
    );
    assert_eq!(records(&one_answered), (3, 1 + 1 + 4 + 2));
    // "Wording only": the source's record, the standing of the first item that would be listed, which is a check,
    // the answer, and nothing after it.
    let all = answered_in_words(
        two_sources(10),
        &wording_only_answer_id("req:r", &at(10)),
        "accepted",
    );
    assert_eq!(records(&all), (0, 1 + 1 + 1));
}

/// An item answered in words is not listed, and its answer, a record that is there, costs the allowance one stored
/// item: four checks drawn straight to one requirement, and then with one of them answered.
#[test]
fn an_item_answered_in_words_is_not_listed_and_its_answer_costs_one_stored_item() {
    let four = || {
        let mut d = StandInReader::new();
        d = requirement(d, "req:r", "accepted", Some(10));
        for n in 0..4 {
            let id = format!("ver:{n}");
            d = check(d, &id, "planned", None);
            d = linked(d, link::VERIFIES, &id, "req:r");
        }
        d
    };
    let read = |design: &StandInReader| {
        let (found, left) = within(design, "req:r", 16);
        let found = found.unwrap();
        (
            found.items.iter().map(|i| i.id.clone()).collect::<Vec<_>>(),
            found.more,
            left,
        )
    };
    // The source's times and record, the four checks' ends, and each check's times and standing: 2 + 4 + 4 * 2.
    assert_eq!(
        read(&four()),
        (
            vec![
                "ver:0".to_string(),
                "ver:1".into(),
                "ver:2".into(),
                "ver:3".into()
            ],
            false,
            2
        )
    );
    let one_answered = answered_in_words(
        four(),
        &item_answer_id("req:r", "ver:0", &at(10)),
        "accepted",
    );
    assert_eq!(
        read(&one_answered),
        (
            vec!["ver:1".to_string(), "ver:2".into(), "ver:3".into()],
            false,
            1
        )
    );
}

/// The whole-design reading that is kept with its view leaves out what is answered in words, and is answered from
/// what is kept when asked again.
#[test]
fn the_kept_reading_leaves_out_what_is_answered_in_words() {
    let design = answered_in_words(
        answered_in_words(
            two_sources(10),
            &item_answer_id("req:other", "art:a", &at(10)),
            "accepted",
        ),
        &wording_only_answer_id("req:r", &at(10)),
        "accepted",
    );
    let kept = StandInKept::over(&design).with_withdrawn_by(withdrawn_by());
    let first = unanswered_in_design(&design, &kept, &DIRECT_THREAD, Until::none()).unwrap();
    assert_eq!(
        as_table(&first),
        [("req:other", vec!["art:b", "ver:on-function"])]
    );
    let read = design.counter().total();
    let second = unanswered_in_design(&design, &kept, &DIRECT_THREAD, Until::none()).unwrap();
    assert!(Arc::ptr_eq(&first, &second));
    assert_eq!(design.counter().total(), read);
}

/// An acknowledgement is told as one of the two answers from the id it was given under and the ids it names: the
/// source's "wording only" id with the source among them, or the id of an item behind it with both among them, as
/// the source's words now stand. Anything else is an acknowledgement like any other.
#[test]
fn an_acknowledgement_is_told_as_an_answer_from_its_id_and_the_ids_it_names() {
    let design = decision(
        decision(
            requirement(two_sources(10), "req:dropped", "dropped", Some(10)),
            "dec:accepted",
            "accepted",
            Some(10),
        ),
        "dec:proposed",
        "proposed",
        Some(10),
    );
    let told = |gap_id: &str, affected: &[&str]| {
        let affected: Vec<String> = affected.iter().map(|id| id.to_string()).collect();
        recorded_answer(&design, &DIRECT_THREAD, gap_id, &affected).unwrap()
    };
    let answer = |source_type: &str, source: &str, item: Option<&str>| {
        Some(RecordedAnswer {
            source_type: source_type.to_string(),
            source: source.to_string(),
            item: item.map(str::to_string),
            words: at(10),
        })
    };
    let all = wording_only_answer_id("req:r", &at(10));
    let item = item_answer_id("req:r", "art:a", &at(10));
    // The two answers, in the shape a caller sends them.
    assert_eq!(
        told(&all, &["req:r"]),
        answer(record::REQUIREMENT, "req:r", None)
    );
    assert_eq!(
        told(&item, &["art:a", "req:r"]),
        answer(record::REQUIREMENT, "req:r", Some("art:a"))
    );
    assert_eq!(
        told(&item, &["req:r", "art:a"]),
        answer(record::REQUIREMENT, "req:r", Some("art:a"))
    );
    // "Wording only" told with more ids named beside the source, and an id sent without `gap:`.
    assert_eq!(
        told(&all, &["art:a", "req:r"]),
        answer(record::REQUIREMENT, "req:r", None)
    );
    assert_eq!(
        told(all.strip_prefix("gap:").unwrap(), &["req:r"]),
        answer(record::REQUIREMENT, "req:r", None)
    );
    // A decision is a source while it is accepted.
    assert_eq!(
        told(
            &wording_only_answer_id("dec:accepted", &at(10)),
            &["dec:accepted"]
        ),
        answer(record::DECISION, "dec:accepted", None)
    );
    // None of these is an answer: the source is not named, or the item is not; the id was made for earlier words,
    // or for another source; the record is no source as it stands; the id is a finding's.
    for (gap_id, affected) in [
        (all.clone(), vec![]),
        (all.clone(), vec!["art:a"]),
        (item.clone(), vec!["req:r"]),
        (item.clone(), vec!["art:b", "req:r"]),
        (wording_only_answer_id("req:r", &at(9)), vec!["req:r"]),
        (
            item_answer_id("req:r", "art:a", &at(9)),
            vec!["art:a", "req:r"],
        ),
        (all.clone(), vec!["req:other"]),
        (
            wording_only_answer_id("req:dropped", &at(10)),
            vec!["req:dropped"],
        ),
        (
            wording_only_answer_id("dec:proposed", &at(10)),
            vec!["dec:proposed"],
        ),
        (wording_only_answer_id("cap:f", &at(1)), vec!["cap:f"]),
        ("gap:0a77650b58242054".to_string(), vec!["req:r", "art:a"]),
    ] {
        assert_eq!(told(&gap_id, &affected), None, "{gap_id} {affected:?}");
    }
    // With no id named nothing is read, and an acknowledging decision is never read as a source.
    let before = design.counter().total();
    assert_eq!(told(&all, &[]), None);
    assert_eq!(told(&all, &["decision:ack:0a77650b58242054"]), None);
    assert_eq!(design.counter().total(), before);
}
