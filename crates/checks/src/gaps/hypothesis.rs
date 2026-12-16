//! What the criteria-changed check reads of a statistical test: the criteria locked when its data were first
//! attached, and how each reads now.
//!
//! Drawn from reflow2 0.105.0's `hypothesis.rs` (`criteria_lock`, `criteria_changes`, `changes_to`,
//! `hypothesis_test_of`, `HypothesisTest::from_block` as far as it decides whether a test's record reads,
//! `own_criteria`, `shown`), only what the check needs: a change's dates and epoch, the criteria not locked, and the
//! rest of a test's reading are not carried.

use schema::names;
use std::collections::BTreeMap;

use graph::{Properties, Reader, Value};
use serde_json::Value as Json;

use super::common::{into, text};
use crate::check::ChecksError;

/// Where a test keeps the lock of its criteria, taken when its data were first attached.
const CRITERIA_AT_DATA: &str = "criteria_at_data";
/// Where a test keeps its record, as flo2-calc writes it.
const HYPOTHESIS_TEST: &str = "hypothesis_test";

/// One criterion that differs from the lock.
pub struct CriterionChange {
    /// The record the criterion lives in: the test itself, or a record its lock names.
    pub criterion: String,
    /// The field.
    pub field: String,
    /// What it said when the data were attached.
    pub at_data: Option<String>,
    /// What it says now.
    pub now: Option<String>,
    /// The sentence saying so.
    pub says: String,
}

fn field<'a>(block: &'a Json, path: &str) -> Option<&'a Json> {
    let mut at = block;
    for part in path.split('.') {
        at = at.get(part)?;
    }
    Some(at)
}

