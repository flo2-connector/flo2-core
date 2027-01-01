//! reflow2 0.105.0's answer to a captured call, as flo2-core gives it (build 8, step 7): THE ONE PLACE the comparisons
//! read what flo2-core answers otherwise. The comparisons of each tool in `crates/tools/tests/` read it, and so does the
//! pass of every capture over the protocol (`crates/host/tests/the_acceptance_pass.rs`), so no two can come to hold
//! different lists.
//!
//! A difference is held in one of four ways, each beside this file:
//!
//! - words, in `said_otherwise.json`: reflow2's, and flo2-core's; those of the tools' descriptions and of the schema's
//!   are read from the tables that say them (`crates/tools/src/list.rs`, `crates/schema/src/said_otherwise.rs`), and so
//!   are those said of a line of reasoning (`crates/checks/src/reasoning/words.rs`).
//!   Among them, and said last, the program's own name: where reflow2's sentence calls the program reflow2, meaning the
//!   one the reader is talking to, flo2-core's says flo2-core. Each such sentence is held by its words, so a sentence
//!   about reflow2 itself is compared as reflow2 gave it (`its_own_name.rs` holds that this fails where it must);
//! - what flo2-core adds, in `added.json`: a reply's field, a member beside a writer, a tool's argument;
//! - one call, in `answered_otherwise.json`: the capture and its label, and what is answered in its place;
//! - a rule, here: a part of a reply reflow2 gives and flo2-core does not, wherever it is met. Each is named in
//!   [`RULES`] with where it was decided, and counted each time it is met.
//!
//! It reads files and no crate of the project, since a test of `host` may not use `tools` (docs/modules.md): the
//! edits of the descriptions are read from the source that holds them.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Map, Value, json};

/// Each rule: its name, and where the difference was decided. A name of section 8 is how its row of interface 10 opens.
pub const RULES: &[(&str, &str)] = &[
    (
        "a hint to a call not kept is left out",
        "section 8: A reply's hints, ranked by",
    ),
    (
        "a step of the batch is said once",
        "section 8: A reply's hints, ranked by",
    ),
    (
        "no skill by that name",
        "section 8: `get_skill` serves 36 skills",
    ),
    (
        "no type by that name",
        "section 8: `scan_nodes` asked for a",
    ),
    ("the steps of reasoning a file holds", "interface 11"),
    (
        "what is read outside the design",
        "section 8: `loop_status` adds blocks that",
    ),
    (
        THE_EXPORTED_FILE_IS_BEHIND,
        "section 8: `loop_status` says how the design",
    ),
    (
        "the program's own name and version",
        "section 8: `loop_status`' `served_by` gives",
    ),
    (
        "the session's own counts",
        "section 8: `loop_status`' `session.seat` is",
    ),
    (
        "a section's own call",
        "section 8: `loop_status`' lines in `next`",
    ),
    (
        "the lessons are not in the tool list",
        "section 8: The tool list is rebuilt",
    ),
    ("a writer not kept", "section 8: Every tool reflow2 serves"),
    (
        "where the design's id came from",
        "section 8: `design_identity` answers `graph_id`",
    ),
    ("nothing is going away", "interface 10, section 9"),
    ("the file says who wrote it", "interface 11"),
    (A_TYPE_MORE, "section 8: The schema has 28 record"),
    (
        "a seat is the holder's",
        "section 8: Several sessions on one",
    ),
    (
        "a retired link tool",
        "section 8: `draw_edges` runs 30 typed",
    ),
    (
        "a description quoted is cut elsewhere",
        "section 8: Descriptions, hints and skill texts",
    ),
    (
        "cut to another size",
        "the words said otherwise are longer or shorter, so a reply held to a size is cut elsewhere",
    ),
    (
        "the texts of the skills",
        "section 8: `get_skill` serves 36 skills",
    ),
    (
        "the instructions",
        "section 8: `get_instructions` lists a section",
    ),
    (
        "the tools searched",
        "section 8: `find_tools` weighs a question's",
    ),
    (
        "a file is read on the caller's machine",
        "section 8: `external_dependency`'s `address_baseline`",
    ),
    (
        WHAT_AN_IMPORT_KEPT,
        "section 8: An import over a record the design holds",
    ),
    (
        A_PART_IS_NOT_THE_WHOLE,
        "section 8: A SATISFIES link that does",
    ),
    (
        A_PLANNED_FUNCTION_IS_ASKED_ABOUT,
        "section 8: A function marked `planned` reads built",
    ),
    (
        A_CAUSE_IS_SAID_LOOKED_FOR_OR_NOT,
        "section 8: A finding of a defect may be recorded",
    ),
    (
        A_STATUS_SAYS_HOW_IT_MOVED,
        "section 8: A record holds the status it has",
    ),
    (
        A_STEP_IS_SAID_BY_ITS_RULE,
        "section 8: `awaiting_word` says of a requirement",
    ),
    ("one call answered otherwise", "answered_otherwise.json"),
    (ITS_OWN_NAME, "section 8: Where a text calls the program"),
];

/// The rule of the program's own name, and the list of `said_otherwise.json` that holds the replies' sentences.
const ITS_OWN_NAME: &str = "the program calls itself flo2-core";

/// reflow2's note on the hidden characters of an import, before their kinds and after: it stores them.
const HIDDEN_IN_A_DOCUMENT: [&str; 2] = [
    "This document holds hidden characters: ",
    ". They make text read differently to a person than to a machine. The import stored the document exactly as given, \
     because an export's content is its identity; clean them in the source and import it again if they should not be \
     there.",
];
/// flo2-core's: it takes them out (the owner's word of 2026-12-23; interface 10, section 8, "An import stores its").
const TAKEN_OUT_OF_A_DOCUMENT: [&str; 2] = [
    "Hidden characters were removed before this was stored: ",
    ". They make text read differently to a person than to a machine, so flo2-core stores none of them; the zero-width \
     joiner emoji use is kept. So an export of these records does not come back byte for byte as this document, and its \
     content hash is another.",
];

/// The record type the schema's second version adds (2026-12-31): a file's stamp and the schema, described, name it.
const A_TYPE_MORE: &str = "the schema has one record type more";

/// The rule of the file a design was last exported to, or taken in from (the owner's word of 2026-12-29): while it is behind
/// the design, the design does not read clean.
const THE_EXPORTED_FILE_IS_BEHIND: &str = "the exported file is behind the design";

/// What `open_questions` says of it among what the loop is owed.
const OWED_FOR_THE_FILE: &str = ", an exported file that is behind the design";

/// The rule of what an import replaced (the owner's word of 2026-12-23): it is kept, and the reply says so.
const WHAT_AN_IMPORT_KEPT: &str = "what an import replaced is kept";

/// The rule of what a link does not say (the owner's word of 2026-12-23): a requirement waits on the answer where reflow2
/// reads it delivered.
const A_PART_IS_NOT_THE_WHOLE: &str = "a part is not read as the whole";

/// The rule of a function marked `planned` whose part is built (the owner's word of 2026-12-28): it is asked whether it is
/// built, and what rests on it does not read delivered.
const A_PLANNED_FUNCTION_IS_ASKED_ABOUT: &str = "a planned function is asked about";

/// The rule of a finding of a defect (the owner's word of 2026-12-28): it says whether its cause was looked for, and is
/// refused until it does.
const A_CAUSE_IS_SAID_LOOKED_FOR_OR_NOT: &str = "a cause is said looked for, or not";

/// The rule of a record whose status moved (the owner's word of 2027-01-01): the moves are kept on it.
const A_STATUS_SAYS_HOW_IT_MOVED: &str = "a status says how it moved";

/// What the finding keeps where nobody looked.
const NOBODY_LOOKED: &str = r#"{"looked_for":false}"#;

/// What it keeps where the call names a cause, which is refused beside the answer that nobody looked: the steps walked.
const LOOKED_FOR: &str = concat!(
    r#"{"looked_for":true,"candidates":["#,
    r#"{"candidate":"the one named","would_refute":"m1","came_back":"r1","standing":"kept"},"#,
    r#"{"candidate":"a second","would_refute":"m2","came_back":"r2","standing":"refuted"},"#,
    r#"{"candidate":"a third","would_refute":"m3","came_back":"r3","standing":"refuted"}]}"#
);

/// The recorded calls that write a finding of a defect and are followed by others that read it: each is sent with the
/// answer that nobody looked for the cause, or where it names one that it was looked for, since every later call would
/// otherwise be on another design. The calls of the
/// other captures are sent as recorded, and what is refused there is a row of `answered_otherwise.json`.
const GOES_ON_FROM_A_DEFECT: &str = "reflow2s_own_tests";

/// The rule of what a step of reasoning delivers: reflow2 says it is realized with a passing check, which a step never is.
const A_STEP_IS_SAID_BY_ITS_RULE: &str = "a step is said by its rule";

/// The captured designs on which a person is asked, before the first call, whether what is built is all of the requirement,
/// and says it is: the capture, the design, and the link that says so from then on. An increment there is closed with every
/// unfinished item answered for but the one reflow2 reads delivered; here that one waits on this answer, so the close would
/// ask for it, and every call after it would be on another design. What a close says of one not answered is held by
/// `crates/tools/tests/a_part_and_the_whole.rs`.
pub const SAID_FIRST: [(&str, &str, &str, &str); 2] = [
    (
        "close_increment",
        "every unfinished item answered",
        "cap:d",
        "req:delivered",
    ),
    (
        "close_increment",
        "dropped and superseded with items",
        "cap:d",
        "req:delivered",
    ),
];

/// The arguments of `draw_edges` that say it, for each link of [`SAID_FIRST`] on this design.
pub fn said_first(capture: &str, design: &str) -> Vec<Value> {
    let of_it = SAID_FIRST
        .iter()
        .filter(|(c, d, _, _)| *c == capture && *d == design);
    of_it
        .map(|(_, _, from, to)| {
            json!({"edges": [{"tool": "satisfies",
                "arguments": {"from_id": from, "to_id": to, "coverage": "full"}}]})
        })
        .collect()
}

/// What reflow2 says in the finding on a split that reads delivered, and what is said where the split waits.
const A_SPLIT_THAT_READS_DELIVERED: [(&str, &str, &str); 3] = [
    ("title", ", and it already reports delivered", ""),
    (
        "description",
        " It already reports DELIVERED on the strength of those ",
        "",
    ),
    (
        "evidence",
        "Rolled-up delivery: delivered.",
        "Rolled-up delivery: not yet delivered.",
    ),
];

/// The end-of-batch steps a hint names once in a batch (detailed design 11, "Hints").
const BATCH: [&str; 4] = [
    "loop_hint/detect_gaps",
    "loop_hint/get_skill:detect-and-ask",
    "loop_hint/loop_status",
    "loop_hint/governed_by",
];

/// The parts of a report read outside the design, or kept beside it.
const OUTSIDE: [&str; 18] = [
    "ahead_of_export",
    "artifacts",
    "auto_export",
    "behind_record",
    "cross_design_links",
    "export_standing",
    "identity_on_open",
    "nudge",
    "nudge_advisory",
    "received_waiting",
    "record_moved",
    "repaired_on_open",
    "search_index_rebuilt_on_open",
    "since_export",
    "sync",
    "unexported",
    "unexported_unavailable",
    "upstream_moved",
];

const ITS_OWN_CALL: &str = "loop_status with a larger `time_budget_ms` (no other call computes it)";

/// An answer: a reply's data with its notes, or a refusal with how it came.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    Reply {
        data: Value,
        notes: Value,
    },
    /// The words, and the protocol's code; no code for a reply marked as an error, and `None` when not captured.
    Refused {
        words: String,
        code: Option<Value>,
    },
}

impl Answer {
    /// The answer a capture holds: the whole result or error of the protocol, or the data or words alone.
    pub fn captured(call: &Value) -> Self {
        if let Some(words) = call.get("refused").and_then(Value::as_str) {
            return Self::Refused {
                words: words.into(),
                code: None,
            };
        }
        match call.get("reply") {
            Some(data) => Self::Reply {
                data: data.clone(),
                notes: Value::Null,
            },
            None => Self::of_the_protocol(call),
        }
    }

    /// The answer of a protocol message, or of a capture that keeps one: `result` or `error`.
    pub fn of_the_protocol(message: &Value) -> Self {
        if let Some(error) = message.get("error") {
            return Self::Refused {
                words: error["message"].as_str().unwrap_or_default().into(),
                code: Some(error["code"].clone()),
            };
        }
        let result = &message["result"];
        let text = result["content"][0]["text"].as_str().unwrap_or_default();
        if result["isError"] == json!(true) {
            return Self::Refused {
                words: text.into(),
                code: Some(Value::Null),
            };
        }
        let data = match result.get("structuredContent") {
            Some(data) => data.clone(),
            None => json!({ "text": text }),
        };
        Self::Reply {
            data,
            notes: result.get("_meta").cloned().unwrap_or(json!({})),
        }
    }
}

