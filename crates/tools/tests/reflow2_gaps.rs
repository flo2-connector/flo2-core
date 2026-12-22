//! `detect_gaps`, `acknowledge_gaps` and `gap_to_prompt` beside reflow2 0.105.0's, on the same designs (detailed
//! design 7, section 3; interface 10, section 8).
//!
//! `captured/gaps_and_questions.json` holds five designs reflow2 made in memory on 2026-12-13, each exported before
//! any call, and its reply or refusal to every call made on it, in order: regions of two projects, a part tree, a
//! line of reasoning held by no project and one held by one, and an island, at four depths and three budgets, with
//! an unknown seed; a design with nothing parkable and an empty one; acknowledgements signed, unsigned, refused,
//! checked only, made again and made for an id no finding has; and questions phrased, missed, refused, put again
//! after an answer, numbered in batches, with evidence. Here each export is imported and each call made in the same
//! order, each write in a batch of its own committed only on a reply; the replies and refusals must be the same, but
//! for what is named below.

use std::collections::BTreeMap;
use std::time::Duration;

use exchange::{ExportDocument, ImportOptions};
use graph::{Reader as _, WriterFacts};
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::assemble::{Assembled, key_spaces, put_together};
use tools::list::captured_entry;
use tools::served::{Files, Given, Handler, find};

#[path = "shared/said_otherwise.rs"]
#[allow(dead_code)]
mod said_otherwise;
use said_otherwise::said_otherwise;

#[path = "shared/added.rs"]
#[allow(dead_code)]
mod added;

const CAPTURED: &str = include_str!("captured/gaps_and_questions.json");

/// reflow2's words as flo2-core gives them where reflow2 points to a tool flo2-core does not keep: `add_contributor`,
/// `check_intent_authority` and `design_regions` (interface 10, rule 7).
const KEPT_TOOLS_ONLY: [(&str, &str); 4] = [
    // `answers` is drawn through `draw_edges`, its typed tool not kept, as `answer_question`'s test has it.
    (
        "(or draw `answers` from it)",
        "(or draw `answers` from it with draw_edges)",
    ),
    (
        "(a Component, Capability or Project id — `design_regions` names the parts this design has)",
        "(a Component, Capability or Project id)",
    ),
    (
        "Create them with add_contributor, or omit",
        "Record them as a Contributor first, or omit",
    ),
    (
        "says that needs a name, so check_intent_authority will report them. Pass",
        "says that needs a name. Pass",
    ),
];

