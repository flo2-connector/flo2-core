//! What `what_next`'s reply says about the current increment: the field `current_increment`, with each call made as
//! the call path makes it (interface 10, section 11, "`what_next`: the reply field `current_increment`"; detailed
//! design 11, "A second added field on a read").
//!
//! A session's calls are made here as the call path makes them and not through it: a write's arguments are checked,
//! `working_on` is taken out, the handler runs in a batch of its own that is committed on a reply, and then the one
//! function stage 12 asks is handed what the session holds; a call of `what_next` is checked and its handler is
//! handed, with the session's other facts, the increment the session holds, read and not changed. That a session's
//! word reaches the read through the program itself is held in `crates/host/tests/the_current_increment.rs`.
//!
//! reflow2 0.105.0 has no such field, so there is no answer of reflow2's to set it beside. What is held here is
//! flo2-core's own: the worked example of the interface, read out of the document so that the two cannot come to
//! differ; that the reply with the field taken off is the reply the same design gives with no open increment, at
//! every `limit`; that the field is the first member of the reply as written; and the cases a client meets.
//! `reflow2_next.rs` holds that every reply reflow2 gave is still answered as reflow2 answered it. The reading
//! itself, the order and what it reads, is held on stand-ins in `crates/checks/tests/what_is_next_in_the_increment.rs`.

use std::path::PathBuf;
use std::time::Duration;

use graph::{Expect, Properties, Value as GraphValue, WriterFacts};
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::increment::{ARGUMENT, Held, Said, Wrote, after_a_write};
use tools::list::captured_entry;
use tools::served::{Files, Given, Handler, Session as Facts};
use tools::served_tool;
use tools::{assemble::Assembled, key_spaces, put_together};

#[path = "shared/added.rs"]
mod added;
use added::{added_fields, without_added};

/// The design's id.
const DESIGN: &str = "0123456789abcdef";

const TOOL: &str = "what_next";

/// The field flo2-core adds to the tool's reply.
const FIELD: &str = "current_increment";

fn fresh() -> Assembled {
    let store = store::Store::open(
        &store::Place::Memory,
        &key_spaces(),
        store::OpenMode::MakeNew,
    )
    .unwrap();
    put_together(
        &store::Place::Memory,
        store,
        Some((DESIGN.into(), "what is next".into())),
    )
    .unwrap()
}

/// A record put directly, with the text properties given.
fn put(open: &Assembled, record_type: &str, id: &str, pairs: &[(&str, &str)]) {
    let mut batch = open
        .design()
        .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
        .unwrap();
    let properties: Properties = pairs
        .iter()
        .map(|(k, v)| (k.to_string(), GraphValue::String(v.to_string())))
        .collect();
    batch
        .put_record(record_type, id, properties, Expect::Either)
        .unwrap();
    batch.commit().unwrap();
}

/// An epoch's status set directly, everything else about the epoch left as it is.
fn set_status(open: &Assembled, epoch: &str, status: &str) {
    let mut batch = open
        .design()
        .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
        .unwrap();
    let set: Properties = [("status".to_string(), GraphValue::String(status.to_string()))]
        .into_iter()
        .collect();
    batch.change_record("DesignEpoch", epoch, set, &[]).unwrap();
    batch.commit().unwrap();
}

/// One session on a design: what the connection holds for it, and each call made as `callpath` makes it.
struct Session<'a> {
    open: &'a Assembled,
    held: Held,
}

impl<'a> Session<'a> {
    fn on(open: &'a Assembled) -> Self {
        Session {
            open,
            held: Held::default(),
        }
    }

