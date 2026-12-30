//! What this module asks of the modules below it, where the ask reads a design by a rule of theirs: how a planned thing
//! stands, which is `checks`' to say, and what is on the record of a plan, which is `kinds`'. Everything else it uses of
//! them is plain: a value, a constant, or a function of its arguments alone.
//!
//! The program runs on [`crate::AsItRuns`], which asks the real modules and decides nothing. A test answers this trait
//! itself. No function here takes `self`, as in `tools`' own trait: whoever asks names the type and holds nothing.

use checks::delivered::ReadsDelivery;
use graph::{GraphError, Reader, Record};
use kinds::typed_links::schedule::Plan;
use views::Kept;

/// What this module asks of the modules below it.
pub trait Below {
    /// The reading of delivery over `view`. A batch, and a reading held to a few stored items, hand in nothing kept.
    fn delivery<'a>(
        view: &'a dyn Reader,
        kept: Option<&'a dyn Kept>,
    ) -> Box<dyn ReadsDelivery + 'a>;

    /// What is scheduled for `moment` now, each with its claim's modality.
    fn plan_of(view: &dyn Reader, moment: &str) -> Result<Plan, GraphError>;

    /// The snapshots that keep the earlier content of `id`, oldest first.
    fn snapshots_of(view: &dyn Reader, id: &str) -> Result<Vec<Record>, GraphError>;
}
