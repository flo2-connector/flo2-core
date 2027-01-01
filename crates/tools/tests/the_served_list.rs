//! The served list is every built tool, each with reflow2 0.105.0's published arguments (build 6, step 6; interface
//! 10, sections 2, 8, 10 and 11; detailed design 11, "The tool list"; the owner's word of 2026-12-18).
//!
//! reflow2 0.105.0 keeps what it publishes for each tool in `tools/toolsnaps/<tool>.json`, one file per tool, checked
//! by its own build against the running program: the tool's name, title, description, marks, settling declaration
//! and arguments, and for `search_design` the shape of its reply, as a client's `tools/list` is sent them. The 76 files of the tools flo2-core keeps are copied
//! byte for byte from reflow2's tag `v0.105.0` into `reflow2-0.105.0/toolsnaps/`, and each entry flo2-core lists is
//! compared with its file by program, tool by tool and argument by argument.
//!
//! Every difference is named here with its reason, and only those: an argument flo2-core does not take, an argument
//! it adds (to one tool, or to every tool that writes), reflow2's words said otherwise where they name a tool
//! flo2-core does not keep or a reading it does not carry, and the program's own name (`tools::list::OWN_NAME`). A difference not named fails, naming the tool and the
//! place; a row that names a difference no longer there fails too. Beyond the places, each entry is made again from
//! reflow2's file with exactly those differences laid over it, and must then be the entry flo2-core lists, whole.
//!
//! The list served is the tools built: 70 of the 74 in build 6, 72 from build 7, step 6, and the 74, which
//! are the whole product, from build 8, step 2, which serves `external_dependency` and `upstream_status`; `reasoning_report` is the 75th,
//! on the owner's word of 2026-12-24.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use kinds::typed_links::draw::RUNS;
use serde_json::{Map, Value};
use tools::list::{ADDED, ADDED_MARK, ADDED_ON_EVERY_WRITE, Access, EDITS, OWN_NAME, captured};

/// Arguments of reflow2's flo2-core does not take: the tool, the argument, why.
const NOT_TAKEN: &[(&str, &str, &str)] = &[("reasoning_report", "map", NO_MAP)];

/// Arguments reflow2 requires that flo2-core does not: the tool, the argument, why.
const NOT_REQUIRED_HERE: &[(&str, &str, &str)] = &[
    ("external_dependency", "name", KEPT_BY_ITS_ID),
    ("external_dependency", "source", KEPT_BY_ITS_ID),
    ("external_dependency", "version", KEPT_BY_ITS_ID),
];
const KEPT_BY_ITS_ID: &str =
    "a pin already here is declared again by its `id` alone (2026-12-31, field F-006)";