    fn given(&self, identity: &'a graph::Identity, args: Map<String, Value>) -> Given<'a> {
        Given {
            args,
            design: identity,
            views: self.open.views(),
            search: self.open.search(),
            budget_chars: None,
            files: Files::Served,
            today: "2026-12-16".into(),
            transport: Transport::Session,
            // What the call path hands every handler of what the session said: the id it holds, as it stands.
            session: Facts {
                working_on: self.held.said().map(str::to_string),
                ..Facts::default()
            },
        }
    }

    /// One call of a tool that writes: the reply's `increment`, null when it holds none. The session holds what
    /// stage 12's function answered. A write that is not answered with a reply fails the test.
    fn write(&mut self, tool: &str, args: &Value) -> Value {
        let mut args: Map<String, Value> = args.as_object().cloned().expect("arguments");
        let entry = captured_entry(tool).unwrap_or_else(|| panic!("no tool `{tool}`"));
        let violations = check(&entry.input_schema, &args);
        assert!(
            violations.is_empty(),
            "{}",
            refusal(tool, &violations, Transport::Session)
        );
        // Stage 2 takes the general arguments out once they are checked: no handler sees them.
        args.remove("echo");
        let said = Said::of(args.remove(ARGUMENT).as_ref());
        let identity = self.open.design().identity();
        let given = self.given(&identity, args);
        let Handler::Writes(handler) = served_tool(tool).unwrap().handler else {
            panic!("`{tool}` does not write in a batch of the call path's");
        };
        let mut batch = self
            .open
            .design()
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap();
        match handler(&given, &mut batch) {
            Answer::Reply(Reply::Data(_)) => {
                let wrote = Wrote::Changes(batch.commit().unwrap().changes);
                let view = self.open.design().view();
                let (field, held) =
                    after_a_write::<tools::AsItRuns>(&view, None, tool, &wrote, &said, &self.held);
                self.held = held;
                field.map_or(Value::Null, Value::Object)
            }
            other => panic!("`{tool}` was not answered with a reply: {other:?}"),
        }
    }

    /// One call of `what_next`: the argument check, then the handler. The reply, or the words of a refusal or a
    /// failure. The session is left as it was: the handler is handed a copy of the one id.
    fn ask(&self, args: &Value) -> Result<Value, String> {
        let args: Map<String, Value> = args.as_object().cloned().expect("arguments");
        let entry = captured_entry(TOOL).unwrap();
        let violations = check(&entry.input_schema, &args);
        if !violations.is_empty() {
            return Err(refusal(TOOL, &violations, Transport::Session));
        }
        let identity = self.open.design().identity();
        let given = self.given(&identity, args);
        let Handler::Reads(handler) = served_tool(TOOL).unwrap().handler else {
            panic!("what_next reads");
        };
        match handler(&given, &self.open.design().view()) {
            Answer::Reply(Reply::Data(map)) => Ok(Value::Object(map)),
            Answer::Refusal(w)
            | Answer::BadArguments(w)
            | Answer::BadArgumentsWithData(w, _)
            | Answer::NotAllowed(w)
            | Answer::Failure(w) => Err(w),
            other => panic!("{other:?}"),
        }
    }

    /// A call of `what_next` that is answered with a reply.
    fn next(&self, args: Value) -> Value {
        self.ask(&args)
            .unwrap_or_else(|words| panic!("{args}: {words}"))
    }

    /// The field of a call's reply; null when the reply holds none.
    fn field(&self, args: Value) -> Value {
        self.next(args)[FIELD].clone()
    }
}

// =================================================================================================================
// The document
// =================================================================================================================

/// The part of interface 10 under a heading, up to the next heading of its level.
fn under(heading: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/interfaces/10-the-tools-as-a-client-sees-them.md");
    let document =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let heading = format!("\n### {heading}\n");
    let part = &document[document
        .find(&heading)
        .unwrap_or_else(|| panic!("interface 10 has no heading {heading:?}"))
        + heading.len()..];
    part[..part.find("\n### ").unwrap_or(part.len())].to_string()
}

/// The fenced blocks of one kind in a text, each without its fence.
fn blocks<'a>(text: &'a str, kind: &str) -> Vec<&'a str> {
    let fence = format!("```{kind}\n");
    text.split(fence.as_str())
        .skip(1)
        .map(|rest| rest.split("\n```").next().unwrap())
        .collect()
}

