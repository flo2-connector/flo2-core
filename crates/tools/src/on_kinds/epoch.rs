//! The epoch and release unit's tools: `add_epoch`, `plan_epoch`, `close_increment`, `add_release` and
//! `release_includes_all` (detailed design 6 and 11). The three constructors answer the record, with `unset` when a
//! null unset a field (reflow2's `NodeDto` through `node_after_unset`); `release_includes_all` answers its manifest
//! and `close_increment` what the close wrote (`crates/reflow2-mcp/src/tools/temporal_tools.rs` and
//! `operate_tools.rs`).

use serde_json::{Value, json};

use super::{decode, nulled, refused};
use crate::answer::Answer;
use crate::served::Given;
use kinds::epoch::close::{CloseIncrement, close};
use kinds::epoch::includes_all::{IncludesAll, includes_all};
use kinds::epoch::{AddEpoch, AddRelease, Written, add, add_release as add_a_release};

fn written(given: &Given<'_>, w: Written) -> Answer {
    let mut reply = crate::record::shape(given.design, &w.record);
    if !w.unset.is_empty() {
        reply.insert("unset".into(), json!(w.unset));
    }
    Answer::data(Value::Object(reply))
}

fn epoch(given: &Given<'_>, batch: &mut graph::Batch, planned: bool) -> Answer {
    let tool = if planned { "plan_epoch" } else { "add_epoch" };
    let args: AddEpoch = match decode(tool, &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match add(batch, args, &nulled(&given.args), planned) {
        Ok(w) => written(given, w),
        Err(r) => refused(r),
    }
}

/// `add_epoch`.
pub(crate) fn add_epoch(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    epoch(given, batch, false)
}

/// `plan_epoch`.
pub(crate) fn plan_epoch(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    epoch(given, batch, true)
}

/// `close_increment`. Which items scheduled for the increment are unfinished is `checks`' reading of delivery, the
/// one `arrival_delta` makes, asked here of the design as the call finds it and handed to the unit, which may not
/// use `checks`.
pub(crate) fn close_increment(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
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
pub(crate) fn add_release(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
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
pub(crate) fn release_includes_all(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let args: IncludesAll = match decode("release_includes_all", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match includes_all(batch, args) {
        Ok(manifest) => Answer::data(json!(manifest)),
        Err(r) => refused(r),
    }
}
