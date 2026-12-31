//! What rested on a belief that stopped being true, as the write that ended it and `loop_status` say it (interface 10, section
//! 11, "A belief that stops being true").
//!
//! `checks` reads it (`checks::reports::beliefs`), and the words are here, once. The write is made as it was sent: that the
//! world changed is a person's word, and what is to become of what rested on it is theirs too. While something still rests on
//! such a belief the design does not read clean, since part of it stands on what is known to be false. reflow2 0.105.0 has none
//! of this, and in a design with no such belief the reply is reflow2's.

use checks::reports::beliefs::Ended;
use checks::{ChecksError, Until};
use graph::Reader;
use serde_json::{Value, json};
use views::Kept;

use crate::below::Below;

/// The field of a write that ended such a belief.
pub(crate) const ON_A_WRITE: &str = "rested_on_what_ended";

/// The field of `loop_status`.
pub(crate) const FIELD: &str = "rests_on_what_ended";

/// How many beliefs `loop_status` lists, and how many of what rests on each; the counts are whole.
const SHOWN: usize = 5;

/// What to do with what a write ended.
const TELL: &str = "Each belief here is true no longer, and what `first` names rested on it, the nearest first: `through` says by \
                    way of what. Tell the person, and go through those that rest on it directly with them, one at a time: does it \
                    still stand, or what takes its place? `loop_status` names those in `rests_on_what_ended` until each is \
                    answered.";

/// What to do with what still rests on one.
const HOW: &str = "Each record in `first` depends on a belief that is true no longer. Ask the person of each: does it still stand? \
                   It does, without the belief: `acknowledge_gaps` with its `answer_under` as `gap_id`, its id and the belief's in \
                   `affected_ids`, the person as `approver` and their words as `reason`. It rests on something else now: \
                   `draw_edges` with `depends_on` to that, and the same answer. It does not: change it or replace it, and what was \
                   replaced is no longer named.";

/// What the field says when the reading was stopped.
const NOT_COMPUTED: &str = "What still rests on a belief that is true no longer was not read: the call was stopped. Ask again.";

/// The field of `loop_status`, or nothing.
pub(crate) fn on_the_loop<B: Below>(
    view: &dyn Reader,
    views: &dyn Kept,
    until: Until,
) -> Result<Option<Value>, ChecksError> {
    let mut found = match B::still_rested_on(view, views, until) {
        Ok(found) if found.is_empty() => return Ok(None),
        Ok(found) => found,
        Err(ChecksError::Stopped) => return Ok(Some(json!({ "not_computed": NOT_COMPUTED }))),
        Err(e) => return Err(e),
    };
    let (count, beliefs) = (found.iter().map(|b| b.directly).sum::<usize>(), found.len());
    found.truncate(SHOWN);
    for belief in &mut found {
        belief.first.truncate(SHOWN);
    }
    Ok(Some(json!({
        "count": count,
        "on_beliefs": beliefs,
        "beliefs": found,
        "how": HOW,
    })))
}

/// The field of a write that ended a belief something rested on, or nothing. It is put on with the other fields a write's
/// changes set off ([`crate::worked_out`]).
pub(crate) fn of_a_write<B: Below>(batch: &B::Batch) -> Result<Option<Value>, ChecksError> {
    let ended: Vec<Ended> =
        B::ended_by_the_write(B::before(batch), batch, &B::changes_so_far(batch)?)?;
    Ok((!ended.is_empty()).then(|| json!({ "beliefs": ended, "how": TELL })))
}