/// What one design's calls have said so far, which a later answer is read by.
#[derive(Debug, Default)]
pub struct SoFar {
    /// The hints offered.
    offered: BTreeSet<String>,
    /// Each prompt's id as reflow2 gave it, and as it is here: a hash of the prompt's text, which is said otherwise.
    pub prompts: BTreeMap<String, String>,
    /// The snapshots an import kept what it replaced in, which an export of the design holds and reflow2's does not.
    kept: BTreeSet<String>,
}

/// The tables, read once.
pub struct AsHere {
    pairs: Vec<(String, String)>,
    link_edits: Vec<(String, String)>,
    /// The edits of the schema's descriptions.
    schemas: Vec<(String, String)>,
    /// Which of them were met: reflow2's words stood in an answer of its own.
    schemas_met: Mutex<BTreeSet<usize>>,
    /// Each sentence that calls the program by its name: reflow2's words and flo2-core's, which differ in the name alone.
    names: Vec<(String, String)>,
    /// Which of them were met.
    names_met: Mutex<BTreeSet<usize>>,
    /// How many times one was.
    named: AtomicUsize,
    served: BTreeSet<String>,
    /// Each argument flo2-core adds, by tool.
    adds: BTreeMap<String, Vec<String>>,
    skills: BTreeMap<String, usize>,
    added: Value,
    /// The calls answered otherwise, by capture, design and label.
    calls: Vec<Value>,
    /// How many times each rule was met.
    pub met: BTreeMap<&'static str, usize>,
    /// The rows of `calls` met, by their place in the file.
    pub calls_met: BTreeSet<usize>,
    /// Whether the answers compared are of programs that serve others behind the gateway: a row of
    /// `answered_otherwise.json` with `hosted` is for that way alone, or, `false`, for the other alone.
    pub hosted: bool,
}

fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(path: &str) -> String {
    let path = crates().join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn read_json(path: &str) -> Value {
    serde_json::from_str(&read(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The rows of a table of texts in a source file, `const <name>: &[..] = &[(..), ..];`: the texts of each, in order, a
/// line break as it stands. No crate of the project is used for it (docs/modules.md).
fn rows_of(path: &str, name: &str) -> Vec<Vec<String>> {
    rows_in(&read(path), path, name)
}

/// The rows of a table of a source file, handed over as text.
fn rows_in(source: &str, path: &str, name: &str) -> Vec<Vec<String>> {
    let from = source.find(&format!("const {name}:"));
    let source = &source[from.unwrap_or_else(|| panic!("{path} holds no {name}"))..];
    let source = &source[source.find("= &[").unwrap() + 4..source.find("\n];").unwrap()];
    let mut rows = Vec::new();
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '/' if chars.peek() == Some(&'/') => drop(chars.by_ref().find(|c| *c == '\n')),
            '(' => rows.push(Vec::new()),
            '"' => {
                let mut text = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => match chars.next().unwrap() {
                            'n' => text.push('\n'),
                            '\n' => while chars.next_if(|c| c.is_whitespace()).is_some() {},
                            other => text.push(other),
                        },
                        other => text.push(other),
                    }
                }
                rows.last_mut().expect("a row is open").push(text);
            }
            _ => {}
        }
    }
    rows
}

/// The edits of the tools' descriptions, a table of a source file, each row a tool, reflow2's words and flo2-core's. A
/// line break in a description is a space where a refusal quotes it.
fn edits(path: &str, table: &str) -> Vec<(String, String)> {
    let rows = rows_of(path, table);
    assert!(rows.len() >= 10, "{path}: {} rows", rows.len());
    let on_one_line = |text: &str| text.replace('\n', " ");
    let row = |row: Vec<String>| match &row[..] {
        [_, theirs, ours] => (on_one_line(theirs), on_one_line(ours)),
        other => panic!("{path}: a row of {} texts", other.len()),
    };
    rows.into_iter().map(row).collect()
}

/// The edits of the schema's descriptions, a table of `crates/schema/src/said_otherwise.rs`, reflow2's words and
/// flo2-core's: each row there is the places it is made, then these two.
fn schemas_edits(table: &str) -> Vec<(String, String)> {
    let rows = rows_of("schema/src/said_otherwise.rs", table);
    assert!(rows.len() > 10, "{} rows", rows.len());
    let row = |mut row: Vec<String>| {
        assert!(row.len() >= 3, "a row of {} texts", row.len());
        let ours = row.pop().unwrap();
        (row.pop().unwrap(), ours)
    };
    rows.into_iter().map(row).collect()
}

/// What is said of a line of reasoning in other words than reflow2's (`crates/checks/src/reasoning/words.rs`), reflow2's
/// words and flo2-core's. A text of ours that the unit also puts in a sentence stands there once, as an arm of the macro
/// `ours`, and the table names the arm: each is put back in its place before the table is read.
fn reasonings_words() -> Vec<(String, String)> {
    const PATH: &str = "checks/src/reasoning/words.rs";
    let mut source = read(PATH);
    let arms = source[..source.find("pub(super) use ours").unwrap()].to_string();
    for arm in arms.split("    (").skip(1) {
        let (name, said) = arm.split_once(") => {").expect("an arm of the macro");
        let said = said[..said.rfind('}').unwrap()].trim();
        let said = said.trim_end_matches(['}', '\n', ' ']);
        source = source.replace(&format!("ours!({name})"), said);
    }
    assert!(!source.contains("ours!("), "{PATH}: an arm is not found");
    let rows = rows_in(&source, PATH, "REASONING_SAID_OTHERWISE");
    assert!(rows.len() > 20, "{} rows", rows.len());
    let row = |row: Vec<String>| match &row[..] {
        [theirs, ours] => (theirs.clone(), ours.clone()),
        other => panic!("{PATH}: a row of {} texts", other.len()),
    };
    rows.into_iter().map(row).collect()
}

fn names(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(String::from)
        .collect()
}

/// `v` with every text in it made what `change` makes of it.
pub fn each_text(v: &mut Value, change: &dyn Fn(&str) -> String) {
    match v {
        Value::String(text) => *text = change(text),
        Value::Array(items) => items.iter_mut().for_each(|v| each_text(v, change)),
        Value::Object(map) => map.values_mut().for_each(|v| each_text(v, change)),
        _ => {}
    }
}

/// The items of a list a value holds, to be changed; none when it holds no such list.
fn rows_mut<'a>(v: &'a mut Value, name: &str) -> impl Iterator<Item = &'a mut Value> {
    let list = v.get_mut(name).and_then(Value::as_array_mut);
    list.into_iter().flatten()
}

fn remove(v: &mut Value, name: &str) -> bool {
    v.as_object_mut()
        .is_some_and(|map| map.remove(name).is_some())
}

/// `words` with each `before<name>after` made what `now` makes of the name.
fn each_named(words: &str, before: &str, after: &str, now: &dyn Fn(&str) -> String) -> String {
    let mut said = String::with_capacity(words.len());
    let mut rest = words;
    while let Some(at) = rest.find(before) {
        let inside = &rest[at + before.len()..];
        match inside.find(after) {
            Some(end) => {
                said.push_str(&rest[..at]);
                said.push_str(&now(&inside[..end]));
                rest = &inside[end + after.len()..];
            }
            None => {
                said.push_str(&rest[..at + before.len()]);
                rest = inside;
            }
        }
    }
    said.push_str(rest);
    said
}

/// The names in backquotes a text opens with, joined by `by`, and what follows them.
fn quoted_names<'a>(text: &'a str, by: &str) -> (Vec<&'a str>, &'a str) {
    let mut names = Vec::new();
    let mut rest = text;
    while let Some(name) = rest.strip_prefix('`') {
        let Some(end) = name.find('`') else { break };
        names.push(&name[..end]);
        rest = &name[end + 1..];
        match rest.strip_prefix(by) {
            Some(next) if next.starts_with('`') => rest = next,
            _ => break,
        }
    }
    (names, rest)
}

impl AsHere {
    pub fn new() -> Self {
        let said = read_json("tools/tests/shared/said_otherwise.json");
        let mut pairs: Vec<(String, String)> = Vec::new();
        let mut names: Vec<(String, String)> = Vec::new();
        for (list, held) in said["lists"].as_object().unwrap() {
            for pair in held["pairs"].as_array().unwrap() {
                let text = |side: &str| pair[side].as_str().unwrap().to_string();
                let into = if list == ITS_OWN_NAME {
                    &mut names
                } else {
                    &mut pairs
                };
                into.push((text("theirs"), text("ours")));
            }
        }
        pairs.extend(edits("tools/src/list.rs", "EDITS"));
        pairs.extend(reasonings_words());
        names.extend(edits("tools/src/list.rs", "OWN_NAME"));
        names.extend(schemas_edits("OWN_NAME"));
        for (theirs, ours) in &names {
            assert!(differ_in_the_name_alone(theirs, ours), "{theirs:?}");
        }
        names.sort();
        names.dedup();
        let list = read_json("tools/list.json");
        let tools = list["tools"].as_array().unwrap();
        let added = read_json("tools/tests/shared/added.json");
        let mut adds: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for tool in tools {
            let name = tool["name"].as_str().unwrap();
            for row in added["arguments"].as_array().unwrap() {
                let every = row["tool"] == "every tool that writes"
                    && tool["annotations"]["readOnlyHint"] != json!(true);
                if every || row["tool"] == name {
                    let argument = row["argument"].as_str().unwrap().to_string();
                    adds.entry(name.into()).or_default().push(argument);
                }
            }
        }
        let mut skills = BTreeMap::new();
        for folder in std::fs::read_dir(crates().join("skills/texts/skills")).unwrap() {
            let folder = folder.unwrap().path();
            let text = std::fs::read_to_string(folder.join("SKILL.md")).unwrap();
            let name = folder.file_name().unwrap().to_string_lossy().into_owned();
            skills.insert(name, text.chars().count());
        }
        let otherwise = read_json("tools/tests/shared/answered_otherwise.json");
        Self {
            pairs,
            link_edits: edits("tools/src/link_tools.rs", "EDITS"),
            schemas: schemas_edits("SAID_OTHERWISE"),
            schemas_met: Mutex::default(),
            names,
            names_met: Mutex::default(),
            named: AtomicUsize::new(0),
            served: tools
                .iter()
                .map(|t| t["name"].as_str().unwrap().into())
                .collect(),
            adds,
            skills,
            added,
            calls: otherwise["calls"].as_array().unwrap().clone(),
            met: BTreeMap::new(),
            calls_met: BTreeSet::new(),
            hosted: false,
        }
    }

    /// The rows of the calls answered otherwise.
    pub fn calls(&self) -> &[Value] {
        &self.calls
    }

    /// How many edits of the schema's descriptions there are, and the ones met since this was last asked.
    pub fn schemas_met(&self) -> (usize, BTreeSet<usize>) {
        let met = std::mem::take(&mut *self.schemas_met.lock().unwrap());
        (self.schemas.len(), met)
    }

    /// The sentences that call the program by its name, reflow2's words and flo2-core's, and the ones met since this was
    /// last asked.
    pub fn names_met(&self) -> (&[(String, String)], BTreeSet<usize>) {
        let met = std::mem::take(&mut *self.names_met.lock().unwrap());
        (&self.names, met)
    }

    /// reflow2's words for an edit of the schema's descriptions, to name one.
    pub fn schemas_words(&self, edit: usize) -> &str {
        &self.schemas[edit].0
    }

    fn met(&mut self, rule: &'static str) {
        debug_assert!(RULES.iter().any(|(name, _)| *name == rule), "{rule}");
        *self.met.entry(rule).or_default() += 1;
    }

    /// `args` of a recorded call with the answer on the cause, where it writes a finding of a defect that later calls read
    /// ([`GOES_ON_FROM_A_DEFECT`]).
    pub fn say_whether_looked_for(&mut self, capture: &str, tool: &str, args: &mut Value) {
        if capture != GOES_ON_FROM_A_DEFECT {
            return;
        }
        let of_a_defect = |says: &Value| says["fact_type"] == json!("defect");
        let mut said = 0;
        if tool == "record_finding" && of_a_defect(args) {
            let answer = match args["caused_by"].is_string() {
                true => LOOKED_FOR,
                false => NOBODY_LOOKED,
            };
            args["root_cause"] = serde_json::from_str(answer).unwrap();
            said += 1;
        }
        let mut one = |record: &mut Value| {
            if record["node_type"] == "TemporalFact" && of_a_defect(&record["props"]) {
                record["props"]["root_cause"] = json!(NOBODY_LOOKED);
                said += 1;
            }
        };
        match tool {
            "create_node" => one(args),
            "create_nodes" => args["nodes"]
                .as_array_mut()
                .into_iter()
                .flatten()
                .for_each(one),
            _ => {}
        }
        if said > 0 {
            self.met(A_CAUSE_IS_SAID_LOOKED_FOR_OR_NOT);
        }
    }

