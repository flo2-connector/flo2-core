//! `reasoning_report`'s handler (reflow2 0.105.0 `crates/reflow2-mcp/src/tools/query.rs`, `reasoning_report`): the report of
//! [`checks::reports::reasoning_report`], held to its size by [`page`]: fewer claims, each whole, and a claim too large
//! for the size in parts.
//!
//! reflow2's `map`, the page of a proof search, is not taken (interface 10, section 8): the argument is refused as any that
//! is not offered.

mod page;
mod said_once;

use crate::below::Below;
use checks::reports::reasoning_report::{Asked, reasoning_report as report};
use serde_json::Value;
use views::Results;

use crate::answer::Answer;
use crate::answer::budget::DEFAULT_REPLY_BUDGET_CHARS;
use crate::served::GivenOf;

/// `reasoning_report`: a line of reasoning read back, claim by claim.
pub(crate) fn reasoning_report<B: Below>(given: &GivenOf<'_, B>, view: &B::View) -> Answer {
    let number = |field: &str| {
        let n = given.args.get(field).and_then(Value::as_u64);
        n.map(|n| usize::try_from(n).unwrap_or(usize::MAX))
    };
    let claim = given.args.get("claim").and_then(Value::as_str);
    let asked = Asked {
        claim,
        limit: number("limit"),
        offset: number("offset"),
    };
    let full = match report(view, &*given.views.kept_of(view), asked) {
        Ok(Some(report)) => serde_json::to_value(report),
        Ok(None) => {
            // Of the kind reflow2's answer is, as well as in its words: a query that failed.
            return Answer::Failure(format!(
                "Query error: no single node of the design holds '{}', so there is no claim to read back; search_design finds a \
                 node by what it says",
                claim.unwrap_or_default()
            ));
        }
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let size = page::Size {
        chars: given.budget_chars.map_or(DEFAULT_REPLY_BUDGET_CHARS, |b| {
            usize::try_from(b).unwrap_or(usize::MAX)
        }),
        is_default: given.budget_chars.is_none(),
    };
    match full {
        Ok(full) => Answer::data(page::held_to(full, size, number("part_offset"))),
        Err(e) => Answer::Failure(e.to_string()),
    }
}
