// From reflow2 0.105.0 crates/reflow2-core/src/foundation/core/schema.rs (the words of its refusals), src/graph.rs (a link to itself; a required property taken off).
//! What a refusal says: reflow2 0.105.0's words, so a refused tool call reads the same. The shared `schema` gives what is
//! wrong as data and puts these in.

use shared_schema::{Refusal, RefusalKind, TypeKind, ValueKind, plain_words};

/// The whole message a refused write gives, as reflow2 gives it.
pub(crate) fn reflow2s(refusal: &Refusal) -> String {
    let t = &refusal.type_name;
    let property = refusal.property.as_deref();
    let reason = match &*refusal.kind {
        RefusalKind::UnknownType => {
            return match refusal.on {
                TypeKind::Record => format!("Unknown node type: {t}"),
                TypeKind::Link => format!("Unknown edge type: {t}"),
            };
        }
        RefusalKind::EndNotAllowed { from, to, .. } => {
            return format!("Invalid edge: {t} cannot connect {from} to {to}");
        }
        RefusalKind::LinksToItself { id } => format!(
            "'{id}' cannot be joined to itself by {t}: {t} is a relation between two different nodes (the schema \
             declares it irreflexive), so an edge from a node to itself means nothing. Nothing was written. Name the \
             other node it relates to; if you meant to update this node, its own tool does that without drawing an \
             edge."
        ),
        RefusalKind::MissingRequired => "required property is missing".to_string(),
        RefusalKind::Empty => "required property cannot be null".to_string(),
        RefusalKind::TakenOff => format!(
            "`{}` is REQUIRED on {t} and cannot be unset: a null here would leave a node the schema cannot read. Omit \
             the field to keep the stored value, or pass a value.",
            property.unwrap_or_default()
        ),
        RefusalKind::WrongKind { expected, got } => {
            format!("expected type {}, got {got}", kind_name(*expected))
        }
        RefusalKind::WrongKindInList { at, got } => {
            format!("list:string element {at} is not a string: got {got}")
        }
        RefusalKind::NotAllowed { got, allowed } => {
            format!("invalid enum value '{got}', expected one of {allowed:?}")
        }
        RefusalKind::OutOfRange { got, min, max } => {
            format!("value {got} out of range [{min}, {max}]")
        }
        // What no file of a design's asks for (a retired name, a direction), and a kind added to the shared module
        // later: its own words.
        _ => return plain_words(refusal),
    };
    // A link to itself is about both ends; reflow2 names them as if they were a property.
    let p = property.unwrap_or("endpoints");
    match refusal.on {
        TypeKind::Record => format!("Validation error on {t}.{p}: {reason}"),
        TypeKind::Link => format!("Validation error on edge {t}.{p}: {reason}"),
    }
}

/// A kind of value as reflow2's refusals word it (`String`, `ListString`).
pub(crate) fn kind_name(kind: ValueKind) -> &'static str {
    match kind {
        ValueKind::String => "String",
        ValueKind::Int => "Int",
        ValueKind::Float => "Float",
        ValueKind::Bool => "Bool",
        ValueKind::Datetime => "Datetime",
        ValueKind::Enum => "Enum",
        ValueKind::ListString => "ListString",
    }
}
