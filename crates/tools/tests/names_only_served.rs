//! No reply points to a tool that is not served, and no description names a tool flo2-core does not keep
//! (interface 10, rule 7 and sections 8 and 10; the owner's word of 2026-12-09).
//!
//! reflow2 0.105.0 serves 200 tools, whose names `captured/reflow2_tool_names.json` holds. flo2-core keeps 74 and
//! serves them build by build. Two things are read here:
//!
//! - Every string literal in the crates' own code (comments and test modules left out), for a name among the 200
//!   that is not served. Each one found must be listed in `ALLOWED` with how many times it is found and why it is
//!   not a pointer to a missing tool: a word or an argument that shares a tool's name, or a name said only while
//!   its tool is served. A new one fails until it is judged.
//! - Every description the tool list carries, for a name among the 200 that flo2-core does not keep. A kept tool
//!   that is not served yet stays named there, as reflow2 names it: all 74 are served by build 8 of 8.
//!
//! Where reflow2's words name a kept tool that is left out until it is served, `PENDING` says where, and fails once
//! the tool is served, so that reflow2's words are put back.
//!
//! A third thing is read since step 2 of build 6: the sixteen skill texts, the opening instructions and the pointer
//! `skills` holds (interface 16, rule 3). Every backquoted name among the 200 in them is a tool served, a name
//! `draw_edges` takes as an item, or one listed by name in `IN_THE_TEXTS`: a kept tool still to be served, with the
//! step that serves it, or an argument's name. Each is listed with how many times each text names it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

const REFLOW2_TOOL_NAMES: &str = include_str!("captured/reflow2_tool_names.json");

/// Names, each with how many times it is found.
type Counted = &'static [(&'static str, usize)];

