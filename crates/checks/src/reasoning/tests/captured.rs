//! What reflow2 0.105.0 answered on the 133 designs of `crates/tools/tests/captured/reasoning/` (docs/checks.md), read
//! for the tests that hold the evaluator to it: each design as a stand-in, and where two answers differ.

use std::collections::BTreeSet;
use std::path::Path;

use graph::{Properties, Value};
use serde_json::Value as Json;

use super::Design;
use crate::reasoning::REASONING_SAID_OTHERWISE;

/// One captured value, with each part that is said once put in its place.
fn whole(value: &Json, parts: &[Json]) -> Json {
    match value {
        Json::Object(o) => match o.get("#").and_then(Json::as_u64) {
            Some(n) if o.len() == 1 => whole(&parts[n as usize], parts),
            _ => o
                .iter()
                .map(|(k, v)| (k.clone(), whole(v, parts)))
                .collect(),
        },
        Json::Array(items) => items.iter().map(|v| whole(v, parts)).collect(),
        _ => value.clone(),
    }
}

pub(super) fn captured() -> Vec<Json> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools/tests/captured/reasoning");
    let mut designs = Vec::new();
    for file in ["made_designs.json", "reflow2s_reasoning_tests.json"] {
        let text = std::fs::read_to_string(folder.join(file)).unwrap();
        let kept: Json = serde_json::from_str(&text).unwrap();
        let parts = kept["parts"].as_array().unwrap();
        let held = kept["designs"].as_array().unwrap();
        designs.extend(held.iter().map(|d| whole(d, parts)));
    }
    designs
}

fn value(of: &Json) -> Value {
    match of {
        Json::Null => Value::Null,
        Json::Bool(b) => Value::from(*b),
        Json::Number(n) => match n.as_i64() {
            Some(n) => Value::from(n),
            None => Value::from(n.as_f64().unwrap()),
        },
        Json::String(s) => Value::from(s.as_str()),
        Json::Array(items) => Value::List(items.iter().map(value).collect()),
        Json::Object(_) => panic!("no property holds an object"),
    }
}

fn properties(of: &Json) -> Properties {
    let mut held = Properties::new();
    for (name, one) in of.as_object().into_iter().flatten() {
        held.insert(name.clone(), value(one));
    }
    held
}

pub(super) fn design(export: &Json) -> Design {
    let text = |of: &Json, name: &str| of[name].as_str().unwrap().to_string();
    let mut design = Design::new();
    for n in export["nodes"].as_array().unwrap() {
        let (kind, id) = (text(n, "node_type"), text(n, "node_id"));
        design = design.with(&kind, &id, properties(&n["properties"]));
    }
    for e in export["edges"].as_array().unwrap() {
        let (kind, from, to) = (text(e, "edge_type"), text(e, "from_id"), text(e, "to_id"));
        design = design.link(&kind, &from, &to, properties(&e["properties"]));
    }
    design
}

/// reflow2's words as this program says them, by the one list of where the two differ.
pub(super) fn in_our_words(of: &Json) -> Json {
    match of {
        Json::String(text) => {
            let mut text = text.clone();
            for (theirs, ours) in REASONING_SAID_OTHERWISE {
                text = text.replace(theirs, ours);
            }
            Json::String(text)
        }
        Json::Array(items) => items.iter().map(in_our_words).collect(),
        Json::Object(fields) => {
            let fields = fields.iter();
            fields
                .map(|(name, one)| (name.clone(), in_our_words(one)))
                .collect()
        }
        _ => of.clone(),
    }
}

/// Each pair of the list is of words reflow2 answered with, once those before it are put in: one that finds nothing says
/// nothing. What refuses a step written whole is among the answers to its own tool.
#[test]
fn every_word_said_otherwise_is_one_reflow2_said() {
    let captured_steps =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools/tests/captured/steps_written.json");
    let mut texts = std::fs::read_to_string(captured_steps).unwrap();
    for design in captured() {
        for answer in design["answers"].as_array().unwrap() {
            strings(&answer["says"], &mut texts);
        }
    }
    let unmet: Vec<&str> = REASONING_SAID_OTHERWISE
        .iter()
        .map(|(theirs, _)| *theirs)
        .filter(|theirs| !texts.contains(theirs))
        .collect();
    assert_eq!(unmet, NOT_CAPTURED);
}

/// Those that no captured answer holds, though reflow2's source does.
const NOT_CAPTURED: [&str; 0] = [];

fn strings(of: &Json, out: &mut String) {
    match of {
        Json::String(text) => {
            out.push_str(text);
            out.push('\n');
        }
        Json::Array(items) => items.iter().for_each(|i| strings(i, out)),
        Json::Object(fields) => fields.values().for_each(|i| strings(i, out)),
        _ => {}
    }
}

/// Where the two differ, each as one line: the place, what is read here, what reflow2 read.
pub(super) fn apart(here: &Json, there: &Json, at: &str, out: &mut Vec<String>) {
    match (here, there) {
        (Json::Object(a), Json::Object(b)) => {
            let names: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
            for name in names {
                let none = Json::Null;
                let (a, b) = (a.get(name).unwrap_or(&none), b.get(name).unwrap_or(&none));
                apart(a, b, &format!("{at}.{name}"), out);
            }
        }
        (Json::Array(a), Json::Array(b)) if a.len() == b.len() => {
            for (n, (a, b)) in a.iter().zip(b).enumerate() {
                apart(a, b, &format!("{at}[{n}]"), out);
            }
        }
        _ if here == there => {}
        _ => out.push(format!("{at}\n    here  {here}\n    there {there}")),
    }
}
