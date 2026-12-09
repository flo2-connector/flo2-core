//! `review_relations`: the relations a review judged real, or a note that none was (detailed design 6, section 2,
//! the unit "typed links and their review").
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/relate.rs` (`REVIEW_RELATIONS`, `review_link_properties`,
//! `check_link_properties`, `review_relations`, `check_against_stored`), `crates/reflow2-core/src/crosslink.rs`
//! (`ensure_design_reference`, `reference_id`), `crates/reflow2-core/src/depends.rs` (`declared_dependencies`) and
//! `crates/reflow2-mcp/src/tools/capture.rs` (`review_relations`, `cross_design_links`), in reflow2's words and
//! order: each local link's other end is resolved, then the reviewed record's; each link into another design gets
//! the reference record this design keeps for it; then the core checks every link before drawing any.
//!
//! Three things differ. A link into another design is written unchecked (choice K5): reflow2 reads the other
//! design's export from disk to check the far record is in it, and flo2-core opens no file by a path. reflow2
//! writes a reference record before its core checks the links, so a refused review left it behind; here a refusal
//! writes nothing. And reflow2's refutation watch, which said what a contradiction had just refuted, is not carried
//! with the reasoning evaluator (the reasoning rules, section 5).

use serde::{Deserialize, Serialize};

use graph::{Batch, Expect, GraphError, Properties, Reader, Value};
use schema::{PropertyDef, ValueKind};

use crate::Refused;
use crate::common::fields::not_found;
use crate::common::resolve::{Unresolved, resolve};
use crate::typed_links::{DESIGN_NODE_REFERENCE, RESOURCE};

/// The relations a review may draw (reflow2's `REVIEW_RELATIONS`).
pub const REVIEW_RELATIONS: [&str; 13] = [
    "CONTRADICTS",
    "EVOLVES_INTO",
    "DEPENDS_ON",
    "CAUSES",
    "TRIGGERS",
    "BLOCKS",
    "DUPLICATES",
    "ANTICIPATES",
    "OBSOLETES",
    "RISKS",
    "MITIGATES",
    "MASKS",
    "VIOLATES",
];

/// `review_relations`' arguments (reflow2's `ReviewRelationsReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    #[serde(default)]
    pub node_type: Option<String>,
    pub node_id: String,
    #[serde(default)]
    pub links: Option<Vec<ReviewLink>>,
    #[serde(default)]
    pub note: Option<String>,
}

/// One relation for `review_relations` (reflow2's `RelationLinkReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewLink {
    pub relation: String,
    #[serde(default)]
    pub other_type: Option<String>,
    pub other_id: String,
    pub evidence: String,
    #[serde(default)]
    pub incoming: Option<bool>,
    #[serde(default)]
    pub other_design: Option<String>,
    #[serde(default)]
    pub other_name: Option<String>,
    #[serde(default)]
    pub alignment: Option<String>,
    #[serde(default)]
    pub basis: Option<String>,
    #[serde(default)]
    pub validation_status: Option<String>,
    #[serde(default)]
    pub optional: Option<bool>,
    #[serde(default)]
    pub weight_basis: Option<String>,
}

impl ReviewLink {
    /// The relation's own properties the link names (reflow2's `link_properties`), sorted by name.
    fn properties(&self) -> Vec<(String, Value)> {
        let mut out = Vec::new();
        for (name, value) in [
            ("alignment", &self.alignment),
            ("basis", &self.basis),
            ("validation_status", &self.validation_status),
            ("weight_basis", &self.weight_basis),
        ] {
            if let Some(v) = value {
                out.push((name.to_string(), Value::String(v.clone())));
            }
        }
        if let Some(b) = self.optional {
            out.push(("optional".to_string(), Value::Bool(b)));
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }
}

/// What a review did (reflow2's `ReviewOutcome`), in its fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reviewed {
    pub node_type: String,
    pub node_id: String,
    pub drawn: Vec<String>,
    pub already_present: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub state: &'static str,
}

