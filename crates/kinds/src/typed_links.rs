//! The typed-links unit's reads (detailed design 6, section 2, the row "typed links and their review"): which
//! design and record a reference stands for.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/crosslink.rs` (`reference_target`, `DESIGN_NODE_REFERENCE`).
//! A link to a record in another design is a reference record in this one, written unchecked (choice K5); a search
//! hit's linked records name the design and record each reference stands for (detailed design 5, choice T6). The
//! unit's writes come with build 4 of 8.

use graph::{GraphError, Reader, Value};

/// The record type a reference is kept as.
pub const RESOURCE: &str = "Resource";

/// The `resource_type` of a reference to a record in another design.
pub const DESIGN_NODE_REFERENCE: &str = "design-node-reference";

/// The other design and record the reference `id` stands for, when `id` is one: an id starting `xref:` that names
/// a Resource of type `design-node-reference` with both ends stated.
pub fn reference_target<R: Reader + ?Sized>(
    reader: &R,
    id: &str,
) -> Result<Option<(String, String)>, GraphError> {
    if !id.starts_with("xref:") {
        return Ok(None);
    }
    let Some(record) = reader.record(RESOURCE, id)? else {
        return Ok(None);
    };
    let text = |key: &str| {
        record
            .properties
            .get(key)
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .map(str::to_string)
    };
    if text("resource_type").as_deref() != Some(DESIGN_NODE_REFERENCE) {
        return Ok(None);
    }
    Ok(text("design_graph_id").zip(text("design_node_id")))
}
