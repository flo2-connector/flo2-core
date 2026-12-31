//! What a write says of the numbers it had worked out, and of those that followed (interface 10, section 11; detailed
//! design 11): `worked_out`, on the reply of the call that sent a calculation, and `worked_out_again`, on the reply of any
//! write that moved a quantity other numbers rest on.
//!
//! The second is asked in one place, of every write, as [`crate::now_refuted`] is, since a quantity can be changed by more
//! tools than the one that makes it. flo2-core's own; reflow2 works out no number.

use graph::GraphError;
use kinds::calculation::WorkedOut;
use serde_json::{Map, Value, json};

use crate::answer::{Answer, Reply};
use crate::below::Below;

/// The numbers the call sent a calculation for.
const FIELD: &str = "worked_out";

/// The numbers its writes set off.
const AGAIN: &str = "worked_out_again";

/// Put what the call had worked out on its reply; nothing when it sent no calculation.
pub(crate) fn put(reply: &mut Map<String, Value>, worked_out: &[WorkedOut]) {
    if !worked_out.is_empty() {
        reply.insert(FIELD.into(), json!(worked_out));
    }
}

/// The answer of a write with each calculation it set off, when it set any off. A reading that fails is the answer: what
/// the write did is then not known, and nothing of it is kept.
pub fn said<B: Below>(batch: &B::Batch, answer: Answer) -> Answer {
    let Answer::Reply(Reply::Data(mut reply)) = answer else {
        return answer;
    };
    match set_off::<B>(batch, &reply) {
        Ok(followed) => {
            if let Some(followed) = followed {
                reply.insert(AGAIN.into(), followed);
            }
            Answer::Reply(Reply::Data(reply))
        }
        Err(e) => Answer::Failure(e.to_string()),
    }
}

fn set_off<B: Below>(
    batch: &B::Batch,
    reply: &Map<String, Value>,
) -> Result<Option<Value>, GraphError> {
    let asked_for: Vec<&str> = reply
        .get(FIELD)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|w| w.get("calculation")?.as_str())
        .collect();
    let followed = B::followed(batch, &asked_for)?;
    Ok((!followed.is_empty()).then(|| json!(followed)))
}
