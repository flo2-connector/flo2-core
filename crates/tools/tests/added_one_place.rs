//! What flo2-core adds to a tool reflow2 serves is kept in one place of each kind, and named in the interface
//! (interface 10, rule 8 and section 11; detailed design 11, "What flo2-core adds to a reflow2 tool").
//!
//! An added argument is a row of `tools::list::ADDED`; an added reply field is a row of `shared/added.json`; and the
//! table "The additions" of interface 10, section 11, names exactly those rows. So an addition cannot be made
//! without being named where a client's reader looks, and a comparison with reflow2 sets aside the added fields
//! and nothing else. The tests of `tools::list` hold the argument's side: that reflow2 reads no argument of that
//! name, that it is optional, and that nothing else in the tool's entry moved.
//!
//! What is added on every write is kept the same way, in a second place of each kind: an argument is a row of
//! `tools::list::ADDED_ON_EVERY_WRITE`, a reply field is a row of the list `on_every_write` of the same
//! `shared/added.json`, and the table "The additions on every write" names exactly those rows. Neither names a
//! tool: the argument is on every tool that writes, and `callpath` puts the field on every write's reply.
//!
//! A member put beside reflow2's fields wherever a reply shows who wrote something is kept in a third place: a row of
//! the list `beside_a_writer` of the same file, naming the member and the tools whose replies hold it, and the table
//! "The additions beside a writer shown" names exactly those rows (build 7 of 8, step 7).

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde_json::{Value, json};
use tools::list::{ADDED, ADDED_MARK, ADDED_ON_EVERY_WRITE, Access, captured, captured_entry};

#[path = "shared/captures.rs"]
#[allow(dead_code)]
mod captures;

#[path = "shared/added.rs"]
mod added;
use added::{
    added_beside_a_writer, added_fields, added_on_every_write, reflow2_replies, unnamed,
    without_added,
};

fn repository() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Interface 10, the document a client's reader is given.
fn interface_10() -> String {
    let path = repository().join("docs/interfaces/10-the-tools-as-a-client-sees-them.md");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The part of `document` under the heading `heading`, up to the next heading of any depth.
fn under<'a>(document: &'a str, heading: &str) -> &'a str {
    let start = document
        .find(&format!("\n{heading}\n"))
        .unwrap_or_else(|| panic!("interface 10 has no heading {heading:?}"))
        + heading.len()
        + 2;
    let rest = &document[start..];
    let end = rest.find("\n#").unwrap_or(rest.len());
    &rest[..end]
}