    /// `reply` without that answer, wherever a record there holds it: whole, or in a receipt by its size, and then
    /// without the receipt's note where nothing else is given by size.
    pub fn without_that_answer(capture: &str, reply: &mut Value) {
        if capture != GOES_ON_FROM_A_DEFECT || !without_the_answer(reply) {
            return;
        }
        without_a_note_on_nothing(&mut reply["result"]["structuredContent"]);
    }

    /// Whether flo2-core has what a hint points to.
    fn has(&self, hint: &str) -> bool {
        // It stands beside a line of `loop_status` on what another design says, which is not read here.
        if hint == "next/external_dependency" {
            return false;
        }
        let call = hint.split_once('/').map_or(hint, |(_, call)| call);
        match call.strip_prefix("get_skill:") {
            Some(skill) => self.skills.contains_key(skill),
            None => self.served.contains(call),
        }
    }

    /// reflow2's words as flo2-core says them.
    pub fn words(&self, theirs: &str) -> String {
        let mut said = theirs.to_string();
        for (n, (theirs, ours)) in self.schemas.iter().enumerate() {
            if said.contains(theirs.as_str()) {
                said = said.replace(theirs.as_str(), ours);
                self.schemas_met.lock().unwrap().insert(n);
            }
        }
        for (theirs, ours) in &self.pairs {
            if said.contains(theirs.as_str()) {
                said = said.replace(theirs.as_str(), ours);
            }
        }
        said = each_named(
            &said,
            "CALL `add_contributor` FIRST with id '",
            "', then",
            &|id| format!("RECORD the Contributor '{id}' FIRST, then"),
        );
        // A link to be drawn by a tool not kept, with the record it goes to.
        said = each_named(
            &said,
            " and draw `documents` from it to `",
            "`; until then",
            &|id| format!(" and draw DOCUMENTS from it to `{id}` with `create_edge`; until then"),
        );
        said = each_named(
            &said,
            "is a delivery claim, so draw `satisfies` to ",
            " for each one that does",
            &|id| {
                format!(
                    "is a delivery claim, so draw SATISFIES to {id} with `create_edge` for each one that does"
                )
            },
        );
        // What an import does with the hidden characters it finds, whose count and kinds stay reflow2's.
        said = each_named(
            &said,
            HIDDEN_IN_A_DOCUMENT[0],
            HIDDEN_IN_A_DOCUMENT[1],
            &|what| {
                format!(
                    "{}{what}{}",
                    TAKEN_OUT_OF_A_DOCUMENT[0], TAKEN_OUT_OF_A_DOCUMENT[1]
                )
            },
        );
        said = said.replace(
            "this server (0.105.0)",
            &format!("this server ({})", env!("CARGO_PKG_VERSION")),
        );
        said = each_named(&said, "Nearest served names: ", ". A step is", &|all| {
            let kept = all
                .split(", ")
                .filter(|n| self.served.contains(*n) || self.skills.contains_key(*n));
            format!(
                "Nearest served names: {}. A step is",
                kept.collect::<Vec<_>>().join(", ")
            )
        });
        self.its_own_name(&self.what_a_tool_takes(&self.what_draws_it(&said)))
    }

    /// `answer` with flo2-core's name in each sentence that calls the program reflow2, and in how many of its texts one
    /// was: for the comparisons that name their own differences beside this one (`crates/host/tests/`).
    pub fn named_as_here(&self, answer: &mut Value) -> usize {
        let before = self.named.load(Ordering::Relaxed);
        each_text(answer, &|text| self.its_own_name(text));
        self.named.load(Ordering::Relaxed) - before
    }

    /// `answer` with what flo2-core adds to a tool named in each list of what that tool takes, and in how many of its texts
    /// a list changed: for the same comparisons.
    pub fn takes_as_here(&self, answer: &mut Value) -> usize {
        let changed = std::cell::Cell::new(0);
        each_text(answer, &|text| {
            let said = self.what_a_tool_takes(text);
            changed.set(changed.get() + usize::from(said != text));
            said
        });
        changed.get()
    }

    /// Each sentence that calls the program reflow2, with flo2-core's name in it.
    fn its_own_name(&self, words: &str) -> String {
        let mut said = words.to_string();
        // Most texts do not name it at all.
        if !said.contains("reflow2") && !said.contains("REFLOW2") {
            return said;
        }
        for (n, (theirs, ours)) in self.names.iter().enumerate() {
            if said.contains(theirs.as_str()) {
                said = said.replace(theirs.as_str(), ours);
                self.names_met.lock().unwrap().insert(n);
                self.named.fetch_add(1, Ordering::Relaxed);
            }
        }
        said
    }

    /// The tools a link is said to be drawn with, but for those not kept: `create_edge` when none is left.
    fn what_draws_it(&self, words: &str) -> String {
        const DRAW: &str = "draw it with ";
        let mut said = String::with_capacity(words.len());
        let mut rest = words;
        while let Some(at) = rest.find(DRAW) {
            let (before, after) = rest.split_at(at + DRAW.len());
            let (all, left) = quoted_names(after, " or ");
            said.push_str(before);
            rest = left;
            if all.is_empty() {
                continue;
            }
            let kept: Vec<String> = all
                .iter()
                .filter(|name| self.served.contains(**name))
                .map(|name| format!("`{name}`"))
                .collect();
            said.push_str(&if kept.is_empty() {
                "`create_edge`".into()
            } else {
                kept.join(" or ")
            });
        }
        said.push_str(rest);
        said
    }

    /// The list of what a tool takes, in the refusal of an argument it does not, with what flo2-core adds to that tool
    /// at its place, and without the one argument of reflow2's not taken, `reasoning_report`'s `map`.
    fn what_a_tool_takes(&self, words: &str) -> String {
        const LISTS: &str = " is not a parameter of this tool; it takes ";
        const REFUSED: &str = "` was refused before it ran";
        let mut said = String::with_capacity(words.len());
        let mut rest = words;
        while let Some(at) = rest.find(LISTS) {
            let (before, after) = rest.split_at(at + LISTS.len());
            said.push_str(before);
            let tool = said.rfind(REFUSED).and_then(|end| {
                let start = said[..end].rfind('`')?;
                Some(said[start + 1..end].to_string())
            });
            let (mut all, left) = quoted_names(after, ", ");
            rest = left;
            if all.is_empty() {
                continue;
            }
            if tool.as_deref() == Some("reasoning_report") {
                all.retain(|name| *name != "map");
            }
            for added in tool
                .and_then(|tool| self.adds.get(&tool))
                .into_iter()
                .flatten()
            {
                if !all.contains(&added.as_str()) {
                    let place = all.iter().position(|name| *name > added.as_str());
                    all.insert(place.unwrap_or(all.len()), added);
                }
            }
            let listed: Vec<String> = all.iter().map(|name| format!("`{name}`")).collect();
            said.push_str(&listed.join(", "));
        }
        said.push_str(rest);
        said
    }

    /// reflow2's reply of `tool` as flo2-core gives it. The second answer says whether a hint was left out, after which
    /// the block of the three first is not reflow2's.
    pub fn reply(&mut self, tool: &str, theirs: &Value, notes: &mut Value) -> (Value, bool) {
        let mut reply = theirs.clone();
        each_text(&mut reply, &|text| self.words(text));
        let mut cut = self.hints(&mut reply, notes);
        // Its whole hint is to run `detect_defects`.
        if tool == "add_component" && remove(&mut reply, "loop_hint") {
            self.met("a hint to a call not kept is left out");
            cut = true;
        }
        match tool {
            "design_identity" => {
                for name in ["origin", "minted_by"] {
                    if remove(&mut reply, name) {
                        self.met("where the design's id came from");
                    }
                }
            }
            "describe_schema" => {
                if remove(&mut reply, "deprecations") {
                    self.met("nothing is going away");
                }
                self.writers(&mut reply);
                if let Some(Value::String(text)) = reply.pointer_mut("/served/description")
                    && let Some(at) = text.find("\n\n⭐ LESSONS THIS DESIGN HOLDS FOR")
                {
                    text.truncate(at);
                    self.met("the lessons are not in the tool list");
                }
            }
            "loop_status" | "graph_report" => self.report(tool, &mut reply),
            "draw_edges" => self.items(&mut reply),
            _ => {}
        }
        (reply, cut)
    }

    /// The hints flo2-core has nothing to point to left out, and a skill's hint with the size of its text here.
    pub fn hints(&mut self, reply: &mut Value, notes: &mut Value) -> bool {
        let mut left_out = false;
        if let Some(items) = reply
            .pointer_mut("/cues/items")
            .and_then(Value::as_array_mut)
        {
            let before = items.len();
            items.retain(|hint| self.has(hint["cue"].as_str().unwrap_or_default()));
            left_out |= items.len() < before;
            for hint in items.iter_mut() {
                let size = hint["args"]["name"]
                    .as_str()
                    .and_then(|name| self.skills.get(name));
                if let (Some(size), Some(said)) = (size.copied(), hint.get_mut("size_chars")) {
                    *said = json!(size);
                }
            }
            if items.is_empty() {
                remove(reply, "cues");
            }
        }
        if let Some(ids) = notes.get_mut("reflow2/cues").and_then(Value::as_array_mut) {
            let before = ids.len();
            ids.retain(|id| self.has(id.as_str().unwrap_or_default()));
            left_out |= ids.len() < before;
            if ids.is_empty() {
                remove(notes, "reflow2/cues");
            }
        }
        if left_out {
            self.met("a hint to a call not kept is left out");
        }
        left_out
    }

    /// The tools that write a record's type or draw a link, but for those not kept.
    fn writers(&mut self, v: &mut Value) {
        match v {
            Value::Array(items) => items.iter_mut().for_each(|v| self.writers(v)),
            Value::Object(map) => {
                for name in ["written_by", "drawn_by"] {
                    let Some(all) = map.get(name).map(names) else {
                        continue;
                    };
                    let kept: Vec<&String> = all
                        .iter()
                        .filter(|tool| self.served.contains(*tool))
                        .collect();
                    if kept.len() == all.len() {
                        continue;
                    }
                    self.met("a writer not kept");
                    let none = kept.is_empty();
                    let kept = json!(kept);
                    map.insert(name.into(), kept);
                    if none && name == "written_by" {
                        map.entry("no_typed_writer").or_insert(json!(
                            "No typed tool writes this type; `create_node` does, validated against its properties."
                        ));
                    }
                }
                map.values_mut().for_each(|v| self.writers(v));
            }
            _ => {}
        }
    }

    /// `loop_status` and `graph_report`: nothing read outside the design, the program by its own name, and each
    /// section's own call.
    fn report(&mut self, tool: &str, reply: &mut Value) {
        for name in OUTSIDE {
            if remove(reply, name) {
                self.met("what is read outside the design");
            }
        }
        if reply.get("served_by").is_some() {
            reply["served_by"] =
                json!({"flo2_core_version": env!("CARGO_PKG_VERSION"), "stale": false});
            self.met("the program's own name and version");
        }
        if tool != "loop_status" {
            return;
        }
        const ELSEWHERE: [&str; 2] = ["confirmation_ledger", "detect_defects"];
        for section in rows_mut(reply, "not_computed") {
            if ELSEWHERE.contains(&section["call"].as_str().unwrap_or_default()) {
                section["call"] = json!(ITS_OWN_CALL);
                self.met("a section's own call");
            }
        }
        for line in rows_mut(reply, "next") {
            for call in ELSEWHERE {
                let theirs = format!("Call {call} on its own");
                let said = line.as_str().unwrap_or_default();
                *line = json!(said.replace(&theirs, &format!("Call {ITS_OWN_CALL} on its own")));
            }
        }
        // What the lines say of what is not read here.
        let outside = ["YOUR UNEXPORTED", "THIS DESIGN HAS NEVER BEEN EXPORTED"];
        if let Some(next) = reply.get_mut("next").and_then(Value::as_array_mut) {
            next.retain(|line| {
                let line = line.as_str().unwrap_or_default();
                !outside.iter().any(|start| line.starts_with(start))
                    && !line.contains("wait on this design's owner")
                    && !line.contains("links into design ")
            });
        }
    }

