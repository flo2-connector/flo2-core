//! `reconcile_artifacts`, beside reflow2 0.105.0's, on the same designs (build 5 step 10), and the joined checks of
//! interface 17, section 11 that are about the registered files.
//!
//! `captured/reconcile_artifacts.json` holds five designs reflow2 made in memory on 2026-12-15, each exported before
//! any call, and its reply or refusal to every call made on it, in order:
//!
//! - a design with no registered file: nothing sent, an empty list, an argument and three shapes of an observation
//!   the tool does not take; a file nobody registered, looked at, absent, in a complete sweep, and recorded twice,
//!   with the drift events read back after each and the links of the one written;
//! - one body of 28 registered files, with a file for every way an observation is judged (the same checksum whole,
//!   shortened, bare and of another algorithm; a change on a file that says nothing, that says it is stable, that
//!   says it is living and that it only grows; a file gone, gone and withdrawn by an accepted decision, gone with a
//!   decision only proposed, gone though it says it is living; a checksum missing on one side, on the other and on
//!   both; a file seen to implement more than recorded, less, both, the same, nothing; a change and more at once; a
//!   file nobody registered), looked at: as it is, as a complete sweep, with a time, twice in one list, and cut to
//!   1,500 and to 400 characters; then read back to show nothing was written;
//! - the same body recorded: with no time, again with a time as a complete sweep, a changed file changed again with
//!   one file named twice, and cut to size, the drift events, a file's mark and a file's links read back between;
//!   then the changed file's checksum accepted, which resolves its drift events, and the same change seen again;
//! - the same body recorded by reflow2 before the export, so its drift events and marks come in with the import,
//!   and recorded again here;
//! - two files whose stored checksum is empty text.
//!
//! Here each export is imported and each call made in the same order, a writing call in a batch of its own that is
//! committed only on a reply. Every reply and every refusal must be reflow2's, field for field. The one difference
//! from reflow2 (interface 17, section 9: nothing is measured, so no observation is refused in reflow2's words for
//! a server that holds no folder) does not show on these designs, because reflow2 held them in memory and held no
//! folder either.

use std::time::Duration;

use exchange::{ExportDocument, ImportOptions};
use graph::{ReadCounter, Reader as _, WriterFacts};
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::assemble::{Assembled, key_spaces, put_together};
use tools::list::{Access, captured_entry};
use tools::served::{Files, Given, Handler, Session, find};

const CAPTURED: &str = include_str!("captured/reconcile_artifacts.json");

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
struct Called {
    answer: Result<Value, String>,
    /// Whether its batch committed anything.
    committed: bool,
    /// How many reads its handler made of the design.
    reads: u64,
}