/// Arguments flo2-core adds to one tool: the tool, the argument, why. Each is optional and its words end with
/// `ADDED_MARK` (interface 10, rule 8 and section 11).
const ADDED_TO_ONE_TOOL: &[(&str, &str, &str)] = &[
    (
        "plan_epoch",
        "steps",
        "an increment's steps with the steps each needs first (2026-12-16, increment \"increments have teeth\", step 2)",
    ),
    (
        "add_decision",
        "scheduled_for",
        "the open increment an accepted record goes to (2026-12-17, increment \"increments have teeth\", step 7)",
    ),
    (
        "add_requirement",
        "scheduled_for",
        "the open increment an accepted record goes to (2026-12-17, increment \"increments have teeth\", step 7)",
    ),
    (
        "set_decision_status",
        "scheduled_for",
        "the open increment an accepted record goes to (2026-12-17, increment \"increments have teeth\", step 7)",
    ),
    (
        "set_requirement_status",
        "scheduled_for",
        "the open increment an accepted record goes to (2026-12-17, increment \"increments have teeth\", step 7)",
    ),
    (
        "export_graph",
        "words_and_answer_stamps",
        "with `stamps`, the two times flo2-core keeps beside a record and reflow2 does not (2026-12-17, increment \
         \"a change leaves something owed\", step 1)",
    ),
    (
        "export_graph",
        "last_written",
        "the file says who each record and link was last written for (2027-01-01, increment \"the rules of the two \
         templates not yet met\", rule T2)",
    ),
    (
        "export_graph",
        "format",
        "the design as SysML version 2 text (2027-01-01, increment \"a design goes to and from SysML, and is shown by \
         concern\", step 2)",
    ),
    (
        "get_node",
        "last_written",
        "who the record and its links were last written for (2027-01-01, the same rule)",
    ),
    (
        "snapshot_before_change",
        "rationale",
        "why the change is made, as `add_change_event` takes it (2026-12-23, the four faults copied from reflow2)",
    ),
    (
        "add_capability",
        "coverage",
        "how much of the requirement `satisfies` names is covered (2026-12-23, a part is never read as the whole)",
    ),
    (
        "add_verification",
        "does_not_show",
        "what the check did not show (2026-12-23, a part is never read as the whole)",
    ),
    (
        "set_verification_status",
        "does_not_show",
        "what the check did not show (2026-12-23, a part is never read as the whole)",
    ),
    (
        "add_constraint",
        "calculation",
        "the limit worked out from a formula, its calculation kept (2026-12-31, increment \"a decision shows what it \
         rests on and what undoing it costs\", step 1)",
    ),
    (
        "add_decision",
        "calculations",
        "the numbers the decision rests on, worked out and kept (2026-12-31, the same step)",
    ),
    (
        "add_decision",
        "if_undone",
        "what the person said of undoing it, asked before a decision that much rests on is settled (2026-12-31, step 5 of the \
         same increment)",
    ),
    (
        "add_decision",
        "moves_schema_to",
        "the owner's word that a design may hold what a later version of the schema brings (2026-12-31, increment \"what stops \
         being true is seen\", step 4)",
    ),
    (
        "add_requirement",
        "rationale",
        "why the need exists (2026-12-31, increment \"what stops being true is seen\", step 1)",
    ),
    (
        "record_finding",
        "root_cause",
        "whether the cause of a defect was looked for (2026-12-28, a cause is written only with its steps walked)",
    ),
    (
        "add_change_event",
        "finishes",
        "the steps of an increment the change finishes (2026-12-28, increment \"several sessions work one plan without \
         losing each other's work\", step 2)",
    ),
    (
        "graph_report",
        "page",
        "one page file that shows a hub to somebody who does not run the program (2026-12-28, increment \"a hub on one \
         machine is read whole, linked and seen\", step 3)",
    ),
    (
        "reconcile_artifacts",
        "source",
        "which version of its source a design describes, and what changed since (2026-12-28, increment \"a thing is written \
         once in the design it is about\", part 4)",
    ),
];

/// Arguments flo2-core adds to every tool that writes, and to no tool that reads: the argument, why.
const ADDED_ON_EVERY_WRITE_HERE: &[(&str, &str)] = &[
    (
        "working_on",
        "which open increment the session is working on (2026-12-16, increment \"increments have teeth\", step 3)",
    ),
    (
        "as_read",
        "the marks of the records the write rests on, as they were read (2026-12-28, increment \"several sessions \
         work one plan without losing each other's work\", step 1)",
    ),
];

const NOT_KEPT: &str =
    "tools flo2-core does not keep (interface 10, section 8; the owner's word of 2026-12-09)";
const AS_AN_ITEM: &str = "links flo2-core draws only as `draw_edges` items, not as tools of their own (interface \
     10, section 8)";
const SOME_AS_ITEMS: &str = "tools flo2-core does not keep, some of them links it draws only as `draw_edges` items \
     (interface 10, section 8)";
const SKILL_NOT_KEPT: &str = "a skill of reflow2's flo2-core does not serve (interface 10, rule 7 and section 8; \
     since 2026-12-22)";
const TOOL_AND_SKILL: &str =
    "a tool and a skill of reflow2's flo2-core does not keep (interface 10, section 8)";