/// Each name a table cell holds between backticks.
fn names_in(cell: &str) -> Vec<String> {
    cell.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

/// The table "The additions": for each row, the tool, the arguments it names and the reply fields it names.
fn the_additions() -> Vec<(String, Vec<String>, Vec<String>)> {
    let document = interface_10();
    let mut rows = Vec::new();
    for line in under(&document, "### The additions").lines() {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        // A row of the table: an empty cell before the first bar, five cells, an empty one after the last.
        if cells.len() != 7 || cells[1] == "Tool" || cells[1].starts_with("---") {
            continue;
        }
        let tool = names_in(cells[1]);
        assert_eq!(tool.len(), 1, "a row names one tool: {line}");
        rows.push((tool[0].clone(), names_in(cells[2]), names_in(cells[3])));
    }
    rows
}

/// The table "The additions on every write": the arguments its rows name and the reply fields they name. No row
/// names a tool.
fn the_additions_on_every_write() -> (BTreeSet<String>, BTreeSet<String>) {
    let document = interface_10();
    let (mut arguments, mut fields) = (BTreeSet::new(), BTreeSet::new());
    let mut rows = 0;
    for line in under(&document, "### The additions on every write").lines() {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        // A row of the table: an empty cell before the first bar, four cells, an empty one after the last.
        if cells.len() != 6 || cells[1] == "Added argument" || cells[1].starts_with("---") {
            continue;
        }
        rows += 1;
        arguments.extend(names_in(cells[1]));
        fields.extend(names_in(cells[2]));
    }
    assert!(
        rows > 0,
        "the table \"The additions on every write\" has no row"
    );
    (arguments, fields)
}

#[test]
fn each_added_reply_field_names_a_kept_tool_once_and_says_why() {
    let kept: BTreeSet<&str> = captured().iter().map(|e| e.name.as_str()).collect();
    let mut seen = BTreeSet::new();
    assert!(!added_fields().is_empty());
    for (tool, field, why) in added_fields() {
        assert!(kept.contains(tool.as_str()), "{tool} is not one of the 76");
        assert!(
            seen.insert((tool, field)),
            "`{field}` of {tool} is listed twice"
        );
        assert!(!field.is_empty() && !why.is_empty(), "{tool}");
    }
}

#[test]
fn no_reply_reflow2_gave_holds_an_added_field() {
    let replies = reflow2_replies();
    assert!(
        replies.len() > 500,
        "tests/captured/ holds {} replies of reflow2's: the reader no longer finds them",
        replies.len()
    );
    for (tool, field, _) in added_fields() {
        let of_the_tool: Vec<&(String, Value, String)> =
            replies.iter().filter(|(of, _, _)| of == tool).collect();
        assert!(
            !of_the_tool.is_empty(),
            "no captured reply of {tool}: nothing holds that reflow2's reply has no `{field}`"
        );
        for (_, reply, file) in of_the_tool {
            assert!(
                reply.get(field).is_none(),
                "{file}: a reply reflow2 gave for {tool} holds `{field}`, so taking it off would hide what \
                 reflow2 answers"
            );
        }
    }
    // The five replies reflow2 gave for `plan_epoch`, two of them to calls flo2-core refuses, are the ones this
    // was written beside.
    assert_eq!(
        replies
            .iter()
            .filter(|(of, _, _)| of == "plan_epoch")
            .count(),
        5
    );
    // And for `propagate_from` the 54 replies of the file named for it, which names the tool nowhere else: its
    // other five calls were refused.
    assert_eq!(
        replies
            .iter()
            .filter(|(of, _, file)| of == "propagate_from" && file == "propagate_from.json")
            .count(),
        54
    );
    // And for `what_next` the 26 replies of the file that holds its calls, each naming its tool beside its reply.
    assert_eq!(
        replies
            .iter()
            .filter(|(of, _, file)| of == "what_next" && file == "next_and_questions.json")
            .count(),
        26
    );
    // And for the two reports that hold `accepted_unscheduled` since 2026-12-17 (increment "increments have teeth",
    // step 7), the replies of the file named for each, which names its tool nowhere else: 30 of `loop_status` and
    // 36 of `graph_report`. No count above moved for them: the two files were captured for the reports and are
    // read here as they were, and the loop above now also holds that none of these 66 replies has a field of that
    // name.
    for (tool, file, count) in [
        ("loop_status", "loop_status.json", 30),
        ("graph_report", "graph_report.json", 36),
    ] {
        assert_eq!(
            replies
                .iter()
                .filter(|(of, _, from)| of == tool && from == file)
                .count(),
            count,
            "{tool}"
        );
    }
    // And for `export_graph`, whose reply holds `unanswered_left_out` since 2026-12-18 (increment "a change leaves
    // something owed", step 4), the 214 designs the files hold under `export`, each the document reflow2 answered
    // an export with (192 until build 6, step 3, whose comparison of the skills added two; 194 until build 7, step
    // 6, whose capture of the claims added two; 196 until build 8, step 2, whose capture of the pins added five; 201
    // until the capture of a statistical test recorded added eight; 209 until that of the steps written whole added
    // five).
    assert_eq!(
        replies
            .iter()
            .filter(|(of, _, _)| of == "export_graph")
            .count(),
        214
    );
}

/// The file's `arguments`, which `as_here.rs` says reflow2's refusals with, are the code's own two lists.
#[test]
fn the_arguments_the_file_lists_are_the_ones_the_code_adds() {
    let kept: Value = serde_json::from_str(include_str!("shared/added.json")).unwrap();
    let listed: BTreeSet<(String, String)> = kept["arguments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            let text = |name: &str| row[name].as_str().unwrap().to_string();
            (text("tool"), text("argument"))
        })
        .collect();
    let every = ADDED_ON_EVERY_WRITE.iter();
    let every = every.map(|(argument, _)| ("every tool that writes".into(), argument.to_string()));
    let one = ADDED
        .iter()
        .map(|(tool, argument, _)| (tool.to_string(), argument.to_string()));
    assert_eq!(listed, every.chain(one).collect());
}

