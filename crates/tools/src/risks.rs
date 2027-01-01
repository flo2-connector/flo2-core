//! What may go wrong and what did, as a write that says a risk happened and `loop_status` say it (interface 10, section 11, "A
//! risk").
//!
//! `checks` reads it (`checks::reports::risks`), and the words are here, once. No write is refused for a risk: that nobody owns
//! one is asked, and that one happened is a person's word. While something that one threatened is not answered for, the design does
//! not read clean, as with a belief that ended; an open risk only asks, or is only named. reflow2 0.105.0 has none of this, and in a design with no
//! risk the reply is reflow2's.

use checks::{ChecksError, Until};
use graph::Reader;
use serde_json::{Value, json};
use views::Kept;

use crate::below::Below;

/// The field of a write that said a risk happened.
pub(crate) const ON_A_WRITE: &str = "a_risk_happened";

/// The field of `loop_status`.
pub(crate) const FIELD: &str = "risks";

/// The part of it that keeps the design from reading clean.
const HAPPENED: &str = "happened";

/// How many `loop_status` lists of each, and how many of what one threatened; the counts are whole.
const SHOWN: usize = 5;

/// What to do with what a write said happened.
const TELL: &str = "Each risk here happened, and `first` names what it threatened, the nearest first: `through` says by way of \
                    what. Tell the person, and go through those it threatens directly with them, one at a time: does it still \
                    stand, or what takes its place? `loop_status` names those in `risks` until each is answered. \
                    Ask too whether it may happen again: then write it anew, as an open risk with an id of its own.";

/// What to do with what one still threatens.
const ANSWER: &str = "Each record in `first` was threatened by a risk that happened. Ask the person of each: does it still stand? \
                      It does: `acknowledge_gaps` with its `answer_under` as `gap_id`, its id and the risk's in `affected_ids`, \
                      the person as `approver` and their words as `reason`. It does not: change it or replace it, and what was \
                      replaced is no longer named. Not decided yet: leave it, and it stays named.";

/// What to do with an open one.
const ASK: &str = "Ask the person about these risks, the first one first. `lacks`: `owner`, who watches it (write `owner` on the \
                   risk); `answer`, what would make it less likely or less bad (link that to the risk with MITIGATES, or write it \
                   down first); `what_it_threatens`, what would be harmed (link the risk to each with RISKS). \
                   `in_this_increment`: something it threatens is to be done now, so ask whether enough is done about it. \
                   Where they say it is taken as it stands: `acknowledge_gaps` with that `answer_under` as `gap_id`, the risk's id \
                   in `affected_ids` (for `in_this_increment` the increment's too), the person as `approver` and their words as \
                   `reason`. One that can no longer happen: `status` `retired`, with `outcome` saying why. Never answer for them.";

/// What to do with an open one that asks nothing.
const WATCHED: &str = "Nothing is to be asked of these now: somebody watches each and something stands against it, or a person said it \
                       needs none. They may happen still, so name them when you say where the design stands. When one happens: `status` \
                       `happened`. When it no longer can: `status` `retired`, with `outcome` saying why. Either is a person's word.";

/// What the field says when the reading was stopped.
const NOT_COMPUTED: &str = "The design's risks were not read: the call was stopped. Ask again.";

/// The field of `loop_status`, or nothing. `increment` is the current one, where there is one.
pub(crate) fn on_the_loop<B: Below>(
    view: &dyn Reader,
    views: &dyn Kept,
    increment: Option<&str>,
    until: Until,
) -> Result<Option<Value>, ChecksError> {
    let mut found = match B::risks(view, views, increment, until) {
        Ok(found) => found,
        Err(ChecksError::Stopped) => return Ok(Some(json!({ "not_computed": NOT_COMPUTED }))),
        Err(e) => return Err(e),
    };
    if found.open == 0 && found.happened.is_empty() {
        return Ok(None);
    }
    let mut field = json!({ "open": found.open });
    if !found.happened.is_empty() {
        let count: usize = found.happened.iter().map(|r| r.directly).sum();
        let risks = found.happened.len();
        found.happened.truncate(SHOWN);
        for one in &mut found.happened {
            one.first.truncate(SHOWN);
        }
        field[HAPPENED] =
            json!({ "count": count, "of_risks": risks, "risks": found.happened, "how": ANSWER });
    }
    if !found.to_ask.is_empty() {
        let count = found.to_ask.len();
        found.to_ask.truncate(SHOWN);
        field["to_ask"] = json!({ "count": count, "first": found.to_ask, "how": ASK });
    }
    if !found.watched.is_empty() {
        let count = found.watched.len();
        found.watched.truncate(SHOWN);
        field["watched"] = json!({ "count": count, "first": found.watched, "how": WATCHED });
    }
    Ok(Some(field))
}

/// Whether what the field says keeps the design from reading clean: something a risk that happened threatened waits, or it is not
/// known whether anything does.
pub(crate) fn is_owed(field: &Value) -> bool {
    field.get(HAPPENED).is_some() || field.get("not_computed").is_some()
}

/// The field of a write that said a risk happened, or nothing. It is put on with the other fields a write's changes set off
/// ([`crate::worked_out`]).
pub(crate) fn of_a_write<B: Below>(batch: &B::Batch) -> Result<Option<Value>, ChecksError> {
    let happened = B::happened_by_the_write(B::before(batch), batch, &B::changes_so_far(batch)?)?;
    Ok((!happened.is_empty()).then(|| json!({ "risks": happened, "how": TELL })))
}
