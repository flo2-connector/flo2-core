//! The functions whose work sits in parts other than their own, as `detect_gaps` and `loop_status` say it (interface 10,
//! section 11, "`detect_gaps` and `loop_status`: the reply field `work_elsewhere`").
//!
//! `checks` reads which they are (`checks::reports::work_elsewhere`), and the words are here, once. It is a question for a
//! person and never a defect, so `clean` stays as it is and no line of `next` is added. What could not be read is counted,
//! so that nothing asked never reads as nothing there. reflow2 0.105.0 has none of this.

use std::collections::BTreeSet;

use checks::reports::work_elsewhere::{WorkElsewhere, WorkedElsewhere};
use checks::{ChecksError, meant_to_be_in_id};
use graph::Reader;
use serde_json::{Map, Value, json};
use views::Kept;

use crate::below::Below;

/// The field of both replies.
pub(crate) const FIELD: &str = "work_elsewhere";

/// How many functions the field lists, and how many things that carry one out it names in each part; the counts are whole.
const SHOWN: usize = 5;

/// What to do with the rows.
const HOW: &str = "Each function in `functions` is given to one part, and what carries it out sits in another: in \
                   `elsewhere`, by part. Where `some_at_home` is false none of it sits in its own part. It can be a sign \
                   that what is built drifts from the design, and some spread is meant, so ask the person, naming the \
                   function, its part and where the work sits. They say one of three things: the work moves to its part; the function \
                   is given to that part too (`draw_edges` with `allocate`); or it is meant, `acknowledge_gaps` with the \
                   `answer_under` of that part's row as `gap_id`, the ids of the function and the part in \
                   `affected_ids`, the person as `approver`, and their words as `reason`. Many are answered in one call. \
                   Work that turns up in yet another part is asked about for itself.";

/// Said of the functions nothing could be said of.
const NOT_READABLE: &str = "For the functions counted in `not_readable` it is not known: something carries each out, and \
                            nothing says which part that thing belongs to. Link each such thing to its part \
                            (`link_artifact` with the part as `target_id`) as you come to it.";

/// What the field says when the reading was stopped.
const NOT_COMPUTED: &str = "Whether a function's work sits in parts other than its own was not read: the call was \
                            stopped. Ask again.";

/// The field, or nothing. `region`, when given, is the scope of a scoped `detect_gaps`: a function is kept when it lies in
/// it, and what could not be read, which is of the whole design, is not said.
pub(crate) fn on_a_report<B: Below>(
    view: &dyn Reader,
    views: &dyn Kept,
    region: Option<&BTreeSet<String>>,
) -> Result<Option<Value>, ChecksError> {
    let mut found = match B::work_elsewhere(view, views) {
        Ok(found) => found,
        Err(ChecksError::Stopped) => return Ok(Some(json!({ "not_computed": NOT_COMPUTED }))),
        Err(e) => return Err(e),
    };
    if let Some(region) = region {
        found.functions.retain(|one| region.contains(&one.id));
        found.not_readable = 0;
    }
    Ok(field(&found))
}

fn field(found: &WorkElsewhere) -> Option<Value> {
    if found.functions.is_empty() && found.not_readable == 0 {
        return None;
    }
    let mut field = Map::new();
    field.insert("count".into(), found.functions.len().into());
    let mut how = Vec::new();
    if !found.functions.is_empty() {
        let none_at_home = found.functions.iter().filter(|one| !one.some_at_home);
        field.insert("none_at_home".into(), none_at_home.count().into());
        field.insert(
            "functions".into(),
            found.functions.iter().take(SHOWN).map(row).collect(),
        );
        how.push(HOW);
    }
    field.insert("read".into(), found.read.into());
    if found.not_readable > 0 {
        field.insert("not_readable".into(), found.not_readable.into());
        how.push(NOT_READABLE);
    }
    field.insert("how".into(), how.join(" ").into());
    Some(Value::Object(field))
}

fn row(one: &WorkedElsewhere) -> Value {
    let elsewhere: Vec<Value> = one
        .elsewhere
        .iter()
        .map(|part| {
            let by: Vec<&String> = part.by.iter().take(SHOWN).collect();
            json!({
                "node_id": part.id,
                "name": part.name,
                "things": part.by.len(),
                "by": by,
                "answer_under": meant_to_be_in_id(&one.id, &part.id),
            })
        })
        .collect();
    json!({
        "node_id": one.id,
        "name": one.name,
        "given_to": one.given_to,
        "some_at_home": one.some_at_home,
        "elsewhere": elsewhere,
    })
}
