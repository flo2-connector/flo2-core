//! What a recorded change says of the steps of an increment, and what a write says when it leaves an increment with
//! nothing open (the owner's word of 2026-12-28; interface 10, section 11, "`add_change_event`: the argument `finishes`").
//! flo2-core's own.
//!
//! What a step is missing is `planning`'s one reading (`planning::step`); the words are here, each once. A step is
//! never marked: naming it says whether its evidence is there.

use std::collections::BTreeSet;

use checks::ChecksError;
use checks::plans::Open;
use graph::Reader;
use planning::step::{Missing, Step};
use serde_json::{Map, Value, json};

use crate::below::Below;

/// The field of a recorded change's reply that answers the argument of the same name.
pub(crate) const FINISHES: &str = "finishes";
/// The field that asks about the steps a change touched and did not name.
pub(crate) const NOT_NAMED: &str = "steps_not_named";
/// The member of a write's `increment` that says an increment has nothing open left.
pub(crate) const NOTHING_LEFT: &str = "nothing_left";

/// How many steps not named are listed; the rest are counted.
const LISTED: usize = 10;

/// What stands behind each step a change named as finished, for each open increment it is scheduled for.
pub(crate) fn finishes<B: Below>(view: &dyn Reader, ids: &[String]) -> Result<Value, ChecksError> {
    let steps: Vec<Value> = B::steps_read(view, ids)?
        .iter()
        .map(|step| {
            let mut entry = Map::new();
            entry.insert("item_id".into(), step.item_id.as_str().into());
            entry.insert("epoch_id".into(), step.epoch_id.as_str().into());
            entry.insert("reads_done".into(), step.missing.is_empty().into());
            if !step.missing.is_empty() {
                let missing: Vec<String> = step.missing.iter().map(words).collect();
                entry.insert("missing".into(), json!(missing));
            }
            Value::Object(entry)
        })
        .collect();
    Ok(Value::Array(steps))
}

/// The open steps the change touched and did not name, with the one ask; nothing when there is none.
pub(crate) fn not_named<B: Below>(
    view: &dyn Reader,
    event: &str,
    named: &BTreeSet<String>,
) -> Result<Option<Value>, ChecksError> {
    let steps = B::steps_not_named(view, event, named)?;
    if steps.is_empty() {
        return Ok(None);
    }
    let items: Vec<Value> = steps.iter().take(LISTED).map(shown).collect();
    Ok(Some(json!({
        "count": steps.len(),
        "items": items,
        "ask": format!(
            "Did this change finish any of these steps? If it did, send add_change_event again with the id '{event}' \
             and the step in `finishes`; the reply says what it still needs to read done. If it did not, there is \
             nothing to do."
        ),
    })))
}

fn shown(step: &Step) -> Value {
    let mut entry = Map::new();
    entry.insert("item_id".into(), step.item_id.as_str().into());
    if let Some(name) = &step.name {
        entry.insert("name".into(), name.as_str().into());
        if step.name_cut {
            entry.insert("name_cut".into(), true.into());
        }
    }
    entry.insert("epoch_id".into(), step.epoch_id.as_str().into());
    Value::Object(entry)
}

/// The open increments among `touched` that a write left with nothing open, but for the ones this session was asked
/// about, which are in `asked`; the ones named now are put there, and one that is open again is taken out.
pub(crate) fn nothing_left<B: Below>(
    view: &dyn Reader,
    open: &[Open],
    touched: &BTreeSet<String>,
    asked: &mut BTreeSet<String>,
) -> Result<Option<Value>, ChecksError> {
    if touched.is_empty() {
        return Ok(None);
    }
    let done = B::nothing_left(view, touched)?;
    asked.retain(|id| !touched.contains(id) || done.iter().any(|(at, _)| at == id));
    let mut all = Vec::new();
    for (id, steps) in &done {
        if !asked.insert(id.clone()) {
            continue;
        }
        let Some(open) = open.iter().find(|o| &o.epoch_id == id) else {
            continue;
        };
        let mut entry = crate::increment::named(open);
        entry["steps_done"] = json!(steps);
        entry["ask"] = format!(
            "Every step of '{id}' reads done. Ask the owner whether it is shown working and is to be closed: on \
             their word, add_epoch with this id and `status` `arrived`. If that waits for them, put it to them in the \
             design (ask_question, `about` this id and `asked_of` them), where it is listed until they answer. One of \
             the two is needed before this session names another increment. If something is still to be done, add it \
             (plan_epoch with `steps`)."
        )
        .into();
        all.push(entry);
    }
    Ok((!all.is_empty()).then_some(Value::Array(all)))
}

/// What is missing, in one sentence with the call that brings it.
fn words(missing: &Missing) -> String {
    match missing {
        Missing::Built(id) => format!(
            "Nothing shows '{id}' built: register the file that realizes it (link_artifact), or, when the design \
             change itself is what was to be delivered, set its `delivery` to `model` (create_node)."
        ),
        Missing::Checked(id) => format!(
            "No passing check covers '{id}': record how it was shown to work (add_verification with `verifies` and \
             `status`); an inspection or a demonstration is a check too."
        ),
        Missing::Satisfied(id) => format!(
            "The requirement '{id}' does not read delivered: a function that satisfies all of it (`coverage` \
             `full`) has to be built and checked."
        ),
        Missing::Answered(id) => format!("The question '{id}' is not answered (answer_question)."),
        Missing::Passing(id, reads) => {
            format!("The check '{id}' reads `{reads}`: record its run (set_verification_status).")
        }
        Missing::Settled(id, reads) => format!(
            "The decision '{id}' reads `{reads}`: it is settled on the owner's word (set_decision_status)."
        ),
        Missing::Became(id) => format!(
            "The idea '{id}' names nothing that carries it out: record what was built as a function \
             (add_capability) and name it in `became` beside the step."
        ),
    }
}
