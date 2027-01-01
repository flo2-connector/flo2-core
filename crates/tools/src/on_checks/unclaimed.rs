//! `unclaimed_findings`' handler (reflow2 0.105.0 `crates/reflow2-mcp/src/tools/assure.rs`, `unclaimed_findings`):
//! the open findings the named changes reached that nothing has claimed, with their count, how many changed records
//! were read, and the ids that name no recorded change. A change that names nothing it changed is said to be one nothing
//! was read for, which is flo2-core's own.

use crate::below::Below;
use serde_json::{Value, json};

use crate::answer::Answer;
use crate::looked::{DID_NOT_LOOK, did_not_look};
use crate::served::GivenOf;

/// What is said of changes that name nothing they changed.
const NOTHING_CHANGED: &str = "These changes name nothing that they changed, so no record was read for them, and a finding one of \
                               them made untrue would not be listed here. Send `add_change_event` again with the change's id and \
                               what it touched in `affected`, and ask again.";

/// `unclaimed_findings`: what a session's changes may have made false.
pub(crate) fn unclaimed_findings<B: Below>(given: &GivenOf<'_, B>, view: &B::View) -> Answer {
    let ids: Vec<&str> = given
        .args
        .get("change_event_ids")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    match B::unclaimed_findings_near(view, &ids) {
        Ok(out) => {
            let mut reply = json!({
                "count": out.candidates.len(),
                "candidates": out.candidates,
                "subjects_examined": out.subjects_examined,
                "unknown_events": out.unknown_events,
            });
            if !out.changed_nothing_named.is_empty() {
                reply[DID_NOT_LOOK] = did_not_look(&out.changed_nothing_named, NOTHING_CHANGED);
            }
            Answer::data(reply)
        }
        Err(e) => Answer::Failure(e.to_string()),
    }
}
