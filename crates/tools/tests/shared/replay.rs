//! Replaying calls reflow2 0.105.0 answered, for the comparisons of `reconcile`'s tools: a captured design
//! imported, one call made as the call path makes it, and two replies set side by side.

use std::time::Duration;

use exchange::{ExportDocument, ImportOptions};
use graph::{ReadCounter, WriterFacts};
use serde_json::{Map, Value, json};
use std::sync::LazyLock;
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::list::captured_entry;
use tools::served::{Files, Given, Handler, Session};
use tools::served_tool;
use tools::{assemble::Assembled, key_spaces, put_together};

#[path = "as_here.rs"]
#[allow(dead_code)]
mod as_here;
#[allow(unused_imports)]
pub use as_here::without_status_moves;
#[allow(unused_imports)]
pub use as_here::{
    Answer as Compared, AsHere, SoFar, a_split_that_waits, a_step_is_said_by_its_rule,
    an_idea_whose_heir_waits, each_text, put_in_place, said_first,
};

/// What flo2-core says otherwise, from the one place it is kept.
static HERE: LazyLock<AsHere> = LazyLock::new(AsHere::new);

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
        &mut tools::on_exchange::keeping_earlier::<tools::AsItRuns>(),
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
    /// How many entries its commit's list of changes holds: none when nothing of the design changed. A commit
    /// with none stored only a time `graph` keeps beside a record, outside its properties (interface 3, rule 9).
    pub changes: usize,
    /// How many reads its handler made of the design.
    pub reads: u64,
}

/// One call, as the call path makes it: the argument check, then the handler, a write in a batch of its own that
/// is committed only on a reply.
pub fn call(open: &Assembled, tool: &str, args: &Value) -> Called {
    call_in(open, tool, args, Session::default())
}

/// [`call`], with what the session says of the call.
pub fn call_in(open: &Assembled, tool: &str, args: &Value, session: Session) -> Called {
    call_across(
        open,
        tool,
        args,
        session,
        Files::Served,
        &hub::finder::Alone,
    )
}

/// [`call_in`], with whether the tool may open a file, and the finder a tool of `hub` is handed.
pub fn call_across(
    open: &Assembled,
    tool: &str,
    args: &Value,
    session: Session,
    files: Files,
    others: &dyn hub::finder::Finder<graph::View>,
) -> Called {
    let mut args: Map<String, Value> = args.as_object().cloned().unwrap();
    let entry = captured_entry(tool).unwrap();
    let violations = check(&entry.input_schema, &args);
    if !violations.is_empty() {
        return Called {
            answer: Err(refusal(tool, &violations, Transport::Session)),
            committed: false,
            changes: 0,
            reads: 0,
        };
    }
    // The call path hands a declared `budget_chars` over beside the arguments, and takes `echo` out.
    let declared = entry
        .input_schema
        .get("properties")
        .and_then(Value::as_object)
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
        files,
        today: "2026-12-15".into(),
        transport: Transport::Session,
        session,
    };
    let checks_only = given.args.get("check_only") == Some(&json!(true));
    let counter = ReadCounter::new();
    let written = |handler: &dyn Fn(&mut graph::Batch) -> Answer| {
        let mut batch = open
            .design()
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap();
        batch.set_counter(counter.clone());
        let mut answer = handler(&mut batch);
        if !checks_only {
            answer = tools::now_refuted::said::<tools::AsItRuns>(&batch, answer);
        }
        let (committed, changes) = if matches!(answer, Answer::Reply(_)) {
            let receipt = batch.commit().unwrap();
            (receipt.committed, receipt.changes.entries.len())
        } else {
            batch.discard();
            (false, 0)
        };
        (answer, committed, changes)
    };
    let view = || open.design().view().with_counter(counter.clone());
    let (answer, committed, changes) = match served_tool(tool).unwrap().handler {
        Handler::Writes(handler) => written(&|batch| handler(&given, batch)),
        Handler::WritesAcross(handler) => written(&|batch| handler(&given, batch, others)),
        Handler::Reads(handler) => (handler(&given, &view()), false, 0),
        Handler::ReadsCarried(handler) => (handler(&given, &view(), None), false, 0),
        Handler::ReadsPlaced(handler) => (handler(&given, &view(), None), false, 0),
        Handler::ReadsPictured(handler) => {
            let none = |_| Err("no picture is read here".into());
            (handler(&given, &view(), &none), false, 0)
        }
        Handler::ReadsAcross(handler) => (handler(&given, &view(), others), false, 0),
        Handler::Imports(_) => unreachable!("no call here imports"),
    };
    let answer = match answer {
        Answer::Reply(Reply::Data(map)) => Ok(Value::Object(map)),
        Answer::Reply(Reply::Prose(text)) => Ok(json!({ "text": text })),
        Answer::Refusal(w)
        | Answer::BadArguments(w)
        | Answer::BadArgumentsWithData(w, _)
        | Answer::NotAllowed(w)
        | Answer::Failure(w) => Err(w),
    };
    Called {
        answer,
        committed,
        changes,
        reads: counter.total(),
    }
}

/// A reply as stage 9 of the call path leaves it (detailed design 12, row 9): the hints the handler's reply offers,
/// read off it as the handler built it, and the block of at most three put on it in what is left of its size, the
/// call's `budget_chars` or 30,000 characters. The comparisons call each handler as the call path calls it and not
/// through it, so they put the hints on here, through the functions stage 9 asks of `tools`.
pub fn with_the_hints(tool: &str, args: &Value, reply: Value) -> Value {
    let Value::Object(mut map) = reply else {
        return reply;
    };
    let offers = tools::hints::offers(&map, tool);
    let budget = args
        .get("budget_chars")
        .and_then(Value::as_u64)
        .map_or(tools::answer::budget::DEFAULT_REPLY_BUDGET_CHARS, |n| {
            usize::try_from(n).unwrap_or(usize::MAX)
        });
    tools::hints::put_block(&mut map, &offers, budget);
    Value::Object(map)
}

/// reflow2's block of hints as flo2-core gives it: a hint to a skill says the size of the skill's text here, and one to a
/// call not kept is left out (`as_here.rs`).
pub fn hints_as_given_here(reply: &mut Value) {
    AsHere::new().hints(reply, &mut Value::Null);
}

/// reflow2's reply of `tool` as flo2-core gives it, whatever call it answers (`as_here.rs`).
pub fn as_given_here(tool: &str, reply: &Value) -> Value {
    AsHere::new().reply(tool, reply, &mut Value::Null).0
}

/// What flo2-core says of a link that does not say how much it covers taken off `ours`, and `theirs` made what such links
/// make of it (`as_here.rs`): the two are then compared as before.
pub fn a_part_is_not_the_whole(tool: &str, ours: &mut Value, theirs: &mut Value) {
    let wrong = AsHere::new().a_part_is_not_the_whole(tool, ours, theirs);
    assert!(wrong.is_empty(), "{tool}: {}", wrong.join("\n"));
}

/// The design's id masked wherever a record carries it, reflow2 having held each design under its own, and the moves of a
/// status left out, which reflow2 does not keep (`as_here.rs`).
pub fn masked(mut reply: Value) -> Value {
    as_here::without_status_moves(&mut reply);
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

/// flo2-core's reply of `tool` without the members it puts beside a record or a writer (`as_here.rs`).
pub fn without_what_is_beside(tool: &str, mut reply: Value) -> Value {
    HERE.without_what_is_beside(tool, &mut reply);
    reply
}

/// reflow2's words as flo2-core says them (`as_here.rs`).
pub fn said_as_here(text: &str) -> String {
    HERE.words(text)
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
