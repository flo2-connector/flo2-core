// From reflow2 0.105.0 crates/reflow2-core/src/foundation/core/schema.rs (node_refusals, edge_refusals, check_property_value) and src/graph.rs (the self-link refusal's words).
//! The three checks: a record, a link, and one value.
//!
//! reflow2 had two functions of each kind, one for a write that stopped at the
//! first refusal and one for rechecking stored data that returned them all.
//! Here there is one check that returns them all, in a fixed order; `graph`
//! refuses a write with the first (interface 2, section 6). The words of each
//! refusal are reflow2 0.105.0's, so a refused tool call reads the same.

use crate::{
    CheckReport, End, LinkType, Properties, PropertyDef, Refusal, RefusalKind, Schema, TypeKind,
    TypeTables, Value, ValueKind,
};

impl Schema {
    /// Check one record against its type.
    ///
    /// 1. If the type is not known, the report has that one refusal.
    /// 2. Each missing property that has a default gets it.
    /// 3. Each required property still missing is a refusal, by name.
    /// 4. Each value is checked against its property, by name.
    /// 5. Each property the type does not declare is named, not refused, and
    ///    kept.
    pub fn check_record(&self, record_type: &str, properties: Properties) -> CheckReport {
        let Some(def) = self.record_types.get(record_type) else {
            return unknown(TypeKind::Record, record_type, properties);
        };
        check_properties(
            TypeKind::Record,
            record_type,
            &def.properties,
            &def.tables,
            properties,
            Vec::new(),
        )
    }

    /// Check one link against its type: the record at each end, then its
    /// properties as [`Schema::check_record`] checks a record's.
    ///
    /// The ends are checked first: whether the link joins a record to itself
    /// where its type does not allow that, then whether the record types at
    /// both ends are ones the type allows (`*` allows any). A refused pair does
    /// not stop the property checks, so one answer names everything.
    ///
    /// A link that is already stored and written again is never refused for
    /// joining a record to itself (reflow2 treats it as an update). Only
    /// `graph` knows whether the link is stored, so that exception is `graph`'s.
    // DESIGN-QUESTION: interface 2 gives a link check "its type, the types at
    // both ends, its properties", but a link from a record to itself can only
    // be told from the records' ids, and reflow2's words for that refusal name
    // the id; so each end is given as its type and its id (`End`).
    pub fn check_link(
        &self,
        link_type: &str,
        from: End<'_>,
        to: End<'_>,
        properties: Properties,
    ) -> CheckReport {
        let Some(def) = self.link_types.get(link_type) else {
            return unknown(TypeKind::Link, link_type, properties);
        };
        check_properties(
            TypeKind::Link,
            link_type,
            &def.properties,
            &def.tables,
            properties,
            end_refusals(link_type, def, from, to),
        )
    }

    /// Check one value against one property of a record type or link type
    /// (step 4 of [`Schema::check_record`] alone). `None` when it fits, and
    /// when the type does not declare the property: an undeclared property is
    /// never refused. A type that is not known is refused in reflow2's words
    /// for a record type, as reflow2's one-value check is.
    pub fn check_value(&self, type_name: &str, property: &str, value: &Value) -> Option<Refusal> {
        let (on, properties) = match (
            self.record_types.get(type_name),
            self.link_types.get(type_name),
        ) {
            (Some(def), _) => (TypeKind::Record, &def.properties),
            (None, Some(def)) => (TypeKind::Link, &def.properties),
            (None, None) => {
                return Some(Refusal {
                    kind: RefusalKind::UnknownType,
                    on: TypeKind::Record,
                    type_name: type_name.to_string(),
                    property: None,
                    reason: String::new(),
                });
            }
        };
        let def = properties.get(property)?;
        check_property_value(def, value)
            .err()
            .map(|(kind, reason)| refusal(kind, on, type_name, property, reason))
    }
}

/// The answer for a type that is not known: that one refusal, and the
/// properties back as they were.
fn unknown(on: TypeKind, type_name: &str, properties: Properties) -> CheckReport {
    CheckReport {
        refusals: vec![Refusal {
            kind: RefusalKind::UnknownType,
            on,
            type_name: type_name.to_string(),
            property: None,
            reason: String::new(),
        }],
        undeclared: Vec::new(),
        properties,
    }
}

fn refusal(
    kind: RefusalKind,
    on: TypeKind,
    type_name: &str,
    property: &str,
    reason: String,
) -> Refusal {
    Refusal {
        kind,
        on,
        type_name: type_name.to_string(),
        property: Some(property.to_string()),
        reason,
    }
}