    /// `draw_edges`' items: a refusal in the words of an item, not of a tool, and the two retired tools not known.
    fn items(&mut self, reply: &mut Value) {
        if remove(reply, "deprecation_notice") {
            self.met("a retired link tool");
        }
        for failure in rows_mut(reply, "failures") {
            let tool = failure["tool"].as_str().unwrap_or_default().to_string();
            let mut words = failure["error"].as_str().unwrap_or_default().to_string();
            for (theirs, ours) in &self.link_edits {
                words = words.replace(theirs.as_str(), ours);
            }
            if ["verifies", "gate_on"].contains(&tool.as_str()) {
                words = "is not a typed edge helper".into();
            }
            if !self.served.contains(&tool) {
                let version = env!("CARGO_PKG_VERSION");
                words = words
                    .replace(
                        &format!("`{tool}` was refused before it ran: its arguments do not fit its published input schema"),
                        &format!("`{tool}` was refused before it ran: its arguments do not fit the arguments `draw_edges` takes for `{tool}`"),
                    )
                    .replace(
                        &format!("If nothing listed is what you meant, your client's tool list may predate this server ({version}). Reconnect (a new session) to refresh the schema.\n"),
                        "",
                    )
                    .replace(&format!("call `{tool}` again"), &format!("send the `{tool}` item again"));
            }
            failure["error"] = json!(without_quotes(&as_no_helper(&words)));
        }
    }

    /// The members flo2-core puts beside a record or a writer taken off a reply of `tool`, at any depth
    /// (`beside_a_writer` of `added.json`).
    pub fn without_what_is_beside(&self, tool: &str, reply: &mut Value) {
        let beside = self.added["beside_a_writer"].as_array().unwrap().iter();
        let beside: Vec<String> = beside
            .filter(|row| names(&row["tools"]).iter().any(|t| t == tool))
            .map(|row| row["member"].as_str().unwrap().into())
            .collect();
        without_members(reply, &beside);
    }

    /// flo2-core's reply with what it adds taken off, and what neither side is held to.
    fn ours(&mut self, tool: &str, reply: &mut Value) {
        for row in self.added["on_every_write"].as_array().unwrap() {
            remove(reply, row["field"].as_str().unwrap());
        }
        for row in self.added["fields"].as_array().unwrap() {
            if row["tool"] == tool {
                remove(reply, row["field"].as_str().unwrap());
            }
        }
        self.without_what_is_beside(tool, reply);
        if without_status_moves(reply) {
            self.met(A_STATUS_SAYS_HOW_IT_MOVED);
            without_a_note_on_nothing(reply);
        }
        remove(reply, "index_rebuilt");
        if remove(reply, "reasoning_steps") {
            self.met("the steps of reasoning a file holds");
        }
        remove(reply, "since_export_unavailable");
        for failure in rows_mut(reply, "failures") {
            let words = failure["error"].as_str().unwrap_or_default().to_string();
            failure["error"] = json!(without_quotes(&as_no_helper(&words)));
        }
    }

    /// Where flo2-core's answer differs from reflow2's, but for what is named: nothing when it is the same. `at` is the
    /// capture, the design and the call's label.
    pub fn differences(
        &mut self,
        at: (&str, &str, &str),
        call: &Value,
        theirs: &Answer,
        ours: &Answer,
        so_far: &mut SoFar,
    ) -> Vec<String> {
        let named = *self.named.get_mut();
        let found = self.found(at, call, theirs, ours, so_far);
        if *self.named.get_mut() > named {
            self.met(ITS_OWN_NAME);
        }
        found
    }

    fn found(
        &mut self,
        at: (&str, &str, &str),
        call: &Value,
        theirs: &Answer,
        ours: &Answer,
        so_far: &mut SoFar,
    ) -> Vec<String> {
        let (mut theirs, mut ours) = (theirs.clone(), ours.clone());
        if let (Answer::Reply { data: theirs, .. }, Answer::Reply { data: ours, .. }) =
            (&mut theirs, &mut ours)
        {
            a_mark_of_a_record_that_moved(ours, theirs);
        }
        let (theirs, ours) = (&theirs, &ours);
        let tool = call["tool"].as_str().unwrap();
        let args = &call["args"];
        let row = self.calls.iter().position(|row| {
            row.get("hosted")
                .is_none_or(|hosted| *hosted == json!(self.hosted))
                && row["capture"] == at.0
                && row["label"] == at.2
                && row.get("design").is_none_or(|design| design == at.1)
        });
        let mut put = Vec::new();
        if let Some(n) = row {
            self.calls_met.insert(n);
            self.met("one call answered otherwise");
            let row = self.calls[n].clone();
            if row.get("not_held").is_some() {
                return Vec::new();
            }
            if let Some(start) = row["refuses"].as_str() {
                return match ours {
                    Answer::Refused { words, .. } if words.starts_with(start) => Vec::new(),
                    other => vec![format!(
                        "a refusal that starts {start:?} was expected, and it answered {other:?}"
                    )],
                };
            }
            put = row["answers"].as_array().cloned().unwrap_or_default();
            if let Some(says) = row["says"].as_array() {
                let said = |text: &str| {
                    says.iter().fold(text.to_string(), |text, pair| {
                        text.replace(pair[0].as_str().unwrap(), pair[1].as_str().unwrap())
                    })
                };
                let mut theirs = theirs.clone();
                match &mut theirs {
                    Answer::Reply { data, .. } => each_text(data, &said),
                    Answer::Refused { words, .. } => *words = said(words),
                }
                return self.compared(tool, args, &theirs, ours, &put, so_far);
            }
            if let Some(reply) = row.get("whole") {
                let theirs = Answer::Reply {
                    data: reply.clone(),
                    notes: Value::Null,
                };
                return self.compared(tool, args, &theirs, ours, &put, so_far);
            }
        }
        self.compared(tool, args, theirs, ours, &put, so_far)
    }

    fn compared(
        &mut self,
        tool: &str,
        args: &Value,
        theirs: &Answer,
        ours: &Answer,
        put: &[Value],
        so_far: &mut SoFar,
    ) -> Vec<String> {
        // Two refusals in place of an answer.
        if let (Answer::Reply { data, .. }, Answer::Refused { words, .. }) = (theirs, ours) {
            if tool == "scan_nodes"
                && data["total"] == json!(0)
                && words.contains("is not a node type in this schema")
            {
                self.met("no type by that name");
                return Vec::new();
            }
            let name = data["name"].as_str().unwrap_or_default();
            if tool == "get_instructions" && args["section"] == "vscode-terminal-route" {
                self.met("the instructions");
                return Vec::new();
            }
            if tool == "get_skill"
                && words.contains("no skill named")
                && !self.skills.contains_key(name)
            {
                self.met("no skill by that name");
                return Vec::new();
            }
        }
        let (theirs, ours) = match (theirs, ours) {
            (
                Answer::Refused {
                    words: theirs,
                    code: a,
                },
                Answer::Refused {
                    words: ours,
                    code: b,
                },
            ) => {
                let theirs = so_far.here(&self.words(theirs));
                let lead = |words: &str| {
                    words
                        .split("This server carries ")
                        .next()
                        .unwrap()
                        .to_string()
                };
                if tool == "get_skill" && theirs.contains("no skill named") {
                    self.met("no skill by that name");
                    return difference(&json!(lead(ours)), &json!(lead(&theirs)), "")
                        .into_iter()
                        .collect();
                }
                let mut found: Vec<String> = difference(&json!(ours), &json!(theirs), "")
                    .into_iter()
                    .collect();
                if !found.is_empty()
                    && (ours.contains('…') || theirs.contains('…'))
                    && without_quotes(ours) == without_quotes(&theirs)
                {
                    self.met("a description quoted is cut elsewhere");
                    found.clear();
                }
                if a.is_some() && a != b {
                    found.push(format!("the refusal's code: here {b:?}, reflow2 {a:?}"));
                }
                return found;
            }
            (
                Answer::Reply {
                    data: theirs,
                    notes: a,
                },
                Answer::Reply {
                    data: ours,
                    notes: b,
                },
            ) => ((theirs, a), (ours, b)),
            _ => return vec![format!("here {ours:?}\n  reflow2 {theirs:?}")],
        };
        let ((theirs, their_notes), (ours, our_notes)) = (theirs, ours);
        if tool == "import_graph" {
            let wrong = self.what_an_import_kept(ours, theirs, so_far);
            if !wrong.is_empty() {
                return wrong;
            }
        }
        let (mut a, mut a_notes) = (ours.clone(), our_notes.clone());
        let mut there = theirs.clone();
        let wrong = self.a_part_is_not_the_whole(tool, &mut a, &mut there);
        if !wrong.is_empty() {
            return wrong;
        }
        if tool == "loop_status" && a_step_is_said_by_its_rule(&a, &mut there) > 0 {
            self.met(A_STEP_IS_SAID_BY_ITS_RULE);
        }
        if the_file_is_behind(tool, &mut a, &there) {
            self.met(THE_EXPORTED_FILE_IS_BEHIND);
        }
        let theirs = &there;
        self.ours(tool, &mut a);
        if tool == "export_graph"
            && !so_far.kept.is_empty()
            && let Err(wrong) = without_what_was_kept(&mut a, &so_far.kept)
        {
            return vec![wrong];
        }
        let mut b_notes = their_notes.clone();
        let (mut b, cut) = self.reply(tool, theirs, &mut b_notes);
        for change in put {
            set_at(&mut b, change["at"].as_str().unwrap(), &change["is"]);
        }
        if let (Some(ours), Some(theirs)) = (a["prompts"].as_array(), b["prompts"].as_array()) {
            for (ours, theirs) in ours.iter().zip(theirs) {
                if let (Some(ours), Some(theirs)) = (ours["id"].as_str(), theirs["id"].as_str()) {
                    so_far.prompts.insert(theirs.into(), ours.into());
                }
            }
        }
        each_text(&mut b, &|text| so_far.here(text));
        self.said_once(&mut a, &mut b, (&mut a_notes, &mut b_notes), cut, so_far);
        match tool {
            "loop_status" if b["session"].is_object() => self.met("the session's own counts"),
            "export_graph" if b["stamp"].is_object() => self.met("the file says who wrote it"),
            _ => {}
        }
        if without_the_type_more(tool, &mut a, &b) {
            self.met(A_TYPE_MORE);
        }
        if tool == "search_design" {
            an_age_is_counted_to_today(&mut a, &mut b, today());
        }
        [&mut a, &mut b]
            .into_iter()
            .for_each(|reply| neutral(tool, reply));
        if let Some(found) = self.its_own_text(tool, &a, &b) {
            return found;
        }
        match tool {
            "external_dependency"
                if a["export_baseline"]["taken"] == json!(false)
                    && b.get("export_baseline").is_none() =>
            {
                remove(&mut a, "export_baseline");
                self.met("a file is read on the caller's machine");
            }
            // The process a claim is made in is the holder's, and its number is not reflow2's.
            "claim_region" if b["seat"].as_str().is_some_and(|seat| seat.contains('<')) => {
                for name in ["seat", "liveness"] {
                    remove(&mut a, name);
                    remove(&mut b, name);
                }
                self.met("a seat is the holder's");
            }
            // A design held in memory has no name of its own in reflow2, and one in a folder has the folder's.
            "design_identity" if b["label"].is_null() || b["label"] == "<the folder's name>" => {
                for name in ["label", "note"] {
                    remove(&mut a, name);
                    remove(&mut b, name);
                }
            }
            _ => {}
        }
        if tool == "describe_schema" {
            // The lessons are held whole by `reflow2_skills_and_instructions.rs`: here, that the same ones are given.
            let (here, there) = (lessons(&mut a), lessons(&mut b));
            if !there.is_empty() && here != there {
                return vec![format!("the lessons: here {here:?}, reflow2 {there:?}")];
            }
            for argument in args["tool"]
                .as_str()
                .and_then(|t| self.adds.get(t))
                .into_iter()
                .flatten()
            {
                for schema in ["/input_schema/properties", "/served/inputSchema/properties"] {
                    if let Some(properties) = a.pointer_mut(schema) {
                        remove(properties, argument);
                    }
                }
            }
        }
        let mut found: Vec<String> = difference(&a, &b, "").into_iter().collect();
        let held = b.get("budget").is_some() || args.get("budget_chars").is_some();
        if tool == "describe_schema" && !found.is_empty() && held {
            found = self.texts_cut_alike(
                (&a, &b),
                [&a, &b].map(|reply| reply.get("budget").is_some()),
                "",
            );
        }
        let cut = tool != "describe_schema" && [&a, &b].iter().any(|reply| is_cut(reply));
        if !found.is_empty() && cut && shape(&a) == shape(&b) {
            self.met("cut to another size");
            return Vec::new();
        }
        if found.is_empty() && !their_notes.is_null() && !our_notes.is_null() {
            found.extend(difference(&a_notes, &b_notes, "the notes"));
        }
        found
    }