/// One relation, its other end resolved.
pub(crate) struct Relation {
    relation: String,
    other_type: String,
    other_id: String,
    evidence: String,
    incoming: bool,
    properties: Vec<(String, Value)>,
}

fn validation(on: &str, property: &str, message: impl std::fmt::Display) -> Refused {
    Refused::Refusal(format!("Validation error on {on}.{property}: {message}"))
}

fn edge_validation(link_type: &str, property: &str, message: impl std::fmt::Display) -> Refused {
    Refused::Refusal(format!(
        "Validation error on edge {link_type}.{property}: {message}"
    ))
}

fn resolved<R: Reader + ?Sized>(
    reader: &R,
    given: Option<&str>,
    id: &str,
    field: &str,
) -> Result<String, Refused> {
    resolve(reader, given, id, field).map_err(|u| match u {
        Unresolved::Refusal(words) => Refused::Refusal(words),
        Unresolved::Failure(words) => Refused::Failure(words),
    })
}

/// The properties a review link may set for `relation`: those the schema declares on it with a default, by name
/// (reflow2's `review_link_properties`).
fn takes(relation: &str) -> Vec<(&'static str, &'static PropertyDef)> {
    schema::the_schema()
        .link_type(relation)
        .map(|t| {
            t.properties
                .iter()
                .filter(|(_, p)| p.default.is_some())
                .map(|(k, p)| (k.as_str(), p))
                .collect()
        })
        .unwrap_or_default()
}

/// A value as a refusal shows it.
fn shown(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        other => format!("{other:?}"),
    }
}

/// What a property takes, as a refusal says it.
fn legal(name: &str, def: &PropertyDef) -> String {
    match (&def.kind, &def.values) {
        (ValueKind::Enum, Some(values)) => format!("`{name}` ({})", values.join(", ")),
        (ValueKind::Bool, _) => format!("`{name}` (true or false)"),
        (kind, _) => format!("`{name}` ({kind:?})"),
    }
}

/// A property the relation does not default, or a value it does not allow, is refused (reflow2's
/// `check_link_properties`).
fn check_properties(l: &Relation) -> Result<(), Refused> {
    let takes = takes(&l.relation);
    for (name, value) in &l.properties {
        let Some((_, def)) = takes.iter().find(|(n, _)| n == name) else {
            let offered = if takes.is_empty() {
                format!("{} takes none", l.relation)
            } else {
                format!(
                    "{} takes {}",
                    l.relation,
                    takes
                        .iter()
                        .map(|(n, d)| legal(n, d))
                        .collect::<Vec<_>>()
                        .join(" and ")
                )
            };
            return Err(edge_validation(
                &l.relation,
                name,
                format!(
                    "the {rel} to '{other}' cannot set `{name}`: {rel} does not declare it with a default. A link \
                     sets only the properties its relation would otherwise default; {offered}.",
                    rel = l.relation,
                    other = l.other_id,
                ),
            ));
        };
        let ok = match (&def.kind, value) {
            (ValueKind::Enum, Value::String(s)) => def
                .values
                .as_ref()
                .is_none_or(|values| values.iter().any(|v| v == s)),
            (ValueKind::Bool, Value::Bool(_)) | (ValueKind::String, Value::String(_)) => true,
            _ => false,
        };
        if !ok {
            return Err(edge_validation(
                &l.relation,
                name,
                format!(
                    "'{}' is not a {} `{name}` (the link to '{}'): it takes {}.",
                    shown(value),
                    l.relation,
                    l.other_id,
                    legal(name, def)
                ),
            ));
        }
    }
    Ok(())
}

