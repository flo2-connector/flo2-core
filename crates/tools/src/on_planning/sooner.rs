//! What a write's reply says of work it moved sooner: the member `sooner` of the field `increment` (interface 10, section
//! 11, "Every write: what `increment` says of work that is moved sooner"; detailed design 11, the same heading). The
//! reading is `planning`'s; the shape and the two sentences are here. It informs: no write is refused for it.

use checks::ChecksError;
use graph::{ChangeList, Reader};
use planning::sooner::{Named, Sooner};
use serde_json::{Map, Value, json};

use crate::below::Below;
use crate::increment::named;

/// The member of `increment`.
pub(super) const FIELD: &str = "sooner";

/// How many of the steps needed first are given with their names; the rest are given by id, and all of them are given.
const WITH_NAMES: usize = 20;

/// Said when nothing is needed first and no need was drawn either: that is not the same as nothing being needed.
const NONE_RECORDED: &str = "No need is recorded for what was moved, so nothing here says what has to be finished \
     before it: draw its needs (draw_edges with `depends_on`) and this answer has something to go by.";

/// Said when nothing is needed first because what is needed is finished.
const ALL_FINISHED: &str = "Everything that what was moved is recorded to need is finished.";

/// The member, on the reply of a write that moved work sooner. `before` is the design as it was when the write began.
pub(super) fn after_a_write<B: Below>(
    before: &dyn Reader,
    view: &dyn Reader,
    list: &ChangeList,
) -> Result<Option<Value>, ChecksError> {
    Ok(B::moved_sooner(before, view, list)?.map(|found| shown(&found)))
}

fn step(step: &Named, with_name: bool) -> Map<String, Value> {
    let mut row = Map::new();
    row.insert("item_id".into(), step.item_id.as_str().into());
    if let Some(name) = step.name.as_deref().filter(|_| with_name) {
        row.insert("name".into(), name.into());
        if step.name_cut {
            row.insert("name_cut".into(), true.into());
        }
    }
    row
}

fn shown(found: &Sooner) -> Value {
    let mut field = Map::new();
    if !found.items.is_empty() {
        let rows = found.items.iter().enumerate().map(|(i, (item, epoch))| {
            let mut row = step(item, i < WITH_NAMES);
            row.insert("epoch_id".into(), epoch.as_str().into());
            Value::Object(row)
        });
        field.insert("items".into(), rows.collect());
    }
    if !found.increments.is_empty() {
        let rows = found.increments.iter().map(|(open, unfinished)| {
            let mut row = named(open);
            if let Value::Object(row) = &mut row {
                row.insert("unfinished".into(), (*unfinished).into());
            }
            row
        });
        field.insert("increments".into(), rows.collect());
    }
    let rows = found.needs_first.iter().enumerate().map(|(i, needed)| {
        let mut row = step(&needed.step, i < WITH_NAMES);
        row.insert("epoch_id".into(), json!(needed.epoch_id));
        if needed.planned_later {
            row.insert("planned_later".into(), true.into());
        }
        Value::Object(row)
    });
    field.insert("needs_first".into(), rows.collect());
    if found.needs_first.is_empty() {
        let note = match found.no_needs_recorded == found.steps {
            true => NONE_RECORDED,
            false => ALL_FINISHED,
        };
        field.insert("note".into(), note.into());
    }
    field.insert("can_start_now".into(), json!(found.can_start_now));
    if !found.longest_chain.is_empty() {
        field.insert("longest_chain".into(), json!(found.longest_chain));
    }
    if !found.circle.is_empty() {
        field.insert("circle".into(), json!(found.circle));
    }
    field.insert(
        "pushed_back".into(),
        found.pushed_back.iter().map(named).collect(),
    );
    field.insert("steps".into(), found.steps.into());
    field.insert("no_needs_recorded".into(), found.no_needs_recorded.into());
    Value::Object(field)
}