    /// Where flo2-core says that a requirement waits on an answer, or is covered in part, and reflow2 says it is
    /// delivered: `theirs` made what the links as they stand make of it, and what flo2-core says of it taken off `ours`.
    /// Only what `ours` names in `delivery_standing` is read so, and only from delivered to not: anything else that
    /// differs is still there afterwards, and what cannot be from those links is said here.
    pub fn a_part_is_not_the_whole(
        &mut self,
        tool: &str,
        ours: &mut Value,
        theirs: &mut Value,
    ) -> Vec<String> {
        if tool == "graph_report" && ours["text"].is_string() && theirs["text"].is_string() {
            without_what_did_not_look(ours);
            return self.a_part_in_the_document(ours, theirs);
        }
        let Some(standing) = ours
            .as_object_mut()
            .and_then(|map| map.remove("delivery_standing"))
        else {
            return Vec::new();
        };
        let waits = waits(&standing);
        let mut wrong = Vec::new();
        let mut read = 0;
        for list in ["items", "added_after_baseline"] {
            if tool != "arrival_delta" {
                break;
            }
            let there = rows_mut(ours, list).map(|row| row.clone());
            let there: Vec<Value> = there.collect();
            for (here, theirs) in there.iter().zip(rows_mut(theirs, list)) {
                let id = here["item_id"].as_str().unwrap_or_default();
                if here["item_id"] != theirs["item_id"] || !waits.contains(id) {
                    continue;
                }
                if theirs["outcome"] != "delivered" || here["outcome"] == "delivered" {
                    wrong.push(format!(
                        "{id} waits on an answer: here {}, reflow2 {}",
                        here["outcome"], theirs["outcome"]
                    ));
                    continue;
                }
                read += 1;
                theirs["outcome"] = here["outcome"].clone();
                if let Some(due) = here.get("now_due_at") {
                    theirs["now_due_at"] = due.clone();
                }
            }
        }
        if tool == "arrival_delta" && read > 0 {
            // An obligation that waits is missed, and a moment with one missed is not ready.
            let (here, there) = (
                names(&ours["missed_obligations"]),
                names(&theirs["missed_obligations"]),
            );
            let more: Vec<&String> = here.iter().filter(|id| !there.contains(id)).collect();
            if more.iter().all(|id| waits.contains(id.as_str())) && !more.is_empty() {
                theirs["missed_obligations"] = ours["missed_obligations"].clone();
                theirs["ready_to_cut"] = json!(false);
            }
        }
        if tool == "graph_report" {
            read += delivery_line(&mut ours["delivery"], &mut theirs["delivery"], &mut wrong);
        }
        if ["graph_report", "loop_status"].contains(&tool) {
            read += open_increments(ours, theirs, !waits.is_empty(), &mut wrong);
        }
        if tool == "closure_report" {
            read += traceability(ours, theirs, waits.len(), &mut wrong);
        }
        for list in ["items", "top_gaps"] {
            if ["detect_gaps", "graph_report"].contains(&tool) {
                read += findings_that_wait(ours, theirs, list, &waits);
                let asked = rests_on_what_is_asked(&standing, &ours[list]);
                if findings_that_wait(ours, theirs, list, &asked) > 0 {
                    self.met(A_PLANNED_FUNCTION_IS_ASKED_ABOUT);
                }
            }
        }
        if tool == "loop_status"
            && let Some(rows) = theirs
                .get_mut("awaiting_word")
                .and_then(Value::as_array_mut)
        {
            // Nobody is asked to close what waits on an answer.
            let before = rows.len();
            rows.retain(|row| !waits.contains(row["node_id"].as_str().unwrap_or_default()));
            read += before - rows.len();
        }
        if read > 0 {
            self.met(A_PART_IS_NOT_THE_WHOLE);
        }
        wrong
    }

    /// The same in the report as a document, which says the two counts and names no requirement: the delivery line's two
    /// numbers, and what flo2-core says after them.
    fn a_part_in_the_document(&mut self, ours: &mut Value, theirs: &mut Value) -> Vec<String> {
        const NOT_SAID: &str = " read as not said: ";
        let (here, there) = (
            ours["text"].as_str().unwrap_or_default().to_string(),
            theirs["text"].as_str().unwrap_or_default().to_string(),
        );
        let line = |text: &str| {
            text.lines()
                .find(|line| line.starts_with("Delivered: **"))
                .map(String::from)
        };
        let (Some(a), Some(b)) = (line(&here), line(&there)) else {
            return Vec::new();
        };
        let number = |line: &str, before: &str, after: &str| -> Option<u64> {
            let rest = &line[line.find(before)? + before.len()..];
            rest[..rest.find(after)?].parse().ok()
        };
        let delivered = |line: &str| number(line, "Delivered: **", "**");
        let satisfied = |line: &str| number(line, "requirement(s) (", " satisfied)");
        let said = a
            .find(NOT_SAID)
            .and_then(|at| a[..at].rsplit_once("**").map(|(before, _)| before))
            .and_then(|before| before.rsplit_once("**"))
            .and_then(|(_, n)| n.parse::<u64>().ok())
            .unwrap_or(0);
        // What is said after the two numbers and what they are worked out from.
        let after = a.find("status field.").unwrap_or(a.len());
        let own = [" **", " `graph_report` as JSON"].map(|starts| a[after..].find(starts));
        let without = match own.into_iter().flatten().min() {
            Some(at) => a[..after + at].to_string(),
            None => a.clone(),
        };
        let (Some(d), Some(s), Some(theirs_d), Some(theirs_s)) =
            (delivered(&a), satisfied(&a), delivered(&b), satisfied(&b))
        else {
            return Vec::new();
        };
        // Those recovered by inference are said in a sentence of their own, which is not there when there is none.
        const INFERRED: &str = " further requirement(s) have a complete thread";
        const TO_ITS_END: &str = "satisfying it proves nothing.";
        let sentence = |line: &str| -> Option<(u64, String)> {
            let at = line.find(INFERRED)?;
            let from = line[..at].rfind(' ')?;
            let end = at + line[at..].find(TO_ITS_END)? + TO_ITS_END.len();
            Some((
                line[from + 1..at].parse().ok()?,
                line[from..end].to_string(),
            ))
        };
        let (inferred, theirs_inferred) = (sentence(&without), sentence(&b));
        let count = |of: &Option<(u64, String)>| of.as_ref().map_or(0, |(n, _)| *n);
        if theirs_d + count(&theirs_inferred) != d + count(&inferred) + said || theirs_s < s {
            return vec![format!(
                "the delivery line: {said} not said, here {d} delivered and {s} satisfied, reflow2 {theirs_d} and \
                 {theirs_s}"
            )];
        }
        let b_inferred = theirs_inferred.map_or(String::new(), |(_, text)| text);
        let text = inferred.map_or(String::new(), |(_, text)| text);
        let as_here = b
            .replacen(&b_inferred, &text, usize::from(!b_inferred.is_empty()))
            .replacen(&format!("**{theirs_d}**"), &format!("**{d}**"), 1)
            .replacen(
                &format!("({theirs_s} satisfied)"),
                &format!("({s} satisfied)"),
                1,
            );
        let (here, there) = open_increments_in_the_document(
            &here.replacen(&a, &without, 1),
            &there.replacen(&b, &as_here, 1),
        );
        if ours["text"] != json!(here) || theirs["text"] != json!(there) {
            self.met(A_PART_IS_NOT_THE_WHOLE);
        }
        ours["text"] = json!(here);
        theirs["text"] = json!(there);
        Vec::new()
    }

    /// Whether an import says it kept what it replaced exactly where reflow2's own reply counts a value it changed or
    /// removed: how many records, each with where. The field itself is one of `added.json`, taken off after this.
    /// What it kept is remembered, for a later export.
    fn what_an_import_kept(
        &mut self,
        ours: &Value,
        theirs: &Value,
        so_far: &mut SoFar,
    ) -> Vec<String> {
        let replaced = ["properties_changed", "properties_removed"]
            .iter()
            .filter_map(|name| theirs[*name].as_object())
            .flat_map(Map::values)
            .filter_map(Value::as_u64)
            .sum::<u64>();
        let kept = &ours["prior_state_preserved"];
        if replaced == 0 {
            return match kept.is_null() {
                true => Vec::new(),
                false => vec![format!("nothing was replaced, and it says it kept {kept}")],
            };
        }
        let nodes = kept["nodes"].as_array().map_or(&[][..], Vec::as_slice);
        let where_kept =
            |row: &Value| row["node_id"].is_string() && !names(&row["preserved_in"]).is_empty();
        let count = kept["count"].as_u64().unwrap_or(0);
        if count == 0 || count > replaced || nodes.is_empty() || !nodes.iter().all(where_kept) {
            return vec![format!(
                "{replaced} values were replaced, and what it says it kept is {kept}"
            )];
        }
        if ours["checked_only"] != json!(true) {
            let snapshots = nodes.iter().flat_map(|row| names(&row["preserved_in"]));
            so_far.kept.extend(snapshots);
        }
        self.met(WHAT_AN_IMPORT_KEPT);
        Vec::new()
    }

    /// Where two answers held to a size differ in more than where a text is cut: each text the same, or cut by one or
    /// both, and then the same as far as both go, an edit reflow2's cut runs through read as far as it goes.
    fn texts_cut_alike(
        &mut self,
        (a, b): (&Value, &Value),
        shortened: [bool; 2],
        at: &str,
    ) -> Vec<String> {
        match (a, b) {
            (Value::Object(x), Value::Object(y)) => {
                let names: BTreeSet<&String> = x.keys().chain(y.keys()).collect();
                let names = names.into_iter().filter(|name| *name != "budget");
                let none = Value::Null;
                let inner = |map: &'_ Map<String, Value>, name: &str| {
                    map.get(name).cloned().unwrap_or(none.clone())
                };
                names
                    .flat_map(|name| {
                        self.texts_cut_alike(
                            (&inner(x, name), &inner(y, name)),
                            shortened,
                            &format!("{at}.{name}"),
                        )
                    })
                    .collect()
            }
            // Shorter words leave room for another row: the rows both give are the same, and only a list a budget
            // shortened gives fewer.
            (Value::Array(x), Value::Array(y))
                if x.len() == y.len() || shortened[usize::from(x.len() > y.len())] =>
            {
                if x.len() != y.len() {
                    self.met("cut to another size");
                }
                let pairs = x.iter().zip(y).enumerate();
                pairs
                    .flat_map(|(n, (x, y))| {
                        self.texts_cut_alike((x, y), shortened, &format!("{at}[{n}]"))
                    })
                    .collect()
            }
            (Value::String(x), Value::String(y))
                if x != y && (x.ends_with('…') || y.ends_with('…')) =>
            {
                let (x, y) = (x.trim_end_matches('…'), y.trim_end_matches('…'));
                let alike = |x: &str, y: &str| x.starts_with(y) || y.starts_with(x);
                let through_an_edit = || {
                    let mut edits = self.schemas.iter().chain(&self.pairs).chain(&self.names);
                    edits.any(|(theirs, ours)| {
                        let starts = y.char_indices().map(|(n, _)| n);
                        starts.into_iter().any(|n| {
                            let ends = theirs.starts_with(&y[n..]) && x.is_char_boundary(n);
                            ends && x.get(..n) == Some(&y[..n]) && alike(&x[n..], ours)
                        })
                    })
                };
                if alike(x, y) || through_an_edit() {
                    self.met("cut to another size");
                    return Vec::new();
                }
                difference(a, b, at).into_iter().collect()
            }
            _ => difference(a, b, at).into_iter().collect(),
        }
    }

    /// A hint's end-of-batch step named once in a batch, as reflow2 names it where its design keeps a usage file, which
    /// a design held in memory does not: set aside once the same connection was offered it.
    fn said_once(
        &mut self,
        a: &mut Value,
        b: &mut Value,
        (a_notes, b_notes): (&mut Value, &mut Value),
        cut: bool,
        so_far: &mut SoFar,
    ) {
        let (here, there) = (offered(a, a_notes), offered(b, b_notes));
        let gone: Vec<&String> = there.difference(&here).collect();
        let once = !gone.is_empty()
            && here.is_subset(&there)
            && gone
                .iter()
                .all(|h| BATCH.contains(&h.as_str()) && so_far.offered.contains(*h));
        if once {
            self.met("a step of the batch is said once");
        }
        so_far.offered.extend(here);
        if once || cut {
            for reply in [a, b] {
                remove(reply, "cues");
                if once {
                    remove(reply, "loop_hint");
                }
            }
            *a_notes = Value::Null;
            *b_notes = Value::Null;
        }
    }

    /// The three tools whose reply is a text of flo2-core's own, or a search of it: what of the reply is reflow2's.
    /// Each is held whole by its own test in `crates/tools/tests/`.
    fn its_own_text(&mut self, tool: &str, a: &Value, b: &Value) -> Option<Vec<String>> {
        let mut found = Vec::new();
        let keys = |v: &Value, but: &[&str]| -> BTreeSet<String> {
            let map = v.as_object().cloned().unwrap_or_else(Map::new);
            map.keys()
                .filter(|k| !but.contains(&k.as_str()))
                .cloned()
                .collect()
        };
        let mut same_keys = |but: &[&str]| {
            if keys(a, but) != keys(b, but) {
                found.push(format!(
                    "fields: here {:?}, reflow2 {:?}",
                    keys(a, but),
                    keys(b, but)
                ));
            }
        };
        match tool {
            "get_skill" => {
                self.met("the texts of the skills");
                same_keys(&["body", "body_bytes", "budget", "cues", "requested_as"]);
                let kept_as = match b["name"].as_str().unwrap_or_default() {
                    "onboarding" => "where-does-it-go",
                    "ci-gate" => "build-gate",
                    name => name,
                };
                let ranked = |v: &Value| {
                    let shown = v["lessons"]["items"].as_array().into_iter().flatten();
                    let shown = shown.filter_map(|i| i["id"].as_str()).map(String::from);
                    shown
                        .chain(names(&v["lessons"]["withheld_ids"]))
                        .collect::<Vec<_>>()
                };
                if a["name"] != kept_as || ranked(a) != ranked(b) {
                    found.push(format!("the skill or its lessons: here {a}, reflow2 {b}"));
                }
            }
            "get_instructions" => {
                self.met("the instructions");
                same_keys(&["instructions", "instructions_bytes", "budget"]);
                let sections = |v: &Value| {
                    let all = v["sections"].as_array().into_iter().flatten();
                    let all = all.filter_map(|s| s["section"].as_str()).map(String::from);
                    all.filter(|s| s != "vscode-terminal-route")
                        .collect::<Vec<_>>()
                };
                if sections(a) != sections(b) {
                    found.push("the sections".into());
                }
            }
            "find_tools" => {
                self.met("the tools searched");
                same_keys(&[
                    "schemas_left_out",
                    "relations",
                    "also_see",
                    "near_miss",
                    "what_joins",
                    "note",
                ]);
                if a["searched"] != self.served.len() {
                    found.push(format!("the tools searched: {}", a["searched"]));
                }
                for theirs in b["items"].as_array().into_iter().flatten() {
                    let name = &theirs["tool"];
                    let ours = a["items"].as_array().into_iter().flatten();
                    let Some(ours) = ours.into_iter().find(|i| i["tool"] == *name) else {
                        continue;
                    };
                    let mut takes: BTreeSet<String> =
                        names(&theirs["parameters"]).into_iter().collect();
                    let adds = name
                        .as_str()
                        .and_then(|n| self.adds.get(n))
                        .into_iter()
                        .flatten();
                    let on_every_write = ["as_read", "working_on"];
                    takes.extend(
                        adds.filter(|a| !on_every_write.contains(&a.as_str()))
                            .cloned(),
                    );
                    if *name == "reasoning_report" {
                        // The one argument of reflow2's not taken: the map of a proof search.
                        takes.remove("map");
                    }
                    let here: BTreeSet<String> = names(&ours["parameters"]).into_iter().collect();
                    if here != takes {
                        found.push(format!("{name} takes: here {here:?}, reflow2 {takes:?}"));
                    }
                }
            }
            _ => return None,
        }
        Some(found)
    }
}

