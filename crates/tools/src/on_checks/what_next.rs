//! `what_next`'s handler (reflow2 0.105.0 `crates/reflow2-mcp/src/tools/coherence.rs`, `what_next`): the four bands
//! of [`checks::reports::what_next`], `limit` of each, 4 unless asked. The reply is not held to a size, as
//! reflow2's is not.

use serde_json::Value;

use checks::reports::what_next::{DEFAULT_LIMIT, what_next as bands};

use crate::answer::Answer;
use crate::served::Given;

/// `what_next`: which decisions to settle next.
pub(crate) fn what_next(given: &Given<'_>, view: &graph::View) -> Answer {
    let limit = given
        .args
        .get("limit")
        .and_then(Value::as_u64)
        .map_or(DEFAULT_LIMIT, |n| usize::try_from(n).unwrap_or(usize::MAX));
    match bands(view, &given.views.of(view), limit) {
        Ok(w) => match serde_json::to_value(&w) {
            Ok(v) => Answer::data(v),
            Err(e) => Answer::Failure(e.to_string()),
        },
        Err(e) => Answer::Failure(e.to_string()),
    }
}
