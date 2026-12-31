//! The parts of this design that are given many functions and hold no parts of their own, as `detect_gaps` and
//! `loop_status` say it (interface 10, section 11, "`detect_gaps` and `loop_status`: the reply field `one_box`").
//!
//! `checks` reads which parts those are (`checks::reports::many_functions`), and the words are here, once. It is a question
//! for a person and never a defect, so `clean` stays as it is and no line of `next` is added. An answer that one box is
//! right is kept and not asked again. reflow2 0.105.0 has none of this, and with nothing to ask the reply is reflow2's.

use std::collections::BTreeSet;

use checks::reports::many_functions::OneBox;
use checks::{ChecksError, one_box_is_right_id};
use graph::Reader;
use serde_json::{Value, json};
use views::Kept;

use crate::below::Below;

/// The field of both replies.
pub(crate) const FIELD: &str = "one_box";

/// How many parts the field lists; the count is whole.
const SHOWN: usize = 5;

/// What to do with the rows.
const HOW: &str = "Each part in `parts` is given many functions, and no parts are defined inside it. Ask the person whether \
                   one box is what they want, or whether to define new parts and the interfaces between them, so that \
                   concerns are separated and a part can be replaced without the others. Propose a split along what \
                   the functions do, in the person's own words. One box can be right, so this is a question and not a \
                   defect. On a split: `add_component` for each new part, and for the part that will hold them with a \
                   `level` above theirs; `draw_edges` with `contain_component` from it to each, and `allocate` for each function that moves; `delete_edge` for the ALLOCATED_TO it \
                   leaves behind; and `add_interface` between the new parts. Where one box is right, `acknowledge_gaps` with the row's `answer_under` as `gap_id`, the part's id in \
                   `affected_ids`, the person as `approver`, and their words as `reason`: it is not asked again.";

/// What the field says when the reading was stopped.
const NOT_COMPUTED: &str = "Whether a part is given many functions with no parts inside it was not read: the call was \
                            stopped. Ask again.";

/// The field, or nothing. `region`, when given, is the scope of a scoped `detect_gaps`: a part is kept when it lies in it.
pub(crate) fn on_a_report<B: Below>(
    view: &dyn Reader,
    views: &dyn Kept,
    region: Option<&BTreeSet<String>>,
) -> Result<Option<Value>, ChecksError> {
    let mut found = match B::many_functions(view, views) {
        Ok(found) => found,
        Err(ChecksError::Stopped) => return Ok(Some(json!({ "not_computed": NOT_COMPUTED }))),
        Err(e) => return Err(e),
    };
    if let Some(region) = region {
        found.parts.retain(|part| region.contains(&part.id));
    }
    Ok((!found.parts.is_empty()).then(|| field(&found)))
}

fn field(found: &OneBox) -> Value {
    let rows: Vec<Value> = found
        .parts
        .iter()
        .take(SHOWN)
        .map(|part| {
            json!({
                "node_id": part.id,
                "name": part.name,
                "functions": part.functions,
                "answer_under": one_box_is_right_id(&part.id),
            })
        })
        .collect();
    json!({
        "count": found.parts.len(),
        "parts": rows,
        "functions_given_to_parts": found.given,
        "how": HOW,
    })
}