/// `v` without the answer on the cause of a defect; whether one was given by its size.
fn without_the_answer(v: &mut Value) -> bool {
    match v {
        Value::Object(map) => {
            let kept = map.get("root_cause").and_then(Value::as_str);
            if kept.is_some_and(|kept| [NOBODY_LOOKED, LOOKED_FOR].contains(&kept)) {
                map.remove("root_cause");
            }
            let mut by_size = false;
            if let Some(Value::Object(elided)) = map.get_mut("elided")
                && elided.get("root_cause") == Some(&json!(LOOKED_FOR.len()))
            {
                elided.remove("root_cause");
                by_size = true;
                if elided.is_empty() {
                    map.remove("elided");
                }
            }
            for v in map.values_mut() {
                by_size |= without_the_answer(v);
            }
            by_size
        }
        Value::Array(items) => {
            let mut by_size = false;
            for v in items {
                by_size |= without_the_answer(v);
            }
            by_size
        }
        _ => false,
    }
}

/// Every requirement `delivery_standing` names as waiting on an answer or covered in part, on its own or on its pieces.
fn waits(standing: &Value) -> BTreeSet<String> {
    let mut waits = BTreeSet::new();
    for part in ["not_said", "in_part"] {
        let items = standing[part]["items"].as_array().into_iter().flatten();
        waits.extend(items.filter_map(|row| Some(row["requirement_id"].as_str()?.to_string())));
        waits.extend(names(
            &standing[part]["waiting_on_their_pieces"]["requirement_ids"],
        ));
    }
    waits
}

/// Every requirement that rests on a function `delivery_standing` asks of whether it is built, and every whole split into
/// one, as the findings of `rows` on a split name the whole and its pieces: `delivery_standing` names the first alone.
fn rests_on_what_is_asked(standing: &Value, rows: &Value) -> BTreeSet<String> {
    let splits: Vec<(String, Vec<String>)> = rows
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| row["gap_source"] == "decomposition_coverage")
        .filter_map(|row| {
            let said = row["evidence"].as_str()?.split_once("on record: ")?.1;
            let (whole, pieces) = said.split_once(". ")?.0.split_once(" <- ")?;
            Some((
                whole.to_string(),
                pieces.split(", ").map(String::from).collect(),
            ))
        })
        .collect();
    let asked = standing["whether_built"]["items"].as_array();
    let mut all: BTreeSet<String> = asked
        .into_iter()
        .flatten()
        .flat_map(|row| names(&row["requirement_ids"]))
        .collect();
    while let Some((whole, _)) = splits
        .iter()
        .find(|(whole, pieces)| !all.contains(whole) && pieces.iter().any(|id| all.contains(id)))
    {
        all.insert(whole.clone());
    }
    all
}

/// A count a value holds, none being no such member; and the member taken off.
/// Take the record type that reflow2's schema does not have out of a file's stamp, or out of the schema, described: the type with
/// its values, its place in the count, and the version that brought it. Anything else of them that differs still does.
fn without_the_type_more(tool: &str, ours: &mut Value, theirs: &Value) -> bool {
    const RISK: &str = "Risk";
    let taken = |list: Option<&mut Value>, is_it: &dyn Fn(&Value) -> bool| {
        let list = list.and_then(Value::as_array_mut);
        list.is_some_and(|list| {
            let all = list.len();
            list.retain(|one| !is_it(one));
            list.len() < all
        })
    };
    match tool {
        "describe_schema" => taken(ours.get_mut("node_types"), &|one| one["node_type"] == RISK),
        "export_graph" if theirs["stamp"]["schema_version"] == json!(1) => {
            let Some(stamp) = ours.get_mut("stamp") else {
                return false;
            };
            if stamp["schema_version"] != json!(2)
                || !taken(stamp.get_mut("node_type_names"), &|one| one == RISK)
            {
                return false;
            }
            stamp["schema_version"] = json!(1);
            stamp["node_types"] = json!(stamp["node_types"].as_u64().map(|n| n - 1));
            if let Some(values) = stamp["enum_values"].as_object_mut() {
                values.retain(|property, _| !property.starts_with("Risk."));
            }
            true
        }
        _ => false,
    }
}

fn take_count(v: &mut Value, name: &str) -> u64 {
    v.as_object_mut()
        .and_then(|map| map.remove(name))
        .and_then(|n| n.as_u64())
        .unwrap_or(0)
}

/// `graph_report`'s delivery line: what reflow2 counts as delivered is what is counted so here with what is not said, and
/// a split that waits in part may be among it; and what it counts as satisfied is with what only a silent link satisfies.
fn delivery_line(ours: &mut Value, theirs: &mut Value, wrong: &mut Vec<String>) -> usize {
    if !ours.is_object() || !theirs.is_object() {
        return 0;
    }
    let said = [
        "satisfied_not_said",
        "not_said",
        "in_part",
        "on_a_check_that_shows_less",
    ]
    .map(|name| take_count(ours, name));
    let [silent, not_said, in_part, _] = said;
    let of = |v: &Value, names: &[&str]| -> u64 {
        names.iter().filter_map(|name| v[*name].as_u64()).sum()
    };
    let both = ["delivered", "inferred_only"];
    let (here, there) = (of(ours, &both), of(theirs, &both));
    let least = here + not_said;
    if !(least..=least + in_part).contains(&there)
        || of(theirs, &["satisfied"]) != of(ours, &["satisfied"]) + silent
    {
        wrong.push(format!(
            "the delivery line: {said:?}, here {ours}, reflow2 {theirs}"
        ));
        return 0;
    }
    for name in ["delivered", "inferred_only", "satisfied"] {
        theirs[name] = ours[name].clone();
    }
    usize::from(silent + not_said + in_part > 0)
}

/// The open increments: what reflow2 counts as delivered of one is what is counted so here with what waits, and one all of
/// whose work reads delivered there is not done while some of it waits.
fn open_increments(
    ours: &mut Value,
    theirs: &mut Value,
    any_waits: bool,
    wrong: &mut Vec<String>,
) -> usize {
    const DONE: &str = "done_but_not_closed";
    let (Some(here), Some(there)) = (
        ours.get_mut("open_increments"),
        theirs.get_mut("open_increments"),
    ) else {
        return 0;
    };
    let mut waiting = 0;
    let there_rows = there.get_mut("increments").and_then(Value::as_array_mut);
    for (here, there) in rows_mut(here, "increments").zip(there_rows.into_iter().flatten()) {
        let waits = take_count(here, "not_said") + take_count(here, "in_part");
        if waits == 0 {
            continue;
        }
        let delivered = |v: &Value| v["delivered"].as_u64().unwrap_or(0);
        if delivered(there) != delivered(here) + waits {
            wrong.push(format!(
                "an increment: {waits} wait, here {here}, reflow2 {there}"
            ));
            continue;
        }
        there["delivered"] = here["delivered"].clone();
        if let Some(signals) = there.get_mut("signals").and_then(Value::as_array_mut) {
            signals.retain(|signal| signal != DONE);
        }
        waiting += 1;
    }
    let count = |v: &Value| v[DONE].as_u64().unwrap_or(0);
    let (a, b) = (count(here), count(there));
    if any_waits && a < b {
        // One that is no longer done shows no signal, unless it shows another.
        let moved = b - a;
        let none = |v: &Value| v["no_signal"].as_u64().unwrap_or(0);
        if none(here) >= none(there) && none(here) <= none(there) + moved {
            there[DONE] = here[DONE].clone();
            there["no_signal"] = here["no_signal"].clone();
            waiting += 1;
            let (from, to) = (format!(": {b} done but not"), format!(": {a} done but not"));
            for line in rows_mut(theirs, "next") {
                *line = json!(line.as_str().unwrap_or_default().replace(&from, &to));
            }
        }
    }
    waiting
}

/// The document without the section that says which checks did not look, which is the last one and flo2-core's own
/// (`looked` in `added.json` is the same on the report in its other form).
fn without_what_did_not_look(ours: &mut Value) {
    const STARTS: &str = "\n## What the checks did not look at\n";
    let text = ours["text"].as_str().unwrap_or_default();
    if let Some(at) = text.find(STARTS) {
        ours["text"] = json!(text[..at]);
    }
}

/// The same of the lines of the document, which give each increment one and the counts one above them.
fn open_increments_in_the_document(ours: &str, theirs: &str) -> (String, String) {
    const DONE: &str = "; done but not closed";
    const SAYS: [&str; 2] = [
        " not said: its link does not say how much it covers",
        " covered in part",
    ];
    let line_of = |text: &str, starts: &str| {
        text.lines()
            .find(|line| line.starts_with(starts))
            .map(String::from)
    };
    let number = |text: &str| -> Option<u64> {
        let digits: String = text
            .chars()
            .rev()
            .take_while(char::is_ascii_digit)
            .collect();
        digits.chars().rev().collect::<String>().parse().ok()
    };
    let (mut here, mut there) = (ours.to_string(), theirs.to_string());
    let (mut done, mut none) = (0_u64, 0_u64);
    for line in ours.lines().filter(|line| line.starts_with("- `")) {
        let mut own = line.to_string();
        let mut waits = 0;
        for says in SAYS {
            let Some(at) = own.find(says) else { continue };
            let Some(n) = number(&own[..at]) else {
                continue;
            };
            waits += n;
            own = own.replacen(&format!(", {n}{says}"), "", 1);
        }
        const DELIVERED: &str = " scheduled delivered";
        let of = |line: &str| -> Option<(String, u64)> {
            let before = &line[..line.find(DELIVERED)?];
            let (delivered, scheduled) = before.rsplit_once(" of ")?;
            Some((scheduled.to_string(), number(delivered)?))
        };
        let id = line.split_inclusive('`').take(2).collect::<String>();
        let (Some((scheduled, delivered)), Some(theirs)) = (of(&own), line_of(&there, &id)) else {
            continue;
        };
        if waits == 0 || of(&theirs) != Some((scheduled.clone(), delivered + waits)) {
            continue;
        }
        let was = format!("{} of {scheduled}{DELIVERED}", delivered + waits);
        let mut said = theirs.replacen(&was, &format!("{delivered} of {scheduled}{DELIVERED}"), 1);
        if said.contains(DONE) {
            said = said.replacen(DONE, "", 1);
            done += 1;
            none += u64::from(!said.contains("; overtaken") && !said.contains("; empty"));
        }
        here = here.replacen(line, &own, 1);
        there = there.replacen(&theirs, &said, 1);
    }
    // The line of the counts: that many fewer are done, and those of them with no other sign show none.
    let counts = |line: &&str| line.contains(" open (planned and never closed): ");
    if let Some(line) = theirs.lines().find(counts).filter(|_| done > 0) {
        let mut said = line.to_string();
        for (after, change) in [
            (" done but not closed", -done.cast_signed()),
            (" showing none", none.cast_signed()),
        ] {
            let before = said.find(after).and_then(|at| number(&said[..at]));
            if let Some(before) = before {
                let now = before.cast_signed() + change;
                said = said.replacen(&format!("{before}{after}"), &format!("{now}{after}"), 1);
            }
        }
        there = there.replacen(line, &said, 1);
    }
    (here, there)
}

