//! `what_next`, `unclaimed_findings` and the questions `open_questions` reads, beside reflow2 0.105.0's, on the same
//! designs (build 5 step 8, part 1).
//!
//! `captured/next_and_questions.json` holds six designs reflow2 made in memory on 2026-12-13, each exported before
//! any call, and its reply or refusal to every call made on it, in order:
//!
//! - decisions to settle: governed, scheduled, contradicting accepted decisions and settled requirements, with a
//!   supporting and a conceding contradiction, marked by an approver (one through an agent), a review record, and
//!   accepted decisions governing live and retired records, at five limits, then one settled to move the rotation;
//! - two decisions an accepted decision withdrew, one proposed and one accepted, then the same design with the two
//!   removed;
//! - an empty design;
//! - changes reaching findings by their subject, by HAS_TEMPORAL_FACT and by ABOUT_ENTITY, one finding closed by a
//!   date and one claimed, with an unknown id, a change that changed nothing, no ids and an id twice;
//! - questions put for findings in two batches, to two people and to nobody, two of an asker's own, answered with
//!   their finding still open and with it acknowledged, and withdrawn, read whole and for each person, with an
//!   unknown id, an Actor's id and a display name.
//!
//! Here each export is imported and each call made in the same order, each write in a batch of its own committed
//! only on a reply. `what_next` and `unclaimed_findings` must answer as reflow2 does, but on the design with the
//! withdrawn decisions: there flo2-core leaves them out of every band (choice C6 and the owner's choice of
//! 2026-12-13), so it must answer as reflow2 does on the same design with them removed. `open_questions`, served
//! with `loop_status` in part 2, must answer as reflow2 does, its empty answer's `loop_hint` included. Each reply
//! here is given the hints stage 9 of the call path gives it (`shared/replay.rs`, `with_the_hints`), and they are
//! compared with the rest.
//!
//! flo2-core adds one field to `what_next`'s reply, `current_increment`, on a design that holds an open increment
//! (interface 10, section 11). None of the six designs holds one (the one epoch among them has arrived), so no reply
//! here holds the field and each is compared whole, which the test holds by count; each is passed through
//! `without_added` all the same, so that the comparison stands when a design with an open increment is captured.
//! `open_questions`' rows are passed through it too: an answered row that records no agent for its answer holds the
//! member `who_acted` beside reflow2's fields, taken off by name (interface 10, section 11, build 7, step 7).

use std::collections::BTreeMap;
use std::time::Duration;

use exchange::{ExportDocument, ImportOptions};
use graph::WriterFacts;
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::assemble::{Assembled, key_spaces, put_together};
use tools::list::captured_entry;
use tools::served::{Files, Given, Handler, find};

#[path = "shared/added.rs"]
mod added;
use added::{added_fields, without_added};

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{hints_as_given_here, with_the_hints};

#[path = "shared/said_otherwise.rs"]
#[allow(dead_code)]
mod said_otherwise;
use said_otherwise::said_otherwise;

const CAPTURED: &str = include_str!("captured/next_and_questions.json");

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
        Some(("5555555555555555".into(), "next".into())),
    )
    .unwrap();
    exchange::import(
        open.design(),
        &doc,
        ImportOptions::default(),
        &tools::on_exchange::settling(),
        WriterFacts::nobody("next"),
        Duration::from_secs(10),
    )
    .unwrap();
    open
}

