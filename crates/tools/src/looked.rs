//! Whether the checks looked, as `detect_gaps`, `loop_status` and `graph_report` say it (interface 10, section 11,
//! "`detect_gaps`, `loop_status` and `graph_report`: the reply field `looked`").
//!
//! `checks` says of each check whether it looked, did not look or cannot know (`checks::WhetherLooked`), and the reports give
//! that as they are handed it: counts, and the checks that did not look by name under the reason they share. It is there
//! on every reply, also where every check looked, so its absence is never a third thing to read. It owes nobody anything:
//! `clean` stays as it is and no line of `next` is added. reflow2 0.105.0 has none of this.

use checks::{ChecksError, Until, WhetherLooked};
use graph::Reader;
use serde_json::{Value, json};
use views::Kept;

use crate::below::Below;

/// The field of the three replies.
pub(crate) const FIELD: &str = "looked";

/// The field of a reply that sets out from records or changes its caller names, where it could not look from some of them
/// (interface 10, section 11, "`propagate_from` and `unclaimed_findings`: the reply field `did_not_look`").
pub(crate) const DID_NOT_LOOK: &str = "did_not_look";

/// That field: what the caller named and nothing was read from, and why.
pub(crate) fn did_not_look(of: &[String], because: &str) -> Value {
    json!({ "of": of, "because": because })
}

/// What the field says when the reading was stopped before the checks began.
const NOT_COMPUTED: &str =
    "Which of the gap checks looked was not read: the call was stopped. Ask again.";

/// The field made from what a run said. The checks that were stopped or failed are counted, so the numbers add up.
pub(crate) fn field(looked: &WhetherLooked) -> Value {
    let mut said = json!(looked);
    let left = looked.not_finished();
    if left > 0 {
        said["not_finished"] = json!(left);
    }
    said
}

/// The same field for a report that has not got the run in hand: it is asked again, which one commit answers from what it
/// keeps.
pub(crate) fn on_a_report<B: Below>(
    view: &dyn Reader,
    views: &dyn Kept,
    until: Until,
) -> Result<Value, ChecksError> {
    match asked::<B>(view, views, until) {
        Ok(looked) => Ok(field(&looked)),
        Err(ChecksError::Stopped) => Ok(json!({ "not_computed": NOT_COMPUTED })),
        Err(e) => Err(e),
    }
}

/// The paragraph of the report as a document: empty where every check looked.
pub(crate) fn in_a_document<B: Below>(
    view: &dyn Reader,
    views: &dyn Kept,
) -> Result<String, ChecksError> {
    let looked = asked::<B>(view, views, Until::none())?;
    if looked.looked == looked.checks {
        return Ok(String::new());
    }
    let mut words = format!(
        "\n## What the checks did not look at\n\n{} of the {} gap checks looked. The others say nothing of the design:\n\n",
        looked.looked, looked.checks
    );
    for (because, checks) in looked.did_not_look.iter().chain(&looked.cannot_know) {
        words.push_str(&format!("- {because}: {}\n", checks.join(", ")));
    }
    let left = looked.not_finished();
    if left > 0 {
        words.push_str(&format!("- stopped or failed: {left}\n"));
    }
    Ok(words)
}

fn asked<B: Below>(
    view: &dyn Reader,
    views: &dyn Kept,
    until: Until,
) -> Result<WhetherLooked, ChecksError> {
    Ok(B::run_checks(view, views, checks::gaps::ALL, until, "detect_gaps")?.looked)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn the_checks_that_did_not_finish_are_counted_so_the_numbers_add_up() {
        let looked = WhetherLooked {
            checks: 6,
            looked: 2,
            did_not_look: BTreeMap::from([(
                "no door".into(),
                vec!["hinges".into(), "locks".into()],
            )]),
            cannot_know: BTreeMap::new(),
        };
        assert_eq!(
            field(&looked),
            json!({
                "checks": 6,
                "looked": 2,
                "did_not_look": { "no door": ["hinges", "locks"] },
                "not_finished": 2,
            })
        );
    }
}