const THE_FIELD: &str = "`what_next`: the reply field `current_increment`";
const THE_EXAMPLE: &str = "**A worked example.**";

/// One call of the worked example: the tool, its arguments, and for a call of `what_next` the `current_increment`
/// its reply holds.
struct Call {
    tool: String,
    arguments: Value,
    current_increment: Option<Value>,
}

/// The worked example: the calls of its one session; the field it gives that session once the increment it named
/// has arrived; and the field it gives for a design whose open increments hold nothing unfinished.
fn the_worked_example() -> (Vec<Call>, Value, Value) {
    let part = under(THE_FIELD);
    let part = &part[part
        .find(THE_EXAMPLE)
        .expect("interface 10 gives a worked example")..];
    let blocks = blocks(part, "json");
    assert_eq!(
        blocks.len(),
        3,
        "the worked example is a session and two more fields"
    );
    let calls: Vec<Value> = serde_json::from_str(blocks[0])
        .unwrap_or_else(|e| panic!("the worked example is not a JSON list: {e}"));
    let calls = calls
        .iter()
        .map(|call| {
            let keys: Vec<&String> = call.as_object().unwrap().keys().collect();
            let tool = call["tool"].as_str().unwrap().to_string();
            if tool == TOOL {
                assert_eq!(keys, ["arguments", FIELD, "tool"]);
            } else {
                assert_eq!(keys, ["arguments", "tool"]);
            }
            Call {
                tool,
                arguments: call["arguments"].clone(),
                current_increment: call.get(FIELD).cloned(),
            }
        })
        .collect();
    // The second and the third block are each the one member of a reply, as the document shows it.
    let member = |block: &str| -> Value {
        let reply: Value = serde_json::from_str(&format!("{{{block}}}")).unwrap_or_else(|e| {
            panic!("a field of the example is not a member of a JSON object: {e}")
        });
        reply[FIELD].clone()
    };
    (calls, member(blocks[1]), member(blocks[2]))
}

/// The names the worked example gives the four steps.
const STEPS: [(&str, &str, &str); 4] = [
    ("Capability", "cap:store-opens", "The store opens"),
    ("Capability", "cap:record-is-written", "A record is written"),
    ("Capability", "cap:record-is-read", "A record is read"),
    ("Requirement", "req:nothing-is-lost", "Nothing is lost"),
];

/// The design the worked example of `plan_epoch` found: three capabilities and a requirement, and no epoch.
fn found_by_the_plan_example() -> Assembled {
    let open = fresh();
    for (record_type, id, name) in STEPS {
        let said = if record_type == "Capability" {
            "description"
        } else {
            "statement"
        };
        put(&open, record_type, id, &[("name", name), (said, name)]);
    }
    open
}

/// The design the worked example of `plan_epoch` left: the same, with the increment the example's call plans, read
/// out of the same document.
fn left_by_the_plan_example() -> Assembled {
    let open = found_by_the_plan_example();
    let part = under("`plan_epoch`: the reply field `plan`");
    let part = &part[part.find(THE_EXAMPLE).unwrap()..];
    let planned: Value = serde_json::from_str(blocks(part, "json")[0]).unwrap();
    Session::on(&open).write("plan_epoch", &planned);
    open
}

const FIRST: &str = "epoch:first-write";
const SECOND: &str = "epoch:second";

