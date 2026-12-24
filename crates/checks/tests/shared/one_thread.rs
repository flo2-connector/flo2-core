//! One requirement on its thread, on stand-ins, and every report that says how it reads, each held to the others:
//! for the tests of what no longer counts, `what_is_withdrawn_no_longer_counts.rs` and
//! `what_is_dropped_reads_as_withdrawn.rs`; and the small designs the other readings are asked of, for
//! `what_nobody_wants_is_in_no_report.rs` and `what_is_withdrawn_of_every_type_is_in_no_report.rs`.
#![allow(dead_code)]

use checks::defects::{self, Category, run_defects};
use checks::reports::arrival::{ArrivalDelta, ScheduleOutcome, arrival_delta, unfinished_items};
use checks::reports::closure::{ClosureLeg, closure_report};
use checks::reports::graph_report::{GraphReport, graph_report};
use checks::reports::increment::next_in_current;
use checks::reports::loop_status::{loop_status_for, open_increments};
use checks::reports::said_of_delivery::{Withdrawn, in_the_design};
use checks::{Finding, FindingName, Until, run_checks};
use graph::stand_in::StandInReader;
use graph::{Properties, props};
use schema::names::{link, record};
use views::stand_in::StandInKept;

pub const REQ: &str = "req:whole";

pub fn with(d: StandInReader, t: &str, from: &str, to: &str) -> StandInReader {
    d.with_link(t, from, to, props! {})
}

pub fn requirement(d: StandInReader, id: &str) -> StandInReader {
    d.with_record(record::REQUIREMENT, id, props! {"name" => id.to_string()})
}

/// `d` with a function that covers all of `req`, built by one file and covered by one passing check.
pub fn delivered(d: StandInReader, name: &str, req: &str) -> StandInReader {
    let [cap, art, ver] = ["cap", "art", "ver"].map(|kind| format!("{kind}:{name}"));
    let d = d
        .with_record(
            record::CAPABILITY,
            &cap,
            props! {"name" => name.to_string(), "status" => "realized"},
        )
        .with_record(
            record::ARTIFACT,
            &art,
            props! {"name" => name.to_string(), "audience" => "internal"},
        )
        .with_record(
            record::VERIFICATION,
            &ver,
            props! {"name" => name.to_string(), "status" => "passing"},
        )
        .with_link(link::SATISFIES, &cap, req, props! {"coverage" => "full"});
    let d = with(d, link::REALIZES, &art, &cap);
    with(d, link::VERIFIES, &ver, &cap)
}

pub fn scheduled(d: StandInReader, item: &str) -> StandInReader {
    d.with_link(
        link::SCHEDULED_FOR,
        item,
        "epoch:one",
        props! {"modality" => "required"},
    )
}

/// One open increment and the requirement scheduled for it.
pub fn design() -> StandInReader {
    let d = StandInReader::new()
        .with_record(
            record::DESIGN_EPOCH,
            "epoch:one",
            props! {"name" => "One", "status" => "planned"},
        )
        .with_record(record::PROJECT, "proj:p", props! {"name" => "P"})
        .with_record(record::CONTRIBUTOR, "who:ann", props! {"name" => "Ann"});
    scheduled(requirement(d, REQ), REQ)
}

/// The requirement split into these pieces, each delivered when it says so.
pub fn split(pieces: &[(&str, bool)]) -> StandInReader {
    let mut d = design();
    for (name, done) in pieces {
        let piece = format!("req:{name}");
        d = with(requirement(d, &piece), link::DECOMPOSES, &piece, REQ);
        if *done {
            d = delivered(d, name, &piece);
        }
    }
    d
}

/// `d` with these requirements marked `status`.
pub fn marked(mut d: StandInReader, ids: &[&str], status: &str) -> StandInReader {
    for id in ids {
        d = d.with_record(
            record::REQUIREMENT,
            id,
            props! {"name" => id.to_string(), "status" => status.to_string()},
        );
    }
    d
}

/// `d` with these withdrawn by an accepted decision, each by its own.
pub fn without(mut d: StandInReader, gone: &[&str]) -> StandInReader {
    for id in gone {
        let decision = format!("dec:no-{id}");
        d = d.with_record(
            record::DECISION,
            &decision,
            props! {"name" => "It goes", "status" => "accepted"},
        );
        d = with(d, link::OBSOLETES, &decision, id);
    }
    d
}

