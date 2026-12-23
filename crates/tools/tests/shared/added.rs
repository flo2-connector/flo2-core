//! The reply fields flo2-core adds to a tool reflow2 serves, read from the one place they are kept: `added.json`
//! beside this file (interface 10, rule 8 and section 11; detailed design 11, "What flo2-core adds to a reflow2
//! tool"). A test that sets flo2-core's reply of such a tool beside one reflow2 gave passes flo2-core's through
//! [`without_added`] where it masks the design's id, so reflow2's captured answers keep passing as captured and
//! nothing else is set aside. `added_one_place.rs` holds the list.
//!
//! The file's second list, `on_every_write`, holds the fields `callpath` puts on every write's reply in a stage of
//! its own. The tests here call each handler as the call path calls it and not through it, so no reply they compare
//! holds such a field, and [`without_added`] takes none off; `added_one_place.rs` holds that list too, and `host`'s
//! tests and the comparison script that starts the program read it from the same file.
//!
//! The file's third list, `beside_a_writer`, holds the members flo2-core puts beside reflow2's fields wherever a reply
//! shows who wrote something: at the top of a reply, or inside it, beside a link's or a record's `properties`.
//! [`without_added`] takes such a member off the replies of the tools its row names at any depth, except inside a
//! `properties` object, which is as stored; `added_one_place.rs` holds that no reply reflow2 gave holds one.
//!
//! The argument flo2-core adds to every tool that writes shows in one place of reflow2's words: the refusal of an
//! argument a tool does not take lists every argument it does take. The file's fourth list,
//! `arguments`, holds each argument added, and `as_here.rs` beside this file says reflow2's refusal with it; every test
//! that sets such a refusal beside reflow2's passes reflow2's words through that.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use serde_json::Value;

const KEPT: &str = include_str!("added.json");

static FIELDS: LazyLock<Vec<(String, String, String)>> = LazyLock::new(|| {
    let doc: Value = serde_json::from_str(KEPT).expect("added.json is JSON");
    doc["fields"]
        .as_array()
        .expect("added.json holds `fields`")
        .iter()
        .map(|row| {
            let text = |field: &str| -> String {
                row[field]
                    .as_str()
                    .unwrap_or_else(|| panic!("a row of added.json has no `{field}`"))
                    .to_string()
            };
            (text("tool"), text("field"), text("why"))
        })
        .collect()
});

/// Every row of the file: a tool, a top field of its reply that flo2-core adds, and why.
pub fn added_fields() -> &'static [(String, String, String)] {
    &FIELDS
}

/// Every row of the file's second list: a top field that is on every write's reply, and why. It names no tool.
// Read by `added_one_place.rs` alone of the tests that share this file.
#[allow(dead_code)]
pub fn added_on_every_write() -> Vec<(String, String)> {
    let doc: Value = serde_json::from_str(KEPT).expect("added.json is JSON");
    doc["on_every_write"]
        .as_array()
        .expect("added.json holds `on_every_write`")
        .iter()
        .map(|row| {
            let text = |field: &str| -> String {
                row[field]
                    .as_str()
                    .unwrap_or_else(|| panic!("a row of `on_every_write` has no `{field}`"))
                    .to_string()
            };
            assert_eq!(
                row.as_object().map(serde_json::Map::len),
                Some(2),
                "a row of `on_every_write` is a field and why, and names no tool"
            );
            (text("field"), text("why"))
        })
        .collect()
}

/// Every row of the file's third list: a member put beside reflow2's fields wherever a reply of the tools named shows
/// who wrote something, the tools, and why.
pub fn added_beside_a_writer() -> Vec<(String, Vec<String>, String)> {
    let doc: Value = serde_json::from_str(KEPT).expect("added.json is JSON");
    doc["beside_a_writer"]
        .as_array()
        .expect("added.json holds `beside_a_writer`")
        .iter()
        .map(|row| {
            let text = |field: &str| -> String {
                row[field]
                    .as_str()
                    .unwrap_or_else(|| panic!("a row of `beside_a_writer` has no `{field}`"))
                    .to_string()
            };
            let tools = row["tools"]
                .as_array()
                .expect("a row of `beside_a_writer` names its tools")
                .iter()
                .map(|t| t.as_str().expect("a tool is named by its name").to_string())
                .collect();
            (text("member"), tools, text("why"))
        })
        .collect()
}

