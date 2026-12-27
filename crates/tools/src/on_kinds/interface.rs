//! The interface unit's tools: `add_interface` and `set_interface_spec` (detailed design 6 and 11).
//!
//! `add_interface`'s reply is the record, then the constructor's named fields in reflow2's order
//! (`crates/reflow2-mcp/src/tools/capture.rs`, `add_interface`). `set_interface_spec`'s is the record alone.

use crate::below::Below;
use serde_json::Value;

use super::{Named, decode, nulled, refused};
use crate::answer::Answer;
use crate::served::GivenOf;
use kinds::common::drawn::Drawn;
use kinds::interface::{AddInterface, SetInterfaceSpec};

/// `add_interface`.
pub(crate) fn add_interface<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let args: AddInterface = match decode("add_interface", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    let nulled = nulled(&given.args);
    let added = match B::add_interface(batch, given.search, args, &nulled) {
        Ok(added) => added,
        Err(r) => return refused(r),
    };
    let mut reply = crate::record::shape(given.design, &added.record);
    let drawn: &Drawn = &added.drawn;
    Named {
        unset: &added.unset,
        drawn,
        replaced: &[],
        judged_distinct: None,
        approver_not_drawn: None,
        source_note: None,
        loop_hint: added.loop_hint,
        search_first: added.search_first.as_ref(),
        revision: added.revision,
        rebuilt: &added.rebuilt,
    }
    .put(&mut reply, &given.session.held_back);
    Answer::data(Value::Object(reply))
}

/// `set_interface_spec`.
pub(crate) fn set_interface_spec<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let args: SetInterfaceSpec = match decode("set_interface_spec", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match B::set_interface_spec(batch, args) {
        Ok(record) => Answer::data(Value::Object(crate::record::shape(given.design, &record))),
        Err(r) => refused(r),
    }
}
