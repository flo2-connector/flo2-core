//! Who reads the increments, for a test of a report that asks: nobody planned anything. What the reports say of
//! increments is tested where they are read, in `planning`.

use checks::plans::{IncrementsNow, ReadsPlans};
use checks::reports::loop_status::{OpenIncrements, READS};
use checks::{ChecksError, Until};
use graph::Reader;
use views::Kept;

/// A reader of increments that finds none.
#[derive(Debug, Clone, Copy)]
pub struct NoPlans;

impl ReadsPlans for NoPlans {
    fn open_increments(&self, _: &dyn Reader, _: &dyn Kept) -> Result<OpenIncrements, ChecksError> {
        Ok(OpenIncrements {
            reads: READS,
            ..OpenIncrements::default()
        })
    }

    fn increments_now(
        &self,
        _: &dyn Reader,
        _: &dyn Kept,
        _: Option<&str>,
        _: Until,
    ) -> Result<IncrementsNow, ChecksError> {
        Ok(IncrementsNow::default())
    }
}
