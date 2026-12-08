//! A record as a reply carries it, in reflow2 0.105.0's shape (`NodeDto` and `decorate`, in
//! `crates/reflow2-mcp/src/tools/query.rs` and `dto.rs`; `brief_node`, in `service.rs`).
//!
//! What is worked out when a record is read in full (interface 4, section 7) is added by [`decorate`]:
//! whether an accepted decision has withdrawn it (`discontinued`, on every type), and a component's
//! `built_reading`. No kind registers a read rule with `graph` yet, so both are asked of their units
//! directly. reflow2's other readings are not carried, to start: how a claim, a step or a failed route
//! reads, what a claim rests on and whether it is proved, why a requirement exists, the conditions a check
//! holds under, and how a statistical test reads all need the reasoning evaluator (the reasoning rules,
//! sections 4.4, 4.8 and 5; interface 4, section 7). The one note the owner decided a read carries in their
//! place, that a record taking part in a line of reasoning is stored and not evaluated, is a read rule of
//! the unit "typed links and their review" (the reasoning rules, section 5), which is not built yet.

use serde_json::{Map, Value};

/// `{graph_id, node_id, node_type, properties}`, the fields reflow2 gives every record it returns.
pub fn shape(design: &graph::Identity, record: &graph::Record) -> Map<String, Value> {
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
pub fn brief(record: &graph::Record) -> Map<String, Value> {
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
/// component (reflow2's `decorate`, the readings flo2-core carries).
pub fn decorate(
    views: &views::Views,
    view: &graph::View,
    mut rendered: Map<String, Value>,
    record_type: &str,
    id: &str,
) -> Result<Map<String, Value>, views::ViewsError> {
    let withdrawn = kinds::decision::discontinued(views, view, id)?;
    rendered.insert("discontinued".into(), Value::Bool(withdrawn));
    if record_type == kinds::artifact::COMPONENT {
        let reading = kinds::artifact::built_reading(views, view, id)?;
        rendered.insert(
            "built_reading".into(),
            serde_json::to_value(reading).unwrap_or(Value::Null),
        );
    }
    Ok(rendered)
}
