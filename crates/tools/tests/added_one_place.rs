//! What flo2-core adds to a tool reflow2 serves is kept in one place of each kind, and named in the interface
//! (interface 10, rule 8 and section 11; detailed design 11, "What flo2-core adds to a reflow2 tool").
//!
//! An added argument is a row of `tools::list::ADDED`; an added reply field is a row of `shared/added.json`; and the
//! table "The additions" of interface 10, section 11, names exactly those rows. So an addition cannot be made
//! without being named where a client's reader looks, and a comparison with reflow2 sets aside the added fields
//! and nothing else. The tests of `tools::list` hold the argument's side: that reflow2 reads no argument of that
//! name, that it is optional, and that nothing else in the tool's entry moved.

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde_json::{Value, json};
use tools::list::{ADDED, ADDED_MARK, captured, captured_entry};

#[path = "shared/added.rs"]
mod added;
use added::{added_fields, without_added};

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

/// Every call reflow2 answered that a file under `captured/` holds: the tool, and the reply.
fn captured_replies() -> Vec<(String, Value, String)> {
    fn walk(v: &Value, file: &str, out: &mut Vec<(String, Value, String)>) {
        match v {
            Value::Object(o) => {
                if let (Some(tool), Some(reply)) =
                    (o.get("tool").and_then(Value::as_str), o.get("reply"))
                {
                    out.push((tool.to_string(), reply.clone(), file.to_string()));
                }
                for inner in o.values() {
                    walk(inner, file, out);
                }
            }
            Value::Array(items) => {
                for inner in items {
                    walk(inner, file, out);
                }
            }
            _ => {}
        }
    }
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/captured");
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&folder).expect("the crate holds tests/captured/") {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "json") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let text = std::fs::read_to_string(&path).unwrap();
            let doc: Value =
                serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name} is not JSON: {e}"));
            walk(&doc, &name, &mut out);
        }
    }
    out
}

#[test]
fn each_added_reply_field_names_a_kept_tool_once_and_says_why() {
    let kept: BTreeSet<&str> = captured().iter().map(|e| e.name.as_str()).collect();
    let mut seen = BTreeSet::new();
    assert!(!added_fields().is_empty());
    for (tool, field, why) in added_fields() {
        assert!(kept.contains(tool.as_str()), "{tool} is not one of the 74");
        assert!(
            seen.insert((tool, field)),
            "`{field}` of {tool} is listed twice"
        );
        assert!(!field.is_empty() && !why.is_empty(), "{tool}");
    }
}

#[test]
fn no_reply_reflow2_gave_holds_an_added_field() {
    let replies = captured_replies();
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
            assert!(
                !text.contains(tool.as_str()) || text.contains("added.json"),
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