/// And no answer kept whole holds one: each reply of `reflow2s_own_tests.json` and `thin_tools.json` (build 8, step 7).
#[test]
fn no_answer_kept_whole_holds_an_added_field() {
    let on_every_write = added_on_every_write();
    let mut read = 0;
    for design in captures::all() {
        for call in &design.calls {
            let Some(reply) = call.call["result"]["structuredContent"].as_object() else {
                continue;
            };
            read += 1;
            let tool = call.call["tool"].as_str().unwrap();
            let fields = added_fields().iter().filter(|(of, _, _)| of == tool);
            let fields = fields.map(|(_, field, _)| field);
            for field in fields.chain(on_every_write.iter().map(|(field, _)| field)) {
                assert!(
                    !reply.contains_key(field),
                    "{} / {}: {field}",
                    design.name,
                    call.label
                );
            }
        }
    }
    assert!(read > 4000, "{read} replies read");
}

/// A reply field nobody named is found (increment "a change leaves something owed", step 5). [`unnamed`] passes
/// every reply reflow2 gave, and each field of `fields` on its own tool's reply; it names a field of
/// `on_every_write` on any tool's reply, since no handler's reply holds one, and a field that is neither reflow2's
/// nor a row here. The tests of each field flo2-core adds to a reply ask it of the replies that hold the field, in
/// the state that shows it: `what_stands_unanswered.rs` of `detect_gaps` and `loop_status`, and of `export_graph`
/// beside its own reply once nothing stands unanswered (`unnamed_beside`), `carriers_overdue.rs` of `loop_status`,
/// and `answers_in_words.rs` of `acknowledge_gaps`. What `callpath` puts on a write's reply is held by `host`'s
/// `the_current_increment.rs`: a reply made through the call path, with the three fields of `on_every_write` taken
/// off by name, is byte for byte the reply made with that stage left out.
#[test]
fn a_reply_field_nobody_named_is_found() {
    let replies = reflow2_replies();
    for (tool, reply, file) in &replies {
        assert_eq!(unnamed(tool, reply), Vec::<String>::new(), "{file}: {tool}");
    }
    for (tool, field, _) in added_fields() {
        let mut reply = json!({});
        reply[field.as_str()] = json!({"count": 1});
        assert_eq!(
            unnamed(tool, &reply),
            Vec::<String>::new(),
            "{tool}: `{field}`"
        );
    }
    let tools: BTreeSet<&str> = replies.iter().map(|(tool, _, _)| tool.as_str()).collect();
    assert!(tools.len() > 20, "{} tools", tools.len());
    let made_up = "a_field_nobody_named";
    for tool in tools {
        for (field, _) in added_on_every_write() {
            let mut reply = json!({});
            reply[field.as_str()] = json!({"count": 1});
            assert_eq!(
                unnamed(tool, &reply),
                std::slice::from_ref(&field),
                "{tool}: `{field}`"
            );
        }
        assert_eq!(unnamed(tool, &json!({made_up: 1})), [made_up], "{tool}");
    }
}

/// The paragraph of interface 10, section 9, that says what the skill texts written in build 6 must name.
const FOR_THE_SKILL_TEXTS: &str =
    "**The fifth step of the increment \"a change leaves something owed\", the closing audit";

