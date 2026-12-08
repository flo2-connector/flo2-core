//! `add_requirement`: the requirement unit's constructor (detailed design 6 and 11).
//!
//! The reply is the record, then the unit's named fields in the order reflow2 0.105.0 puts them
//! (`crates/reflow2-mcp/src/tools/capture.rs`, `KeptChoice::attach` and `with_capture_notes`): the
//! `distinct_from` judgement, the kind's hint, and what the near-match check found, only when it speaks.

use serde_json::{Value, json};

use crate::answer::Answer;
use crate::arguments::{Transport, deserializer_refusal};
use crate::served::Given;
use kinds::requirement::{AddRequirement, LOOP_HINT, Refused, add};

/// The handler.
pub fn add_requirement(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let args: AddRequirement = match serde_json::from_value(Value::Object(given.args.clone())) {
        Ok(args) => args,
        Err(e) => {
            let text = format!("failed to deserialize parameters: {e}");
            return Answer::BadArguments(
                deserializer_refusal("add_requirement", &text, Transport::Session).unwrap_or(text),
            );
        }
    };
    match add(batch, given.search, args) {
        Ok(added) => {
            let mut reply = crate::record::shape(given.design, &added.record);
            if let Some(judged) = &added.judged_distinct {
                reply.insert("judged_distinct".into(), json!(judged));
            }
            reply.insert("loop_hint".into(), Value::String(LOOP_HINT.into()));
            if let Some(found) = added.search_first.as_ref().filter(|f| f.speaks()) {
                reply.insert("search_first".into(), json!(found));
            }
            crate::on_the_rest::search_design::report_rebuilt(&mut reply, &added.rebuilt);
            Answer::data(Value::Object(reply))
        }
        Err(Refused::Refusal(words)) => Answer::Refusal(words),
        Err(Refused::Failure(words)) => Answer::Failure(words),
    }
}
