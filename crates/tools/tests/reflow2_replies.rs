//! The decision, capability and constraint tools answer as reflow2 0.105.0 answered the same calls.
//!
//! `captured/decisions_capabilities_constraints.json` holds reflow2 0.105.0's replies and refusals, captured from its
//! program on 2026-12-08 on a design made for the purpose, in the order called. Each call is made here through the
//! argument check and the handler, as `callpath` makes it, each in a batch of its own committed only on a reply, on
//! the same records. The design's id is masked on both sides. Two parts of reflow2's replies come later in
//! flo2-core and are left out: the `cues` block, and a hint held back because the same batch already gave it (both
//! come with `callpath`'s hints); a hint here is always given whole.

use std::time::Duration;

use graph::{Expect, Properties, Value as GraphValue, WriterFacts};
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::assemble::{Assembled, key_spaces, put_together};
use tools::list::captured_entry;
use tools::served::{Files, Given, Handler, find};

const CAPTURED: &str = include_str!("captured/decisions_capabilities_constraints.json");

/// Each hint reflow2 gave, with the whole hint it stands for.
const WHOLE_HINTS: [(&str, &str); 4] = [
    (
        "loop: the step for when this batch lands was named earlier in the batch and is not repeated on every write",
        kinds::capability::THREAD_DRAWN_HINT,
    ),
    (
        "loop: wire satisfies to the requirement this serves",
        kinds::capability::WIRE_SATISFIES_HINT,
    ),
    (
        "loop: a Constraint binds what it CONSTRAINS — wire it",
        kinds::constraint::LOOP_HINT,
    ),
    (
        "loop: a Constraint binds what it CONSTRAINS — wire it, then run detect_gaps",
        kinds::constraint::LOOP_HINT,
    ),
];

struct Fixture {
    open: Assembled,
}

impl Fixture {
    fn new() -> Self {
        let store = store::Store::open(
            &store::Place::Memory,
            &key_spaces(),
            store::OpenMode::MakeNew,
        )
        .unwrap();
        Fixture {
            open: put_together(
                &store::Place::Memory,
                store,
                Some(("9999999999999999".into(), "replies".into())),
            )
            .unwrap(),
        }
    }

    fn batch(&self) -> graph::Batch {
        self.open
            .design()
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap()
    }

    /// A record reflow2's setup made with a tool flo2-core does not serve yet, with the properties it stored.
    fn put(&self, record_type: &str, id: &str, pairs: &[(&str, &str)]) {
        let mut batch = self.batch();
        let properties: Properties = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), GraphValue::String(v.to_string())))
            .collect();
        batch
            .put_record(record_type, id, properties, Expect::New)
            .unwrap();
        batch.commit().unwrap();
    }

    /// `tool` with `args`, as `callpath` calls it: the argument check, then the handler in a batch of its own,
    /// committed only on a reply. A reply comes back as `Ok`, any refusal as `Err` with its words.
    fn call(&self, tool: &str, args: &Value) -> Result<Value, String> {
        let args: Map<String, Value> = args.as_object().cloned().unwrap();
        let entry = captured_entry(tool).unwrap();
        let violations = check(&entry.input_schema, &args);
        if !violations.is_empty() {
            return Err(refusal(tool, &violations, Transport::Session));
        }
        let identity = self.open.design().identity();
        let given = Given {
            args,
            design: &identity,
            views: self.open.views(),
            search: self.open.search(),
            budget_chars: None,
            files: Files::Served,
            today: "2026-12-08".into(),
        };
        let answer = match find(tool).unwrap().handler {
            Handler::Writes(handler) => {
                let mut batch = self.batch();
                let answer = handler(&given, &mut batch);
                if matches!(answer, Answer::Reply(_)) {
                    batch.commit().unwrap();
                } else {
                    batch.discard();
                }
                answer
            }
            Handler::Reads(handler) => handler(&given, &self.open.design().view()),
            Handler::Imports(_) => unreachable!("no call here imports"),
        };
        match answer {
            Answer::Reply(Reply::Data(map)) => Ok(Value::Object(map)),
            Answer::Refusal(w) | Answer::BadArguments(w) | Answer::Failure(w) => Err(w),
            other => panic!("{other:?}"),
        }
    }
}

