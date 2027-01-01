//! What a write says of the numbers it had worked out, and of those that followed (interface 10, section 11; detailed
//! design 11): `worked_out`, on the reply of the call that sent a calculation, and `worked_out_again`, on the reply of any
//! write that moved a quantity other numbers rest on; and `budgets_moved`, on the reply of any write that moved one, each with
//! its total and what is left of its limit. With them, `origin_not_said`: the numbers a decision the write touched states and gives no
//! origin for ([`crate::numbers_with_no_origin`]), and `names_not_linked`: the records the text it wrote names and no link joins
//! ([`crate::named_in_text`]).
//!
//! And, before any of them, what rests on a decision the write settles ([`crate::rests_on`]): where that is much and nobody was
//! asked, the write is refused.
//!
//! The last three are asked in one place, of every write, as [`crate::now_refuted`] is, since a quantity and a share of a
//! budget can be changed by more tools than the one that makes them. flo2-core's own; reflow2 works out no number.

use checks::ChecksError;
use kinds::calculation::WorkedOut;
use serde_json::{Map, Value, json};

use crate::answer::{Answer, Reply};
use crate::beliefs;
use crate::below::Below;
use crate::named_in_text;
use crate::numbers_with_no_origin;
use crate::rests_on::{self, Settles};
use crate::risks;

/// The numbers the call sent a calculation for.
const FIELD: &str = "worked_out";

/// The numbers its writes set off.
const AGAIN: &str = "worked_out_again";

/// The budgets they moved.
const BUDGETS: &str = "budgets_moved";

/// Put what the call had worked out on its reply; nothing when it sent no calculation.
pub(crate) fn put(reply: &mut Map<String, Value>, worked_out: &[WorkedOut]) {
    if !worked_out.is_empty() {
        reply.insert(FIELD.into(), json!(worked_out));
    }
}

/// The answer of a write with each calculation it set off and each budget it moved, when there are any. A reading that fails is the answer: what
/// the write did is then not known, and nothing of it is kept.
pub fn said<B: Below>(batch: &B::Batch, answer: Answer) -> Answer {
    let Answer::Reply(Reply::Data(mut reply)) = answer else {
        return answer;
    };
    let settles = match rests_on::of_a_write::<B>(batch) {
        Ok(Settles::AskFirst(words)) => return Answer::Refusal(words),
        Ok(Settles::Say(field)) => field,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    match set_off::<B>(batch, &reply) {
        Ok(fields) => {
            for (name, field) in fields {
                reply.insert(name.into(), field);
            }
            reply.extend(settles.map(|field| (rests_on::FIELD.to_string(), field)));
            Answer::Reply(Reply::Data(reply))
        }
        Err(e) => Answer::Failure(e.to_string()),
    }
}

fn set_off<B: Below>(
    batch: &B::Batch,
    reply: &Map<String, Value>,
) -> Result<Vec<(&'static str, Value)>, ChecksError> {
    let asked_for: Vec<&str> = reply
        .get(FIELD)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|w| w.get("calculation")?.as_str())
        .collect();
    let followed = B::followed(batch, &asked_for)?;
    let budgets = B::budgets_moved(B::before(batch), batch, &B::changes_so_far(batch)?)?;
    let no_origin = numbers_with_no_origin::of_a_write::<B>(batch)?;
    let ended = beliefs::of_a_write::<B>(batch)?;
    let named = named_in_text::of_a_write::<B>(batch)?;
    let happened = risks::of_a_write::<B>(batch)?;
    let mut fields = Vec::new();
    if !followed.is_empty() {
        fields.push((AGAIN, json!(followed)));
    }
    if !budgets.is_empty() {
        fields.push((BUDGETS, json!(budgets)));
    }
    fields.extend(no_origin.map(|field| (numbers_with_no_origin::ON_A_WRITE, field)));
    fields.extend(ended.map(|field| (beliefs::ON_A_WRITE, field)));
    fields.extend(named.map(|field| (named_in_text::ON_A_WRITE, field)));
    fields.extend(happened.map(|field| (risks::ON_A_WRITE, field)));
    Ok(fields)
}
