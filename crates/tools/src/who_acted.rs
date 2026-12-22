//! The member `who_acted`, put beside reflow2's fields where a reply shows who wrote something and no agent was named
//! (build 7 of 8, step 7; interface 10, section 11, "Beside a writer shown: the member `who_acted`"). What it says is
//! `kinds`' reading (`kinds::common::who_acted`); here it is put where a reply shows an author link or a question's
//! answer: beside a link's `properties` in a link's reply and in `get_node`'s list of links, and beside a record's
//! `properties` where a reply gives a question whole. reflow2's fields are left as they are, and the member is absent
//! where there is nothing to say, so such a reply is then reflow2's.
//!
//! The member is outside every budget, as the fields flo2-core adds to a reply are: a list is fitted to its budget,
//! and its paging and budget fields worked out, as reflow2 does without the member, and the member is put on the rows
//! still shown afterwards ([`take_off`], [`put_back`]). So the reply with the member taken off is reflow2's, field for
//! field, at any budget.

use std::collections::BTreeMap;

use graph::{GraphError, Link, Reader, Record};
use kinds::common::who_acted::{MEMBER, WhoActed, on_link, on_record};
use serde_json::{Map, Value, json};

/// Put the member on `out` when `said` holds something.
fn put(out: &mut Map<String, Value>, said: Option<WhoActed>) {
    if let Some(said) = said {
        out.insert(MEMBER.into(), json!(said));
    }
}

/// Put the member beside the reply of `link`, an author link, when one of its roles names no agent.
pub(crate) fn beside_link<R: Reader + ?Sized>(
    reader: &R,
    link: &Link,
    out: &mut Map<String, Value>,
) -> Result<(), GraphError> {
    put(out, on_link(reader, link)?);
    Ok(())
}

/// Put the member beside the reply of `record`, a question, when it shows an answer with no agent recorded.
pub(crate) fn beside_record<R: Reader + ?Sized>(
    reader: &R,
    record: &Record,
    out: &mut Map<String, Value>,
) -> Result<(), GraphError> {
    put(out, on_record(reader, record)?);
    Ok(())
}

/// `record` as a reply gives it whole (`crate::record::shape`), with the member beside its properties when it is a
/// question that shows an answer with no agent recorded.
pub(crate) fn shaped_record<R: Reader + ?Sized>(
    design: &graph::Identity,
    reader: &R,
    record: &Record,
) -> Result<Map<String, Value>, GraphError> {
    let mut out = crate::record::shape(design, record);
    beside_record(reader, record, &mut out)?;
    Ok(out)
}

/// `open_questions`' rows, each as reflow2 gives it, with the member beside the fields of an answered question that
/// records no agent for its answer.
pub(crate) fn asked_rows<R: Reader + ?Sized>(
    reader: &R,
    records: &[checks::reports::questions::AskedRecord],
) -> Result<Vec<Value>, GraphError> {
    let mut rows = Vec::with_capacity(records.len());
    for record in records {
        let mut row = json!(record);
        // reflow2's row shows an answerer only once the question is answered (`answered_by`, `null` when nobody
        // said), and its agent beside it (`answered_via`).
        let answered_by = record.answered_by.as_ref().and_then(Option::as_deref);
        let said = if record.status == "answered" {
            let answerer_is_an_agent = match answered_by {
                Some(id) => kinds::common::who_acted::is_an_agent(reader, id)?,
                None => false,
            };
            kinds::common::who_acted::of_answer(
                Some(record.status.as_str()),
                Some(record.answer.as_str()),
                answered_by,
                record.answered_via.as_deref(),
                answerer_is_an_agent,
            )
        } else {
            None
        };
        if let Value::Object(out) = &mut row {
            put(out, said);
        }
        rows.push(row);
    }
    Ok(rows)
}

/// The members taken off a list's rows, each under the key of the row it was on.
pub(crate) type Held = BTreeMap<String, Value>;

/// How a row is known again once a list is fitted to its budget: by fields no bound ever cuts (ids and numbers).
pub(crate) type Key = fn(&Map<String, Value>) -> Option<String>;

/// A link's row, by its type and its two ends (a design holds one link of a type between two records).
pub(crate) fn link_key(row: &Map<String, Value>) -> Option<String> {
    let text = |k: &str| row.get(k).and_then(Value::as_str);
    Some(format!(
        "{}\u{0}{}\u{0}{}",
        text("edge_type")?,
        text("from_id")?,
        text("to_id")?
    ))
}

/// A question's row, by its id.
pub(crate) fn question_key(row: &Map<String, Value>) -> Option<String> {
    row.get("question_id")
        .and_then(Value::as_str)
        .map(str::to_string)
}

/// An item of a batch, by its place in the batch.
pub(crate) fn index_key(row: &Map<String, Value>) -> Option<String> {
    row.get("index").map(Value::to_string)
}

/// The object of `row` the member sits on: the row itself, or its member `inner`.
fn holder<'a>(row: &'a mut Value, inner: Option<&str>) -> Option<&'a mut Map<String, Value>> {
    match inner {
        None => row.as_object_mut(),
        Some(name) => row.get_mut(name)?.as_object_mut(),
    }
}

/// Take the member off each row of `rows` (a list), or off the row's member `inner` when named, and hold it under
/// the row's `key`, so the list can be fitted to its budget as reflow2 fits it.
pub(crate) fn take_off(rows: Option<&mut Value>, key: Key, inner: Option<&str>) -> Held {
    let mut held = Held::new();
    let Some(Value::Array(rows)) = rows else {
        return held;
    };
    for row in rows {
        let Some(k) = row.as_object().and_then(key) else {
            continue;
        };
        if let Some(said) = holder(row, inner).and_then(|o| o.remove(MEMBER)) {
            held.insert(k, said);
        }
    }
    held
}

/// Put each member [`take_off`] held back on the row of `rows` with its key, wherever that row still is.
pub(crate) fn put_back(rows: Option<&mut Value>, key: Key, inner: Option<&str>, mut held: Held) {
    let Some(Value::Array(rows)) = rows else {
        return;
    };
    for row in rows {
        let Some(said) = row.as_object().and_then(key).and_then(|k| held.remove(&k)) else {
            continue;
        };
        if let Some(out) = holder(row, inner) {
            out.insert(MEMBER.into(), said);
        }
    }
}
