//! Which tool writes which record type, and which draws which link type (detailed design 11; where
//! reflow2's code goes: `writers.rs` is kept in `tools`).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/writers.rs` and its map `writers.json`
//! (`writes_node_type`, `draws_edge_type`), cut to the 76 tools flo2-core keeps. reflow2's map names
//! only tools it serves, and holds that by a test; here a tool is named only while it is served, so a
//! reply never points to a tool that is not there. Every kept writer is named, since all 76 are served.

/// Which kept tool writes which record type, from reflow2 0.105.0's `writers.json` (`writes_node_type`).
use schema::names;

const WRITES: &[(&str, &[&str])] = &[
    ("acknowledge_gaps", &[names::record::QUESTION]),
    ("add_artifact", &[names::record::ARTIFACT]),
    ("add_capability", &[names::record::CAPABILITY]),
    ("add_change_event", &[names::record::CHANGE_EVENT]),
    ("add_component", &[names::record::COMPONENT]),
    ("add_constraint", &[names::record::CONSTRAINT]),
    ("add_decision", &[names::record::DECISION]),
    ("add_epoch", &[names::record::DESIGN_EPOCH]),
    ("add_inference", &[names::record::INFERENCE]),
    ("add_interface", &[names::record::INTERFACE]),
    ("add_release", &[names::record::RELEASE]),
    ("add_requirement", &[names::record::REQUIREMENT]),
    ("add_verification", &[names::record::VERIFICATION]),
    ("answer_question", &[names::record::QUESTION]),
    ("ask_question", &[names::record::QUESTION]),
    (
        "close_increment",
        &[names::record::CHANGE_EVENT, names::record::DESIGN_EPOCH],
    ),
    ("external_dependency", &[names::record::RESOURCE]),
    ("gap_to_prompt", &[names::record::QUESTION]),
    ("genesis", &[names::record::PROJECT]),
    (
        "link_artifact",
        &[names::record::ARTIFACT, names::record::FRAGMENT],
    ),
    ("plan_epoch", &[names::record::DESIGN_EPOCH]),
    ("reconcile_artifacts", &[names::record::DRIFT_EVENT]),
    ("reconcile_verification", &[names::record::DRIFT_EVENT]),
    ("record_finding", &[names::record::TEMPORAL_FACT]),
    ("set_artifact_checksums", &[names::record::ARTIFACT]),
    ("set_capability_status", &[names::record::CAPABILITY]),
    ("set_closure_criterion", &[names::record::PROJECT]),
    ("set_decision_status", &[names::record::DECISION]),
    ("set_interface_spec", &[names::record::INTERFACE]),
    ("set_quality_target", &[names::record::DECISION]),
    ("set_requirement_lineage", &[names::record::REQUIREMENT]),
    ("set_requirement_status", &[names::record::REQUIREMENT]),
    ("set_verification_status", &[names::record::VERIFICATION]),
    (
        "snapshot_before_change",
        &[names::record::CHANGE_EVENT, names::record::SNAPSHOT],
    ),
];

/// Which kept tool draws which link type, from reflow2 0.105.0's `writers.json` (`draws_edge_type`).
const DRAWS: &[(&str, &[&str])] = &[
    ("authored_by", &[names::link::AUTHORED_BY]),
    ("governed_by", &[names::link::GOVERNED_BY]),
    ("realizes", &[names::link::REALIZES]),
    ("release_includes_all", &[names::link::INCLUDES]),
    (
        "review_relations",
        &[
            names::link::ANTICIPATES,
            names::link::BLOCKS,
            names::link::CAUSES,
            names::link::CONTRADICTS,
            names::link::DEPENDS_ON,
            names::link::DUPLICATES,
            names::link::EVOLVES_INTO,
            names::link::MASKS,
            names::link::MITIGATES,
            names::link::OBSOLETES,
            names::link::RISKS,
            names::link::TRIGGERS,
            names::link::VIOLATES,
        ],
    ),
];

