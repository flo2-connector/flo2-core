//! This module as the program runs it: what it asks of the modules below ([`Below`]), asked of the real ones, and what the
//! reports of `checks` ask of it ([`ReadsPlans`]), answered by it over those. Each function is one ask handed on, and this
//! file decides nothing: `crates/host/tests/tested_alone.rs` holds it to that.

use checks::delivered::ReadsDelivery;
use checks::plans::{IncrementsNow, ReadsPlans};
use checks::reports::loop_status::OpenIncrements;
use checks::{ChecksError, Until};
use graph::{GraphError, Reader, Record, Writer};
use kinds::Refused;
use kinds::change_event::ScopeChange;
use kinds::epoch::{AddEpoch, Asks, Written};
use kinds::typed_links::link_tools::{DependsOn, Linked};
use kinds::typed_links::schedule::{Plan, ScheduleFor};
use schema::names::record;
use views::Kept;

use crate::below::Below;

/// The real modules below.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AsItRuns;

impl Below for AsItRuns {
    fn delivery<'a>(
        view: &'a dyn Reader,
        kept: Option<&'a dyn Kept>,
    ) -> Box<dyn ReadsDelivery + 'a> {
        checks::delivered::delivery(view, kept)
    }

    fn plan_of(view: &dyn Reader, moment: &str) -> Result<Plan, GraphError> {
        kinds::typed_links::schedule::live_plan(view, moment)
    }

    fn snapshots_of(view: &dyn Reader, id: &str) -> Result<Vec<Record>, GraphError> {
        kinds::common::keep_prior::snapshots_of(view, id)
    }

    fn plan_is_recorded(view: &dyn Reader, moment: &str) -> Result<bool, Refused> {
        kinds::typed_links::schedule::plan_is_recorded(view, moment)
    }

    fn withdrawn_by(view: &dyn Reader, moment: &str) -> Result<Option<String>, GraphError> {
        kinds::typed_links::schedule::moment_withdrawn_by(view, moment)
    }

    fn plan_the_epoch(
        batch: &mut dyn Writer,
        args: AddEpoch,
        nulled: &[String],
        ask: &mut Asks<'_>,
    ) -> Result<Written, Refused> {
        kinds::epoch::plan_asking(batch, args, nulled, ask)
    }

    fn schedule(batch: &mut dyn Writer, args: ScheduleFor) -> Result<Linked, Refused> {
        kinds::typed_links::schedule::schedule_for(batch, args)
    }

    fn need(batch: &mut dyn Writer, args: DependsOn) -> Result<Linked, Refused> {
        kinds::typed_links::link_tools::depends_on(batch, args)
    }

    fn may_approve(
        batch: &dyn Writer,
        who: &str,
        tool: &str,
    ) -> Result<Result<(), String>, GraphError> {
        kinds::common::owners_word::approver_must_exist(batch, Some(who), tool)
    }

    fn approved_by(
        batch: &mut dyn Writer,
        epoch_id: &str,
        who: &str,
        acted_at: Option<&str>,
    ) -> Result<Result<(), String>, GraphError> {
        kinds::common::owners_word::authored_by(
            batch,
            record::DESIGN_EPOCH,
            epoch_id,
            who,
            "approver",
            acted_at,
        )
    }

    fn snapshot(batch: &mut dyn Writer, at: &str, epoch: &Record) -> Result<String, GraphError> {
        kinds::common::keep_prior::snapshot_state(
            batch,
            at,
            &epoch.record_type,
            &epoch.id,
            &epoch.properties,
        )
    }

    fn take_off(batch: &mut dyn Writer, moment: &str, items: &[&str]) -> Result<(), Refused> {
        kinds::typed_links::schedule::take_off_a_recorded_plan(batch, moment, items)
    }

    fn set_closed(
        batch: &mut dyn Writer,
        epoch: &Record,
        status: &str,
        reason: Option<&str>,
        superseded_by: Option<&str>,
    ) -> Result<(), Refused> {
        kinds::epoch::set_closed(batch, epoch, status, reason, superseded_by)
    }

    fn record_scope_change(
        batch: &mut dyn Writer,
        id: &str,
        change: ScopeChange<'_>,
    ) -> Result<String, Refused> {
        kinds::change_event::record_scope_change(batch, id, change)
    }

    fn changed(
        batch: &mut dyn Writer,
        event: &str,
        record_type: &str,
        id: &str,
    ) -> Result<(), Refused> {
        kinds::change_event::changed(batch, event, record_type, id, "modified")
    }

    fn pin(batch: &mut dyn Writer, event: &str, at: &str) -> Result<(), Refused> {
        kinds::change_event::pin_at_epoch(batch, record::CHANGE_EVENT, event, at)
    }
}

impl ReadsPlans for AsItRuns {
    fn open_increments(
        &self,
        view: &dyn Reader,
        kept: &dyn Kept,
    ) -> Result<OpenIncrements, ChecksError> {
        crate::open_increments::open_increments::<Self>(view, kept)
    }

    fn increments_now(
        &self,
        view: &dyn Reader,
        kept: &dyn Kept,
        held: Option<&str>,
        until: Until,
    ) -> Result<IncrementsNow, ChecksError> {
        crate::now::increments_now::<Self>(view, kept, held, until)
    }
}
