//! `loop_status` and `open_questions`, beside reflow2 0.105.0's, on the same designs (build 5 step 8, part 2).
//!
//! `captured/loop_status.json` holds five designs reflow2 made in memory on 2026-12-13, each exported before any
//! call, and its reply or refusal to every call made on it, in order (the seat reflow2 names and its program file's
//! date masked):
//!
//! - an empty design with nobody in it, and one with two people and an automated agent;
//! - debts of every kind the floor reads: questions put to two people in a batch and out of one, decisions put to
//!   each, a capability claiming built with no passing check, a divergence, follow-ups tagged four ways and one
//!   closed, a deferral, a defect, checks passing, failing, blocked and never run, fixes naming nothing and one
//!   labelled a patch, an open increment, a kept output whose inputs moved, and ground one person owns; then one
//!   question answered;
//! - a step of reasoning;
//! - kept outputs owed a re-run: one whose quantity moved and whose input output was re-run, one resting on it, and
//!   a decision and a requirement resting on them.
//!
//! Each design is asked for the whole loop, for each person, with no time, held to two sizes, for a contributor
//! that does not exist, then for its questions, whole and for each person.
//!
//! Here each export is imported and each call made in the same order, a write in a batch of its own committed only
//! on a reply, with the session's counts reflow2 gave. Every reply must be reflow2's, but for what flo2-core says
//! otherwise, each a named difference (interface 10, section 8): the blocks it does not carry are left out, the
//! program is named as flo2-core, the seat is the host's and none is sent here, the time spent is the call's own, a
//! pointer to a tool that is not kept or not served is reworded or left out, and the reasoning is a fixed reading
//! (choice C5). A reply held to a size is held from a reply of another size (reflow2's carries the blocks flo2-core
//! does not), so there the counts and the lists' lengths but `next` are compared.
//!
//! One field of `loop_status`'s reply is flo2-core's own, on a design with an open increment (interface 10, section
//! 11): what is accepted and scheduled for nothing. One of the five designs holds an open increment, so flo2-core's
//! eight replies on it hold the field. Each reply is passed through `without_added`, which takes off the fields
//! `shared/added.json` lists for the tool and nothing else, before it is set beside reflow2's.
//!
//! Each reply here is given the hints stage 9 of the call path gives it (`shared/replay.rs`, `with_the_hints`), and
//! its block of hints is compared with the rest. reflow2's block is made from its reply's hint fields, and two of
//! them are fields flo2-core says otherwise: `nudge`, a block it does not carry, and `next`, whose pointers to tools
//! not kept are reworded or left out. Every `loop_status` reply captured holds `nudge`, so the block compared is the
//! one reflow2's ranking makes from its reply as flo2-core gives it, and `reflow2_hints.rs` holds that ranking to
//! every block reflow2 gave. `open_questions`' block is compared as reflow2 gave it.

use std::collections::BTreeSet;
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

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use added::{added_fields, without_added};
use replay::{hints_as_given_here, with_the_hints};

const CAPTURED: &str = include_str!("captured/loop_status.json");

/// A section's own call, where reflow2 names a tool that is not kept.
const SECTION_CALLS: &[(&str, &str)] = &[
    (
        "confirmation_ledger",
        "loop_status with a larger `time_budget_ms` (no other call computes it)",
    ),
    (
        "reasoning_report",
        "loop_status with a larger `time_budget_ms` (no other call computes it)",
    ),
    (
        "detect_defects",
        "loop_status with a larger `time_budget_ms` (no other call computes it)",
    ),
];

/// The blocks of reflow2's reply that flo2-core does not carry (interface 10, section 8).
const NOT_CARRIED: &[&str] = &[
    "behind_record",
    "repaired_on_open",
    "identity_on_open",
    "search_index_rebuilt_on_open",
    "auto_export",
    "artifacts",
    "nudge",
    "nudge_advisory",
    "since_export",
    "received_waiting",
    "cross_design_links",
    "members_unlinked",
    "upstream_moved",
    "sync",
    "record_moved",
    "unexported",
    "unexported_unavailable",
    "export_standing",
    "ahead_of_export",
];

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
        Some(("5555555555555555".into(), "loop".into())),
    )
    .unwrap();
    exchange::import(
        open.design(),
        &doc,
        ImportOptions::default(),
        &tools::on_exchange::settling(),
        WriterFacts::nobody("loop"),
        Duration::from_secs(10),
    )
    .unwrap();
    open
}

