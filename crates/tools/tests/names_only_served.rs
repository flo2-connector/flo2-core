//! No reply points to a tool that is not served, and no description names a tool flo2-core does not keep
//! (interface 10, rule 7 and sections 8 and 10; the owner's word of 2026-12-09).
//!
//! reflow2 0.105.0 serves 200 tools, whose names `captured/reflow2_tool_names.json` holds. flo2-core keeps 76 and
//! serves them build by build. Two things are read here:
//!
//! - Every string literal in the crates' own code (comments and test modules left out), for a name among the 200
//!   that is not served. Each one found must be listed in `ALLOWED` with how many times it is found and why it is
//!   not a pointer to a missing tool: a word or an argument that shares a tool's name, or a name said only while
//!   its tool is served. A new one fails until it is judged.
//! - Every description the tool list carries, in a hub's form, which adds the words of `member` (since build 6,
//!   step 6), for a name among the 200 that flo2-core does not keep. Until all 74 were served (build 8, step 2),
//!   a kept tool that was not served yet stayed named there, as reflow2 names it.
//!
//! Where reflow2's words name a kept tool that is left out until it is served, `PENDING` says where, and fails once
//! the tool is served, so that reflow2's words are put back.
//!
//! A third thing is read since step 2 of build 6: the twenty skill texts, the opening instructions and the pointer
//! `skills` holds (interface 16, rule 3). Every backquoted name among the 200 in them is a tool served, a name
//! `draw_edges` takes as an item, or one listed by name in `IN_THE_TEXTS`: a kept tool still to be served, with the
//! step that serves it, or an argument's name. Each is listed with how many times each text names it.
//!
//! A fourth, since 2026-12-22: no text flo2-core can send names a skill of reflow2's 36 that `get_skill` does not
//! serve, nor the slash command of one. Every text is read for it: the entry of each tool and of each `draw_edges`
//! item as served, the skill texts, the opening instructions and the pointer, the schema as `describe_schema`
//! gives it, and every string in the crates' code. How a skill's name is told from a plain word is said at
//! [`skills_named`]; each word that reads as a skill's name and is none is listed in `NOT_A_SKILL` with why.
//!
//! A fifth, since the same day: every description of the schema's as `describe_schema` can send it (a type's own
//! words, each property's, a link's) names no tool among the 200 that is not served. A name that is a word there, or
//! a `draw_edges` item, is listed in `WORDS_IN_THE_SCHEMA` with why.
//!
//! A sixth, since 2026-12-23: flo2-core calls itself flo2-core (the owner's word of 2026-12-22). No text it can send
//! calls the program reflow2: the texts of the fourth, and the sections of the opening instructions, the help of the
//! command line, the two plugins, the container's entry, the installer and build-gate's script. The name may stand in a
//! sentence about reflow2 itself, listed in `ABOUT_REFLOW2` with why, or in a name another program reads, listed in
//! `READ_BY_PROGRAMS`; an entry no text holds any more fails.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[path = "../../host/tests/shared/the_modules.rs"]
#[allow(dead_code)]
mod the_modules;

use serde_json::Value;

const REFLOW2_TOOL_NAMES: &str = include_str!("captured/reflow2_tool_names.json");

/// Calls reflow2 0.105.0 answered about its skills: its refusal of a name it does not have lists all 36.
const REFLOW2_ON_ITS_SKILLS: &str = include_str!("captured/skills_and_instructions.json");

/// Names, each with how many times it is found.
type Counted = &'static [(&'static str, usize)];

