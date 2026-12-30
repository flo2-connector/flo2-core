//! The epoch and release unit's tools: `add_epoch`, `add_release` and `release_includes_all` (detailed design 6 and 11).
//! The two constructors answer the record, with `unset` when a null unset a field (reflow2's `NodeDto` through
//! `node_after_unset`), and `release_includes_all` its manifest (`crates/reflow2-mcp/src/tools/temporal_tools.rs`).
//! `plan_epoch` and `close_increment` stand with the rest that is said of increments (`on_planning/epoch.rs`).

use crate::below::Below;
use serde_json::{Value, json};

use super::{decode, nulled, refused};
use crate::answer::Answer;
use crate::served::GivenOf;
use kinds::epoch::includes_all::IncludesAll;
use kinds::epoch::{AddEpoch, AddRelease, Written};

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
    match B::add_epoch(batch, args, &nulled(&given.args), false) {
        Ok(w) => written(given, w),
        Err(r) => refused(r),
    }
}

/// `add_release`.
pub(crate) fn add_release<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let args: AddRelease = match decode("add_release", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match B::add_release(batch, args, &nulled(&given.args)) {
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
    match B::includes_all(batch, args) {
        Ok(manifest) => Answer::data(json!(manifest)),
        Err(r) => refused(r),
    }
}
