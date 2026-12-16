//! What still rests on a patch, for `repair_report`: every recorded repair, split three ways (the cause was
//! corrected, a symptom was contained, or nobody said), with each standing patch beside the fix it stands in for.
//!
//! Drawn from reflow2 0.105.0's `repair.rs` (`StandingPatch`, `RepairReport`, `repair_report`, `recalled_clause`),
//! with its words and its field names. It reads the live change events, as reflow2 does: a repair to a record an
//! accepted decision has withdrawn is not counted. It reports what authors said and does not judge it: nothing is
//! ranked or flagged, and `unstated` is a count of its own, because a short list of patches beside many repairs
//! nobody labelled is a floor and not a total.

use schema::names;
use serde::Serialize;

use graph::Reader;
use views::Kept;

use crate::ChecksError;
use crate::gaps::common::text;
use crate::reports::loop_status::repair::REPAIR_CHANGE_TYPES;
use crate::shared::live_records;

/// What a containment that names no proper fix is reported with: one written before the field existed, or
/// imported.
const NOT_RECORDED: &str = "(not recorded — written before `stands_in_for` existed, or imported)";

/// One repair that contained a symptom, with the correction it stands in for (reflow2's `StandingPatch`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StandingPatch {
    /// The change event.
    pub change_event_id: String,
    /// Its name.
    pub name: String,
    /// Its `change_type`, as recorded.
    pub change_type: String,
    /// What its author said the proper fix would be.
    pub stands_in_for: String,
}

/// What rests on a patch, and how much of the record has not said (reflow2's `RepairReport`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RepairReport {
    /// The change events whose `change_type` is a repair.
    pub repairs: usize,
    /// Of which the author said the cause was corrected.
    pub corrected_cause: usize,
    /// Of which the author said a symptom was contained.
    pub contained_symptom: usize,
    /// Of which nobody said.
    pub unstated: usize,
    /// Of those, the ones whose reason was given after the fact (`rationale_basis` `recalled` or `unknown`).
    pub unstated_recalled: usize,
    /// The standing patches, in id order.
    pub standing: Vec<StandingPatch>,
    /// The line a reader needs first: which empty an empty answer is.
    pub note: String,
}

/// The sentence that says how much of `unstated` is history told after the fact; empty when none is.
fn recalled_clause(unstated_recalled: usize) -> String {
    if unstated_recalled == 0 {
        String::new()
    } else {
        format!(
            " Of the unstated, {unstated_recalled} are fixes recalled after the fact (the reason was given later \
             from memory, or is unknown), not fixes recorded when they were made."
        )
    }
}

/// The report over the live repairs.
pub fn repair_report(view: &dyn Reader, views: &dyn Kept) -> Result<RepairReport, ChecksError> {
    let (mut repairs, mut corrected, mut contained, mut unstated_recalled) =
        (0usize, 0usize, 0usize, 0usize);
    let mut standing = Vec::new();
    for ev in live_records(view, views, names::record::CHANGE_EVENT)? {
        let change_type = text(&ev.properties, "change_type").unwrap_or_default();
        if !REPAIR_CHANGE_TYPES.contains(&change_type) {
            continue;
        }
        repairs += 1;
        match text(&ev.properties, "repair") {
            Some("corrected_cause") => corrected += 1,
            Some("contained_symptom") => {
                contained += 1;
                standing.push(StandingPatch {
                    change_event_id: ev.id.clone(),
                    name: text(&ev.properties, "name").unwrap_or_default().to_string(),
                    change_type: change_type.to_string(),
                    // A graph can be written by an import: what was found is said, not what a writer would
                    // have required.
                    stands_in_for: text(&ev.properties, "stands_in_for")
                        .unwrap_or(NOT_RECORDED)
                        .to_string(),
                });
            }
            _ => {
                if matches!(
                    text(&ev.properties, "rationale_basis"),
                    Some("recalled" | "unknown")
                ) {
                    unstated_recalled += 1;
                }
            }
        }
    }
    standing.sort_by(|a, b| a.change_event_id.cmp(&b.change_event_id));
    let unstated = repairs - corrected - contained;

    let note = if repairs == 0 {
        String::from(
            "NOTHING TO EXAMINE: this design records no repairs yet, so the empty answer says nothing about \
             whether anything rests on a patch.",
        )
    } else if unstated == repairs {
        format!(
            "NOBODY HAS SAID, for all {repairs} repair(s). This design has not yet recorded a repair disposition, \
             so 'nothing rests on a patch' is NOT what this report means — it means the question has never been \
             answered. Pass `repair` to add_change_event (or snapshot_before_change).{}",
            recalled_clause(unstated_recalled),
        )
    } else if unstated > 0 {
        format!(
            "{contained} standing patch(es) out of {repairs} repair(s) — but {unstated} said nothing, so this is \
             a floor and not a total. The unstated ones are neither corrected nor contained; they are \
             unanswered.{}",
            recalled_clause(unstated_recalled),
        )
    } else {
        format!(
            "Every one of {repairs} repair(s) states its disposition: {corrected} corrected the cause, \
             {contained} contained a symptom. This total is complete."
        )
    };

    Ok(RepairReport {
        repairs,
        corrected_cause: corrected,
        contained_symptom: contained,
        unstated,
        unstated_recalled,
        standing,
        note,
    })
}