/// The names among the 200 found in the crates' code where no tool is pointed to, file by file: why, then each
/// name and how many times it is found.
const ALLOWED: &[(&str, &str, Counted)] = &[
    (
        "callpath/src/reply.rs",
        "said only while it is served (`where_to_look`)",
        &[("find_tools", 2)],
    ),
    (
        "checks/src/defects/orphan_node.rs",
        "the words: a component \"provides and consumes no interface\"; a provenance record \"documents no part of the \
         design\"",
        &[("consumes", 1), ("documents", 1), ("provides", 1)],
    ),
    (
        "checks/src/defects/unresolved_setup.rs",
        "the word: \"a realized capability whose check passes satisfies it\"",
        &[("satisfies", 1)],
    ),
    (
        "checks/src/finding.rs",
        "the note on findings with a shared cause names `allocate` as a `draw_edges` item: an item to send, not a tool \
         to call",
        &[("allocate", 1)],
    ),
    (
        "checks/src/gaps/artifact_standard.rs",
        "the standard finding names `complies_with` and `violates_rule` as `draw_edges` items: items to send, not \
         tools to call",
        &[("complies_with", 2), ("violates_rule", 1)],
    ),
    (
        "checks/src/gaps/compliance_gaps.rs",
        "the compliance finding names `complies_with` and `violates_rule` as `draw_edges` items: items to send, not \
         tools to call",
        &[("complies_with", 1), ("violates_rule", 1)],
    ),
    (
        "checks/src/gaps/defect_overtaken_by_change.rs",
        "the defect finding names `invalidates` as a `draw_edges` item: an item to send, not a tool to call",
        &[("invalidates", 1)],
    ),
    (
        "checks/src/gaps/fix_without_recorded_cause.rs",
        "the fix finding names `invalidates` as a `draw_edges` item: an item to send, not a tool to call",
        &[("invalidates", 1)],
    ),
    (
        "checks/src/gaps/hierarchy_gaps.rs",
        "the words \"directly contains\", \"contains nothing below it\", \"nothing contains it\", \"satisfies this \
         rule\" and \"give different answers\", the relation a finding's id is made from (`contains`, `depends_on`), \
         and `contains` named as a `draw_edges` item: an item to send, not a tool to call",
        &[
            ("answers", 1),
            ("contains", 8),
            ("depends_on", 1),
            ("satisfies", 1),
        ],
    ),
    (
        "checks/src/gaps/interface_pairing.rs",
        "the word: \"no part of the design provides it\"",
        &[("provides", 1)],
    ),
    (
        "checks/src/gaps/kpp_violations.rs",
        "the word: \"it constrains no part of the design\"",
        &[("constrains", 1)],
    ),
    (
        "checks/src/gaps/open_breaches.rs",
        "the breach finding names `invalidates` as a `draw_edges` item: an item to send, not a tool to call",
        &[("invalidates", 1)],
    ),
    (
        "checks/src/gaps/prohibitions_in_prose.rs",
        "the prohibition finding names `constrains` as a `draw_edges` item: an item to send, not a tool to call",
        &[("constrains", 1)],
    ),
    (
        "checks/src/gaps/budget.rs",
        "`depends_on` named as a `draw_edges` item in the words on a path budget with no path: an item to send, \
         not a tool to call",
        &[("depends_on", 1)],
    ),
    (
        "checks/src/gaps/quantity_provenance.rs",
        "the word \"are all real answers\", and `constrains` named as a `draw_edges` item: an item to send, \
         not a tool to call",
        &[("answers", 1), ("constrains", 1)],
    ),
    (
        "checks/src/gaps/releases_without_manifest.rs",
        "the word: \"silently answers\"",
        &[("answers", 1)],
    ),
    (
        "checks/src/gaps/repo_know_how.rs",
        "`documents` named as a `draw_edges` item; and `get_skill`, kept and served in a \
         later build, named as the way a convention's steps reach an agent, flo2-core's way said now (the \
         owner's word of 2026-12-12)",
        &[("documents", 1), ("get_skill", 1)],
    ),
    (
        "checks/src/gaps/status_contradictions.rs",
        "the words: \"nothing satisfies it\", \"no capability satisfies it\", \"no passing check verifies \
         it\"",
        &[("satisfies", 2), ("verifies", 1)],
    ),
    (
        "checks/src/gaps/unallocated_components.rs",
        "the word: \"Then allocate what the answer implies\"",
        &[("allocate", 1)],
    ),
    (
        "checks/src/gaps/undeclared_seams.rs",
        "the seam finding names `provides` and `consumes` as `draw_edges` items: items to send, not tools to call",
        &[("consumes", 1), ("provides", 1)],
    ),
    (
        "checks/src/gaps/understated_statuses.rs",
        "the words \"a passing check verifies it\"",
        &[("verifies", 2)],
    ),
    (
        "checks/src/gaps/unit_sweep.rs",
        "the unit finding names `constrains` as a `draw_edges` item, and the word \"two answers\"",
        &[("answers", 1), ("constrains", 1)],
    ),
    (
        "checks/src/gaps/unmotivated_capabilities.rs",
        "the word: \"satisfies no requirement\"",
        &[("satisfies", 1)],
    ),
    (
        "checks/src/gaps/unresolved_drift.rs",
        "the drift finding names `deploy_to` as a `draw_edges` item: an item to send, not a tool to call",
        &[("deploy_to", 1)],
    ),
    (
        "checks/src/gaps/unsatisfied_requirements.rs",
        "the word: \"Nothing satisfies requirement\", \"nothing satisfies it\"",
        &[("satisfies", 2)],
    ),
    (
        "checks/src/gaps/unverified_capabilities.rs",
        "the word: \"Nothing verifies\"",
        &[("verifies", 1)],
    ),
    (
        "checks/src/gaps/unverified_published_contracts.rs",
        "the word: \"no passing check verifies it\"",
        &[("verifies", 1)],
    ),
    (
        "checks/src/reports/closure.rs",
        "the word, in why a requirement is not traced for the design: \"'<capability>' satisfies it\", three \
         times, and \"no capability satisfies it\"",
        &[("satisfies", 4)],
    ),
    (
        "checks/src/reports/graph_report/markdown.rs",
        "words of the document: the trajectory's lowest band (`frontier`) and what a delivered requirement's thread \
         holds (`satisfies`)",
        &[("frontier", 2), ("satisfies", 1)],
    ),
    (
        "checks/src/reports/graph_report/maturity.rs",
        "words of the reading: the lowest band (`frontier`) and the two ends of an interface (`provides`, \
         `consumes`)",
        &[("consumes", 1), ("frontier", 2), ("provides", 1)],
    ),
    (
        "checks/src/reports/loop_status.rs",
        "`answers` and `invalidates`, drawn as `draw_edges` items, as the words say, and `add_change_event`'s \
         argument `answers`; `confirmation_ledger`, the key reflow2 gives the section, in `not_computed`",
        &[
            ("answers", 3),
            ("confirmation_ledger", 2),
            ("invalidates", 2),
        ],
    ),
    (
        "checks/src/reports/loop_status/open_increments.rs",
        "a word of an empty increment's line: how many epochs it `precedes`",
        &[("precedes", 1)],
    ),
    (
        "checks/src/reports/loop_status/owed.rs",
        "the relation a record rests on a kept output through, as reflow2 names it (`via`)",
        &[("depends_on", 1), ("documents", 1)],
    ),
    (
        "checks/src/reports/propagate/redo.rs",
        "the word, in the redo list's reasons (\"{id} documents it\", \"it documents {id}\")",
        &[("documents", 2)],
    ),
    (
        "checks/src/reports/propagate/walk.rs",
        "an arrival's reason names `require_resource` as a `draw_edges` item: an item to send, not a tool to \
         call",
        &[("require_resource", 1)],
    ),
    (
        "schema/src/hints.rs",
        "the word: \"a check verifies only ...\"",
        &[("verifies", 2)],
    ),
    (
        "host/src/session.rs",
        "the metadata key `reflow2/writes_for`",
        &[("writes_for", 1)],
    ),
    (
        "kinds/src/change_event.rs",
        "`add_change_event`'s argument `answers`, and the word",
        &[("answers", 5)],
    ),
    (
        "kinds/src/common/credit.rs",
        "the metadata key `reflow2/writes_for`, and the name of what it fills",
        &[("writes_for", 3)],
    ),
    (
        "kinds/src/constraint.rs",
        "`add_constraint`'s argument `constrains`",
        &[("constrains", 1)],
    ),
    (
        "kinds/src/decision/add.rs",
        "the word \"answers\"",
        &[("answers", 1)],
    ),
    (
        "kinds/src/epoch/close.rs",
        "the word, in the close's record: \"as req:... provides\"; and `schedule_for` named as a `draw_edges` item, \
         which moves an item still owed in an increment that arrived: an item to send, not a tool to call",
        &[("provides", 1), ("schedule_for", 1)],
    ),
    (
        "kinds/src/epoch/plan.rs",
        "`schedule_for` named as a `draw_edges` item, in the two refusals of steps that say what does the work \
         instead (an item still owed in an increment that arrived, a claim whose modality is to change): an item to \
         send, not a tool to call",
        &[("schedule_for", 2)],
    ),
    (
        "kinds/src/interface.rs",
        "a side that is not there may be drawn later with a `draw_edges` item `provides` or `consumes`: items to \
         send, not tools to call",
        &[("consumes", 1), ("provides", 1)],
    ),
    (
        "kinds/src/question.rs",
        "`answers`, drawn as a `draw_edges` item, as the words say",
        &[("answers", 1)],
    ),
    (
        "kinds/src/typed_links/draw.rs",
        "the typed link tools `draw_edges` runs, which an item names (in `RUNS` and the table that runs them): an \
         item to send, not a tool to call",
        &[
            ("allocate", 2),
            ("answers", 2),
            ("calibrated_against", 2),
            ("complies_with", 2),
            ("constrains", 2),
            ("consumes", 2),
            ("contain_component", 2),
            ("contains", 2),
            ("decomposes", 2),
            ("depends_on", 2),
            ("deploy_to", 2),
            ("documents", 2),
            ("imposes", 2),
            ("invalidates", 2),
            ("move_component", 2),
            ("operates_in", 2),
            ("owned_by", 2),
            ("part_of_flow", 2),
            ("performed_in", 2),
            ("pin_at_epoch", 2),
            ("precedes", 2),
            ("provides", 2),
            ("release_includes", 2),
            ("require_resource", 2),
            ("satisfies", 2),
            ("schedule_for", 2),
            ("violates_rule", 2),
        ],
    ),
    (
        "kinds/src/typed_links/schedule.rs",
        "`schedule_for` named as a `draw_edges` item, in the refusal of `scheduled_for` naming a record that is \
         no increment, which says how a release is scheduled for: an item to send, not a tool to call",
        &[("schedule_for", 1)],
    ),
    (
        "kinds/src/typed_links/link_tools.rs",
        "the item a refusal says to send again, in `draw_edges` (`as_an_item`), and the tool `owners_word` names in \
         its refusal, which `as_an_item` turns into the item",
        &[("owned_by", 2)],
    ),
    (
        "kinds/src/typed_links/spine.rs",
        "reflow2's name for what refuses a component containing itself (`Component.move_component`): the item, not \
         a tool to call",
        &[("move_component", 1)],
    ),
    (
        "kinds/src/typed_links/signature.rs",
        "the metadata key `reflow2/writes_for`",
        &[("writes_for", 1)],
    ),
    (
        "kinds/src/verification.rs",
        "`add_verification`'s argument `verifies`",
        &[("verifies", 1)],
    ),
    (
        "search/src/index.rs",
        "the index's count of documents, in its debug print",
        &[("documents", 1)],
    ),
    (
        "tools/src/answer.rs",
        "the sentence beside every reply names each only while it is served (`sentence`)",
        &[("get_instructions", 2), ("get_skill", 2)],
    ),
    (
        "tools/src/functions.rs",
        "the line a write's reply holds for a function built with no requirement names `satisfies` as a \
         `draw_edges` item: an item to send, not a tool to call",
        &[("satisfies", 1)],
    ),
    (
        "tools/src/on_exchange.rs",
        "the word: \"your design contains everything\"",
        &[("contains", 1)],
    ),
    (
        "tools/src/on_kinds/change_event.rs",
        "`add_change_event`'s argument `answers`",
        &[("answers", 1)],
    ),
    (
        "tools/src/on_kinds/project_start.rs",
        "`satisfies`, `contains` and `complies_with`, drawn as `draw_edges` items, as the words say",
        &[("complies_with", 1), ("contains", 1), ("satisfies", 1)],
    ),
    (
        "tools/src/on_kinds/question.rs",
        "`answers`, drawn as a `draw_edges` item, as the words say",
        &[("answers", 1)],
    ),
    (
        "tools/src/on_kinds/verification.rs",
        "the reply's field `verifies`, as reflow2 names it",
        &[("verifies", 1)],
    ),
    (
        "tools/src/on_checks/gaps.rs",
        "`gap_to_prompt`'s argument `answers`, the agent's answers to its prompts",
        &[("answers", 1)],
    ),
    (
        "tools/src/on_the_rest.rs",
        "said only while it is served (`not_served`)",
        &[("find_tools", 3)],
    ),
    (
        "tools/src/with_no_module.rs",
        "the sentence a write's reply holds for a function no module delivers names `allocate` as a `draw_edges` \
         item: an item to send, not a tool to call",
        &[("allocate", 1)],
    ),
    (
        "tools/src/writers.rs",
        "reflow2's map of which kept tool writes which record type: a tool is named from it only while it is \
         served",
        &[("external_dependency", 1)],
    ),
];

