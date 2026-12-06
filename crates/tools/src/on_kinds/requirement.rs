//! `add_requirement`: the requirement unit's constructor (detailed design 6 and 11).

use serde_json::Value;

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
    match add(batch, args) {
        Ok(added) => {
            let mut reply = crate::record::shape(given.design, &added.record);
            reply.insert("loop_hint".into(), Value::String(LOOP_HINT.into()));
            Answer::data(Value::Object(reply))
        }
        Err(Refused::Refusal(words)) => Answer::Refusal(words),
        Err(Refused::Failure(words)) => Answer::Failure(words),
    }
}
