//! How a design stands to the others, as the loop's reading says it (interface 10, section 11, "`loop_status`: the reply
//! field `stands_to_others`"; detailed design 11): which designs name it as a part of them or as one they use, which
//! designs of a hub no other names, and which designs are a part of this one while no part here is said to be them.
//!
//! What a design is a part of is written in the design it is a part of, so a design opened by itself does not say it. The
//! other designs' pins are read before the handler runs (`hub::place`), and this makes the words; which part a design is
//! stands in this design's own records (`checks`' `not_tied`), and so does which requirement may belong wholly to one design
//! below (`checks`' `lives_lower`; [`crate::may_belong_lower`]). Nothing is inferred: each is a question for a person, and
//! the agent puts all of them together, each with what it proposes. The answer is a pin in another design, or a link here;
//! or that it belongs to nothing, or that no part is it, given with `acknowledge_gaps` under the id its row carries. reflow2
//! 0.105.0 has none of this.

use checks::reports::lives_lower::LivesLower;
use checks::reports::not_tied::NotTied;
use checks::{belongs_to_nothing_id, no_part_is_it_id};
use hub::place::{Places, Says};
use serde_json::{Map, Value, json};

use crate::may_belong_lower;

/// The field of `loop_status`' reply.
pub(crate) const FIELD: &str = "stands_to_others";

/// How many rows a list of the field shows, and a line of `next` names; the count beside a list is the whole.
const LISTED: usize = 10;

/// How many rows a list shows whose rows are asked of a person together: every one, but in a hub larger than any known.
const ASKED: usize = 100;

/// What the field says beside `clean` while a design has no place.
const CLEAN_NOTE: &str =
    "A design of this hub has no place yet, so the design does not read clean: `clean` is false.";

/// What it says beside `clean` when none is known to have no place and some were not read.
const PARTIAL_NOTE: &str = "Not every design of this hub was read, so whether one has no place is not known, and the \
                            design does not read clean: `clean` is false.";

/// What it says beside `clean` when all that waits is which part a design is.
const TIE_NOTE: &str = "A design that is a part of this one is not said to be any part here, so the design does not \
                        read clean: `clean` is false.";

/// What the field says of its rows.
const HOW: &str = "Put the designs in `not_placed` to the person together, in one message: for each, say what you propose \
                   it is a part of, naming the designs of the hub it could belong to, or which design uses it, or that \
                   it belongs to nothing. Never infer it: record only what the person confirms. Record the answer in the \
                   design it is a part of, or that uses it: `external_dependency` there with the design's id as \
                   `graph_id` and `relation` `part_of` or `uses`, under the id of the pin that design already has of it, \
                   if any. If the person says it belongs to nothing, record that once in the hub's own design \
                   (`answer_in`): `acknowledge_gaps` with the row's `answer_under` as `gap_id`, the design's id in \
                   `affected_ids`, the person as `approver`, and their words as `reason`.";

/// What the field says when some of the designs were not read.
const NOT_READ: &str = "The designs in `not_read` were not read on this call, so what they say of the others is not \
                        known, and one of them may name a design this answer says none names.";

/// What it says when the caller may not read some of the hub's.
const MAY_NOT_READ: &str = "The designs in `may_not_read` are of this hub and you may not read them, so nothing is said \
                            of them, and one of them may name a design in `not_placed`.";

/// What it says of the designs that are a part of this one and no part here is.
const HOW_TIED: &str = "Each design in `not_tied` is a part of this one, and no part here is said to be that design. Put \
                        them to the person together: for each, propose the part it is, or that none is. A likeness of \
                        names is a reason to propose and never an answer. Where a part is it, record that with \
                        `create_edges`: one `CONTAINS` link from the part to the row's `dependency`. If the person says \
                        no part is it, `acknowledge_gaps` with the row's `answer_under` as `gap_id`, the design's id in \
                        `affected_ids`, the person as `approver`, and their words as `reason`.";

/// Whether a person still has to answer how a design stands, or that is not known.
pub(crate) fn is_owed(places: Option<&Places>, not_tied: &[NotTied], here: &str) -> bool {
    !not_tied.is_empty()
        || places.is_some_and(|p| !p.not_placed(here).is_empty() || p.is_partial(here))
}