/// Which link type each item of `draw_edges` draws that is not a served tool of its own, by the item's name. A link a
/// call draws beside its own (`part_of_flow`'s to the parts it joins) is not here.
const ITEMS: &[(&str, &str)] = &[
    ("allocate", names::link::ALLOCATED_TO),
    ("answers", names::link::ANSWERS),
    ("calibrated_against", names::link::CALIBRATED_AGAINST),
    ("complies_with", names::link::COMPLIES_WITH),
    ("constrains", names::link::CONSTRAINS),
    ("consumes", names::link::CONSUMES),
    ("contain_component", names::link::CONTAINS),
    ("contains", names::link::CONTAINS),
    ("decomposes", names::link::DECOMPOSES),
    ("depends_on", names::link::DEPENDS_ON),
    ("deploy_to", names::link::DEPLOYED_TO),
    ("documents", names::link::DOCUMENTS),
    ("imposes", names::link::IMPOSES),
    ("invalidates", names::link::INVALIDATES),
    ("move_component", names::link::CONTAINS),
    ("operates_in", names::link::OPERATES_IN),
    ("owned_by", names::link::OWNED_BY),
    ("part_of_flow", names::link::PART_OF_FLOW),
    ("performed_in", names::link::PERFORMED_IN),
    ("pin_at_epoch", names::link::AT_EPOCH),
    ("precedes", names::link::PRECEDES),
    ("provides", names::link::PROVIDES),
    ("release_includes", names::link::INCLUDES),
    ("require_resource", names::link::REQUIRES_RESOURCE),
    ("satisfies", names::link::SATISFIES),
    ("schedule_for", names::link::SCHEDULED_FOR),
    ("violates_rule", names::link::VIOLATES_RULE),
];

/// The items of `draw_edges` that draw `link_type` and are not served on their own, sorted.
pub(crate) fn items_that_draw(link_type: &str) -> Vec<&'static str> {
    ITEMS
        .iter()
        .filter(|(_, draws)| *draws == link_type)
        .map(|(item, _)| *item)
        .collect()
}

/// What `describe_schema` says of a record type no typed tool writes (reflow2's `NO_TYPED_WRITER`).
pub(crate) const NO_TYPED_WRITER: &str =
    "No typed tool writes this type; `create_node` does, validated against its properties.";

/// Whether the tool of this name is served.
pub(crate) fn is_served(tool: &str) -> bool {
    crate::list::captured_entry(tool).is_some() && !crate::on_planning::LEFT_OUT.contains(&tool)
}

/// Whether every kept tool `text` names is served. A hint that names one that is not is left out whole until it
/// is, because a reply never points to a tool that is not served (interface 10, rule 7).
pub(crate) fn names_only_served(text: &str) -> bool {
    crate::list::captured()
        .iter()
        .map(|e| e.name.as_str())
        .filter(|tool| names(text, tool))
        .all(is_served)
}

/// Whether `text` names `tool` as a word of its own, not as part of a longer name.
pub fn names(text: &str, tool: &str) -> bool {
    let in_a_name = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.match_indices(tool).any(|(at, _)| {
        !text[..at].chars().next_back().is_some_and(in_a_name)
            && !text[at + tool.len()..]
                .chars()
                .next()
                .is_some_and(in_a_name)
    })
}

fn served_of(map: &[(&'static str, &[&str])], name: &str) -> Vec<&'static str> {
    let mut tools: Vec<&'static str> = map
        .iter()
        .filter(|(tool, names)| names.contains(&name) && is_served(tool))
        .map(|(tool, _)| *tool)
        .collect();
    tools.sort_unstable();
    tools
}

/// The served tools that write `record_type`, sorted.
///
/// A kept tool that is not served yet is not named: a reply never points to a tool that is not served
/// (interface 10, rule 7, settled on the owner's word of 2026-12-08). From build 4 of 8, which serves every
/// writing tool, the list is reflow2's, less the tools flo2-core does not keep.
pub(crate) fn node_type_writers(record_type: &str) -> Vec<&'static str> {
    served_of(WRITES, record_type)
}

/// Every record type some kept tool writes, sorted (reflow2's `node_types_written`): the types whose name in a
/// question to `find_tools` puts their constructors first.
pub(crate) fn node_types_written() -> Vec<&'static str> {
    let mut types: Vec<&'static str> = WRITES
        .iter()
        .flat_map(|(_, names)| names.iter().copied())
        .collect();
    types.sort_unstable();
    types.dedup();
    types
}

/// The served tools that draw `link_type`, sorted; empty when only `create_edge` does.
pub(crate) fn edge_type_writers(link_type: &str) -> Vec<&'static str> {
    served_of(DRAWS, link_type)
}

/// The constructors of `record_type` among the served tools: a tool that writes the type and requires the
/// new record's `id`, which sets it apart from a setter of the same type (reflow2's `constructors_of`,
/// `crates/reflow2-mcp/src/revise_route.rs`).
pub(crate) fn constructors_of(record_type: &str) -> Vec<&'static str> {
    node_type_writers(record_type)
        .into_iter()
        .filter(|tool| {
            crate::list::captured_entry(tool).is_some_and(|t| {
                t.input_schema
                    .get("required")
                    .and_then(serde_json::Value::as_array)
                    .is_some_and(|r| r.iter().any(|f| f == "id"))
            })
        })
        .collect()
}