/// Files not read for names: what they hold is read where it is served.
const NOT_READ: &[(&str, &str)] = &[
    (
        "tools/src/list.rs",
        "its `EDITS` hold reflow2's words beside flo2-core's; the descriptions served from them are read below",
    ),
    (
        "tools/src/link_tools.rs",
        "its `EDITS` hold reflow2's words beside flo2-core's; the descriptions a `draw_edges` item is checked \
         against are read below",
    ),
];

/// Where reflow2's words name a kept tool that flo2-core leaves out until the tool is served (interface 10, rule 7).
/// Once the tool is served, its words go back in and the entry comes out.
const PENDING: &[(&str, &str)] = &[
    // The eight tools kept since 2026-12-14: where reflow2's words point to one, they are said otherwise or left
    // out until it is served. None waits now: the last, `close_increment` in `kinds/src/epoch.rs`, is served and
    // the three sentences that name it there are reflow2's again.
];

/// The names among the 200 that flo2-core does not keep and that a served description uses as a word or as an
/// argument: why, then each tool whose description holds it and how many times.
const WORDS_IN_DESCRIPTIONS: &[(&str, &str, Counted)] = &[
    (
        "answers",
        "the argument of `add_change_event` and `gap_to_prompt`, and the word",
        &[
            ("add_capability", 1),
            ("add_change_event", 2),
            ("add_component", 1),
            ("add_decision", 1),
            ("answer_question", 1),
            ("close_increment", 1),
            ("coverage_report", 1),
            ("describe_schema", 1),
            ("gap_to_prompt", 5),
            ("loop_status", 1),
            ("review_relations", 1),
        ],
    ),
    (
        "constrains",
        "`add_constraint`'s argument; and in `set_interface_spec`, the `draw_edges` item that points a constraint \
         at an interface",
        &[("add_constraint", 2), ("set_interface_spec", 1)],
    ),
    (
        "contains",
        "in `add_component`, the `draw_edges` item that nests one part in another",
        &[("add_component", 1)],
    ),
    (
        "documents",
        "the word",
        &[
            ("add_artifact", 1),
            ("add_constraint", 2),
            ("add_decision", 1),
            ("add_requirement", 2),
            ("governed_by", 1),
        ],
    ),
    ("mirrors", "the word", &[("gap_to_prompt", 1)]),
    (
        "satisfies",
        "`add_capability`'s argument, and the word",
        &[("add_capability", 1), ("send_to_design", 2)],
    ),
    (
        "verifies",
        "`add_verification`'s argument, and the word",
        &[("add_capability", 1), ("add_verification", 3)],
    ),
];

