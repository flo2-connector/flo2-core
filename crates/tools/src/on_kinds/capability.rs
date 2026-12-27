//! The capability unit's tools: `add_capability` and `set_capability_status` (detailed design 6 and 11).
//!
//! `add_capability`'s reply is the record, then the constructor's named fields in reflow2's order
//! (`crates/reflow2-mcp/src/tools/capture.rs`, `add_capability`). `set_capability_status`'s is the record, then
//! `prose_currency` when the status moved past prose the call did not touch (reflow2's `with_prose_currency`).

use crate::below::Below;
use serde_json::{Value, json};

use super::{Named, decode, nulled, refused};
use crate::answer::Answer;
use crate::served::GivenOf;
use kinds::capability::{AddCapability, SetCapabilityStatus};

/// `add_capability`.
pub(crate) fn add_capability<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let args: AddCapability = match decode("add_capability", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    let nulled = nulled(&given.args);
    let added = match B::add_capability(batch, given.search, args, &nulled) {
        Ok(added) => added,
        Err(r) => return refused(r),
    };
    let mut reply = crate::record::shape(given.design, &added.record);
    Named {
        unset: &added.unset,
        drawn: &added.drawn,
        replaced: &added.replaced,
        judged_distinct: added.judged_distinct.as_ref(),
        approver_not_drawn: None,
        source_note: None,
        loop_hint: added.loop_hint,
        search_first: added.search_first.as_ref(),
        revision: added.revision,
        rebuilt: &added.rebuilt,
    }
    .put(&mut reply, &given.session.held_back);
    crate::delivery_standing::on_a_write(&*batch, added.coverage_not_said.iter(), &mut reply);
    Answer::data(Value::Object(reply))
}

/// `set_capability_status`.
pub(crate) fn set_capability_status<B: Below>(
    given: &GivenOf<'_, B>,
    batch: &mut B::Batch,
) -> Answer {
    let args: SetCapabilityStatus = match decode("set_capability_status", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match B::set_capability_status(batch, args) {
        Ok(moved) => {
            let mut reply = crate::record::shape(given.design, &moved.record);
            if let Some(note) = moved.prose_currency {
                reply.insert("prose_currency".into(), json!(note));
            }
            Answer::data(Value::Object(reply))
        }
        Err(r) => refused(r),
    }
}