#[test]
fn the_worked_example_of_the_interface_is_answered_field_for_field() {
    let (calls, no_longer, none) = the_worked_example();
    assert_eq!(
        calls.iter().map(|c| c.tool.as_str()).collect::<Vec<_>>(),
        [
            TOOL,
            TOOL,
            "link_artifact",
            "add_verification",
            TOOL,
            "add_requirement",
            "plan_epoch",
            TOOL
        ],
        "the worked example is one session of eight calls"
    );
    // Before any increment was planned the reply holds no such field.
    let before = found_by_the_plan_example();
    let answered = Session::on(&before).next(json!({}));
    assert!(answered.get(FIELD).is_none(), "{answered}");

    let open = left_by_the_plan_example();
    let mut session = Session::on(&open);
    let mut last_write = Value::Null;
    for (at, call) in calls.iter().enumerate() {
        match &call.current_increment {
            Some(field) => assert_eq!(
                &session.field(call.arguments.clone()),
                field,
                "call {}, {}: flo2-core (left) and interface 10, section 11 (right)",
                at + 1,
                call.arguments
            ),
            None => last_write = session.write(&call.tool, &call.arguments),
        }
    }
    // The seventh call said which increment the session is working on, and its own reply names that increment:
    // the read that follows is answered inside the same one.
    assert_eq!(last_write["epoch_id"], json!(SECOND));
    assert_eq!(last_write["by"], json!("session"));
    let eighth = session.field(json!({}));
    assert_eq!(
        (&eighth["epoch_id"], &eighth["name"], &eighth["by"]),
        (
            &last_write["epoch_id"],
            &last_write["name"],
            &last_write["by"]
        )
    );
    // What the example says of a second session on the same design, which has said nothing.
    let other = Session::on(&open).field(json!({}));
    assert_eq!(other["epoch_id"], json!(FIRST));
    assert_eq!(other["by"], json!("worked_out"));
    assert_eq!(
        other["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["item_id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "cap:record-is-written",
            "cap:record-is-read",
            "req:nothing-is-lost"
        ]
    );

    // What it says once another session has marked the increment the first one named as arrived: the first is
    // answered with the one worked out, and is told that what it said no longer holds, on every read.
    Session::on(&open).write("add_epoch", &json!({"id": SECOND, "status": "arrived"}));
    for _ in 0..2 {
        assert_eq!(
            session.field(json!({})),
            no_longer,
            "flo2-core (left) and interface 10, section 11 (right)"
        );
    }

    // And of a design whose two open increments hold only delivered steps.
    let done = fresh();
    let mut session = Session::on(&done);
    for (n, (capability, epoch)) in [
        ("cap:a-bell-rings", "epoch:one"),
        ("cap:a-lamp-dims", "epoch:two"),
    ]
    .into_iter()
    .enumerate()
    {
        session.write(
            "add_capability",
            &json!({"id": capability, "name": capability, "description": capability}),
        );
        session.write(
            "link_artifact",
            &json!({"artifact_id": format!("art:{n}"), "target_id": capability, "name": "A file",
                    "location": format!("src/{n}.rs")}),
        );
        session.write(
            "add_verification",
            &json!({"id": format!("ver:{n}"), "name": "A check", "status": "passing",
                    "verifies": [{"target_id": capability, "target_type": "Capability"}]}),
        );
        session.write(
            "plan_epoch",
            &json!({"id": epoch, "name": epoch, "epoch_type": "milestone", "sequence": 10 * (n + 1),
                    "steps": [{"item_id": capability}]}),
        );
    }
    assert_eq!(Session::on(&done).field(json!({})), none);
}

// =================================================================================================================
// The reply less the field
// =================================================================================================================