/// The skills of reflow2's that a row of [`REWORDED`] names. `names_only_served.rs` holds that no text names one.
const SKILLS: [&str; 5] = [
    "establish-taxonomy",
    "impact-check",
    "kpp-proposal",
    "retire-from-design",
    "why",
];
const NO_MAP: &str = "the map of a proof search, which flo2-core does not take (interface 10, section 8; the owner's \
     word)";

const NOT_DONE: &str = "what reflow2 does here and flo2-core does not: it measures no file, asks no server over the \
     network, reads no setting for `loop_status`' time, and stores no hidden character nor loses what a node held in an \
     import (interface 10, section 8)";

const SAYS_WHERE_A_FIELD_IS: &str = "a field of flo2-core's own that the description says to read (interface 10, \
     section 11)";

/// Each place where flo2-core's words differ from reflow2's in a tool's entry: the tool; the place (its
/// `description`, an `argument`, one of `$defs`, or the shape of its reply, `outputSchema`); the tools and skills of
/// reflow2's the words leave out; and why: they are skills it does not serve, tools it does not keep, links it draws
/// only as `draw_edges` items, some of each, the map of a proof search, or the words say what
/// flo2-core does not do. Each difference is made by one or more rows of `tools::list::EDITS`. A place that differs in
/// the program's name alone is not here: it is read from `tools::list::OWN_NAME` ([`its_own_name`]).
const REWORDED: &[(&str, &str, &[&str], &str)] = &[
    (
        "acknowledge_gaps",
        "description",
        &["reviewed_gaps"],
        NOT_KEPT,
    ),
    (
        "add_change_event",
        "argument answers",
        &["invalidates"],
        AS_AN_ITEM,
    ),
    (
        "add_change_event",
        "argument rationale_basis",
        &["confirmation_ledger", "why"],
        TOOL_AND_SKILL,
    ),
    (
        "add_component",
        "description",
        &["hierarchy_issues"],
        NOT_KEPT,
    ),
    (
        "add_component",
        "argument kind",
        &["establish-taxonomy"],
        SKILL_NOT_KEPT,
    ),
    (
        "add_component",
        "argument level",
        &["hierarchy_issues"],
        NOT_KEPT,
    ),
    (
        "add_constraint",
        "description",
        &["budget_report", "kpp-proposal"],
        TOOL_AND_SKILL,
    ),
    (
        "add_constraint",
        "argument composition",
        &["budget_report"],
        NOT_KEPT,
    ),
    (
        "add_constraint",
        "argument constrains",
        &["constrains"],
        AS_AN_ITEM,
    ),
    (
        "add_constraint",
        "argument margin",
        &["budget_report"],
        NOT_KEPT,
    ),
    (
        "add_constraint",
        "argument unit",
        &["budget_report"],
        NOT_KEPT,
    ),
    (
        "add_constraint",
        "$defs ConstrainedTargetReq",
        &["constrains"],
        AS_AN_ITEM,
    ),
    (
        "add_decision",
        "description",
        &["collapse_decision"],
        NOT_KEPT,
    ),
    (
        "add_decision",
        "argument documented_by",
        &["documents"],
        AS_AN_ITEM,
    ),
    ("add_decision", "argument hole", &[], NO_MAP),
    (
        "add_decision",
        "$defs DocumentedByReq",
        &["documents"],
        AS_AN_ITEM,
    ),
    (
        "add_decision",
        "$defs RelationLinkReq",
        &["detect_defects"],
        NOT_KEPT,
    ),
    ("add_epoch", "argument id", &["set_epoch_status"], NOT_KEPT),
    (
        "add_interface",
        "argument description",
        &["add_project"],
        NOT_KEPT,
    ),
    ("arrival_delta", "description", &[], SAYS_WHERE_A_FIELD_IS),
    ("claim_region", "description", &["claim_report"], NOT_KEPT),
    (
        "close_increment",
        "description",
        &["set_epoch_status"],
        NOT_KEPT,
    ),
    (
        "closure_report",
        "description",
        &["release_report"],
        NOT_KEPT,
    ),
    (
        "coverage_report",
        "description",
        &["set_artifact_intent"],
        NOT_KEPT,
    ),
    (
        "create_edge",
        "description",
        &["allocate", "depends_on", "satisfies", "verifies"],
        SOME_AS_ITEMS,
    ),
    (
        "create_edge",
        "argument edge_type",
        &["allocate", "depends_on", "satisfies"],
        AS_AN_ITEM,
    ),
    ("create_edges", "description", &["constrains"], AS_AN_ITEM),
    (
        "delete_node",
        "description",
        &["retire-from-design"],
        SKILL_NOT_KEPT,
    ),
    (
        "delete_node",
        "argument node_type",
        &["retire-from-design"],
        SKILL_NOT_KEPT,
    ),
    (
        "design_identity",
        "description",
        &["mirror_surface"],
        NOT_KEPT,
    ),
    (
        "draw_edges",
        "$defs DrawEdgeItem",
        &["allocate", "constrains"],
        AS_AN_ITEM,
    ),
    (
        "external_dependency",
        "description",
        &["reconcile_dependencies"],
        NOT_KEPT,
    ),
    (
        "external_dependency",
        "argument interfaces",
        &["mirror_surface"],
        NOT_KEPT,
    ),
    ("get_skill", "description", &["list_skills"], NOT_KEPT),
    ("get_skill", "argument name", &["list_skills"], NOT_KEPT),
    ("governed_by", "description", &["detect_defects"], NOT_KEPT),
    (
        "governed_by",
        "argument ruling",
        &["detect_defects"],
        NOT_KEPT,
    ),
    (
        "graph_report",
        "argument budget_chars",
        &["manual_work_ledger"],
        NOT_KEPT,
    ),
    (
        "loop_status",
        "argument since_export",
        &["compare_designs"],
        NOT_KEPT,
    ),
    ("plan_epoch", "description", &["set_epoch_status"], NOT_KEPT),
    ("plan_epoch", "argument id", &["set_epoch_status"], NOT_KEPT),
    ("realizes", "description", &["documents"], AS_AN_ITEM),
    (
        "realizes",
        "argument artifact_id",
        &["documents"],
        AS_AN_ITEM,
    ),
    (
        "reconcile_verification",
        "description",
        &["reconcile_deployment"],
        NOT_KEPT,
    ),
    ("release_claim", "description", &["claim_report"], NOT_KEPT),
    (
        "release_includes_all",
        "description",
        &["changelog_view", "release_includes"],
        SOME_AS_ITEMS,
    ),
    (
        "release_includes_all",
        "argument release_id",
        &["release_includes"],
        AS_AN_ITEM,
    ),
    (
        "review_relations",
        "description",
        &["detect_defects"],
        NOT_KEPT,
    ),
    (
        "review_relations",
        "$defs RelationLinkReq",
        &["detect_defects"],
        NOT_KEPT,
    ),
    (
        "set_decision_status",
        "argument chose",
        &["collapse_decision"],
        NOT_KEPT,
    ),
    (
        "set_requirement_lineage",
        "description",
        &["decomposes"],
        AS_AN_ITEM,
    ),
    (
        "snapshot_before_change",
        "description",
        &["impact-check"],
        SKILL_NOT_KEPT,
    ),
    (
        "unclaimed_findings",
        "description",
        &["invalidates"],
        AS_AN_ITEM,
    ),
    (
        "external_dependency",
        "argument design_address",
        &[],
        NOT_DONE,
    ),
    ("add_change_event", "$defs ChangeFileReq", &[], NOT_DONE),
    ("add_change_event", "argument checksums", &[], NOT_DONE),
    ("import_graph", "description", &[], NOT_DONE),
    ("link_artifact", "description", &[], NOT_DONE),
    ("link_artifact", "argument checksum", &[], NOT_DONE),
    ("loop_status", "argument time_budget_ms", &[], NOT_DONE),
    ("reconcile_artifacts", "argument observed", &[], NOT_DONE),
    (
        "set_artifact_checksums",
        "$defs ChecksumAcceptReq",
        &[],
        NOT_DONE,
    ),
    ("reconcile_artifacts", "description", &[], NOT_DONE),
    ("reasoning_report", "description", &[], NO_MAP),
    (
        "upstream_status",
        "description",
        &["reconcile_dependencies"],
        NOT_KEPT,
    ),
];

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// reflow2 0.105.0's published entry of one tool, from its own file.
fn reflow2s(tool: &str) -> Value {
    let path = manifest().join(format!("tests/reflow2-0.105.0/toolsnaps/{tool}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// reflow2 0.105.0's 200 tool names.
fn reflow2s_names() -> BTreeSet<String> {
    let path = manifest().join("tests/captured/reflow2_tool_names.json");
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    file["names"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n.as_str().unwrap().to_string())
        .collect()
}

/// How many times `text` names `tool` as a word of its own.
fn times(text: &str, tool: &str) -> usize {
    let in_a_name = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.match_indices(tool)
        .filter(|(at, _)| {
            !text[..*at].chars().next_back().is_some_and(in_a_name)
                && !text[at + tool.len()..]
                    .chars()
                    .next()
                    .is_some_and(in_a_name)
        })
        .count()
}

/// Every description inside `value`, in order.
fn descriptions(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map {
                match inner {
                    Value::String(text) if key == "description" => out.push(text.clone()),
                    other => descriptions(other, out),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|i| descriptions(i, out)),
        _ => {}
    }
}

/// Every description inside `map`, to be edited in place.
fn descriptions_mut<'a>(map: &'a mut Map<String, Value>, out: &mut Vec<&'a mut String>) {
    for (key, value) in map.iter_mut() {
        match value {
            Value::String(text) if key == "description" => out.push(text),
            Value::Object(inner) => descriptions_mut(inner, out),
            Value::Array(items) => {
                for item in items {
                    if let Value::Object(inner) = item {
                        descriptions_mut(inner, out);
                    }
                }
            }
            _ => {}
        }
    }
}

/// The part of an entry at a place: the tool's own description, one argument, one of `$defs`, or the shape of its
/// reply.
fn at<'a>(entry: &'a Value, place: &str) -> Option<&'a Value> {
    match place.split_once(' ') {
        None if place == "description" || place == "outputSchema" => entry.get(place),
        Some(("argument", name)) => entry["inputSchema"].get("properties")?.get(name),
        Some(("$defs", name)) => entry["inputSchema"].get("$defs")?.get(name),
        _ => panic!("no such place: {place}"),
    }
}

