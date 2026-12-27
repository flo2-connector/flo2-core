//! `choices_in_doubt`'s handler (reflow2 0.105.0 `crates/reflow2-mcp/src/tools/assure.rs`, `choices_in_doubt`):
//! the accepted decisions bad news now stands behind, each with the evidence and its path, held to the reply's
//! size with the cutting reflow2 uses for it.

use crate::below::Below;
use checks::reports::doubt::choices_in_doubt as report;
use views::Results;

use crate::answer::Answer;
use crate::answer::budget::{DEFAULT_REPLY_BUDGET_CHARS, bound_reply_sampling};
use crate::served::GivenOf;

/// What a reply cut to size says to do next (reflow2's words).
const CUT_HINT: &str =
    "Read one decision or one piece of evidence in full with get_node on its id.";

/// `choices_in_doubt`: which earlier choices bad news now puts in doubt.
pub(crate) fn choices_in_doubt<B: Below>(given: &GivenOf<'_, B>, view: &B::View) -> Answer {
    let full = match report(view, &*given.views.kept_of(view)) {
        Ok(r) => match serde_json::to_value(&r) {
            Ok(v) => v,
            Err(e) => return Answer::Failure(e.to_string()),
        },
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let budget = given.budget_chars.map_or(DEFAULT_REPLY_BUDGET_CHARS, |b| {
        usize::try_from(b).unwrap_or(usize::MAX)
    });
    Answer::data(bound_reply_sampling(full, budget, CUT_HINT))
}
