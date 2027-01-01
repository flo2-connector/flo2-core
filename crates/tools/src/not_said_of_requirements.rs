//! What the accepted requirements do not say, as `loop_status` says it (interface 10, section 11, "`loop_status`: the reply
//! field `not_said_of_requirements`").
//!
//! `checks` reads it (`checks::reports::not_said_of_requirements`), and the words are here, once. It is a count with the first
//! few named (the owner's word, 2026-12-31): nothing is refused, `clean` stays as it is and no line of `next` is added. reflow2
//! 0.105.0 has none of this, and where every requirement says all of it the reply is reflow2's.

use checks::reports::not_said_of_requirements::{NotSaid, Unexplained, Unsaid};
use checks::{ChecksError, Until};
use graph::Reader;
use serde_json::{Map, Value, json};
use views::Kept;

use crate::below::Below;

/// The field of `loop_status`.
pub(crate) const FIELD: &str = "not_said_of_requirements";

/// How many requirements the field lists; the counts are whole.
const SHOWN: usize = 5;

/// What to do with the rows.
const HOW: &str = "Each requirement in `first` is accepted and leaves unsaid what `not_said` names. Ask the person whose need it \
                   is, and never make an answer up. `source` and `reason`: `add_requirement` for the same id, with who asked for it in \
                   `source` and why it is wanted in `rationale`. `check`: ask how they would know it is met, and `add_verification` \
                   with the requirement in `verifies`; it can stay planned. `need`: `draw_edges` with `decomposes` from it to the \
                   need it serves. `origin`: it says that it was split from another requirement, or that a decision brought \
                   it about, and names none. Ask which, and `draw_edges` with `decomposes` to the whole, or `governed_by` to the \
                   decision; where the person asked for it themselves, `set_requirement_lineage` to `original`. Where it needs none: `acknowledge_gaps` with the id beside that word as `gap_id`, the \
                   requirement's id in `affected_ids`, the person as `approver` and their words as `reason`: it is not asked \
                   again. Take the first few, not all of them at once.";

/// What to do where the design states no need.
const NO_NEED: &str = "No requirement here is a need: what somebody wants all of this for. Ask once: what is it for, and who \
                       would miss it? The answer is a requirement of `kind` `business`, in their words. Where it has none of its \
                       own to state, `acknowledge_gaps` with `answer_under` as `gap_id`, no `affected_ids`, the person as \
                       `approver` and their words as `reason`.";

/// What the field says when the reading was stopped.
const NOT_COMPUTED: &str =
    "What the accepted requirements leave unsaid was not read: the call was stopped. Ask again.";

/// The field of `loop_status`, or nothing.
pub(crate) fn on_the_loop<B: Below>(
    view: &dyn Reader,
    views: &dyn Kept,
    until: Until,
) -> Result<Option<Value>, ChecksError> {
    match B::not_said_of_requirements(view, views, until) {
        Ok(found) => Ok(field(&found)),
        Err(ChecksError::Stopped) => Ok(Some(json!({ "not_computed": NOT_COMPUTED }))),
        Err(e) => Err(e),
    }
}

fn field(found: &NotSaid) -> Option<Value> {
    let mut field = Map::new();
    if !found.requirements.is_empty() {
        field.insert("of".into(), json!(found.read));
        for what in Unsaid::ALL {
            let leave_it = |one: &&Unexplained| one.not_said.contains_key(&what);
            let count = found.requirements.iter().filter(leave_it).count();
            if count > 0 {
                field.insert(format!("no_{}", what.name()), json!(count));
            }
        }
        let first: Vec<_> = found.requirements.iter().take(SHOWN).collect();
        field.insert("first".into(), json!(first));
        field.insert("how".into(), json!(HOW));
    }
    if let Some(answer_under) = &found.states_no_need {
        field.insert(
            "states_no_need".into(),
            json!({ "answer_under": answer_under, "how": NO_NEED }),
        );
    }
    (!field.is_empty()).then_some(Value::Object(field))
}
