//! `closure_report` and `arrival_delta`, beside reflow2 0.105.0's, on the same designs (build 5 step 9, parts 2 and
//! 3).
//!
//! `captured/closure_and_arrival.json` holds 35 designs reflow2 made in memory on 2026-12-14, each exported before
//! any call, and its reply or refusal to every call made on it, in order:
//!
//! - an empty design, asked for its closure, for the arrival of an id that names nothing and of no id at all, and
//!   for its closure with an argument the tool does not take;
//! - one body of records with something for every leg, some of it closing and some not (requirements delivered,
//!   designed, decomposed, bare and dropped; budgets inside their limit with a margin, over it, with no number and
//!   with no limit; couplings declared on both sides, on one and on neither; a requirement scheduled for a planned
//!   increment under a decision still proposed; numbers with a source and without), six times: with no criterion,
//!   with all five legs at 60, at 10 and at 100 for budgets alone beside a second project declaring another, and
//!   with two legs at nought;
//! - a criterion that counts legs with nothing to run on;
//! - a design where everything closes at 100;
//! - a plan that moved: a baseline recorded, one item put off to a later increment, one taken off every plan, one
//!   added after, a second record; questions answered, waiting and withdrawn; a capability whose check passes with
//!   nothing built, and one delivered by the design itself; a release; an increment that arrived with no plan and
//!   one set aside. Its arrival is asked of each moment, of a requirement, of an id that names nothing, and with the
//!   moment named as `id` and as `node_id`.
//! - 25 designs with one hole each: a criterion on one leg at 100 and one record that does not close, for every
//!   sentence a hole says (a budget inside its limit and not its margin, over it, a path in a cycle, with no chain
//!   and of a minimum, each part with none read and with one over, one that cannot be summed, one that closes only
//!   on estimates, one with no limit; a requirement inferred, satisfied by nothing, satisfied with no part or no
//!   check, designed and not built, with a part not traced; a coupling with no contract and with one on one side;
//!   an item scheduled under a decision still proposed; a limit and a contribution with no source), and two that
//!   close;
//! - a design that pins another at a server and holds a release under an id that begins with that design's id and a
//!   colon, beside a release under a plain id. Its arrival is asked of both, and its closure.
//!
//! Here each export is imported and each call made in the same order. Every reply and every refusal must be
//! reflow2's, but for what flo2-core says otherwise, each a named difference (interface 10, section 8): the findings'
//! words are said as the findings test has them, the note that points to a tool that is not kept names
//! `create_node`, and `depends_on` is named as the `draw_edges` item it is here. One refusal is not repeated: reflow2
//! reads an id that begins with a pinned design's id as a call aimed at that design, whether or not this design
//! holds a record under it, and refuses it when the pin names a server; flo2-core does not carry that routing
//! (detailed design 12) and answers on the release the design holds.

use std::time::Duration;

use exchange::{ExportDocument, ImportOptions};
use graph::WriterFacts;
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::assemble::{Assembled, key_spaces, put_together};
use tools::list::captured_entry;
use tools::served::{Files, Given, Handler, Session, find};

#[path = "shared/findings_said_otherwise.rs"]
mod findings_said_otherwise;
use findings_said_otherwise::SAID_OTHERWISE;
#[path = "shared/parks_held.rs"]
mod parks_held;
use parks_held::PARKS_HELD;

const CAPTURED: &str = include_str!("captured/closure_and_arrival.json");

/// reflow2's words in the two reports that flo2-core says otherwise (interface 10, rule 7): `arrival_delta`'s note
/// on a capability checked and not built points to `set_capability_delivery`, which is not kept, and names
/// `create_node` with the field here; `closure_report`'s reason a path budget cannot be judged names `depends_on`,
/// run here as a `draw_edges` item.
const NOT_KEPT_SAID_OTHERWISE: &[(&str, &str)] = &[
    (
        "say so with set_capability_delivery(<id>, \"model\") and delivery is computed from the check alone.",
        "say so with create_node (type `Capability`, that id, `props` `{\"delivery\": \"model\"}`) and delivery \
         is computed from the check alone.",
    ),
    (
        "Draw DEPENDS_ON among the contributors (`depends_on`) so their chain is known",
        "Draw DEPENDS_ON among the contributors (a `draw_edges` item `depends_on`) so their chain is known",
    ),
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
        Some(("5555555555555555".into(), "closure".into())),
    )
    .unwrap();
    exchange::import(
        open.design(),
        &doc,
        ImportOptions::default(),
        &tools::on_exchange::settling(),
        WriterFacts::nobody("closure"),
        Duration::from_secs(10),
    )
    .unwrap();
    open
}