fn object(value: Option<&Value>) -> Map<String, Value> {
    value
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}

/// Each difference between flo2-core's entry and reflow2's, as `(place, what)`: `what` is `not taken`, `added` or
/// `reworded`; a difference anywhere else, which is `other`, no row may name.
fn differences(ours: &Value, theirs: &Value) -> Vec<(String, &'static str)> {
    let mut found = Vec::new();
    let keys = |v: &Value| -> BTreeSet<String> { object(Some(v)).keys().cloned().collect() };
    for key in keys(ours).union(&keys(theirs)) {
        match key.as_str() {
            "inputSchema" => {}
            "description" | "outputSchema"
                if ours.get(key).is_some()
                    && theirs.get(key).is_some()
                    && ours.get(key) != theirs.get(key) =>
            {
                found.push((key.clone(), "reworded"));
            }
            _ if ours.get(key) != theirs.get(key) => found.push((key.clone(), "other")),
            _ => {}
        }
    }
    let (ours, theirs) = (&ours["inputSchema"], &theirs["inputSchema"]);
    for key in keys(ours).union(&keys(theirs)) {
        match key.as_str() {
            "properties" => {
                let (a, b) = (object(ours.get(key)), object(theirs.get(key)));
                for name in a.keys().chain(b.keys()).collect::<BTreeSet<_>>() {
                    let place = format!("argument {name}");
                    match (a.get(name), b.get(name)) {
                        (Some(_), None) => found.push((place, "added")),
                        (None, Some(_)) => found.push((place, "not taken")),
                        (Some(x), Some(y)) if x != y => found.push((place, "reworded")),
                        _ => {}
                    }
                }
            }
            "$defs" => {
                let (a, b) = (object(ours.get(key)), object(theirs.get(key)));
                for name in a.keys().chain(b.keys()).collect::<BTreeSet<_>>() {
                    if a.get(name) != b.get(name) {
                        let what = if a.contains_key(name) && b.contains_key(name) {
                            "reworded"
                        } else {
                            "other"
                        };
                        found.push((format!("$defs {name}"), what));
                    }
                }
            }
            _ if ours.get(key) != theirs.get(key) => {
                found.push((format!("inputSchema {key}"), "other"));
            }
            _ => {}
        }
    }
    found
}