/// One call, as the call path makes it: the argument check, `budget_chars` handed over beside the arguments, then
/// the handler, a write in a batch of its own committed only on a reply.
fn call(open: &Assembled, tool: &str, args: &Value) -> Result<Value, String> {
    let mut args: Map<String, Value> = args.as_object().cloned().unwrap();
    let entry = captured_entry(tool).unwrap();
    let violations = check(&entry.input_schema, &args);
    if !violations.is_empty() {
        return Err(refusal(tool, &violations, Transport::Session));
    }
    let declared = entry.input_schema["properties"]
        .as_object()
        .is_some_and(|p| p.contains_key("budget_chars"));
    let budget_chars = if declared {
        args.remove("budget_chars").and_then(|v| v.as_u64())
    } else {
        None
    };
    let identity = open.design().identity();
    let given = Given {
        args,
        design: &identity,
        views: open.views(),
        search: open.search(),
        budget_chars,
        files: Files::Served,
        today: "2026-12-13".into(),
        transport: Transport::Session,
        session: Default::default(),
    };
    let answer = match find(tool).unwrap().handler {
        Handler::Writes(handler) => {
            let mut batch = open
                .design()
                .batch(Duration::from_secs(10), WriterFacts::nobody("next"))
                .unwrap();
            let answer = handler(&given, &mut batch);
            if matches!(answer, Answer::Reply(_)) {
                batch.commit().unwrap();
            } else {
                batch.discard();
            }
            answer
        }
        Handler::Reads(handler) => handler(&given, &open.design().view()),
        _ => unreachable!("no call here imports, or is a tool of `hub`"),
    };
    match answer {
        Answer::Reply(Reply::Data(map)) => Ok(Value::Object(map)),
        Answer::Refusal(w)
        | Answer::BadArguments(w)
        | Answer::BadArgumentsWithData(w, _)
        | Answer::Failure(w) => Err(w),
        other => panic!("{other:?}"),
    }
}

/// Every string equal to a key of `ids`, made its value, and every mention of one in a longer string.
fn renamed(v: Value, ids: &BTreeMap<String, String>) -> Value {
    match v {
        Value::String(mut s) => {
            for (theirs, ours) in ids {
                s = s.replace(theirs.as_str(), ours);
            }
            Value::String(s)
        }
        Value::Object(o) => {
            Value::Object(o.into_iter().map(|(k, v)| (k, renamed(v, ids))).collect())
        }
        Value::Array(a) => Value::Array(a.into_iter().map(|x| renamed(x, ids)).collect()),
        other => other,
    }
}

/// One of reflow2's strings as flo2-core says it: the findings' words said otherwise, the parking sentence with its
/// clauses held, and a contributor to record without naming `add_contributor`, which flo2-core does not keep.
fn said_as_here(text: &str) -> String {
    let mut s = text.to_string();
    for (theirs, ours) in said_otherwise("findings")
        .iter()
        .chain(said_otherwise("parks_held").iter())
    {
        s = s.replace(theirs, ours);
    }
    s = s.replace(
        "call `add_contributor` for the human",
        "record the human as a Contributor first",
    );
    let call = "CALL `add_contributor` FIRST with id '";
    while let Some(at) = s.find(call) {
        let rest = &s[at + call.len()..];
        let end = rest.find("', then call").expect("the id is closed");
        let id = rest[..end].to_string();
        s = format!(
            "{}RECORD the Contributor '{id}' FIRST, then call{}",
            &s[..at],
            &rest[end + "', then call".len()..]
        );
    }
    s
}

fn as_flo2_core_says(v: Value) -> Value {
    match v {
        Value::String(s) => Value::String(said_as_here(&s)),
        Value::Object(o) => Value::Object(
            o.into_iter()
                .map(|(k, v)| (k, as_flo2_core_says(v)))
                .collect(),
        ),
        Value::Array(a) => Value::Array(a.into_iter().map(as_flo2_core_says).collect()),
        other => other,
    }
}

