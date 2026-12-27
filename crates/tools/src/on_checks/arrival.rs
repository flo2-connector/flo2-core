//! `arrival_delta`'s handler (reflow2 0.105.0 `crates/reflow2-mcp/src/tools/temporal_tools.rs`, `arrival_delta`):
//! the delta of [`checks::reports::arrival`] for one moment, after reflow2's two refusals, in its words: the id
//! names nothing, or names a record that is not a DesignEpoch or a Release. The reply is not held to a size, as
//! reflow2's is not.
//!
//! One field is flo2-core's own, `delivery_standing`: which of the requirements scheduled are not said to be covered, are
//! covered in part, or rest on a check that says what it did not show (interface 10, section 11;
//! `crate::delivery_standing`).

use crate::below::Below;
use schema::names;
use serde_json::Value;
use views::Results;

use checks::reports::arrival::arrival_delta as delta_of;
use kinds::common::fields::not_found;
use kinds::common::resolve::first_type_holding;

use crate::answer::Answer;
use crate::delivery_standing::{FIELD, of_a_schedule};
use crate::served::GivenOf;
use crate::unanswered::put_on;

/// `arrival_delta`: what was planned for a moment against what was delivered.
pub(crate) fn arrival_delta<B: Below>(given: &GivenOf<'_, B>, view: &B::View) -> Answer {
    let named = ["target_id", "id", "node_id"]
        .iter()
        .find_map(|k| given.args.get(*k).and_then(Value::as_str));
    let Some(target_id) = named else {
        return Answer::BadArguments("arrival_delta: `target_id` is required.".into());
    };
    let target_type = match first_type_holding(view, target_id) {
        Ok(Some(t)) => t,
        Ok(None) => return Answer::BadArguments(not_found("*", target_id)),
        Err(e) => return Answer::Failure(e.to_string()),
    };
    if !matches!(
        target_type.as_str(),
        names::record::DESIGN_EPOCH | names::record::RELEASE
    ) {
        return Answer::BadArguments(format!(
            "Validation error on {target_type}.arrival_delta: '{target_id}' is a {target_type}; a schedule arrives \
             at a moment, so ask this of a DesignEpoch or a Release."
        ));
    }
    let kept = given.views.kept_of(view);
    match delta_of(view, &*kept, &target_type, target_id) {
        Ok(d) => {
            // What is not said of how much of it is delivered (interface 10, section 11): flo2-core's own field,
            // absent when there is nothing to say.
            let ids = d.items.iter().chain(&d.added_after_baseline);
            let standing = match of_a_schedule(view, &*kept, ids.map(|i| i.item_id.as_str())) {
                Ok(field) => field,
                Err(e) => return Answer::Failure(e.to_string()),
            };
            match serde_json::to_value(&d) {
                Ok(mut v) => {
                    put_on(&mut v, FIELD, standing);
                    Answer::data(v)
                }
                Err(e) => Answer::Failure(e.to_string()),
            }
        }
        Err(e) => Answer::Failure(e.to_string()),
    }
}
