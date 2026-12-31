//! The numbers of decisions that no origin is given for, as `loop_status` and the reply of a write say it (interface 10,
//! section 11, "Where a decision's number came from").
//!
//! `checks` reads which numbers those are (`checks::reports::numbers_with_no_origin`), and the words are here, once. Such a
//! number is named and never refused (the owner's word, 2026-12-31): the write is made, `clean` stays as it is and no line of
//! `next` is added. It is named again at every ask until it has an origin or a person said that it needs none. reflow2
//! 0.105.0 has none of this, and with no such number the reply is reflow2's.

use checks::reports::numbers_with_no_origin::NoOrigin;
use checks::{ChecksError, Until};
use graph::Reader;
use serde_json::{Value, json};
use views::Kept;

use crate::below::Below;

/// The field of `loop_status`.
pub(crate) const FIELD: &str = "numbers_with_no_origin";

/// The field of a write that touched such a decision.
pub(crate) const ON_A_WRITE: &str = "origin_not_said";

/// How many decisions either field lists; the counts are whole.
const SHOWN: usize = 5;

/// What to do with the rows.
const HOW: &str = "Each number in `decisions` is one a decision states with a unit, and no record joined to the decision \
                   gives it. Say where it came from, in the way that is true. Worked out: send the formula and its inputs in \
                   `calculations` with `add_decision` for the same id, and the number and its working are kept. Taken from \
                   somewhere: `draw_edges` with `depends_on` from the decision to the record that holds the number, made first \
                   where the design has none (`add_constraint` for a quantity with its `limit_source`, `record_finding` for \
                   something measured). A person's own word, or a number that needs no origin: `acknowledge_gaps` with the \
                   number's `answer_under` as `gap_id`, the decision's id in `affected_ids`, the person as `approver`, and their \
                   words as `reason`: it is not asked again. Never write an origin nobody gave you: ask the person.";

/// What the field says when the reading was stopped.
const NOT_COMPUTED: &str = "Whether each number a decision states says where it came from was not read: the call was \
                            stopped. Ask again.";

/// The field of `loop_status`, or nothing.
pub(crate) fn on_the_loop<B: Below>(
    view: &dyn Reader,
    views: &dyn Kept,
    until: Until,
) -> Result<Option<Value>, ChecksError> {
    match B::numbers_with_no_origin(view, views, until) {
        Ok(found) => Ok(field(&found)),
        Err(ChecksError::Stopped) => Ok(Some(json!({ "not_computed": NOT_COMPUTED }))),
        Err(e) => Err(e),
    }
}

/// The field of a write that touched such a decision, or nothing. It is put on with the other fields of a write's numbers
/// ([`crate::worked_out`]).
pub(crate) fn of_a_write<B: Below>(batch: &B::Batch) -> Result<Option<Value>, ChecksError> {
    let found = B::numbers_with_no_origin_of(batch, &B::changes_so_far(batch)?)?;
    Ok(field(&found))
}

fn field(found: &[NoOrigin]) -> Option<Value> {
    (!found.is_empty()).then(|| {
        json!({
            "count": found.iter().map(|d| d.numbers.len()).sum::<usize>(),
            "in_decisions": found.len(),
            "decisions": found.iter().take(SHOWN).collect::<Vec<_>>(),
            "how": HOW,
        })
    })
}
