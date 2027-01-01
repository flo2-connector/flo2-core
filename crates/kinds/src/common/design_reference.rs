//! The reference a design keeps for a record another design holds (detailed design 6, section 2, `common`): the
//! record `xref:<design>:<record>` that a link into another design is drawn to, written or refreshed, with the
//! fingerprint of that design as this one last pinned it. One copy for `review_relations` and `add_decision` with
//! `other_design`, and for `receive_from_design` and `send_to_design` (moved here from the typed links' review on
//! 2026-12-11).
//!
//! And every reference a design keeps, read with the links that point at it, for `upstream_status` (2026-12-22).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/crosslink.rs` (`ensure_design_reference`, `reference_id`,
//! `design_references`).

use graph::{Expect, GraphError, Reader, Record, Value, Writer};
use schema::names;
use serde::Serialize;

use crate::Refused;
use crate::common::definitions::REVIEW_RELATIONS;
use crate::typed_links::DESIGN_NODE_REFERENCE;

fn validation(on: &str, property: &str, message: impl std::fmt::Display) -> Refused {
    Refused::Refusal(format!("Validation error on {on}.{property}: {message}"))
}

/// A reference to a record in another design, with the links drawn between it and this design's records (reflow2's
/// `DesignReference`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reference {
    /// The reference's own id here, `xref:<design>:<record>`.
    pub id: String,
    /// The other design's id.
    pub design: String,
    /// The record's id there.
    pub node_id: String,
    /// Its type there, when the one who linked it said.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_type: Option<String>,
    /// Its name, as it was linked, or the reference's id.
    pub name: String,
    /// The other design's fingerprint, as this design's pin of it stood when the link was made; none when nothing
    /// here had one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fingerprint_at_link: Option<String>,
    pub links: Vec<ReferenceLink>,
}

/// One link between a record here and a reference (reflow2's `ReferenceLink`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReferenceLink {
    /// The record here.
    pub node_id: String,
    pub relation: String,
    /// `out`: the record here RELATION the one there; `in`: the other way round.
    pub direction: &'static str,
}

fn text_of(record: &Record, key: &str) -> Option<String> {
    record
        .properties
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .map(str::to_string)
}

/// The records of every reference this design keeps, in id order, read by the index of `resource_type`.
pub(crate) fn reference_records<R: Reader + ?Sized>(reader: &R) -> Result<Vec<Record>, GraphError> {
    let mut out = reader
        .records_by_property(
            names::record::RESOURCE,
            "resource_type",
            &Value::String(DESIGN_NODE_REFERENCE.into()),
        )?
        .collect::<Result<Vec<Record>, GraphError>>()?;
    out.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(out)
}

/// The references this design keeps to records of others, in id order, without their links: each its own id, the other
/// design's, and the record's id there; for a change's spread carried on into this design from another (2026-12-22).
pub fn kept_references<R: Reader + ?Sized>(
    reader: &R,
) -> Result<Vec<(String, String, String)>, GraphError> {
    let of = |record: &Record, key| text_of(record, key).unwrap_or_default();
    Ok(reference_records(reader)?
        .into_iter()
        .map(|r| {
            let (design, node) = (of(&r, "design_graph_id"), of(&r, "design_node_id"));
            (r.id, design, node)
        })
        .collect())
}

/// Every reference this design keeps to a record in another, in id order, with its links: the review relations, then
/// the two a hand-off draws across designs, a piece that decomposes its parent's requirement and a derived
/// requirement governed by the decision that forced it (reflow2's `design_references`).
pub fn references<R: Reader + ?Sized>(reader: &R) -> Result<Vec<Reference>, GraphError> {
    let mut out = Vec::new();
    for record in reference_records(reader)? {
        let mut links = Vec::new();
        for relation in REVIEW_RELATIONS
            .into_iter()
            .chain([names::link::DECOMPOSES, names::link::GOVERNED_BY])
        {
            for link in reader.links_in(&record.id, Some(relation))? {
                links.push(ReferenceLink {
                    node_id: link?.from,
                    relation: relation.to_string(),
                    direction: "out",
                });
            }
            for link in reader.links_out(&record.id, Some(relation))? {
                links.push(ReferenceLink {
                    node_id: link?.to,
                    relation: relation.to_string(),
                    direction: "in",
                });
            }
        }
        out.push(Reference {
            design: text_of(&record, "design_graph_id").unwrap_or_default(),
            node_id: text_of(&record, "design_node_id").unwrap_or_default(),
            node_type: text_of(&record, "design_node_type"),
            name: text_of(&record, "name").unwrap_or_else(|| record.id.clone()),
            fingerprint_at_link: text_of(&record, "design_fingerprint_at_link"),
            id: record.id,
            links,
        });
    }
    Ok(out)
}

/// The fingerprint of `design` as this design last pinned it, when a dependency on it is declared, for the
/// reference's `design_fingerprint_at_link`.
fn fingerprint(batch: &dyn Writer, design: &str) -> Result<Option<String>, GraphError> {
    Ok(super::pin::pins(batch)?
        .into_iter()
        .find(|p| p.graph_id.as_deref() == Some(design))
        .and_then(|p| p.design_address_hash.or(p.design_export_hash))
        .filter(|h| !h.trim().is_empty()))
}

/// The id of the reference a design keeps for `record` in `design`: what a write that names both draws its link to
/// (reflow2's `reference_id`).
pub fn reference_id(design: &str, record: &str) -> String {
    format!("xref:{}:{}", design.trim(), record.trim())
}

/// The other design whose record the reference `id` stands for, when it is written as [`reference_id`] writes one.
pub fn design_of_reference(id: &str) -> Option<&str> {
    let (design, record) = id.strip_prefix("xref:")?.split_once(':')?;
    (!design.is_empty() && !record.is_empty()).then_some(design)
}

/// Whether the records of a type are of the design that holds them: not people, not what stands for something elsewhere (a pin, a
/// reference), and not what was kept of another record.
pub fn is_of_the_design_itself(record_type: &str) -> bool {
    ![
        names::record::RESOURCE,
        names::record::CONTRIBUTOR,
        names::record::SNAPSHOT,
    ]
    .contains(&record_type)
}

/// The reference this design keeps for `node_id` in `design`, written or refreshed (reflow2's
/// `ensure_design_reference`); its id.
pub(crate) fn ensure_reference(
    batch: &mut dyn Writer,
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
    let id = reference_id(design, node_id);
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