/// The refusals about a link's ends.
// DESIGN-QUESTION: the design lists the end types before "whether a record may
// be linked to itself" and fixes no order between the two. reflow2 0.105.0
// refuses a self-link before it checks the end types, so a write refused for
// both gives reflow2's first refusal; that order is kept here.
fn end_refusals(link_type: &str, def: &LinkType, from: End<'_>, to: End<'_>) -> Vec<Refusal> {
    let mut refusals = Vec::new();
    if def.irreflexive && from.id == to.id {
        let id = from.id;
        refusals.push(refusal(
            RefusalKind::LinksToItself,
            TypeKind::Link,
            link_type,
            "endpoints",
            format!(
                "'{id}' cannot be joined to itself by {link_type}: {link_type} is a \
                 relation between two different nodes (the schema declares it irreflexive), so \
                 an edge from a node to itself means nothing. Nothing was written. Name the \
                 other node it relates to; if you meant to update this node, its own tool \
                 does that without drawing an edge."
            ),
        ));
    }
    if !def.from.accepts(from.record_type) || !def.to.accepts(to.record_type) {
        refusals.push(Refusal {
            kind: RefusalKind::EndNotAllowed,
            on: TypeKind::Link,
            type_name: link_type.to_string(),
            property: None,
            reason: format!("cannot connect {} to {}", from.record_type, to.record_type),
        });
    }
    refusals
}

/// Steps 2 to 5 of a check, after any refusals that come before them.
fn check_properties(
    on: TypeKind,
    type_name: &str,
    declared: &std::collections::BTreeMap<String, PropertyDef>,
    tables: &TypeTables,
    mut properties: Properties,
    mut refusals: Vec<Refusal>,
) -> CheckReport {
    for (name, default) in &tables.defaults {
        if !properties.contains_key(name) {
            properties.insert(name.clone(), default.clone());
        }
    }
    for name in &tables.required {
        if !properties.contains_key(name) {
            refusals.push(refusal(
                RefusalKind::MissingRequired,
                on,
                type_name,
                name,
                "required property is missing".to_string(),
            ));
        }
    }
    let mut undeclared = Vec::new();
    for (name, value) in &properties {
        match declared.get(name) {
            None => undeclared.push(name.clone()),
            Some(def) => {
                if let Err((kind, reason)) = check_property_value(def, value) {
                    refusals.push(refusal(kind, on, type_name, name, reason));
                }
            }
        }
    }
    CheckReport {
        refusals,
        undeclared,
        properties,
    }
}

/// Check one value against one property's definition: its kind, its allowed
/// values or range, and whether it may be empty. The reason is reflow2's words.
fn check_property_value(def: &PropertyDef, value: &Value) -> Result<(), (RefusalKind, String)> {
    if value.is_null() {
        if def.required && !def.nullable {
            return Err((
                RefusalKind::Empty,
                "required property cannot be null".to_string(),
            ));
        }
        return Ok(());
    }

    // A whole number is not a number here, nor the other way round: `graph`
    // widens a whole number given for a number before it asks, as reflow2's
    // graph did. A date and time is held as any text.
    match (def.kind, value) {
        (ValueKind::String, Value::String(_))
        | (ValueKind::Int, Value::Int(_))
        | (ValueKind::Float, Value::Float(_))
        | (ValueKind::Bool, Value::Bool(_))
        | (ValueKind::Datetime, Value::String(_)) => {}
        (ValueKind::Enum, Value::String(s)) => {
            if let Some(valid) = &def.values
                && !valid.contains(s)
            {
                return Err((
                    RefusalKind::NotAllowed,
                    format!("invalid enum value '{s}', expected one of {valid:?}"),
                ));
            }
        }
        (ValueKind::ListString, Value::List(items)) => {
            for (i, item) in items.iter().enumerate() {
                if !matches!(item, Value::String(_)) {
                    return Err((
                        RefusalKind::WrongKind,
                        format!(
                            "list:string element {i} is not a string: got {}",
                            item.type_name()
                        ),
                    ));
                }
            }
        }
        _ => {
            return Err((
                RefusalKind::WrongKind,
                format!(
                    "expected type {}, got {}",
                    def.kind.name(),
                    value.type_name()
                ),
            ));
        }
    }

    if let Some((min, max)) = def.range
        && let Some(v) = value.as_f64()
        && (v < min || v > max)
    {
        return Err((
            RefusalKind::OutOfRange,
            format!("value {v} out of range [{min}, {max}]"),
        ));
    }

    Ok(())
}
