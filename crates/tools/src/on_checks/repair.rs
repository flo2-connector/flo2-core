//! `repair_report`'s handler (reflow2 0.105.0 `crates/reflow2-mcp/src/tools/assure.rs`, `repair_report`): every
//! recorded repair, split by what its author said of it, and the standing patches each beside the fix it stands in
//! for. It takes no argument and its reply is not cut to size, as in reflow2.

use crate::below::Below;
use checks::reports::repair::repair_report as report;
use views::Results;

use crate::answer::Answer;
use crate::served::GivenOf;

/// `repair_report`: what still rests on a patch.
pub(crate) fn repair_report<B: Below>(given: &GivenOf<'_, B>, view: &B::View) -> Answer {
    match report(view, &*given.views.kept_of(view)) {
        Ok(r) => match serde_json::to_value(&r) {
            Ok(v) => Answer::data(v),
            Err(e) => Answer::Failure(e.to_string()),
        },
        Err(e) => Answer::Failure(e.to_string()),
    }
}