/// Every argument and reply field flo2-core adds is named where the skill texts written in build 6 are first
/// written, the skill text changes, or in the paragraph of interface 10, section 9, that says those texts must name
/// it (increment "a change leaves something owed", step 5). So an addition made later is not served with no
/// sentence of the texts to say it, unless one of the two names it.
#[test]
fn every_addition_is_named_for_the_skill_texts() {
    let path = repository().join("docs/skill-text-changes.md");
    let changes =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let document = interface_10();
    let from = document
        .find(FOR_THE_SKILL_TEXTS)
        .expect("interface 10, section 9, says what the skill texts must name");
    let paragraph = &document[from..];
    let paragraph = &paragraph[..paragraph.find("\n\n").unwrap_or(paragraph.len())];
    let mut names: BTreeSet<String> = added_fields()
        .iter()
        .map(|(_, field, _)| field.clone())
        .collect();
    names.extend(added_on_every_write().into_iter().map(|(field, _)| field));
    names.extend(
        added_beside_a_writer()
            .into_iter()
            .map(|(member, _, _)| member),
    );
    names.extend(ADDED.iter().map(|(_, argument, _)| argument.to_string()));
    names.extend(
        ADDED_ON_EVERY_WRITE
            .iter()
            .map(|(argument, _)| argument.to_string()),
    );
    assert!(names.len() >= 15, "{names:?}");
    for name in names {
        let quoted = format!("`{name}`");
        assert!(
            changes.contains(&quoted) || paragraph.contains(&quoted),
            "`{name}` is added and named neither in docs/skill-text-changes.md nor in interface 10's paragraph on \
             what the skill texts written in build 6 must name"
        );
    }
}

#[test]
fn an_added_field_is_taken_off_its_own_tools_reply_only_and_only_at_the_top() {
    for (tool, field, _) in added_fields() {
        let mut left = json!({"node_id": "epoch:a", "properties": {}});
        left["properties"][field.as_str()] = json!("a property of this name stays");
        let mut reply = left.clone();
        reply[field.as_str()] = json!({"items": 0});
        assert_eq!(without_added(tool, reply.clone()), left, "{tool}");
        let other = captured()
            .iter()
            .map(|e| e.name.as_str())
            .find(|name| !added_fields().iter().any(|(of, _, _)| of == name))
            .unwrap();
        assert_eq!(without_added(other, reply.clone()), reply, "{other}");
    }
    // What is not an object is left as it is.
    assert_eq!(
        without_added("plan_epoch", json!(["plan"])),
        json!(["plan"])
    );
}

#[test]
fn the_interface_names_exactly_what_is_added() {
    let table = the_additions();
    assert!(!table.is_empty(), "the table \"The additions\" has no row");
    let named_arguments: BTreeSet<(String, String)> = table
        .iter()
        .flat_map(|(tool, arguments, _)| arguments.iter().map(move |a| (tool.clone(), a.clone())))
        .collect();
    let named_fields: BTreeSet<(String, String)> = table
        .iter()
        .flat_map(|(tool, _, fields)| fields.iter().map(move |f| (tool.clone(), f.clone())))
        .collect();
    let arguments: BTreeSet<(String, String)> = ADDED
        .iter()
        .map(|(tool, argument, _)| (tool.to_string(), argument.to_string()))
        .collect();
    let fields: BTreeSet<(String, String)> = added_fields()
        .iter()
        .map(|(tool, field, _)| (tool.clone(), field.clone()))
        .collect();
    assert_eq!(
        named_arguments, arguments,
        "interface 10, section 11, \"The additions\" (left) and tools::list::ADDED (right) name different arguments"
    );
    assert_eq!(
        named_fields, fields,
        "interface 10, section 11, \"The additions\" (left) and shared/added.json (right) name different fields"
    );
    let tools: Vec<&String> = table.iter().map(|(tool, _, _)| tool).collect();
    assert_eq!(
        tools.len(),
        tools.iter().collect::<BTreeSet<_>>().len(),
        "a tool has one row: {tools:?}"
    );
}