/// The names among the 200 found in the crates' code where no tool is pointed to, file by file: why, then each
/// name and how many times it is found.
const ALLOWED: &[(&str, &str, Counted)] = &[
    (
        "calc/src/temperature.rs",
        "the word, of what a calculation gives, in the calculator's module, which knows no tool",
        &[("answers", 1)],
    ),
    (
        "checks/src/reasoning/says.rs",
        "the word: a source too weakly graded \"to check a citation against, so what it documents reads no stronger than \
         unverified\"",
        &[("documents", 1)],
    ),
    (
        "sysml/src/links.rs",
        "`allocate`, the word SysML has for giving a thing to a part, in the text a design is written out as",
        &[("allocate", 2)],
    ),
    (
        "tools/src/beliefs.rs",
        "`depends_on` named as a `draw_edges` item, for the link to what a record rests on now: an item to send, not a tool to call",
        &[("depends_on", 1)],
    ),
    (
        "tools/src/not_said_of_requirements.rs",
        "`decomposes` named as a `draw_edges` item, for the links to the need a requirement serves and to the whole it is a \
         piece of, and `verifies`, the argument of \
         `add_verification`: an item and an argument to send, not tools to call",
        &[("decomposes", 2), ("verifies", 1)],
    ),
    (
        "tools/src/named_in_text.rs",
        "`answers`, the argument of `add_change_event`: an argument to send, not a tool to call",
        &[("answers", 2)],
    ),
    (
        "tools/src/numbers_with_no_origin.rs",
        "`depends_on` named as a `draw_edges` item, for the link to where a number is from: an item to send, not a tool to call",
        &[("depends_on", 1)],
    ),
    (
        "tools/src/on_planning/sooner.rs",
        "`depends_on` named as a `draw_edges` item where no need is recorded: an item to send, not a tool to call",
        &[("depends_on", 1)],
    ),
    (
        "tools/src/on_checks/reasoning_report/page.rs",
        "the word: a size \"below the least this read answers\"",
        &[("answers", 1)],
    ),
    (
        "checks/src/defects/orphan_node.rs",
        "the words: a component \"provides and consumes no interface\"; a provenance record \"documents no part of the \
         design\"",
        &[("consumes", 1), ("documents", 1), ("provides", 1)],
    ),
    (
        "tools/src/may_belong_lower.rs",
        "the word: \"a function here that satisfies it\", and \"everything that satisfies it\"",
        &[("satisfies", 2)],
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
        "`documents` named as a `draw_edges` item",
        &[("documents", 1)],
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
        "checks/src/reasoning/debt.rs",
        "the word: \"no pinned source documents\" a result",
        &[("documents", 1)],
    ),
    (
        "checks/src/reasoning/intent.rs",
        "the word, in how a function reads as wanted: \"it satisfies no requirement\"",
        &[("satisfies", 1)],
    ),
    (
        "checks/src/reasoning/objections.rs",
        "the word: \"no pinned source documents it\"",
        &[("documents", 1)],
    ),
    (
        "checks/src/reasoning/own.rs",
        "the word, in how a measured finding reads: \"nothing invalidates it\"",
        &[("invalidates", 2)],
    ),
    (
        "checks/src/reasoning/proof.rs",
        "the word: \"no pinned source documents them\"",
        &[("documents", 1)],
    ),
    (
        "checks/src/reasoning/sources.rs",
        "the word: \"no pinned source documents\" a result, or it",
        &[("documents", 2)],
    ),
    (
        "checks/src/reasoning/statement.rs",
        "the word: how a reply that holds reads",
        &[("answers", 1)],
    ),
    (
        "checks/src/reasoning/step.rs",
        "the word, in how an objection to a step reads: \"nothing answers it\"",
        &[("answers", 1)],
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
         holds (`satisfies`), and what one that is not said to be covered has: \"what satisfies them is built and \
         checked\"",
        &[("frontier", 2), ("satisfies", 2)],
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
        "host/src/door.rs",
        "the word in reflow2's refusal of a host not listed and its log line: \"this server answers only ...\" \
         (host_gate.rs at v0.105.0)",
        &[("answers", 2)],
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
        "planning/src/close.rs",
        "the word, in the close's record: \"as req:... provides\"; and `schedule_for` named as a `draw_edges` item, \
         which moves an item still owed in an increment that arrived: an item to send, not a tool to call",
        &[("provides", 1), ("schedule_for", 1)],
    ),
    (
        "planning/src/plan.rs",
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
        "kinds/src/capability.rs",
        "`add_capability`'s argument `satisfies`, in the refusal of `coverage` sent without it",
        &[("satisfies", 2)],
    ),
    (
        "planning/src/close.rs",
        "the word, and `satisfies` as a `draw_edges` item, where a close is refused for an item whose link does not say \
         how much of it is covered",
        &[("satisfies", 2)],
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
         its refusal, which `as_an_item` turns into the item; and `contains` and `allocate` as items, in the refusal \
         of a part holding what is not a part",
        &[("allocate", 1), ("contains", 1), ("owned_by", 2)],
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
        "tools/src/delivery_standing.rs",
        "the word, and `satisfies`, `decomposes` and `allocate` as `draw_edges` items, in the questions of what a link \
         covers and of which function of a part meets a requirement, and how each answer is written",
        &[("allocate", 1), ("decomposes", 1), ("satisfies", 5)],
    ),
    (
        "tools/src/on_planning/functions.rs",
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
        "tools/src/on_kinds/typed_links.rs",
        "`depends_on` and `satisfies` are `draw_edges` items: the ones whose link may name a claim that argues for it",
        &[("depends_on", 1), ("satisfies", 1)],
    ),
    (
        "tools/src/on_checks/gaps.rs",
        "`gap_to_prompt`'s argument `answers`, the agent's answers to its prompts",
        &[("answers", 1)],
    ),
    (
        "tools/src/writers.rs",
        "`ITEMS`, the link each `draw_edges` item draws, which `find_tools` gives beside a relation: items to send, not \
         tools to call",
        &[
            ("allocate", 1),
            ("answers", 1),
            ("calibrated_against", 1),
            ("complies_with", 1),
            ("constrains", 1),
            ("consumes", 1),
            ("contain_component", 1),
            ("contains", 1),
            ("decomposes", 1),
            ("depends_on", 1),
            ("deploy_to", 1),
            ("documents", 1),
            ("imposes", 1),
            ("invalidates", 1),
            ("move_component", 1),
            ("operates_in", 1),
            ("owned_by", 1),
            ("part_of_flow", 1),
            ("performed_in", 1),
            ("pin_at_epoch", 1),
            ("precedes", 1),
            ("provides", 1),
            ("release_includes", 1),
            ("require_resource", 1),
            ("satisfies", 1),
            ("schedule_for", 1),
            ("violates_rule", 1),
        ],
    ),
    (
        "tools/src/on_checks/page.rs",
        "the word, in a refusal: \"`page` writes a page and answers with what is on it\"",
        &[("answers", 1)],
    ),
    (
        "tools/src/on_planning/steps.rs",
        "the word: \"a function that satisfies all of it\"; and `verifies`, an argument of `add_verification`, which is \
         served: what a step that does not read done is missing, with the call that brings it",
        &[("satisfies", 1), ("verifies", 1)],
    ),
    (
        "tools/src/one_box.rs",
        "`contain_component` and `allocate` are `draw_edges` items of the split a person agrees to: items to send, not tools \
         to call",
        &[("allocate", 1), ("contain_component", 1)],
    ),
    (
        "tools/src/work_elsewhere.rs",
        "`allocate` is a `draw_edges` item, for a function given to the other part too: an item to send, not a tool to call",
        &[("allocate", 1)],
    ),
    (
        "tools/src/works_within.rs",
        "`allocate` is a `draw_edges` item, for a function given to no part: an item to send, not a tool to call; and \
         `provides` is a member of the reply, the interfaces a part provides, and in a sentence what a part does",
        &[("allocate", 1), ("provides", 2)],
    ),
    (
        "tools/src/with_no_module.rs",
        "each of the two sentences a write's reply holds for a function no module delivers names `allocate` as a \
         `draw_edges` item: an item to send, not a tool to call",
        &[("allocate", 2)],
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
    (
        "schema/src/said_otherwise.rs",
        "its `SAID_OTHERWISE` holds reflow2's words beside flo2-core's; the schema's descriptions said from them are \
         read below",
    ),
    (
        "checks/src/reasoning/words.rs",
        "its `REASONING_SAID_OTHERWISE` holds reflow2's words beside flo2-core's, whose own are read below",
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
        "contain_component",
        "the `draw_edges` item that nests one part in another: in `add_component`, and in the words of an item's `tool`",
        &[("add_component", 1), ("draw_edges", 1)],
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
        &[("add_capability", 3), ("send_to_design", 2)],
    ),
    (
        "verifies",
        "`add_verification`'s argument, and the word",
        &[("add_capability", 1), ("add_verification", 3)],
    ),
];

/// The names among the 200 that are not served and that a description of the schema's uses as a word, or as a
/// `draw_edges` item: why, then each place and how many times. A place is a type and the property described, or the
/// part of the type's own words.
const WORDS_IN_THE_SCHEMA: &[(&str, &str, Counted)] = &[
    (
        "answers",
        "the word; and in `ChangeEvent`, `add_change_event`'s argument",
        &[
            ("the link type ANSWERS, its own `hint`", 1),
            ("the link type ANSWERS, note", 1),
            ("the link type OWNED_BY, its own `hint`", 1),
            ("the type Artifact, last_confirmed_at", 1),
            ("the type Capability, distinct_from", 1),
            ("the type ChangeEvent, answered_none", 3),
            ("the type ChangeEvent, subject", 1),
            ("the type Component, distinct_from", 1),
            ("the type Constraint, distinct_from", 1),
            ("the type Constraint, statement_kind", 1),
            ("the type Decision, distinct_from", 1),
            ("the type DesignRule, distinct_from", 1),
            ("the type Requirement, distinct_from", 1),
            ("the type Requirement, statement_kind", 1),
            ("the type Resource, version", 1),
        ],
    ),
    (
        "complies_with",
        "the `draw_edges` item that records a standard checked",
        &[("the type EnvironmentRule, checker", 1)],
    ),
    (
        "constrains",
        "the `draw_edges` item that points a constraint at what spends it",
        &[("the link type CONSTRAINS, basis", 1)],
    ),
    (
        "consumes",
        "the word; and in `Interface`, the `draw_edges` item for the side that uses a boundary",
        &[
            ("the link type CONSUMES, its own `hint`", 1),
            ("the link type REQUIRES_RESOURCE, its own `hint`", 1),
            ("the type Capability, inputs", 1),
            ("the type Interface, its own `discrimination`", 1),
            ("the type Release, its own `hint`", 1),
            ("the type Resource, its own `hint`", 1),
        ],
    ),
    (
        "depends_on",
        "the `draw_edges` item that takes `argued_by`",
        &[
            ("the link type DEPENDS_ON, argued_by", 1),
            ("the link type SATISFIES, argued_by", 1),
        ],
    ),
    (
        "documents",
        "the word",
        &[
            ("the type Artifact, information_credibility", 1),
            ("the type Artifact, source_reliability", 2),
            ("the type ChangeEvent, change_type", 1),
        ],
    ),
    (
        "imposes",
        "the word",
        &[("the link type IMPOSES, its own `hint`", 1)],
    ),
    (
        "invalidates",
        "the word",
        &[("the link type INVALIDATES, note", 1)],
    ),
    (
        "mirrors",
        "the word",
        &[("the link type CONSTRAINS, basis", 1)],
    ),
    (
        "provides",
        "the word; and in `Interface`, the `draw_edges` item for the side that offers a boundary",
        &[
            ("the link type PROVIDES, its own `hint`", 1),
            ("the type Component, its own `discrimination`", 1),
            ("the type Interface, its own `discrimination`", 1),
        ],
    ),
    (
        "satisfies",
        "the word; and in `argued_by`, the `draw_edges` item that takes it",
        &[
            ("the link type COMPLIES_WITH, its own `hint`", 1),
            ("the link type DECOMPOSES, its own `hint`", 1),
            ("the link type DEPENDS_ON, argued_by", 2),
            ("the link type SATISFIES, argued_by", 2),
            ("the type Requirement, lineage", 1),
        ],
    ),
];

/// The names among the 200 the skill texts name in backquotes that are neither served nor a `draw_edges` item: the
/// name; why, which for a kept tool is the step that serves it; and each text that names it, with how many times. A
/// kept tool comes out once it is served: `get_skill` and `get_instructions` came out with build 6, step 3, and
/// `find_tools` with step 5, which serve them; `external_dependency` and `upstream_status`, which three texts name,
/// with build 8, step 2, the last. `claim_region` and `release_claim`, served since build 7, step 6, are named by no
/// text.
const IN_THE_TEXTS: &[(&str, &str, Counted)] = &[(
    "verifies",
    "`add_verification`'s argument, which names what a check verifies, not a tool (the skill text changes, \
         section 1)",
    &[
        ("AGENTS.md", 1),
        ("adopt", 1),
        ("design-a-phenomenon", 1),
        ("design-a-proof", 1),
        ("detect-and-ask", 2),
        ("optimize", 1),
        ("where-does-it-go", 1),
    ],
)];

/// The slash commands reflow2 serves a skill by that are not the skill's own name, for the skills flo2-core does not
/// serve (`COMMAND_ALIASES` in reflow2 0.105.0's `skills.rs`): sending a person to one sends them to that skill.
const COMMANDS_OF_SKILLS_NOT_SERVED: &[(&str, &str)] = &[
    ("health", "check-health"),
    ("kpp", "kpp-proposal"),
    ("rules", "governance-proposal"),
    ("taxonomy", "establish-taxonomy"),
    ("triage", "triage-feedback"),
    ("what-is-this", "help"),
];

/// Where a word reads as the name of a skill not served and is none: the place, why, then each name and how many
/// times it is found there.
const NOT_A_SKILL: &[(&str, &str, Counted)] = &[
    (
        "the code tools/src/may_belong_lower.rs",
        "the field `why` of a row of `may_belong_lower`, which its note says is a sign",
        &[("why", 1)],
    ),
    (
        "the code tools/src/on_checks/reasoning_report/said_once.rs",
        "the field `why` of a premise's row, which the note on `premise_whys` tells of",
        &[("why", 2)],
    ),
    (
        "the code checks/src/defects/untriaged_report.rs",
        "the work: \"it was never triaged (run the triage, and draw the edge as part of it)\" says to triage the \
         report, and how",
        &[("triage", 1)],
    ),
    (
        "the text design-a-proof",
        "the field `why` of a premise's row in `reasoning_report`, which the text says how to read",
        &[("why", 1)],
    ),
    (
        "the tool graph_report",
        "a value of its argument `page`: `rules`, the list of the rules that hold",
        &[("rules", 1)],
    ),
    (
        "the tool add_constraint",
        "a value of its argument `category`: `kpp`, a key performance parameter",
        &[("kpp", 3)],
    ),
    (
        "the type Constraint",
        "a value of its property `category`: `kpp`, a key performance parameter",
        &[("kpp", 2)],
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
    tools::served_tool(name).is_some()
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

/// The modules a file declares for tests only (`#[cfg(test)] mod name;`), as what holds them: the file of each, and the
/// folder of the modules below it.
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
            (name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
                .then(|| [folder.join(format!("{name}.rs")), folder.join(name)])
        })
        .flatten()
        .collect()
}

/// Each `.rs` file in every module's `src`, by its path from the folder that holds the crates, less the modules kept
/// for tests. A shared module is read in the copy cargo keeps of the commit flo2-core is built with.
fn sources() -> BTreeMap<String, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let crates = the_modules::crate_folders(&root);
    let mut files = BTreeMap::new();
    let mut tests_only = BTreeSet::new();
    let mut folders: Vec<PathBuf> = crates.values().map(|folder| folder.join("src")).collect();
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
        .filter(|(path, _)| !path.ancestors().any(|at| tests_only.contains(at)))
        .map(|(path, text)| {
            let (module, place) = crates
                .iter()
                .find_map(|(module, folder)| Some((module, path.strip_prefix(folder).ok()?)))
                .expect("a source file is a module's");
            let place = place.to_string_lossy().replace('\\', "/");
            (format!("{module}/{place}"), text)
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
fn a_module_kept_for_tests_is_left_out_with_the_folder_below_it() {
    let main = "#[cfg(test)]\nmod alone;\nmod door;";
    let held = test_only_modules(Path::new("host/src/main.rs"), main);
    let expected = ["host/src/alone.rs", "host/src/alone"].map(PathBuf::from);
    assert_eq!(held, expected);
    let read: Vec<String> = sources()
        .into_keys()
        .filter(|file| file.starts_with("host/src/alone"))
        .collect();
    assert_eq!(read, Vec::<String>::new());
    assert!(sources().contains_key("host/src/door.rs"));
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
    for (_, ours) in checks::REASONING_SAID_OTHERWISE {
        for name in unserved.iter().filter(|name| times(ours, name) > 0) {
            wrong.push(format!(
                "what is said of a line of reasoning names `{name}`, a tool that is not served: {ours:?}"
            ));
        }
    }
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
        assert!(kept.contains(*tool), "`{tool}` is not one of the 76");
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
    // Each entry in a hub's form, which is the plain form with the words of `member` added (detailed design 11,
    // choice L2): those words are read too.
    for entry in tools::list::captured() {
        let mut texts = Vec::new();
        descriptions(&entry.as_served_on_a_hub(), &mut texts);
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

/// Each text `skills` holds, by its name: the twenty skills, the opening instructions and the pointer.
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
    assert_eq!(skill_texts().len(), 22);
}

/// Every string in `v`, at any depth.
fn strings(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(text) => out.push(text.clone()),
        Value::Array(items) => items.iter().for_each(|i| strings(i, out)),
        Value::Object(map) => map.values().for_each(|i| strings(i, out)),
        _ => {}
    }
}

/// reflow2 0.105.0's 36 skills, as its own refusal lists them.
fn reflow2s_skills() -> BTreeSet<String> {
    let mut texts = Vec::new();
    strings(
        &serde_json::from_str(REFLOW2_ON_ITS_SKILLS).unwrap(),
        &mut texts,
    );
    let listed = texts
        .iter()
        .find_map(|t| t.split_once("This server carries 36: ").map(|(_, l)| l))
        .expect("the capture holds reflow2's refusal of a name it does not have");
    listed.split(", ").map(str::to_string).collect()
}

/// The names of `names` that `text` says as a skill's, in order.
///
/// A name with a dash in it (`impact-check`) is no word of any other sentence, so it is one wherever it stands as a
/// word of its own. A name that is also a plain word (`why`, `help`, `topic`, `feedback`, and the commands `rules`,
/// `health`, `kpp`, `taxonomy`, `triage`) is one only where the words around it say so:
///
/// 1. "skill" or "skills" stands beside it (`` the `why` skill's interviews ``), or beyond other names of a list;
/// 2. it stands in a list with another skill's name ("brainstorm, topic or genesis");
/// 3. `get_skill` stands before it;
/// 4. it is written as a slash command (`/why`), which a slash between two words ("queue/topic") is not;
/// 5. it stands alone in backquotes or in bold, as the texts write a skill's name;
/// 6. "run", "follow", "load", "open", "use" or "call" stands right before it, with or without "the".
fn skills_named(text: &str, names: &BTreeSet<String>, all: &BTreeSet<String>) -> Vec<String> {
    // A name broken over two lines at its dash is one word.
    let mut whole = String::with_capacity(text.len());
    let mut lines = text.split('\n');
    whole.push_str(lines.next().unwrap_or_default());
    for line in lines {
        let broken = whole.ends_with('-')
            && whole[..whole.len() - 1].ends_with(|c: char| c.is_ascii_alphanumeric());
        if broken {
            whole.push_str(line.trim_start());
        } else {
            whole.push('\n');
            whole.push_str(line);
        }
    }
    let text = whole.as_str();
    let mut words: Vec<(String, usize, usize)> = Vec::new();
    let in_a_word = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    let mut at = 0;
    for part in text.split(|c: char| !in_a_word(c)) {
        let start = at + (part.len() - part.trim_start_matches('-').len());
        let word = part.trim_matches('-');
        if !word.is_empty() {
            words.push((word.to_ascii_lowercase(), start, start + word.len()));
        }
        at += part.len();
        at += text[at..].chars().next().map_or(0, char::len_utf8);
    }
    let said_beside = |from: usize, forward: bool| -> bool {
        let (mut here, mut a_list) = (from, false);
        loop {
            let next = if forward {
                here + 1
            } else {
                here.wrapping_sub(1)
            };
            let Some((word, start, end)) = words.get(next) else {
                return false;
            };
            let between = if forward {
                &text[words[here].2..*start]
            } else {
                &text[*end..words[here].1]
            };
            if !between
                .chars()
                .all(|c| c.is_whitespace() || "`*,/\"'():&".contains(c))
            {
                return false;
            }
            if word == "skill" || word == "skills" || (!forward && word == "get_skill") {
                return true;
            }
            let joins = word == "and" || word == "or";
            a_list |= joins || between.contains([',', '/']);
            if a_list && all.contains(word) {
                return true;
            }
            if !joins {
                return false;
            }
            here = next;
        }
    };
    let mut found = Vec::new();
    for (i, (word, start, end)) in words.iter().enumerate() {
        if !names.contains(word) {
            continue;
        }
        let (before, after) = (&text[..*start], &text[*end..]);
        let a_command = before.strip_suffix('/').is_some_and(|b| {
            b.chars()
                .next_back()
                .is_none_or(|c| c.is_whitespace() || "`\"'(*".contains(c))
        });
        let alone = (before.ends_with('`') && after.starts_with('`'))
            || (before.ends_with("**") && after.starts_with("**"));
        let told_to = {
            let mut said = words[..i].iter().rev().map(|(w, _, _)| w.as_str());
            let first = said.next();
            let verb = if first == Some("the") {
                said.next()
            } else {
                first
            };
            matches!(
                verb,
                Some("run" | "follow" | "load" | "open" | "use" | "call")
            )
        };
        if word.contains('-')
            || a_command
            || alone
            || told_to
            || said_beside(i, true)
            || said_beside(i, false)
        {
            found.push(word.clone());
        }
    }
    found
}

/// The names of the skills reflow2 serves and flo2-core does not, with the commands that lead to them; and every name
/// a skill has in either.
fn skill_names() -> (BTreeSet<String>, BTreeSet<String>) {
    let reflow2s = reflow2s_skills();
    let mut all = reflow2s.clone();
    all.extend(skills::NAMES.iter().map(|n| (*n).to_string()));
    all.extend(
        COMMANDS_OF_SKILLS_NOT_SERVED
            .iter()
            .map(|(command, _)| (*command).to_string()),
    );
    let not_served = all
        .iter()
        .filter(|n| skills::find(n).is_none())
        .cloned()
        .collect();
    (not_served, all)
}

/// A text `describe_schema` can send: the type it stands at (`the type X` or `the link type X`), and the property it
/// describes, or the part of the type's own words it is.
struct SchemaText {
    at_type: String,
    part: String,
    text: String,
}

/// The part of a [`SchemaText`] that is a name or a value of the schema's own and no description of anything.
const A_NAME: &str = "a name or a value";

/// Every text of the schema as `describe_schema` can send it. A type's links are given with each type they may join,
/// and are read once each here, at their own.
fn schema_texts() -> Vec<SchemaText> {
    let mut out = Vec::new();
    let mut from = |at_type: &str, described: Value| {
        for (key, v) in described
            .as_object()
            .expect("a type is described as an object")
        {
            let mut parts: Vec<(String, &Value)> = Vec::new();
            match key.as_str() {
                "outgoing" | "incoming" => {}
                "properties" => {
                    for property in v.as_array().expect("a list of properties") {
                        for (field, said) in property.as_object().expect("a property") {
                            let part = if field == "description" {
                                property["name"].as_str().expect("a name").to_string()
                            } else {
                                A_NAME.to_string()
                            };
                            parts.push((part, said));
                        }
                    }
                }
                "node_type" | "edge_type" | "from" | "to" => parts.push((A_NAME.to_string(), v)),
                own => parts.push((format!("its own `{own}`"), v)),
            }
            for (part, said) in parts {
                let mut texts = Vec::new();
                strings(said, &mut texts);
                out.extend(texts.into_iter().map(|text| SchemaText {
                    at_type: at_type.to_string(),
                    part: part.clone(),
                    text,
                }));
            }
        }
    };
    let schema = schema::the_schema();
    for name in schema.record_types() {
        let described = serde_json::to_value(schema.describe_record_type(name).unwrap()).unwrap();
        from(&format!("the type {name}"), described);
    }
    for name in schema.link_types() {
        let described = serde_json::to_value(schema.describe_link_type(name).unwrap()).unwrap();
        from(&format!("the link type {name}"), described);
    }
    out
}

#[test]
fn no_description_of_the_schemas_names_a_tool_that_is_not_served() {
    let names: Vec<String> = reflow2s_names()
        .into_iter()
        .filter(|n| !served(n))
        .collect();
    let mut found: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut of_a_property = 0;
    let texts = schema_texts();
    for t in texts.iter().filter(|t| t.part != A_NAME) {
        of_a_property += usize::from(!t.part.starts_with("its own "));
        for name in &names {
            let n = times(&t.text, name);
            if n > 0 {
                let place = format!("{}, {}", t.at_type, t.part);
                *found.entry((place, name.clone())).or_default() += n;
            }
        }
    }
    assert!(
        of_a_property > 0 && of_a_property < texts.len(),
        "the properties' descriptions and the types' own words are read"
    );
    let listed: BTreeMap<(String, String), usize> = WORDS_IN_THE_SCHEMA
        .iter()
        .flat_map(|(name, _, places)| {
            places
                .iter()
                .map(move |(place, n)| ((place.to_string(), name.to_string()), *n))
        })
        .collect();
    let mut wrong = Vec::new();
    for ((place, name), n) in &found {
        if listed.get(&(place.clone(), name.clone())) != Some(n) {
            wrong.push(format!(
                "{place}: names `{name}` {n} time(s), a tool that is not served: say the kept tool or the \
                 `draw_edges` item that does that job, or leave the words out, in schema/src/said_otherwise.rs \
                 (interface 10, rule 7 and section 8), or, if it is a word or an item, list it in \
                 WORDS_IN_THE_SCHEMA with why"
            ));
        }
    }
    for ((place, name), n) in &listed {
        if !found.contains_key(&(place.clone(), name.clone())) {
            wrong.push(format!(
                "WORDS_IN_THE_SCHEMA lists `{name}` {n} time(s) at {place}, which names it no more (or it is served \
                 now): take it out"
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} places:\n  {}",
        wrong.len(),
        wrong.join("\n  ")
    );
}

/// Every text flo2-core can send, with the place it is at.
fn every_text() -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut from = |place: String, v: &Value| {
        let mut texts = Vec::new();
        strings(v, &mut texts);
        out.extend(texts.into_iter().map(|t| (place.clone(), t)));
    };
    for entry in tools::list::captured() {
        from(
            format!("the tool {}", entry.name),
            &entry.as_served_on_a_hub(),
        );
    }
    for item in tools::link_tools::link_tools() {
        from(
            format!("the item {}", item.name),
            &Value::Object(item.input_schema.clone()),
        );
    }
    for t in schema_texts() {
        out.push((t.at_type, t.text));
    }
    for (name, text) in skill_texts() {
        out.push((format!("the text {name}"), text.to_string()));
    }
    for (_, ours) in checks::REASONING_SAID_OTHERWISE {
        out.push((
            "what is said of a line of reasoning".into(),
            ours.to_string(),
        ));
    }
    for (file, src) in sources() {
        if !NOT_READ.iter().any(|(f, _)| *f == file) {
            out.extend(
                literals(&src)
                    .into_iter()
                    .map(|t| (format!("the code {file}"), t)),
            );
        }
    }
    out
}

#[test]
fn no_text_names_a_skill_that_is_not_served() {
    let (not_served, all) = skill_names();
    // Where each is found, and the words around the first.
    let mut found: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut kinds_of_place: BTreeSet<&str> = BTreeSet::new();
    for (place, text) in every_text() {
        for kind in [
            "the tool ",
            "the item ",
            "the type ",
            "the link type ",
            "the text ",
            "the code ",
        ] {
            if place.starts_with(kind) {
                kinds_of_place.insert(kind);
            }
        }
        for name in skills_named(&text, &not_served, &all) {
            *found.entry((place.clone(), name)).or_default() += 1;
        }
    }
    assert_eq!(kinds_of_place.len(), 6, "every kind of text is read");
    let listed: BTreeMap<(String, String), usize> = NOT_A_SKILL
        .iter()
        .flat_map(|(place, _, names)| {
            names
                .iter()
                .map(move |(name, n)| ((place.to_string(), name.to_string()), *n))
        })
        .collect();
    let mut wrong = Vec::new();
    for ((place, name), n) in &found {
        match listed.get(&(place.clone(), name.clone())) {
            None => wrong.push(format!(
                "{place} names `{name}` {n} time(s), a skill that is not served: say the kept skill or tool that does \
                 that job, or leave the words out (interface 10, rule 7 and section 8), or, if it is no skill's name \
                 there, list it in NOT_A_SKILL with why"
            )),
            Some(m) if m != n => wrong.push(format!(
                "{place} names `{name}` {n} time(s), and NOT_A_SKILL says {m}: judge the change"
            )),
            Some(_) => {}
        }
    }
    for ((place, name), m) in &listed {
        if !found.contains_key(&(place.clone(), name.clone())) {
            wrong.push(format!(
                "NOT_A_SKILL lists `{name}` {m} time(s) in {place}, which names it no more (or it is served now): \
                 take the entry out"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_skills_not_served_are_reflow2s_36_less_the_twenty_and_the_commands_that_lead_to_them() {
    let reflow2s = reflow2s_skills();
    assert_eq!(reflow2s.len(), 36, "{reflow2s:?}");
    let served = |n: &str| skills::find(n).is_some();
    assert_eq!(reflow2s.iter().filter(|n| served(n)).count(), 20);
    for (command, skill) in COMMANDS_OF_SKILLS_NOT_SERVED {
        assert!(
            reflow2s.contains(*skill),
            "{skill} is no skill of reflow2's"
        );
        assert!(
            !served(command) && !served(skill),
            "/{command} leads to {skill}, which is served now: take the entry out"
        );
    }
    assert_eq!(
        skill_names().0.len(),
        16 + COMMANDS_OF_SKILLS_NOT_SERVED.len()
    );
}

#[test]
fn a_skills_name_is_told_from_a_plain_word() {
    let (not_served, all) = skill_names();
    let mut wrong = Vec::new();
    for (text, expected) in [
        // A name with a dash, wherever it stands.
        (
            "see retire-from-design before this",
            &["retire-from-design"][..],
        ),
        ("LOAD THE `Impact-Check` FIRST", &["impact-check"]),
        ("the impact-\n  check skill", &["impact-check"]),
        ("get_skill:check-health", &["check-health"]),
        ("dec:the-impact-check-is-kept and a triage-feedbacks", &[]),
        ("run capture-intent, then ci-gate and onboarding", &[]),
        // 1: "skill" beside it, or beyond other names of a list.
        ("the `why` skill's interviews", &["why"]),
        ("the topic skill", &["topic"]),
        ("the skills help and jot", &["help"]),
        ("the skill says what changed and why", &[]),
        // 2: in a list with another skill's name.
        ("brainstorm, topic or genesis", &["topic"]),
        ("which is why genesis asks it", &[]),
        ("what changed and why, the rules, the health", &[]),
        // 3: after `get_skill`.
        ("get_skill feedback", &["feedback"]),
        ("`get_skill` with `reviewer` feedback", &[]),
        // 4: a slash command.
        ("type /health to see it", &["health"]),
        ("the command `/rules` is", &["rules"]),
        ("URL, queue/topic, and what/why", &[]),
        // 5: alone in backquotes or in bold.
        ("the **why** of it", &["why"]),
        ("read `help` first", &["help"]),
        ("*why* it changed; `--help`; `why it failed`", &[]),
        // 6: told to run it.
        ("run the triage first; use help", &["triage", "help"]),
        ("the triage was run", &[]),
    ] {
        let found = skills_named(text, &not_served, &all);
        if found != expected {
            wrong.push(format!("{text:?}: found {found:?}, not {expected:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Names with reflow2's in them that another program reads, or that are of a thing of reflow2's: what each is.
const READ_BY_PROGRAMS: &[(&str, &str)] = &[
    // Metadata, headers and fields.
    (
        "reflow2/writes_for",
        "a key of a request's metadata, which the gateway sends",
    ),
    ("reflow2/acting_agent", "the same"),
    ("reflow2/readable_graph_ids", "the same"),
    ("reflow2/view_graph_ids", "the same"),
    ("reflow2/design_owners", "the same"),
    ("reflow2/seat", "the same"),
    (
        "reflow2/settles",
        "a key of a tool's metadata, which a client reads",
    ),
    (
        "reflow2/cues",
        "a key of a reply's metadata, which a client reads",
    ),
    (
        "x-reflow2-open-files",
        "a header of `/readyz`, which an operator's check reads",
    ),
    ("x-reflow2-open-file-limit", "the same"),
    (
        "x-reflow2-aliases",
        "a mark in reflow2's captured list, taken out before it is served",
    ),
    (
        "x-reflow2-not-a-field",
        "the same, named in one description",
    ),
    ("reflow2_version", "a field of a file's stamp"),
    // Settings.
    (
        "REFLOW2_TRUSTED_GATEWAY",
        "a setting flo2.io starts the program with",
    ),
    ("REFLOW2_HTTP_MAX_REQUEST_BYTES", "the same"),
    ("REFLOW2_CHECKPOINT_DIR", "the same"),
    ("REFLOW2_REGISTRY_ROOT", "a setting of the container"),
    ("REFLOW2_GRAPH_PATH", "the same"),
    ("REFLOW2_BIND", "the same"),
    ("REFLOW2_ALLOW_HOST", "the same"),
    ("REFLOW2_LOOP_NUDGE_THRESHOLD", "a setting of reflow2's kit"),
    // Files, marks and records.
    (".reflow2", "the folder a hosted design is kept in"),
    (
        "REFLOW2.md",
        "the file a pointer is written to beside an `AGENTS.md`",
    ),
    (
        "<!-- reflow2:local -->",
        "a mark in a skill's text, taken out before it is served",
    ),
    ("<!-- reflow2:hosted -->", "the same"),
    ("<!-- reflow2:end -->", "the same"),
    (
        "reflow2_check",
        "a file of reflow2's kit, or the place it is installed at",
    ),
    (
        "/share/reflow2/kit/",
        "a file of reflow2's kit, or the place it is installed at",
    ),
    (
        "mcp__reflow2__",
        "the name a client gives reflow2's own tools",
    ),
    (
        "reflow2_core::intent::SETTLING",
        "a place in reflow2's source",
    ),
    (
        "speak-the-readers-domain-never-reflow2s",
        "reflow2's name for a section of the instructions, still taken",
    ),
    ("if-reflow2-gets-in-your-way-say-so", "the same"),
    ("tools-the-reflow2-mcp-server", "the same"),
    ("reflow2:fact:", "the id of a record of reflow2's design"),
    ("proj:reflow2", "the same"),
    ("dec:non-goal-reflow2-does-not-judge", "the same"),
];

/// Words that name reflow2 because they are about reflow2, each in the sentence it stands in, with a line break read as a
/// space: the words, and why the name stays.
const ABOUT_REFLOW2: &[(&str, &str)] = &[
    // What an owner is told before their design may hold a record of a later version of the schema.
    (
        "in the older program reflow2",
        "a file of a design that holds a risk, which reflow2 0.105.0 does not know",
    ),
    // Either program's.
    (
        "flo2-core or reflow2",
        "a design or a file of either program's",
    ),
    // Measured on reflow2.
    (
        "on reflow2's own design",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "On reflow2's own design",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "on reflow2's own graph",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "On reflow2's own graph",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "in reflow2's own graph",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "On reflow2's own repo",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "of reflow2's own design",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "and reflow2's own design",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "On 2026-08-21 reflow2's own graph",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "reflow2's own design held 44 of 266",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "is open in reflow2's own design",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "reflow2's own 400 registered files",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "the generated design of reflow2's size",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "reflow2's recorded usage",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "316 of reflow2's 502 defect findings",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "71% of reflow2's own strongest",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "measurement of reflow2's own adoption",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "built four things reflow2 already served, concluding \"reflow2 should add X\"",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "Re-run on reflow2 itself",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "Measured twice on reflow2:",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "yet reflow2 itself is ~34k LOC",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "the way the trials tested reflow2:",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "not a hypothetical. reflow2's own sweep",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "recorded \"should reflow2 serve a design in operations?\"",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "the third hit in reflow2's design",
        "what was measured on reflow2's own design, or in its use",
    ),
    (
        "never runs reflow2's init",
        "what was measured on reflow2's own design, or in its use",
    ),
    // reflow2's design, and its reading.
    (
        "which belongs to reflow2, so I'm recording it in reflow2",
        "an example of a fact of reflow2's, recorded in reflow2's design",
    ),
    // Versions and files.
    (
        "written by reflow2 {written_by}",
        "the version of reflow2 that wrote a file, or that this program reads and writes as",
    ),
    (
        "the newer reflow2 left",
        "the version of reflow2 that wrote a file, or that this program reads and writes as",
    ),
    (
        "from a NEWER reflow2 is",
        "the version of reflow2 that wrote a file, or that this program reads and writes as",
    ),
    (
        "by a NEWER reflow2 than this server",
        "the version of reflow2 that wrote a file, or that this program reads and writes as",
    ),
    (
        "the reflow2 that wrote this document",
        "the version of reflow2 that wrote a file, or that this program reads and writes as",
    ),
    (
        "reflow2 0.105.0's schema defaults",
        "the version of reflow2 that wrote a file, or that this program reads and writes as",
    ),
    (
        "reflow2's import puts it back on the record, and the reflow2 kit's tools/design_io.py",
        "the note reflow2 writes in a file it exports, which is part of the file's format",
    ),
    // What reflow2 does.
    (
        "beside the two stamps reflow2 records",
        "what reflow2 does, and flo2-core does not",
    ),
    (
        "not by reflow2",
        "what reflow2 does, and flo2-core does not",
    ),
    ("as reflow2 binds it", "what flo2-core does as reflow2 does"),
    (
        "when a round of a proof search ends, reflow2 writes",
        "what reflow2 does, and flo2-core does not",
    ),
    (
        "On a `search_round` finding reflow2 writes it",
        "what reflow2 does, and flo2-core does not",
    ),
    (
        "by a rule reflow2 can check",
        "what reflow2 does, and flo2-core does not",
    ),
    (
        "reflow2 0.105.0 does not take it",
        "what reflow2 does, and flo2-core does not",
    ),
    (
        "THE TWO STAMPS reflow2 DOES NOT KEEP",
        "what reflow2 does, and flo2-core does not",
    ),
    (
        "is the file reflow2 0.105.0 writes; reflow2 reading a file made with this",
        "what reflow2 does, and flo2-core does not",
    ),
    (
        "and reflow2 reads it to say when a capability is proven ONLY in simulation",
        "what reflow2 does, and flo2-core does not",
    ),
    (
        "reflow2's core takes no clock, so this lock is the one ordering reflow2 can vouch for",
        "what reflow2 does, and flo2-core does not",
    ),
    (
        "reflow2 MEASURES it when the location is a file",
        "what reflow2 does, and flo2-core does not",
    ),
    (
        "reflow2 measures a registered file",
        "what reflow2 does, and flo2-core does not",
    ),
    // reflow2's kit.
    (
        "in reflow2, reflow2's kit ships one",
        "of reflow2's kit, which is for a design kept in reflow2",
    ),
    (
        "it counts reflow2 graph writes",
        "of reflow2's kit, which is for a design kept in reflow2",
    ),
    (
        "a design kept in reflow2, wire all three",
        "of reflow2's kit, which is for a design kept in reflow2",
    ),
];

/// The one place in the code where the name stands alone and is sent to nobody: `find_tools` reads it in a question as
/// flo2-core's own.
const READ_IN_A_QUESTION: (&str, &str) = ("the code tools/src/find_tools.rs", "reflow2");

/// The help of the command line: the doc comments of the flags, which the program prints for `--help`.
fn help() -> String {
    let source = sources().remove("host/src/command.rs").unwrap();
    let from = source.find("/// flo2-core: a design server").unwrap();
    let flags = &source[from..from + source[from..].find("\n}\n").unwrap()];
    let lines = flags
        .lines()
        .filter_map(|l| l.trim().strip_prefix("///"))
        .map(str::trim);
    lines.collect::<Vec<_>>().join(" ")
}

/// Every text flo2-core gives a reader: those it can send, and those it is installed and started with. A line of a script
/// that is a comment is given to nobody.
fn every_text_given() -> Vec<(String, String)> {
    let mut out = every_text();
    let all = out.len();
    out.retain(|(place, text)| (place.as_str(), text.as_str()) != READ_IN_A_QUESTION);
    assert!(out.len() < all, "find_tools no longer reads the name");
    out.push((
        "the opening text".into(),
        tools::opening::fixed_text().into(),
    ));
    for section in skills::sections()
        .into_iter()
        .chain([skills::pointer_section()])
    {
        out.push((
            "a section of the instructions".into(),
            format!("{} {}", section.slug, section.title),
        ));
    }
    out.push(("the help of the command line".into(), help()));
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for file in [
        "plugin.json",
        "mcp.json",
        ".claude-plugin/plugin.json",
        "docker/entry.sh",
        "tools/install.sh",
        "crates/skills/texts/skills/build-gate/build_gate.py",
    ] {
        let text = std::fs::read_to_string(root.join(file)).unwrap();
        let lines = text.lines().filter(|l| !l.trim_start().starts_with('#'));
        out.push((
            format!("the file {file}"),
            lines.collect::<Vec<_>>().join("\n"),
        ));
    }
    out
}

/// What of `text` calls the program reflow2: the words around the name wherever it stands in none of the listed names and
/// sentences. `met` takes the listed ones that stand in it.
fn calls_it_reflow2(text: &str, met: &mut BTreeSet<&'static str>) -> Vec<String> {
    let mut text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    for (words, _) in ABOUT_REFLOW2.iter().chain(READ_BY_PROGRAMS) {
        if text.contains(words) {
            text = text.replace(words, "…");
            met.insert(words);
        }
    }
    let lower = text.to_ascii_lowercase();
    let around = |at: usize| -> String {
        let before: String = text[..at].chars().rev().take(70).collect();
        let before: String = before.chars().rev().collect();
        before + &text[at..].chars().take(70).collect::<String>()
    };
    lower
        .match_indices("reflow2")
        .map(|(at, _)| around(at))
        .collect()
}

#[test]
fn no_text_calls_the_program_reflow2() {
    let mut met = BTreeSet::new();
    let mut wrong = BTreeSet::new();
    let texts = every_text_given();
    assert!(texts.len() > 5000, "{} texts read", texts.len());
    for (place, text) in &texts {
        for words in calls_it_reflow2(text, &mut met) {
            wrong.insert(format!("{place}: {words}"));
        }
    }
    for (words, why) in ABOUT_REFLOW2.iter().chain(READ_BY_PROGRAMS) {
        assert!(!why.is_empty());
        if !met.contains(words) {
            wrong.insert(format!("listed, and in no text any more: {words}"));
        }
    }
    let wrong: Vec<String> = wrong.into_iter().collect();
    if let Ok(path) = std::env::var("SAID") {
        std::fs::write(path, wrong.join("\n")).unwrap();
    }
    assert!(
        wrong.is_empty(),
        "{} places call the program reflow2: say flo2-core, or, where the sentence is about reflow2 itself, list it in \
         ABOUT_REFLOW2 with why:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// The reader tells the two apart: the same sentence with either name, a name another program reads, and a sentence that
/// is listed.
#[test]
fn a_text_that_calls_the_program_reflow2_is_found() {
    let found = |text: &str| calls_it_reflow2(text, &mut BTreeSet::new()).len();
    assert_eq!(found("reflow2 stores the nodes."), 1);
    assert_eq!(found("REFLOW2 NEVER COMPUTES THIS, and reflow2's core"), 2);
    assert_eq!(found("flo2-core stores the nodes."), 0);
    assert_eq!(found("set by REFLOW2_TRUSTED_GATEWAY"), 0);
    assert_eq!(
        found("a flo2-core or\n   reflow2 export, which reflow2 reads"),
        1
    );
}
