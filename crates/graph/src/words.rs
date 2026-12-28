// From reflow2 0.105.0 crates/reflow2-core/src/graph.rs (`dangling_node_ref_error` and its other refusals), src/stamps.rs
// (a stamp named by a caller) and src/twins.rs (`twin_edge_refusal`), in their words.
//! What `graph` refuses, in reflow2 0.105.0's words, so a refused tool call reads the same. The shared `graph` gives what is
//! wrong as data and puts these in. What reflow2 has no words for (a version not known, the two later times) is said
//! here in flo2-core's own.

use crate::{Reason, STAMP_ANSWERED, STAMP_WORDS, plain_words};

/// The whole message for one refusal.
pub(crate) fn reflow2s(reason: &Reason) -> String {
    match reason {
        Reason::RecordTypeNotKnown(name) => format!("Unknown node type: {name}"),
        Reason::LinkTypeNotKnown(name) => format!("Unknown edge type: {name}"),
        // The two names reflow2 does not know are refused in words of their own: reflow2's speak of a time written when
        // a node is created or its content changes, which is neither of them.
        Reason::TimeNamed {
            type_name,
            property,
        } if [STAMP_WORDS, STAMP_ANSWERED].contains(&property.as_str()) => format!(
            "Validation error on {type_name}.{property}: REFUSED: `{property}` is a time flo2-core keeps itself, from \
             its own clock, beside the two stamps reflow2 records, and a write cannot set or move it. Leave it out; \
             date what you observed in the node's own fields (reported_at, valid_from, acted_at) instead."
        ),
        Reason::TimeNamed {
            type_name,
            property,
        } => format!(
            "Validation error on {type_name}.{property}: REFUSED: `{property}` is a stamp flo2-core records from its \
             own clock when a node is created or its content changes, and a write cannot set or move it. Leave it \
             out; date what you observed in the node's own fields (reported_at, valid_from, acted_at) instead."
        ),
        Reason::NamesNoRecord {
            type_name,
            property,
            id,
        } => format!(
            "Validation error on {type_name}.{property}: '{id}' names no node in this design. This property is \
             declared a node reference, so a value that resolves to nothing would be a record about something the \
             design does not have — the same refusal an edge to a missing node already gets. Check the id, or \
             create the node first."
        ),
        Reason::PairedLink {
            link_type,
            from,
            to,
            record_type,
            owner,
            property,
            far,
            deleting: true,
            ..
        } => format!(
            "{link_type} {from} -> {to} is the copy of {record_type}.{property} on '{owner}', which still names \
             '{far}'. The property is the authority and the edge follows it: change {property} to move the relation."
        ),
        Reason::PairedLink {
            link_type,
            from,
            to,
            record_type,
            owner,
            property,
            far,
            names,
            otherwise,
            ..
        } => {
            let named = match names {
                Some(id) => format!("'{id}'"),
                None => "nothing".to_string(),
            };
            let mut said = format!(
                "{link_type} {from} -> {to} would disagree with {record_type}.{property} on '{owner}', which names \
                 {named}. {link_type} here is the COPY of that property, so the store draws it: set {property} and \
                 the edge follows."
            );
            if let Some(other) = otherwise {
                said.push_str(&format!(
                    " To say this {record_type} ALSO concerns '{far}', draw {other} from '{owner}' to '{far}' — that \
                     is the edge for it \
                     (dec:has-temporal-fact-means-only-the-subject-and-also-concerns-is-about-entity)."
                ));
            }
            said
        }
        Reason::AlreadyExists { record_type, id } => {
            format!("Node already exists: {record_type} {id}")
        }
        Reason::DoesNotExist {
            record_type: Some(record_type),
            id,
        } => format!("Node not found: {record_type} {id}"),
        Reason::DoesNotExist {
            record_type: None,
            id,
        } => format!("Node not found: {id}"),
        Reason::BadId { id } => {
            format!("Invalid node_id: {id:?} holds a zero byte, which no id may hold")
        }
        Reason::Busy { waited } => format!(
            "another write held the design for {} ms; nothing was written",
            waited.as_millis()
        ),
        Reason::VersionNotKnown { found, known } => version_not_known(*found, known),
        Reason::NoIdentity => {
            "the store holds no design's identity, and none was given to write in its first commit"
                .to_string()
        }
        Reason::IdentityMismatch { stored, given } => {
            format!("the store holds the design {stored}, not {given}")
        }
        Reason::NotIndexed {
            record_type,
            property,
            by_value,
        } => {
            let why = match by_value {
                false => "the schema does not declare it indexed",
                true => "only text, whole-number and true-or-false values are indexed",
            };
            format!("{record_type}.{property} cannot be looked up by value: {why}")
        }
        Reason::RegisteredTooLate { what } => {
            format!(
                "{what} was registered after the design was put together; the set is fixed by then"
            )
        }
        Reason::RuleScopeWrong {
            rule,
            point,
            type_name,
        } => format!("the rule `{rule}` runs {point}, and cannot be registered for {type_name}"),
        Reason::WrongBatch { ask } => format!("{ask} is asked of an import batch only"),
        // What a design's settings never meet (a version for each file, a time not kept), and a reason added to the
        // shared module later: its own words.
        _ => plain_words(reason),
    }
}

/// A design under a version this program does not know: what it is written under, what the program knows, and what to do.
fn version_not_known(found: u32, known: &[u32]) -> String {
    let knows = match known {
        [one] => format!("schema version {one}"),
        many => {
            let many: Vec<String> = many.iter().map(u32::to_string).collect();
            format!("schema versions {}", many.join(", "))
        }
    };
    let what_to_do = if known.iter().all(|k| found > *k) {
        format!("Open it with a newer flo2-core, one that knows schema version {found}.")
    } else {
        format!(
            "Open it with the program that wrote it, or with a flo2-core that knows schema version {found}."
        )
    };
    format!(
        "this design is written under schema version {found}, and this program knows {knows}. Read under a version it \
         was not written under, it could show less than is there, so it was not opened, and nothing in it was \
         changed. {what_to_do}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_that_knows_several_versions_names_them_all() {
        let said = version_not_known(2, &[1, 3]);
        assert!(
            said.contains("this program knows schema versions 1, 3. ")
                && said.ends_with("or with a flo2-core that knows schema version 2."),
            "{said}"
        );
    }
}
