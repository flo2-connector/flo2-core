//! The type of the record an id names, when a call leaves it out (detailed design 6, section 2, `common/resolve.rs`;
//! owner's word of 2026-12-08). `graph` never works out the type of an end a caller names, so a tool that takes a
//! type as optional works it out here first. One copy, for `kinds`' link tools and `tools`' handlers.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/service.rs` (`resolve_node_type`, `resolve_node_type_or`),
//! with its words. A given type is used as it is; one type holding the id is the answer; none, or several, is
//! refused, naming the argument that says which.
//!
//! Beside it, reflow2's typed-id convention (reflow2-core `nodes.rs`, `ID_PREFIXES` and `type_named_by_prefix`): the
//! prefix before an id's first `:` and the record type it names. A convention, not a rule: an id may be written
//! under any type. `delete_node` reads it, taking the prefix as the type the caller means when none is passed.

use graph::{ById, GraphError, Reader};
use schema::names;

/// The prefix before an id's first `:`, and the record type it names by convention (reflow2's `ID_PREFIXES`).
pub(crate) const ID_PREFIXES: &[(&str, &str)] = &[
    ("proj", names::record::PROJECT),
    ("req", names::record::REQUIREMENT),
    ("con", names::record::CONSTRAINT),
    ("rule", names::record::DESIGN_RULE),
    ("question", names::record::QUESTION),
    ("who", names::record::CONTRIBUTOR),
    ("cap", names::record::CAPABILITY),
    ("flow", names::record::FLOW),
    ("actor", names::record::ACTOR),
    ("cmp", names::record::COMPONENT),
    ("sub", names::record::COMPONENT),
    ("sys", names::record::COMPONENT),
    ("ifc", names::record::INTERFACE),
    ("dec", names::record::DECISION),
    ("art", names::record::ARTIFACT),
    ("frag", names::record::FRAGMENT),
    ("ver", names::record::VERIFICATION),
    ("drift", names::record::DRIFT_EVENT),
    ("rel", names::record::RELEASE),
    ("env", names::record::ENVIRONMENT),
    ("envrule", names::record::ENVIRONMENT_RULE),
    ("res", names::record::RESOURCE),
    ("xref", names::record::RESOURCE),
    ("epoch", names::record::DESIGN_EPOCH),
    ("fact", names::record::TEMPORAL_FACT),
    ("snap", names::record::SNAPSHOT),
    ("chg", names::record::CHANGE_EVENT),
    ("rdy", names::record::READINESS_ASSESSMENT),
    ("inf", names::record::INFERENCE),
];

/// The type an id's prefix names by [`ID_PREFIXES`], with the prefix read: `(prefix, None)` when the prefix names
/// no type, and `None` when the id has no `:` at all (reflow2's `type_named_by_prefix`).
pub fn type_named_by_prefix(id: &str) -> Option<(&str, Option<&'static str>)> {
    let (prefix, _) = id.split_once(':')?;
    let named = ID_PREFIXES
        .iter()
        .find(|(p, _)| *p == prefix)
        .map(|(_, t)| *t);
    Some((prefix, named))
}

/// Why no type came back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unresolved {
    /// The call is refused in reflow2's words (shown as "bad arguments").
    Refusal(String),
    /// Something below failed.
    Failure(String),
}

/// `given` when the caller named a type; else the type of the one record holding `id`. No record, or records of
/// several types, is refused, naming `field`.
pub fn resolve<R: Reader + ?Sized>(
    reader: &R,
    given: Option<&str>,
    id: &str,
    field: &str,
) -> Result<String, Unresolved> {
    if let Some(t) = given {
        return Ok(t.to_string());
    }
    match reader.record_by_id(id) {
        Ok(ById::Absent) => Err(Unresolved::Refusal(format!(
            "no node with id {id:?} exists under any type, so `{field}` cannot be resolved \
             from it. Check the id; if you meant to CREATE this node, use its constructor."
        ))),
        found => one_of(found, id, field),
    }
}

/// [`resolve`] for a typed link helper that names a usual type for this end: `default` when no record holds `id`,
/// so the missing record is refused by the link's own check, in its words (reflow2's `resolve_node_type_or`).
pub(crate) fn resolve_or<R: Reader + ?Sized>(
    reader: &R,
    given: Option<&str>,
    id: &str,
    field: &str,
    default: &str,
) -> Result<String, Unresolved> {
    if let Some(t) = given {
        return Ok(t.to_string());
    }
    match reader.record_by_id(id) {
        Ok(ById::Absent) => Ok(default.to_string()),
        found => one_of(found, id, field),
    }
}

