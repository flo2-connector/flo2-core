//! The artifact unit's tools: `add_artifact`, `link_artifact`, `set_artifact_checksums` and `realizes` (detailed
//! design 6 and 11), answering as reflow2 0.105.0's `crates/reflow2-mcp/src/tools/built.rs` does: a record, with
//! `unset` and `inputs` when there are any; the link made, with what was measured; the bulk report; the link drawn.

use crate::below::Below;
use graph::GraphError;
use graph::Reader;
use schema::names;
use serde_json::{Map, Value, json};

use super::{decode, nulled, refused};
use crate::answer::Answer;
use crate::served::GivenOf;
use kinds::Refused;
use kinds::artifact::checksums::{Checksums, SetChecksums, set_artifact_checksums as accept};
use kinds::artifact::register::{
    AddArtifact, LINK_LOOP_HINT, LinkArtifact, Realizes, add_artifact as add,
    link_artifact as link, realizes as draw,
};
use kinds::common::bulk::rejected_words;
use kinds::common::resolve::{Unresolved, resolve};

fn resolved(batch: &dyn Reader, given: Option<&str>, id: &str) -> Result<String, Answer> {
    resolve(batch, given, id, "target_type").map_err(|u| match u {
        Unresolved::Refusal(words) => Answer::BadArguments(words),
        Unresolved::Failure(words) => Answer::Failure(words),
    })
}

/// `add_artifact`.
pub(crate) fn add_artifact<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let args: AddArtifact = match decode("add_artifact", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match add(batch, args, &nulled(&given.args)) {
        Ok(added) => {
            let mut reply = crate::record::shape(given.design, &added.record);
            if !added.unset.is_empty() {
                reply.insert("unset".into(), json!(added.unset));
            }
            if let Some(inputs) = added.inputs {
                reply.insert("inputs".into(), json!(inputs));
            }
            Answer::data(Value::Object(reply))
        }
        Err(r) => refused(r),
    }
}

/// `link_artifact`.
pub(crate) fn link_artifact<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let args: LinkArtifact = match decode("link_artifact", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    let target_type = match resolved(batch, args.target_type.as_deref(), &args.target_id) {
        Ok(t) => t,
        Err(answer) => return answer,
    };
    match link(batch, args, &target_type) {
        Ok(linked) => {
            let mut reply = match serde_json::to_value(&linked) {
                Ok(Value::Object(map)) => map,
                Ok(_) | Err(_) => {
                    return Answer::Failure("link_artifact: its reply did not serialise".into());
                }
            };
            // reflow2's hint names two tools; until both are served it is left out (interface 10, rule 7). Its
            // end-of-batch clause is said by what is held back on this call (detailed design 11, choice L3).
            if crate::writers::names_only_served(LINK_LOOP_HINT) {
                let hint = crate::hints::worded(LINK_LOOP_HINT, &given.session.held_back);
                reply.insert("loop_hint".into(), Value::String(hint.into_owned()));
            }
            Answer::data(Value::Object(reply))
        }
        Err(r) => refused(r),
    }
}

/// `set_artifact_checksums`.
pub(crate) fn set_artifact_checksums<B: Below>(
    given: &GivenOf<'_, B>,
    batch: &mut B::Batch,
) -> Answer {
    let args: SetChecksums = match decode("set_artifact_checksums", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match accept(batch, args) {
        Ok(outcome) => match checksums_reply(given, outcome) {
            Ok(reply) => Answer::data(reply),
            // reflow2 also hands the failures over as the error's data; an answer here carries words only, and
            // every failure is in them.
            Err(words) => Answer::Refusal(words),
        },
        Err(r) => refused(r),
    }
}

/// `set_artifact_checksums`' reply, as `add_change_event` with checksums gives it too: the report, or the refusal
/// of a batch with a failure in it.
pub(crate) fn checksums_reply<B: Below>(
    given: &GivenOf<'_, B>,
    outcome: Checksums,
) -> Result<Value, String> {
    let measurements = |ids: &[String]| -> Vec<Value> {
        ids.iter()
            .map(|id| json!({"artifact_id": id, "measurement": {"basis": "asserted"}}))
            .collect()
    };
    match outcome {
        Checksums::Applied { items, measured } => {
            let items: Vec<Value> = items
                .iter()
                .map(|a| {
                    json!({
                        "artifact": Value::Object(crate::record::shape(given.design, &a.artifact)),
                        "change_event_id": a.change_event_id,
                    })
                })
                .collect();
            Ok(json!({
                "applied": true,
                "written": items.len(),
                "items": items,
                "measurements": measurements(&measured),
            }))
        }
        Checksums::Checked {
            accepted,
            failures,
            measured,
        } => Ok(json!({
            "check_only": true,
            "applied": false,
            "checked": accepted + failures.len(),
            "would_apply": failures.is_empty(),
            "note": kinds::common::bulk::checked_note(&failures),
            "failures": failures,
            "measurements": measurements(&measured),
        })),
        Checksums::Rejected { failures } => Err(rejected_words(&failures)),
    }
}

/// `realizes`.
pub(crate) fn realizes<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let args: Realizes = match decode("realizes", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    let target_type = match resolved(batch, args.target_type.as_deref(), &args.target_id) {
        Ok(t) => t,
        Err(answer) => return answer,
    };
    match draw(
        batch,
        &args.artifact_id,
        &target_type,
        &args.target_id,
        args.completeness.as_deref(),
        args.conformance.as_deref(),
    ) {
        Ok(properties) => {
            let mut reply = Map::new();
            reply.insert("edge_type".into(), json!(names::link::REALIZES));
            reply.insert("from_id".into(), json!(args.artifact_id));
            reply.insert("graph_id".into(), json!(given.design.id));
            reply.insert("properties".into(), json!(properties));
            reply.insert("to_id".into(), json!(args.target_id));
            Answer::data(Value::Object(reply))
        }
        // A target the link does not allow names what does, as reflow2's `dyno_err` does for an invalid edge.
        Err(GraphError::RefusedBySchema(r)) if r.kind == schema::RefusalKind::EndNotAllowed => {
            Answer::Refusal(format!(
                "{}{}",
                GraphError::RefusedBySchema(r.clone()),
                crate::on_links::invalid_pair_detail(names::record::ARTIFACT, &target_type)
            ))
        }
        Err(e) => refused(Refused::from(e)),
    }
}