/// What each row of this file names, as `(tool, place) -> what`, for one tool.
fn named(tool: &str, writes: bool) -> BTreeMap<String, &'static str> {
    let mut out = BTreeMap::new();
    for (t, argument, _) in NOT_TAKEN {
        if *t == tool {
            out.insert(format!("argument {argument}"), "not taken");
        }
    }
    for (t, argument, _) in ADDED_TO_ONE_TOOL {
        if *t == tool {
            out.insert(format!("argument {argument}"), "added");
        }
    }
    if NOT_REQUIRED_HERE.iter().any(|(t, _, _)| *t == tool) {
        out.insert("inputSchema required".into(), "other");
    }
    if writes {
        for (argument, _) in ADDED_ON_EVERY_WRITE_HERE {
            out.insert(format!("argument {argument}"), "added");
        }
    }
    for (t, place, _, _) in REWORDED {
        if *t == tool {
            out.insert((*place).to_string(), "reworded");
        }
    }
    out.extend(its_own_name(tool).into_iter().map(|p| (p, "reworded")));
    out
}

/// The places of a tool's entry where reflow2's words call the program reflow2, meaning the one the reader is talking
/// to, by the rows of `tools::list::OWN_NAME`: each row at one place.
fn its_own_name(tool: &str) -> BTreeSet<String> {
    let theirs = reflow2s(tool);
    let mut places = vec!["description".to_string()];
    for (part, name) in [("argument", "properties"), ("$defs", "$defs")] {
        let named = object(theirs["inputSchema"].get(name));
        places.extend(named.keys().map(|n| format!("{part} {n}")));
    }
    let rows = OWN_NAME.iter().filter(|(t, _, _)| *t == tool);
    rows.map(|(_, words, _)| {
        let mut holding = places.iter().filter(|place| {
            let mut out = Vec::new();
            match at(&theirs, place).unwrap() {
                Value::String(text) => out.push(text.clone()),
                other => descriptions(other, &mut out),
            }
            out.iter().any(|text| text.contains(words))
        });
        let place = holding
            .next()
            .unwrap_or_else(|| panic!("{tool}: {words:?} is in no place"));
        assert_eq!(holding.next(), None, "{tool}: {words:?} is in two places");
        place.clone()
    })
    .collect()
}

