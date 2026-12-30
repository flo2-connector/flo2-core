//! This module as the program runs it: what it asks of the modules below ([`Below`]), asked of the real ones, and what the
//! reports of `checks` ask of it ([`ReadsPlans`]), answered by it over those. Each function is one ask handed on, and this
//! file decides nothing: `crates/host/tests/tested_alone.rs` holds it to that.

use checks::delivered::ReadsDelivery;
use checks::plans::{IncrementsNow, ReadsPlans};
use checks::reports::loop_status::OpenIncrements;
use checks::{ChecksError, Until};
use graph::{GraphError, Reader, Record};
use kinds::typed_links::schedule::Plan;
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