/// The type reflow2's id-to-type index gave an id, where a write reads the other end of a link it keeps (a
/// snapshot's links, a replaced record's links): the one type holding it, the first by name when several do, and
/// `None` when none does (reflow2's `node_type_index`, read by key: detailed design 6, section 6).
pub fn first_type_holding<R: Reader + ?Sized>(
    reader: &R,
    id: &str,
) -> Result<Option<String>, GraphError> {
    Ok(match reader.record_by_id(id)? {
        ById::Absent => None,
        ById::One(record) => Some(record.record_type),
        ById::Several(types) => types.into_iter().next(),
    })
}

fn one_of(found: Result<ById, GraphError>, id: &str, field: &str) -> Result<String, Unresolved> {
    match found {
        Ok(ById::One(record)) => Ok(record.record_type),
        Ok(ById::Several(types)) => Err(Unresolved::Refusal(format!(
            "id {id:?} is held by MORE THAN ONE node type ({}). Refusing to guess — pass \
             `{field}` to say which you mean. (Ids are meant to be unique across types by \
             the typed-prefix convention; this one is not.)",
            types.join(", ")
        ))),
        Ok(ById::Absent) => Err(Unresolved::Refusal(format!(
            "no node with id {id:?} exists under any type, so `{field}` cannot be resolved \
             from it. Check the id; if you meant to CREATE this node, use its constructor."
        ))),
        Err(e) => Err(Unresolved::Failure(e.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use graph::Writer as _;
    use graph::stand_in::StandInDesign;
    use graph::{Expect, WriterFacts, props};
    use std::time::Duration;

    fn design() -> StandInDesign {
        let design = crate::testing::empty();
        let mut b = design
            .batch(Duration::from_secs(1), WriterFacts::nobody("a test"))
            .unwrap();
        b.put_record(
            "Requirement",
            "req:a",
            props! {"name" => "A", "statement" => "A"},
            Expect::New,
        )
        .unwrap();
        b.put_record(
            "Requirement",
            "x:both",
            props! {"name" => "B", "statement" => "B"},
            Expect::New,
        )
        .unwrap();
        b.put_record(
            "Capability",
            "x:both",
            props! {"name" => "B", "description" => "B"},
            Expect::New,
        )
        .unwrap();
        b.commit().unwrap();
        design
    }

    #[test]
    fn a_given_type_is_used_and_one_holder_is_the_answer() {
        let design = design();
        let view = design.view();
        let view = &*view;
        assert_eq!(
            resolve(view, Some("Decision"), "req:a", "from_type"),
            Ok("Decision".into())
        );
        assert_eq!(
            resolve(view, None, "req:a", "from_type"),
            Ok("Requirement".into())
        );
    }

    #[test]
    fn no_holder_and_several_holders_are_refused_naming_the_argument() {
        let design = design();
        let view = design.view();
        let view = &*view;
        let Err(Unresolved::Refusal(none)) = resolve(view, None, "req:none", "to_type") else {
            panic!("an id no record holds is refused");
        };
        assert!(none.contains("`to_type` cannot be resolved"), "{none}");
        let Err(Unresolved::Refusal(several)) = resolve(view, None, "x:both", "from_type") else {
            panic!("an id records of two types hold is refused");
        };
        assert!(
            several.contains("(Capability, Requirement)") && several.contains("pass `from_type`"),
            "{several}"
        );
    }

    #[test]
    fn a_typed_helper_takes_its_usual_type_when_no_record_holds_the_id() {
        let design = design();
        let view = design.view();
        let view = &*view;
        assert_eq!(
            resolve_or(view, None, "req:none", "to_type", "Requirement"),
            Ok("Requirement".into())
        );
        assert!(matches!(
            resolve_or(view, None, "x:both", "to_type", "Requirement"),
            Err(Unresolved::Refusal(_))
        ));
    }

    #[test]
    fn a_prefix_names_a_type_by_convention_and_every_type_it_names_is_the_schemas() {
        assert_eq!(
            type_named_by_prefix("req:a:b"),
            Some(("req", Some("Requirement")))
        );
        assert_eq!(
            type_named_by_prefix("sys:x"),
            Some(("sys", Some("Component")))
        );
        assert_eq!(type_named_by_prefix("zz:q"), Some(("zz", None)));
        assert_eq!(type_named_by_prefix("plain"), None);
        for (prefix, record_type) in ID_PREFIXES {
            assert!(
                schema::the_schema().record_type(record_type).is_some(),
                "{prefix}: {record_type}"
            );
        }
    }
}