/// One call, as the call path makes it: the argument check, then the handler, a write in a batch of its own that
/// is committed only on a reply.
fn call(open: &Assembled, tool: &str, args: &Value) -> Called {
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
fn masked(mut reply: Value) -> Value {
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
fn said_as_here(text: &str) -> String {
    text.replace(
        "this server (0.105.0)",
        &format!("this server ({})", env!("CARGO_PKG_VERSION")),
    )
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

fn captured() -> Value {
    serde_json::from_str(CAPTURED).unwrap()
}

fn design_named(captured: &Value, name: &str) -> Assembled {
    let d = captured["designs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["design"] == name)
        .unwrap_or_else(|| panic!("no captured design {name:?}"));
    imported(&captured["stamp"], &d["export"])
}

/// The arguments of the captured call with this label on this design.
fn args_of(captured: &Value, design: &str, label: &str) -> Value {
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

#[test]
fn reconcile_artifacts_answers_and_writes_as_reflow2_does() {
    let captured = captured();
    let (mut compared, mut refusals, mut read_back) = (0, 0, 0);
    for d in captured["designs"].as_array().unwrap() {
        let name = d["design"].as_str().unwrap();
        let open = imported(&captured["stamp"], &d["export"]);
        for (i, c) in d["calls"].as_array().unwrap().iter().enumerate() {
            let label = c["label"].as_str().unwrap();
            let tool = c["tool"].as_str().unwrap();
            let at = format!("{name}, call {i} ({label})");
            let ours = call(&open, tool, &c["args"]).answer;
            if let Some(Value::String(words)) = c.get("refused") {
                assert_eq!(ours, Err(said_as_here(words)), "{at}");
                refusals += 1;
                continue;
            }
            let ours = masked(ours.unwrap_or_else(|w| panic!("{at} refused: {w}")));
            let mut theirs = masked(c["reply"].clone());
            // reflow2's hints on what to call next come later here, with `callpath`'s.
            if let Some(o) = theirs.as_object_mut() {
                o.remove("cues");
            }
            assert!(ours == theirs, "{at}: {:?}", difference(&ours, &theirs, ""));
            if tool == "reconcile_artifacts" {
                compared += 1;
            } else {
                read_back += 1;
            }
        }
    }
    assert_eq!((compared, refusals, read_back), (18, 7, 19));
}

#[test]
fn looking_commits_nothing_and_a_recording_pass_made_twice_writes_nothing_the_second_time() {
    let captured = captured();
    let design = "every way a file is judged, recorded";
    let open = design_named(&captured, design);

    let looked = call(
        &open,
        "reconcile_artifacts",
        &args_of(
            &captured,
            "every way a file is judged, looked at",
            "looked at, as a complete sweep",
        ),
    );
    assert!(looked.answer.is_ok());
    assert!(!looked.committed, "looking is not writing");

    let recording = args_of(
        &captured,
        design,
        "recorded again with a time, as a complete sweep",
    );
    let first = call(&open, "reconcile_artifacts", &recording);
    assert!(first.committed, "13 drift events and 10 marks are written");
    let second = call(&open, "reconcile_artifacts", &recording);
    assert_eq!(first.answer, second.answer, "the same reply");
    assert!(
        !second.committed,
        "the second pass finds every event there and every file marked with that time: its commit is empty"
    );
}

#[test]
fn what_reflow2_recorded_before_an_export_is_not_written_again() {
    let captured = captured();
    let open = design_named(&captured, "recorded by reflow2 before the export");
    // reflow2 recorded these observations at this time before the export: the events and the marks came in with
    // the import, under the ids made here for the same divergences.
    let mut as_reflow2_recorded = args_of(
        &captured,
        "recorded by reflow2 before the export",
        "recorded again",
    );
    as_reflow2_recorded["detected_at"] = json!("2026-12-14T09:00:00Z");
    let again = call(&open, "reconcile_artifacts", &as_reflow2_recorded);
    let reply = again.answer.unwrap();
    assert_eq!(reply["recorded_events"].as_array().unwrap().len(), 13);
    assert_eq!(reply["confirmed"].as_array().unwrap().len(), 10);
    assert!(!again.committed, "nothing reflow2 wrote is written again");
}

#[test]
fn no_observation_is_refused_in_reflow2s_words_before_any_read_of_the_design() {
    let captured = captured();
    let open = design_named(&captured, "every way a file is judged, looked at");
    for args in [
        json!({}),
        json!({"observed": []}),
        json!({"observed": [], "record_events": true, "exhaustive": true}),
    ] {
        let called = call(&open, "reconcile_artifacts", &args);
        assert_eq!(
            called.answer,
            Err(
                "nothing to reconcile: this server does not hold the project tree (an in-memory or \
                 registry-served design, or a shared server on another machine), so nothing can be measured here \
                 — pass the checksum to assert it, or reconcile with `observed`"
                    .to_string()
            )
        );
        assert_eq!(called.reads, 0, "the design is not read");
        assert!(!called.committed);
    }
    // One observation of a file nobody registered reads the design once: the record under its id.
    let one = call(
        &open,
        "reconcile_artifacts",
        &json!({"observed": [{"artifact_id": "art:nobody", "present": true}]}),
    );
    assert!(one.answer.is_ok());
    assert!(one.reads > 0);
}

/// A drift event recorded here is raised by the check for a divergence nobody has answered, and is no longer raised
/// once it is resolved.
#[test]
fn a_drift_event_recorded_here_is_raised_until_it_is_resolved() {
    let captured = captured();
    let open = design_named(&captured, "every way a file is judged, recorded");
    let b = format!("sha256:{}", "b".repeat(64));
    let waiting = |open: &Assembled| -> Vec<String> {
        let gaps = call(open, "detect_gaps", &json!({})).answer.unwrap();
        let mut about = Vec::new();
        let mut stack = vec![&gaps];
        while let Some(v) = stack.pop() {
            match v {
                Value::Object(o) => {
                    if o.get("gap_source").and_then(Value::as_str) == Some("unresolved_drift") {
                        about.push(o["evidence"].as_str().unwrap_or_default().to_string());
                    }
                    stack.extend(o.values());
                }
                Value::Array(a) => stack.extend(a),
                _ => {}
            }
        }
        about
    };
    assert!(waiting(&open).is_empty(), "no drift event yet");

    let recorded = call(
        &open,
        "reconcile_artifacts",
        &json!({"observed": [{"artifact_id": "art:changed", "present": true, "checksum": b}],
                "record_events": true, "detected_at": "2026-12-15T09:00:00Z"}),
    );
    let event = recorded.answer.unwrap()["recorded_events"][0]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(event, "drift:f2d2896479dc5657", "the id reflow2 gave it");
    let raised = waiting(&open);
    assert_eq!(raised.len(), 1, "{raised:?}");
    assert!(raised[0].contains(&event), "{raised:?}");

    // Its link is the artifact unit's: the event depends on the file.
    let view = open.design().view();
    let from: Vec<String> = view
        .links_in("art:changed", Some("DEPENDS_ON"))
        .unwrap()
        .map(|l| l.unwrap().from)
        .collect();
    assert_eq!(from, [event]);

    // Accepting the file's checksum answers the divergence.
    let accepted = call(
        &open,
        "set_artifact_checksums",
        &json!({"accepts": [{"artifact_id": "art:changed", "checksum": b, "disposition": "design_holds",
                             "change_type": "refactor"}]}),
    );
    assert!(accepted.answer.is_ok(), "{:?}", accepted.answer);
    assert!(waiting(&open).is_empty(), "resolved, it is raised no more");

    // Seen again after its acceptance, the file matches, and nothing is opened again.
    let after = call(
        &open,
        "reconcile_artifacts",
        &json!({"observed": [{"artifact_id": "art:changed", "present": true, "checksum": b}],
                "record_events": true}),
    )
    .answer
    .unwrap();
    assert_eq!(after["unchanged"], 1);
    assert!(waiting(&open).is_empty());
}

/// `reconcile_artifacts` is a writing tool even for a look, as reflow2 marks it (detailed design 14, choice E8): on
/// a design served for reading only it is refused as every writing tool is, by the stage that refuses them.
#[test]
fn reconcile_artifacts_is_a_writing_tool() {
    let tool = find("reconcile_artifacts").unwrap();
    assert_eq!(tool.access(), Access::Writes);
    assert!(matches!(tool.handler, Handler::Writes(_)));
}

/// No handler of `on_reconcile` writes a drift event, a mark or a stamp straight through the batch: each is a
/// function of the kind's unit (interface 17, rule 2). Read from the handler's source.
#[test]
fn no_handler_of_reconcile_writes_straight_through_the_batch() {
    let source = include_str!("../src/on_reconcile.rs");
    for write in [
        "put_record",
        "change_record",
        "put_link",
        "delete_record",
        "delete_link",
        "put_imported",
    ] {
        assert!(
            !source.contains(write),
            "`on_reconcile.rs` names `{write}`: a write for a comparison is a function of `kinds`"
        );
    }
    for kinds_write in ["record_drift_event(", "mark_confirmed("] {
        assert!(
            source.contains(kinds_write),
            "{kinds_write} is asked of `kinds`"
        );
    }
}