#[test]
fn the_interface_shows_each_added_argument_as_a_client_is_shown_it() {
    let document = interface_10();
    assert!(
        document.contains(&format!("\"{ADDED_MARK}\"")),
        "interface 10 does not give the sentence that ends an added argument's words"
    );
    for (tool, argument, _) in ADDED {
        let heading = format!("### `{tool}`: the argument `{argument}`");
        let part = under(&document, &heading);
        let block = part
            .split("```json\n")
            .nth(1)
            .and_then(|rest| rest.split("\n```").next())
            .unwrap_or_else(|| panic!("{heading}: no description is given"));
        let shown: Value = serde_json::from_str(&format!("{{{block}}}"))
            .unwrap_or_else(|e| panic!("{heading}: the description is not JSON: {e}"));
        let served = captured_entry(tool).unwrap().as_served();
        assert_eq!(
            shown[*argument], served["inputSchema"]["properties"][*argument],
            "{heading}: the interface (left) and the served list (right) differ"
        );
        assert_eq!(shown.as_object().unwrap().len(), 1, "{heading}");
    }
}

#[test]
fn the_interface_names_exactly_what_is_added_on_every_write() {
    let (named_arguments, named_fields) = the_additions_on_every_write();
    let arguments: BTreeSet<String> = ADDED_ON_EVERY_WRITE
        .iter()
        .map(|(argument, _)| argument.to_string())
        .collect();
    let kept = added_on_every_write();
    let fields: BTreeSet<String> = kept.iter().map(|(field, _)| field.clone()).collect();
    assert_eq!(
        named_arguments, arguments,
        "interface 10, section 11, \"The additions on every write\" (left) and tools::list::ADDED_ON_EVERY_WRITE \
         (right) name different arguments"
    );
    assert_eq!(
        named_fields, fields,
        "interface 10, section 11, \"The additions on every write\" (left) and the list `on_every_write` of \
         shared/added.json (right) name different fields"
    );
    // The names the code goes by are the ones kept: the argument stage 2 takes out, and the field stage 12 puts on.
    assert!(arguments.contains(tools::increment::ARGUMENT));
    assert!(fields.contains(tools::increment::FIELD));
    assert_eq!(fields.len(), kept.len(), "a field has one row");
    for (field, why) in &kept {
        assert!(!field.is_empty() && !why.is_empty());
        assert!(
            !added_fields()
                .iter()
                .any(|(_, of_a_tool, _)| of_a_tool == field),
            "`{field}` is in both lists of shared/added.json"
        );
    }
}

#[test]
fn the_interface_shows_each_argument_added_on_every_write_as_every_writing_tool_serves_it() {
    let document = interface_10();
    for (argument, _) in ADDED_ON_EVERY_WRITE {
        let heading = format!("### Every write: the argument `{argument}`");
        let part = under(&document, &heading);
        let block = part
            .split("```json\n")
            .nth(1)
            .and_then(|rest| rest.split("\n```").next())
            .unwrap_or_else(|| panic!("{heading}: no description is given"));
        let shown: Value = serde_json::from_str(&format!("{{{block}}}"))
            .unwrap_or_else(|e| panic!("{heading}: the description is not JSON: {e}"));
        assert_eq!(shown.as_object().unwrap().len(), 1, "{heading}");
        assert!(
            shown[*argument]["description"]
                .as_str()
                .is_some_and(|words| words.ends_with(ADDED_MARK)),
            "{heading}: the words do not end with the sentence that marks an added argument"
        );
        let mut writing = 0;
        for entry in captured() {
            let served = entry.as_served();
            let as_served = &served["inputSchema"]["properties"][*argument];
            if entry.access() == Access::Writes {
                writing += 1;
                assert_eq!(
                    &shown[*argument], as_served,
                    "{heading}: the interface (left) and what `{}` serves (right) differ",
                    entry.name
                );
            } else {
                assert!(
                    as_served.is_null(),
                    "`{}` reads and serves `{argument}`",
                    entry.name
                );
            }
        }
        assert_eq!(writing, 53, "the tools that write");
    }
}

#[test]
fn no_reply_reflow2_gave_for_any_tool_holds_a_field_added_on_every_write() {
    let replies = reflow2_replies();
    assert!(
        replies.len() > 500,
        "tests/captured/ holds {} replies",
        replies.len()
    );
    let kept = added_on_every_write();
    assert!(!kept.is_empty());
    for (field, _) in &kept {
        for (tool, reply, file) in &replies {
            assert!(
                reply.get(field).is_none(),
                "{file}: a reply reflow2 gave for {tool} holds `{field}` at its top, so taking it off every \
                 write's reply would hide what reflow2 answers"
            );
        }
    }
}

