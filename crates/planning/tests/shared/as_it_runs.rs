//! The readings of this module over the real modules below, as the program runs them, and the three reports of `checks`
//! that ask them.
#![allow(dead_code)]

use std::collections::BTreeSet;

use checks::plans::{IncrementsReached, Open};
use checks::reports::graph_report::GraphReport;
use checks::reports::loop_status::{LoopStatus, LoopStatusError, OpenIncrements};
use checks::reports::open_now::OpenNow;
use checks::reports::propagate::BlastRadius;
use checks::{ChecksError, Until};
use graph::Reader;
use planning::AsItRuns;
use views::Kept;

pub fn arrival_delta(
    view: &dyn Reader,
    kept: &dyn Kept,
    target_type: &str,
    target_id: &str,
) -> Result<planning::arrival::ArrivalDelta, ChecksError> {
    planning::arrival::arrival_delta::<AsItRuns>(view, kept, target_type, target_id)
}

pub fn unfinished_items(
    view: &dyn Reader,
    epoch_id: &str,
) -> Result<kinds::epoch::close::Unfinished, ChecksError> {
    planning::arrival::unfinished_items::<AsItRuns>(view, epoch_id)
}

pub fn current(
    view: &dyn Reader,
    sent: Option<&str>,
    held: Option<&str>,
) -> Result<planning::increment::Current, ChecksError> {
    planning::increment::current::<AsItRuns>(view, sent, held)
}

pub fn next_in_current(
    view: &dyn Reader,
    kept: &dyn Kept,
    held: Option<&str>,
    show: usize,
) -> Result<Option<planning::increment::NextInCurrent>, ChecksError> {
    planning::increment::next_in_current::<AsItRuns>(view, kept, held, show)
}

pub fn told_by_the_design(view: &dyn Reader, epoch_id: &str) -> Result<bool, ChecksError> {
    planning::increment::told_by_the_design::<AsItRuns>(view, epoch_id)
}

pub fn steps_read(
    view: &dyn Reader,
    ids: &[String],
) -> Result<Vec<planning::step::Step>, ChecksError> {
    planning::step::steps_read::<AsItRuns>(view, ids)
}

pub fn steps_not_named(
    view: &dyn Reader,
    event: &str,
    named: &BTreeSet<String>,
) -> Result<Vec<planning::step::Step>, ChecksError> {
    planning::step::steps_not_named::<AsItRuns>(view, event, named)
}

pub fn nothing_left(
    view: &dyn Reader,
    ids: &BTreeSet<String>,
) -> Result<Vec<(String, usize)>, ChecksError> {
    planning::step::nothing_left::<AsItRuns>(view, ids)
}

pub fn open_increments(view: &dyn Reader, kept: &dyn Kept) -> Result<OpenIncrements, ChecksError> {
    planning::open_increments::open_increments::<AsItRuns>(view, kept)
}

pub fn increments_reached(
    view: &dyn Reader,
    kept: &dyn Kept,
    radius: &BlastRadius,
) -> Result<Option<IncrementsReached>, ChecksError> {
    planning::reached::increments_reached::<AsItRuns>(view, kept, radius)
}

pub fn accepted_unscheduled(
    view: &dyn Reader,
    kept: &dyn Kept,
    show: usize,
    until: Until,
) -> Result<Option<planning::unscheduled::AcceptedUnscheduled>, ChecksError> {
    planning::unscheduled::accepted_unscheduled::<AsItRuns>(view, kept, show, until)
}

pub fn unscheduled_among(
    view: &dyn Reader,
    accepted: &[(String, String)],
    open: &[Open],
) -> Result<Vec<planning::unscheduled::UnscheduledItem>, ChecksError> {
    planning::unscheduled::unscheduled_among::<AsItRuns>(view, accepted, open)
}

pub fn graph_report(view: &dyn Reader, kept: &dyn Kept) -> Result<GraphReport, ChecksError> {
    checks::reports::graph_report::graph_report(view, kept, &AsItRuns)
}

pub fn loop_status_for(
    view: &dyn Reader,
    kept: &dyn Kept,
    contributor: Option<&str>,
    until: Until,
) -> Result<LoopStatus, LoopStatusError> {
    checks::reports::loop_status::loop_status_for(view, kept, contributor, until, &AsItRuns)
}

pub fn open_now(
    view: &dyn Reader,
    kept: &dyn Kept,
    held: Option<&str>,
    until: Until,
) -> Result<OpenNow, ChecksError> {
    checks::reports::open_now::open_now(view, kept, held, until, &AsItRuns)
}