pub fn kept(d: &StandInReader) -> StandInKept<'_> {
    StandInKept::over(d)
        .with_withdrawn_by(kinds::common::definitions::view_definitions().withdrawn)
        .with_network(kinds::common::definitions::network_definition())
}

pub fn arrival(d: &StandInReader) -> ArrivalDelta {
    arrival_delta(d, &kept(d), record::DESIGN_EPOCH, "epoch:one").unwrap()
}

pub fn report(d: &StandInReader) -> GraphReport {
    graph_report(d, &kept(d)).unwrap()
}

pub fn findings(d: &StandInReader, name: FindingName) -> Vec<Finding> {
    let run = run_checks(d, &kept(d), checks::gaps::ALL, Until::none(), "detect_gaps").unwrap();
    let found = run.findings.into_iter();
    found.filter(|f| f.gap_source == name).collect()
}

/// How one scheduled item reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reads {
    Delivered,
    Outstanding,
    Withdrawn,
    Dropped,
}
pub use Reads::{Delivered, Outstanding};

/// How the one item scheduled for the increment reads, held to every reading of the increment: `arrival_delta`, the
/// open increments, what a close must answer for, and what is next.
pub fn item(d: &StandInReader, at: &str) -> Reads {
    let delta = arrival(d);
    assert_eq!(delta.items.len(), 1, "{at}: the item does not vanish");
    let one = &delta.items[0];
    let how = match (&one.outcome, one.withdrawn, one.dropped) {
        (ScheduleOutcome::Delivered, false, false) => Delivered,
        (ScheduleOutcome::Outstanding, false, false) => Outstanding,
        (ScheduleOutcome::Discontinued, true, false) => Reads::Withdrawn,
        (ScheduleOutcome::Discontinued, false, true) => Reads::Dropped,
        other => panic!("{at}: {other:?}"),
    };
    let n = |reads: Reads| usize::from(how == reads);
    assert_eq!(delta.missed_obligations.len(), n(Outstanding), "{at}");
    let gone = n(Reads::Withdrawn) + n(Reads::Dropped);
    assert_eq!(delta.required_count, 1 - gone, "{at}");
    assert_eq!(delta.ready_to_cut, how == Delivered, "{at}");
    for (words, reads) in [
        ("withdrawn by an accepted decision", Reads::Withdrawn),
        ("marked `dropped`", Reads::Dropped),
    ] {
        let mut notes = delta.notes.iter();
        let said = notes.any(|note| note.contains(words) && note.contains(&one.item_id));
        assert_eq!(said, how == reads, "{at}: {:?}", delta.notes);
    }

    let open = open_increments(d, &kept(d)).unwrap();
    let row = &open.increments[0];
    assert_eq!(
        (row.scheduled, row.delivered, row.withdrawn, row.dropped),
        (1, n(Delivered), n(Reads::Withdrawn), n(Reads::Dropped)),
        "{at}: the open increment"
    );
    let signal = match how {
        Delivered => &["done_but_not_closed"][..],
        Outstanding => &[],
        Reads::Withdrawn | Reads::Dropped => &["empty"],
    };
    assert_eq!(row.signals, signal, "{at}: the open increment");

    let counted = (
        n(Delivered),
        n(Reads::Withdrawn),
        n(Reads::Dropped),
        n(Outstanding),
    );
    let close = unfinished_items(d, "epoch:one").unwrap();
    assert_eq!(
        (
            close.delivered,
            close.withdrawn,
            close.dropped.len(),
            close.items.len()
        ),
        counted,
        "{at}: a close"
    );
    let next = next_in_current(d, &kept(d), Some("epoch:one"), 5).unwrap();
    let next = next.unwrap().scheduled.unwrap();
    assert_eq!(
        (
            next.delivered,
            next.withdrawn,
            next.dropped,
            next.unfinished
        ),
        counted,
        "{at}: what is next"
    );
    how
}