/// The design the worked example leaves, with decisions for the bands to hold: two open ones, one of them governing
/// a scheduled step, and an accepted one that governs two steps.
fn of_the_example() -> Assembled {
    let open = left_by_the_plan_example();
    let mut session = Session::on(&open);
    for call in the_worked_example().0 {
        if call.current_increment.is_none() {
            session.write(&call.tool, &call.arguments);
        }
    }
    put(&open, "Contributor", "who:tester", &[("name", "Tester")]);
    for (id, name, status) in [
        (
            "dec:where-records-are-kept",
            "Where records are kept",
            "proposed",
        ),
        (
            "dec:how-a-read-is-answered",
            "How a read is answered",
            "proposed",
        ),
        (
            "dec:one-commit-for-a-write",
            "One commit for a write",
            "accepted",
        ),
    ] {
        let mut decision = json!({"id": id, "name": name, "status": status, "decision": name, "rationale": name,
                                  "no_relation_note": "It stands beside the others."});
        // A decision past `proposed` carries the name of the person whose word it is.
        if status == "accepted" {
            decision["approver"] = json!("who:tester");
        }
        session.write("add_decision", &decision);
    }
    for (record, decision) in [
        ("cap:record-is-written", "dec:where-records-are-kept"),
        ("cap:record-is-written", "dec:one-commit-for-a-write"),
        ("cap:record-is-read", "dec:one-commit-for-a-write"),
    ] {
        session.write(
            "create_edge",
            &json!({"edge_type": "GOVERNED_BY", "from_id": record, "to_id": decision}),
        );
    }
    open
}

const LIMITS: [Option<u64>; 5] = [None, Some(0), Some(1), Some(2), Some(10)];

fn with_limit(limit: Option<u64>) -> Value {
    limit.map_or(json!({}), |n| json!({"limit": n}))
}

#[test]
fn the_reply_less_the_field_is_the_reply_of_the_same_design_with_no_open_increment() {
    let open = of_the_example();
    // The same design, with both increments read as arrived: nothing else about it differs.
    let arrived = of_the_example();
    set_status(&arrived, FIRST, "arrived");
    set_status(&arrived, SECOND, "arrived");
    assert!(
        added_fields()
            .iter()
            .any(|(tool, field, _)| tool == TOOL && field == FIELD),
        "the field is a row of added.json"
    );
    for limit in LIMITS {
        let args = with_limit(limit);
        let with = Session::on(&open).next(args.clone());
        let without = Session::on(&arrived).next(args.clone());
        assert!(with[FIELD].is_object(), "{args}: {with}");
        assert!(
            without.get(FIELD).is_none(),
            "{args}: no open increment, and the reply holds the field"
        );
        // The bands are not empty, so the comparison is of something: an open decision is ranked or sampled, and
        // an accepted one shapes.
        assert_eq!(without["open_total"], json!(2), "{args}");
        assert_eq!(
            without_added(TOOL, with.clone()),
            without,
            "{args}: the reply less the field (left) and the reply with no open increment (right)"
        );
        // The field is the one member more, and the first member of the reply as the program writes it.
        let (with_keys, without_keys): (Vec<&String>, Vec<&String>) = (
            with.as_object().unwrap().keys().collect(),
            without.as_object().unwrap().keys().collect(),
        );
        assert_eq!(with_keys[0], FIELD);
        assert_eq!(&with_keys[1..], &without_keys[..]);
        let written = serde_json::to_string(&with).unwrap();
        assert!(
            written.starts_with(&format!("{{\"{FIELD}\":")),
            "{args}: the reply as written begins {}",
            &written[..written.len().min(60)]
        );
    }
}

#[test]
fn the_list_follows_limit_and_the_counts_are_whole() {
    let open = left_by_the_plan_example();
    let session = Session::on(&open);
    for (limit, shown) in [
        (None, 4),
        (Some(0), 0),
        (Some(1), 1),
        (Some(2), 2),
        (Some(4), 4),
        (Some(10), 4),
    ] {
        let field = session.field(with_limit(limit));
        let count = |member: &str| field[member].as_u64().unwrap();
        assert_eq!(field["items"].as_array().unwrap().len(), shown, "{limit:?}");
        assert_eq!(count("shown"), shown as u64, "{limit:?}");
        assert_eq!(count("scheduled"), 4, "{limit:?}");
        assert_eq!(
            count("scheduled"),
            count("delivered") + count("withdrawn") + count("shown") + count("not_shown"),
            "{limit:?}: {field}"
        );
        // The same order, cut: each shorter list is the head of the whole one.
        let whole = session.field(json!({"limit": 10}));
        assert_eq!(
            field["items"].as_array().unwrap()[..],
            whole["items"].as_array().unwrap()[..shown]
        );
    }
}

