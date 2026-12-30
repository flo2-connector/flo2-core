//! The stand-in's answers to what the tools ask of `planning`.

use std::collections::BTreeSet;

use checks::{ChecksError, reports};
use graph::{Reader, Writer};
use kinds::{Refused, epoch};
use tools::below::Plans;
use views::Kept;

use crate::stand_in_for_checks::{says, stored};
use crate::stand_ins::{StandsIn, refusable, the_answer};

impl Plans for StandsIn {
    fn arrival_delta(
        _view: &dyn Reader,
        _kept: &dyn Kept,
        target_type: &str,
        target_id: &str,
    ) -> Result<planning::arrival::ArrivalDelta, ChecksError> {
        stored("arrival_delta", &format!("{target_type} {target_id}"))?;
        Ok(says("arrival_delta"))
    }

    fn unfinished_items(
        _view: &dyn Reader,
        epoch_id: &str,
    ) -> Result<planning::close::Unfinished, ChecksError> {
        stored("unfinished_items", epoch_id)?;
        Ok(the_answer("unfinished_items").unwrap_or_default())
    }

    fn current_increment(
        _view: &dyn Reader,
        sent: Option<&str>,
        held: Option<&str>,
    ) -> Result<planning::increment::Current, ChecksError> {
        stored("current_increment", &format!("{sent:?} {held:?}"))?;
        Ok(the_answer("current_increment").unwrap_or_default())
    }

    fn increment_told_by_the_design(
        _view: &dyn Reader,
        epoch_id: &str,
    ) -> Result<bool, ChecksError> {
        stored("increment_told_by_the_design", epoch_id)?;
        Ok(the_answer("increment_told_by_the_design").unwrap_or_default())
    }

    fn next_in_current(
        _view: &dyn Reader,
        _kept: &dyn Kept,
        held: Option<&str>,
        show: usize,
    ) -> Result<Option<planning::increment::NextInCurrent>, ChecksError> {
        stored("next_in_current", &format!("{held:?} {show}"))?;
        Ok(the_answer("next_in_current"))
    }

    fn increments_touched(
        _view: &dyn Reader,
        _ids: &BTreeSet<String>,
        _events: &BTreeSet<String>,
        _open: &[checks::plans::Open],
    ) -> Result<BTreeSet<String>, ChecksError> {
        stored("increments_touched", "")?;
        Ok(the_answer("increments_touched").unwrap_or_default())
    }

    fn increments_reached(
        _view: &dyn Reader,
        _kept: &dyn Kept,
        _radius: &reports::propagate::BlastRadius,
    ) -> Result<Option<checks::plans::IncrementsReached>, ChecksError> {
        stored("increments_reached", "")?;
        Ok(the_answer("increments_reached"))
    }

    fn steps_read(
        _: &dyn Reader,
        ids: &[String],
    ) -> Result<Vec<planning::step::Step>, ChecksError> {
        stored("steps_read", &ids.join(" "))?;
        Ok(the_answer("steps_read").unwrap_or_default())
    }

    fn steps_not_named(
        _: &dyn Reader,
        event: &str,
        _: &std::collections::BTreeSet<String>,
    ) -> Result<Vec<planning::step::Step>, ChecksError> {
        stored("steps_not_named", event)?;
        Ok(the_answer("steps_not_named").unwrap_or_default())
    }

    fn nothing_left(
        _: &dyn Reader,
        ids: &std::collections::BTreeSet<String>,
    ) -> Result<Vec<(String, usize)>, ChecksError> {
        stored(
            "nothing_left",
            &ids.iter().cloned().collect::<Vec<_>>().join(" "),
        )?;
        Ok(the_answer("nothing_left").unwrap_or_default())
    }

    fn left_unmarked(
        _: &dyn Reader,
        from: &str,
        to: &str,
    ) -> Result<Option<planning::leaving::Unmarked>, ChecksError> {
        stored("left_unmarked", &format!("{from} {to}"))?;
        Ok(the_answer("left_unmarked"))
    }

    fn moved_sooner(
        _before: &dyn Reader,
        _after: &dyn Reader,
        list: &graph::ChangeList,
    ) -> Result<Option<planning::sooner::Sooner>, ChecksError> {
        stored("moved_sooner", &list.entries.len().to_string())?;
        Ok(the_answer("moved_sooner"))
    }

    fn accepted_unscheduled(
        _view: &dyn Reader,
        _kept: &dyn Kept,
        show: usize,
        _until: checks::Until,
    ) -> Result<Option<planning::unscheduled::AcceptedUnscheduled>, ChecksError> {
        stored("accepted_unscheduled", &format!("{show}"))?;
        Ok(the_answer("accepted_unscheduled"))
    }

    fn unscheduled_among(
        _view: &dyn Reader,
        accepted: &[(String, String)],
        _open: &[checks::plans::Open],
    ) -> Result<Vec<planning::unscheduled::UnscheduledItem>, ChecksError> {
        stored("unscheduled_among", &format!("{accepted:?}"))?;
        Ok(the_answer("unscheduled_among").unwrap_or_default())
    }

    fn close_increment(
        _batch: &mut dyn Writer,
        args: planning::close::CloseIncrement,
        unfinished: &planning::close::Unfinished,
    ) -> Result<planning::close::Closed, Refused> {
        refusable(
            "close_increment",
            &format!("{args:?} unfinished={unfinished:?}"),
        )?;
        Ok(says("close_increment"))
    }

    fn plan_epoch(
        _batch: &mut dyn Writer,
        args: epoch::AddEpoch,
        nulled: &[String],
        steps: Vec<planning::plan::Step>,
    ) -> Result<planning::plan::Planned, Refused> {
        refusable(
            "plan_epoch",
            &format!("{args:?} nulled={nulled:?} steps={steps:?}"),
        )?;
        Ok(says("plan_epoch"))
    }
}