/// `closure_report`'s first leg in the build's reading: fewer requirements close, by no more than wait, and what follows
/// from that in the leg and in the verdict.
fn traceability(ours: &Value, theirs: &mut Value, waits: usize, wrong: &mut Vec<String>) -> usize {
    let (here, there) = (&ours["legs"][0], &theirs["legs"][0]);
    let closed = |leg: &Value| leg["closed"].as_u64().unwrap_or(0);
    if closed(here) == closed(there) {
        return 0;
    }
    let fewer = closed(there).checked_sub(closed(here));
    if here["leg"] != "traceability" || fewer.is_none_or(|n| n > waits as u64) {
        wrong.push(format!("{waits} wait: here {here}, reflow2 {there}"));
        return 0;
    }
    let hole_is_of_it = ours["first_hole"]["leg"] == "traceability";
    for name in ["closed", "share", "closes", "worst"] {
        theirs["legs"][0][name] = ours["legs"][0][name].clone();
    }
    if hole_is_of_it {
        for name in ["first_hole", "note", "verdict"] {
            theirs[name] = ours[name].clone();
        }
    }
    1
}

/// The findings on an idea that became several things which have been taken up, a requirement that waits here among them:
/// said of the others. `ours` is the finding of the same decision here, whose id is made of what it names.
pub fn an_idea_whose_heir_waits(
    ours: &[Value],
    rows: &mut [Value],
    waits: &BTreeSet<String>,
) -> usize {
    const SOURCE: &str = "decision_overtaken_by_promotion";
    let mut read = 0;
    for row in rows.iter_mut().filter(|row| row["gap_source"] == SOURCE) {
        let named = names(&row["affected_ids"]);
        let left: Vec<String> = named
            .iter()
            .filter(|id| !waits.contains(*id))
            .cloned()
            .collect();
        let of_it =
            |other: &&Value| other["gap_source"] == SOURCE && names(&other["affected_ids"]) == left;
        let Some(here) = ours.iter().find(of_it).filter(|_| left.len() < named.len()) else {
            continue;
        };
        // The decision itself is among those named.
        let (before, now) = (named.len() - 1, left.len() - 1);
        let mut said = |field: &str, change: &dyn Fn(String) -> String| {
            let text = row[field].as_str().unwrap_or_default().to_string();
            row[field] = json!(change(text));
        };
        said("title", &|text| {
            text.replace(
                &format!("the {before} thing(s)"),
                &format!("the {now} thing(s)"),
            )
        });
        said("evidence", &|text| {
            text.replace(
                &format!("{before} outgoing EVOLVES_INTO"),
                &format!("{now} outgoing EVOLVES_INTO"),
            )
        });
        for id in named.iter().filter(|id| waits.contains(*id)) {
            said("description", &|text| {
                let Some(end) = text.find(&format!(" ({id})")).map(|at| at + id.len() + 3) else {
                    return text;
                };
                let from = text[..end].rfind('“').unwrap_or(end);
                let (head, tail) = (&text[..from], &text[end..]);
                match (tail.strip_prefix(", "), head.strip_suffix(", ")) {
                    (Some(tail), _) => format!("{head}{tail}"),
                    (None, Some(head)) => format!("{head}{tail}"),
                    _ => text,
                }
            });
        }
        row["affected_ids"] = json!(left);
        if row["affected_total"].is_u64() {
            row["affected_total"] = json!(left.len());
        }
        row["id"] = here["id"].clone();
        read += 1;
    }
    read
}

/// The findings that name a requirement as delivered in reflow2 and wait here, each said as it is where it is not, and in
/// the place that gives it. One on a split is less severe, in the words of one that does not
/// read delivered.
fn findings_that_wait(
    ours: &Value,
    theirs: &mut Value,
    list: &str,
    waits: &BTreeSet<String>,
) -> usize {
    let Some(rows) = theirs.get_mut(list).and_then(Value::as_array_mut) else {
        return 0;
    };
    let here = ours[list].as_array().map_or(&[][..], Vec::as_slice);
    let waiting = a_split_that_waits(rows, waits) + an_idea_whose_heir_waits(here, rows, waits);
    if waiting > 0 {
        let order = |row: &Value| {
            let here = ours[list].as_array().into_iter().flatten();
            here.into_iter().position(|other| other["id"] == row["id"])
        };
        rows.sort_by_key(order);
    }
    waiting
}

/// Each row of `awaiting_word` on a requirement that steps deliver, said as it is here where it names the same steps; and how
/// many there are.
pub fn a_step_is_said_by_its_rule(ours: &Value, theirs: &mut Value) -> usize {
    let mut read = 0;
    let rows = theirs
        .get_mut("awaiting_word")
        .and_then(Value::as_array_mut);
    for row in rows.into_iter().flatten() {
        let by = names(&row["evidence_ids"]);
        let said = format!(
            "delivered: satisfied by {}, realized with a passing check",
            by.join(", ")
        );
        let mut here = ours["awaiting_word"].as_array().into_iter().flatten();
        let Some(here) = here.find(|here| here["node_id"] == row["node_id"]) else {
            continue;
        };
        let evidence = here["evidence"].as_str().unwrap_or_default();
        if row["evidence"] == json!(said)
            && here["evidence_ids"] == row["evidence_ids"]
            && evidence.starts_with("delivered: concluded by ")
            && by.iter().all(|step| evidence.contains(step))
        {
            row["evidence"] = here["evidence"].clone();
            read += 1;
        }
    }
    read
}

/// Each finding of `rows` on a split of a requirement that waits, said as reflow2 says one that does not read delivered; and
/// how many there are.
pub fn a_split_that_waits(rows: &mut [Value], waits: &BTreeSet<String>) -> usize {
    let mut read = 0;
    for row in rows {
        let of_it = names(&row["affected_ids"])
            .iter()
            .any(|id| waits.contains(id));
        let delivered = row["title"]
            .as_str()
            .is_some_and(|title| title.ends_with(A_SPLIT_THAT_READS_DELIVERED[0].1));
        if row["gap_source"] != "decomposition_coverage" || !of_it || !delivered {
            continue;
        }
        for (field, theirs, instead) in A_SPLIT_THAT_READS_DELIVERED {
            let Some(text) = row[field].as_str().map(String::from) else {
                continue;
            };
            let Some(at) = text.find(theirs) else {
                continue;
            };
            // The sentence of the description goes to its end, which its count stands in the middle of.
            let end = match field {
                "description" => at + text[at..].find("counted as done.").unwrap_or(0) + 16,
                _ => at + theirs.len(),
            };
            row[field] = json!(format!("{}{instead}{}", &text[..at], &text[end..]));
        }
        row["severity"] = json!(0.5);
        read += 1;
    }
    read
}

/// Whether flo2-core's words are reflow2's with the program's name in place of reflow2's, or with both names where the
/// words are of a design or a file of either program's, and with nothing else changed.
fn differ_in_the_name_alone(theirs: &str, ours: &str) -> bool {
    let back = ours
        .replace("flo2-core or reflow2", "reflow2")
        .replace("flo2-core", "reflow2")
        .replace("FLO2-CORE", "REFLOW2");
    theirs != ours && back == theirs
}

/// An export without the snapshots an import kept, the epoch they are pinned to, and the links of either: nothing else is
/// taken off, and one that is not there is said.
fn without_what_was_kept(export: &mut Value, kept: &BTreeSet<String>) -> Result<(), String> {
    const PINNED_TO: &str = "epoch:preserved-on-write";
    let mut there = BTreeSet::new();
    let mut its_own = |id: &Value| {
        let id = id.as_str().unwrap_or_default();
        let own = id == PINNED_TO || kept.contains(id);
        if own {
            there.insert(id.to_string());
        }
        own
    };
    if let Some(nodes) = export.get_mut("nodes").and_then(Value::as_array_mut) {
        nodes.retain(|node| !its_own(&node["node_id"]));
    }
    if let Some(edges) = export.get_mut("edges").and_then(Value::as_array_mut) {
        edges.retain(|edge| !(its_own(&edge["from_id"]) || its_own(&edge["to_id"])));
    }
    let missing: Vec<&String> = kept.difference(&there).collect();
    match missing.is_empty() && there.contains(PINNED_TO) {
        true => Ok(()),
        false => Err(format!(
            "the export does not hold what an import kept: {missing:?}"
        )),
    }
}

/// The lessons of a tool a reply gives, in their order, taken off with what is said of them.
fn lessons(reply: &mut Value) -> Vec<String> {
    let given = reply["lessons"].clone();
    if given["items"].is_array() || given["where"].is_string() {
        remove(reply, "lessons");
    }
    let shown = given["items"].as_array().into_iter().flatten();
    let shown = shown.filter_map(|i| i["id"].as_str()).map(String::from);
    shown.chain(names(&given["withheld_ids"])).collect()
}

impl SoFar {
    /// What a call that is not compared said: the hints it offered.
    pub fn heard(&mut self, answer: &Answer) {
        if let Answer::Reply { data, notes } = answer {
            self.offered.extend(offered(data, notes));
        }
    }

    /// reflow2's text with each prompt's id as it is here.
    pub fn here(&self, text: &str) -> String {
        let mut text = text.to_string();
        for (theirs, ours) in &self.prompts {
            if text.contains(theirs.as_str()) {
                text = text.replace(theirs.as_str(), ours);
            }
        }
        text
    }
}

/// The hints a reply offers, by name: from its notes, or from the block where no note was captured.
fn offered(reply: &Value, notes: &Value) -> BTreeSet<String> {
    let noted = names(&notes["reflow2/cues"]);
    if !noted.is_empty() {
        return noted.into_iter().collect();
    }
    let items = reply["cues"]["items"].as_array().into_iter().flatten();
    items
        .filter_map(|i| i["cue"].as_str())
        .map(String::from)
        .collect()
}

