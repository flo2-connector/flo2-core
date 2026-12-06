// From reflow2 0.105.0 crates/reflow2-core/src/graph.rs (`widen_ints_for_float_props`, `declared_node_refs`,
// `refuse_dangling_node_refs`, `dangling_node_ref_error`) and src/twins.rs (`twin_edge_refusal`, `keep_twins_on_write`'s
// reading of a pair), kept in meaning and in their words.
//! The checks every ordinary write passes that belong to no kind: a reserved stamp name, widening a whole number, a
//! record-naming property, and a paired link (detailed design 3, section 3).

use std::collections::BTreeMap;

use schema::{PairedLink, PropertyDef, TwinEnd, ValueKind};

use crate::stamps::STAMP_NAMES;
use crate::view::Ctx;
use crate::{GraphError, Properties, Value};

/// A caller's property under a reserved stamp name is refused (interface 3, rule 9).
pub(crate) fn refuse_stamp_names<'n>(
    type_name: &str,
    names: impl IntoIterator<Item = &'n String>,
) -> Result<(), GraphError> {
    for name in names {
        if STAMP_NAMES.contains(&name.as_str()) {
            return Err(GraphError::StampNamed {
                type_name: type_name.to_string(),
                property: name.clone(),
            });
        }
    }
    Ok(())
}

/// Widen a whole number to a number where the schema declares the property a number, and only where a number holds
/// it exactly (within 2^53): reflow2's rule, since JSON clients write `confidence: 1`.
pub(crate) fn widen(defs: &BTreeMap<String, PropertyDef>, properties: &mut Properties) {
    for (name, value) in properties.iter_mut() {
        if let Value::Int(i) = value
            && defs.get(name).is_some_and(|d| d.kind == ValueKind::Float)
            && i.unsigned_abs() <= (1u64 << 53)
        {
            *value = Value::Float(*i as f64);
        }
    }
}

/// The properties a type declares as naming a record, with the id each names here, sorted. An absent or empty
/// value names nothing and is not returned.
pub(crate) fn named_ids(
    defs: &BTreeMap<String, PropertyDef>,
    properties: &Properties,
) -> Vec<(String, String)> {
    defs.iter()
        .filter(|(_, def)| def.node_ref)
        .filter_map(|(name, _)| match properties.get(name) {
            Some(Value::String(id)) if !id.is_empty() => Some((name.clone(), id.clone())),
            _ => None,
        })
        .collect()
}

/// The first record-naming property that names no record this design holds, read through the batch (a record put
/// earlier in the same batch counts).
pub(crate) fn first_naming_nothing(
    ctx: &Ctx<'_>,
    type_name: &str,
    defs: &BTreeMap<String, PropertyDef>,
    properties: &Properties,
) -> Result<Option<GraphError>, GraphError> {
    for (property, id) in named_ids(defs, properties) {
        if id.as_bytes().contains(&0) || ctx.types_of(&id)?.is_empty() {
            return Ok(Some(GraphError::NamesNoRecord {
                type_name: type_name.to_string(),
                property,
                id,
            }));
        }
    }
    Ok(None)
}

/// The text of a property, when it holds non-empty text.
pub(crate) fn text_of<'p>(properties: &'p Properties, name: &str) -> Option<&'p str> {
    properties
        .get(name)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
}

/// The pairs a record type carries the ruling property of.
pub(crate) fn pairs_of_record(record_type: &str) -> impl Iterator<Item = &'static PairedLink> + '_ {
    schema::the_schema()
        .paired_links()
        .iter()
        .filter(move |p| p.record_type == record_type)
}

/// A paired link's two ends, from the record carrying the property and the record it names.
pub(crate) fn paired_ends<'s>(
    names: TwinEnd,
    owner: &'s str,
    named: &'s str,
) -> (&'s str, &'s str) {
    match names {
        TwinEnd::Source => (named, owner),
        TwinEnd::Target => (owner, named),
    }
}

/// Why putting (or, with `deleting`, deleting) this link directly would put a paired property and its link out of
/// step, or `None` when the link is no property's copy. Read through the batch.
///
/// Deleting the copy of a property that still names its far end is refused, as reflow2 refuses it; putting a link
/// that disagrees with the property is refused, as reflow2 refuses it.
// DESIGN-QUESTION: interface 3 (rule 8, and its check: "putting that link directly is refused") refuses putting the
// copy directly even where it agrees with the property; reflow2 0.105.0 let an agreeing put through as a rewrite. The
// interface's reading is taken: an agreeing put is refused too, in words that say the store draws it. Deleting a stray
// that disagrees with its property is allowed, as in reflow2: it is no property's copy.
pub(crate) fn paired_refusal(
    ctx: &Ctx<'_>,
    link_type: &str,
    from: &str,
    to: &str,
    deleting: bool,
) -> Result<Option<GraphError>, GraphError> {
    for pair in schema::the_schema().paired_links() {
        if pair.twin.edge != link_type {
            continue;
        }
        let (owner_id, far) = match pair.twin.names {
            TwinEnd::Source => (to, from),
            TwinEnd::Target => (from, to),
        };
        let code = crate::layout::record_code(&pair.record_type)?;
        let Some((_, owner)) = ctx.raw_record(code, owner_id)? else {
            // Not this pair's record type at that end, or a missing end, which the end check refuses in its own
            // words.
            continue;
        };
        let owner_type = &pair.record_type;
        let property = &pair.property;
        let names = text_of(&owner, property);
        let agrees = names == Some(far);
        let message = if deleting && agrees {
            format!(
                "{link_type} {from} -> {to} is the copy of {owner_type}.{property} on '{owner_id}', which \
                 still names '{far}'. The property is the authority and the edge follows it: change \
                 {property} to move the relation."
            )
        } else if !deleting && agrees {
            format!(
                "{link_type} {from} -> {to} is the copy of {owner_type}.{property} on '{owner_id}', which \
                 names '{far}'. {link_type} here is the COPY of that property, so the store draws it: it is \
                 already drawn, and nothing was written."
            )
        } else if !deleting {
            let named = names.map_or_else(|| "nothing".to_string(), |n| format!("'{n}'"));
            let mut m = format!(
                "{link_type} {from} -> {to} would disagree with {owner_type}.{property} on '{owner_id}', \
                 which names {named}. {link_type} here is the COPY of that property, so the store draws it: \
                 set {property} and the edge follows."
            );
            if let Some(other) = &pair.twin.strays_become {
                m.push_str(&format!(
                    " To say this {owner_type} ALSO concerns '{far}', draw {other} from '{owner_id}' to \
                     '{far}' — that is the edge for it \
                     (dec:has-temporal-fact-means-only-the-subject-and-also-concerns-is-about-entity)."
                ));
            }
            m
        } else {
            continue;
        };
        return Ok(Some(GraphError::PairedLinkWrittenDirectly {
            link_type: link_type.to_string(),
            record_type: owner_type.clone(),
            property: property.clone(),
            message,
        }));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_whole_number_is_widened_only_for_a_number_property_and_only_when_exact() {
        let schema = schema::the_schema();
        let defs = &schema
            .record_type("DimensionAssessment")
            .unwrap()
            .properties;
        let mut props = Properties::new();
        props.insert("score".into(), Value::Int(1));
        props.insert("evidence_count".into(), Value::Int(3));
        props.insert("confidence".into(), Value::Int(i64::MAX));
        widen(defs, &mut props);
        assert_eq!(props["score"], Value::Float(1.0));
        assert_eq!(props["evidence_count"], Value::Int(3));
        assert_eq!(props["confidence"], Value::Int(i64::MAX));
    }
}
