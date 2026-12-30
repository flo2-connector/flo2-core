//! `checks`' small designs and the reports that say how a requirement reads (`crates/checks/tests/shared/one_thread.rs`),
//! with how the same requirement reads as an item of an increment, in every reading of the increment: for the tests that
//! hold the two to one answer.
#![allow(dead_code, unused_imports)]

use graph::stand_in::StandInReader;
use planning::arrival::{ArrivalDelta, ScheduleOutcome};
use schema::names::record;

use crate::as_it_runs::*;

#[path = "../../../checks/tests/shared/one_thread.rs"]
mod of_checks;
pub use of_checks::*;

pub fn arrival(d: &StandInReader) -> ArrivalDelta {
    arrival_delta(d, &kept(d), record::DESIGN_EPOCH, "epoch:one").unwrap()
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
