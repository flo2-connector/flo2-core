//! The design's pins of other designs, as a walk reads them: reflow2 0.105.0's `declared_dependencies`
//! (`crates/reflow2-core/src/depends.rs`), the part of each that says where a change goes on.
//!
//! A pin is a Resource of `resource_type` `design-dependency`. Its `member_relation` says how this design stands to
//! the other (`uses`, `part_of`), and its `relation_interfaces` which of that design's interfaces this one uses:
//! each a comma-separated list.

use graph::{GraphError, Reader, Value};
use schema::names;

/// The `resource_type` of a pin.
pub(crate) const DESIGN_DEPENDENCY: &str = "design-dependency";

/// One pin, the fields a walk reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pin {
    /// The pin's own id.
    pub id: String,
    /// Its `name`; empty when it has none.
    pub name: String,
    /// The other design's id (`dependency_graph_id`).
    pub graph_id: Option<String>,
    /// `member_relation`, split.
    pub relation: Vec<String>,
    /// `relation_interfaces`, split.
    pub interfaces: Vec<String>,
}

impl Pin {
    /// Whether the pin says this design stands to the other as `relation`.
    pub fn is(&self, relation: &str) -> bool {
        self.relation.iter().any(|r| r == relation)
    }
}

/// Every pin, in id order.
pub fn pins<R: Reader + ?Sized>(reader: &R) -> Result<Vec<Pin>, GraphError> {
    let mut out = Vec::new();
    for record in reader.records_of_type(names::record::RESOURCE)? {
        let record = record?;
        let get = |k: &str| {
            record
                .properties
                .get(k)
                .and_then(Value::as_str)
                .map(str::to_string)
        };
        if get("resource_type").as_deref() != Some(DESIGN_DEPENDENCY) {
            continue;
        }
        let split = |k: &str| -> Vec<String> {
            get(k)
                .unwrap_or_default()
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect()
        };
        out.push(Pin {
            id: record.id.clone(),
            name: get("name").unwrap_or_default(),
            graph_id: get("dependency_graph_id"),
            relation: split("member_relation"),
            interfaces: split("relation_interfaces"),
        });
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(out)
}

/// The pins that name another design by its id: the members a walk can go on into.
pub fn members<R: Reader + ?Sized>(reader: &R) -> Result<Vec<Pin>, GraphError> {
    Ok(pins(reader)?
        .into_iter()
        .filter(|p| p.graph_id.as_deref().is_some_and(|g| !g.trim().is_empty()))
        .collect())
}