/// reflow2's words for a contributor to put a question to, as flo2-core gives them (as `ask_question`'s are).
fn record_the_contributor_first(mut s: String) -> String {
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

/// One of reflow2's strings as flo2-core says it: the findings' words said otherwise (as the findings test has
/// them), the parking sentence with its two clauses held, and no pointer to a tool flo2-core does not keep.
fn said_as_here(text: &str) -> String {
    let mut text = text.to_string();
    for (theirs, ours) in said_otherwise("findings")
        .iter()
        .chain(said_otherwise("parks_held").iter())
        .chain(KEPT_TOOLS_ONLY.iter())
    {
        text = text.replace(theirs, ours);
    }
    record_the_contributor_first(text)
}

/// Every string in `v` as flo2-core says it.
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

/// The size of a reply's rows as its budget counts it: their JSON, without the `parks` mark, which the tool adds
/// after the rows are cut to size.
fn rows_len(items: &Value) -> usize {
    let mut items = items.clone();
    for row in items.as_array_mut().unwrap() {
        row.as_object_mut().unwrap().remove("parks");
    }
    serde_json::to_string(&items).unwrap().len()
}

/// A size in a budget's note, which counts the words of each side, made `<n>`.
fn sizes_masked(note: &str) -> String {
    let mut out = String::new();
    let mut rest = note;
    while let Some(at) = rest.find(" characters against") {
        let head = &rest[..at];
        let digits = head.len() - head.trim_end_matches(|c: char| c.is_ascii_digit()).len();
        out.push_str(&head[..head.len() - digits]);
        out.push_str("<n>");
        out.push_str(" characters against");
        rest = &rest[at + " characters against".len()..];
    }
    out.push_str(rest);
    out
}

/// The words of the findings are said otherwise here, so the size of a reply's rows is not reflow2's. Each side's
/// size is checked to be the size of its own rows, and then reflow2's is read as flo2-core's.
fn sizes_read_as_ours(theirs: &mut Value, reflow2s_own: &Value, ours: &Value, at: &str) {
    let (Some(budget), Some(items)) = (ours.get("budget"), ours.get("items")) else {
        return;
    };
    assert_eq!(
        budget["chars"].as_u64().unwrap() as usize,
        rows_len(items),
        "{at}: our size"
    );
    assert_eq!(
        reflow2s_own["budget"]["chars"].as_u64().unwrap() as usize,
        rows_len(&reflow2s_own["items"]),
        "{at}: reflow2's size"
    );
    theirs["budget"]["chars"] = budget["chars"].clone();
    if let Some(note) = theirs["budget"]["note"].as_str() {
        theirs["budget"]["note"] = Value::String(sizes_masked(note));
    }
}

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
        Some(("5555555555555555".into(), "gaps".into())),
    )
    .unwrap();
    exchange::import(
        open.design(),
        &doc,
        ImportOptions::default(),
        &tools::on_exchange::settling(),
        WriterFacts::nobody("gaps"),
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
                .batch(Duration::from_secs(10), WriterFacts::nobody("gaps"))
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

/// The design's id masked wherever a record carries it.
fn masked(v: Value) -> Value {
    match v {
        Value::Object(o) => Value::Object(
            o.into_iter()
                .map(|(k, v)| {
                    if k == "graph_id" {
                        (k, json!("<design>"))
                    } else {
                        (k, masked(v))
                    }
                })
                .collect(),
        ),
        Value::Array(a) => Value::Array(a.into_iter().map(masked).collect()),
        other => other,
    }
}

/// Every string equal to a key of `ids`, made its value, and every mention of one in a longer string.
fn renamed(v: Value, ids: &BTreeMap<String, String>) -> Value {
    match v {
        Value::String(s) => {
            let mut s = s;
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

/// A prompt's id as reflow2 makes it (`agent::prompt_id`): a hash of its framing, its text and whether it expects
/// JSON.
fn prompt_id(system: &str, prompt: &str) -> String {
    format!(
        "{:016x}",
        graph::fnv1a(&format!("{system}\u{1f}{prompt}\u{1f}false"))
    )
}

#[test]
fn detect_gaps_acknowledge_gaps_and_gap_to_prompt_answer_as_reflow2_does() {
    // The export is reflow2's own and carries none of the named differences, so it is read from the file unchanged.
    let exports: Value = serde_json::from_str(CAPTURED).unwrap();
    let captured = as_flo2_core_says(exports.clone());
    let raised: Vec<&str> = tools::on_checks::names_raised()
        .iter()
        .map(|n| n.as_str())
        .collect();
    let mut compared = 0;
    for (d, e) in captured["designs"]
        .as_array()
        .unwrap()
        .iter()
        .zip(exports["designs"].as_array().unwrap())
    {
        let name = d["design"].as_str().unwrap();
        let open = imported(&exports["stamp"], &e["export"]);
        // A prompt carries the parking sentence, so its id, a hash of its text, is not reflow2's. Each id reflow2
        // gave is checked to be its hash of its own prompt, and then read as the one flo2-core gives for the same
        // finding.
        let mut prompt_ids: BTreeMap<String, String> = BTreeMap::new();
        for (i, c) in d["calls"].as_array().unwrap().iter().enumerate() {
            let label = c["label"].as_str().unwrap();
            let tool = c["tool"].as_str().unwrap();
            let args = renamed(c["args"].clone(), &prompt_ids);
            // What flo2-core adds to a tool's reply is taken off by name, from the one place it is kept: of these
            // three tools `acknowledge_gaps` holds such a field, and only for an answer in words, which no call
            // reflow2 answered here is.
            let ours = call(&open, tool, &args)
                .map(|reply| added::without_added(tool, reply))
                .map(masked);
            if let Some(Value::String(words)) = c.get("refused") {
                assert_eq!(ours, Err(words.clone()), "{name}, call {i} ({label})");
                compared += 1;
                continue;
            }
            let theirs = masked(c["reply"].clone());
            if tool == "detect_gaps" {
                for row in theirs["items"].as_array().unwrap() {
                    let source = row["gap_source"].as_str().unwrap();
                    assert!(raised.contains(&source), "{name}: {source} is raised here");
                }
            }
            let ours = ours.unwrap_or_else(|w| panic!("{name}, call {i} ({label}) refused: {w}"));
            if let (Some(theirs_prompts), Some(our_prompts)) =
                (c["reply"]["prompts"].as_array(), ours["prompts"].as_array())
            {
                let reflow2s_own = &e["calls"][i]["reply"]["prompts"];
                for ((t, o), r) in theirs_prompts
                    .iter()
                    .zip(our_prompts)
                    .zip(reflow2s_own.as_array().unwrap())
                {
                    assert_eq!(
                        r["id"].as_str().unwrap(),
                        prompt_id(r["system"].as_str().unwrap(), r["prompt"].as_str().unwrap()),
                        "{name}, call {i}: reflow2's prompt id is its hash"
                    );
                    assert_eq!(
                        o["id"].as_str().unwrap(),
                        prompt_id(o["system"].as_str().unwrap(), o["prompt"].as_str().unwrap()),
                        "{name}, call {i}: the prompt id is its hash"
                    );
                    prompt_ids.insert(
                        t["id"].as_str().unwrap().to_string(),
                        o["id"].as_str().unwrap().to_string(),
                    );
                }
            }
            let mut theirs = renamed(theirs, &prompt_ids);
            let mut ours = ours;
            sizes_read_as_ours(
                &mut theirs,
                &e["calls"][i]["reply"],
                &ours,
                &format!("{name}, call {i} ({label})"),
            );
            if let Some(note) = ours.get("budget").and_then(|b| b["note"].as_str()) {
                ours["budget"]["note"] = Value::String(sizes_masked(note));
            }
            if let (Some(t), Some(o)) = (theirs.as_object(), ours.as_object()) {
                for (k, v) in t {
                    assert_eq!(o.get(k), Some(v), "{name}, call {i} ({label}): {k}");
                }
            }
            assert_eq!(ours, theirs, "{name}, call {i} ({label})");
            compared += 1;
        }
    }
    assert_eq!(compared, 86);
}

/// Interface 13, section 2: the checks a write tool runs first ask nothing of the design that writes. Every check
/// run on a design, by every read and by each write tool's first pass, leaves its commit number where it was.
#[test]
fn the_checks_leave_the_commit_number_where_it_was() {
    let exports: Value = serde_json::from_str(CAPTURED).unwrap();
    for e in exports["designs"].as_array().unwrap() {
        let open = imported(&exports["stamp"], &e["export"]);
        let before = open.design().view().commit_number();
        let found = tools::on_checks::findings(&open.design().view(), open.views()).unwrap();
        assert_eq!(open.design().view().commit_number(), before);
        let Some(first) = found.open.first() else {
            continue;
        };
        let args = json!({ "gap": { "id": first.id } });
        call(&open, "gap_to_prompt", &args).unwrap();
        assert_eq!(
            open.design().view().commit_number(),
            before,
            "the first pass of gap_to_prompt writes nothing"
        );
        call(
            &open,
            "acknowledge_gaps",
            &json!({ "gaps": [{ "gap_id": first.id, "reason": "x" }], "check_only": true }),
        )
        .unwrap();
        assert_eq!(
            open.design().view().commit_number(),
            before,
            "a check of acknowledgements writes nothing"
        );
    }
}
