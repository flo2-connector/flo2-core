//! A refusal that says what is needed to create a record names what the tool takes (interface 10, section 8,
//! "`add_component` without a description is refused"). reflow2's `add_component` asked for `purpose`, the name the
//! description is stored under, and then refused it. So every tool that takes a record's id is asked, as a client
//! asks it, with nothing but the id and what its schema demands; then it is given what each refusal names, by that
//! name, until the record is written.

#![cfg(feature = "rocksdb")]

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value, json};

#[path = "shared/a_client.rs"]
#[allow(dead_code)]
mod a_client;
use a_client::{Folder, Session};

/// The words of such a refusal, after the names.
const REQUIRED: [&str; 2] = [" is required to CREATE ", " are required to CREATE "];

/// Every tool that refuses so. One more is one more that is held here, and one fewer is no longer asked.
const REFUSE_SO: [&str; 13] = [
    "add_artifact",
    "add_capability",
    "add_change_event",
    "add_component",
    "add_constraint",
    "add_decision",
    "add_epoch",
    "add_interface",
    "add_release",
    "add_requirement",
    "add_verification",
    "plan_epoch",
    "record_finding",
];

/// Something an argument takes, by its schema: the first word of a list of them, a number, or a text.
fn something(schema: &Value) -> Value {
    if let Some(words) = schema["enum"].as_array() {
        return words[0].clone();
    }
    let of = |kind: &str| {
        schema["type"] == kind
            || schema["type"]
                .as_array()
                .is_some_and(|t| t.contains(&json!(kind)))
    };
    match of("integer") || of("number") {
        true => json!(1),
        false => json!("The valve opens by hand"),
    }
}

/// What the answer refuses in, or nothing when it wrote.
fn refused(answer: &Value) -> Option<String> {
    let result = &answer["result"];
    match (&answer["error"]["message"], result["isError"] == true) {
        (Value::String(words), _) => Some(words.clone()),
        (_, true) => Some(result["content"][0]["text"].to_string()),
        _ => None,
    }
}

/// The names a refusal says are required to create the record: those in backticks before it says so.
fn asked_for(words: &str) -> Option<BTreeSet<String>> {
    let at = REQUIRED.iter().find_map(|says| words.find(says))?;
    let names = words[..at].split('`').skip(1).step_by(2);
    Some(names.map(str::to_string).collect())
}

#[test]
fn every_tool_that_creates_a_record_asks_for_what_it_takes_and_then_takes_it() {
    let folder = Folder::new("a refusal names what the tool takes");
    let store = folder.0.join("graph");
    let mut session = Session::start(&folder.0, &["--graph-path", store.to_str().unwrap()]);
    let here = json!({"id": "cmp:here", "name": "The tank", "description": "It holds water."});
    assert_eq!(
        refused(&session.call("add_component", &here, None)),
        None,
        "a part to record a finding of"
    );
    let tools = session.list();
    let mut asked: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for tool in tools.as_array().unwrap() {
        let name = tool["name"].as_str().unwrap();
        let takes = tool["inputSchema"]["properties"].as_object();
        let Some(takes) = takes.filter(|takes| takes.contains_key("id")) else {
            continue;
        };
        let mut args = Map::new();
        let demanded = tool["inputSchema"]["required"].as_array();
        for field in demanded.into_iter().flatten().filter_map(Value::as_str) {
            let value = match field {
                "id" => json!(format!("made:{name}")),
                "subject_id" => json!("cmp:here"),
                _ => something(&takes[field]),
            };
            args.insert(field.into(), value);
        }
        // A refusal may name them one after another, so it is followed until there is none of this kind.
        for _ in 0..takes.len() {
            let answer = session.call(name, &Value::Object(args.clone()), None);
            let words = refused(&answer);
            let Some(names) = words.as_deref().and_then(asked_for) else {
                if asked.contains_key(name) {
                    assert_eq!(words, None, "{name} was given what it asked for: {args:?}");
                }
                break;
            };
            assert!(!names.is_empty(), "{name}: {words:?}");
            for field in names {
                assert!(
                    takes.contains_key(&field),
                    "{name} asks for `{field}`, which it does not take: {words:?}"
                );
                let before = args.insert(field.clone(), something(&takes[&field]));
                assert_eq!(before, None, "{name} was given `{field}` and asks again");
                asked.entry(name.into()).or_default().push(field);
            }
        }
    }
    session.stop();
    let refuse_so: Vec<&str> = asked.keys().map(String::as_str).collect();
    assert_eq!(refuse_so, REFUSE_SO, "{asked:#?}");
}