/// The names among the 200 the skill texts name in backquotes that are neither served nor a `draw_edges` item: the
/// name; why, which for a kept tool is the step that serves it; and each text that names it, with how many times.
/// A kept tool comes out once it is served. Of the kept tools still to come, `mint_seat` (build 6, step 5),
/// `claim_region` and `release_claim` (build 7) are named by no text.
const IN_THE_TEXTS: &[(&str, &str, Counted)] = &[
    (
        "get_skill",
        "kept, served from build 6, step 3",
        &[
            ("AGENTS.md", 2),
            ("POINTER.md", 1),
            ("adopt", 1),
            ("capture-session", 1),
            ("jot", 1),
            ("link-artifacts", 1),
        ],
    ),
    (
        "get_instructions",
        "kept, served from build 6, step 3",
        &[("POINTER.md", 1), ("adopt", 1), ("genesis", 1)],
    ),
    (
        "find_tools",
        "kept, served from build 6, step 5",
        &[("AGENTS.md", 1), ("capture-session", 1)],
    ),
    (
        "external_dependency",
        "kept, served from build 8",
        &[("adopt", 1), ("hub", 3)],
    ),
    (
        "upstream_status",
        "kept, served from build 8",
        &[("hub", 5), ("root-cause", 2)],
    ),
    (
        "verifies",
        "`add_verification`'s argument, which names what a check verifies, not a tool (the skill text changes, \
         section 1)",
        &[
            ("AGENTS.md", 1),
            ("adopt", 1),
            ("detect-and-ask", 2),
            ("optimize", 1),
            ("where-does-it-go", 1),
        ],
    ),
];

