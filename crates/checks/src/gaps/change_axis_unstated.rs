//! Changes that do not say what changed: recorded changes with no `subject`, so a change to the system and a
//! change to the design's record of it cannot be told apart. One finding for the whole design.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_change_axis_unstated`), with its words and severity.

use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use schema::names;

/// The change-axis check.
#[derive(Debug)]
pub(crate) struct ChangeAxisUnstated;

impl Check for ChangeAxisUnstated {
    fn name(&self) -> &'static str {
        "change_axis_unstated"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::ChangeAxisUnstated]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let events = live_records(reading.view, reading.views, names::record::CHANGE_EVENT)?;
        let total = events.len();
        let unstated: Vec<String> = events
            .iter()
            .filter(|ev| !ev.properties.contains_key("subject"))
            .map(|ev| ev.id.clone())
            .collect();
        if unstated.is_empty() {
            return Ok(Ran::Findings(Vec::new()));
        }
        let n = unstated.len();
        Ok(Ran::Findings(vec![Finding::new(
            FindingName::ChangeAxisUnstated,
            Scope::Project,
            0.3,
            format!("{n} of {total} recorded change(s) do not say what kind of change they were"),
            format!(
                "{n} recorded change(s) do not say whether the SYSTEM changed or whether only the design's record of \
                 it did — a re-sync, an accepted drift, a question finally settled. Both are real and they mean \
                 opposite things to anyone later asking what actually moved, and nothing can tell them apart \
                 afterwards: only the person making the change knew. State it with `subject` on \
                 snapshot_before_change or add_change_event. If this distinction is not one this project needs — or \
                 the events came from a bulk import that could not know — acknowledge this once and it will not be \
                 asked again."
            ),
            unstated,
            1,
            format!(
                "{n} of {total} ChangeEvent(s) carry no `subject`. The property is optional and never inferred from \
                 `change_type`, because the mapping is not total — a `resync` is honestly either axis — so an \
                 unstated one means nobody said, and this finding is what asks."
            ),
        )]))
    }
}
