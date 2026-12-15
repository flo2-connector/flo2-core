//! `arrival_delta`'s handler (reflow2 0.105.0 `crates/reflow2-mcp/src/tools/temporal_tools.rs`, `arrival_delta`):
//! the delta of [`checks::reports::arrival`] for one moment, after reflow2's two refusals, in its words: the id
//! names nothing, or names a record that is not a DesignEpoch or a Release. The reply is not held to a size, as
//! reflow2's is not.

use schema::names;
use serde_json::Value;

use checks::reports::arrival::arrival_delta as delta_of;
use kinds::common::fields::not_found;
use kinds::common::resolve::first_type_holding;

use crate::answer::Answer;
use crate::served::Given;

/// `arrival_delta`: what was planned for a moment against what was delivered.
pub(crate) fn arrival_delta(given: &Given<'_>, view: &graph::View) -> Answer {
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
    match delta_of(view, &target_type, target_id) {
        Ok(d) => match serde_json::to_value(&d) {
            Ok(v) => Answer::data(v),
            Err(e) => Answer::Failure(e.to_string()),
        },
        Err(e) => Answer::Failure(e.to_string()),
    }
}
