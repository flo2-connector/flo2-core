//! A function marked `planned` is not built because the part it is allocated to is (the owner's word of 2026-12-28; interface
//! 10, sections 8 and 11; detailed design 7, "A function marked planned"), on stand-ins: which functions are counted and
//! which are asked about, that every report reads one as the others do, and what each answer makes of it.

use std::collections::BTreeSet;

use checks::reports::arrival::{ScheduleOutcome, arrival_delta, unfinished_items};
use checks::reports::closure::closure_report;
use checks::reports::graph_report::graph_report;
use checks::reports::loop_status::open_increments;
use checks::reports::said_of_delivery::{Planned, in_the_design, of_these, still_planned_answer};
use checks::reports::unscheduled::accepted_unscheduled;
use checks::{FindingName, Until, run_checks};
use graph::props;
use graph::stand_in::StandInReader;
use schema::names::{link, record};
use views::stand_in::StandInKept;

const REQ: &str = "req:warm";
const CAP: &str = "cap:heat";
const PART: &str = "cmp:boiler-room";

/// What stands behind the function: its status, and what it and its part show.
#[derive(Debug, Clone, Copy, Default)]
struct Of {
    status: Option<&'static str>,
    by_the_change: bool,
    own_file: bool,
    own_check: bool,
    part_file: bool,
    part_check: bool,
}

fn joined(d: StandInReader, t: &str, from: &str, to: &str) -> StandInReader {
    d.with_link(t, from, to, props! {})
}

/// A heating function in a boiler room, said to be all of the need for warmth, both scheduled for one increment.
fn design(of: Of) -> StandInReader {
    let mut function = props! {"name" => "Heat the hall"};
    if let Some(status) = of.status {
        function.extend(props! {"status" => status});
    }
    if of.by_the_change {
        function.extend(props! {"delivery" => "model"});
    }
    let mut d = StandInReader::new()
        .with_record(record::PROJECT, "proj:p", props! {"name" => "The hall"})
        .with_record(
            record::DESIGN_EPOCH,
            "epoch:one",
            props! {"name" => "One", "status" => "planned"},
        )
        .with_record(
            record::REQUIREMENT,
            REQ,
            props! {"name" => "The hall is warm", "status" => "accepted"},
        )
        .with_record(record::CAPABILITY, CAP, function)
        .with_record(
            record::COMPONENT,
            PART,
            props! {"name" => "The boiler room"},
        )
        .with_link(link::SATISFIES, CAP, REQ, props! {"coverage" => "full"});
    d = joined(d, link::ALLOCATED_TO, CAP, PART);
    for item in [REQ, CAP] {
        d = joined(d, link::SCHEDULED_FOR, item, "epoch:one");
    }
    for (is, id, t, kind, to) in [
        (
            of.own_file,
            "art:own",
            record::ARTIFACT,
            link::REALIZES,
            CAP,
        ),
        (
            of.part_file,
            "art:part",
            record::ARTIFACT,
            link::REALIZES,
            PART,
        ),
        (
            of.own_check,
            "ver:own",
            record::VERIFICATION,
            link::VERIFIES,
            CAP,
        ),
        (
            of.part_check,
            "ver:part",
            record::VERIFICATION,
            link::VERIFIES,
            PART,
        ),
    ] {
        if is {
            let held = props! {"name" => id, "status" => if t == record::VERIFICATION { "passing" } else { "realized" }};
            d = joined(d.with_record(t, id, held), kind, id, to);
        }
    }
    d
}

fn kept(d: &StandInReader) -> StandInKept<'_> {
    StandInKept::over(d)
        .with_withdrawn_by(kinds::common::definitions::withdrawn_definition())
        .with_network(kinds::common::definitions::network_definition())
}

fn asked(d: &StandInReader) -> Vec<Planned> {
    in_the_design(d, &kept(d), Until::none())
        .unwrap()
        .whether_built
        .clone()
}

/// Whether the function and the need read delivered, each report held to the others.
fn reads_delivered(d: &StandInReader, at: &str) -> bool {
    let kept = kept(d);
    let arrival = arrival_delta(d, &kept, record::DESIGN_EPOCH, "epoch:one").unwrap();
    let delivered: Vec<bool> = arrival
        .items
        .iter()
        .map(|i| i.outcome == ScheduleOutcome::Delivered)
        .collect();
    assert_eq!(delivered.len(), 2, "{at}");
    assert_eq!(
        delivered[0], delivered[1],
        "{at}: the function and the need"
    );
    let is = delivered[0];
    let n = if is { 2 } else { 0 };
    assert_eq!(
        unfinished_items(d, "epoch:one").unwrap().delivered,
        n,
        "{at}: a close"
    );
    let open = open_increments(d, &kept).unwrap();
    assert_eq!(open.increments[0].delivered, n, "{at}: the open increment");
    let report = graph_report(d, &kept).unwrap();
    assert_eq!(
        report.delivery.unwrap().delivered,
        usize::from(is),
        "{at}: graph_report"
    );
    let closure = closure_report(d, &kept).unwrap();
    assert_eq!(closure.legs[0].worst.is_none(), is, "{at}: closure_report");
    is
}