// =================================================================================================================
// What holds no field, and the session's word
// =================================================================================================================

#[test]
fn a_refusal_and_a_design_with_no_open_increment_hold_no_field() {
    let open = left_by_the_plan_example();
    let session = Session::on(&open);
    // A `limit` that is not a whole number is refused by the argument check, in words that name no increment.
    for bad in [
        json!({"limit": "four"}),
        json!({"limit": -1}),
        json!({"limit": 1.5}),
    ] {
        let words = session.ask(&bad).expect_err("refused");
        assert!(!words.contains(FIELD), "{bad}: {words}");
    }
    // An argument the tool does not take is refused too: the tool takes no `working_on`.
    let words = session
        .ask(&json!({"working_on": FIRST}))
        .expect_err("what_next takes no working_on");
    assert!(words.contains("working_on"), "{words}");
    // The increment closed, arrived, or taken away: no open increment is left, and no reply holds the field.
    for status in ["arrived", "dropped", "deferred", "superseded"] {
        let closed = left_by_the_plan_example();
        set_status(&closed, FIRST, status);
        for limit in LIMITS {
            let reply = Session::on(&closed).next(with_limit(limit));
            assert!(reply.get(FIELD).is_none(), "{status}, {limit:?}: {reply}");
        }
    }
}

#[test]
fn a_session_that_named_an_increment_is_answered_inside_it_and_the_read_changes_nothing() {
    let open = left_by_the_plan_example();
    let mut session = Session::on(&open);
    session.write(
        "plan_epoch",
        &json!({"id": SECOND, "name": "Search", "epoch_type": "milestone", "sequence": 40}),
    );
    // Nothing said yet: the first in the line with unfinished work, which the second, holding no steps, is not.
    assert_eq!(session.field(json!({}))["epoch_id"], json!(FIRST));
    // Said on a write: the write's reply and the read name the same increment, by the session's word. The
    // increment holds nothing, and is current all the same.
    let wrote = session.write(
        "add_requirement",
        &json!({"id": "req:a-word-is-found", "name": "A word is found",
                "statement": "A word typed into the box finds every record that holds it.",
                "working_on": SECOND}),
    );
    assert_eq!(
        (&wrote["epoch_id"], &wrote["by"]),
        (&json!(SECOND), &json!("session"))
    );
    let held = session.held.clone();
    assert_eq!(
        session.field(json!({})),
        json!({"epoch_id": SECOND, "name": "Search", "by": "session",
               "scheduled": 0, "delivered": 0, "withdrawn": 0, "shown": 0, "not_shown": 0, "items": []})
    );
    assert_eq!(
        session.held, held,
        "a read is handed a copy, and holds nothing back"
    );

    // The increment is closed by someone else. The read works the current one out and says that the word no
    // longer holds, in `no_longer`, however often it is asked: a read lets go of nothing. The session's next write
    // says it in the same sentence, once, and lets it go; after that no read says it.
    set_status(&open, SECOND, "dropped");
    let said = format!(
        "'{SECOND}', which this session said it was working on, reads `dropped` now, so the current increment is \
         worked out again."
    );
    for _ in 0..3 {
        let field = session.field(json!({}));
        assert_eq!(
            (&field["epoch_id"], &field["by"]),
            (&json!(FIRST), &json!("worked_out"))
        );
        assert_eq!(field["no_longer"], json!(said));
        let members: Vec<&String> = field.as_object().unwrap().keys().collect();
        assert_eq!(
            members,
            [
                "by",
                "delivered",
                "epoch_id",
                "items",
                "name",
                "no_longer",
                "not_shown",
                "scheduled",
                "shown",
                "withdrawn"
            ]
        );
    }
    assert_eq!(session.held, held);
    let wrote = session.write(
        "add_requirement",
        &json!({"id": "req:a-page-is-turned", "name": "A page is turned",
                "statement": "The next ten results are shown when the page is turned."}),
    );
    assert_eq!(
        wrote["no_longer"],
        json!(said),
        "a write and a read say it alike"
    );
    assert!(
        session.field(json!({})).get("no_longer").is_none(),
        "said and let go by the write"
    );
    let wrote = session.write(
        "add_requirement",
        &json!({"id": "req:a-list-is-sorted", "name": "A list is sorted",
                "statement": "Results are listed with the newest record first."}),
    );
    assert!(wrote.get("no_longer").is_none(), "{wrote}");
}

