//! What a check of one record or link says beyond yes or no, held once for every module that checks: a whole number
//! widened where the schema declares a number, the properties that name a record, what a refused link should have
//! been, and the link types the schema models for a pair of record types.
//!
//! Drawn from reflow2 0.105.0: `graph.rs` (`widen_ints_for_float_props`, `declared_node_refs`,
//! `declared_edge_node_refs`), `artifact.rs` (`REALIZES_TARGETS`, `realizes_target_hint`), `narrowing.rs`
//! (`named_replacement`, `verifies_target_hint`, `modelled_fits`) and `heal.rs` (`edge_types_declaring_node_refs`).
//! `graph`, `kinds`, `exchange` and `checks` each read them; before build 5 step 7 `graph` and `exchange` each held a
//! copy of the widening and of the reference reader, and `kinds` and `exchange` each a copy of the file hint.

use crate::names;
use std::collections::BTreeMap;

use crate::{EndMatch, Ends, Properties, PropertyDef, Schema, Value, ValueKind};

/// Write a whole number in a property declared as a number as a number, when a number holds it exactly (within
/// 2^53): reflow2's rule, since JSON clients write `confidence: 1`.
pub fn widen_whole_numbers(defs: &BTreeMap<String, PropertyDef>, props: &mut Properties) {
    for (name, value) in props.iter_mut() {
        if let Value::Int(i) = value
            && defs.get(name).is_some_and(|d| d.kind == ValueKind::Float)
            && i.unsigned_abs() <= (1u64 << 53)
        {
            *value = Value::Float(*i as f64);
        }
    }
}

/// The properties a definition declares as naming a record, with the id each names, sorted. An absent or empty value,
/// or one that is not text, names nothing and is not returned.
pub fn declared_refs(
    defs: &BTreeMap<String, PropertyDef>,
    props: &Properties,
) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = defs
        .iter()
        .filter(|(_, d)| d.node_ref)
        .filter_map(|(name, _)| match props.get(name) {
            Some(Value::String(target)) if !target.is_empty() => {
                Some((name.clone(), target.clone()))
            }
            _ => None,
        })
        .collect();
    out.sort();
    out
}

/// The types a file may realize (reflow2's `REALIZES_TARGETS`).
pub const REALIZES_TARGETS: &[&str] = &[
    names::record::CAPABILITY,
    names::record::COMPONENT,
    names::record::INTERFACE,
];

/// For a target a file may not realize, the link that says what was meant; `None` for the three it may (reflow2's
/// `realizes_target_hint`).
pub fn realizes_target_hint(target_type: &str) -> Option<String> {
    if REALIZES_TARGETS.contains(&target_type) {
        return None;
    }
    Some(match target_type {
        names::record::VERIFICATION => {
            "a file that IS a check IMPLEMENTS it (link_artifact draws that for a Verification)".to_string()
        }
        names::record::CHANGE_EVENT => "a file does not realize a change — the change records the files it touched with CHANGED \
                          (change → artifact; add_change_event's `affected`)"
            .to_string(),
        names::record::REQUIREMENT => "a file does not realize a requirement — code REALIZES the Capability that SATISFIES it, \
                          and a test IMPLEMENTS a Verification that VERIFIES it"
            .to_string(),
        other => format!(
            "a file realizes only a Capability, a Component or an Interface; a file that describes a {other} \
             DOCUMENTS it"
        ),
    })
}

/// For a check aimed at a type it may not verify, what it should have been (reflow2's `verifies_target_hint`).
pub(crate) fn verifies_target_hint(schema: &Schema, to_type: &str) -> Option<String> {
    let def = schema.link_type(names::link::VERIFIES)?;
    if def.to.accepts(to_type) {
        return None;
    }
    let mut may: Vec<String> = def.to.names().to_vec();
    if may.iter().any(|t| t == Ends::WILDCARD) {
        may = vec![Ends::WILDCARD.to_string()];
    }
    may.sort();
    may.dedup();
    let may = may.join(", ");
    Some(match to_type {
        names::record::DECISION => "a check on a ruling is GOVERNED_BY the Decision (governed_by) rather than a VERIFIES of it"
            .to_string(),
        names::record::PROJECT => format!(
            "a check on the whole design is evidence for something in it — VERIFIES the Requirement or Capability it \
             actually checks (a check verifies only {may})"
        ),
        other => format!(
            "a check verifies only {may}; a check about a {other} is evidence for one of those — VERIFIES the one it \
             actually checks"
        ),
    })
}