/// One call, as the call path makes it, with the session's counts as reflow2 gave them.
fn call(open: &Assembled, tool: &str, args: &Value, session: Session) -> Result<Value, String> {
    let mut args: Map<String, Value> = args.as_object().cloned().unwrap();
    let entry = captured_entry(tool).unwrap();
    let violations = check(&entry.input_schema, &args);
    if !violations.is_empty() {
        return Err(refusal(tool, &violations, Transport::Session));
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
        today: "2026-12-13".into(),
        transport: Transport::Session,
        session,
    };
    let answer = match find(tool).unwrap().handler {
        Handler::Writes(handler) => {
            let mut batch = open
                .design()
                .batch(Duration::from_secs(10), WriterFacts::nobody("loop"))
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

fn said_as_here(text: &str) -> String {
    let mut s = text.to_string();
    for (theirs, ours) in said_otherwise("loop_status") {
        s = s.replace(theirs, ours);
    }
    s
}

/// reflow2's `loop_status` reply as flo2-core gives it.
fn as_flo2_core_says(mut theirs: Value, reasoning: Option<Value>) -> Value {
    let o = theirs.as_object_mut().unwrap();
    for k in NOT_CARRIED {
        o.remove(*k);
    }
    // The block of hints is made from the reply's hint fields, so it is set beside ours once they are said as
    // flo2-core says them (the comparison below).
    o.remove("cues");
    o.insert(
        "served_by".into(),
        json!({"flo2_core_version": env!("CARGO_PKG_VERSION"), "stale": false}),
    );
    o["session"]["seat"] = json!("");
    o["time_budget"]
        .as_object_mut()
        .unwrap()
        .remove("elapsed_ms");
    match reasoning {
        Some(r) if o.contains_key("reasoning") => {
            o.insert("reasoning".into(), r);
        }
        _ => {
            o.remove("reasoning");
        }
    }
    let next: Vec<Value> = o["next"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| !l.as_str().unwrap().starts_with("THE REASONING OWES"))
        .map(|l| json!(said_as_here(l.as_str().unwrap())))
        .collect();
    o.insert("next".into(), Value::Array(next));
    for nc in o["not_computed"].as_array_mut().unwrap() {
        for (theirs, ours) in SECTION_CALLS {
            if nc["call"] == *theirs {
                nc["call"] = json!(ours);
            }
        }
    }
    for line in o["next"].as_array_mut().unwrap() {
        let mut l = line.as_str().unwrap().to_string();
        for (theirs, ours) in SECTION_CALLS {
            l = l.replace(
                &format!("Call {theirs} on its own"),
                &format!("Call {ours} on its own"),
            );
        }
        *line = json!(l);
    }
    theirs
}

/// On the design holding a step of reasoning, reflow2 reads two things flo2-core does not, both choice C1: the
/// finding `unconfirmed_reasoning`, one of the three reasoning checks not carried, and the requirement the step
/// concludes as delivered because the step holds, which only the evaluator can say. Their counts, rows and words
/// are taken off reflow2's reply.
fn without_the_reasoning_gap(mut theirs: Value) -> Value {
    fn words(v: &mut Value) {
        match v {
            Value::String(s) => {
                *s = s
                    .replace("1 gap(s) never asked, ", "")
                    .replace("1 open gap(s) on ground nobody owns, ", "")
                    .replace(", 1 open gap(s) on ground nobody owns", "");
            }
            Value::Array(a) => {
                a.retain(|x| {
                    x != "1 open gap(s) have never been put to the user — run detect-and-ask"
                        && x != "1 open gap(s) on ground nobody owns"
                });
                a.iter_mut().for_each(words);
            }
            Value::Object(o) => o.values_mut().for_each(words),
            _ => {}
        }
    }
    if let Some(n) = theirs.get("unsurfaced_gaps").and_then(Value::as_u64) {
        theirs["unsurfaced_gaps"] = json!(n - 1);
    }
    if let Some(rows) = theirs
        .get_mut("awaiting_word")
        .and_then(Value::as_array_mut)
    {
        rows.retain(|r| r["evidence_ids"] != json!(["inf:1"]));
    }
    if let Some(next) = theirs.get_mut("next").and_then(Value::as_array_mut) {
        next.retain(|l| {
            !l.as_str()
                .is_some_and(|l| l.starts_with("1 built item(s) await an owner's word"))
        });
    }
    words(&mut theirs);
    theirs
}

/// Ours, with the time it spent left out.
fn without_time(mut ours: Value) -> Value {
    if let Some(t) = ours.get_mut("time_budget").and_then(Value::as_object_mut) {
        t.remove("elapsed_ms");
    }
    ours
}

/// What a reply held to a size keeps whatever its size: its counts and its lists' lengths. `next` is left out: its
/// lines are cut to the size, so one reflow2 says and flo2-core does not cannot be told there, and the whole
/// replies compare it in full.
fn shape(v: &Value) -> Value {
    let mut out = Map::new();
    for (k, x) in v.as_object().unwrap() {
        match x {
            Value::Array(_) if k == "next" => {}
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

/// The session as reflow2 counted it before the call, when its reply says.
fn session_of(theirs: &Value) -> Session {
    let s = &theirs["session"];
    Session {
        reads: s["reads"].as_u64().unwrap_or(0),
        writes: s["writes"].as_u64().unwrap_or(0),
        ..Session::default()
    }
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
        _ => (ours != theirs).then(|| format!("{at}: ours {ours}, theirs {theirs}")),
    }
}

#[test]
fn loop_status_and_open_questions_answer_as_reflow2_does() {
    let captured: Value = serde_json::from_str(CAPTURED).unwrap();
    let mut compared = 0;
    let mut held = 0;
    let mut refusals = 0;
    // How many of `loop_status`' replies carried a block of hints, made by reflow2's ranking from its reply as
    // flo2-core gives it.
    let mut blocks = 0;
    // How many of flo2-core's replies held a field flo2-core adds, by the design they were on.
    let mut with_an_added_field = Vec::new();
    for d in captured["designs"].as_array().unwrap() {
        let name = d["design"].as_str().unwrap();
        let open = imported(&captured["stamp"], &d["export"]);
        for (i, c) in d["calls"].as_array().unwrap().iter().enumerate() {
            let label = c["label"].as_str().unwrap();
            let tool = c["tool"].as_str().unwrap();
            let at = format!("{name}, call {i} ({label})");
            let session = c.get("reply").map_or_else(Session::default, session_of);
            let ours = call(&open, tool, &c["args"], session);
            if let Some(Value::String(words)) = c.get("refused") {
                assert_eq!(ours, Err(said_as_here(words)), "{at}");
                refusals += 1;
                continue;
            }
            let ours = ours.unwrap_or_else(|w| panic!("{at} refused: {w}"));
            if added_fields()
                .iter()
                .any(|(of, field, _)| of == tool && ours.get(field).is_some())
            {
                with_an_added_field.push(name.to_string());
            }
            let ours = without_added(tool, with_the_hints(tool, &c["args"], ours));
            let theirs = if name == "reasoning" {
                without_the_reasoning_gap(c["reply"].clone())
            } else {
                c["reply"].clone()
            };
            match tool {
                "loop_status" => {
                    // Each reply captured holds `nudge`, a hint field flo2-core does not carry, so reflow2's block is
                    // remade from its reply as flo2-core gives it.
                    assert!(c["reply"].get("nudge").is_some(), "{at}");
                    let theirs = as_flo2_core_says(theirs, ours.get("reasoning").cloned());
                    let theirs = with_the_hints(tool, &c["args"], theirs);
                    blocks += usize::from(theirs.get("cues").is_some());
                    let ours = without_time(ours);
                    if c["args"].get("budget_chars").is_some() {
                        let (ours, theirs) = (shape(&ours), shape(&theirs));
                        assert!(ours == theirs, "{at}: {:?}", difference(&ours, &theirs, ""));
                        held += 1;
                    } else {
                        assert!(ours == theirs, "{at}: {:?}", difference(&ours, &theirs, ""));
                        compared += 1;
                    }
                }
                "open_questions" => {
                    let mut theirs = theirs;
                    hints_as_given_here(&mut theirs);
                    assert!(ours == theirs, "{at}: {:?}", difference(&ours, &theirs, ""));
                    compared += 1;
                }
                _ => {}
            }
        }
    }
    assert_eq!((compared, held, refusals), (32, 9, 7));
    println!("replies of `loop_status` with a block of hints: {blocks}");
    assert!(blocks > 0, "blocks of hints compared");
    // The field is on each of the eight replies of `loop_status` on the one design with an open increment, at
    // every size and with no time, and on no reply on a design without one.
    assert_eq!(with_an_added_field, vec!["debts".to_string(); 8]);
}

/// On the design that holds a step of reasoning, the reasoning is a fixed reading, counted in neither `clean` nor
/// `next` (choice C5); on one that holds none it is left out, as reflow2 leaves it out.
#[test]
fn the_reasoning_is_a_fixed_reading_and_only_where_steps_are_held() {
    let captured: Value = serde_json::from_str(CAPTURED).unwrap();
    let by_name = |n: &str| {
        captured["designs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["design"] == n)
            .unwrap()
            .clone()
    };
    let d = by_name("reasoning");
    let open = imported(&captured["stamp"], &d["export"]);
    let ours = call(&open, "loop_status", &json!({}), Session::default()).unwrap();
    assert_eq!(ours["reasoning"]["steps"], 1);
    assert_eq!(
        ours["reasoning"]["note"],
        checks::reports::loop_status::REASONING_NOTE
    );
    let theirs = &d["calls"][0]["reply"];
    assert!(
        theirs["next"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l.as_str().unwrap().starts_with("THE REASONING OWES"))
    );
    assert!(
        !ours["next"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l.as_str().unwrap().contains("REASONING"))
    );
    let d = by_name("debts");
    let open = imported(&captured["stamp"], &d["export"]);
    let ours = call(&open, "loop_status", &json!({}), Session::default()).unwrap();
    assert!(ours.get("reasoning").is_none());
}

/// The program's state leads `next` when it is not known to be current, and a session that read 25 times and
/// wrote nothing is told a finding is owed; a session served for reading only is not.
#[test]
fn a_stale_program_and_a_session_that_only_read_lead_next() {
    let captured: Value = serde_json::from_str(CAPTURED).unwrap();
    let d = &captured["designs"][0];
    let open = imported(&captured["stamp"], &d["export"]);
    let first = |s: Session| {
        let v = call(&open, "loop_status", &json!({}), s).unwrap();
        (
            v["next"].as_array().unwrap().first().cloned(),
            v["served_by"].clone(),
            v["session"].clone(),
        )
    };
    let (line, served, _) = first(Session {
        program_stale: Some(true),
        ..Session::default()
    });
    assert_eq!(line, Some(json!(tools::on_checks::loop_status::STALE_NEXT)));
    assert_eq!(served["stale"], true);
    assert_eq!(
        served["stale_note"],
        tools::on_checks::loop_status::STALE_NOTE
    );
    let (line, served, _) = first(Session {
        program_stale: None,
        ..Session::default()
    });
    assert_eq!(
        line,
        Some(json!(tools::on_checks::loop_status::UNKNOWN_NEXT))
    );
    assert_eq!(served["stale"], Value::Null);
    let (line, served, session) = first(Session {
        reads: 25,
        ..Session::default()
    });
    assert!(
        line.unwrap()
            .as_str()
            .unwrap()
            .starts_with("THIS SESSION: 25 read(s)")
    );
    assert!(served.get("stale_note").is_none());
    assert_eq!(session["counted"], true);
    let (line, _, session) = first(Session {
        reads: 25,
        read_only: true,
        ..Session::default()
    });
    assert_eq!(line, None);
    assert_eq!(session["read_only"], true);
    let names: BTreeSet<String> = served.as_object().unwrap().keys().cloned().collect();
    assert_eq!(
        names,
        BTreeSet::from(["flo2_core_version".to_string(), "stale".to_string()])
    );
}