/// A refusal's words without the descriptions it quotes, each of which is cut at one length wherever it ends.
fn without_quotes(words: &str) -> String {
    let lines = words.lines().map(|line| match line.split_once(" — ") {
        Some((said, _)) if line.starts_with("  · `") => said,
        _ => line,
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// A refusal of a name `draw_edges` does not run, whose rest lists the names it does.
fn as_no_helper(words: &str) -> String {
    match words.contains("is not a typed edge helper") {
        true => "<not a typed link helper>".into(),
        false => words.into(),
    }
}

/// A receipt's data without its note, where nothing is left in it that is given by size.
fn without_a_note_on_nothing(data: &mut Value) {
    let said = data.to_string();
    let more = said.contains("\"elided\":") || said.contains("\"prior_chars\":");
    if !more && let Some(data) = data.as_object_mut() {
        data.remove("receipt_note");
    }
}

/// The mark of what a revised record held before, taken off both replies where that record holds the moves of its status: the mark
/// is of all it held, and reflow2's held no moves. Only beside the record itself, whole or under `node`, in the same row of both.
fn a_mark_of_a_record_that_moved(ours: &mut Value, theirs: &mut Value) {
    match (ours, theirs) {
        (Value::Object(ours), Value::Object(theirs)) => {
            let moved = [
                ours.get("properties"),
                ours.get("node").map(|n| &n["properties"]),
            ]
            .into_iter()
            .flatten()
            .any(|held| held.get("status_moves").is_some());
            if moved {
                for reply in [&mut *ours, &mut *theirs] {
                    if let Some(revision) = reply.get_mut("revision") {
                        remove(revision, "prior_content_hash");
                    }
                }
            }
            for (name, inner) in ours {
                if let Some(theirs) = theirs.get_mut(name) {
                    a_mark_of_a_record_that_moved(inner, theirs);
                }
            }
        }
        (Value::Array(ours), Value::Array(theirs)) => {
            for (ours, theirs) in ours.iter_mut().zip(theirs) {
                a_mark_of_a_record_that_moved(ours, theirs);
            }
        }
        _ => {}
    }
}

/// `value` without the moves of a status, wherever a record in it holds them, whole, by their size, or in the text a snapshot
/// keeps of it; whether it held any.
pub fn without_status_moves(value: &mut Value) -> bool {
    match value {
        Value::Object(map) => {
            let held = map.remove("status_moves").is_some();
            let held = map
                .values_mut()
                .fold(held, |held, inner| without_status_moves(inner) | held);
            if held && map.get("elided") == Some(&json!({})) {
                map.remove("elided");
            }
            held
        }
        Value::Array(items) => items
            .iter_mut()
            .fold(false, |held, inner| without_status_moves(inner) | held),
        Value::String(text) if text.starts_with('{') && text.contains("\"status_moves\":") => {
            let Ok(mut kept) = serde_json::from_str::<Value>(text) else {
                return false;
            };
            let held = without_status_moves(&mut kept);
            *text = kept.to_string();
            held
        }
        _ => false,
    }
}

/// `value` without the members named, at any depth but among a record's or a link's own properties.
fn without_members(value: &mut Value, members: &[String]) {
    match value {
        Value::Object(map) => {
            map.retain(|name, _| !members.contains(name));
            for (_, inner) in map.iter_mut().filter(|(name, _)| *name != "properties") {
                without_members(inner, members);
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|v| without_members(v, members)),
        _ => {}
    }
}

/// The day it is, counted from 1970-01-01, in UTC as the program counts.
fn today() -> i64 {
    let since = std::time::UNIX_EPOCH
        .elapsed()
        .expect("the clock is after 1970");
    i64::try_from(since.as_secs() / 86_400).expect("a day fits")
}

/// The day a `YYYY-MM-DD` names, counted from 1970-01-01.
fn day_of(date: &str) -> Option<i64> {
    let mut parts = date.splitn(3, '-').map(|n| n.parse::<i64>().ok());
    let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
    // Years counted from March, so that a leap day is the last of its year.
    let (year, month) = match month {
        1 | 2 => (year - 1, month + 9),
        _ => (year, month - 3),
    };
    let leaps = year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400);
    Some(year * 365 + leaps + (month * 153 + 2) / 5 + day - 1 - 719_468)
}

/// A hit's `age_days` grows by one each day, so a recorded reply holds the age of the day it was recorded. Ours is held
/// to its own `as_of` and to `today`, and theirs to nothing: an age that is right is taken off, and one that is not stays
/// and is a difference. A reply given just before midnight may be read just after it.
pub fn an_age_is_counted_to_today(ours: &mut Value, theirs: &mut Value, today: i64) {
    for hit in rows_mut(ours, "hits") {
        let from = hit["as_of"].as_str().and_then(day_of);
        let given = hit["age_days"]
            .as_i64()
            .zip(from)
            .map(|(age, from)| from + age);
        if given.is_some_and(|given| given == today || given == today - 1) {
            hit["age_days"] = json!("<to today>");
        }
    }
    for hit in rows_mut(theirs, "hits") {
        if hit["age_days"].is_i64() {
            hit["age_days"] = json!("<to today>");
        }
    }
}

/// `text` with each moment of a clock in it, as `2026-12-25T09:00:00.000000Z`, said alike.
fn without_moments(text: &str) -> String {
    const LONG: usize = "2026-12-25T09:00:00.000000Z".len();
    let is_one = |word: &str| {
        let shape = |(at, c): (usize, u8)| match at {
            4 | 7 => c == b'-',
            10 => c == b'T',
            13 | 16 => c == b':',
            19 => c == b'.',
            26 => c == b'Z',
            _ => c.is_ascii_digit(),
        };
        word.len() >= LONG && word.bytes().take(LONG).enumerate().all(shape)
    };
    let words = text.split(' ').map(|word| {
        let bare = word.trim_start_matches('(');
        match is_one(bare) {
            true => word.replace(&bare[..LONG], "<a moment>"),
            false => word.to_string(),
        }
    });
    words.collect::<Vec<_>>().join(" ")
}

/// What neither program is held to, taken off both: a design's own id, a clock, a session's counts and its seat, the
/// size of a finding's words, the hash and the stamp of a file, which say by what it was written, and which of several
/// hits of one score comes first (interface 15, "Different from reflow2").
fn neutral(tool: &str, reply: &mut Value) {
    fn masked(v: &mut Value) {
        match v {
            Value::Object(map) => {
                for (name, inner) in map.iter_mut() {
                    if name == "graph_id" {
                        *inner = json!("<design>");
                    } else {
                        masked(inner);
                    }
                }
            }
            Value::Array(items) => items.iter_mut().for_each(masked),
            _ => {}
        }
    }
    masked(reply);
    // How many hints a block left out counts reflow2's of tools not kept.
    if let Some(block) = reply.get_mut("cues") {
        remove(block, "left_out");
    }
    if let Some(time) = reply.get_mut("time_budget") {
        remove(time, "elapsed_ms");
    }
    match tool {
        "loop_status" => {
            if reply["session"].is_object() {
                remove(reply, "session");
            }
        }
        // When a prediction and its result were written, by the program's clock. Which of them are said is compared.
        "reasoning_report" => {
            let order = reply.get_mut("prediction_order");
            for item in order.and_then(Value::as_array_mut).into_iter().flatten() {
                for name in [
                    "prediction_stated_at",
                    "prediction_changed_at",
                    "result_recorded_at",
                    "reads",
                ] {
                    if let Some(said) = item[name].as_str() {
                        item[name] = json!(without_moments(said));
                    }
                }
            }
        }
        "detect_gaps" => {
            if reply["budget"].is_object() {
                remove(&mut reply["budget"], "chars");
                if let Some(note) = reply["budget"]["note"].as_str() {
                    let digits = |c: char| c.is_ascii_digit() || c == ',';
                    let note: String = note.chars().filter(|c| !digits(*c)).collect();
                    reply["budget"]["note"] = json!(note);
                }
            }
        }
        "export_graph" => {
            remove(reply, "content_hash");
            if reply["stamp"].is_object() {
                remove(&mut reply["stamp"], "written_by");
                remove(&mut reply["stamp"], "schema_version");
            }
        }
        "import_graph" => {
            for name in ["adopted_identity", "would_adopt_identity"] {
                remove(reply, name);
            }
        }
        "mint_seat" => {
            for name in ["seat", "liveness_of_this_seat"] {
                remove(reply, name);
            }
        }
        "propagate_from" => {
            if reply.get("design").is_some() {
                reply["design"] = json!("<design>");
            }
        }
        "search_design" => {
            if let Some(hits) = reply.get_mut("hits").and_then(Value::as_array_mut) {
                for group in hits.chunk_by_mut(|a, b| a["score"] == b["score"]) {
                    group.sort_by_key(|hit| hit["node_id"].to_string());
                }
            }
        }
        _ => {}
    }
}

/// Whether a reply was shortened to fit a size. `detect_gaps` says its size of every answer, a whole one too.
fn is_cut(reply: &Value) -> bool {
    let budget = &reply["budget"];
    budget.is_object() && !(budget["detail"] == "full" && budget["listed"] == budget["of"])
}

/// What a reply held to a size keeps whatever its size: its counts and its lists' lengths, but for the lines on what
/// to do next.
fn shape(v: &Value) -> Value {
    let mut out = Map::new();
    for (name, inner) in v.as_object().into_iter().flatten() {
        match inner {
            _ if name == "budget" || name == "next" => {}
            Value::Array(items) => {
                out.insert(name.clone(), json!(items.len()));
            }
            Value::Number(_) | Value::Bool(_) | Value::Null => {
                out.insert(name.clone(), inner.clone());
            }
            _ => {}
        }
    }
    Value::Object(out)
}

/// reflow2's reply to one captured call, with what `answered_otherwise.json` says is answered in its place, for a
/// comparison that reads the reply itself; and how many places that was.
pub fn put_in_place(capture: &str, design: &str, label: &str, reply: &mut Value) -> usize {
    let otherwise = read_json("tools/tests/shared/answered_otherwise.json");
    let rows = otherwise["calls"].as_array().unwrap().iter();
    let mut put = 0;
    for row in
        rows.filter(|r| r["capture"] == capture && r["design"] == design && r["label"] == label)
    {
        for place in row["answers"].as_array().into_iter().flatten() {
            set_at(reply, place["at"].as_str().unwrap(), &place["is"]);
            put += 1;
        }
    }
    put
}

/// `value` with `with` at the JSON pointer `at`, its objects made where missing; `null` takes the member, or the
/// item of a list, out.
fn set_at(value: &mut Value, at: &str, with: &Value) {
    let at = &by_place(value, at);
    let (parent, name) = at.rsplit_once('/').expect("a JSON pointer");
    if parent.is_empty() || value.pointer(parent).is_some() {
        let parent = value.pointer_mut(parent).unwrap();
        match parent {
            Value::Array(items) if with.is_null() => {
                items.remove(name.parse::<usize>().unwrap());
            }
            Value::Array(items) => items[name.parse::<usize>().unwrap()] = with.clone(),
            Value::Object(map) if with.is_null() => {
                map.remove(name);
            }
            Value::Object(map) => {
                map.insert(name.into(), with.clone());
            }
            other => panic!("{at}: {other} holds nothing"),
        }
        return;
    }
    set_at(value, parent, &json!({}));
    set_at(value, at, with);
}

/// The pointer `at` with each item of a list that it names by its `id` named by its place: a finding is listed in another
/// place once one before it reads otherwise.
fn by_place(value: &Value, at: &str) -> String {
    let mut here = Some(value);
    let mut place = String::new();
    for name in at.split('/').skip(1) {
        let name = match here {
            Some(Value::Array(items)) if name.parse::<usize>().is_err() => items
                .iter()
                .position(|item| item["id"] == name)
                .unwrap_or_else(|| panic!("{at}: no item has the id {name}"))
                .to_string(),
            _ => name.to_string(),
        };
        here = here.and_then(|value| value.pointer(&format!("/{name}")));
        place.push('/');
        place.push_str(&name);
    }
    place
}

/// Where two values first differ.
pub fn difference(ours: &Value, theirs: &Value, at: &str) -> Option<String> {
    match (ours, theirs) {
        (Value::Object(a), Value::Object(b)) => {
            let names: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
            names.into_iter().find_map(|k| match (a.get(k), b.get(k)) {
                (Some(x), Some(y)) => difference(x, y, &format!("{at}.{k}")),
                (Some(x), None) => Some(format!("{at}.{k}: only here: {x}")),
                (None, y) => Some(format!("{at}.{k}: only in reflow2: {}", y.unwrap())),
            })
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => a
            .iter()
            .zip(b)
            .enumerate()
            .find_map(|(i, (x, y))| difference(x, y, &format!("{at}[{i}]"))),
        (Value::String(a), Value::String(b)) if a != b => {
            let same = a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count();
            let cut = |s: &str| {
                s.chars()
                    .skip(same.saturating_sub(60))
                    .take(220)
                    .collect::<String>()
            };
            Some(format!(
                "{at}, from character {same}:\n    here    {:?}\n    reflow2 {:?}",
                cut(a),
                cut(b)
            ))
        }
        _ => (ours != theirs).then(|| format!("{at}: here {ours}, reflow2 {theirs}")),
    }
}

/// Take off flo2-core's reply that the exported file is behind: `clean` reads as reflow2's only where that field, and no
/// other of flo2-core's, made it false; and the one part of the line of `open_questions` goes.
pub fn the_file_is_behind(tool: &str, ours: &mut Value, theirs: &Value) -> bool {
    if tool == "open_questions" {
        let Some(hint) = ours["loop_hint"].as_str() else {
            return false;
        };
        let without = hint.replacen(OWED_FOR_THE_FILE, "", 1);
        let taken = without != hint;
        ours["loop_hint"] = json!(without);
        return taken;
    }
    let unclean = |(_, field): (&String, &Value)| field["reads_clean"] == json!(false);
    let only_it = tool == "loop_status"
        && ours["exported_file"]["reads_clean"] == json!(false)
        && ours
            .as_object()
            .unwrap()
            .iter()
            .filter(|f| unclean(*f))
            .count()
            == 1
        && ours["clean"] == json!(false)
        && theirs["clean"] == json!(true);
    if only_it {
        ours["clean"] = json!(true);
    }
    only_it
}
