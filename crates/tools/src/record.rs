//! A record as a reply carries it, in reflow2 0.105.0's shape (`NodeDto` and `decorate`, in
//! `crates/reflow2-mcp/src/tools/query.rs` and `dto.rs`).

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