/// A property that differs from what the stored link says is refused, never reported as already present (reflow2's
/// `check_against_stored`).
fn check_against_stored(batch: &Batch, node_id: &str, l: &Relation) -> Result<(), Refused> {
    if l.properties.is_empty() {
        return Ok(());
    }
    let (from, to) = if l.incoming {
        (l.other_id.as_str(), node_id)
    } else {
        (node_id, l.other_id.as_str())
    };
    let Some(stored) = batch.link(&l.relation, from, to)? else {
        return Ok(());
    };
    let takes = takes(&l.relation);
    for (name, want) in &l.properties {
        let have = stored.properties.get(name).cloned().or_else(|| {
            takes
                .iter()
                .find(|(n, _)| n == name)
                .and_then(|(_, d)| d.default.clone())
        });
        if have.as_ref() == Some(want) {
            continue;
        }
        let have = have.as_ref().map_or_else(|| "nothing".to_string(), shown);
        return Err(edge_validation(
            &l.relation,
            name,
            format!(
                "'{from}' {rel} '{to}' is already stored with `{name}` {have}, and this link says {want}. \
                 review_relations draws a relation and never revises one, so it will not report this as already \
                 present. To restate the stored edge, call create_edge with edge_type {rel}, the same two ends, and \
                 props carrying `{name}` {want} AND the stored `evidence` again — create_edge replaces the edge's \
                 properties, so evidence left out is lost.",
                rel = l.relation,
                want = shown(want),
            ),
        ));
    }
    Ok(())
}