/// How the requirements read over the design, delivered of how many, held to the two reports that count them.
pub fn counted(d: &StandInReader, at: &str) -> (usize, usize) {
    let line = report(d).delivery;
    let line = line.map_or((0, 0), |l| (l.delivered, l.requirements));
    let closure = closure_report(d, &kept(d)).unwrap();
    let leg = &closure.legs[0];
    assert_eq!((leg.closed, leg.swept), line, "{at}: closure_report");
    line
}

/// The requirements the design's word is asked for, since they read delivered.
pub fn awaited(d: &StandInReader) -> Vec<String> {
    let of = loop_status_for(d, &kept(d), Some("who:ann"), Until::none()).unwrap();
    let rows = of.awaiting_word.into_iter();
    rows.map(|row| row.node_id).collect()
}

/// A requirement, and what of it was withdrawn, or dropped where it says so.
pub type Gone = (String, Vec<String>);

/// What the field `delivery_standing` says was withdrawn or dropped: what was needed, and what no longer is.
pub fn said(d: &StandInReader) -> (Vec<Gone>, Vec<Gone>) {
    let said = in_the_design(d, &kept(d), Until::none()).unwrap();
    let rows = |rows: &[Withdrawn]| {
        rows.iter()
            .map(|row| {
                let all = [
                    &row.functions,
                    &row.checks,
                    &row.files,
                    &row.parts,
                    &row.pieces,
                ];
                let all = all.into_iter().flatten().cloned();
                let dropped = row.dropped_pieces.iter().map(|id| format!("dropped {id}"));
                (row.requirement.clone(), all.chain(dropped).collect())
            })
            .collect()
    };
    (rows(&said.withdrawn), rows(&said.delivered_without))
}

pub fn row(requirement: &str, gone: &[&str]) -> Vec<Gone> {
    let gone = gone.iter().map(ToString::to_string).collect();
    vec![(requirement.to_string(), gone)]
}

pub fn new() -> StandInReader {
    StandInReader::new()
}

pub fn named(d: StandInReader, t: &str, id: &str, more: Properties) -> StandInReader {
    let mut properties = props! {"name" => id.to_string()};
    properties.extend(more);
    d.with_record(t, id, properties)
}

pub fn decision(d: StandInReader, id: &str, status: &str) -> StandInReader {
    named(
        d,
        record::DECISION,
        id,
        props! {"status" => status.to_string()},
    )
}

pub fn functions(mut d: StandInReader, ids: &[&str]) -> StandInReader {
    for id in ids {
        d = named(d, record::CAPABILITY, id, props! {});
    }
    d
}

pub fn parts(mut d: StandInReader, ids: &[&str]) -> StandInReader {
    for id in ids {
        d = named(d, record::COMPONENT, id, props! {});
    }
    d
}

/// `read` answers `stands` of the design as it is, and `gone` once `id` is withdrawn, or is dropped where it is a
/// requirement.
#[track_caller]
pub fn each<T: PartialEq + std::fmt::Debug>(
    build: impl Fn() -> StandInReader,
    id: &str,
    read: impl Fn(&StandInReader) -> T,
    stands: T,
    gone: T,
) {
    assert_eq!(read(&build()), stands, "{id} stands");
    assert_eq!(read(&without(build(), &[id])), gone, "{id} is withdrawn");
    if id.starts_with("req:") {
        let dropped = marked(build(), &[id], "dropped");
        assert_eq!(read(&dropped), gone, "{id} is dropped");
    }
}

/// How many findings of the name there are.
pub fn asked(name: FindingName) -> impl Fn(&StandInReader) -> usize {
    move |d| findings(d, name).len()
}

/// What the defects of the category are about.
pub fn broken(category: Category) -> impl Fn(&StandInReader) -> Vec<Vec<String>> {
    move |d| {
        let run = run_defects(d, &kept(d), defects::ALL, Until::none(), "loop_status").unwrap();
        let of = run.defects.into_iter().filter(|f| f.category == category);
        of.map(|f| f.affected_ids).collect()
    }
}

pub fn leg(d: &StandInReader, name: &str) -> ClosureLeg {
    let report = closure_report(d, &kept(d)).unwrap();
    report.legs.into_iter().find(|l| l.leg == name).unwrap()
}