/// The field, or `None` when no design names this one, none waits for its place or its part, and all were read. `places` is
/// `None` where the call can reach no other design.
pub(crate) fn field(
    places: Option<&Places>,
    not_tied: &[NotTied],
    lower: &[LivesLower],
    here: &str,
) -> Option<Value> {
    let mut field = Map::new();
    let mut how = Vec::new();
    let mut note = None;
    if let Some(places) = places {
        let named_by = places.named_by(here);
        list(
            &mut field,
            "named_by",
            LISTED,
            &named_by,
            |n| json!({"design": n.by.design, "name": n.by.name, "relation": n.relation}),
        );
        let not_placed = places.not_placed(here);
        if list(&mut field, "not_placed", ASKED, &not_placed, |says| {
            row(says)
        }) {
            field.insert("answer_in".into(), json!(places.hub));
            how.push(HOW);
            if list(
                &mut field,
                "may_not_read",
                LISTED,
                &places.may_not_read,
                |id| json!(id),
            ) {
                how.push(MAY_NOT_READ);
            }
        }
        if list(
            &mut field,
            "not_read",
            LISTED,
            &places.not_read,
            |(design, why)| json!({"design": design, "why": why}),
        ) {
            how.push(NOT_READ);
        }
        note = match (not_placed.is_empty(), places.is_partial(here)) {
            (false, _) => Some(CLEAN_NOTE),
            (true, true) => Some(PARTIAL_NOTE),
            (true, false) => None,
        };
    }
    if list(&mut field, "not_tied", ASKED, not_tied, tied_row) {
        how.push(HOW_TIED);
        note = note.or(Some(TIE_NOTE));
    }
    // A question on a sign, which nobody owes an answer: `clean` stays as it is.
    let asked = may_belong_lower::asked_row;
    if list(&mut field, may_belong_lower::FIELD, ASKED, lower, asked) {
        how.push(may_belong_lower::HOW);
    }
    if let Some(note) = note {
        field.insert("reads_clean".into(), json!(false));
        field.insert("clean_note".into(), json!(note));
    }
    if !how.is_empty() {
        field.insert("how".into(), json!(how.join(" ")));
    }
    (!field.is_empty()).then_some(Value::Object(field))
}

/// Put the first rows of a list on the field, and how many there are in all. Whether there was any.
fn list<T>(
    field: &mut Map<String, Value>,
    name: &str,
    most: usize,
    of: &[T],
    row: impl Fn(&T) -> Value,
) -> bool {
    if of.is_empty() {
        return false;
    }
    let rows: Vec<Value> = of.iter().take(most).map(row).collect();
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

/// A design that is a part of this one and that no part here is said to be.
fn tied_row(one: &NotTied) -> Value {
    json!({
        "design": one.design,
        "name": one.name,
        "dependency": one.dependency,
        "answer_under": no_part_is_it_id(&one.design),
    })
}

/// The lines of `next`: one when a design of the hub has no place, and one when a design is a part of this one and no part
/// here is said to be it.
pub(crate) fn lines(
    places: Option<&Places>,
    not_tied: &[NotTied],
    lower: &[LivesLower],
    here: &str,
) -> Vec<String> {
    let mut lines = Vec::new();
    let not_placed = places.map(|p| p.not_placed(here)).unwrap_or_default();
    if !not_placed.is_empty() {
        let named = named(not_placed.iter().map(|says| (&says.name, &says.design)));
        lines.push(format!(
            "NO PLACE IN THE HUB YET: no other design names {named} as a part of it or as one it uses. Put all of them to \
             the person together, each with the place you propose; `{FIELD}` says how to record each answer."
        ));
    }
    if !not_tied.is_empty() {
        let named = named(not_tied.iter().map(|one| (&one.name, &one.design)));
        lines.push(format!(
            "A PART WITH A DESIGN OF ITS OWN: no part here is said to be {named}, though this design says each is a part \
             of it. Put all of them to the person together, each with the part you propose or that none is; `{FIELD}` \
             says how to record each answer."
        ));
    }
    if !lower.is_empty() {
        let many = lower.len();
        let of = if many == 1 {
            "requirement"
        } else {
            "requirements"
        };
        lines.push(format!(
            "MAY BELONG LOWER: {many} {of} of this design may belong wholly to one design below it. Read each and put them to \
             the person together, each with what you propose; `{FIELD}` names them in `may_belong_lower` and says how to \
             record each answer."
        ));
    }
    lines
}

/// The designs by name and id, the first ten and how many more; of more than one, how many there are first.
fn named<'a>(of: impl ExactSizeIterator<Item = (&'a String, &'a String)>) -> String {
    let count = of.len();
    let mut named: Vec<String> = of
        .take(LISTED)
        .map(|(name, design)| format!("'{name}' ({design})"))
        .collect();
    if count > LISTED {
        named.push(format!("and {} more", count - LISTED));
    }
    let named = named.join(", ");
    if count == 1 {
        named
    } else {
        format!("{count} designs ({named})")
    }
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
        let sentences = [
            CLEAN_NOTE,
            PARTIAL_NOTE,
            TIE_NOTE,
            HOW,
            MAY_NOT_READ,
            NOT_READ,
            HOW_TIED,
            may_belong_lower::HOW,
        ];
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
        let the_dam = NotTied {
            design: dam.into(),
            name: "The dam".into(),
            dependency: "dep:dam".into(),
        };
        let example: Value = serde_json::from_str(&blocks("json")[0]).expect("the example reads");
        assert_eq!(field(Some(&places), &[the_dam], &[], mill), Some(example));
    }
}
