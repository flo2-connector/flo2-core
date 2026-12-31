//! The reply field `cause_stated` of the three tools that write a finding (interface 10, section 11): a finding that is no
//! defect says what the cause of something is, and not whether the cause was looked for. A question for whoever wrote it
//! and never a refusal. Which finding it is of is `kinds`' to say (`kinds::root_cause::cause_said`); the shape and the words
//! are here, once. reflow2 0.105.0 has none of this.

use serde_json::{Value, json};

/// The field.
pub(crate) const FIELD: &str = "cause_stated";

/// How many findings are listed; the count is whole.
const SHOWN: usize = 5;

/// What to do.
const HOW: &str = "Written as sent. Each finding in `findings` says what the cause of something is, in the words in \
                   `stated`, and not whether that cause was looked for. When the steps of the `root-cause` skill were \
                   walked, say so on the same id: `record_finding` with `root_cause` {\"looked_for\": true, \"candidates\": \
                   [...]}, three at least, each with the measurement that could have ruled it out. When nobody has \
                   looked, it is a guess: walk the steps now (`get_skill` `root-cause`), or send {\"looked_for\": false}, \
                   which is kept, and owed in `loop_status` until somebody does. When the words only mention a cause, \
                   leave them.";

/// A finding that states a cause: its id, and the words.
pub(crate) type Said<'a> = (&'a str, String);

/// The field for these findings, or none.
pub(crate) fn field(said: &[Said<'_>]) -> Option<Value> {
    if said.is_empty() {
        return None;
    }
    let row = |(id, stated): &Said<'_>| json!({"node_id": id, "stated": stated});
    let shown: Vec<Value> = said.iter().take(SHOWN).map(row).collect();
    Some(json!({"count": said.len(), "findings": shown, "how": HOW}))
}
