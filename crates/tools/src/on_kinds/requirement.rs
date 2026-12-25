//! The requirement unit's tools: `add_requirement`, `set_requirement_status` and `set_requirement_lineage`
//! (detailed design 6 and 11).
//!
//! Each reply is the record, then the unit's named fields in the order reflow2 0.105.0 puts them
//! (`crates/reflow2-mcp/src/tools/capture.rs`, `add_requirement`: `DrawnEdges::attach`, `KeptChoice::attach`,
//! `attach_not_drawn`, `with_source_note`, `with_capture_notes`; `set_requirement_status`: `with_approval_note`).
//! The fields a call unset sit on the record, as reflow2's `NodeDto::unset` puts them.

use serde_json::Value;

use super::{Named, decode, nulled, refused, scheduled_for};
use crate::answer::Answer;
use crate::now_refuted;
use crate::served::Given;
use schema::names;

use kinds::requirement::{
    AddRequirement, LOOP_HINT, SetRequirementLineage, SetRequirementStatus, add, set_lineage,
    set_status,
};

/// `add_requirement`.
pub(crate) fn add_requirement(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    // `scheduled_for` is flo2-core's own: it is taken out before reflow2's arguments are read.
    let (sent, increment) = scheduled_for::taken(&given.args);
    let args: AddRequirement = match decode("add_requirement", &sent) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    let nulled = nulled(&sent);
    let watched = match now_refuted::watch(batch, Some(&args.id), &[]) {
        Ok(watched) => watched,
        Err(answer) => return answer,
    };
    let added = match add(batch, given.search, args, &nulled) {
        Ok(added) => added,
        Err(r) => return refused(r),
    };
    // The accepted record goes to the increment the call named, in this batch; a refusal ends the call with
    // nothing written.
    if let Some(answer) = scheduled_for::place(
        batch,
        names::record::REQUIREMENT,
        &added.record.id,
        increment.as_deref(),
    ) {
        return answer;
    }
    let mut reply = crate::record::shape(given.design, &added.record);
    Named {
        unset: &added.unset,
        drawn: &added.drawn,
        replaced: &added.replaced,
        judged_distinct: added.judged_distinct.as_ref(),
        approver_not_drawn: added.approver_not_drawn.as_deref(),
        source_note: added.source_note.as_deref(),
        loop_hint: LOOP_HINT,
        search_first: added.search_first.as_ref(),
        revision: added.revision,
        rebuilt: &added.rebuilt,
    }
    .put(&mut reply, &given.session.held_back);
    if let Err(answer) = now_refuted::put(&*batch, &watched, &mut reply) {
        return answer;
    }
    Answer::data(Value::Object(reply))
}

/// `set_requirement_status`.
pub(crate) fn set_requirement_status(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let (sent, increment) = scheduled_for::taken(&given.args);
    let args: SetRequirementStatus = match decode("set_requirement_status", &sent) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match set_status(batch, args) {
        Ok(moved) => {
            if let Some(answer) = scheduled_for::place(
                batch,
                names::record::REQUIREMENT,
                &moved.record.id,
                increment.as_deref(),
            ) {
                return answer;
            }
            let mut reply = crate::record::shape(given.design, &moved.record);
            if let Some(note) = moved.carries_nobodys_name {
                reply.insert("carries_nobodys_name".into(), Value::String(note.into()));
            }
            Answer::data(Value::Object(reply))
        }
        Err(r) => refused(r),
    }
}

/// `set_requirement_lineage`.
pub(crate) fn set_requirement_lineage(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let args: SetRequirementLineage = match decode("set_requirement_lineage", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match set_lineage(batch, args) {
        Ok(record) => Answer::data(Value::Object(crate::record::shape(given.design, &record))),
        Err(r) => refused(r),
    }
}
