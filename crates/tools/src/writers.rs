//! Which tool writes which record type, and which draws which link type (detailed design 11; where
//! reflow2's code goes: `writers.rs` is kept in `tools`).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/writers.rs` and its map `writers.json`
//! (`writes_node_type`, `draws_edge_type`), cut to the 74 tools flo2-core keeps. reflow2's map names
//! only tools it serves, and holds that by a test; here a tool is named only while it is served, so a
//! reply never points to a tool that is not there. Every kept writer is named once all 74 are served.

/// Which kept tool writes which record type, from reflow2 0.105.0's `writers.json` (`writes_node_type`).
const WRITES: &[(&str, &[&str])] = &[
    ("acknowledge_gaps", &["Question"]),
    ("add_artifact", &["Artifact"]),
    ("add_capability", &["Capability"]),
    ("add_change_event", &["ChangeEvent"]),
    ("add_component", &["Component"]),
    ("add_constraint", &["Constraint"]),
    ("add_decision", &["Decision"]),
    ("add_epoch", &["DesignEpoch"]),
    ("add_interface", &["Interface"]),
    ("add_release", &["Release"]),
    ("add_requirement", &["Requirement"]),
    ("add_verification", &["Verification"]),
    ("answer_question", &["Question"]),
    ("ask_question", &["Question"]),
    ("close_increment", &["ChangeEvent", "DesignEpoch"]),
    ("external_dependency", &["Resource"]),
    ("gap_to_prompt", &["Question"]),
    ("genesis", &["Project"]),
    ("link_artifact", &["Artifact", "Fragment"]),
    ("plan_epoch", &["DesignEpoch"]),
    ("reconcile_artifacts", &["DriftEvent"]),
    ("reconcile_verification", &["DriftEvent"]),
    ("record_finding", &["TemporalFact"]),
    ("set_artifact_checksums", &["Artifact"]),
    ("set_capability_status", &["Capability"]),
    ("set_closure_criterion", &["Project"]),
    ("set_decision_status", &["Decision"]),
    ("set_interface_spec", &["Interface"]),
    ("set_quality_target", &["Decision"]),
    ("set_requirement_lineage", &["Requirement"]),
    ("set_requirement_status", &["Requirement"]),
    ("set_verification_status", &["Verification"]),
    ("snapshot_before_change", &["ChangeEvent", "Snapshot"]),
];

/// Which kept tool draws which link type, from reflow2 0.105.0's `writers.json` (`draws_edge_type`).
const DRAWS: &[(&str, &[&str])] = &[
    ("authored_by", &["AUTHORED_BY"]),
    ("governed_by", &["GOVERNED_BY"]),
    ("realizes", &["REALIZES"]),
    ("release_includes_all", &["INCLUDES"]),
    (
        "review_relations",
        &[
            "ANTICIPATES",
            "BLOCKS",
            "CAUSES",
            "CONTRADICTS",
            "DEPENDS_ON",
            "DUPLICATES",
            "EVOLVES_INTO",
            "MASKS",
            "MITIGATES",
            "OBSOLETES",
            "RISKS",
            "TRIGGERS",
            "VIOLATES",
        ],
    ),
];

/// What `describe_schema` says of a record type no typed tool writes (reflow2's `NO_TYPED_WRITER`).
pub(crate) const NO_TYPED_WRITER: &str =
    "No typed tool writes this type; `create_node` does, validated against its properties.";

/// Whether the tool of this name is served.
pub(crate) fn is_served(tool: &str) -> bool {
    crate::served::find(tool).is_some()
}

/// Whether every kept tool `text` names is served. A hint that names one that is not is left out whole until it
/// is, because a reply never points to a tool that is not served (interface 10, rule 7).
pub fn names_only_served(text: &str) -> bool {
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
            crate::served::find(tool).is_some_and(|t| {
                t.entry
                    .input_schema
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
            !names_only_served("then reconcile_artifacts"),
            "reconcile_artifacts is not served yet"
        );
        assert!(
            names_only_served("wire satisfies to it"),
            "only the kept tools are read: `satisfies` is not one"
        );
    }
}