/// One call, as the call path makes it.
fn call(open: &Assembled, tool: &str, args: &Value) -> Result<Value, String> {
    let args: Map<String, Value> = args.as_object().cloned().unwrap();
    let entry = captured_entry(tool).unwrap();
    let violations = check(&entry.input_schema, &args);
    if !violations.is_empty() {
        return Err(refusal(tool, &violations, Transport::Session));
    }
    let identity = open.design().identity();
    let given = Given {
        args,
        design: &identity,
        views: open.views(),
        search: open.search(),
        budget_chars: None,
        files: Files::Served,
        today: "2026-12-14".into(),
        transport: Transport::Session,
        session: Session::default(),
    };
    let Handler::Reads(handler) = find(tool).unwrap().handler else {
        panic!("{tool} reads");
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
    for (theirs, ours) in SAID_OTHERWISE
        .iter()
        .chain(PARKS_HELD.iter())
        .chain(NOT_KEPT_SAID_OTHERWISE.iter())
    {
        text = text.replace(theirs, ours);
    }
    // A refusal of arguments names the program's own version.
    text.replace(
        "this server (0.105.0)",
        &format!("this server ({})", env!("CARGO_PKG_VERSION")),
    )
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

/// How reflow2's refusal of a call it read as aimed at a pinned design begins (its `service/tracked.rs`).
const AIMED_AT_A_PIN: &str = "REFUSED, and nothing ran: `arrival_delta` was aimed at design ";

#[test]
fn closure_report_and_arrival_delta_answer_as_reflow2_does() {
    let captured: Value = serde_json::from_str(CAPTURED).unwrap();
    let mut closures = 0;
    let mut arrivals = 0;
    let mut refusals = 0;
    let mut aimed_at_a_pin = 0;
    for d in captured["designs"].as_array().unwrap() {
        let name = d["design"].as_str().unwrap();
        let open = imported(&captured["stamp"], &d["export"]);
        for (i, c) in d["calls"].as_array().unwrap().iter().enumerate() {
            let label = c["label"].as_str().unwrap();
            let tool = c["tool"].as_str().unwrap();
            let at = format!("{name}, call {i} ({label})");
            let ours = call(&open, tool, &c["args"]);
            if let Some(Value::String(words)) = c.get("refused") {
                if words.starts_with(AIMED_AT_A_PIN) {
                    let ours = ours.unwrap_or_else(|w| panic!("{at} refused: {w}"));
                    assert_eq!(ours["target_id"], c["args"]["target_id"], "{at}");
                    assert_eq!(ours["target_type"], "Release", "{at}");
                    assert_eq!(ours["baseline"], "live_edges", "{at}");
                    let items: Vec<&str> = ours["items"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|i| i["item_id"].as_str().unwrap())
                        .collect();
                    assert_eq!(items, ["req:a"], "{at}");
                    aimed_at_a_pin += 1;
                    continue;
                }
                assert_eq!(ours, Err(said_as_here(words)), "{at}");
                refusals += 1;
                continue;
            }
            let ours = ours.unwrap_or_else(|w| panic!("{at} refused: {w}"));
            let theirs = strings_as_here(c["reply"].clone());
            assert!(ours == theirs, "{at}: {:?}", difference(&ours, &theirs, ""));
            if tool == "closure_report" {
                closures += 1;
            } else {
                arrivals += 1;
            }
        }
    }
    assert_eq!(
        (closures, arrivals, refusals, aimed_at_a_pin),
        (35, 10, 5, 1)
    );
}