fn reflow2s_names() -> BTreeSet<String> {
    let file: Value = serde_json::from_str(REFLOW2_TOOL_NAMES).unwrap();
    file["names"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n.as_str().unwrap().to_string())
        .collect()
}

fn kept() -> BTreeSet<String> {
    tools::list::captured()
        .iter()
        .map(|e| e.name.clone())
        .collect()
}

fn served(name: &str) -> bool {
    tools::served::find(name).is_some()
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

/// Each string literal in `src`, as its value, outside comments and outside code marked `#[cfg(test)]`.
fn literals(src: &str) -> Vec<String> {
    let b = src.as_bytes();
    let mut out = Vec::new();
    let (mut i, mut depth) = (0usize, 0usize);
    let mut skipping_from: Option<usize> = None;
    let mut test_marked = false;
    while i < b.len() {
        let rest = &src[i..];
        if rest.starts_with("//") {
            i += rest.find('\n').unwrap_or(rest.len());
            continue;
        }
        if rest.starts_with("/*") {
            let mut level = 1;
            i += 2;
            while level > 0 {
                if src[i..].starts_with("/*") {
                    level += 1;
                    i += 2;
                } else if src[i..].starts_with("*/") {
                    level -= 1;
                    i += 2;
                } else {
                    i += src[i..].chars().next().unwrap().len_utf8();
                }
            }
            continue;
        }
        if rest.starts_with("#[cfg(test)]") {
            test_marked = true;
            i += "#[cfg(test)]".len();
            continue;
        }
        let after_a_name = i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
        if !after_a_name && (rest.starts_with('r') || rest.starts_with("br")) {
            let start = if rest.starts_with("br") { i + 2 } else { i + 1 };
            let hashes = b[start..].iter().take_while(|&&h| h == b'#').count();
            if b.get(start + hashes) == Some(&b'"') {
                let open = start + hashes + 1;
                let close = format!("\"{}", "#".repeat(hashes));
                let end = open + src[open..].find(&close).expect("a raw string is closed");
                if skipping_from.is_none() {
                    out.push(src[open..end].to_string());
                }
                i = end + close.len();
                continue;
            }
        }
        match b[i] {
            b'"' => {
                let mut j = i + 1;
                let mut text = String::new();
                while b[j] != b'"' {
                    if b[j] == b'\\' {
                        match b[j + 1] {
                            b'\n' | b'\r' => {
                                j += 1;
                                while b[j].is_ascii_whitespace() {
                                    j += 1;
                                }
                            }
                            b'n' => {
                                text.push('\n');
                                j += 2;
                            }
                            b't' => {
                                text.push('\t');
                                j += 2;
                            }
                            other => {
                                text.push(other as char);
                                j += 2;
                            }
                        }
                        continue;
                    }
                    let c = src[j..].chars().next().unwrap();
                    text.push(c);
                    j += c.len_utf8();
                }
                if skipping_from.is_none() {
                    out.push(text);
                }
                i = j + 1;
            }
            b'\'' => {
                // A character, or a lifetime.
                if b[i + 1] == b'\\' {
                    i += 3 + src[i + 3..].find('\'').expect("a character is closed") + 1;
                } else {
                    let c = src[i + 1..].chars().next().unwrap();
                    if src[i + 1 + c.len_utf8()..].starts_with('\'') {
                        i += 1 + c.len_utf8() + 1;
                    } else {
                        i += 1;
                    }
                }
            }
            b'{' => {
                depth += 1;
                if test_marked && skipping_from.is_none() {
                    skipping_from = Some(depth - 1);
                }
                test_marked = false;
                i += 1;
            }
            b'}' => {
                depth -= 1;
                if skipping_from == Some(depth) {
                    skipping_from = None;
                }
                i += 1;
            }
            b';' => {
                test_marked = false;
                i += 1;
            }
            _ => i += rest.chars().next().unwrap().len_utf8(),
        }
    }
    out
}

/// The modules a file declares for tests only (`#[cfg(test)] mod name;`), as the files that hold them.
fn test_only_modules(file: &Path, src: &str) -> Vec<PathBuf> {
    let folder = match file.file_stem().and_then(|s| s.to_str()) {
        Some("lib" | "main" | "mod") => file.parent().unwrap().to_path_buf(),
        Some(stem) => file.parent().unwrap().join(stem),
        None => return Vec::new(),
    };
    src.match_indices("#[cfg(test)]")
        .filter_map(|(at, mark)| {
            let rest = src[at + mark.len()..].trim_start();
            let rest = rest
                .strip_prefix("pub(crate) ")
                .or_else(|| rest.strip_prefix("pub "))
                .unwrap_or(rest);
            let name = rest.strip_prefix("mod ")?.split(';').next()?.trim();
            (name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).then(|| {
                [
                    folder.join(format!("{name}.rs")),
                    folder.join(name).join("mod.rs"),
                ]
            })
        })
        .flatten()
        .collect()
}

/// Each `.rs` file in every crate's `src`, by its path from `crates/`, less the modules kept for tests.
fn sources() -> BTreeMap<String, String> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = BTreeMap::new();
    let mut tests_only = BTreeSet::new();
    let mut folders: Vec<PathBuf> = std::fs::read_dir(&crates)
        .unwrap()
        .map(|e| e.unwrap().path().join("src"))
        .filter(|p| p.is_dir())
        .collect();
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                tests_only.extend(test_only_modules(&path, &text));
                files.insert(path, text);
            }
        }
    }
    files
        .into_iter()
        .filter(|(path, _)| !tests_only.contains(path))
        .map(|(path, text)| {
            let relative = path.strip_prefix(&crates).unwrap();
            (relative.to_string_lossy().replace('\\', "/"), text)
        })
        .collect()
}

