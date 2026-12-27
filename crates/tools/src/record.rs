//! A record as a reply carries it, in reflow2 0.105.0's shape (`NodeDto` and `decorate`, in
//! `crates/reflow2-mcp/src/tools/query.rs` and `dto.rs`; `brief_node`, in `service.rs`).
//!
//! What is worked out when a record is read in full (interface 4, section 7) is added by [`decorate`]:
//! whether an accepted decision has withdrawn it (`discontinued`, on every type), and a component's
//! `built_reading`, both asked of their units directly, since each needs the derived results `views` keeps
//! and a read rule is handed only a reader; then the fields the registered read rules give (`graph`'s
//! reading of the record); and last what the record says of its part in a line of reasoning
//! ([`checks::reports::reasoning`]): how a claim, a step or a failed route reads, what a claim rests on and
//! whether it is proved, why a requirement exists, the conditions a check holds under, and how a statistical
//! test reads. A read rule that fails does not fail the read: the record is given without its fields, and
//! `readings_missing` names it (interface 4, section 9). A reading of the reasoning that fails does, as in
//! reflow2: a claim given without what it reads would be taken for one that says nothing.

use checks::reports::reasoning::Readings;
use graph::CommitView;
use schema::names;
use serde_json::{Map, Value, json};

use crate::below::Below;
use views::Results;

/// `{graph_id, node_id, node_type, properties}`, the fields reflow2 gives every record it returns.
pub(crate) fn shape(design: &graph::Identity, record: &graph::Record) -> Map<String, Value> {
    let mut out = Map::new();
    out.insert("graph_id".into(), Value::String(design.id.clone()));
    out.insert("node_id".into(), Value::String(record.id.clone()));
    out.insert(
        "node_type".into(),
        Value::String(record.record_type.clone()),
    );
    out.insert(
        "properties".into(),
        serde_json::to_value(&record.properties).unwrap_or(Value::Object(Map::new())),
    );
    out
}

/// `{node_id, node_type, name, status}`: a record in brief, as `scan_nodes` lists it with `brief`
/// (reflow2's `brief_node`).
pub(crate) fn brief(record: &graph::Record) -> Map<String, Value> {
    let field = |key: &str| {
        record
            .properties
            .get(key)
            .and_then(graph::Value::as_str)
            .map_or(Value::Null, |s| Value::String(s.to_string()))
    };
    let mut out = Map::new();
    out.insert("node_id".into(), Value::String(record.id.clone()));
    out.insert(
        "node_type".into(),
        Value::String(record.record_type.clone()),
    );
    out.insert("name".into(), field("name"));
    out.insert("status".into(), field("status"));
    out
}

/// Add what is worked out when a record is read: `discontinued` on every record, and `built_reading` on a
/// component (reflow2's `decorate`), with what the record says of its part in a line of reasoning when
/// `reasoning` is handed in: a read in brief hands in none.
pub(crate) fn decorate<B: Below>(
    views: &dyn Results,
    view: &dyn CommitView,
    reasoning: Option<&Readings<'_>>,
    mut rendered: Map<String, Value>,
    record: &graph::Record,
) -> Result<Map<String, Value>, checks::ChecksError> {
    let (record_type, id) = (record.record_type.as_str(), record.id.as_str());
    let withdrawn = B::discontinued(views, view, id)?;
    rendered.insert("discontinued".into(), Value::Bool(withdrawn));
    if record_type == names::record::COMPONENT {
        let reading = B::built_reading(views, view, id)?;
        rendered.insert(
            "built_reading".into(),
            serde_json::to_value(reading).unwrap_or(Value::Null),
        );
    }
    if let Some(reading) = graph::Reader::reading(view, record_type, id)? {
        for (field, value) in reading.fields {
            rendered.insert(field, serde_json::to_value(value).unwrap_or(Value::Null));
        }
        if !reading.failed_rules.is_empty() {
            rendered.insert(
                "readings_missing".into(),
                Value::String(format!(
                    "Not worked out on this read, and left out: {}. The record is given as stored.",
                    reading.failed_rules.join("; ")
                )),
            );
        }
    }
    if let Some(reasoning) = reasoning
        && let Value::Object(mut read) = json!(reasoning.of_a_record(record)?)
    {
        rendered.append(&mut read);
    }
    Ok(rendered)
}
