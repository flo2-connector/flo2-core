//! What reflow2 0.105.0 answered on the 133 designs of `crates/tools/tests/captured/reasoning/` (docs/checks.md), read
//! for the tests that hold the evaluator to it: each design as a stand-in, and where two answers differ.

use std::collections::BTreeSet;
use std::path::Path;

use graph::{Properties, Value};
use serde_json::Value as Json;

use super::Design;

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

/// reflow2's words, with this program's name where it names itself: as the one that works a truth out, and as the one that
/// neither changes a status nor gives a word that is its owner's.
pub(super) fn in_our_name(of: &Json) -> Json {
    let text = of.to_string();
    let text = text.replace("reflow2 computes no truth", "flo2-core computes no truth");
    let text = text.replace(
        "reflow2 cannot see a change",
        "flo2-core cannot see a change",
    );
    let text = text.replace(
        "reflow2 leaves every status",
        "flo2-core leaves every status",
    );
    let text = text.replace(
        "or a checker's, never reflow2's",
        "or a checker's, never flo2-core's",
    );
    serde_json::from_str(&text).unwrap()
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
