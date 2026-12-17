//! `graph_report`, beside reflow2 0.105.0's, on the same designs (build 5 step 9, part 1).
//!
//! `captured/graph_report.json` holds four designs reflow2 made in memory on 2026-12-14, each exported before any
//! call, and its reply or refusal to every call made on it, in order (its program file's date masked):
//!
//! - an empty design;
//! - requirements of every certainty, checked at the capability and at the component, built, one check a file
//!   implements and one whose name is cut short, a file confirmed and one a divergence stands against;
//! - four groups of components and of capabilities, the links that join them, two interfaces, a component that joins
//!   two pairs otherwise apart, a file realizing six capabilities beside eight realizing one, two releases, one
//!   deployed, and quality readings, seven falling, one rising and one flat;
//! - twelve open increments, one done but not closed, one overtaken, one deferred epoch, and a change naming one.
//!
//! Each design is asked for the report, as JSON by name, with every check, with every increment, with both, as a
//! document, as a document with an argument that shapes the JSON (refused, and accepted when it is `false`), in a
//! format that does not exist, and held to two sizes.
//!
//! Here each export is imported and each call made in the same order. Every reply must be reflow2's, but for what
//! flo2-core says otherwise, each a named difference (interface 10, section 8): the program is named as flo2-core,
//! a pointer to a tool that is not kept is left out, and the findings' words are said as the findings test has them.
//! A reply held to a size is held from a reply of another size (reflow2's names its program in more words), so there
//! the counts and the lists' lengths are compared.
//!
//! One field of the JSON report is flo2-core's own, on a design with an open increment (interface 10, section 11):
//! what is accepted and scheduled for nothing. One of the four designs holds open increments, so flo2-core's seven
//! JSON replies on it hold the field, and its documents do not. Each reply is passed through `without_added`, which
//! takes off the fields `shared/added.json` lists for the tool and nothing else, before it is set beside reflow2's.

use std::time::Duration;

use exchange::{ExportDocument, ImportOptions};
use graph::WriterFacts;
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::assemble::{Assembled, key_spaces, put_together};
use tools::list::captured_entry;
use tools::served::{Files, Given, Handler, Session, find};

#[path = "shared/said_otherwise.rs"]
#[allow(dead_code)]
mod said_otherwise;
use said_otherwise::said_otherwise;

#[path = "shared/added.rs"]
#[allow(dead_code)]
mod added;
use added::{added_fields, without_added};

const CAPTURED: &str = include_str!("captured/graph_report.json");

fn imported(stamp: &Value, export: &Value) -> Assembled {
    let mut doc = export.clone();
    doc["stamp"] = stamp.clone();
    let doc: ExportDocument = serde_json::from_value(doc).unwrap();
    let store = store::Store::open(
        &store::Place::Memory,
        &key_spaces(),
        store::OpenMode::MakeNew,
    )
    .unwrap();
    let open = put_together(
        &store::Place::Memory,
        store,
        Some(("5555555555555555".into(), "graph".into())),
    )
    .unwrap();
    exchange::import(
        open.design(),
        &doc,
        ImportOptions::default(),
        &tools::on_exchange::settling(),
        WriterFacts::nobody("graph"),
        Duration::from_secs(10),
    )
    .unwrap();
    open
}

/// One call, as the call path makes it. A document is answered as `{"text": ...}`, as the capture keeps it.
fn call(open: &Assembled, args: &Value) -> Result<Value, String> {
    let mut args: Map<String, Value> = args.as_object().cloned().unwrap();
    let entry = captured_entry("graph_report").unwrap();
    let violations = check(&entry.input_schema, &args);
    if !violations.is_empty() {
        return Err(refusal("graph_report", &violations, Transport::Session));
    }
    let budget_chars = args.remove("budget_chars").and_then(|v| v.as_u64());
    let identity = open.design().identity();
    let given = Given {
        args,
        design: &identity,
        views: open.views(),
        search: open.search(),
        budget_chars,
        files: Files::Served,
        today: "2026-12-14".into(),
        transport: Transport::Session,
        session: Session {
            program_stale: Some(false),
            ..Session::default()
        },
    };
    let Handler::Reads(handler) = find("graph_report").unwrap().handler else {
        panic!("graph_report reads");
    };
    match handler(&given, &open.design().view()) {
        Answer::Reply(Reply::Data(map)) => Ok(Value::Object(map)),
        Answer::Reply(Reply::Prose(text)) => Ok(json!({ "text": text })),
        Answer::Refusal(w)
        | Answer::BadArguments(w)
        | Answer::BadArgumentsWithData(w, _)
        | Answer::Failure(w) => Err(w),
    }
}

/// One of reflow2's strings as flo2-core says it.
fn said_as_here(text: &str) -> String {
    let mut text = text.to_string();
    for (theirs, ours) in said_otherwise("findings")
        .iter()
        .chain(said_otherwise("parks_held").iter())
        .chain(said_otherwise("graph_report").iter())
    {
        text = text.replace(theirs, ours);
    }
    text
}