/// The members of `beside_a_writer` that `tool`'s replies may hold.
pub fn members_beside_a_writer(tool: &str) -> Vec<String> {
    added_beside_a_writer()
        .into_iter()
        .filter(|(_, tools, _)| tools.iter().any(|t| t == tool))
        .map(|(member, _, _)| member)
        .collect()
}

/// `value` with every member named in `members` taken off, at any depth, except inside a `properties` object, which
/// is a record's or a link's own, as stored.
pub fn without_members(value: &mut Value, members: &[String]) {
    match value {
        Value::Object(o) => {
            for member in members {
                o.remove(member);
            }
            for (key, inner) in o.iter_mut() {
                if key != "properties" {
                    without_members(inner, members);
                }
            }
        }
        Value::Array(items) => {
            for inner in items {
                without_members(inner, members);
            }
        }
        _ => {}
    }
}

/// flo2-core's reply of `tool` with the fields flo2-core adds to that tool's reply taken off: what is left is what
/// reflow2 answers. Only that tool's replies are touched: the fields of `fields` only at the top, and the members of
/// `beside_a_writer` at any depth but inside a `properties` object.
pub fn without_added(tool: &str, mut reply: Value) -> Value {
    if let Some(top) = reply.as_object_mut() {
        for (_, field, _) in added_fields().iter().filter(|(of, _, _)| of == tool) {
            top.remove(field);
        }
    }
    without_members(&mut reply, &members_beside_a_writer(tool));
    reply
}

/// The captures that keep each answer whole, as the protocol carried it (build 8, step 7): `captures.rs` reads them, and
/// `added_one_place.rs` holds them to the same rule. [`reflow2_replies`] reads of them only the replies of a tool no other
/// file holds one of.
#[allow(dead_code)]
pub const WHOLE_ANSWERS: [&str; 3] = [
    "reflow2s_own_tests.json",
    "served_for_others.json",
    "thin_tools.json",
];

/// Every call reflow2 answered that a file under `captured/` holds: the tool, and the reply. A call names its tool
/// beside its reply, in every file but one that is named for the tool all its calls are of
/// (`captured/propagate_from.json`): there a `reply` with no `tool` beside it is a reply of the tool the file is
/// named for. A design a file holds under `export` is the document reflow2's `export_graph` answered with, the
/// design the file's calls were then asked of, so it is a reply of `export_graph`.
// Read by `added_one_place.rs` and, through [`unnamed`], by the tests of a field flo2-core adds.
#[allow(dead_code)]
pub fn reflow2_replies() -> Vec<(String, Value, String)> {
    fn walk(v: &Value, file: &str, of: Option<&str>, out: &mut Vec<(String, Value, String)>) {
        match v {
            Value::Object(o) => {
                let tool = o.get("tool").and_then(Value::as_str).or(of);
                if let (Some(tool), Some(reply)) = (tool, o.get("reply")) {
                    out.push((tool.to_string(), reply.clone(), file.to_string()));
                }
                if let Some(export) = o.get("export").filter(|e| {
                    e.get("graph_id").is_some() && e.get("nodes").is_some_and(Value::is_array)
                }) {
                    out.push(("export_graph".to_string(), export.clone(), file.to_string()));
                }
                for inner in o.values() {
                    walk(inner, file, of, out);
                }
            }
            Value::Array(items) => {
                for inner in items {
                    walk(inner, file, of, out);
                }
            }
            _ => {}
        }
    }
    let kept: BTreeSet<&str> = tools::list::captured()
        .iter()
        .map(|e| e.name.as_str())
        .collect();
    let folder = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/captured");
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&folder).expect("the crate holds tests/captured/") {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if name.ends_with(".json") && !WHOLE_ANSWERS.contains(&name.as_str()) {
            let text = std::fs::read_to_string(&path).unwrap();
            let doc: Value =
                serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name} is not JSON: {e}"));
            // The tool a file is named for, when it is named for one.
            let of = name
                .strip_suffix(".json")
                .filter(|stem| kept.contains(stem));
            walk(&doc, &name, of, &mut out);
        }
    }
    // A tool none of those files holds a reply of, `import_graph` alone: its replies in the captures kept whole.
    let held: BTreeSet<String> = out.iter().map(|(tool, _, _)| tool.clone()).collect();
    for name in WHOLE_ANSWERS {
        let text = std::fs::read_to_string(folder.join(name)).unwrap();
        let doc: Value = serde_json::from_str(&text).unwrap();
        let mut whole = Vec::new();
        whole_replies(&doc, name, &mut whole);
        out.extend(
            whole
                .into_iter()
                .filter(|(tool, _, _)| !held.contains(tool)),
        );
    }
    out
}

