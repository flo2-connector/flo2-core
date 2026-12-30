//! The answer to a session that says another increment while the one it leaves is finished and not marked (the owner's word
//! of 2026-12-28; interface 10, section 11, "Every write: the argument `working_on`"). flo2-core's own.
//!
//! Whether it is so is `planning`'s to say (`planning::leaving`); the words are here, once.

use graph::Reader;

use crate::answer::Answer;
use crate::below::Below;
use crate::increment::{Held, Said};

/// The refusal, or the failure of the reading; none when the call may go on.
pub(crate) fn refused<B: Below>(view: &dyn Reader, said: &Said, held: &Held) -> Option<Answer> {
    let Said::Id(to) = said else {
        return None;
    };
    let from = held.said.as_deref().or(held.cleared.as_deref())?;
    match B::left_unmarked(view, from, to) {
        Ok(left) => left.map(|left| {
            let name = &left.increment.name;
            Answer::Refusal(format!(
                "Nothing was written. This session was working on '{from}' ({name}): every step of it is done \
                 ({steps}), and it is not marked. Mark it before going on to '{to}', then send this call again: on the \
                 owner's word that it is shown working, add_epoch with the id '{from}' and `status` `arrived`; or, if it \
                 waits for the owner's own try or word, ask_question `about` '{from}', `asked_of` the owner, which lists \
                 it for them until they answer. To write this without going on, send it without `working_on`.",
                steps = left.steps_done,
            ))
        }),
        Err(e) => Some(Answer::Failure(e.to_string())),
    }
}