/// The fingerprint of `design` as this design last pinned it, when a dependency on it is declared (reflow2's
/// `declared_dependencies`, read for the reference's `design_fingerprint_at_link`).
fn fingerprint(batch: &Batch, design: &str) -> Result<Option<String>, GraphError> {
    let text = |p: &Properties, k: &str| match p.get(k) {
        Some(Value::String(s)) => Some(s.clone()),
        _ => None,
    };
    for r in batch.records_by_property(
        RESOURCE,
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
fn ensure_reference(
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
            RESOURCE,
            "other_design",
            "a link into another design needs that design's id and the node's id there",
        ));
    }
    if design == this_design {
        return Err(validation(
            RESOURCE,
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
        .record(RESOURCE, &id)?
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
    batch.put_record(RESOURCE, &id, props, Expect::Either)?;
    Ok(id)
}

/// A link to a record in this design, its other end resolved (reflow2's handler, before the core).
pub(crate) fn local(batch: &Batch, l: ReviewLink) -> Result<Relation, Refused> {
    let other_type = resolved(batch, l.other_type.as_deref(), &l.other_id, "other_type")?;
    let properties = l.properties();
    Ok(Relation {
        relation: l.relation,
        other_type,
        other_id: l.other_id,
        evidence: l.evidence,
        incoming: l.incoming.unwrap_or(false),
        properties,
    })
}

/// A link into another design, drawn to the reference this design keeps for the far record (reflow2's
/// `cross_design_links`).
pub(crate) fn across(
    batch: &mut Batch,
    this_design: &str,
    l: ReviewLink,
) -> Result<Relation, Refused> {
    let properties = l.properties();
    let id = ensure_reference(
        batch,
        this_design,
        l.other_design.as_deref().unwrap_or_default(),
        &l.other_id,
        l.other_type.as_deref(),
        l.other_name.as_deref(),
    )?;
    Ok(Relation {
        relation: l.relation,
        other_type: RESOURCE.to_string(),
        other_id: id,
        evidence: l.evidence,
        incoming: l.incoming.unwrap_or(false),
        properties,
    })
}

/// Whether a link goes into another design.
pub(crate) fn goes_across(l: &ReviewLink) -> bool {
    l.other_design
        .as_deref()
        .is_some_and(|d| !d.trim().is_empty())
}

/// Review a record's relations (reflow2's `review_relations`), in the design whose id is `this_design`: each local
/// link's other end is resolved, then the reviewed record's type, then each link into another design gets its
/// reference.
pub fn review(batch: &mut Batch, this_design: &str, args: Review) -> Result<Reviewed, Refused> {
    let node_id = args.node_id;
    let mut links: Vec<Relation> = Vec::new();
    let mut far: Vec<ReviewLink> = Vec::new();
    for l in args.links.unwrap_or_default() {
        if goes_across(&l) {
            far.push(l);
        } else {
            links.push(local(batch, l)?);
        }
    }
    let node_type = resolved(&*batch, args.node_type.as_deref(), &node_id, "node_type")?;
    for l in far {
        links.push(across(batch, this_design, l)?);
    }
    relate(batch, &node_type, &node_id, &links, args.note.as_deref())
}

/// The review itself (reflow2's core `review_relations`): the record must exist; a review needs links or a note;
/// every link is checked before any is drawn; the note is kept only when nothing was drawn or found.
pub(crate) fn relate(
    batch: &mut Batch,
    node_type: &str,
    node_id: &str,
    links: &[Relation],
    note: Option<&str>,
) -> Result<Reviewed, Refused> {
    let (node_type, node_id) = (node_type.to_string(), node_id.to_string());
    let Some(existing) = batch.record(&node_type, &node_id)? else {
        return Err(Refused::Refusal(not_found(&node_type, &node_id)));
    };
    let note = note
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(str::to_string);
    if links.is_empty() && note.is_none() {
        return Err(validation(
            &node_type,
            "no_relation_note",
            "a review needs an outcome: either the relations you drew, or a note saying what you searched and why \
             nothing was honest. Recording neither leaves this node indistinguishable from one nobody has opened, \
             which is the state this call exists to rule out.",
        ));
    }
    // Every link is checked before any is drawn: a review refused part-way would hold half a judgement.
    for l in links {
        if !REVIEW_RELATIONS.contains(&l.relation.as_str()) {
            return Err(validation(
                &node_type,
                "relation",
                format!(
                    "'{}' is not a relation a review can draw (one of {}). Structural edges like CONTAINS and \
                     SATISFIES are design, not commentary, and are written with their own tools.",
                    l.relation,
                    REVIEW_RELATIONS.join(", ")
                ),
            ));
        }
        if l.evidence.trim().is_empty() {
            return Err(validation(
                &node_type,
                "evidence",
                format!(
                    "the {} to '{}' needs its reason in one sentence — a relation with no evidence is an assertion \
                     the next reader can neither check nor overturn.",
                    l.relation, l.other_id
                ),
            ));
        }
        if l.other_id == node_id {
            return Err(validation(
                &node_type,
                "other_id",
                format!("'{node_id}' cannot be related to itself."),
            ));
        }
        if batch.record(&l.other_type, &l.other_id)?.is_none() {
            return Err(Refused::Refusal(not_found(&l.other_type, &l.other_id)));
        }
        check_properties(l)?;
        check_against_stored(batch, &node_id, l)?;
    }

    let mut drawn = Vec::new();
    let mut already_present = Vec::new();
    for l in links {
        let (from_type, from, to_type, to) = if l.incoming {
            (
                l.other_type.as_str(),
                l.other_id.as_str(),
                node_type.as_str(),
                node_id.as_str(),
            )
        } else {
            (
                node_type.as_str(),
                node_id.as_str(),
                l.other_type.as_str(),
                l.other_id.as_str(),
            )
        };
        // The link read back as a sentence, subject first.
        let label = format!("{from} {} {to}", l.relation);
        if batch.link(&l.relation, from, to)?.is_some() {
            already_present.push(label);
            continue;
        }
        let mut props = Properties::new();
        props.insert(
            "evidence".into(),
            Value::String(l.evidence.trim().to_string()),
        );
        for (k, v) in &l.properties {
            props.insert(k.clone(), v.clone());
        }
        batch.put_link(&l.relation, from_type, from, to_type, to, props)?;
        drawn.push(label);
    }

    // The note is stored only when the review drew nothing: where a link exists, the link is the record.
    let store_note = drawn.is_empty() && already_present.is_empty();
    if store_note && let Some(n) = &note {
        let mut props = existing.properties;
        props.insert("no_relation_note".into(), Value::String(n.clone()));
        batch.put_record(&node_type, &node_id, props, Expect::Existing)?;
    }
    Ok(Reviewed {
        node_type,
        node_id,
        drawn,
        already_present,
        note: if store_note { note } else { None },
        state: if store_note {
            "reviewed_unlinked"
        } else {
            "linked"
        },
    })
}