const BY_ITS_PART: Of = Of {
    status: Some("planned"),
    by_the_change: false,
    own_file: false,
    own_check: false,
    part_file: true,
    part_check: true,
};

/// Only a function marked `planned`, or with no status, that shows nothing of its own is left out and asked about; one with a
/// file or a check of its own, and one whose status says it is begun, reads as it did.
#[test]
fn what_a_part_shows_is_not_counted_for_a_function_that_says_it_is_planned() {
    let of = BY_ITS_PART;
    // Whether it reads delivered, and whether it is asked about.
    let table = [
        (of, false, true),
        (Of { status: None, ..of }, false, true),
        (
            Of {
                status: Some("in_progress"),
                ..of
            },
            true,
            false,
        ),
        (
            Of {
                status: Some("realized"),
                ..of
            },
            true,
            false,
        ),
        (
            Of {
                status: Some("verified"),
                ..of
            },
            true,
            false,
        ),
        (
            Of {
                own_file: true,
                ..of
            },
            true,
            false,
        ),
        (
            Of {
                own_check: true,
                ..of
            },
            true,
            false,
        ),
        (
            Of {
                own_file: true,
                own_check: true,
                part_file: false,
                part_check: false,
                ..of
            },
            true,
            false,
        ),
        // The part itself is not built and checked: nothing would have been counted, so nothing is asked.
        (
            Of {
                part_file: false,
                ..of
            },
            false,
            false,
        ),
        (
            Of {
                part_check: false,
                ..of
            },
            false,
            false,
        ),
    ];
    for (of, delivered, is_asked) in table {
        let (d, at) = (design(of), format!("{of:?}"));
        assert_eq!(reads_delivered(&d, &at), delivered, "{at}");
        assert_eq!(asked(&d).len(), usize::from(is_asked), "{at}");
        let close = unfinished_items(&d, "epoch:one").unwrap();
        let named: Vec<&str> = close
            .whether_built
            .values()
            .flatten()
            .map(String::as_str)
            .collect();
        let expected = if is_asked { vec![CAP, CAP] } else { vec![] };
        assert_eq!(named, expected, "{at}: a close");
    }
}

/// One that is delivered by the design change itself needs no file, of its part either.
#[test]
fn one_delivered_by_the_design_change_itself_is_asked_about_by_the_check_alone() {
    let of = Of {
        by_the_change: true,
        part_file: false,
        ..BY_ITS_PART
    };
    let outcome = |of: Of| {
        let d = design(of);
        let arrival = arrival_delta(&d, &kept(&d), record::DESIGN_EPOCH, "epoch:one").unwrap();
        let item = arrival.items.iter().find(|i| i.item_id == CAP).unwrap();
        (item.outcome == ScheduleOutcome::Delivered, asked(&d).len())
    };
    assert_eq!(outcome(of), (false, 1));
    assert_eq!(
        outcome(Of {
            status: Some("realized"),
            ..of
        }),
        (true, 0)
    );
}

/// The row names the function, its parts and the needs that wait on it; `graph_report` counts it apart from what is realized,
/// a part with a file and no check too; and the finding that nothing builds a function is not raised, for it is not known.
#[test]
fn it_is_named_with_what_waits_on_it_and_is_never_said_to_be_unbuilt() {
    let d = design(BY_ITS_PART);
    let row = asked(&d).remove(0);
    assert_eq!(
        (row.function.as_str(), row.name.as_deref(), row.name_cut),
        (CAP, Some("Heat the hall"), false)
    );
    assert_eq!(row.parts, BTreeSet::from([PART.to_string()]));
    assert_eq!(row.requirements, [REQ]);
    for (of, realized, apart) in [
        (BY_ITS_PART, 0, 1),
        (
            Of {
                part_check: false,
                ..BY_ITS_PART
            },
            0,
            1,
        ),
        (
            Of {
                status: Some("realized"),
                ..BY_ITS_PART
            },
            1,
            0,
        ),
        (
            Of {
                part_file: false,
                ..BY_ITS_PART
            },
            0,
            0,
        ),
    ] {
        let d = design(of);
        let line = graph_report(&d, &kept(&d)).unwrap().realization;
        assert_eq!(
            (
                line.realized,
                line.planned_with_a_built_part,
                line.built_but_unmodelled
            ),
            (realized, apart, 0),
            "{of:?}"
        );
    }
    let raised = run_checks(
        &d,
        &kept(&d),
        checks::gaps::ALL,
        Until::none(),
        "detect_gaps",
    )
    .unwrap();
    assert!(
        !raised
            .findings
            .iter()
            .any(|f| f.gap_source == FindingName::UnrealizedCapability)
    );
}