/// Every string in `v` as flo2-core says it.
fn strings_as_here(v: Value) -> Value {
    match v {
        Value::String(s) => Value::String(said_as_here(&s)),
        Value::Object(o) => Value::Object(
            o.into_iter()
                .map(|(k, v)| (k, strings_as_here(v)))
                .collect(),
        ),
        Value::Array(a) => Value::Array(a.into_iter().map(strings_as_here).collect()),
        other => other,
    }
}

/// reflow2's reply as flo2-core gives it: the program named as flo2-core, and its words said as here.
fn as_flo2_core_says(theirs: Value) -> Value {
    let mut theirs = strings_as_here(theirs);
    if let Some(o) = theirs.as_object_mut()
        && o.contains_key("served_by")
    {
        o.insert(
            "served_by".into(),
            json!({"flo2_core_version": env!("CARGO_PKG_VERSION"), "stale": false}),
        );
    }
    theirs
}

/// What a reply held to a size keeps whatever its size: its counts and its lists' lengths.
fn shape(v: &Value) -> Value {
    let mut out = Map::new();
    for (k, x) in v.as_object().unwrap() {
        match x {
            Value::Array(a) => {
                out.insert(k.clone(), json!(a.len()));
            }
            Value::Number(_) | Value::Bool(_) | Value::Null => {
                out.insert(k.clone(), x.clone());
            }
            _ => {}
        }
    }
    Value::Object(out)
}

/// Where two replies first differ, for the message when they do.
fn difference(ours: &Value, theirs: &Value, at: &str) -> Option<String> {
    match (ours, theirs) {
        (Value::Object(a), Value::Object(b)) => {
            for k in a.keys().chain(b.keys()) {
                let (x, y) = (
                    a.get(k).unwrap_or(&Value::Null),
                    b.get(k).unwrap_or(&Value::Null),
                );
                if a.contains_key(k) != b.contains_key(k) {
                    return Some(format!("{at}.{k}: ours {x}, theirs {y}"));
                }
                if let Some(d) = difference(x, y, &format!("{at}.{k}")) {
                    return Some(d);
                }
            }
            None
        }
        (Value::Array(a), Value::Array(b)) => {
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                if let Some(d) = difference(x, y, &format!("{at}[{i}]")) {
                    return Some(d);
                }
            }
            (a.len() != b.len()).then(|| format!("{at}: ours {} long, theirs {}", a.len(), b.len()))
        }
        (Value::String(a), Value::String(b)) if a != b => {
            let at_char = a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count();
            let from = at_char.saturating_sub(60);
            let cut = |s: &str| s.chars().skip(from).take(200).collect::<String>();
            Some(format!(
                "{at} (from character {from}): ours {:?}, theirs {:?}",
                cut(a),
                cut(b)
            ))
        }
        _ => (ours != theirs).then(|| format!("{at}: ours {ours}, theirs {theirs}")),
    }
}

#[test]
fn graph_report_answers_as_reflow2_does() {
    let captured: Value = serde_json::from_str(CAPTURED).unwrap();
    let mut compared = 0;
    let mut documents = 0;
    let mut held = 0;
    let mut refusals = 0;
    // How many of flo2-core's replies held a field flo2-core adds, by the design they were on.
    let mut with_an_added_field = Vec::new();
    for d in captured["designs"].as_array().unwrap() {
        let name = d["design"].as_str().unwrap();
        let open = imported(&captured["stamp"], &d["export"]);
        for (i, c) in d["calls"].as_array().unwrap().iter().enumerate() {
            let label = c["label"].as_str().unwrap();
            let at = format!("{name}, call {i} ({label})");
            let ours = call(&open, &c["args"]);
            if let Some(Value::String(words)) = c.get("refused") {
                assert_eq!(ours, Err(said_as_here(words)), "{at}");
                refusals += 1;
                continue;
            }
            let ours = ours.unwrap_or_else(|w| panic!("{at} refused: {w}"));
            if added_fields()
                .iter()
                .any(|(of, field, _)| of == "graph_report" && ours.get(field).is_some())
            {
                with_an_added_field.push(name.to_string());
            }
            let ours = without_added("graph_report", ours);
            let theirs = as_flo2_core_says(c["reply"].clone());
            if theirs.get("text").is_some() {
                assert!(ours == theirs, "{at}: {:?}", difference(&ours, &theirs, ""));
                documents += 1;
            } else if c["args"].get("budget_chars").is_some() {
                let (ours, theirs) = (shape(&ours), shape(&theirs));
                assert!(ours == theirs, "{at}: {:?}", difference(&ours, &theirs, ""));
                held += 1;
            } else {
                assert!(ours == theirs, "{at}: {:?}", difference(&ours, &theirs, ""));
                compared += 1;
            }
        }
    }
    assert_eq!((compared, documents, held, refusals), (20, 8, 8, 12));
    // The field is on each of the seven JSON replies on the one design with open increments, at every size, and on
    // no document and no reply on a design without one.
    assert_eq!(with_an_added_field, vec!["increments".to_string(); 7]);
}
