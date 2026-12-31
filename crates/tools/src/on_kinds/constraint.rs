//! The constraint unit's tool: `add_constraint` (detailed design 6 and 11). Its reply is the record, then the
//! constructor's named fields in reflow2's order (`crates/reflow2-mcp/src/tools/capture.rs`, `add_constraint`).

use crate::below::Below;
use serde_json::Value;

use super::{Named, decode, nulled, refused};
use crate::answer::Answer;
use crate::served::GivenOf;
use kinds::constraint::{AddConstraint, LOOP_HINT};

/// `add_constraint`.
pub(crate) fn add_constraint<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let args: AddConstraint = match decode("add_constraint", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    let nulled = nulled(&given.args);
    let added = match B::add_constraint(batch, given.search, args, &nulled) {
        Ok(added) => added,
        Err(r) => return refused(r),
    };
    let mut reply = crate::record::shape(given.design, &added.record);
    Named {
        unset: &added.unset,
        drawn: &added.drawn,
        replaced: &[],
        judged_distinct: added.judged_distinct.as_ref(),
        approver_not_drawn: None,
        source_note: added.source_note.as_deref(),
        loop_hint: LOOP_HINT,
        search_first: added.search_first.as_ref(),
        revision: added.revision,
        rebuilt: &added.rebuilt,
    }
    .put(&mut reply, &given.session.held_back);
    crate::worked_out::put(&mut reply, added.worked_out.as_slice());
    Answer::data(Value::Object(reply))
}
