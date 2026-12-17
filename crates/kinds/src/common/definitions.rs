//! The definitions `views` and `search` are handed, as data, when a design is put together (detailed design 6,
//! section 2; choices V1 and T6), and the table of which stored values settle intent, handed to `exchange` for
//! each import (added 2026-12-08). Every one is written here, on the owner's word of 2026-12-07: the withdrawn set,
//! the design network and what a search hit carries; and, since 2026-12-17, the table of chains by which a record
//! touches an increment, which `views` keeps the ids of for each open increment and `checks` reads a write by. The units that keep the same lists for their own work (the
//! decision unit, and "typed links and their review" for a change's spread and the review relations) read them
//! from here.
//!
//! Drawn from reflow2 0.105.0: `crates/reflow2-core/src/detect.rs` (`is_discontinued`, `discontinued_ids`: a
//! record is discontinued when an ACCEPTED Decision OBSOLETES it); `structure.rs` (`NON_DESIGN_TYPES`,
//! `is_review_record`) and `nodes.rs` (`structural_rule`, which `is_traceability_edge` reads): the design network
//! is the records of every type but the ones left out, joined by the links a change's spread walks, with the review
//! records an acknowledgement writes left out; `relate.rs` (`REVIEW_RELATIONS`) and `search.rs`
//! (`LINKED_PER_HIT`): a hit's linked records.

use schema::names;
use views::{Chains, NetworkDefinition, Withdrawn};

use crate::common::owners_word::{SETTLING, Settling};

/// The definitions handed to `views` when a design is put together (choice V1).
pub fn view_definitions() -> views::Definitions {
    views::Definitions {
        withdrawn: withdrawn_definition(),
        network: network_definition(),
        chains: chains_definition(),
    }
}

/// The table of which stored values settle intent, which `tools` hands `exchange` for each import (owner's word of
/// 2026-12-08: one copy, `common/owners_word.rs`'s, so an import's `proposals_only` and its count of records arriving
/// settled without a signature read the table `kinds`' own rule reads).
pub fn settle_definitions() -> &'static [Settling] {
    SETTLING
}

/// The definitions handed to `search` when a design is put together (detailed design 5, section 3, "Attaching,
/// once"; choice T6).
pub fn search_definitions() -> search::Definitions {
    search::Definitions {
        linked_types: REVIEW_RELATIONS
            .iter()
            .chain(&[names::link::DECOMPOSES])
            .map(|t| (*t).to_string())
            .collect(),
        linked_at_most: LINKED_PER_HIT,
        record_types: schema::the_schema()
            .record_types()
            .map(str::to_string)
            .collect(),
    }
}

/// What withdraws a record: an accepted decision's OBSOLETES link.
pub(crate) fn withdrawn_definition() -> Withdrawn {
    Withdrawn {
        by_type: names::record::DECISION.into(),
        property: "status".into(),
        value: "accepted".into(),
        link_type: names::link::OBSOLETES.into(),
    }
}

/// The chains of links by which a record touches an increment, beside being the increment's own record. Each row is
/// one chain: its steps in order from the record to the increment, each step the link types that may be crossed at
/// it. The record is, as a rule: a scheduled item; a capability that satisfies a scheduled requirement; a file or a
/// check of a scheduled item; a file or a check of a capability that satisfies a scheduled requirement.
///
/// It is the one place the chains are written (moved here from `checks` on 2026-12-17). `checks` crosses each row
/// forward, by the links out of an id, for what a write touched; `views` crosses each row back, by the links into
/// one, for the ids that touch an open increment, which it keeps ([`chains_definition`]).
pub const TOUCHING_CHAINS: [&[&[&str]]; 4] = [
    &[&[names::link::SCHEDULED_FOR]],
    &[&[names::link::SATISFIES], &[names::link::SCHEDULED_FOR]],
    &[
        &[names::link::REALIZES, names::link::VERIFIES],
        &[names::link::SCHEDULED_FOR],
    ],
    &[
        &[names::link::REALIZES, names::link::VERIFIES],
        &[names::link::SATISFIES],
        &[names::link::SCHEDULED_FOR],
    ],
];

/// The status an open increment reads. Said once: `checks` asks the index for the increments that read it, and
/// `views` holds the ids that touch an increment while its record reads it.
pub const OPEN_STATUS: &str = "planned";

/// The name of the rule [`TOUCHING_CHAINS`] is, as a result kept by it says it.
const TOUCHING_RULE: &str = "the ids that touch an open increment";

/// The version of that rule, which a result kept by it says beside the name. Raise it with any change that changes
/// what the result holds for some design: a row of [`TOUCHING_CHAINS`] added, taken out or changed, or a change to
/// how `views` reads the table. A test of `checks` writes the result for one design beside this number, and fails
/// when the result changes (`crates/checks/src/reports/increment.rs`,
/// `the_kept_ids_of_one_plan_are_held_beside_the_rules_name_and_version`).
const TOUCHING_VERSION: u32 = 1;