/// The replies a capture kept whole holds, each with its tool: what the protocol's result carried as data.
fn whole_replies(v: &Value, file: &str, out: &mut Vec<(String, Value, String)>) {
    if let (Some(tool), Some(reply)) = (
        v.get("tool").and_then(Value::as_str),
        v.pointer("/result/structuredContent"),
    ) {
        out.push((tool.to_string(), reply.clone(), file.to_string()));
    }
    match v {
        Value::Object(o) => o.values().for_each(|inner| whole_replies(inner, file, out)),
        Value::Array(items) => items
            .iter()
            .for_each(|inner| whole_replies(inner, file, out)),
        _ => {}
    }
}

/// The top fields reflow2 0.105.0's replies of each tool hold, over every reply of it the files under `captured/`
/// keep.
static REFLOW2_FIELDS: LazyLock<BTreeMap<String, BTreeSet<String>>> = LazyLock::new(|| {
    let mut fields: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (tool, reply, _) in reflow2_replies() {
        if let Some(top) = reply.as_object() {
            fields.entry(tool).or_default().extend(top.keys().cloned());
        }
    }
    fields
});

/// The top fields of flo2-core's `reply` of `tool` that nobody named: no reply reflow2 gave for the tool holds one
/// of that name, and no row of `fields` names it for the tool. Empty when every field is reflow2's or named. A field
/// of `on_every_write` is not passed: `callpath` puts it on, and no handler's reply holds it. A tool with no reply
/// of reflow2's captured has no fields to read as reflow2's, so asking of it fails the test. The designs captured
/// as `export_graph`'s replies keep four of the top fields of reflow2's document, so an export is set beside one
/// held to be reflow2's with [`unnamed_beside`].
///
/// A test of a field flo2-core adds asks this of each reply that holds the field, so a field added beside it that
/// is not a row here fails there, in the state that shows it, as a comparison with reflow2 cannot: reflow2 has no
/// answer to set beside a design where something stands unanswered (increment "a change leaves something owed",
/// step 5).
// Read by `added_one_place.rs` and the tests of a field flo2-core adds.
#[allow(dead_code)]
pub fn unnamed(tool: &str, reply: &Value) -> Vec<String> {
    let theirs = REFLOW2_FIELDS.get(tool).unwrap_or_else(|| {
        panic!("no captured reply of {tool}: nothing says which of its fields are reflow2's")
    });
    let Some(top) = reply.as_object() else {
        return Vec::new();
    };
    let beside = members_beside_a_writer(tool);
    top.keys()
        .filter(|field| {
            !theirs.contains(*field)
                && !beside.contains(*field)
                && !added_fields()
                    .iter()
                    .any(|(of, named, _)| of == tool && named == *field)
        })
        .cloned()
        .collect()
}

/// The top fields of flo2-core's `reply` of `tool` that nobody named, set beside `as_reflow2_gives`, a reply of the
/// same tool that a test holds is reflow2's, in place of the replies captured: no field of that reply holds the
/// name, and no row of `fields` names it for the tool. It is for `export_graph`, whose captured designs keep four of
/// the top fields of reflow2's document.
// Read by the tests of a field flo2-core adds.
#[allow(dead_code)]
pub fn unnamed_beside(tool: &str, reply: &Value, as_reflow2_gives: &Value) -> Vec<String> {
    let (Some(top), Some(theirs)) = (reply.as_object(), as_reflow2_gives.as_object()) else {
        return Vec::new();
    };
    top.keys()
        .filter(|field| {
            !theirs.contains_key(*field)
                && !added_fields()
                    .iter()
                    .any(|(of, named, _)| of == tool && named == *field)
        })
        .cloned()
        .collect()
}
