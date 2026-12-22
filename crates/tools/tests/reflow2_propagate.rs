//! `propagate_from` beside reflow2 0.105.0's, on the same designs (detailed design 7; interface 10, section 8).
//!
//! `captured/propagate_from.json` holds five designs reflow2 made in memory: every link a change crosses, each way,
//! with risk links and published interfaces; a line of reasoning; a recorded change with and without a snapshot; pins
//! of other designs; and the kept outputs of a redo list. With each, its export and reflow2's reply to every call
//! made on it, refusals included: depths, pages, small budgets, several seeds, unknown ones, a change's id alone and
//! among others, and changes carried on from other designs. Here each export is imported and each call answered;
//! the replies must be the same, field for field, but for what is named below.
//!
//! flo2-core adds one field to this tool's reply, `increments_reached`, on a design that holds an open increment
//! (interface 10, section 11). None of the five designs holds one, so no reply here holds the field and each is
//! compared whole, which the test holds by count; each is passed through `without_added` all the same, so that the
//! comparison stands when a design with an open increment is captured.

use std::time::Duration;

use exchange::{ExportDocument, ImportOptions};
use graph::WriterFacts;
use serde_json::{Map, Value};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::assemble::{Assembled, key_spaces, put_together};
use tools::list::captured_entry;
use tools::served::{Files, Given, Handler, find};

#[path = "shared/added.rs"]
mod added;
use added::{added_fields, without_added};

const CAPTURED: &str = include_str!("captured/propagate_from.json");

/// The id the design is put together with, before the import takes the export's own.
const MADE_AS: &str = "5555555555555555";

/// What reflow2's reply carries that flo2-core's does not: the lines of reasoning a change reaches, read by their
/// rules, and what that reading costs. flo2-core stores a line of reasoning and does not evaluate it (interface 10,
/// section 8).
const NOT_CARRIED: [&str; 7] = [
    "inferences",
    "reasons_to_exist_lost",
    "arguments_lost",
    "objections_returning",
    "checks_gone_stale",
    "rulings_lost",
    "equivalents_reached",
];

/// What flo2-core says otherwise, as reflow2 said it and as it is said here: an arrival's reason names
/// `require_resource`, which flo2-core runs only as a `draw_edges` item (interface 10, rule 7 and section 8).
const SAID_OTHERWISE: &[(&str, &str)] = &[(
    "records what requires it (require_resource), so",
    "records what requires it (a `draw_edges` item `require_resource`), so",
)];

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
        Some((MADE_AS.into(), "propagate".into())),
    )
    .unwrap();
    exchange::import(
        open.design(),
        &doc,
        ImportOptions::default(),
        &tools::on_exchange::settling(),
        WriterFacts::nobody("propagate"),
        Duration::from_secs(10),
    )
    .unwrap();
    open
}

/// One call, as the call path makes it: the argument check, `budget_chars` handed over beside the arguments, then
/// the handler.
fn call(open: &Assembled, args: &Value) -> Result<Value, String> {
    let mut args: Map<String, Value> = args.as_object().cloned().unwrap();
    let entry = captured_entry("propagate_from").unwrap();
    let violations = check(&entry.input_schema, &args);
    if !violations.is_empty() {
        return Err(refusal("propagate_from", &violations, Transport::Session));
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
        today: "2026-12-12".into(),
        transport: Transport::Session,
        session: Default::default(),
    };
    let Handler::ReadsCarried(handler) = find("propagate_from").unwrap().handler else {
        panic!("propagate_from reads");
    };
    match handler(&given, &open.design().view(), None) {
        Answer::Reply(Reply::Data(map)) => Ok(Value::Object(map)),
        Answer::Refusal(w)
        | Answer::BadArguments(w)
        | Answer::BadArgumentsWithData(w, _)
        | Answer::Failure(w) => Err(w),
        other => panic!("{other:?}"),
    }
}

/// Every string equal to the design's own id, made `<design>`, so the replies do not hang on what either side
/// calls the design.
fn masked(v: Value, id: &str) -> Value {
    match v {
        Value::String(s) if s == id => Value::String("<design>".into()),
        Value::Array(a) => Value::Array(a.into_iter().map(|x| masked(x, id)).collect()),
        Value::Object(o) => Value::Object(o.into_iter().map(|(k, x)| (k, masked(x, id))).collect()),
        other => other,
    }
}

