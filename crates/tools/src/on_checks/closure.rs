//! `closure_report`'s handler (reflow2 0.105.0 `crates/reflow2-mcp/src/tools/coherence.rs`, `closure_report`): the
//! report of [`checks::reports::closure`], whole. It takes no arguments and is not held to a size, as reflow2's is
//! not. Two fields are flo2-core's own (interface 10, section 11): `delivery_standing` (`crate::delivery_standing`), and
//! `each_budget`, each budget with its total, what is left of its limit, and the parts that say nothing usable.

use crate::below::Below;
use checks::Until;
use serde_json::json;
use views::Results;

use crate::answer::Answer;
use crate::delivery_standing::{FIELD, on_a_report};
use crate::served::GivenOf;
use crate::unanswered::put_on;

/// The budgets, beside the legs.
const BUDGETS: &str = "each_budget";

/// `closure_report`: does the design close, against the threshold its owner declared?
pub(crate) fn closure_report<B: Below>(given: &GivenOf<'_, B>, view: &B::View) -> Answer {
    match B::closure_report(view, &*given.views.kept_of(view)) {
        Ok(r) => match serde_json::to_value(&r) {
            Ok(mut v) => {
                // What is not said of how much is delivered (interface 10, section 11): flo2-core's own field.
                let kept = given.views.kept_of(view);
                match on_a_report::<B>(view, &*kept, None, None, false, Until::none()) {
                    Ok(field) => put_on(&mut v, FIELD, field),
                    Err(e) => return Answer::Failure(e.to_string()),
                }
                match B::budgets(view, &*kept) {
                    Ok(budgets) => {
                        let field = (!budgets.is_empty()).then(|| json!(budgets));
                        put_on(&mut v, BUDGETS, field);
                    }
                    Err(e) => return Answer::Failure(e.to_string()),
                }
                Answer::data(v)
            }
            Err(e) => Answer::Failure(e.to_string()),
        },
        Err(e) => Answer::Failure(e.to_string()),
    }
}
