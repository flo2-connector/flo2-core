//! `unclaimed_findings`' handler (reflow2 0.105.0 `crates/reflow2-mcp/src/tools/assure.rs`, `unclaimed_findings`):
//! the open findings the named changes reached that nothing has claimed, with their count, how many changed records
//! were read, and the ids that name no recorded change.

use crate::below::Below;
use serde_json::{Value, json};

use checks::reports::unclaimed::unclaimed_findings_near;

use crate::answer::Answer;
use crate::served::GivenOf;

/// `unclaimed_findings`: what a session's changes may have made false.
pub(crate) fn unclaimed_findings<B: Below>(given: &GivenOf<'_, B>, view: &B::View) -> Answer {
    let ids: Vec<&str> = given
        .args
        .get("change_event_ids")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    match unclaimed_findings_near(view, &ids) {
        Ok(out) => Answer::data(json!({
            "count": out.candidates.len(),
            "candidates": out.candidates,
            "subjects_examined": out.subjects_examined,
            "unknown_events": out.unknown_events,
        })),
        Err(e) => Answer::Failure(e.to_string()),
    }
}
