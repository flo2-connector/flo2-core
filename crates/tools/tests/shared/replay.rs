//! Replaying calls reflow2 0.105.0 answered, for the comparisons of `reconcile`'s tools: a captured design
//! imported, one call made as the call path makes it, and two replies set side by side.

use std::time::Duration;

use exchange::{ExportDocument, ImportOptions};
use graph::{ReadCounter, WriterFacts};
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::assemble::{Assembled, key_spaces, put_together};
use tools::list::{ADDED, ADDED_ON_EVERY_WRITE, Access, captured_entry};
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
        &hub::finder::Alone::default(),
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
    let counter = ReadCounter::new();
    let written = |handler: &dyn Fn(&mut graph::Batch) -> Answer| {
        let mut batch = open
            .design()
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap();
        batch.set_counter(counter.clone());
        let answer = handler(&mut batch);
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
    let (answer, committed, changes) = match find(tool).unwrap().handler {
        Handler::Writes(handler) => written(&|batch| handler(&given, batch)),
        Handler::WritesAcross(handler) => written(&|batch| handler(&given, batch, others)),
        Handler::Reads(handler) => (handler(&given, &view()), false, 0),
        Handler::ReadsCarried(handler) => (handler(&given, &view(), None), false, 0),
        Handler::ReadsAcross(handler) => (handler(&given, &view(), others), false, 0),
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

/// reflow2's block of hints as flo2-core gives it: a hint to a skill says the size of the skill's text, and the
/// sixteen texts here are not reflow2's (interface 16; detailed design 10), so the size is the text's here. It is a
/// named difference of the text, not of the hint: the hint, its rank and its place are reflow2's.
pub fn hints_as_given_here(reply: &mut Value) {
    let Some(items) = reply
        .get_mut("cues")
        .and_then(|c| c.get_mut("items"))
        .and_then(Value::as_array_mut)
    else {
        return;
    };
    for item in items {
        let skill = item["args"]["name"].as_str().map(str::to_string);
        if let (Some(skill), Some(size)) = (skill, item.get_mut("size_chars")) {
            let here = skills::find(&skill).expect("a skill a hint names is kept");
            *size = json!(here.body.chars().count());
        }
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

/// reflow2's refusal as flo2-core says it: a refusal of arguments names the program's own version, and one that
/// lists the arguments a tool that writes takes names what flo2-core adds on every write.
pub fn said_as_here(text: &str) -> String {
    with_what_every_write_takes(&text.replace(
        "this server (0.105.0)",
        &format!("this server ({})", env!("CARGO_PKG_VERSION")),
    ))
}

/// reflow2's words with each refusal of an argument a tool does not take said as flo2-core says it. Such a refusal
/// lists every argument the tool takes, and a tool that writes takes what flo2-core adds on every write
/// (`tools::list::ADDED_ON_EVERY_WRITE`; interface 10, section 11), so its list names each of those too, at its
/// place in the order. So does the list of a tool flo2-core adds an argument of its own to (`tools::list::ADDED`):
/// it names that argument too, at its place. `words` is the refusal of a call to the tool itself, or a text that
/// holds several. A refusal of a tool that reads and takes nothing added, a list of the names inside an argument,
/// and every other sentence are left as they were.
/// An item of `draw_edges` is checked against the arguments of its link, which hold nothing added, so the refusal
/// of an item is not passed through here.
pub fn with_what_every_write_takes(words: &str) -> String {
    const LISTS: &str = " is not a parameter of this tool; it takes ";
    const REFUSED: &str = "` was refused before it ran";
    let mut said = String::with_capacity(words.len() + 64);
    let mut rest = words;
    while let Some(at) = rest.find(LISTS) {
        let (before, after) = rest.split_at(at + LISTS.len());
        said.push_str(before);
        rest = after;
        // The tool is named at the start of the refusal the list is in: the nearest one before it.
        let Some(entry) = said.rfind(REFUSED).and_then(|end| {
            let start = said[..end].rfind('`')?;
            captured_entry(&said[start + 1..end])
        }) else {
            continue;
        };
        // What flo2-core adds to this tool: the arguments of its own rows, and on a tool that writes the
        // arguments every write takes.
        let mut adds: Vec<&str> = ADDED
            .iter()
            .filter(|(tool, _, _)| *tool == entry.name)
            .map(|(_, argument, _)| *argument)
            .collect();
        if entry.access() == Access::Writes {
            adds.extend(ADDED_ON_EVERY_WRITE.iter().map(|(argument, _)| *argument));
        }
        if adds.is_empty() {
            continue;
        }
        let mut names: Vec<&str> = Vec::new();
        let mut after_names = rest;
        while let Some(name) = after_names.strip_prefix('`') {
            let Some(end) = name.find('`') else { break };
            names.push(&name[..end]);
            after_names = &name[end + 1..];
            match after_names.strip_prefix(", ") {
                Some(next) if next.starts_with('`') => after_names = next,
                _ => break,
            }
        }
        if names.is_empty() {
            continue;
        }
        for added in &adds {
            if !names.contains(added) {
                let place = names
                    .iter()
                    .position(|name| name > added)
                    .unwrap_or(names.len());
                names.insert(place, added);
            }
        }
        let listed: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
        said.push_str(&listed.join(", "));
        rest = after_names;
    }
    said.push_str(rest);
    said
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
