//! Every capture of reflow2 0.105.0's answers in this folder's `captured/`, read into one form: a design, what it starts
//! from, and the calls made on it in order, each with its answer (build 8, step 7).
//!
//! The files are of three forms. A list of calls, each on the design its `design` names, started empty, with the calls
//! that set it up in `captured/setups.json`; a list of designs, each with the document it starts from and its calls;
//! and `reflow2s_own_tests.json`, which is a list of designs that says once whatever it would say twice.

use std::path::Path;

use serde_json::{Map, Value, json};

/// A captured design.
pub struct Captured {
    /// The file, without its extension.
    pub capture: String,
    /// The design's name in the file; empty where the file has one.
    pub name: String,
    /// The document it starts from; none when it starts empty.
    pub export: Option<Value>,
    /// Whether the program was started for reading only.
    pub read_only: bool,
    pub calls: Vec<Call>,
}

/// A captured call, with what came before it.
pub struct Call {
    pub label: String,
    /// The calls that set the design up before it: the tool, the arguments.
    pub before: Vec<(String, Value)>,
    /// The call as captured: `tool`, `args`, `meta` where it had one, and its answer.
    pub call: Value,
    /// reflow2's answer to the same call served for others, where it is another (`captured/served_for_others.json`).
    pub served_for_others: Option<Value>,
}

/// The files that hold no call: names, words asked of a search, setups, and answers kept beside the others.
pub const NO_CALLS: [&str; 5] = [
    "find_tools",
    "find_tools_relation_corpus",
    "reflow2_tool_names",
    "served_for_others",
    "setups",
];

fn read(name: &str) -> Value {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools/tests/captured");
    let path = folder.join(format!("{name}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The names of the files, in order.
pub fn files() -> Vec<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools/tests/captured");
    let mut files: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .filter_map(|f| {
            let name = f.unwrap().file_name().to_string_lossy().into_owned();
            name.strip_suffix(".json").map(String::from)
        })
        .collect();
    files.sort();
    files
}

/// `v` with each `{"#": n}` in it made the part it stands for.
fn whole(v: &Value, parts: &[Value]) -> Value {
    match v {
        Value::Object(map) if map.len() == 1 && map.contains_key("#") => {
            whole(&parts[map["#"].as_u64().unwrap() as usize], parts)
        }
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(k, v)| (k.clone(), whole(v, parts)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(|v| whole(v, parts)).collect()),
        other => other.clone(),
    }
}

/// A call that set a design up, as flo2-core takes it. reflow2 made a pin with its hash by hand; no generic writer does
/// that here (interface 10, section 8), so such a pin comes in first, by an import, which brings what a file holds.
fn set_up(tool: &str, args: &Value) -> Vec<(String, Value)> {
    let mut args = args.clone();
    let mut pins = Vec::new();
    if let Some(nodes) = args.get_mut("nodes").and_then(Value::as_array_mut) {
        nodes.retain(|n| {
            let hashed = n["props"].get("design_address_hash").is_some();
            if hashed {
                pins.push(json!({"node_type": n["node_type"], "node_id": n["id"], "properties": n["props"]}));
            }
            !hashed
        });
    }
    let mut calls = Vec::new();
    if !pins.is_empty() {
        let document = json!({"nodes": pins, "edges": []});
        calls.push(("import_graph".into(), json!({"document": document})));
    }
    calls.push((tool.into(), args));
    calls
}

fn call(call: &Value, n: usize, tool: &str, before: &Value, others: &Value) -> Call {
    let mut call = call.clone();
    if call.get("tool").is_none() {
        call["tool"] = json!(tool);
    }
    let label = call["label"]
        .as_str()
        .map_or_else(|| format!("call {n}"), String::from);
    let before = before[label.as_str()].as_array().into_iter().flatten();
    Call {
        before: before
            .flat_map(|b| set_up(b[0].as_str().unwrap(), &b[1]))
            .collect(),
        served_for_others: others.get(n.to_string()).cloned(),
        label,
        call,
    }
}

/// Every design of every file, in order.
pub fn all() -> Vec<Captured> {
    let setups = read("setups");
    let others = read("served_for_others");
    let mut out = Vec::new();
    for file in files()
        .into_iter()
        .filter(|f| !NO_CALLS.contains(&f.as_str()))
    {
        let captured = read(&file);
        let mut add = |name: &str, export: Option<Value>, read_only: bool, calls: &[Value]| {
            let before = &setups["setups"][&file][name];
            let others = &others["answers"][&file][name];
            let calls = calls.iter().enumerate();
            let calls = calls
                .map(|(n, c)| call(c, n, &file, before, others))
                .collect();
            out.push(Captured {
                capture: file.clone(),
                name: name.into(),
                export,
                read_only,
                calls,
            });
        };
        if let Some(calls) = captured.as_array() {
            let mut by_design: Vec<(&str, Vec<Value>)> = Vec::new();
            for call in calls {
                let name = call["design"].as_str().unwrap_or_default();
                match by_design.iter_mut().find(|(d, _)| *d == name) {
                    Some((_, list)) => list.push(call.clone()),
                    None => by_design.push((name, vec![call.clone()])),
                }
            }
            for (name, calls) in by_design {
                add(name, None, false, &calls);
            }
            continue;
        }
        let empty = Vec::new();
        let parts = captured["parts"].as_array().unwrap_or(&empty);
        let mut seen: Map<String, Value> = Map::new();
        for design in captured["designs"].as_array().unwrap() {
            let mut export = whole(&design["export"], parts);
            if export.is_object() && export.get("stamp").is_none() && captured["stamp"].is_object()
            {
                export["stamp"] = captured["stamp"].clone();
            }
            // The findings' captures hold each design's one answer of `detect_gaps`, with room for everything.
            let calls = match design.get("detect_gaps") {
                Some(reply) => vec![json!({"label": "detect_gaps", "tool": "detect_gaps",
                    "args": {"budget_chars": 10_000_000}, "reply": reply})],
                None => match whole(&design["calls"], parts) {
                    Value::Array(calls) => calls,
                    _ => Vec::new(),
                },
            };
            let test = design["test"].as_str();
            let mut name = design["design"]
                .as_str()
                .or(test)
                .unwrap_or_default()
                .to_string();
            // A test may have made several designs.
            let times = seen.get(&name).and_then(Value::as_u64).unwrap_or(0) + 1;
            seen.insert(name.clone(), json!(times));
            if times > 1 {
                name = format!("{name}, design {times}");
            }
            let read_only = design["read_only"] == json!(true);
            add(
                &name,
                export.is_object().then_some(export),
                read_only,
                &calls,
            );
        }
    }
    out
}
