//! What the tools ask of `planning`, as one trait ([`Plans`]), which [`Below`](super::Below) includes: every reading and
//! both writes of interface 18 that the tools make. A build without `planning` asks none of them.

use std::collections::BTreeSet;

use checks::{ChecksError, reports};
use graph::{Reader, Writer};
use kinds::{Refused, epoch};
use views::Kept;

/// What the tools ask of `planning`.
pub trait Plans {
    /// The delta for the moment `target_id`, a record of `target_type` the caller found (reflow2's `arrival_delta`,
    /// after its two refusals).
    fn arrival_delta(
        view: &dyn Reader,
        kept: &dyn Kept,
        target_type: &str,
        target_id: &str,
    ) -> Result<planning::arrival::ArrivalDelta, ChecksError>;

    /// What is scheduled for the increment `epoch_id` now and not finished (reflow2's `unfinished_items`).
    fn unfinished_items(
        view: &dyn Reader,
        epoch_id: &str,
    ) -> Result<planning::close::Unfinished, ChecksError>;

    /// Which increment is current on the design as `view` holds it.
    fn current_increment(
        view: &dyn Reader,
        sent: Option<&str>,
        held: Option<&str>,
    ) -> Result<planning::increment::Current, ChecksError>;

    /// Whether the design itself tells that the increment worked out is the one being worked on.
    fn increment_told_by_the_design(view: &dyn Reader, epoch_id: &str)
    -> Result<bool, ChecksError>;

    /// What is next in the current increment on the design as `view` holds it, or nothing where no increment is open.
    fn next_in_current(
        view: &dyn Reader,
        kept: &dyn Kept,
        held: Option<&str>,
        show: usize,
    ) -> Result<Option<planning::increment::NextInCurrent>, ChecksError>;

    /// The open increments among `open` that a write touched, by id.
    fn increments_touched(
        view: &dyn Reader,
        ids: &BTreeSet<String>,
        events: &BTreeSet<String>,
        open: &[checks::plans::Open],
    ) -> Result<BTreeSet<String>, ChecksError>;

    /// The open increments the radius of `radius` reaches on the design as `view` holds it, or nothing on a design
    /// with no open increment.
    fn increments_reached(
        view: &dyn Reader,
        kept: &dyn Kept,
        radius: &reports::propagate::BlastRadius,
    ) -> Result<Option<checks::plans::IncrementsReached>, ChecksError>;

    /// Each step of `ids`, for every open increment it is scheduled for, with what it is missing to read done.
    fn steps_read(
        view: &dyn Reader,
        ids: &[String],
    ) -> Result<Vec<planning::step::Step>, ChecksError>;

    /// The open steps the change `event` touches, but for the ones in `named`.
    fn steps_not_named(
        view: &dyn Reader,
        event: &str,
        named: &BTreeSet<String>,
    ) -> Result<Vec<planning::step::Step>, ChecksError>;

    /// The open increments among `ids` with nothing open left, each with how many of its steps are done.
    fn nothing_left(
        view: &dyn Reader,
        ids: &BTreeSet<String>,
    ) -> Result<Vec<(String, usize)>, ChecksError>;

    /// The increment `from`, when a session going on to `to` leaves it finished and not marked.
    fn left_unmarked(
        view: &dyn Reader,
        from: &str,
        to: &str,
    ) -> Result<Option<planning::leaving::Unmarked>, ChecksError>;

    /// What a write moved sooner, and what that asks for; `before` is the design as the write found it.
    fn moved_sooner(
        before: &dyn Reader,
        after: &dyn Reader,
        list: &graph::ChangeList,
    ) -> Result<Option<planning::sooner::Sooner>, ChecksError>;

    /// Every accepted requirement and idea of the design that is scheduled for nothing.
    fn accepted_unscheduled(
        view: &dyn Reader,
        kept: &dyn Kept,
        show: usize,
        until: checks::Until,
    ) -> Result<Option<planning::unscheduled::AcceptedUnscheduled>, ChecksError>;

    /// Which of the records a write left newly accepted are scheduled for nothing, in order of id.
    fn unscheduled_among(
        view: &dyn Reader,
        accepted: &[(String, String)],
        open: &[checks::plans::Open],
    ) -> Result<Vec<planning::unscheduled::UnscheduledItem>, ChecksError>;

    /// Close an increment, with what is unfinished in it.
    fn close_increment(
        batch: &mut dyn Writer,
        args: planning::close::CloseIncrement,
        unfinished: &planning::close::Unfinished,
    ) -> Result<planning::close::Closed, Refused>;

    /// Plan an increment and its steps.
    fn plan_epoch(
        batch: &mut dyn Writer,
        args: epoch::AddEpoch,
        nulled: &[String],
        steps: Vec<planning::plan::Step>,
    ) -> Result<planning::plan::Planned, Refused>;
}
