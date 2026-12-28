//! The change event and snapshot unit's tools: `snapshot_before_change` and `add_change_event` (detailed design 6 and
//! 11), answering as reflow2 0.105.0's `crates/reflow2-mcp/src/tools/temporal_tools.rs` does.
//! `snapshot_before_change` answers `{prior_snapshot, current}`, each a record or null, and `absorbed_markup` when its
//! `name` swallowed the reason (`rationale`, an argument of flo2-core's own; interface 10, section 11); `add_change_event` answers
//! the event, what it changed and answered, and the notes reflow2 adds, with the checksums it accepted when it
//! named files (asked of `kinds`, not of `set_artifact_checksums`' handler, which shares only the reply's shape).

use crate::below::Below;
use serde_json::{Map, Value, json};

use super::{decode, nulled, refused};
use crate::answer::Answer;
use crate::served::GivenOf;
use kinds::change_event::{AddChangeEvent, SnapshotBeforeChange, UNDATED};

/// `snapshot_before_change`.
pub(crate) fn snapshot_before_change<B: Below>(
    given: &GivenOf<'_, B>,
    batch: &mut B::Batch,
) -> Answer {
    let args: SnapshotBeforeChange = match decode("snapshot_before_change", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match B::snapshot_before_change(batch, args) {
        Ok(recorded) => {
            let mut reply = Map::new();
            reply.insert(
                "prior_snapshot".into(),
                recorded.prior_snapshot.map_or(Value::Null, |s| {
                    Value::Object(crate::record::shape(given.design, &s))
                }),
            );
            reply.insert(
                "current".into(),
                Value::Object(crate::record::shape(given.design, &recorded.current)),
            );
            if let Some(markup) = &recorded.absorbed_markup {
                reply.insert("absorbed_markup".into(), json!(markup));
            }
            Answer::data(Value::Object(reply))
        }
        Err(r) => refused(r),
    }
}

/// `add_change_event`.
pub(crate) fn add_change_event<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let args: AddChangeEvent = match decode("add_change_event", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    let id = args.id.clone();
    let finishes: Option<Vec<String>> = args
        .finishes
        .as_ref()
        .map(|steps| steps.iter().map(|s| s.item_id.clone()).collect());
    let added = match B::add_change_event(batch, args, &nulled(&given.args)) {
        Ok(added) => added,
        Err(r) => return refused(r),
    };
    let mut event = crate::record::shape(given.design, &added.event);
    if !added.unset.is_empty() {
        event.insert("unset".into(), json!(added.unset));
    }
    let dated = added.event.properties.contains_key("detected_at");
    let mut reply = Map::new();
    reply.insert("event".into(), Value::Object(event));
    let changed: Vec<Value> = added
        .changed
        .iter()
        .map(|(node_id, action)| json!({"node_id": node_id, "action": action}))
        .collect();
    reply.insert("changed".into(), json!(changed));
    if let Some(answers) = &added.answers {
        let answers: Vec<Value> = answers
            .iter()
            .map(|(finding_id, note)| json!({"finding_id": finding_id, "note": note}))
            .collect();
        reply.insert("answers".into(), json!(answers));
    }
    // What the change says of the steps of the open increments, read in the batch as the change leaves it.
    let of_the_steps = (|| {
        let named = finishes.iter().flatten().cloned().collect();
        let answered = finishes
            .as_ref()
            .map(|ids| crate::steps::finishes::<B>(&*batch, ids))
            .transpose()?;
        let asked = crate::steps::not_named::<B>(&*batch, &id, &named)?;
        Ok::<_, checks::ChecksError>((answered, asked))
    })();
    match of_the_steps {
        Ok((answered, asked)) => {
            if let Some(steps) = answered {
                reply.insert(crate::steps::FINISHES.into(), steps);
            }
            if let Some(steps) = asked {
                reply.insert(crate::steps::NOT_NAMED.into(), steps);
            }
        }
        Err(failure) => return Answer::Failure(failure.to_string()),
    }
    if added.touched_files > 0 {
        reply.insert(
            "next_step".into(),
            Value::String(format!(
                "this change touched {} registered file(s) whose checksums it did not accept: send this call again \
                 with them in `checksums` (each `{{artifact_id, checksum?}}`), or accept them with \
                 set_artifact_checksums (disposition `design_updated`, `design_change_event_id` {id:?}), so the \
                 files and the change are one record",
                added.touched_files
            )),
        );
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
    if let Some(markup) = &added.absorbed_markup {
        reply.insert("absorbed_markup".into(), json!(markup));
    }
    if !dated {
        reply.insert("undated".into(), Value::String(UNDATED.into()));
    }
    if let Some(outcome) = added.checksums {
        match super::artifact::checksums_reply(given, outcome) {
            Ok(accepted) => {
                reply.insert("checksums".into(), accepted);
            }
            Err(words) => return Answer::Refusal(words),
        }
    }
    Answer::data(Value::Object(reply))
}
