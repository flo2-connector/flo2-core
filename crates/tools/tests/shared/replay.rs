//! Replaying calls reflow2 0.105.0 answered, for the comparisons of `reconcile`'s tools: a captured design
//! imported, one call made as the call path makes it, and two replies set side by side.

use std::time::Duration;

use exchange::{ExportDocument, ImportOptions};
use graph::{ReadCounter, WriterFacts};
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::assemble::{Assembled, key_spaces, put_together};
use tools::list::captured_entry;
use tools::served::{Files, Given, Handler, Session, find};

pub fn imported(stamp: &Value, export: &Value) -> Assembled {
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
        Some(("6666666666666666".into(), "reconcile".into())),
    )
    .unwrap();
    exchange::import(
        open.design(),
        &doc,
        ImportOptions::default(),
        &tools::on_exchange::settling(),
        WriterFacts::nobody("reconcile"),
        Duration::from_secs(10),
    )
    .unwrap();
    open
}

/// What one call answered, and what it did to the design.
pub struct Called {
    pub answer: Result<Value, String>,
    /// Whether its batch committed anything.
    pub committed: bool,
    /// How many reads its handler made of the design.
    pub reads: u64,
}

/// One call, as the call path makes it: the argument check, then the handler, a write in a batch of its own that
/// is committed only on a reply.
pub fn call(open: &Assembled, tool: &str, args: &Value) -> Called {
    let mut args: Map<String, Value> = args.as_object().cloned().unwrap();
    let entry = captured_entry(tool).unwrap();
    let violations = check(&entry.input_schema, &args);
    if !violations.is_empty() {
        return Called {
            answer: Err(refusal(tool, &violations, Transport::Session)),
            committed: false,
            reads: 0,
        };
    }
    // The call path hands a declared `budget_chars` over beside the arguments, and takes `echo` out.
    let declared = entry.input_schema["properties"]
        .as_object()
        .is_some_and(|p| p.contains_key("budget_chars"));
    let budget_chars = if declared {
        args.remove("budget_chars").and_then(|v| v.as_u64())
    } else {
        None
    };
    args.remove("echo");
    let identity = open.design().identity();
    let given = Given {
        args,
        design: &identity,
        views: open.views(),
        search: open.search(),
        budget_chars,
        files: Files::Served,
        today: "2026-12-15".into(),
        transport: Transport::Session,
        session: Session::default(),
    };
    let counter = ReadCounter::new();
    let (answer, committed) = match find(tool).unwrap().handler {
        Handler::Writes(handler) => {
            let mut batch = open
                .design()
                .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
                .unwrap();
            batch.set_counter(counter.clone());
            let answer = handler(&given, &mut batch);
            let committed = if matches!(answer, Answer::Reply(_)) {
                batch.commit().unwrap().committed
            } else {
                batch.discard();
                false
            };
            (answer, committed)
        }
        Handler::Reads(handler) => (
            handler(&given, &open.design().view().with_counter(counter.clone())),
            false,
        ),
        Handler::Imports(_) => unreachable!("no call here imports"),
    };
    let answer = match answer {
        Answer::Reply(Reply::Data(map)) => Ok(Value::Object(map)),
        Answer::Reply(Reply::Prose(text)) => Ok(json!({ "text": text })),
        Answer::Refusal(w)
        | Answer::BadArguments(w)
        | Answer::BadArgumentsWithData(w, _)
        | Answer::Failure(w) => Err(w),
    };
    Called {
        answer,
        committed,
        reads: counter.total(),
    }
}

/// The design's id masked wherever a record carries it: reflow2 held each design under its own.
pub fn masked(mut reply: Value) -> Value {
    match &mut reply {
        Value::Object(o) => {
            for (k, v) in o.iter_mut() {
                if k == "graph_id" {
                    *v = json!("<design>");
                } else {
                    *v = masked(v.take());
                }
            }
        }
        Value::Array(items) => {
            for v in items.iter_mut() {
                *v = masked(v.take());
            }
        }
        _ => {}
    }
    reply
}

/// reflow2's refusal as flo2-core says it: a refusal of arguments names the program's own version.
pub fn said_as_here(text: &str) -> String {
    text.replace(
        "this server (0.105.0)",
        &format!("this server ({})", env!("CARGO_PKG_VERSION")),
    )
}

/// Where two replies first differ, for the message when they do.
pub fn difference(ours: &Value, theirs: &Value, at: &str) -> Option<String> {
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

pub fn captured(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

pub fn design_named(captured: &Value, name: &str) -> Assembled {
    let d = captured["designs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["design"] == name)
        .unwrap_or_else(|| panic!("no captured design {name:?}"));
    imported(&captured["stamp"], &d["export"])
}

/// The arguments of the captured call with this label on this design.
pub fn args_of(captured: &Value, design: &str, label: &str) -> Value {
    captured["designs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["design"] == design)
        .and_then(|d| {
            d["calls"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["label"] == label)
        })
        .unwrap_or_else(|| panic!("no captured call {label:?} on {design:?}"))["args"]
        .clone()
}
