//! Whether a session may go on from the increment it said it was working on (the owner's word of 2026-12-28; interface 10,
//! section 11, "Every write: the argument `working_on`"; detailed design 15, "Going on from an increment that is
//! finished"). flo2-core's own.
//!
//! An increment with every step done is marked before the session says another: as arrived, or as finished and waiting
//! for a person, which is an open question put to that person about it. So the mark needs no property of its own, the
//! increment stays open and reads as it did, and the question is listed for the person until they answer.

use std::collections::BTreeSet;

use checks::ChecksError;
use checks::plans::Open;
use graph::Reader;
use schema::names;

use crate::below::Below;
use crate::increment::{as_open, open_records};
use crate::reads::{into, text};
use crate::step::nothing_left;

/// An increment that is finished and not marked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unmarked {
    /// The increment.
    pub increment: Open,
    /// How many of its steps are done.
    pub steps_done: usize,
}

/// The increment `from`, when a session going on to `to` leaves it finished and unmarked; none when it may go on: `to`
/// is no open increment, so nothing is gone on to; `from` is the same one, or open no longer; a step of it is still
/// open, or it has none done; or a person has been asked about it and has not answered.
pub fn left_unmarked<B: Below>(
    view: &dyn Reader,
    from: &str,
    to: &str,
) -> Result<Option<Unmarked>, ChecksError> {
    if from == to {
        return Ok(None);
    }
    let open = open_records::<B>(view)?;
    if !open.iter().any(|epoch| epoch.id == to) {
        return Ok(None);
    }
    let Some(epoch) = open.iter().find(|epoch| epoch.id == from) else {
        return Ok(None);
    };
    let done = nothing_left::<B>(view, &BTreeSet::from([from.to_string()]))?;
    let Some((_, steps_done)) = done.into_iter().next() else {
        return Ok(None);
    };
    if !waits_on(view, from)?.is_empty() {
        return Ok(None);
    }
    Ok(Some(Unmarked {
        increment: as_open(epoch),
        steps_done,
    }))
}

/// The kind of a contributor that is an agent and not a person.
const AGENT: &str = "automated_agent";

/// The questions about the increment that were put to a person and are not answered, by id: with every step done they
/// are what marks it as finished and waiting. One put to an agent waits for nobody's word and marks nothing.
fn waits_on(view: &dyn Reader, epoch: &str) -> Result<BTreeSet<String>, ChecksError> {
    let mut waiting = BTreeSet::new();
    for link in into(view, epoch, names::link::ASKS_ABOUT)? {
        if let Some(question) = view.record(names::record::QUESTION, &link.from)?
            && text(&question.properties, "status") == Some("asked")
            && let Some(who) = text(&question.properties, "asked_of")
        {
            let who = view.record(names::record::CONTRIBUTOR, who)?;
            if who.is_none_or(|who| text(&who.properties, "kind") != Some(AGENT)) {
                waiting.insert(question.id);
            }
        }
    }
    Ok(waiting)
}