/// The design's id masked, as in the capture.
fn masked(mut reply: Value) -> Value {
    if let Some(o) = reply.as_object_mut()
        && o.contains_key("graph_id")
    {
        o.insert("graph_id".into(), json!("<design>"));
    }
    if let Some(node) = reply.get_mut("node").and_then(Value::as_object_mut) {
        node.insert("graph_id".into(), json!("<design>"));
    }
    reply
}

/// reflow2's reply as flo2-core gives it here: no `cues`, and each hint whole.
fn as_given_here(mut reply: Value) -> Value {
    if let Some(o) = reply.as_object_mut() {
        o.remove("cues");
        if let Some(hint) = o.get("loop_hint").and_then(Value::as_str)
            && let Some((_, whole)) = WHOLE_HINTS.iter().find(|(given, _)| *given == hint)
        {
            o.insert("loop_hint".into(), json!(whole));
        }
    }
    reply
}

/// Where two values first differ, by path.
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
        _ if ours != theirs => out.push(format!("{path}: here {ours}, reflow2 {theirs}")),
        _ => {}
    }
}

#[test]
fn each_call_answers_as_reflow2_answered_it() {
    let f = Fixture::new();
    // reflow2's setup, before the calls captured.
    f.put("Contributor", "who:owner", &[("name", "The Owner")]);
    f.call(
        "add_requirement",
        &json!({"id": "req:a", "name": "No reading is lost", "statement": "Every reading taken reaches the store."}),
    )
    .unwrap();
    f.put(
        "Component",
        "comp:frame",
        &[("name", "Frame"), ("purpose", "Holds the parts.")],
    );
    // A text index kept in memory is new at its first search, and flo2-core's reply then says it was built
    // (interface 15), which reflow2's never says; so the first search is made here, before the calls compared.
    f.call("search_design", &json!({"query": "reading"}))
        .unwrap();
    let cases: Vec<Value> = serde_json::from_str(CAPTURED).unwrap();
    let mut out = Vec::new();
    for case in &cases {
        let label = case["label"].as_str().unwrap();
        // reflow2's setup for the decision's calls came before the first of them.
        if label == "dec empty name" {
            f.put(
                "Decision",
                "dec:a",
                &[
                    ("name", "One store holds every design"),
                    ("decision", "Every design is kept in one store."),
                ],
            );
            f.call(
                "add_requirement",
                &json!({"id": "req:g", "name": "Designs are kept",
                        "statement": "Where designs are kept is not yet decided."}),
            )
            .unwrap();
            f.call(
                "create_edge",
                &json!({"edge_type": "GOVERNED_BY", "from_id": "req:g", "to_id": "dec:a"}),
            )
            .unwrap();
        }
        let tool = case["tool"].as_str().unwrap();
        let got = f.call(tool, &case["args"]);
        match (got, case.get("reply"), case.get("refused")) {
            (Ok(reply), Some(theirs), _) => differences(
                label,
                &masked(reply),
                &as_given_here(theirs.clone()),
                &mut out,
            ),
            (Err(words), _, Some(theirs)) => {
                if words != theirs.as_str().unwrap() {
                    out.push(format!(
                        "{label}: refused here with {words:?}, reflow2 {theirs}"
                    ));
                }
            }
            (Ok(reply), _, Some(theirs)) => out.push(format!(
                "{label}: answered here with {reply}, reflow2 refused: {theirs}"
            )),
            (Err(words), Some(_), _) => out.push(format!(
                "{label}: refused here with {words:?}, reflow2 answered"
            )),
            _ => panic!("{label}: the capture holds neither a reply nor a refusal"),
        }
    }
    assert!(
        out.is_empty(),
        "{} differences:\n{}",
        out.len(),
        out.join("\n")
    );
}