fn text_at(block: &Json, path: &str) -> Option<String> {
    field(block, path)
        .and_then(Json::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn number(s: &str) -> Option<f64> {
    s.split_whitespace().next()?.parse::<f64>().ok()
}

/// A test's own criteria, when its record reads as reflow2 reads it: `None` when the record is missing or is
/// refused (reflow2's `hypothesis_test_of` keeps only a record that reads).
fn own_criteria(properties: &Properties) -> Option<BTreeMap<&'static str, Option<String>>> {
    let block: Json = serde_json::from_str(text(properties, HYPOTHESIS_TEST)?).ok()?;
    if !block.is_object() {
        return None;
    }
    let test = text_at(&block, "test")?;
    let alpha = text_at(&block, "alpha.value")?;
    let p_value = text_at(&block, "p_value.value")?;
    text_at(&block, "decision")?;
    field(&block, "reject_h0").and_then(Json::as_bool)?;
    match field(&block, "n") {
        Some(Json::Array(items)) if !items.is_empty() => {
            for v in items {
                match v {
                    Json::String(s) if !s.trim().is_empty() => {}
                    Json::Number(_) => {}
                    _ => return None,
                }
            }
        }
        _ => return None,
    }
    match field(&block, "assumptions") {
        None => {}
        Some(Json::Array(items)) => {
            if !items
                .iter()
                .all(|v| v.as_str().is_some_and(|s| !s.trim().is_empty()))
            {
                return None;
            }
        }
        Some(_) => return None,
    }
    if number(&alpha).is_none_or(|a| !(a > 0.0 && a < 1.0)) {
        return None;
    }
    if number(&p_value).is_none_or(|p| !(0.0..=1.0).contains(&p)) {
        return None;
    }
    Some(BTreeMap::from([
        ("test", Some(test)),
        ("alternative", text_at(&block, "alternative")),
        ("alpha", Some(alpha)),
        ("h0", text_at(&block, "h0")),
        ("h1", text_at(&block, "h1")),
        ("variance", text_at(&block, "variance")),
    ]))
}

/// A property as a criterion reads it (reflow2's `shown`).
fn shown(v: Option<&Value>) -> Option<String> {
    match v? {
        Value::String(s) => Some(s.clone()),
        Value::Float(f) => Some(Json::from(*f).to_string()),
        Value::Int(i) => Some(i.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        other => serde_json::to_string(other).ok(),
    }
}

/// A value of the lock as text: null is nothing.
fn as_text(v: Option<&Json>) -> Option<String> {
    match v? {
        Json::Null => None,
        Json::String(s) => Some(s.clone()),
        other => Some(other.to_string()),
    }
}

fn quoted(v: &Option<String>) -> String {
    match v {
        Some(s) => format!("“{s}”"),
        None => "nothing".to_string(),
    }
}

/// The recorded changes to a record, each with its date when it has one, in order of their ids.
fn changes_to(view: &dyn Reader, id: &str) -> Result<Vec<(String, Option<String>)>, ChecksError> {
    let mut out = Vec::new();
    for l in into(view, id, names::link::CHANGED)? {
        let Some(ce) = view.record(names::record::CHANGE_EVENT, &l.from)? else {
            continue;
        };
        let detected_at = text(&ce.properties, "detected_at")
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        out.push((l.from, detected_at));
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

/// Each criterion of test `id` that differs from its lock (reflow2's `criteria_changes`, without the criteria not
/// locked). A test with no lock, or one that does not read as JSON, has none.
pub fn criteria_changes(
    view: &dyn Reader,
    id: &str,
    properties: &Properties,
) -> Result<Vec<CriterionChange>, ChecksError> {
    let Some(lock) =
        text(properties, CRITERIA_AT_DATA).and_then(|s| serde_json::from_str::<Json>(s).ok())
    else {
        return Ok(Vec::new());
    };
    let attached_at = lock
        .get("attached_at")
        .and_then(Json::as_str)
        .map(str::to_string);
    let when = match &attached_at {
        Some(a) => format!("when its data were attached ({a})"),
        None => "when its data were attached (the attaching write gave no date)".to_string(),
    };
    let mut changes = Vec::new();
    if let Some(now) = own_criteria(properties)
        && let Some(locked) = lock.get("record").and_then(Json::as_object)
    {
        for (k, v_now) in &now {
            let v_then = as_text(locked.get(*k));
            if &v_then != v_now {
                changes.push(CriterionChange {
                    criterion: id.to_string(),
                    field: format!("hypothesis_test.{k}"),
                    says: format!(
                        "the test's {k} in its kept record was {} {when}, and the record attached now says {}: the \
                         test was run again under a changed criterion",
                        quoted(&v_then),
                        quoted(v_now)
                    ),
                    at_data: v_then,
                    now: v_now.clone(),
                });
            }
        }
    }
    if let Some(nodes) = lock.get("nodes").and_then(Json::as_array) {
        for n in nodes {
            let (Some(cid), Some(ctype), Some(f)) = (
                n.get("id").and_then(Json::as_str),
                n.get("type").and_then(Json::as_str),
                n.get("field").and_then(Json::as_str),
            ) else {
                continue;
            };
            let then = as_text(n.get("value"));
            // reflow2 reads a record of a type it does not know as absent; this view refuses the type.
            let current = match view.record(ctype, cid) {
                Ok(r) => r,
                Err(graph::GraphError::RecordTypeNotKnown(_) | graph::GraphError::BadId { .. }) => {
                    None
                }
                Err(e) => return Err(e.into()),
            };
            let now = current.as_ref().and_then(|c| shown(c.properties.get(f)));
            if then == now && current.is_some() {
                continue;
            }
            let changed_when = changes_to(view, cid)?;
            let dated = if changed_when.is_empty() {
                " No ChangeEvent records when it changed: the design shows only that it differs from the lock."
                    .to_string()
            } else {
                format!(
                    " Changed by {}.",
                    changed_when
                        .iter()
                        .map(|(c, d)| match d {
                            Some(d) => format!("{c} ({d})"),
                            None => format!("{c} (undated)"),
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            };
            let says = if current.is_none() {
                format!(
                    "{cid}, a criterion of this test, said {} in `{f}` {when} and is gone now.{dated}",
                    quoted(&then)
                )
            } else {
                format!(
                    "{cid}'s `{f}` was {} {when} and is {} now: changed after the data.{dated}",
                    quoted(&then),
                    quoted(&now)
                )
            };
            changes.push(CriterionChange {
                criterion: cid.to_string(),
                field: f.to_string(),
                at_data: then,
                now,
                says,
            });
        }
    }
    Ok(changes)
}
