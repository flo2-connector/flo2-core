//! The records a record's text names and no link joins to it, as the reply of a write, `get_node` and `loop_status` say it
//! (interface 10, section 11, "What a record's text names"): `names_not_linked` on a write, `named_in_text` on the other two.
//!
//! `checks` reads which they are (`checks::reports::named_in_text`), and the words are here, once. Such a link is worked out
//! from the text, marked as not confirmed, and stored nowhere (the owner's word, 2026-12-31). It breaks nothing: the write is
//! made, and `clean` and `next` stay. reflow2 0.105.0 has none of this, and with nothing named the reply is reflow2's.

use checks::reports::named_in_text::{Named, Names};
use checks::{ChecksError, Until};
use graph::{Reader, Record};
use kinds::common::pin::Pin;
use search::ReadsAlike;
use serde_json::{Map, Value, json};

use crate::below::Below;
use crate::served::GivenOf;

/// The field of `get_node` and of `loop_status`.
pub(crate) const FIELD: &str = "named_in_text";

/// The field of a write whose records name others.
pub(crate) const ON_A_WRITE: &str = "names_not_linked";

/// What marks each: nobody has said what the relation is.
pub(crate) const MARK: &str = "from the text, not confirmed";

/// How many records the reply of a write and `loop_status` list; the counts are whole.
const SHOWN: usize = 5;

/// How many records named are listed for each, and each way of a record read; the counts are whole.
const NAMED_SHOWN: usize = 10;

/// How many records the text index is asked for when those that name a record are looked for.
const ASKED_FOR: usize = 50;

/// What to do with them.
const HOW: &str = "Each record here names the others in its own text, by their ids, and no link joins them. One with \
                   `pull_requests` is another design, pinned here: the text names those pull requests or issues of \
                   its repository. flo2-core shows them as linked, from the text and not confirmed: it says that the \
                   one names the other, and no report counts it as anything more. Where you know what the relation \
                   is, draw it: `review_relations` with the record as `node_id`; `add_change_event` with `affected` \
                   and `answers` for a change; or `draw_edges`. To work in another design, draw it to the record of \
                   that work there: `other_design` is the `design` given here, and `other_id` the record's id. A \
                   change that will answer a finding once it is merged MITIGATES it now, and `answers` it then. Where \
                   the text only mentions the other, leave it.";

/// What the field says when the reading was stopped.
const NOT_COMPUTED: &str = "What the records name in their text and no link joins was not read: the call was stopped. Ask again.";

/// What is said beside those that name a record, when the text index found as many as it was asked for.
const MAY_BE_MORE: &str = "More records may name this one: the text index was asked for the 50 closest, and found as many.";

fn rows(found: &[Names]) -> Vec<Value> {
    let row = |one: &Names| {
        json!({
            "node_id": one.node_id,
            "node_type": one.node_type,
            "count": one.names.len(),
            "names": one.names.iter().take(NAMED_SHOWN).collect::<Vec<_>>(),
        })
    };
    found.iter().take(SHOWN).map(row).collect()
}

fn field(found: &[Names]) -> Option<Value> {
    (!found.is_empty()).then(|| {
        json!({
            "link": MARK,
            "count": found.iter().map(|one| one.names.len()).sum::<usize>(),
            "in_records": found.len(),
            "records": rows(found),
            "how": HOW,
        })
    })
}

/// The field of a write whose records name others, or nothing. It is put on with the other fields every write is asked for
/// ([`crate::worked_out`]).
pub(crate) fn of_a_write<B: Below>(batch: &B::Batch) -> Result<Option<Value>, ChecksError> {
    Ok(field(&B::named_in_text_of(
        batch,
        &B::changes_so_far(batch)?,
    )?))
}

/// The field of `loop_status`, or nothing.
pub(crate) fn on_the_loop<B: Below>(
    view: &dyn Reader,
    until: Until,
) -> Result<Option<Value>, ChecksError> {
    match B::named_in_text(view, until) {
        Ok(found) => Ok(field(&found)),
        Err(ChecksError::Stopped) => Ok(Some(json!({ "not_computed": NOT_COMPUTED }))),
        Err(e) => Err(e),
    }
}

/// The field of a record read with its links, or nothing: what its text names, and the records whose text names it. Those
/// are found by the text index, so that a read of one record reads no more on a larger design. The pin of another design is
/// the exception: a pull request is no word of the pin's, so every record's text is read for it.
pub(crate) fn of_a_record<B: Below>(
    given: &GivenOf<'_, B>,
    view: &B::View,
    of: &Record,
) -> Result<Option<Value>, String> {
    let names = B::named_in_text_by(view, of).map_err(|e| e.to_string())?;
    let (named_by, may_be_more) = if Pin::of(of.clone()).is_some() {
        let found = B::that_name_the_design_pinned(view, &of.id, Until::none())
            .map_err(|e| e.to_string())?;
        (found, false)
    } else {
        let close = given
            .search
            .read_alike(view, &of.id, ASKED_FOR, &[])
            .map_err(|e| e.to_string())?;
        let candidates: Vec<(String, String)> = close
            .alike
            .into_iter()
            .map(|one| (one.record_type, one.id))
            .collect();
        let found = B::that_name_in_text(view, &of.id, &candidates).map_err(|e| e.to_string())?;
        (found, candidates.len() >= ASKED_FOR)
    };
    if names.is_none() && named_by.is_empty() {
        return Ok(None);
    }
    let mut said = Map::new();
    said.insert("link".into(), json!(MARK));
    let mut put = |way: &str, named: &[Named]| {
        if !named.is_empty() {
            let shown: Vec<&Named> = named.iter().take(NAMED_SHOWN).collect();
            said.insert(way.into(), json!({"count": named.len(), "records": shown}));
        }
    };
    put("names", names.as_ref().map_or(&[], |n| n.names.as_slice()));
    put("named_by", &named_by);
    if !named_by.is_empty() && may_be_more {
        said.insert("may_be_more".into(), json!(MAY_BE_MORE));
    }
    Ok(Some(Value::Object(said)))
}