#[test]
fn reflow2s_published_entries_are_read_for_the_75_kept_tools() {
    let folder = manifest().join("tests/reflow2-0.105.0/toolsnaps");
    let files: BTreeSet<String> = std::fs::read_dir(&folder)
        .unwrap_or_else(|e| panic!("{}: {e}", folder.display()))
        .map(|f| f.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    let kept: BTreeSet<String> = captured()
        .iter()
        .map(|e| format!("{}.json", e.name))
        .collect();
    assert_eq!(
        files, kept,
        "one file of reflow2's for each of the 76 kept tools, and no other"
    );
    for entry in captured() {
        assert_eq!(reflow2s(&entry.name)["name"], entry.name.as_str());
    }
}

#[test]
fn the_served_list_is_exactly_the_tools_built() {
    let served: Vec<&str> = tools::served_tools()
        .iter()
        .map(|t| t.entry.name.as_str())
        .collect();
    // Every kept tool, in reflow2's order, since build 8, step 2.
    let kept: Vec<&str> = captured().iter().map(|e| e.name.as_str()).collect();
    assert_eq!(served, kept);
    assert_eq!(served.len(), 76);
    // Each served tool's entry is its captured entry, as it is listed.
    for tool in tools::served_tools() {
        let captured = tools::list::captured_entry(&tool.entry.name).unwrap();
        assert_eq!(
            tool.entry.as_served(),
            captured.as_served(),
            "{}",
            tool.entry.name
        );
        assert_eq!(
            tool.entry.as_served_on_a_hub(),
            captured.as_served_on_a_hub()
        );
    }
}

#[test]
fn each_entrys_published_arguments_are_reflow2s_but_for_the_differences_named_here() {
    let mut unnamed = Vec::new();
    let mut stale = Vec::new();
    for entry in captured() {
        let tool = entry.name.as_str();
        let ours = entry.as_served();
        let theirs = reflow2s(tool);
        let writes = entry.access() == Access::Writes;
        let found: BTreeMap<String, &str> = differences(&ours, &theirs).into_iter().collect();
        let named = named(tool, writes);
        for (place, what) in &found {
            if named.get(place) != Some(what) {
                unnamed.push(format!("{tool}: {place} ({what})"));
            }
        }
        for (place, what) in &named {
            if found.get(place) != Some(what) {
                stale.push(format!("{tool}: {place} ({what})"));
            }
        }
    }
    assert!(
        unnamed.is_empty(),
        "differences from reflow2 0.105.0's published entries that no row names:\n{}",
        unnamed.join("\n")
    );
    assert!(
        stale.is_empty(),
        "rows naming a difference that is not there:\n{}",
        stale.join("\n")
    );
}

#[test]
fn each_entry_is_reflow2s_with_exactly_the_named_differences_laid_over_it() {
    for entry in captured() {
        let tool = entry.name.as_str();
        let ours = entry.as_served();
        let mut made = reflow2s(tool);
        // reflow2's words said otherwise, by the rows of `EDITS` and `OWN_NAME`, in every description of the entry.
        let edits = EDITS.iter().chain(OWN_NAME);
        let edits: Vec<_> = edits.filter(|(t, _, _)| *t == tool).collect();
        let mut texts = Vec::new();
        descriptions_mut(made.as_object_mut().unwrap(), &mut texts);
        for text in texts {
            for (_, reflow2s_words, flo2s) in &edits {
                *text = text.replace(reflow2s_words, flo2s);
            }
        }
        let schema = made["inputSchema"].as_object_mut().unwrap();
        for (_, argument, _) in NOT_TAKEN.iter().filter(|(t, _, _)| *t == tool) {
            let offered = schema["properties"].as_object_mut().unwrap();
            assert!(offered.remove(*argument).is_some(), "{tool}: {argument}");
        }
        for (_, argument, _) in NOT_REQUIRED_HERE.iter().filter(|(t, _, _)| *t == tool) {
            let required = schema["required"].as_array_mut().unwrap();
            let before = required.len();
            required.retain(|r| r != argument);
            assert_eq!(required.len(), before - 1, "{tool}: {argument}");
        }
        // The arguments added, as flo2-core lists them: optional, and in words that say they are its own.
        let mut added: Vec<&str> = ADDED_TO_ONE_TOOL
            .iter()
            .filter(|(t, _, _)| *t == tool)
            .map(|(_, a, _)| *a)
            .collect();
        if entry.access() == Access::Writes {
            added.extend(ADDED_ON_EVERY_WRITE_HERE.iter().map(|(a, _)| *a));
        }
        for argument in added {
            let described = ours["inputSchema"]["properties"][argument].clone();
            let words = described["description"].as_str().unwrap_or_default();
            assert!(
                words.ends_with(ADDED_MARK),
                "{tool}: `{argument}` does not say it is flo2-core's own"
            );
            let required = ours["inputSchema"]
                .get("required")
                .and_then(Value::as_array);
            assert!(
                !required.into_iter().flatten().any(|r| r == argument),
                "{tool}: `{argument}` is required"
            );
            schema
                .entry("properties")
                .or_insert_with(|| Value::Object(Map::new()))
                .as_object_mut()
                .unwrap()
                .insert(argument.to_string(), described);
        }
        assert_eq!(
            made, ours,
            "{tool}: not reflow2's entry with the named differences alone"
        );
    }
}

#[test]
fn each_reworded_place_leaves_out_the_tools_it_names_and_nothing_flo2_core_serves() {
    let names = reflow2s_names();
    let kept: BTreeSet<&str> = captured().iter().map(|e| e.name.as_str()).collect();
    let mut seen = BTreeSet::new();
    for (tool, place, left_out, why) in REWORDED {
        assert!(seen.insert((tool, place)), "{tool}: {place} is named twice");
        assert!(!why.is_empty());
        let ours = tools::list::captured_entry(tool).unwrap().as_served();
        let theirs = reflow2s(tool);
        let words = |entry: &Value| -> String {
            let part = at(entry, place).unwrap_or_else(|| panic!("{tool} has no {place}"));
            let mut out = Vec::new();
            match part {
                Value::String(text) => out.push(text.clone()),
                other => descriptions(other, &mut out),
            }
            out.join("\n")
        };
        let (ours, theirs) = (words(&ours), words(&theirs));
        // Why is read from the names: skills not served, links `draw_edges` draws, tools not kept, or some of each.
        let items = left_out.iter().filter(|n| RUNS.contains(*n)).count();
        let skills_named = left_out.iter().filter(|n| SKILLS.contains(*n)).count();
        let expected = match (skills_named, items) {
            // The ones that say what is not done name no tool: nothing is left out but the claim.
            _ if left_out.is_empty() && *why == NO_MAP => {
                assert!(theirs.contains("`map: true`") && !ours.contains("`map: true`"));
                NO_MAP
            }
            _ if left_out.is_empty() && *why == SAYS_WHERE_A_FIELD_IS => SAYS_WHERE_A_FIELD_IS,
            _ if left_out.is_empty() => NOT_DONE,
            (0, 0) => NOT_KEPT,
            (0, n) if n == left_out.len() => AS_AN_ITEM,
            (0, _) => SOME_AS_ITEMS,
            (n, _) if n == left_out.len() => SKILL_NOT_KEPT,
            _ => TOOL_AND_SKILL,
        };
        assert_eq!(*why, expected, "{tool}: {place}");
        for name in *left_out {
            assert!(
                names.contains(*name) || SKILLS.contains(name) && skills::find(name).is_none(),
                "{tool}: `{name}` is not one of reflow2's tools, nor one of its skills not served here"
            );
            assert!(!kept.contains(name), "{tool}: `{name}` is kept");
            assert!(
                times(&ours, name) < times(&theirs, name),
                "{tool}: {place} does not leave `{name}` out"
            );
        }
        // Where flo2-core's words name a tool of reflow2's that it does not keep, reflow2's words do too, as often: a
        // rewording takes such a name out and brings none in, but for a link `draw_edges` draws, named as its item.
        for name in names
            .iter()
            .filter(|n| !kept.contains(&n.as_str()) && !RUNS.contains(&n.as_str()))
        {
            assert!(
                times(&ours, name) <= times(&theirs, name),
                "{tool}: {place} names `{name}` more often than reflow2's words do"
            );
        }
    }
    // The tables of `tools::list` agree with the rows here: an argument added to one tool, and on every write.
    let rows: BTreeSet<(&str, &str)> = ADDED_TO_ONE_TOOL.iter().map(|(t, a, _)| (*t, *a)).collect();
    let listed: BTreeSet<(&str, &str)> = ADDED.iter().map(|(t, a, _)| (*t, *a)).collect();
    assert_eq!(rows, listed);
    let rows: BTreeSet<&str> = ADDED_ON_EVERY_WRITE_HERE.iter().map(|(a, _)| *a).collect();
    let listed: BTreeSet<&str> = ADDED_ON_EVERY_WRITE.iter().map(|(a, _)| *a).collect();
    assert_eq!(rows, listed);
    for (_, _, why) in NOT_TAKEN.iter().chain(ADDED_TO_ONE_TOOL) {
        assert!(!why.is_empty());
    }
}
