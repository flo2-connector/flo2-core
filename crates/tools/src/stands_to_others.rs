//! How a design stands to the others, as the loop's reading says it (interface 10, section 11, "`loop_status`: the reply
//! field `stands_to_others`"; detailed design 11): which designs name it as a part of them or as one they use, and which
//! designs of a hub no other names.
//!
//! What a design is a part of is written in the design it is a part of, so a design opened by itself does not say it. The
//! other designs' pins are read before the handler runs (`hub::place`), and this makes the words. Nothing is inferred: a
//! design no other names is a question for a person, whose answer is a pin in another design, or that it belongs to nothing,
//! given with `acknowledge_gaps` in the hub under the id its row carries. reflow2 0.105.0 has none of this.

use checks::belongs_to_nothing_id;
use hub::place::{Places, Says};
use serde_json::{Map, Value, json};

/// The field of `loop_status`' reply.
pub(crate) const FIELD: &str = "stands_to_others";

/// How many rows each list of the field shows, and the line of `next` names; the count beside a list is the whole.
const LISTED: usize = 10;

/// What the field says beside `clean` while a design has no place.
const CLEAN_NOTE: &str =
    "A design of this hub has no place yet, so the design does not read clean: `clean` is false.";

/// What it says beside `clean` when none is known to have no place and some were not read.
const PARTIAL_NOTE: &str = "Not every design of this hub was read, so whether one has no place is not known, and the \
                            design does not read clean: `clean` is false.";

/// What the field says of its rows.
const HOW: &str = "Ask the person what each design in `not_placed` is a part of, naming the designs of the hub it could \
                   belong to, or which design uses it. Never infer it. Record the answer in the design it is a part of, \
                   or that uses it: `external_dependency` there with the design's id as `graph_id` and `relation` \
                   `part_of` or `uses`. If the person says it belongs to nothing, record that once in the hub's own \
                   design (`answer_in`): `acknowledge_gaps` with the row's `answer_under` as `gap_id`, the design's id in \
                   `affected_ids`, and the person's words as `reason`.";

/// What the field says when some of the designs were not read.
const NOT_READ: &str = "The designs in `not_read` were not read on this call, so what they say of the others is not \
                        known, and one of them may name a design this answer says none names.";

/// What it says when the caller may not read some of the hub's.
const MAY_NOT_READ: &str = "The designs in `may_not_read` are of this hub and you may not read them, so nothing is said \
                            of them, and one of them may name a design in `not_placed`.";

/// The field, or `None` when no design names this one, none is without a place, and all were read.
pub(crate) fn field(places: &Places, here: &str) -> Option<Value> {
    let named_by = places.named_by(here);
    let not_placed = places.not_placed(here);
    if named_by.is_empty() && not_placed.is_empty() && places.not_read.is_empty() {
        return None;
    }
    let mut field = Map::new();
    let mut how = Vec::new();
    list(
        &mut field,
        "named_by",
        &named_by,
        |n| json!({"design": n.by.design, "name": n.by.name, "relation": n.relation}),
    );
    if list(&mut field, "not_placed", &not_placed, |says| row(says)) {
        field.insert("answer_in".into(), json!(places.hub));
        how.push(HOW);
        if list(&mut field, "may_not_read", &places.may_not_read, |id| {
            json!(id)
        }) {
            how.push(MAY_NOT_READ);
        }
    }
    if list(
        &mut field,
        "not_read",
        &places.not_read,
        |(design, why)| json!({"design": design, "why": why}),
    ) {
        how.push(NOT_READ);
    }
    let note = match (not_placed.is_empty(), places.is_partial(here)) {
        (false, _) => Some(CLEAN_NOTE),
        (true, true) => Some(PARTIAL_NOTE),
        (true, false) => None,
    };
    if let Some(note) = note {
        field.insert("reads_clean".into(), json!(false));
        field.insert("clean_note".into(), json!(note));
    }
    if !how.is_empty() {
        field.insert("how".into(), json!(how.join(" ")));
    }
    Some(Value::Object(field))
}

/// Put the first rows of a list on the field, and how many there are in all. Whether there was any.
fn list<T>(
    field: &mut Map<String, Value>,
    name: &str,
    of: &[T],
    row: impl Fn(&T) -> Value,
) -> bool {
    if of.is_empty() {
        return false;
    }
    let rows: Vec<Value> = of.iter().take(LISTED).map(row).collect();
    field.insert(format!("{name}_count"), json!(of.len()));
    field.insert(name.into(), json!(rows));
    true
}

/// A design with no place. Its answer's id is not under a name that ends in `_id`: it is the hub's, so it is never marked
/// as the id of the design the call ran on.
fn row(says: &Says) -> Value {
    json!({
        "design": says.design,
        "name": says.name,
        "answer_under": belongs_to_nothing_id(&says.design),
    })
}

/// The line of `next`, when a design of the hub has no place.
pub(crate) fn line(places: &Places, here: &str) -> Option<String> {
    let not_placed = places.not_placed(here);
    if not_placed.is_empty() {
        return None;
    }
    let mut named: Vec<String> = not_placed
        .iter()
        .take(LISTED)
        .map(|says| format!("'{}' ({})", says.name, says.design))
        .collect();
    if not_placed.len() > LISTED {
        named.push(format!("and {} more", not_placed.len() - LISTED));
    }
    Some(format!(
        "NO PLACE IN THE HUB YET: no other design names {} as a part of it or as one it uses. Ask the person what each is \
         a part of, or whether it belongs to nothing; `{FIELD}` says how to record the answer.",
        named.join(", ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The part of interface 10 on this field, split at the starts of its blocks of `kind`.
    fn blocks(kind: &str) -> Vec<String> {
        let document = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../docs/interfaces/10-the-tools-as-a-client-sees-them.md"),
        )
        .expect("interface 10 reads");
        let heading = "### `loop_status`: the reply field `stands_to_others`";
        let (_, rest) = document
            .split_once(heading)
            .expect("the field has a heading");
        let part = rest.split("\n### ").next().unwrap_or_default();
        part.split(&format!("```{kind}\n"))
            .skip(1)
            .filter_map(|block| block.split("\n```").next())
            .map(str::to_string)
            .collect()
    }

    #[test]
    fn the_sentences_and_the_worked_example_are_the_interfaces_word_for_word() {
        let sentences = [CLEAN_NOTE, PARTIAL_NOTE, HOW, MAY_NOT_READ, NOT_READ];
        assert_eq!(blocks("text"), sentences);
        let says = |design: &str, name: &str, parts: &[&str], uses: &[&str]| Says {
            design: design.into(),
            name: name.into(),
            parts: parts.iter().map(ToString::to_string).collect(),
            uses: uses.iter().map(ToString::to_string).collect(),
            ..Says::default()
        };
        let (mill, dam, farm) = ("0123456789abcdef", "fedcba9876543210", "1111111111111111");
        let places = Places {
            hub: Some(mill.into()),
            said: vec![
                says(mill, "The mill", &[dam], &[]),
                says(dam, "The dam", &[], &[]),
                says(farm, "The farm", &[], &[mill]),
            ],
            ..Places::default()
        };
        let example: Value = serde_json::from_str(&blocks("json")[0]).expect("the example reads");
        assert_eq!(field(&places, mill), Some(example));
    }
}
