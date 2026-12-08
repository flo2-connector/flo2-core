//! The requirement unit's tools: `add_requirement`, `set_requirement_status` and `set_requirement_lineage`
//! (detailed design 6 and 11).
//!
//! Each reply is the record, then the unit's named fields in the order reflow2 0.105.0 puts them
//! (`crates/reflow2-mcp/src/tools/capture.rs`, `add_requirement`: `DrawnEdges::attach`, `KeptChoice::attach`,
//! `attach_not_drawn`, `with_source_note`, `with_capture_notes`; `set_requirement_status`: `with_approval_note`).
//! The fields a call unset sit on the record, as reflow2's `NodeDto::unset` puts them.

use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

use crate::answer::Answer;
use crate::arguments::{Transport, deserializer_refusal};
use crate::served::Given;
use kinds::requirement::{
    AddRequirement, LOOP_HINT, Refused, SetRequirementLineage, SetRequirementStatus, add,
    set_lineage, set_status,
};

/// The arguments sent as null, sorted, as reflow2's `Nullable` reads them: each is decoded as not given, and the
/// unit unsets it.
fn nulled(args: &Map<String, Value>) -> Vec<String> {
    let mut nulled: Vec<String> = args
        .iter()
        .filter(|(_, v)| v.is_null())
        .map(|(k, _)| k.clone())
        .collect();
    nulled.sort();
    nulled
}

fn decode<T: DeserializeOwned>(tool: &str, args: &Map<String, Value>) -> Result<T, Answer> {
    serde_json::from_value(Value::Object(args.clone())).map_err(|e| {
        let text = format!("failed to deserialize parameters: {e}");
        Answer::BadArguments(deserializer_refusal(tool, &text, Transport::Session).unwrap_or(text))
    })
}

fn refused(r: Refused) -> Answer {
    match r {
        Refused::Refusal(words) => Answer::Refusal(words),
        Refused::Failure(words) => Answer::Failure(words),
    }
}

/// `add_requirement`.
pub fn add_requirement(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let args: AddRequirement = match decode("add_requirement", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    let nulled = nulled(&given.args);
    let added = match add(batch, given.search, args, &nulled) {
        Ok(added) => added,
        Err(r) => return refused(r),
    };
    let mut reply = crate::record::shape(given.design, &added.record);
    if !added.unset.is_empty() {
        reply.insert("unset".into(), json!(added.unset));
    }
    if !added.drawn.is_empty() {
        reply.insert("edges_drawn".into(), json!(added.drawn.drawn));
        if !added.drawn.already_present.is_empty() {
            reply.insert(
                "edges_already_present".into(),
                json!(added.drawn.already_present),
            );
        }
    }
    if !added.replaced.is_empty() {
        reply.insert("replaced".into(), json!(added.replaced));
    }
    if let Some(judged) = &added.judged_distinct {
        reply.insert("judged_distinct".into(), json!(judged));
    }
    if let Some(note) = added.approver_not_drawn {
        reply.insert("approver_not_drawn".into(), Value::String(note));
    }
    if let Some(note) = added.source_note {
        reply.insert("source_note".into(), Value::String(note));
    }
    reply.insert("loop_hint".into(), Value::String(LOOP_HINT.into()));
    if let Some(found) = added.search_first.as_ref().filter(|f| f.speaks()) {
        reply.insert("search_first".into(), json!(found));
    }
    if let Some(mut revision) = added.revision {
        revision.edge_aware(added.drawn.drawn.len());
        reply.insert("revision".into(), json!(revision));
    }
    crate::on_the_rest::search_design::report_rebuilt(&mut reply, &added.rebuilt);
    Answer::data(Value::Object(reply))
}

/// `set_requirement_status`.
pub fn set_requirement_status(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let args: SetRequirementStatus = match decode("set_requirement_status", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match set_status(batch, args) {
        Ok(moved) => {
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
pub fn set_requirement_lineage(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let args: SetRequirementLineage = match decode("set_requirement_lineage", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match set_lineage(batch, args) {
        Ok(record) => Answer::data(Value::Object(crate::record::shape(given.design, &record))),
        Err(r) => refused(r),
    }
}