/// The tools that draw `link_type` (reflow2's `edge_tools`, `crates/reflow2-mcp/src/field_terms.rs`): its
/// served helpers, or else the constructors of the record type each end is pinned to (a single named type,
/// not `*`).
pub(crate) fn edge_tools(link_type: &str) -> Vec<&'static str> {
    let helpers = edge_type_writers(link_type);
    if !helpers.is_empty() {
        return helpers;
    }
    let Some(def) = schema::the_schema().link_type(link_type) else {
        return Vec::new();
    };
    let pinned = |end: &schema::Ends| match end {
        schema::Ends::Single(t) if t != schema::Ends::WILDCARD => Some(t.clone()),
        _ => None,
    };
    let mut tools: Vec<&'static str> = [pinned(&def.from), pinned(&def.to)]
        .into_iter()
        .flatten()
        .flat_map(|t| constructors_of(&t))
        .collect();
    tools.sort_unstable();
    tools.dedup();
    tools
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_not_served_on_its_own_says_which_link_it_draws() {
        let schema = schema::the_schema();
        let listed: Vec<&str> = ITEMS.iter().map(|(item, _)| *item).collect();
        let run: Vec<&str> = kinds::typed_links::draw::RUNS
            .iter()
            .copied()
            .filter(|item| !is_served(item))
            .collect();
        assert_eq!(listed, run);
        for (item, link_type) in ITEMS {
            assert!(
                schema.link_type(link_type).is_some(),
                "{item} draws {link_type}"
            );
        }
    }

    #[test]
    fn every_tool_named_is_one_of_the_66_and_every_type_named_is_declared() {
        let schema = schema::the_schema();
        for (tool, names) in WRITES {
            assert!(crate::list::captured_entry(tool).is_some(), "{tool}");
            for n in *names {
                assert!(schema.record_type(n).is_some(), "{tool} writes {n}");
            }
        }
        for (tool, names) in DRAWS {
            assert!(crate::list::captured_entry(tool).is_some(), "{tool}");
            for n in *names {
                assert!(schema.link_type(n).is_some(), "{tool} draws {n}");
            }
        }
    }

    #[test]
    fn a_writer_is_named_only_while_it_is_served() {
        assert_eq!(
            node_type_writers("Requirement"),
            vec![
                "add_requirement",
                "set_requirement_lineage",
                "set_requirement_status"
            ]
        );
        assert_eq!(node_type_writers("TemporalFact"), vec!["record_finding"]);
        assert_eq!(
            node_type_writers("Question"),
            vec![
                "acknowledge_gaps",
                "answer_question",
                "ask_question",
                "gap_to_prompt"
            ]
        );
        assert_eq!(
            node_type_writers("Project"),
            vec!["genesis", "set_closure_criterion"]
        );
        assert_eq!(edge_type_writers("GOVERNED_BY"), vec!["governed_by"]);
        assert_eq!(constructors_of("Requirement"), vec!["add_requirement"]);
    }

    #[test]
    fn a_hint_is_given_only_while_every_tool_it_names_is_served() {
        assert!(names("run detect_gaps then", "detect_gaps"));
        assert!(names("`detect_gaps`", "detect_gaps"));
        assert!(
            !names("create_nodes", "create_node"),
            "part of a longer name"
        );
        assert!(!names("acknowledge_gaps", "gaps"));
        assert!(names_only_served(
            "loop: link what it shapes with governed_by"
        ));
        assert!(
            names_only_served(kinds::requirement::LOOP_HINT),
            "detect_gaps and loop_status are served"
        );
        assert!(
            names_only_served("then graph_report"),
            "graph_report is served"
        );
        assert!(
            names_only_served("then reconcile_artifacts"),
            "reconcile_artifacts is served"
        );
        assert!(
            names_only_served("then reconcile_verification"),
            "reconcile_verification is served"
        );
        assert!(
            names_only_served("then coverage_report"),
            "coverage_report is served"
        );
        assert!(
            names_only_served("then repair_report and choices_in_doubt"),
            "repair_report and choices_in_doubt are served"
        );
        assert!(
            names_only_served("then add_component, add_interface and set_interface_spec"),
            "add_component, add_interface and set_interface_spec are served"
        );
        assert!(
            names_only_served("then close_increment"),
            "close_increment is served"
        );
        assert!(
            names_only_served("then claim_region and release_claim"),
            "claim_region and release_claim are served"
        );
        assert!(
            names_only_served("then external_dependency and upstream_status"),
            "external_dependency and upstream_status are served"
        );
        assert!(
            names_only_served("wire satisfies to it"),
            "only the kept tools are read: `satisfies` is not one"
        );
    }
}
