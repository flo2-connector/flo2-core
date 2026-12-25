//! The decision unit's tools: `add_decision`, `set_decision_status` and `set_quality_target` (detailed design 6 and
//! 11).
//!
//! `add_decision`'s reply is the record with a constructor's named fields (`crates/reflow2-mcp/src/tools/capture.rs`,
//! `add_decision`): the links drawn and found, what a `replaces` or `distinct_from` kept, why an approver was not
//! drawn, the landing hint, `name_still_reads_open`, `absorbed_markup`, `search_first` and `revision`.
//!
//! `set_decision_status`'s reply is the record, then reflow2's notes (`crates/reflow2-mcp/src/tools/capture.rs`,
//! `with_approval_and_settled_question`): `carries_nobodys_name`, `name_still_reads_open`, `settled_question_prose`,
//! each only when it speaks. `set_quality_target`'s is the record alone.

use serde_json::{Value, json};

use super::{Named, decode, nulled, refused, scheduled_for};
use crate::answer::Answer;
use crate::now_refuted;
use crate::served::Given;
use schema::names;

use kinds::decision::{
    AddDecision, SetDecisionStatus, SetQualityTarget, add, landing_hint,
    set_quality_target as set_target, set_status,
};

/// `add_decision`.
pub(crate) fn add_decision(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    // `scheduled_for` is flo2-core's own: it is taken out before reflow2's arguments are read.
    let (sent, increment) = scheduled_for::taken(&given.args);
    let args: AddDecision = match decode("add_decision", &sent) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    // As in reflow2, a decision written with no relation is not asked what it turned refuted.
    let relates = args.related_to.is_some() || args.no_relation_note.is_some();
    let attacks = now_refuted::reviewed(&args.id, args.related_to.as_ref());
    let by = relates.then_some(args.id.as_str());
    let watched = match now_refuted::watch(batch, by, &attacks) {
        Ok(watched) => watched,
        Err(answer) => return answer,
    };
    let added = match add(batch, given.search, &given.design.id, args, &nulled(&sent)) {
        Ok(added) => added,
        Err(r) => return refused(r),
    };
    // The accepted record goes to the increment the call named, in this batch; a refusal ends the call with
    // nothing written.
    if let Some(answer) = scheduled_for::place(
        batch,
        names::record::DECISION,
        &added.record.id,
        increment.as_deref(),
    ) {
        return answer;
    }
    let hint = landing_hint(
        added.landed.as_deref(),
        added.owner_can_settle,
        crate::writers::is_served("ask_question"),
    );
    let mut reply = crate::record::shape(given.design, &added.record);
    Named {
        unset: &added.unset,
        drawn: &added.drawn,
        replaced: &added.replaced,
        judged_distinct: added.judged_distinct.as_ref(),
        approver_not_drawn: added.approver_not_drawn.as_deref(),
        source_note: None,
        loop_hint: &hint,
        search_first: added.search_first.as_ref(),
        revision: added.revision,
        rebuilt: &added.rebuilt,
    }
    .put(&mut reply, &given.session.held_back);
    if let Some(block) = added.name_still_reads_open {
        reply.insert("name_still_reads_open".into(), json!(block));
    }
    if let Some(markup) = added.absorbed_markup {
        reply.insert("absorbed_markup".into(), json!(markup));
    }
    if let Err(answer) = now_refuted::put(&*batch, &watched, &mut reply) {
        return answer;
    }
    Answer::data(Value::Object(reply))
}

/// `set_decision_status`.
pub(crate) fn set_decision_status(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let (sent, increment) = scheduled_for::taken(&given.args);
    let args: SetDecisionStatus = match decode("set_decision_status", &sent) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match set_status(batch, args) {
        Ok(moved) => {
            if let Some(answer) = scheduled_for::place(
                batch,
                names::record::DECISION,
                &moved.record.id,
                increment.as_deref(),
            ) {
                return answer;
            }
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
pub(crate) fn set_quality_target(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let args: SetQualityTarget = match decode("set_quality_target", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match set_target(batch, args) {
        Ok(record) => Answer::data(Value::Object(crate::record::shape(given.design, &record))),
        Err(r) => refused(r),
    }
}
