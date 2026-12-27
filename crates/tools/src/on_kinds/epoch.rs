//! The epoch and release unit's tools: `add_epoch`, `plan_epoch`, `close_increment`, `add_release` and
//! `release_includes_all` (detailed design 6 and 11). The three constructors answer the record, with `unset` when a
//! null unset a field (reflow2's `NodeDto` through `node_after_unset`); `release_includes_all` answers its manifest
//! and `close_increment` what the close wrote (`crates/reflow2-mcp/src/tools/temporal_tools.rs` and
//! `operate_tools.rs`).
//!
//! `plan_epoch` also takes `steps`, which reflow2 0.105.0 does not, and answers with one more field, `plan`
//! (interface 10, section 11; `crate::list::ADDED`).

use crate::below::Below;
use serde_json::{Value, json};

use super::{decode, nulled, refused};
use crate::answer::Answer;
use crate::served::GivenOf;
use kinds::epoch::close::{CloseIncrement, close};
use kinds::epoch::includes_all::{IncludesAll, includes_all};
use kinds::epoch::plan::{Step, plan};
use kinds::epoch::{AddEpoch, AddRelease, Written, add, add_release as add_a_release};

fn written<B: Below>(given: &GivenOf<'_, B>, w: Written) -> Answer {
    let mut reply = crate::record::shape(given.design, &w.record);
    if !w.unset.is_empty() {
        reply.insert("unset".into(), json!(w.unset));
    }
    Answer::data(Value::Object(reply))
}

/// `add_epoch`.
pub(crate) fn add_epoch<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let args: AddEpoch = match decode("add_epoch", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match add(batch, args, &nulled(&given.args), false) {
        Ok(w) => written(given, w),
        Err(r) => refused(r),
    }
}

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
    match plan(batch, args, &nulled(&epochs), steps) {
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

/// `close_increment`. Which items scheduled for the increment are unfinished is `checks`' reading of delivery, the
/// one `arrival_delta` makes, asked here of the design as the call finds it and handed to the unit, which may not
/// use `checks`.
pub(crate) fn close_increment<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let args: CloseIncrement = match decode("close_increment", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    let unfinished = match checks::reports::arrival::unfinished_items(&*batch, &args.epoch_id) {
        Ok(unfinished) => unfinished,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    match close(batch, args, &unfinished) {
        Ok(closed) => Answer::data(json!(closed)),
        Err(r) => refused(r),
    }
}

/// `add_release`.
pub(crate) fn add_release<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let args: AddRelease = match decode("add_release", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match add_a_release(batch, args, &nulled(&given.args)) {
        Ok(w) => written(given, w),
        Err(r) => refused(r),
    }
}

/// `release_includes_all`.
pub(crate) fn release_includes_all<B: Below>(
    given: &GivenOf<'_, B>,
    batch: &mut B::Batch,
) -> Answer {
    let args: IncludesAll = match decode("release_includes_all", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match includes_all(batch, args) {
        Ok(manifest) => Answer::data(json!(manifest)),
        Err(r) => refused(r),
    }
}