/// The table of chains as `views` is handed it: the rows of [`TOUCHING_CHAINS`], followed to the DesignEpoch
/// records, with a result held for an increment while its `status` reads [`OPEN_STATUS`].
pub fn chains_definition() -> Chains {
    Chains {
        rule: TOUCHING_RULE,
        version: TOUCHING_VERSION,
        end_type: names::record::DESIGN_EPOCH.into(),
        property: "status".into(),
        value: OPEN_STATUS.into(),
        rows: TOUCHING_CHAINS
            .iter()
            .map(|row| {
                row.iter()
                    .map(|step| step.iter().map(|link_type| link_type.to_string()).collect())
                    .collect()
            })
            .collect(),
    }
}

/// The review relations: a hit's linked records are read along these and DECOMPOSES (reflow2's
/// `REVIEW_RELATIONS`, in its order).
pub const REVIEW_RELATIONS: [&str; 13] = [
    names::link::CONTRADICTS,
    names::link::EVOLVES_INTO,
    names::link::DEPENDS_ON,
    names::link::CAUSES,
    names::link::TRIGGERS,
    names::link::BLOCKS,
    names::link::DUPLICATES,
    names::link::ANTICIPATES,
    names::link::OBSOLETES,
    names::link::RISKS,
    names::link::MITIGATES,
    names::link::MASKS,
    names::link::VIOLATES,
];

/// How many linked records a search hit carries at most (reflow2's `LINKED_PER_HIT`).
pub(crate) const LINKED_PER_HIT: usize = 8;

/// The link types that couple two records in the design network: the ones reflow2's `structural_rule` table names,
/// in its order. The same list a change's spread walks. CONTAINS is not one: it would make the project a hub that
/// joins every record to every other in two steps.
pub const COUPLING_LINKS: [&str; 21] = [
    names::link::SATISFIES,
    names::link::DECOMPOSES,
    names::link::CONSTRAINS,
    names::link::ALLOCATED_TO,
    names::link::REALIZES,
    names::link::VERIFIES,
    names::link::GOVERNED_BY,
    names::link::PROVIDES,
    names::link::CONSUMES,
    names::link::DEPENDS_ON,
    names::link::PART_OF_FLOW,
    names::link::DEPLOYED_TO,
    names::link::REQUIRES_RESOURCE,
    names::link::INCLUDES,
    names::link::SCHEDULED_FOR,
    names::link::CALIBRATED_AGAINST,
    names::link::GATED_ON,
    names::link::PREMISE_OF,
    names::link::CONCLUDES,
    names::link::PUTS_TOGETHER,
    names::link::CLOSES,
];

/// The record types left out of the design network: bookkeeping, history and observation, which say how the design
/// came to be rather than how it is put together (reflow2's `NON_DESIGN_TYPES`).
pub const LEFT_OUT: [&str; 9] = [
    names::record::PROJECT,
    names::record::DESIGN_EPOCH,
    names::record::TEMPORAL_FACT,
    names::record::SNAPSHOT,
    names::record::CHANGE_EVENT,
    names::record::DIMENSION_ASSESSMENT,
    names::record::DIMENSION_OBSERVATION,
    names::record::FRAGMENT,
    names::record::DRIFT_EVENT,
];

/// The id prefix of a review record, the decision an acknowledgement writes, left out whatever its type: it is a
/// judgement about the design, not a part of it (reflow2's `is_review_record`).
pub(crate) const REVIEW_PREFIX: &str = "decision:ack:";

/// The design network's definition, handed to `views`. `views` may use only `graph`, which lists no types, so the
/// member types are named in full: every record type of the schema but the ones left out (detailed design 4,
/// section 3, as the owner settled it on 2026-12-07).
pub fn network_definition() -> NetworkDefinition {
    NetworkDefinition {
        member_types: schema::the_schema()
            .record_types()
            .filter(|t| !LEFT_OUT.contains(t))
            .map(str::to_string)
            .collect(),
        coupling_types: COUPLING_LINKS.iter().map(|t| t.to_string()).collect(),
        review_prefix: REVIEW_PREFIX.to_string(),
    }
}

/// The record types of the network of a design's parts, sorted: what runs or holds things (reflow2's
/// `OPERATIONAL_TYPES`) and the files that make them. Intent is left out, so it neither joins parts nor is counted as
/// one: a part's loss is measured by what it cuts among parts (reflow2's `is_operational_member`).
pub(crate) const PART_TYPES: [&str; 5] = [
    names::record::ARTIFACT,
    names::record::COMPONENT,
    names::record::ENVIRONMENT,
    names::record::INTERFACE,
    names::record::RESOURCE,
];

/// The types among the parts that can fail and so be a single point of failure: every part type but Artifact, whose
/// failure is its part's (reflow2's `OPERATIONAL_TYPES`).
pub const OPERATING_TYPES: [&str; 4] = [
    names::record::COMPONENT,
    names::record::ENVIRONMENT,
    names::record::INTERFACE,
    names::record::RESOURCE,
];