#[test]
fn what_next_unclaimed_findings_and_the_open_questions_answer_as_reflow2_does() {
    let captured: Value = serde_json::from_str(CAPTURED).unwrap();
    let designs = captured["designs"].as_array().unwrap();
    let by_name: BTreeMap<&str, &Value> = designs
        .iter()
        .map(|d| (d["design"].as_str().unwrap(), d))
        .collect();
    let mut compared = 0;
    let mut next_compared = 0;
    let mut held_an_added_field = 0;
    let mut questions_compared = 0;
    for d in designs {
        let name = d["design"].as_str().unwrap();
        let open = imported(&captured["stamp"], &d["export"]);
        // On the design with withdrawn decisions, flo2-core answers as reflow2 does without them.
        let answers_of = if name == "withdrawn" {
            by_name["withdrawn, without them"]
        } else {
            d
        };
        let mut prompt_ids: BTreeMap<String, String> = BTreeMap::new();
        for (i, c) in d["calls"].as_array().unwrap().iter().enumerate() {
            let label = c["label"].as_str().unwrap();
            let tool = c["tool"].as_str().unwrap();
            let args = renamed(c["args"].clone(), &prompt_ids);
            let at = format!("{name}, call {i} ({label})");
            if tool == "open_questions" {
                let ours = call(&open, tool, &args)
                    .map(|reply| without_added(tool, with_the_hints(tool, &args, reply)));
                match c.get("refused") {
                    Some(Value::String(words)) => {
                        assert_eq!(ours, Err(said_as_here(words)), "{at}");
                    }
                    _ => {
                        let mut theirs = as_flo2_core_says(c["reply"].clone());
                        hints_as_given_here(&mut theirs);
                        assert_eq!(ours, Ok(renamed(theirs, &prompt_ids)), "{at}");
                    }
                }
                questions_compared += 1;
                continue;
            }
            let ours = call(&open, tool, &args);
            if let Some(Value::String(words)) = c.get("refused") {
                assert!(ours.is_err(), "{at}: reflow2 refused it: {words}");
                continue;
            }
            let ours = ours.unwrap_or_else(|w| panic!("{at} refused: {w}"));
            if tool == "gap_to_prompt"
                && let (Some(t), Some(o)) =
                    (c["reply"]["prompts"].as_array(), ours["prompts"].as_array())
            {
                for (t, o) in t.iter().zip(o) {
                    prompt_ids.insert(
                        t["id"].as_str().unwrap().to_string(),
                        o["id"].as_str().unwrap().to_string(),
                    );
                }
            }
            if !matches!(tool, "what_next" | "unclaimed_findings") {
                continue;
            }
            let theirs = &answers_of["calls"][i];
            assert_eq!(theirs["label"], c["label"], "{at}");
            if added_fields()
                .iter()
                .any(|(of, field, _)| of == tool && ours.get(field).is_some())
            {
                held_an_added_field += 1;
            }
            let mut their_reply = theirs["reply"].clone();
            hints_as_given_here(&mut their_reply);
            assert_eq!(
                without_added(tool, with_the_hints(tool, &args, ours)),
                their_reply,
                "{at}"
            );
            compared += 1;
            if tool == "what_next" {
                next_compared += 1;
            }
        }
    }
    assert_eq!(compared, 32);
    assert_eq!(next_compared, 26, "every reply reflow2 gave for what_next");
    assert_eq!(
        held_an_added_field, 0,
        "no captured design holds an open increment, so no reply holds a field flo2-core adds"
    );
    assert_eq!(questions_compared, 9);
}

/// On the design with withdrawn decisions, reflow2's own answer is not flo2-core's: the difference is named, and
/// this shows the comparison above reads it.
#[test]
fn reflow2_counts_withdrawn_decisions_and_flo2_core_does_not() {
    let captured: Value = serde_json::from_str(CAPTURED).unwrap();
    let d = captured["designs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["design"] == "withdrawn")
        .unwrap();
    let open = imported(&captured["stamp"], &d["export"]);
    let ours = call(&open, "what_next", &json!({})).unwrap();
    let theirs = &d["calls"][0]["reply"];
    assert_eq!(d["calls"][0]["tool"], "what_next");
    assert_ne!(&ours, theirs);
    assert_eq!(theirs["unexplored"]["decision_id"], "dec:wp");
    assert_eq!(ours["unexplored"]["decision_id"], "dec:p4");
    assert_eq!(theirs["rotation"], 3);
    assert_eq!(ours["rotation"], 2);
}