#[test]
fn on_a_design_with_no_open_increment_only_a_word_that_no_longer_holds_is_said() {
    let open = left_by_the_plan_example();
    let mut session = Session::on(&open);
    let wrote = session.write(
        "add_requirement",
        &json!({"id": "req:a-word-is-found", "name": "A word is found",
                "statement": "A word typed into the box finds every record that holds it.",
                "working_on": FIRST}),
    );
    assert_eq!(wrote["by"], json!("session"));
    // The one open increment arrives: the design holds no open increment now.
    set_status(&open, FIRST, "arrived");
    let said = format!(
        "'{FIRST}', which this session said it was working on, reads `arrived` now, so the current increment is \
         worked out again."
    );
    let none = "No increment is current, because this design holds no open increment: plan one with plan_epoch.";
    // A session that said nothing is answered as reflow2 answers: no field, at any `limit`.
    for limit in LIMITS {
        let plain = Session::on(&open).next(with_limit(limit));
        assert!(plain.get(FIELD).is_none(), "{limit:?}: {plain}");
        // The session that named the increment is told, in the two sentences a write says there and nothing
        // else, on every read; and its reply with the field taken off is the other's, to the letter.
        for _ in 0..2 {
            let told = session.next(with_limit(limit));
            assert_eq!(
                told[FIELD],
                json!({"no_longer": said, "none_because": none})
            );
            let without = without_added(TOOL, told);
            assert_eq!(without.to_string(), plain.to_string(), "{limit:?}");
        }
    }
    // The session's next write says the same two sentences, once, and lets the word go: the read after it holds
    // no field, as for a session that said nothing.
    let wrote = session.write(
        "add_requirement",
        &json!({"id": "req:a-page-is-turned", "name": "A page is turned",
                "statement": "The next ten results are shown when the page is turned."}),
    );
    assert_eq!(
        (&wrote["no_longer"], &wrote["none_because"]),
        (&json!(said), &json!(none))
    );
    assert!(session.next(json!({})).get(FIELD).is_none());
}

