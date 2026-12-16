//! How repairs are recorded, for `loop_status`'s two lines on them: the fixes that name no finding they answered,
//! and the standing patches and repairs nobody labelled.
//!
//! Drawn from reflow2 0.105.0's `repair.rs` (`REPAIR_CHANGE_TYPES`, `ANSWERED_NONE`, `fixes_answering_nothing`,
//! `repair_report`'s two counts, `RepairLine`), with its words. Its line points to `repair_report` for the list of
//! patches; the pointer was left out until build 5 step 15 served that tool (interface 10, rule 7 and section 8),
//! and is reflow2's again. The report itself is `reports/repair.rs`.

use graph::Reader;
use schema::names;
use serde::Serialize;
use views::Kept;

use crate::ChecksError;
use crate::gaps::common::text;
use crate::shared::live_records;

/// The change types that are repairs.
pub(crate) const REPAIR_CHANGE_TYPES: &[&str] = &["defect_fix", "test_failure_fix"];

/// The property a fix that answered no finding carries.
pub(crate) const ANSWERED_NONE: &str = "answered_none";

/// The live repairs that name no finding they answered: no INVALIDATES out of them, no `answered_none`, and no
/// change of theirs accepted as a new baseline, in order of id.
pub(crate) fn fixes_answering_nothing(
    view: &dyn Reader,
    views: &dyn Kept,
) -> Result<Vec<String>, ChecksError> {
    let mut out = Vec::new();
    for ev in live_records(view, views, names::record::CHANGE_EVENT)? {
        let change_type = text(&ev.properties, "change_type").unwrap_or("");
        if !REPAIR_CHANGE_TYPES.contains(&change_type) {
            continue;
        }
        if ev
            .properties
            .get(ANSWERED_NONE)
            .and_then(graph::Value::as_bool)
            .unwrap_or(false)
        {
            continue;
        }
        let (mut accepted, mut answers) = (false, false);
        for l in view.links_out(&ev.id, None)? {
            let l = l?;
            if l.link_type == names::link::CHANGED
                && l.properties
                    .get("accepted_baseline")
                    .and_then(graph::Value::as_bool)
                    .unwrap_or(false)
            {
                accepted = true;
            }
            if l.link_type == names::link::INVALIDATES {
                answers = true;
            }
        }
        if !accepted && !answers {
            out.push(ev.id.clone());
        }
    }
    out.sort();
    Ok(out)
}

/// The standing patches and the repairs nobody labelled.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct RepairLine {
    /// Repairs labelled `contained_symptom`.
    pub standing_patches: usize,
    /// Repairs labelled neither `corrected_cause` nor `contained_symptom`.
    pub unlabelled: usize,
}

impl RepairLine {
    /// The two counts over the live repairs.
    pub fn of(view: &dyn Reader, views: &dyn Kept) -> Result<Self, ChecksError> {
        let mut line = Self::default();
        for ev in live_records(view, views, names::record::CHANGE_EVENT)? {
            let change_type = text(&ev.properties, "change_type").unwrap_or_default();
            if !REPAIR_CHANGE_TYPES.contains(&change_type) {
                continue;
            }
            match text(&ev.properties, "repair") {
                Some("corrected_cause") => {}
                Some("contained_symptom") => line.standing_patches += 1,
                _ => line.unlabelled += 1,
            }
        }
        Ok(line)
    }

    /// Its line in `next`, when either count is above zero.
    pub fn line(&self) -> Option<String> {
        if self.standing_patches == 0 && self.unlabelled == 0 {
            return None;
        }
        Some(format!(
            "{} standing patch(es), {} repair(s) nobody labelled — repair_report lists each patch with the proper \
             fix it stands in for; label a repair with add_change_event's `repair` (corrected_cause or \
             contained_symptom). Not counted against `clean`: it reports what authors said and never judges it.",
            self.standing_patches, self.unlabelled
        ))
    }
}
