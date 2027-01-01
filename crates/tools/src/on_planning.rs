//! Everything the tools say and do about increments, over the module `planning`: its three tools, and the fields other
//! tools' replies hold. The other handlers ask what is here and nothing else of increments, so a build without
//! `planning` puts `without_planning.rs` in this file's place, which offers the same names.

use std::collections::BTreeSet;

use checks::ChecksError;
use checks::plans::IncrementsReached;
use checks::reports::propagate::BlastRadius;
use graph::Reader;
use serde_json::Value;
use views::Kept;

use crate::assemble::Assembled;
use crate::below::Below;
use crate::served::Handler;

mod after_a_write;
mod arrival;
mod epoch;
mod functions;
mod leaving;
mod next;
mod sooner;
mod steps;
mod unscheduled;

pub(crate) use after_a_write::after_a_write;
pub(crate) use leaving::refused;
pub(crate) use next::next;
pub(crate) use unscheduled::{FIELD as UNSCHEDULED, on_a_report};

/// The tools of the list that this build does not serve: none.
pub(crate) const LEFT_OUT: &[&str] = &[];

/// What a reply says in place of its increments where there are none to read: nothing, since they are read.
pub(crate) const NOT_HERE: Option<&str> = None;

/// The three tools of `planning`.
pub(crate) fn tools<B: Below>() -> Vec<(&'static str, Handler<Assembled<B>>)> {
    vec![
        ("plan_epoch", Handler::Writes(epoch::plan_epoch::<B>)),
        (
            "close_increment",
            Handler::Writes(epoch::close_increment::<B>),
        ),
        ("arrival_delta", Handler::Reads(arrival::arrival_delta::<B>)),
    ]
}

/// What the reply of a recorded change says of the steps of the open increments: the ones it named as finished, when it
/// named any, and the ones it touched and did not name.
pub(crate) fn of_a_change<B: Below>(
    view: &dyn Reader,
    event: &str,
    finishes: Option<&[String]>,
) -> Result<Vec<(&'static str, Value)>, ChecksError> {
    let named: BTreeSet<String> = finishes.unwrap_or_default().iter().cloned().collect();
    let answered = finishes
        .map(|ids| steps::finishes::<B>(view, ids))
        .transpose()?;
    let asked = steps::not_named::<B>(view, event, &named)?;
    Ok([(steps::FINISHES, answered), (steps::NOT_NAMED, asked)]
        .into_iter()
        .filter_map(|(field, value)| Some((field, value?)))
        .collect())
}

/// The current increment's id, by what the session said it is working on, or none.
pub(crate) fn current<B: Below>(
    view: &dyn Reader,
    held: Option<&str>,
) -> Result<Option<String>, ChecksError> {
    Ok(B::current_increment(view, None, held)?.current)
}

/// The open increments a walk's radius reaches, or nothing on a design with no open increment.
pub(crate) fn reached<B: Below>(
    view: &dyn Reader,
    kept: &dyn Kept,
    radius: &BlastRadius,
) -> Result<Option<IncrementsReached>, ChecksError> {
    B::increments_reached(view, kept, radius)
}