/// What a refused link should have been, for the two link types whose misuse has a named fit (reflow2's
/// `named_replacement`). A proposal, never applied.
pub fn named_replacement(
    schema: &Schema,
    link_type: &str,
    _from_type: &str,
    to_type: &str,
) -> Option<String> {
    match link_type {
        names::link::REALIZES => realizes_target_hint(to_type),
        names::link::VERIFIES => verifies_target_hint(schema, to_type),
        _ => None,
    }
}

impl Schema {
    /// The link types the schema models for `from_type -> to_type`, best first, other than `link_type` (reflow2's
    /// `modelled_fits`): those naming both ends, those declared for the pair, and those naming one end exactly. A
    /// link type that accepts the pair only by being open on both ends tolerates it and is left out. Empty when
    /// either type is not known.
    pub fn modelled_fits(&self, link_type: &str, from_type: &str, to_type: &str) -> Vec<String> {
        let Ok(q) = self.link_types_between(from_type, to_type) else {
            return Vec::new();
        };
        q.matches
            .iter()
            .filter(|m| {
                m.is_exact()
                    || m.declared_for_this_pair
                    || m.from_match == EndMatch::Exact
                    || m.to_match == EndMatch::Exact
            })
            .map(|m| m.spec.link_type.clone())
            .filter(|t| t != link_type)
            .collect()
    }

    /// The link types that declare a property naming a record, sorted (reflow2's `edge_types_declaring_node_refs`).
    pub fn link_types_naming_records(&self) -> Vec<&str> {
        self.link_types
            .iter()
            .filter(|(_, d)| d.properties.values().any(|p| p.node_ref))
            .map(|(t, _)| t.as_str())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::the_schema;

    #[test]
    fn a_whole_number_is_widened_only_where_a_number_is_declared_and_holds_it() {
        let defs: BTreeMap<String, PropertyDef> = the_schema()
            .link_type("DEPENDS_ON")
            .expect("DEPENDS_ON is a link type")
            .properties
            .clone();
        let number = defs
            .iter()
            .find(|(_, d)| d.kind == ValueKind::Float)
            .map(|(n, _)| n.clone())
            .expect("DEPENDS_ON declares a number");
        let mut props = Properties::new();
        props.insert(number.clone(), Value::Int(1));
        props.insert("not_declared".into(), Value::Int(1));
        widen_whole_numbers(&defs, &mut props);
        assert_eq!(props.get(&number), Some(&Value::Float(1.0)));
        assert_eq!(props.get("not_declared"), Some(&Value::Int(1)));
        let mut far = Properties::new();
        far.insert(number.clone(), Value::Int((1i64 << 53) + 1));
        widen_whole_numbers(&defs, &mut far);
        assert_eq!(far.get(&number), Some(&Value::Int((1i64 << 53) + 1)));
    }

    #[test]
    fn the_replacement_is_named_for_a_file_and_a_check_only() {
        let s = the_schema();
        assert!(named_replacement(s, "REALIZES", "Artifact", "Requirement").is_some());
        assert!(named_replacement(s, "REALIZES", "Artifact", "Capability").is_none());
        assert!(
            named_replacement(s, "VERIFIES", "Verification", "Decision")
                .is_some_and(|h| h.contains("GOVERNED_BY"))
        );
        assert!(named_replacement(s, "DEPENDS_ON", "Component", "Component").is_none());
    }

    #[test]
    fn the_fits_leave_out_the_link_asked_about_and_an_unknown_type() {
        let s = the_schema();
        let fits = s.modelled_fits("REALIZES", "Artifact", "Requirement");
        assert!(!fits.contains(&"REALIZES".to_string()));
        assert!(
            s.modelled_fits("REALIZES", "NoSuchType", "Requirement")
                .is_empty()
        );
        assert!(
            s.link_types_naming_records()
                .windows(2)
                .all(|w| w[0] < w[1])
        );
    }
}
