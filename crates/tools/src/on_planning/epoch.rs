//! `plan_epoch` and `close_increment` (detailed design 11 and 15). The first answers the epoch, as `add_epoch` does, and
//! the second what the close wrote (reflow2 0.105.0 `crates/reflow2-mcp/src/tools/temporal_tools.rs` and
//! `operate_tools.rs`).
//!
//! `plan_epoch` also takes `steps`, which reflow2 0.105.0 does not, and answers with one more field, `plan`
//! (interface 10, section 11; `crate::list::ADDED`).

use kinds::epoch::AddEpoch;
use planning::close::CloseIncrement;
use planning::plan::Step;
use serde_json::{Value, json};

use crate::answer::Answer;
use crate::below::Below;
use crate::on_kinds::{decode, nulled, refused};
use crate::served::GivenOf;

/// `plan_epoch`. The steps, which flo2-core adds, are taken out of the arguments before the rest is read: the
/// epoch's arguments are decoded into reflow2's request type, which refuses a name it does not know, and a null
/// for `steps` means none were given and unsets nothing. The reply is the epoch, as reflow2 answers it, and the
/// increment's `plan`.
pub(crate) fn plan_epoch<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let mut epochs = given.args.clone();
    let steps = match epochs.remove("steps") {
        None | Some(Value::Null) => Vec::new(),
        Some(steps) => {
            let only = serde_json::Map::from_iter([("steps".to_string(), steps)]);
            match decode::<Steps>("plan_epoch", &only) {
                Ok(given) => given.steps,
                Err(answer) => return answer,
            }
        }
    };
    let args: AddEpoch = match decode("plan_epoch", &epochs) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match B::plan_epoch(batch, args, &nulled(&epochs), steps) {
        Ok(planned) => {
            let mut reply = crate::record::shape(given.design, &planned.written.record);
            if !planned.written.unset.is_empty() {
                reply.insert("unset".into(), json!(planned.written.unset));
            }
            reply.insert("plan".into(), json!(planned.plan));
            Answer::data(Value::Object(reply))
        }
        Err(r) => refused(r),
    }
}

/// `plan_epoch`'s added argument, decoded on its own so that a fault in it is named as any argument's is.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Steps {
    steps: Vec<Step>,
}

/// `close_increment`. Which items scheduled for the increment are unfinished is `planning`'s reading, the
/// one `arrival_delta` makes, asked here of the design as the call finds it and handed to the close.
pub(crate) fn close_increment<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let args: CloseIncrement = match decode("close_increment", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    let unfinished = match B::unfinished_items(&*batch, &args.epoch_id) {
        Ok(unfinished) => unfinished,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    match B::close_increment(batch, args, &unfinished) {
        Ok(closed) => Answer::data(json!(closed)),
        Err(r) => refused(r),
    }
}