/// reflow2's words as flo2-core says them.
fn as_said_here(v: Value) -> Value {
    match v {
        Value::String(mut t) => {
            for (theirs, ours) in SAID_OTHERWISE {
                t = t.replace(theirs, ours);
            }
            Value::String(t)
        }
        Value::Array(a) => Value::Array(a.into_iter().map(as_said_here).collect()),
        Value::Object(o) => {
            Value::Object(o.into_iter().map(|(k, x)| (k, as_said_here(x))).collect())
        }
        other => other,
    }
}

/// reflow2's reply without what flo2-core does not carry.
fn as_carried(mut reply: Value) -> Value {
    if let Some(o) = reply.as_object_mut() {
        for k in NOT_CARRIED {
            o.remove(k);
        }
    }
    reply
}

fn differences(path: &str, ours: &Value, theirs: &Value, out: &mut Vec<String>) {
    match (ours, theirs) {
        (Value::Object(a), Value::Object(b)) => {
            let keys: std::collections::BTreeSet<&String> = a.keys().chain(b.keys()).collect();
            for k in keys {
                match (a.get(k), b.get(k)) {
                    (Some(x), Some(y)) => differences(&format!("{path}.{k}"), x, y, out),
                    (Some(x), None) => out.push(format!("{path}.{k}: only here: {x}")),
                    (None, Some(y)) => out.push(format!("{path}.{k}: only in reflow2: {y}")),
                    (None, None) => unreachable!(),
                }
            }
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                differences(&format!("{path}[{i}]"), x, y, out);
            }
        }
        _ if ours != theirs => out.push(format!("{path}: here {ours}, reflow2 {theirs}")),
        _ => {}
    }
}

#[test]
fn each_walk_answers_as_reflow2_answered_it() {
    let captured: Value = serde_json::from_str(CAPTURED).unwrap();
    let mut failures = Vec::new();
    let mut compared = 0;
    let mut carried_less = 0;
    let (mut answered, mut held_an_added_field) = (0, 0);
    for d in captured["designs"].as_array().unwrap() {
        let name = d["design"].as_str().unwrap();
        let open = imported(&captured["stamp"], &d["export"]);
        let here = open.design().identity().id;
        // reflow2's own id for the design, from any reply that names it.
        let theirs_id = d["calls"]
            .as_array()
            .unwrap()
            .iter()
            .find_map(|c| c["reply"]["design"].as_str())
            .unwrap()
            .to_string();
        for c in d["calls"].as_array().unwrap() {
            let label = c["label"].as_str().unwrap();
            let ours = call(&open, &c["args"]);
            let mut out = Vec::new();
            match (ours, c.get("reply"), c.get("refused")) {
                (Ok(ours), Some(theirs), _) => {
                    if NOT_CARRIED.iter().any(|k| theirs.get(k).is_some()) {
                        carried_less += 1;
                    }
                    answered += 1;
                    if added_fields().iter().any(|(tool, field, _)| {
                        tool == "propagate_from" && ours.get(field).is_some()
                    }) {
                        held_an_added_field += 1;
                    }
                    let theirs = masked(as_said_here(as_carried(theirs.clone())), &theirs_id);
                    let ours = masked(without_added("propagate_from", ours), &here);
                    differences("", &ours, &theirs, &mut out);
                }
                (Err(ours), _, Some(Value::String(theirs))) if &ours == theirs => {}
                (ours, theirs, refused) => {
                    out.push(format!("here {ours:?}, reflow2 {theirs:?} / {refused:?}"));
                }
            }
            if !out.is_empty() {
                out.truncate(12);
                failures.push(format!("{name} | {label}:\n  {}", out.join("\n  ")));
            }
            compared += 1;
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(compared, 59);
    // Five replies of reflow2 carry the reasoning it reads; the rest are compared whole.
    assert_eq!(carried_less, 5);
    // No design here holds an open increment, so none of the 54 replies holds the field flo2-core adds: each is,
    // field for field, the reply reflow2 gave.
    assert_eq!((answered, held_an_added_field), (54, 0));
}
