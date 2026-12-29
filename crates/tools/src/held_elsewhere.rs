//! What another design of the hub holds already: the field `held_elsewhere`, which `callpath` puts on the reply of a write
//! that made a requirement, a decision or a function another design already says (interface 10, section 11, "Every write:
//! the reply field `held_elsewhere`"; detailed design 11, "An addition on every write"; part 2 of the increment "a thing is
//! written once in the design it is about").
//!
//! It is not a handler. [`written`] reads, after a write's commit and in the design it wrote to, what the write made that
//! another design may hold; `hub` asks the others once that design is let go; and [`field`] words what they answered. The
//! write has committed and stands as it was sent, whatever is found.
//!
//! reflow2 0.105.0 has none of this. A write that made none of the three, or that reaches no other design, holds no such
//! field, so its reply is what it was.

use graph::{Change, Reader};
use hub::twice::HeldElsewhere;
use kinds::common::held_elsewhere::{Written, said_once};
use serde_json::{Value, json};

use crate::below::Below;
use crate::increment::Wrote;

/// The field a write's reply holds when another design of the hub already holds what it made.
pub const FIELD: &str = "held_elsewhere";

/// How many of the records a write made are looked for; the rest are counted.
pub const LOOKED_FOR: usize = 20;

/// How many records of other designs the field names; the count is whole.
const SHOWN: usize = 6;

/// How many designs that were not asked the field names; the count is whole.
const NAMED: usize = 5;

/// What the field says of what it found.
const NOTE: &str = "The write was made as sent. Another design of this hub already holds a record that reads like \
                    it. Open each with get_node, its `other_id` with `member` set to its `other_design`, and \
                    compare. Where both say one thing, tell the person which design it is about, keep it there, and \
                    have the other refer to it, not say it again: review_relations with `other_design` and \
                    `other_id`. Where they differ, nothing is owed.";

/// What it says when nothing was found and some designs were not asked.
const NOT_ALL: &str = "The write was made as sent. The designs in `not_asked` were not asked whether they hold it already, \
                       so nothing found here is not nothing there. search_design with `member` asks one.";

/// The records a write made that say a thing once for a hub, each by its type and id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Made(pub Vec<(String, String)>);

impl Made {
    /// What this write made of them, from its list of changes alone: nothing is read. An import, whose changes `callpath` is
    /// not handed, and a write of more than [`graph::LIST_LIMIT`] changes, tell of none.
    pub fn by(wrote: &Wrote) -> Self {
        let list = match wrote {
            Wrote::Changes(list) if list.entries.len() <= graph::LIST_LIMIT => list,
            _ => return Self::default(),
        };
        let made = list.entries.iter().filter_map(|change| match change {
            Change::RecordCreated { record_type, id } if said_once(record_type) => {
                Some((record_type.clone(), id.clone()))
            }
            _ => None,
        });
        Self(made.collect())
    }
}

/// What is looked for of them in the other designs, read in the design that now holds them: the first [`LOOKED_FOR`]. A
/// record that does not read is passed over: the write has committed.
pub fn written<B: Below>(view: &dyn Reader, made: &Made) -> Vec<Written> {
    let read = made.0.iter().take(LOOKED_FOR);
    read.filter_map(|(record_type, id)| B::written(view, record_type, id).ok().flatten())
        .collect()
}

/// The field, or nothing when no other design holds any of it and every one was asked. `mark` puts the mark of the design
/// written to on an id of its own, where the rest of the reply has it.
pub fn field(
    found: &HeldElsewhere,
    made: &Made,
    mark: &dyn Fn(&str) -> String,
) -> Option<Value> {
    if found.held.is_empty() && found.not_read.is_empty() {
        return None;
    }
    let records: Vec<Value> = found
        .held
        .iter()
        .take(SHOWN)
        .map(|held| {
            json!({
                "written": mark(&held.alike.written),
                "other_design": held.design,
                "called": held.called,
                "other_id": held.alike.node_id,
                "node_type": held.alike.node_type,
                "name": held.alike.name,
                "status": held.alike.status,
            })
        })
        .collect();
    let note = if records.is_empty() { NOT_ALL } else { NOTE };
    let mut field = json!({"count": found.held.len(), "records": records, "note": note});
    if !found.not_read.is_empty() {
        let named = found.not_read.iter().take(NAMED);
        let named: Vec<Value> = named
            .map(|(design, why)| json!({"design": design, "why": why}))
            .collect();
        field["not_asked"] = json!({"count": found.not_read.len(), "designs": named});
    }
    if made.0.len() > LOOKED_FOR {
        field["written_not_looked_for"] = json!(made.0.len() - LOOKED_FOR);
    }
    Some(field)
}
