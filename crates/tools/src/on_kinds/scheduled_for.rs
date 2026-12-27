//! `scheduled_for`: the argument flo2-core adds to the four tools that accept a requirement or a decision
//! (`set_requirement_status`, `add_requirement`, `set_decision_status`, `add_decision`), naming the open increment
//! the accepted record goes to (interface 10, section 11; detailed design 11). reflow2 0.105.0 does not take it.
//!
//! A handler takes it out of the arguments before the rest is read: the tool's own arguments are decoded into
//! reflow2's request type, which refuses a name it does not know, and a null for it means none was named and
//! unsets nothing. Once the accepting unit has answered, the handler asks `kinds` to schedule the record in the
//! same batch. A refusal there is the call's refusal, and the call path discards the batch, so the accept is not
//! written either: a call does all it says or nothing.

use graph::Writer;
use serde_json::{Map, Value};

use crate::answer::Answer;
use kinds::typed_links::schedule::schedule_accepted;

/// The argument's name.
pub(crate) const ARGUMENT: &str = "scheduled_for";

/// The arguments without `scheduled_for`, and the increment it named: none when it was left out, sent as null,
/// empty or spaces only; otherwise the id with the spaces around it taken off. The argument check has already
/// refused a value that is neither text nor null.
pub(crate) fn taken(args: &Map<String, Value>) -> (Map<String, Value>, Option<String>) {
    let mut rest = args.clone();
    let named = rest
        .remove(ARGUMENT)
        .as_ref()
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_string);
    (rest, named)
}

/// Schedule the record the call left accepted for the increment it named, when it named one. Answers the refusal
/// that ends the call, or nothing when the record is scheduled or none was named.
pub(crate) fn place(
    batch: &mut dyn Writer,
    record_type: &str,
    id: &str,
    named: Option<&str>,
) -> Option<Answer> {
    let epoch = named?;
    schedule_accepted(batch, record_type, id, epoch)
        .err()
        .map(super::refused)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn args(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    /// Left out, null, empty and spaces only all name none; an id loses the spaces around it; and the argument is
    /// gone from what the tool's own arguments are read from, in every case.
    #[test]
    fn the_argument_is_taken_out_and_an_empty_one_names_nothing() {
        for (sent, named) in [
            (json!({"status": "accepted"}), None),
            (json!({"status": "accepted", "scheduled_for": null}), None),
            (json!({"status": "accepted", "scheduled_for": ""}), None),
            (json!({"status": "accepted", "scheduled_for": "   "}), None),
            (
                json!({"status": "accepted", "scheduled_for": " epoch:a "}),
                Some("epoch:a".to_string()),
            ),
        ] {
            let (rest, got) = taken(&args(sent.clone()));
            assert_eq!(got, named, "{sent}");
            assert_eq!(Value::Object(rest), json!({"status": "accepted"}), "{sent}");
        }
    }
}