#[test]
fn a_circle_of_needs_and_a_long_name_are_said_as_the_interface_says_them() {
    let open = left_by_the_plan_example();
    let mut session = Session::on(&open);
    // The store is made to need the reading, which needs the writing, which needs the store.
    session.write(
        "create_edge",
        &json!({"edge_type": "DEPENDS_ON", "from_id": "cap:store-opens", "to_id": "cap:record-is-read"}),
    );
    let field = session.field(json!({}));
    assert_eq!(
        field["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["item_id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "cap:record-is-read",
            "cap:record-is-written",
            "cap:store-opens",
            "req:nothing-is-lost"
        ],
        "no item is free, so every one is listed by id"
    );
    let part = under(THE_FIELD);
    let sentence = blocks(&part, "text")[0].replace("{epoch}", FIRST).replace(
        "'{a}' needs '{b}', '{b}' needs '{a}'",
        "'cap:record-is-read' needs 'cap:record-is-written', 'cap:record-is-written' needs \
             'cap:store-opens', 'cap:store-opens' needs 'cap:record-is-read'",
    );
    assert!(!sentence.contains('{'), "{sentence}");
    assert_eq!(field["needs_in_a_circle"], json!(sentence));
    // Shown or not, the circle is said and every item is counted.
    let none_shown = session.field(json!({"limit": 0}));
    assert_eq!(none_shown["needs_in_a_circle"], json!(sentence));
    assert_eq!(none_shown["not_shown"], json!(4));

    // A long name, of the increment and of a step, is cut and marked.
    let long = "The store keeps every record it was handed, in the order it was handed them, and loses none of them";
    session.write(
        "add_requirement",
        &json!({"id": "req:a-long-one", "name": long, "statement": long}),
    );
    session.write(
        "plan_epoch",
        &json!({"id": "epoch:long", "name": long, "epoch_type": "milestone", "sequence": 50,
                "steps": [{"item_id": "req:a-long-one"}], "working_on": "epoch:long"}),
    );
    let field = session.field(json!({}));
    assert_eq!(field["name_cut"], json!(true));
    assert!(field["name"].as_str().unwrap().ends_with('…'));
    assert_eq!(field["items"][0]["name_cut"], json!(true));
    assert_eq!(field["items"][0]["name"], field["name"]);

    // A record whose name is blank, which the schema does not refuse (one that holds no name at all is refused
    // on an ordinary write, and only an import keeps it: `checks`' own test holds that case on a stand-in). It is
    // listed by its id and its type, with no `name` at all and never an empty one.
    put(
        &open,
        "Decision",
        "dec:blank",
        &[("name", "  "), ("decision", "Kept with a blank name.")],
    );
    session.write(
        "plan_epoch",
        &json!({"id": "epoch:bare", "name": "Bare", "epoch_type": "milestone", "sequence": 60,
                "steps": [{"item_id": "dec:blank"}], "working_on": "epoch:bare"}),
    );
    assert_eq!(
        session.field(json!({}))["items"],
        json!([{"item_id": "dec:blank", "item_type": "Decision"}])
    );
}

/// An increment that an accepted decision has withdrawn is not open, whatever its status reads: no reply holds the
/// field, and a session that named it is told that it was withdrawn, by a read and by a write in the same words.
#[test]
fn an_increment_that_was_withdrawn_is_not_worked_on() {
    let open = left_by_the_plan_example();
    let mut session = Session::on(&open);
    let write = |session: &mut Session<'_>, id: &str, working_on: Option<&str>| {
        let mut args =
            json!({"id": id, "name": id, "statement": format!("What {id} asks for is done.")});
        if let Some(epoch) = working_on {
            args["working_on"] = epoch.into();
        }
        session.write("add_requirement", &args)
    };
    assert_eq!(
        write(&mut session, "req:sorted", Some(FIRST))["by"],
        json!("session")
    );
    put(
        &open,
        "Decision",
        "dec:not-this",
        &[
            ("name", "Not this"),
            ("decision", "The increment is not made."),
            ("status", "accepted"),
        ],
    );
    session.write(
        "create_edge",
        &json!({"edge_type": "OBSOLETES", "from_id": "dec:not-this", "to_id": FIRST}),
    );
    let mut other = Session::on(&open);
    assert!(other.next(json!({})).get(FIELD).is_none());
    // The write that withdrew it was the session's own, so its reply has said it, and the word was let go.
    assert!(session.next(json!({})).get(FIELD).is_none());
    let wrote = write(&mut other, "req:paged", Some(FIRST));
    let said = wrote["working_on"].to_string() + &wrote.to_string();
    assert!(
        said.contains(&format!(
            "`working_on` was not taken, and the rest of the call was carried out as sent: '{FIRST}' was withdrawn by \
             an accepted decision, and only an open increment is worked on."
        )),
        "{wrote}"
    );
}
