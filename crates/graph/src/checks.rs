// From reflow2 0.105.0 crates/reflow2-core/src/graph.rs (`refuse_dangling_node_refs`, `dangling_node_ref_error`;
// the widening and the reference reader are `schema::hints`') and src/twins.rs (`twin_edge_refusal`, `keep_twins_on_write`'s
// reading of a pair), kept in meaning and in their words.
//! The checks every ordinary write passes that belong to no kind: a reserved stamp name, widening a whole number, a
//! record-naming property, and a paired link (detailed design 3, section 3).

use std::collections::BTreeMap;

use schema::{PairedLink, PropertyDef, Refusal, RefusalKind, TwinEnd, TypeKind};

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

/// Widen a whole number where the schema declares a number (`schema::hints`, which every module that checks reads).
pub(crate) use schema::hints::widen_whole_numbers as widen;

/// The properties a type declares as naming a record, with the id each names here, sorted (`schema::hints`).
pub(crate) use schema::hints::declared_refs as named_ids;

/// Refuse an id with a zero byte in it (interface 3, rule 12).
pub(crate) fn check_id(id: &str) -> Result<(), GraphError> {
    if id.as_bytes().contains(&0) {
        return Err(GraphError::BadId { id: id.to_string() });
    }
    Ok(())
}

/// The refusal of a change that would remove a property the type requires.
pub(crate) fn cannot_be_unset(record_type: &str, name: &str) -> GraphError {
    GraphError::RefusedBySchema(Refusal {
        kind: RefusalKind::MissingRequired,
        on: TypeKind::Record,
        type_name: record_type.to_string(),
        property: Some(name.to_string()),
        reason: format!(
            "`{name}` is REQUIRED on {record_type} and cannot be unset: a null here would \
             leave a node the schema cannot read. Omit the field to keep the stored value, \
             or pass a value."
        ),
    })
}

/// What the two checks below read, uncounted: a batch's own writes over its view, or in a test the stand-in's.
pub(crate) trait Held {
    /// Whether any record of the design holds this id.
    fn holds_id(&self, id: &str) -> Result<bool, GraphError>;

    /// The properties of one record.
    fn properties_of(&self, record_type: &str, id: &str) -> Result<Option<Properties>, GraphError>;
}

impl Held for Ctx<'_> {
    fn holds_id(&self, id: &str) -> Result<bool, GraphError> {
        Ok(!self.types_of(id)?.is_empty())
    }

    fn properties_of(&self, record_type: &str, id: &str) -> Result<Option<Properties>, GraphError> {
        let code = self.layout.record_code(record_type)?;
        Ok(self.raw_record(code, id)?.map(|(_, properties)| properties))
    }
}

/// The first record-naming property that names no record this design holds, read through the batch (a record put
/// earlier in the same batch counts).
pub(crate) fn first_naming_nothing(
    held: &impl Held,
    type_name: &str,
    defs: &BTreeMap<String, PropertyDef>,
    properties: &Properties,
) -> Result<Option<GraphError>, GraphError> {
    for (property, id) in named_ids(defs, properties) {
        if id.as_bytes().contains(&0) || !held.holds_id(&id)? {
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
pub(crate) fn pairs_of_record<'a>(
    schema: &'static schema::Schema,
    record_type: &'a str,
) -> impl Iterator<Item = &'static PairedLink> + 'a {
    schema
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
/// step, or `None` when the link is no property's copy or the write agrees with the property. Read through the batch.
///
/// As reflow2 0.105.0 (`twin_edge_refusal`) and interface 3's rule 8 (reworded on the owner's word of 2026-12-06):
/// putting a link that disagrees with the property is refused; putting one that agrees goes on as an ordinary put,
/// which writes nothing when the link is already there as the property drew it; deleting the copy of a property
/// that still names its far end is refused; deleting a stray that disagrees with its property is allowed, since it
/// is no property's copy.
pub(crate) fn paired_refusal(
    held: &impl Held,
    schema: &'static schema::Schema,
    link_type: &str,
    from: &str,
    to: &str,
    deleting: bool,
) -> Result<Option<GraphError>, GraphError> {
    for pair in schema.paired_links() {
        if pair.twin.edge != link_type {
            continue;
        }
        let (owner_id, far) = match pair.twin.names {
            TwinEnd::Source => (to, from),
            TwinEnd::Target => (from, to),
        };
        let Some(owner) = held.properties_of(&pair.record_type, owner_id)? else {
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
        } else if !deleting && !agrees {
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
