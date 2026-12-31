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

use crate::below::Below;
use serde_json::{Value, json};

use super::{Named, decode, nulled, refused, scheduled_for};
use crate::answer::Answer;
use crate::served::GivenOf;
use schema::names;

use kinds::decision::{AddDecision, SetDecisionStatus, SetQualityTarget, landing_hint};

/// `add_decision`.
pub(crate) fn add_decision<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    // `scheduled_for` is flo2-core's own: it is taken out before reflow2's arguments are read.
    let (sent, increment) = scheduled_for::taken(&given.args);
    let args: AddDecision = match decode("add_decision", &sent) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    let added = match B::add_decision(batch, given.search, &given.design.id, args, &nulled(&sent)) {
        Ok(added) => added,
        Err(r) => return refused(r),
    };
    // The accepted record goes to the increment the call named, in this batch; a refusal ends the call with
    // nothing written.
    if let Some(answer) = scheduled_for::place::<B>(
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
    crate::worked_out::put(&mut reply, &added.worked_out);
    if let Some(block) = added.name_still_reads_open {
        reply.insert("name_still_reads_open".into(), json!(block));
    }
    if let Some(markup) = added.absorbed_markup {
        reply.insert("absorbed_markup".into(), json!(markup));
    }
    Answer::data(Value::Object(reply))
}

/// `set_decision_status`.
pub(crate) fn set_decision_status<B: Below>(
    given: &GivenOf<'_, B>,
    batch: &mut B::Batch,
) -> Answer {
    let (sent, increment) = scheduled_for::taken(&given.args);
    let args: SetDecisionStatus = match decode("set_decision_status", &sent) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match B::set_decision_status(batch, args) {
        Ok(moved) => {
            if let Some(answer) = scheduled_for::place::<B>(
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
pub(crate) fn set_quality_target<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let args: SetQualityTarget = match decode("set_quality_target", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match B::set_quality_target(batch, args) {
        Ok(record) => Answer::data(Value::Object(crate::record::shape(given.design, &record))),
        Err(r) => refused(r),
    }
}
