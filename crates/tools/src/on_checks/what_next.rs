//! `what_next`'s handler (reflow2 0.105.0 `crates/reflow2-mcp/src/tools/coherence.rs`, `what_next`): the four bands
//! of [`checks::reports::what_next`], `limit` of each, 4 unless asked. The reply is not held to a size, as
//! reflow2's is not.
//!
//! flo2-core adds one field to the reply, `current_increment`: the current increment and what is scheduled for it
//! and not yet delivered, in the order the steps' needs give (interface 10, section 11, "`what_next`: the reply
//! field `current_increment`"; detailed design 11, "A second added field on a read"). The bands are made first and
//! are not touched; the field is put beside them last, from one more reading of `checks`, handed the increment the
//! session said it is working on. Its name comes before each of reflow2's nine in the order of names, which is the
//! order a reply's members are written in, so it is the first member of the reply as written. On a design with no
//! open increment `checks` answers nothing and the reply is reflow2's, unless the session holds an increment that is
//! no longer open: then the field says that and that no increment is current, as a write's `increment` does there.
//! The field is made in `on_planning/next.rs`; the sentences that say no increment is current and
//! that the session's increment is no longer open are the ones a write's `increment` says, made by the same
//! functions.

use crate::below::Below;
use serde_json::Value;
use views::Results;

use checks::reports::what_next::DEFAULT_LIMIT;

use crate::answer::{Answer, Reply};
use crate::served::GivenOf;

/// The field flo2-core adds to `what_next`'s reply, on a design with an open increment.
pub(crate) const CURRENT_INCREMENT: &str = "current_increment";

/// `what_next`: which decisions to settle next, and, on a design with an open increment, what is next in the
/// current one.
pub(crate) fn what_next<B: Below>(given: &GivenOf<'_, B>, view: &B::View) -> Answer {
    let limit = given
        .args
        .get("limit")
        .and_then(Value::as_u64)
        .map_or(DEFAULT_LIMIT, |n| usize::try_from(n).unwrap_or(usize::MAX));
    let mut answer = match B::what_next(view, &*given.views.kept_of(view), limit) {
        Ok(w) => match serde_json::to_value(&w) {
            Ok(v) => Answer::data(v),
            Err(e) => return Answer::Failure(e.to_string()),
        },
        Err(e) => return Answer::Failure(e.to_string()),
    };
    // What is next in the current increment, put on last: a reading that fails fails the call, as a failed read of
    // the bands does.
    let held = given.session.working_on.as_deref();
    match crate::on_planning::next::<B>(view, &*given.views.kept_of(view), held, limit) {
        Ok(None) => {}
        Ok(Some(next)) => {
            if let Answer::Reply(Reply::Data(map)) = &mut answer {
                map.insert(CURRENT_INCREMENT.into(), next);
            }
        }
        Err(e) => return Answer::Failure(e.to_string()),
    }
    answer
}
