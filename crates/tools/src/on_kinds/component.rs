//! The part unit's tool: `add_component` (detailed design 6 and 11).
//!
//! Its reply is the record, then the constructor's named fields in reflow2's order
//! (`crates/reflow2-mcp/src/tools/capture.rs`, `add_component`). reflow2's hint after a part is written points to
//! its defect report, which flo2-core does not keep, so no hint is given (interface 10, rule 7 and section 8).

use crate::below::Below;
use serde_json::Value;

use super::{Named, decode, nulled, refused};
use crate::answer::Answer;
use crate::served::GivenOf;
use kinds::component::AddComponent;

/// `add_component`.
pub(crate) fn add_component<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let args: AddComponent = match decode("add_component", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    let nulled = nulled(&given.args);
    let added = match B::add_component(batch, given.search, args, &nulled) {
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
        loop_hint: "",
        search_first: added.search_first.as_ref(),
        revision: added.revision,
        rebuilt: &added.rebuilt,
    }
    .put(&mut reply, &given.session.held_back);
    Answer::data(Value::Object(reply))
}
