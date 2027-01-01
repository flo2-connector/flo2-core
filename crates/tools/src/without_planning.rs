//! What stands in place of `on_planning.rs` in a build without the module `planning`: the same names, each answering that
//! there is nothing to say of increments, and the words that say so where a reply would hold them.
//!
//! What keeps a plan from being lost is `kinds`' and is in every build: a design with a plan opens, is read and is
//! written here, and no plan in it is changed by a build that cannot read one.
#![expect(
    clippy::extra_unused_type_parameters,
    reason = "each function is called as the one of the same name in `on_planning.rs` is, which asks the modules below"
)]

use checks::plans::{IncrementsNow, IncrementsReached, ReadsPlans};
use checks::reports::loop_status::OpenIncrements;
use checks::reports::propagate::BlastRadius;
use checks::{ChecksError, Until};
use graph::Reader;
use serde_json::{Map, Value};
use views::Kept;

use crate::answer::Answer;
use crate::assemble::Assembled;
use crate::below::Below;
use crate::increment::{Held, Said, Wrote};
use crate::served::Handler;

/// The tools of the list that this build does not serve.
pub(crate) const LEFT_OUT: &[&str] = &["plan_epoch", "close_increment", "arrival_delta"];

/// What a reply says in place of its increments.
pub(crate) const NOT_HERE: Option<&str> = Some(
    "not read: this flo2-core is built without planning, so it reads no increment of the design. What the design \
     holds of them is kept as it is",
);

/// The name of the reports' field for what is accepted and scheduled for nothing, which no report has here.
pub(crate) const UNSCHEDULED: &str = "accepted_unscheduled";

/// No tool.
pub(crate) fn tools<B: Below>() -> Vec<(&'static str, Handler<Assembled<B>>)> {
    Vec::new()
}

/// Only a call that said which increment it works on is told that it was not read.
pub(crate) fn after_a_write<B: Below>(
    _view: &dyn Reader,
    _before: Option<&dyn Reader>,
    _tool: &str,
    _wrote: &Wrote,
    said: &Said,
    held: &Held,
) -> (Option<Map<String, Value>>, Held) {
    let field = matches!(said, Said::Id(_)).then(|| {
        Map::from_iter([(
            "not_read".to_string(),
            "`working_on` was not read, and the rest of the call was carried out as sent: this flo2-core is built \
             without planning."
                .into(),
        )])
    });
    (field, held.clone())
}

/// Nothing: no increment is read, so no session is held to one.
pub(crate) fn refused<B: Below>(_view: &dyn Reader, _said: &Said, _held: &Held) -> Option<Answer> {
    None
}

/// A change that named the steps it finishes is told that they were not read.
pub(crate) fn of_a_change<B: Below>(
    _view: &dyn Reader,
    _event: &str,
    finishes: Option<&[String]>,
) -> Result<Vec<(&'static str, Value)>, ChecksError> {
    let said = finishes.and(NOT_HERE);
    Ok(said
        .map(|words| ("finishes", words.into()))
        .into_iter()
        .collect())
}

/// Nothing: what is scheduled for no increment is said only where an increment is open.
pub(crate) fn on_a_report<B: Below>(
    _view: &dyn Reader,
    _kept: &dyn Kept,
    _every_one: bool,
    _until: Until,
) -> Result<Option<Value>, ChecksError> {
    Ok(None)
}

/// The words, in place of the current increment.
pub(crate) fn next<B: Below>(
    _view: &dyn Reader,
    _kept: &dyn Kept,
    _held: Option<&str>,
    _limit: usize,
) -> Result<Option<Value>, ChecksError> {
    Ok(NOT_HERE.map(Value::from))
}

/// No increment is read, so none is current.
pub(crate) fn current<B: Below>(
    _view: &dyn Reader,
    _held: Option<&str>,
) -> Result<Option<String>, ChecksError> {
    Ok(None)
}

/// Nothing: the walk is whole without it.
pub(crate) fn reached<B: Below>(
    _view: &dyn Reader,
    _kept: &dyn Kept,
    _radius: &BlastRadius,
) -> Result<Option<IncrementsReached>, ChecksError> {
    Ok(None)
}

/// Reads no increment, for the reports of `checks` that ask for them.
#[derive(Debug, Clone, Copy)]
pub(crate) struct NoPlans;

impl ReadsPlans for NoPlans {
    fn open_increments(
        &self,
        _view: &dyn Reader,
        _kept: &dyn Kept,
    ) -> Result<OpenIncrements, ChecksError> {
        Ok(OpenIncrements::default())
    }

    fn increments_now(
        &self,
        _view: &dyn Reader,
        _kept: &dyn Kept,
        _held: Option<&str>,
        _until: Until,
    ) -> Result<IncrementsNow, ChecksError> {
        Ok(IncrementsNow::default())
    }
}