#[test]
fn the_literal_reader_reads_what_the_compiler_reads() {
    let src = r####"
        // "in a comment"
        /* "in /* a nested */ block" */
        let a = "plain \"quoted\" \
                 joined";
        let b = r#"raw "with" quotes"#;
        let c = '"';
        let d: &'static str = "after a lifetime";
        #[cfg(test)]
        mod tests { fn t() { let e = "in a test"; } }
        let f = "after the tests";
    "####;
    assert_eq!(
        literals(src),
        [
            "plain \"quoted\" joined",
            "raw \"with\" quotes",
            "after a lifetime",
            "after the tests"
        ]
    );
}

#[test]
fn the_names_are_reflow2s_200_and_hold_the_66() {
    let names = reflow2s_names();
    assert_eq!(names.len(), 200);
    let missing: Vec<String> = kept().difference(&names).cloned().collect();
    assert!(missing.is_empty(), "kept but not reflow2's: {missing:?}");
}

#[test]
fn no_reply_points_to_a_tool_that_is_not_served() {
    let unserved: Vec<String> = reflow2s_names()
        .into_iter()
        .filter(|n| !served(n))
        .collect();
    let mut found: BTreeMap<(String, String), usize> = BTreeMap::new();
    for (file, src) in sources() {
        if NOT_READ.iter().any(|(f, _)| *f == file) {
            continue;
        }
        for text in literals(&src) {
            for name in &unserved {
                let n = times(&text, name);
                if n > 0 {
                    *found.entry((file.clone(), name.clone())).or_default() += n;
                }
            }
        }
    }
    let allowed: BTreeMap<(String, String), usize> = ALLOWED
        .iter()
        .flat_map(|(file, _, names)| {
            names
                .iter()
                .map(move |(name, n)| ((file.to_string(), name.to_string()), *n))
        })
        .collect();
    let mut wrong = Vec::new();
    for ((file, name), n) in &found {
        match allowed.get(&(file.clone(), name.clone())) {
            None => wrong.push(format!(
                "{file} names `{name}` {n} time(s), a tool that is not served: leave it out until it is \
                 (interface 10, rule 7), or, if it is a word or said only while the tool is served, list it in \
                 ALLOWED with why"
            )),
            Some(m) if m != n => wrong.push(format!(
                "{file} names `{name}` {n} time(s), and ALLOWED says {m}: judge the change"
            )),
            Some(_) => {}
        }
    }
    for ((file, name), m) in &allowed {
        if !found.contains_key(&(file.clone(), name.clone())) {
            wrong.push(format!(
                "ALLOWED lists `{name}` {m} time(s) in {file}, which names it no more (or it is served now): take \
                 the entry out"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn what_is_left_out_until_served_is_put_back_once_it_is() {
    let kept = kept();
    let files = sources();
    for (file, tool) in PENDING {
        assert!(files.contains_key(*file), "{file} is not a source file");
        assert!(kept.contains(*tool), "`{tool}` is not one of the 74");
        assert!(
            !served(tool),
            "`{tool}` is served now: put back reflow2's words naming it in {file}, and take the entry out of \
             PENDING"
        );
    }
}

/// Every description an entry carries, as served: its own and each among its arguments.
fn descriptions(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Object(map) => {
            for (key, value) in map {
                match value {
                    Value::String(text) if key == "description" => out.push(text.clone()),
                    other => descriptions(other, out),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|i| descriptions(i, out)),
        _ => {}
    }
}

#[test]
fn no_description_names_a_tool_flo2_core_does_not_keep() {
    let kept = kept();
    let not_kept: Vec<String> = reflow2s_names()
        .into_iter()
        .filter(|n| !kept.contains(n))
        .collect();
    let mut found: BTreeMap<(String, String), usize> = BTreeMap::new();
    for entry in tools::list::captured() {
        let mut texts = Vec::new();
        descriptions(&entry.as_served(), &mut texts);
        for text in &texts {
            for name in &not_kept {
                let n = times(text, name);
                if n > 0 {
                    *found.entry((entry.name.clone(), name.clone())).or_default() += n;
                }
            }
        }
    }
    let words: BTreeMap<(String, String), usize> = WORDS_IN_DESCRIPTIONS
        .iter()
        .flat_map(|(name, _, tools)| {
            tools
                .iter()
                .map(move |(tool, n)| ((tool.to_string(), name.to_string()), *n))
        })
        .collect();
    let mut wrong = Vec::new();
    for ((tool, name), n) in &found {
        if words.get(&(tool.clone(), name.clone())) != Some(n) {
            wrong.push(format!(
                "`{tool}`'s description names `{name}` {n} time(s), a tool flo2-core does not keep: edit it in \
                 tools::list::EDITS (interface 10, section 8), or, if it is a word or an argument, list it in \
                 WORDS_IN_DESCRIPTIONS"
            ));
        }
    }
    for ((tool, name), m) in &words {
        if !found.contains_key(&(tool.clone(), name.clone())) {
            wrong.push(format!(
                "WORDS_IN_DESCRIPTIONS lists `{name}` {m} time(s) in `{tool}`'s description, which names it no \
                 more: take it out"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn no_item_description_names_a_tool_draw_edges_cannot_reach() {
    // A refusal of a `draw_edges` item quotes the description of what was wrong. It may name a kept tool, as the
    // served list does, and a typed link tool `draw_edges` runs, which is what an item names; no other.
    let kept = kept();
    let runs = kinds::typed_links::draw::RUNS;
    let mut wrong = Vec::new();
    for tool in tools::link_tools::link_tools() {
        let mut texts = Vec::new();
        descriptions(&Value::Object(tool.input_schema.clone()), &mut texts);
        for text in &texts {
            for name in reflow2s_names() {
                if times(text, &name) > 0 && !kept.contains(&name) && !runs.contains(&name.as_str())
                {
                    wrong.push(format!(
                        "`{}`'s arguments, as a `draw_edges` item, name `{name}`: edit it in tools::link_tools",
                        tool.name
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Each text `skills` holds, by its name: the sixteen skills, the opening instructions and the pointer.
fn skill_texts() -> Vec<(String, &'static str)> {
    skills::NAMES
        .iter()
        .map(|n| {
            let skill = skills::find(n).unwrap_or_else(|| panic!("skills holds no text for {n}"));
            ((*n).to_string(), skill.body)
        })
        .chain([
            ("AGENTS.md".to_string(), skills::INSTRUCTIONS),
            ("POINTER.md".to_string(), skills::POINTER),
        ])
        .collect()
}

/// Each word in a backquoted span of `text`, a span read within its line, as `skills`' build check reads them.
fn backquoted_words(text: &str) -> Vec<&str> {
    text.lines()
        .flat_map(|line| line.split('`').skip(1).step_by(2))
        .flat_map(|span| span.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')))
        .filter(|w| !w.is_empty())
        .collect()
}

#[test]
fn no_skill_text_names_a_tool_that_is_not_served_unless_listed_by_name() {
    let names = reflow2s_names();
    let kept = kept();
    let runs = kinds::typed_links::draw::RUNS;
    let mut found: BTreeMap<(String, String), usize> = BTreeMap::new();
    for (text_name, text) in skill_texts() {
        for word in backquoted_words(text) {
            if names.contains(word) && !served(word) && !runs.contains(&word) {
                *found
                    .entry((word.to_string(), text_name.clone()))
                    .or_default() += 1;
            }
        }
    }
    let listed: BTreeMap<(String, String), usize> = IN_THE_TEXTS
        .iter()
        .flat_map(|(name, _, texts)| {
            texts
                .iter()
                .map(move |(text, n)| ((name.to_string(), text.to_string()), *n))
        })
        .collect();
    let mut wrong = Vec::new();
    for ((name, text), n) in &found {
        match listed.get(&(name.clone(), text.clone())) {
            None => wrong.push(format!(
                "the text {text} names `{name}` {n} time(s), a tool that is not served and not a `draw_edges` item: \
                 change the text through docs/skill-text-changes.md, or, if it is a kept tool still to come or an \
                 argument, list it in IN_THE_TEXTS with why"
            )),
            Some(m) if m != n => wrong.push(format!(
                "the text {text} names `{name}` {n} time(s), and IN_THE_TEXTS says {m}: judge the change"
            )),
            Some(_) => {}
        }
    }
    for ((name, text), m) in &listed {
        if !found.contains_key(&(name.clone(), text.clone())) {
            wrong.push(format!(
                "IN_THE_TEXTS lists `{name}` {m} time(s) in the text {text}, which names it no more, or it is served \
                 now: take the entry out"
            ));
        }
    }
    for (name, why, _) in IN_THE_TEXTS {
        assert!(
            names.contains(*name),
            "`{name}` is not one of reflow2's tool names"
        );
        if kept.contains(*name) {
            assert!(
                why.starts_with("kept, served from build "),
                "`{name}` is a kept tool: say the step that serves it"
            );
        } else {
            assert!(
                why.contains("argument"),
                "`{name}` is not kept: it may stand only as an argument's name"
            );
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_texts_are_read_for_backquoted_words() {
    assert_eq!(
        backquoted_words(
            "Call `get_node` then `get_skill root-cause`; add_flow is bare.\n```text\nx\n```\n"
        ),
        ["get_node", "get_skill", "root", "cause", "text"]
    );
    assert_eq!(skill_texts().len(), 18);
}
