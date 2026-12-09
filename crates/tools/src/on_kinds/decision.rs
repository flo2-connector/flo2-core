//! The decision unit's tools served so far: `set_decision_status` and `set_quality_target` (detailed design 6 and
//! 11). `add_decision` comes with the typed links.
//!
//! `set_decision_status`'s reply is the record, then reflow2's notes (`crates/reflow2-mcp/src/tools/capture.rs`,
//! `with_approval_and_settled_question`): `carries_nobodys_name`, `name_still_reads_open`, `settled_question_prose`,
//! each only when it speaks. `set_quality_target`'s is the record alone.

use serde_json::{Value, json};

use super::{decode, refused};
use crate::answer::Answer;
use crate::served::Given;
use kinds::decision::{
    SetDecisionStatus, SetQualityTarget, set_quality_target as set_target, set_status,
};

/// `set_decision_status`.
pub fn set_decision_status(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let args: SetDecisionStatus = match decode("set_decision_status", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match set_status(batch, args) {
        Ok(moved) => {
            let mut reply = crate::record::shape(given.design, &moved.record);
            if let Some(note) = moved.carries_nobodys_name {
                reply.insert("carries_nobodys_name".into(), Value::String(note.into()));
            }
            if let Some(block) = moved.name_still_reads_open {
                reply.insert("name_still_reads_open".into(), json!(block));
            }
            if let Some(block) = moved.settled_question_prose {
                reply.insert("settled_question_prose".into(), json!(block));
            }
            Answer::data(Value::Object(reply))
        }
        Err(r) => refused(r),
    }
}

/// `set_quality_target`.
pub fn set_quality_target(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let args: SetQualityTarget = match decode("set_quality_target", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match set_target(batch, args) {
        Ok(record) => Answer::data(Value::Object(crate::record::shape(given.design, &record))),
        Err(r) => refused(r),
    }
}