/// The definition of the network of a design's parts: the part types, linked by the design network's links, review
/// records left out. Worked out by `checks` on each run and not kept (the owner's choice of 2026-12-13).
pub fn part_network_definition() -> NetworkDefinition {
    NetworkDefinition {
        member_types: PART_TYPES.iter().map(|t| t.to_string()).collect(),
        coupling_types: COUPLING_LINKS.iter().map(|t| t.to_string()).collect(),
        review_prefix: REVIEW_PREFIX.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use graph::{Design, Expect, WriterFacts, props};
    use views::Views;

    use super::*;

    #[test]
    fn every_type_the_network_definition_names_is_one_the_schema_knows() {
        let schema = schema::the_schema();
        for t in COUPLING_LINKS {
            assert!(schema.link_type(t).is_some(), "{t} is a link type");
        }
        for t in LEFT_OUT {
            assert!(schema.record_type(t).is_some(), "{t} is a record type");
        }
        assert!(!COUPLING_LINKS.contains(&"CONTAINS"));
        let def = network_definition();
        assert_eq!(
            def.member_types.len(),
            schema.record_types().len() - LEFT_OUT.len()
        );
        assert!(
            def.member_types
                .iter()
                .all(|t| !LEFT_OUT.contains(&t.as_str()))
        );
    }

    /// The table of chains is handed to `views` row for row, and everything it names is in the schema: each link
    /// type, the record type the chains are followed to, and its property with the value that says open.
    #[test]
    fn the_chains_definition_is_the_table_and_names_only_what_the_schema_knows() {
        let schema = schema::the_schema();
        let def = chains_definition();
        assert_eq!(def, view_definitions().chains);
        assert_eq!(def.rows.len(), TOUCHING_CHAINS.len());
        for (row, written) in def.rows.iter().zip(TOUCHING_CHAINS) {
            assert_eq!(row.len(), written.len());
            for (step, written) in row.iter().zip(written) {
                assert_eq!(step, written);
                for link_type in step {
                    assert!(
                        schema.link_type(link_type).is_some(),
                        "{link_type} is a link type"
                    );
                }
            }
        }
        let epoch = schema
            .record_type(&def.end_type)
            .expect("the chains are followed to a record type");
        let status = epoch
            .properties
            .get(&def.property)
            .expect("the record type holds the property");
        assert!(
            status
                .values
                .as_ref()
                .is_some_and(|allowed| allowed.contains(&def.value)),
            "{} is a value of {}",
            def.value,
            def.property
        );
        assert_eq!(
            (def.rule, def.version),
            ("the ids that touch an open increment", 1)
        );
    }

    #[test]
    fn views_builds_the_design_network_from_the_definitions_kinds_hands_it() {
        let design = Design::in_memory(schema::the_schema(), "0123456789abcdef", "test").unwrap();
        let views = Views::register(&design, view_definitions()).unwrap();
        let mut b = design
            .batch(Duration::from_secs(1), WriterFacts::nobody("a test"))
            .unwrap();
        b.put_record(
            "Requirement",
            "req:a",
            props! {"name" => "A", "statement" => "A holds."},
            Expect::New,
        )
        .unwrap();
        b.put_record(
            "Capability",
            "cap:a",
            props! {"name" => "Do A", "description" => "Does A."},
            Expect::New,
        )
        .unwrap();
        b.put_record("Project", "prj:p", props! {"name" => "P"}, Expect::New)
            .unwrap();
        b.put_link(
            "SATISFIES",
            "Capability",
            "cap:a",
            "Requirement",
            "req:a",
            props! {},
        )
        .unwrap();
        b.put_link(
            "CONTAINS",
            "Project",
            "prj:p",
            "Requirement",
            "req:a",
            props! {},
        )
        .unwrap();
        b.commit().unwrap();
        let network = views.network(&design.view()).unwrap();
        assert_eq!(network.ids(), ["cap:a", "req:a"]);
        assert_eq!(network.links().collect::<Vec<_>>(), [(0, 1)]);
    }

    #[test]
    fn every_link_type_and_record_type_handed_to_search_is_one_the_schema_declares() {
        let definitions = search_definitions();
        let schema = schema::the_schema();
        for link_type in &definitions.linked_types {
            assert!(
                schema.link_type(link_type).is_some(),
                "{link_type} is not a link type"
            );
        }
        assert_eq!(definitions.linked_types.len(), 14);
        assert_eq!(definitions.linked_at_most, 8);
        assert_eq!(definitions.record_types.len(), schema.record_types().len());
    }

    #[test]
    fn the_withdrawn_set_is_an_accepted_decisions_obsoletes_link() {
        let w = withdrawn_definition();
        assert!(schema::the_schema().record_type(&w.by_type).is_some());
        assert!(schema::the_schema().link_type(&w.link_type).is_some());
        assert_eq!(
            (w.property.as_str(), w.value.as_str()),
            ("status", "accepted")
        );
    }
}
