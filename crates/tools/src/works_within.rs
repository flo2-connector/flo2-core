//! What an agent is to keep within when it changes something that carries out a function, as `propagate_from` hands it on
//! (interface 10, section 11, "`propagate_from`: the reply field `works_within`").
//!
//! `checks` reads it (`checks::reports::works_within`), and the shape and the words are here, once. It is made of the
//! records the change starts from and not of what the walk reaches. reflow2 0.105.0 has none of this, and on a change that
//! starts from no function, no part and nothing that carries one out the field is absent and the reply is reflow2's.

use checks::ChecksError;
use checks::reports::works_within::{Called, InterfaceOf, PartAt, WorksWithin};
use graph::Reader;
use serde_json::{Map, Value, json};
use views::Kept;

use crate::answer::budget::chars_of;
use crate::below::Below;

/// The field of the reply.
pub(crate) const FIELD: &str = "works_within";

/// How many functions, and how many parts, the field lists; the counts are whole.
const SHOWN: usize = 5;

/// The share of the reply's size the field may take: what is stored of the interfaces is left out, the last first, until
/// it fits. Every interface shown keeps its id and name.
const SHARE: usize = 4;

/// What to do with it.
const HOW: &str = "Keep the work inside `parts`, and reach another part only through the interfaces listed. When \
                   the work needs a part that neither is in `may_use` nor provides an interface listed, or an \
                   interface that is not here or does not fit, stop and ask the person: the design changes first, \
                   then what is built. Read an interface marked `spec_left_out` with `get_node` before building to \
                   it.";

/// Said when a function is given to no part.
const NO_PART: &str = "The functions in `given_to_no_part` belong to no part yet: ask the person which part each is given \
                       to, and write it with `draw_edges` and `allocate`, before the work starts.";

/// Said when an interface has no description and no contract.
const NOTHING_SAID: &str = "The interfaces marked `nothing_said` hold no word of what crosses them: ask, and write it with \
                            `add_interface`, before building to them.";

/// The field, or nothing where the change starts from nothing that belongs to a part.
pub(crate) fn of_a_change<B: Below>(
    view: &dyn Reader,
    views: &dyn Kept,
    seeds: &[String],
    budget_chars: usize,
) -> Result<Option<Value>, ChecksError> {
    let found = B::works_within(view, views, seeds)?;
    Ok((!found.functions.is_empty() || !found.parts.is_empty())
        .then(|| field(&found, budget_chars / SHARE)))
}

fn field(found: &WorksWithin, most: usize) -> Value {
    let interfaces: usize = shown(found).map(|p| p.provides.len() + p.uses.len()).sum();
    let mut whole = interfaces;
    loop {
        let made = made(found, whole);
        if whole == 0 || chars_of(&made) <= most {
            return made;
        }
        whole -= 1;
    }
}

fn shown(found: &WorksWithin) -> impl Iterator<Item = &PartAt> {
    found.parts.iter().take(SHOWN)
}

/// The field with what is stored of the first `whole` interfaces.
fn made(found: &WorksWithin, whole: usize) -> Value {
    let mut left = whole;
    let mut silent = false;
    let mut row = |one: &InterfaceOf| {
        let mut row = named(&one.interface);
        if !one.provided_by.is_empty() {
            row.insert(
                "provided_by".into(),
                one.provided_by.iter().map(named).collect(),
            );
        }
        if one.stored.is_empty() {
            silent = true;
            row.insert("nothing_said".into(), true.into());
        } else if left == 0 {
            row.insert("spec_left_out".into(), true.into());
        } else {
            row.insert("stored".into(), json!(one.stored));
        }
        left = left.saturating_sub(1);
        Value::Object(row)
    };
    let parts: Vec<Value> = shown(found)
        .map(|at| {
            let mut part = named(&at.part);
            part.insert("may_use".into(), at.may_use.iter().map(named).collect());
            part.insert(
                "provides".into(),
                at.provides.iter().map(&mut row).collect(),
            );
            part.insert("uses".into(), at.uses.iter().map(&mut row).collect());
            Value::Object(part)
        })
        .collect();
    let (given, none): (Vec<_>, Vec<_>) = found.functions.iter().partition(|f| !f.parts.is_empty());
    let mut field = Map::new();
    if !given.is_empty() {
        field.insert("function_count".into(), given.len().into());
        let rows = given.iter().take(SHOWN).map(|f| {
            let mut row = named(&f.function);
            row.insert("given_to".into(), json!(f.parts));
            Value::Object(row)
        });
        field.insert("functions".into(), rows.collect());
    }
    let mut how = Vec::new();
    if !none.is_empty() {
        field.insert("no_part_count".into(), none.len().into());
        let rows = none
            .iter()
            .take(SHOWN)
            .map(|f| Value::Object(named(&f.function)));
        field.insert("given_to_no_part".into(), rows.collect());
        how.push(NO_PART);
    }
    if !parts.is_empty() {
        field.insert("part_count".into(), found.parts.len().into());
        field.insert("parts".into(), parts.into());
        how.insert(0, HOW);
    }
    if silent {
        how.push(NOTHING_SAID);
    }
    field.insert("how".into(), how.join(" ").into());
    Value::Object(field)
}

fn named(one: &Called) -> Map<String, Value> {
    let mut row = Map::new();
    row.insert("node_id".into(), one.id.clone().into());
    row.insert("name".into(), one.name.clone().into());
    row
}