#[test]
fn a_compare_script_that_starts_the_program_reads_what_is_added_on_every_write() {
    let folder = repository().join("tools");
    let mut starts_it = 0;
    for entry in std::fs::read_dir(&folder).expect("the repository holds tools/") {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if !(name.starts_with("compare-") && name.ends_with(".py")) {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for (field, _) in added_on_every_write() {
            let names_the_field = [format!("\"{field}\""), format!("'{field}'")]
                .iter()
                .any(|quoted| text.contains(quoted));
            assert!(
                !names_the_field,
                "{name} names the field `{field}` itself: a field added on every write is read from \
                 crates/tools/tests/shared/added.json"
            );
        }
        // A script that starts flo2-core names the flag that says where its store is; the others ask an example
        // built from `tools`, which does not go through the call path.
        if text.contains("--graph-path") {
            starts_it += 1;
            assert!(
                text.contains("added.json") && text.contains("on_every_write"),
                "{name} starts the program, whose every write's reply may hold a field flo2-core adds, and does \
                 not read the list `on_every_write` of crates/tools/tests/shared/added.json"
            );
        }
    }
    assert_eq!(
        starts_it, 1,
        "one comparison script started the program when this test was written (tools/compare-served.py)"
    );
}

#[test]
fn a_compare_script_that_compares_a_tool_with_an_added_field_reads_the_list() {
    let folder = repository().join("tools");
    let mut read = 0;
    for entry in std::fs::read_dir(&folder).expect("the repository holds tools/") {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if !(name.starts_with("compare-") && name.ends_with(".py")) {
            continue;
        }
        read += 1;
        let text = std::fs::read_to_string(&path).unwrap();
        for (tool, field, _) in added_fields() {
            let names_the_field = [format!("\"{field}\""), format!("'{field}'")]
                .iter()
                .any(|quoted| text.contains(quoted));
            assert!(
                !names_the_field,
                "{name} names the added field `{field}` itself: an added field is read from \
                 crates/tools/tests/shared/added.json"
            );
            // A script sets reflow2's design up with an import, and compares nothing of what it answers.
            let sets_up = tool == "import_graph"
                && text.matches(tool.as_str()).count()
                    == text.matches("call(\"import_graph\", {\"path\": ").count();
            assert!(
                sets_up || !text.contains(tool.as_str()) || text.contains("added.json"),
                "{name} calls {tool}, whose reply holds a field flo2-core adds, and does not read \
                 crates/tools/tests/shared/added.json"
            );
        }
    }
    assert!(
        read >= 7,
        "tools/ holds {read} comparison scripts, fewer than the seven this test was written beside"
    );
}

/// The table "The additions beside a writer shown": for each row, the member it names and the tools it names.
fn the_additions_beside_a_writer() -> Vec<(String, BTreeSet<String>)> {
    let document = interface_10();
    let mut rows = Vec::new();
    for line in under(&document, "### The additions beside a writer shown").lines() {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        // A row of the table: an empty cell before the first bar, four cells, an empty one after the last.
        if cells.len() != 6 || cells[1] == "Added member" || cells[1].starts_with("---") {
            continue;
        }
        let member = names_in(cells[1]);
        assert_eq!(member.len(), 1, "a row names one member: {line}");
        rows.push((member[0].clone(), names_in(cells[2]).into_iter().collect()));
    }
    rows
}

/// Every member of `value` named `member`, at any depth, except inside a `properties` object: the paths it is found
/// at.
fn found_at(value: &Value, member: &str, path: &str, out: &mut Vec<String>) {
    match value {
        Value::Object(o) => {
            if o.contains_key(member) {
                out.push(path.to_string());
            }
            for (key, inner) in o {
                if key != "properties" {
                    found_at(inner, member, &format!("{path}.{key}"), out);
                }
            }
        }
        Value::Array(items) => {
            for (i, inner) in items.iter().enumerate() {
                found_at(inner, member, &format!("{path}[{i}]"), out);
            }
        }
        _ => {}
    }
}

#[test]
fn each_member_beside_a_writer_names_kept_tools_and_says_why() {
    let kept: BTreeSet<&str> = captured().iter().map(|e| e.name.as_str()).collect();
    let rows = added_beside_a_writer();
    assert!(!rows.is_empty());
    let mut seen = BTreeSet::new();
    for (member, tools, why) in &rows {
        assert!(seen.insert(member.clone()), "`{member}` is listed twice");
        assert!(
            !member.is_empty() && !why.is_empty() && !tools.is_empty(),
            "{member}"
        );
        for tool in tools {
            assert!(kept.contains(tool.as_str()), "{tool} is not one of the 76");
        }
        assert!(
            !added_fields().iter().any(|(_, field, _)| field == member)
                && !added_on_every_write()
                    .iter()
                    .any(|(field, _)| field == member),
            "`{member}` is in two lists of shared/added.json"
        );
    }
    // The name the code goes by is the one kept.
    assert!(seen.contains(kinds::common::who_acted::MEMBER));
}

/// No reply reflow2 gave, for any tool, holds a member of `beside_a_writer` anywhere but inside a `properties` object,
/// so taking one off hides nothing reflow2 answers. The replies of each tool the row names are there to read, and
/// those that show an author link or a question's answer are among them.
#[test]
fn no_reply_reflow2_gave_holds_a_member_beside_a_writer() {
    let replies = reflow2_replies();
    for (member, tools, _) in added_beside_a_writer() {
        for (tool, reply, file) in &replies {
            let mut at = Vec::new();
            found_at(reply, &member, "", &mut at);
            assert!(
                at.is_empty(),
                "{file}: a reply reflow2 gave for {tool} holds `{member}` at {at:?}, so taking it off would hide \
                 what reflow2 answers"
            );
        }
        for tool in &tools {
            assert!(
                replies.iter().any(|(of, _, _)| of == tool),
                "no captured reply of {tool}: nothing holds that reflow2's reply has no `{member}`"
            );
        }
        // Among them, replies that show a writer: an author link.
        let shows_a_writer = replies
            .iter()
            .any(|(_, reply, _)| reply.to_string().contains("\"edge_type\":\"AUTHORED_BY\""));
        assert!(shows_a_writer, "no captured reply shows an author link");
    }
}

#[test]
fn a_member_beside_a_writer_is_taken_off_its_tools_replies_at_any_depth_but_inside_properties() {
    for (member, tools, _) in added_beside_a_writer() {
        let said = json!({"authored_via": "unknown agent"});
        let mut left = json!({
            "node": {"node_id": "req:a", "properties": {}},
            "edges": {"items": [{"edge_type": "AUTHORED_BY", "properties": {}}]},
        });
        left["node"]["properties"][member.as_str()] = json!("a property of this name stays");
        left["edges"]["items"][0]["properties"][member.as_str()] = json!("and so does a link's");
        let mut reply = left.clone();
        reply[member.as_str()] = said.clone();
        reply["node"][member.as_str()] = said.clone();
        reply["edges"]["items"][0][member.as_str()] = said.clone();
        for tool in &tools {
            assert_eq!(without_added(tool, reply.clone()), left, "{tool}");
        }
        let other = captured()
            .iter()
            .map(|e| e.name.as_str())
            .find(|name| !tools.iter().any(|t| t == name))
            .unwrap();
        assert_eq!(without_added(other, reply.clone()), reply, "{other}");
    }
}

#[test]
fn the_interface_names_exactly_the_members_beside_a_writer() {
    let table: BTreeMap<String, BTreeSet<String>> =
        the_additions_beside_a_writer().into_iter().collect();
    let kept: BTreeMap<String, BTreeSet<String>> = added_beside_a_writer()
        .into_iter()
        .map(|(member, tools, _)| (member, tools.into_iter().collect()))
        .collect();
    assert!(
        !table.is_empty(),
        "the table \"The additions beside a writer shown\" has no row"
    );
    assert_eq!(
        table, kept,
        "interface 10, section 11, \"The additions beside a writer shown\" (left) and the list `beside_a_writer` of \
         shared/added.json (right) name different members or tools"
    );
}