/// What is scheduled for a moment is asked about by the need alone, or by the function alone, once; and what lies outside
/// a part of the design is not said of that part.
#[test]
fn a_moment_and_a_part_of_the_design_say_what_is_theirs() {
    let d = design(BY_ITS_PART);
    for ids in [vec![REQ], vec![CAP], vec![REQ, CAP]] {
        let found = of_these(&d, &kept(&d), ids.iter().copied()).unwrap();
        assert_eq!(found.whether_built.len(), 1, "{ids:?}");
    }
    let whole = in_the_design(&d, &kept(&d), Until::none()).unwrap();
    for (id, n) in [(REQ, 1), (CAP, 1), (PART, 1), ("proj:p", 0)] {
        let region = BTreeSet::from([id.to_string()]);
        assert_eq!(whole.within(&region).whether_built.len(), n, "{id}");
    }
}

/// "It is still planned" is asked no more, and counts nothing; another part that comes to be built asks again. One that a
/// decision has withdrawn or parked is not asked about.
#[test]
fn an_answer_is_kept_until_another_part_is_built() {
    let accepted = |d: StandInReader, id: &str| {
        d.with_record(
            record::DECISION,
            id,
            props! {"name" => id, "status" => "accepted"},
        )
    };
    let row = asked(&design(BY_ITS_PART)).remove(0);
    let given = row.still_planned_id.replace("gap:", "decision:ack:");
    let answered = accepted(design(BY_ITS_PART), &given);
    assert!(asked(&answered).is_empty());
    assert!(!reads_delivered(&answered, "answered"));
    assert!(
        unfinished_items(&answered, "epoch:one")
            .unwrap()
            .whether_built
            .is_empty()
    );

    let ids = |ids: &[&str]| ids.iter().map(|id| (*id).to_string()).collect::<Vec<_>>();
    let told = |gap: &str, of: &[&str]| still_planned_answer(&answered, gap, &ids(of)).unwrap();
    assert_eq!(
        told(&row.still_planned_id, &[REQ, CAP]).as_deref(),
        Some(CAP)
    );
    assert_eq!(told(&row.still_planned_id, &[REQ]), None);
    assert_eq!(told("gap:0000000000000000", &[CAP]), None);

    let another = answered
        .with_record(record::COMPONENT, "cmp:roof", props! {"name" => "The roof"})
        .with_record(record::ARTIFACT, "art:roof", props! {"name" => "roof"});
    let another = joined(another, link::ALLOCATED_TO, CAP, "cmp:roof");
    let another = joined(another, link::REALIZES, "art:roof", "cmp:roof");
    assert_eq!(asked(&another).len(), 1);

    let withdrawn = accepted(design(BY_ITS_PART), "dec:no");
    let withdrawn = joined(withdrawn, link::OBSOLETES, "dec:no", CAP);
    assert!(asked(&withdrawn).is_empty());
    let parked = accepted(design(BY_ITS_PART), "dec:later").with_link(
        link::GOVERNED_BY,
        CAP,
        "dec:later",
        props! {"ruling" => "parks"},
    );
    assert!(asked(&parked).is_empty());
}

/// An accepted need that waits on the answer owes that answer and no place in an increment, itself or through what it was
/// split into; once the answer is "still planned" it is listed as scheduled for nothing.
#[test]
fn a_need_that_waits_on_the_answer_is_not_said_to_be_scheduled_for_nothing() {
    const WHOLE: &str = "req:comfort";
    let listed = |d: &StandInReader| -> Vec<String> {
        let found = accepted_unscheduled(d, &kept(d), usize::MAX, Until::none()).unwrap();
        let items = found.map(|found| found.items).unwrap_or_default();
        items.into_iter().map(|item| item.item_id).collect()
    };
    // The same design with nothing scheduled, and the need split off from a whole that is accepted too.
    let unscheduled = |of: Of| {
        let d = design(of)
            .without_link(link::SCHEDULED_FOR, REQ, "epoch:one")
            .without_link(link::SCHEDULED_FOR, CAP, "epoch:one")
            .with_record(
                record::REQUIREMENT,
                WHOLE,
                props! {"name" => "The hall is a comfort", "status" => "accepted"},
            );
        joined(d, link::DECOMPOSES, REQ, WHOLE)
    };
    let waits = unscheduled(BY_ITS_PART);
    assert_eq!(asked(&waits).len(), 1);
    assert_eq!(listed(&waits), Vec::<String>::new());

    let id = asked(&waits).remove(0).still_planned_id;
    let answered = waits.with_record(
        record::DECISION,
        &id.replace("gap:", "decision:ack:"),
        props! {"name" => "It is still planned", "status" => "accepted"},
    );
    assert_eq!(asked(&answered).len(), 0);
    assert_eq!(listed(&answered), vec![WHOLE.to_string(), REQ.to_string()]);

    let nothing_there = unscheduled(Of {
        status: Some("planned"),
        ..Of::default()
    });
    assert_eq!(
        listed(&nothing_there),
        vec![WHOLE.to_string(), REQ.to_string()]
    );
}
