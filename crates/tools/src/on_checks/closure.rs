//! `closure_report`'s handler (reflow2 0.105.0 `crates/reflow2-mcp/src/tools/coherence.rs`, `closure_report`): the
//! report of [`checks::reports::closure`], whole. It takes no arguments and is not held to a size, as reflow2's is
//! not.

use checks::reports::closure::closure_report as report_of;

use crate::answer::Answer;
use crate::served::Given;

/// `closure_report`: does the design close, against the threshold its owner declared?
pub(crate) fn closure_report(given: &Given<'_>, view: &graph::View) -> Answer {
    match report_of(view, &given.views.of(view)) {
        Ok(r) => match serde_json::to_value(&r) {
            Ok(v) => Answer::data(v),
            Err(e) => Answer::Failure(e.to_string()),
        },
        Err(e) => Answer::Failure(e.to_string()),
    }
}
