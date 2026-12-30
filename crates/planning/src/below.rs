//! What this module asks of the modules below it, where the ask reads a design by a rule of theirs: how a planned thing
//! stands, which is `checks`' to say, and what is on the record of a plan and every write of a record or a link, which are
//! `kinds`'. Everything else it uses of
//! them is plain: a value, a constant, or a function of its arguments alone.
//!
//! The program runs on [`crate::AsItRuns`], which asks the real modules and decides nothing. A test answers this trait
//! itself. No function here takes `self`, as in `tools`' own trait: whoever asks names the type and holds nothing.

use checks::delivered::ReadsDelivery;
use graph::{GraphError, Reader, Record, Writer};
use kinds::Refused;
use kinds::change_event::ScopeChange;
use kinds::epoch::{AddEpoch, Asks, Written};
use kinds::typed_links::link_tools::{DependsOn, Linked};
use kinds::typed_links::schedule::{Plan, ScheduleFor};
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

    /// Whether the plan of `moment` is on the record: its latest snapshot holds it as it stands, or it has none.
    fn plan_is_recorded(view: &dyn Reader, moment: &str) -> Result<bool, Refused>;

    /// The accepted decisions that have withdrawn `moment`, as a refusal names them; none while it stands.
    fn withdrawn_by(view: &dyn Reader, moment: &str) -> Result<Option<String>, GraphError>;

    /// Plan or revise the epoch `args` names, asking `ask` once its own checks have passed and before it is written.
    fn plan_the_epoch(
        batch: &mut dyn Writer,
        args: AddEpoch,
        nulled: &[String],
        ask: &mut Asks<'_>,
    ) -> Result<Written, Refused>;

    /// Schedule an item for a moment.
    fn schedule(batch: &mut dyn Writer, args: ScheduleFor) -> Result<Linked, Refused>;

    /// Draw what an item needs first.
    fn need(batch: &mut dyn Writer, args: DependsOn) -> Result<Linked, Refused>;

    /// Whether `who` may approve what `tool` does; the inner error is the refusal's words.
    fn may_approve(
        batch: &dyn Writer,
        who: &str,
        tool: &str,
    ) -> Result<Result<(), String>, GraphError>;

    /// Record that `who` approved the epoch `epoch_id`; the inner error is the refusal's words.
    fn approved_by(
        batch: &mut dyn Writer,
        epoch_id: &str,
        who: &str,
        acted_at: Option<&str>,
    ) -> Result<Result<(), String>, GraphError>;

    /// File a snapshot of `epoch`, as it was read, in the moment `at`; answers the snapshot's id.
    fn snapshot(batch: &mut dyn Writer, at: &str, epoch: &Record) -> Result<String, GraphError>;

    /// Take `items` off `moment`, whose plan must be on the record.
    fn take_off(batch: &mut dyn Writer, moment: &str, items: &[&str]) -> Result<(), Refused>;

    /// Set the epoch closed as `status`, with why or by what where it is said.
    fn set_closed(
        batch: &mut dyn Writer,
        epoch: &Record,
        status: &str,
        reason: Option<&str>,
        superseded_by: Option<&str>,
    ) -> Result<(), Refused>;

    /// Record a change of scope under `id`, numbered when that is taken; answers the id it was given.
    fn record_scope_change(
        batch: &mut dyn Writer,
        id: &str,
        change: ScopeChange<'_>,
    ) -> Result<String, Refused>;

    /// Draw from the change event `event` to a record it modified.
    fn changed(
        batch: &mut dyn Writer,
        event: &str,
        record_type: &str,
        id: &str,
    ) -> Result<(), Refused>;

    /// Pin the change event `event` to the moment `at`.
    fn pin(batch: &mut dyn Writer, event: &str, at: &str) -> Result<(), Refused>;
}
