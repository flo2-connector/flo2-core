//! The owner's word (detailed design 6, section 2, `common/owners_word.rs`): the table of which stored values
//! settle intent. Build 4 of 8 starts it with the table, which `kinds`' rule on intent settled with nobody
//! established reads, and which `tools` hands to `exchange` for each import, so the two never disagree (owner's
//! word of 2026-12-08: one copy, here). The approver checks and the signature come with the units that use them.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/intent.rs` (`SettleWhen`, `SETTLING`, `settling_property`,
//! `settles_intent`).

use graph::{Properties, Value};

/// When a stored value settles intent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettleWhen {
    /// Any stated value but these, the values a record lands at.
    NotIn(&'static [&'static str]),
    /// One of these.
    In(&'static [&'static str]),
    /// Any stated value: either value of a rule's `enforced` is the owner's choice about consequence.
    Present,
}

impl SettleWhen {
    /// Whether this stored value settles. Absent and null are the same.
    pub fn settles(&self, value: Option<&Value>) -> bool {
        let value = value.filter(|v| !v.is_null());
        match self {
            SettleWhen::Present => value.is_some(),
            SettleWhen::NotIn(landing) => value.is_some_and(|v| match v.as_str() {
                Some(s) => !landing.contains(&s),
                None => true,
            }),
            SettleWhen::In(set) => value
                .and_then(Value::as_str)
                .is_some_and(|s| set.contains(&s)),
        }
    }
}

/// The one property of a record type whose value settles intent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settling {
    pub record_type: &'static str,
    pub property: &'static str,
    pub when: SettleWhen,
}

/// The table, reflow2's. A decision deferred or contested is settled as one accepted is; superseded and rejected
/// retire rather than decide. An increment closed without arriving is closed on the owner's word; arriving and
/// planning settle nothing.
pub const SETTLING: &[Settling] = &[
    Settling {
        record_type: "Requirement",
        property: "status",
        when: SettleWhen::NotIn(&["proposed"]),
    },
    Settling {
        record_type: "Decision",
        property: "status",
        when: SettleWhen::In(&["accepted", "deferred", "contested"]),
    },
    Settling {
        record_type: "DesignRule",
        property: "enforced",
        when: SettleWhen::Present,
    },
    Settling {
        record_type: "DesignEpoch",
        property: "status",
        when: SettleWhen::In(&["deferred", "dropped", "superseded"]),
    },
];

/// The settling property of `record_type`, if records of that type state intent.
pub fn settling_property(record_type: &str) -> Option<&'static Settling> {
    SETTLING.iter().find(|s| s.record_type == record_type)
}

/// Whether a record of this type holding these properties states settled intent.
pub fn settles_intent(record_type: &str, properties: &Properties) -> bool {
    settling_property(record_type).is_some_and(|s| s.when.settles(properties.get(s.property)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(property: &str, value: Value) -> Properties {
        let mut p = Properties::new();
        p.insert(property.to_string(), value);
        p
    }

    #[test]
    fn each_row_settles_as_reflow2s_does() {
        assert!(!settles_intent(
            "Requirement",
            &with("status", "proposed".into())
        ));
        assert!(settles_intent(
            "Requirement",
            &with("status", "approved".into())
        ));
        assert!(!settles_intent("Requirement", &Properties::new()));
        assert!(settles_intent(
            "Decision",
            &with("status", "contested".into())
        ));
        assert!(!settles_intent(
            "Decision",
            &with("status", "rejected".into())
        ));
        assert!(settles_intent(
            "DesignRule",
            &with("enforced", Value::Bool(false))
        ));
        assert!(!settles_intent(
            "DesignRule",
            &with("enforced", Value::Null)
        ));
        assert!(settles_intent(
            "DesignEpoch",
            &with("status", "dropped".into())
        ));
        assert!(!settles_intent(
            "DesignEpoch",
            &with("status", "arrived".into())
        ));
        assert!(!settles_intent(
            "Capability",
            &with("status", "realized".into())
        ));
    }

    #[test]
    fn every_record_type_of_the_table_is_one_the_schema_declares_with_its_property() {
        let schema = schema::the_schema();
        for s in SETTLING {
            let def = schema
                .record_type(s.record_type)
                .unwrap_or_else(|| panic!("{} is not declared", s.record_type));
            assert!(
                def.properties.contains_key(s.property),
                "{}.{} is not declared",
                s.record_type,
                s.property
            );
        }
    }
}
