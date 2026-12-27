//! `closure_report`'s handler (reflow2 0.105.0 `crates/reflow2-mcp/src/tools/coherence.rs`, `closure_report`): the
//! report of [`checks::reports::closure`], whole. It takes no arguments and is not held to a size, as reflow2's is
//! not. One field is flo2-core's own, `delivery_standing` (interface 10, section 11; `crate::delivery_standing`).

use crate::below::Below;
use checks::Until;
use checks::reports::closure::closure_report as report_of;
use views::Results;

use crate::answer::Answer;
use crate::delivery_standing::{FIELD, on_a_report};
use crate::served::GivenOf;
use crate::unanswered::put_on;

/// `closure_report`: does the design close, against the threshold its owner declared?
pub(crate) fn closure_report<B: Below>(given: &GivenOf<'_, B>, view: &B::View) -> Answer {
    match report_of(view, &*given.views.kept_of(view)) {
        Ok(r) => match serde_json::to_value(&r) {
            Ok(mut v) => {
                // What is not said of how much is delivered (interface 10, section 11): flo2-core's own field.
                let kept = given.views.kept_of(view);
                match on_a_report(view, &*kept, None, None, false, Until::none()) {
                    Ok(field) => put_on(&mut v, FIELD, field),
                    Err(e) => return Answer::Failure(e.to_string()),
                }
                Answer::data(v)
            }
            Err(e) => Answer::Failure(e.to_string()),
        },
        Err(e) => Answer::Failure(e.to_string()),
    }
}
