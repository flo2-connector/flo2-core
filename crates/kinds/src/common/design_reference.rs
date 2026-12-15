//! The reference a design keeps for a record another design holds (detailed design 6, section 2, `common`): the
//! record `xref:<design>:<record>` that a link into another design is drawn to, written or refreshed, with the
//! fingerprint of that design as this one last pinned it. One copy for `review_relations` and `add_decision` with
//! `other_design`, and for `receive_from_design` and `send_to_design` (moved here from the typed links' review on
//! 2026-12-11).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/crosslink.rs` (`ensure_design_reference`, `reference_id`)
//! and `crates/reflow2-core/src/depends.rs` (`declared_dependencies`).

use graph::{Batch, Expect, GraphError, Properties, Reader as _, Value};
use schema::names;

use crate::Refused;
use crate::typed_links::DESIGN_NODE_REFERENCE;

fn validation(on: &str, property: &str, message: impl std::fmt::Display) -> Refused {
    Refused::Refusal(format!("Validation error on {on}.{property}: {message}"))
}

/// The fingerprint of `design` as this design last pinned it, when a dependency on it is declared (reflow2's
/// `declared_dependencies`, read for the reference's `design_fingerprint_at_link`).
fn fingerprint(batch: &Batch, design: &str) -> Result<Option<String>, GraphError> {
    let text = |p: &Properties, k: &str| match p.get(k) {
        Some(Value::String(s)) => Some(s.clone()),
        _ => None,
    };
    for r in batch.records_by_property(
        names::record::RESOURCE,
        "resource_type",
        &Value::String("design-dependency".into()),
    )? {
        let p = r?.properties;
        if text(&p, "dependency_graph_id").as_deref() == Some(design) {
            return Ok(text(&p, "design_address_hash")
                .or_else(|| text(&p, "design_export_hash"))
                .filter(|h| !h.trim().is_empty()));
        }
    }
    Ok(None)
}

/// The reference this design keeps for `node_id` in `design`, written or refreshed (reflow2's
/// `ensure_design_reference`); its id.
pub(crate) fn ensure_reference(
    batch: &mut Batch,
    this_design: &str,
    design: &str,
    node_id: &str,
    node_type: Option<&str>,
    name: Option<&str>,
) -> Result<String, Refused> {
    let (design, node_id) = (design.trim(), node_id.trim());
    if design.is_empty() || node_id.is_empty() {
        return Err(validation(
            names::record::RESOURCE,
            "other_design",
            "a link into another design needs that design's id and the node's id there",
        ));
    }
    if design == this_design {
        return Err(validation(
            names::record::RESOURCE,
            "other_design",
            format!(
                "'{design}' is THIS design. Link to {node_id} directly, without other_design: a reference stands in \
                 only for a node another design holds"
            ),
        ));
    }
    let id = format!("xref:{design}:{node_id}");
    let fingerprint = fingerprint(batch, design)?;
    let mut props = batch
        .record(names::record::RESOURCE, &id)?
        .map(|r| r.properties)
        .unwrap_or_default();
    let stored_name = match props.get("name") {
        Some(Value::String(s)) if !s.trim().is_empty() => Some(s.clone()),
        _ => None,
    };
    let shown = name
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(str::to_string)
        .or(stored_name)
        .unwrap_or_else(|| format!("{node_id} (in design {design})"));
    let mut put = |k: &str, v: &str| props.insert(k.to_string(), Value::String(v.to_string()));
    put("name", &shown);
    put("resource_type", DESIGN_NODE_REFERENCE);
    put("design_graph_id", design);
    put("design_node_id", node_id);
    if let Some(t) = node_type.map(str::trim).filter(|t| !t.is_empty()) {
        put("design_node_type", t);
    }
    match fingerprint {
        Some(f) => {
            props.insert("design_fingerprint_at_link".into(), Value::String(f));
        }
        None => {
            props.remove("design_fingerprint_at_link");
        }
    }
    batch.put_record(names::record::RESOURCE, &id, props, Expect::Either)?;
    Ok(id)
}
