//! Accepting names the increment: the argument `scheduled_for` on the four tools that accept a requirement or a
//! decision, what a write's `increment` says of a record left accepted and scheduled for nothing, and the field
//! `accepted_unscheduled` on `loop_status`'s and `graph_report`'s replies, with each call made as the call path
//! makes it (interface 10, section 11; detailed design 11, "An argument on the tools that accept, a member of
//! `increment`, and a third added field on a read").
//!
//! A session's calls are made here as the call path makes them and not through it: a call's arguments are checked,
//! the general arguments are taken out, a write's handler runs in a batch of its own that is committed on a reply
//! and let go on a refusal, and then the one function stage 12 asks is handed what the session holds.
//!
//! reflow2 0.105.0 has none of this, so there is no answer of reflow2's to set it beside. What is held here is
//! flo2-core's own: the worked example of the interface, read out of the document and answered call for call; each
//! refusal in the document's words, with nothing written; that a call which does not name an increment is never
//! refused for it and writes what it wrote before, on a design with an open increment and on one with none; that
//! the link written is the link a `schedule_for` item writes; the claim a record keeps on another increment; a
//! record accepted through `create_node` or `create_nodes`; and the two reports. The reading itself is held on
//! stand-ins in `crates/checks/tests/accepted_and_scheduled_for_nothing.rs`, and what reflow2 answered for the two
//! reports in `reflow2_loop_status.rs` and `reflow2_graph_report.rs`.

use std::path::PathBuf;
use std::time::Duration;

use graph::{Expect, Properties, Reader, Value as GraphValue, WriterFacts};
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::increment::{ARGUMENT, Held, Said, Wrote, after_a_write};
use tools::list::captured_entry;
use tools::served::{Files, Given, Handler, Session as Facts};
use tools::served_tool;
use tools::{assemble::Assembled, key_spaces, put_together};

/// The design's id.
const DESIGN: &str = "0123456789abcdef";

/// The argument flo2-core adds to the four tools that accept.
const SCHEDULED_FOR: &str = "scheduled_for";

/// The member of a write's `increment`, and the field of the two reports.
const FIELD: &str = "accepted_unscheduled";

/// The four tools that take the argument.
const ACCEPTING: [&str; 4] = [
    "add_decision",
    "add_requirement",
    "set_decision_status",
    "set_requirement_status",
];

const FIRST: &str = "epoch:first-write";
const WHO: &str = "who:planner";

/// A time for every signature, so that two designs written by the same calls hold the same bytes.
const AT: &str = "2026-12-17T00:00:00Z";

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
        Some((DESIGN.into(), "accepting names the increment".into())),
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

/// The design as its export holds it, without stamps: every record and every link.
fn exported(open: &Assembled) -> Value {
    serde_json::to_value(exchange::export(&open.design().view(), DESIGN, false).unwrap()).unwrap()
}

/// The `modality` of the SCHEDULED_FOR link from a record to a moment; none when there is no such link.
fn claim(open: &Assembled, item: &str, moment: &str) -> Option<String> {
    open.design()
        .view()
        .link("SCHEDULED_FOR", item, moment)
        .unwrap()
        .map(|link| {
            link.properties
                .get("modality")
                .and_then(GraphValue::as_str)
                .unwrap_or("(none stated)")
                .to_string()
        })
}

/// Every SCHEDULED_FOR link of the design as its export holds it: the record, the moment and the claim's modality.
fn scheduled(open: &Assembled) -> Vec<(String, String, String)> {
    exported(open)["edges"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|edge| edge["edge_type"] == "SCHEDULED_FOR")
        .map(|edge| {
            let text = |v: &Value| v.as_str().unwrap_or("(none stated)").to_string();
            (
                text(&edge["from_id"]),
                text(&edge["to_id"]),
                text(&edge["properties"]["modality"]),
            )
        })
        .collect()
}

/// The `status` a record reads; none when the design does not hold it.
fn status_of(open: &Assembled, record_type: &str, id: &str) -> Option<String> {
    open.design()
        .view()
        .record(record_type, id)
        .unwrap()
        .map(|record| {
            record
                .properties
                .get("status")
                .and_then(GraphValue::as_str)
                .unwrap_or("(none stated)")
                .to_string()
        })
}

/// What a write was answered with.
#[derive(Debug, Clone, PartialEq)]
enum Answered {
    /// A reply, committed: the reply as the handler gave it, and the `increment` stage 12 put on, null when none.
    Reply { reply: Value, increment: Value },
    /// A refusal, with nothing written: its words.
    Refused(String),
}

impl Answered {
    fn increment(&self) -> &Value {
        match self {
            Answered::Reply { increment, .. } => increment,
            Answered::Refused(words) => panic!("refused: {words}"),
        }
    }

    fn refusal(&self) -> &str {
        match self {
            Answered::Refused(words) => words,
            Answered::Reply { reply, .. } => panic!("not refused: {reply}"),
        }
    }

    /// The reply as the program writes it, or the refusal's words. The note that the text index was built again
    /// (`index_rebuilt`) is left out: it says when the index was built, by this call or by the one worker that
    /// follows every commit, whichever came first, and nothing of what the call did (interface 10, section 8).
    fn written(&self) -> String {
        match self {
            Answered::Reply { reply, .. } => {
                let mut reply = reply.clone();
                if let Some(members) = reply.as_object_mut() {
                    members.remove("index_rebuilt");
                }
                serde_json::to_string(&reply).unwrap()
            }
            Answered::Refused(words) => format!("refused: {words}"),
        }
    }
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

    fn given(
        &self,
        identity: &'a graph::Identity,
        args: Map<String, Value>,
        budget_chars: Option<u64>,
    ) -> Given<'a> {
        Given {
            args,
            design: identity,
            views: self.open.views(),
            search: self.open.search(),
            budget_chars,
            files: Files::Served,
            today: "2026-12-17".into(),
            transport: Transport::Session,
            session: Facts {
                working_on: self.held.said().map(str::to_string),
                ..Facts::default()
            },
        }
    }

    /// One call of a tool that writes. A call the argument check or the handler refuses writes nothing: its batch
    /// is let go, stage 12 does not run, and the session is left as it was. A failure fails the test.
    fn write(&mut self, tool: &str, args: &Value) -> Answered {
        let mut args: Map<String, Value> = args.as_object().cloned().expect("arguments");
        let entry = captured_entry(tool).unwrap_or_else(|| panic!("no tool `{tool}`"));
        let violations = check(&entry.input_schema, &args);
        if !violations.is_empty() {
            return Answered::Refused(refusal(tool, &violations, Transport::Session));
        }
        // Stage 2 takes the general arguments out once they are checked: no handler sees them.
        args.remove("echo");
        let budget_chars = args.remove("budget_chars").and_then(|v| v.as_u64());
        let said = Said::of(args.remove(ARGUMENT).as_ref());
        let identity = self.open.design().identity();
        let given = self.given(&identity, args, budget_chars);
        let Handler::Writes(handler) = served_tool(tool).unwrap().handler else {
            panic!("`{tool}` does not write in a batch of the call path's");
        };
        let mut batch = self
            .open
            .design()
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap();
        match handler(&given, &mut batch) {
            Answer::Reply(Reply::Data(reply)) => {
                let wrote = Wrote::Changes(batch.commit().unwrap().changes);
                let view = self.open.design().view();
                let (field, held) =
                    after_a_write::<tools::AsItRuns>(&view, None, tool, &wrote, &said, &self.held);
                self.held = held;
                Answered::Reply {
                    reply: Value::Object(reply),
                    increment: field.map_or(Value::Null, Value::Object),
                }
            }
            Answer::Refusal(words)
            | Answer::BadArguments(words)
            | Answer::BadArgumentsWithData(words, _) => {
                batch.discard();
                Answered::Refused(words)
            }
            other => panic!("`{tool}` failed: {other:?}"),
        }
    }

    /// A write that is answered with a reply: its `increment`, null when the reply holds none.
    fn wrote(&mut self, tool: &str, args: &Value) -> Value {
        self.write(tool, args).increment().clone()
    }

    /// One call of a tool that reads, answered with a reply.
    fn read(&self, tool: &str, args: &Value) -> Reply {
        let mut args: Map<String, Value> = args.as_object().cloned().expect("arguments");
        let entry = captured_entry(tool).unwrap();
        let violations = check(&entry.input_schema, &args);
        assert!(
            violations.is_empty(),
            "{}",
            refusal(tool, &violations, Transport::Session)
        );
        let budget_chars = args.remove("budget_chars").and_then(|v| v.as_u64());
        let identity = self.open.design().identity();
        let given = self.given(&identity, args, budget_chars);
        let view = self.open.design().view();
        let answer = match served_tool(tool).unwrap().handler {
            Handler::Reads(handler) => handler(&given, &view),
            Handler::ReadsPlaced(handler) => handler(&given, &view, None),
            Handler::ReadsPictured(handler) => {
                handler(&given, &view, &|_| Err("no picture is read here".into()))
            }
            _ => panic!("`{tool}` reads"),
        };
        match answer {
            Answer::Reply(reply) => reply,
            other => panic!("`{tool}` was not answered with a reply: {other:?}"),
        }
    }

    /// A report's reply as JSON.
    fn report(&self, tool: &str, args: Value) -> Value {
        match self.read(tool, &args) {
            Reply::Data(map) => Value::Object(map),
            Reply::Prose(text) => panic!("`{tool}` answered a document: {text}"),
        }
    }
}

// =================================================================================================================
// The document
// =================================================================================================================

fn interface_10() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/interfaces/10-the-tools-as-a-client-sees-them.md");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The part of interface 10 under a heading, up to the next heading of its level.
fn under(heading: &str) -> String {
    let document = interface_10();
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

const THE_EXAMPLE: &str = "Accepting names the increment: a worked example";
const THE_REFUSALS: &str = "`set_requirement_status`: the refusals `scheduled_for` can meet";
const THE_MEMBER: &str = "Every write: what `increment` says of an accepted record";
const THE_REPORT: &str = "`loop_status`: the reply field `accepted_unscheduled`";

/// The one sentence a write's member asks with, as the interface gives it.
fn the_ask() -> String {
    let part = under(THE_MEMBER);
    let given = blocks(&part, "text");
    assert_eq!(given.len(), 1, "the member's part gives one sentence");
    given[0].to_string()
}

/// The two sentences of the report's field, as the interface gives them: where every one is listed, and that the
/// call's time was used.
fn the_reports_sentences() -> (String, String) {
    let part = under(THE_REPORT);
    let given = blocks(&part, "text");
    assert_eq!(given.len(), 2, "the report's part gives two sentences");
    (given[0].to_string(), given[1].to_string())
}

/// The refusals the interface gives, in its table's order, each with its marks still in it: the status the call
/// leaves, no such record, an epoch that is not open, one that was withdrawn, and a record of another type.
fn the_refusals() -> [String; 5] {
    let part = under(THE_REFUSALS);
    let rows: Vec<String> = part
        .lines()
        .filter_map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            (cells.len() == 4 && cells[2].starts_with('"'))
                .then(|| cells[2].trim_matches('"').to_string())
        })
        .collect();
    rows.try_into()
        .unwrap_or_else(|rows: Vec<String>| panic!("the table gives five refusals: {rows:?}"))
}

/// The names the worked example of `plan_epoch` gives its four steps.
const STEPS: [(&str, &str, &str); 4] = [
    ("Capability", "cap:store-opens", "The store opens"),
    ("Capability", "cap:record-is-written", "A record is written"),
    ("Capability", "cap:record-is-read", "A record is read"),
    ("Requirement", "req:nothing-is-lost", "Nothing is lost"),
];

/// The design the worked example starts from: the one the worked example of `plan_epoch` left, read out of the
/// same document, and one contributor.
fn the_examples_design() -> Assembled {
    let open = fresh();
    for (record_type, id, name) in STEPS {
        let said = if record_type == "Capability" {
            "description"
        } else {
            "statement"
        };
        put(&open, record_type, id, &[("name", name), (said, name)]);
    }
    put(&open, "Contributor", WHO, &[("name", "Planner")]);
    let part = under("`plan_epoch`: the reply field `plan`");
    let part = &part[part.find("**A worked example.**").unwrap()..];
    let planned: Value = serde_json::from_str(blocks(part, "json")[0]).unwrap();
    Session::on(&open).wrote("plan_epoch", &planned);
    open
}

/// One call of the worked example, and what the document shows of its answer.
struct Call {
    tool: String,
    arguments: Value,
    shown: Shown,
}

enum Shown {
    /// A write's `increment`.
    Increment(Value),
    /// A refusal's words.
    Refused(String),
    /// The field of `loop_status`'s reply.
    Report(Value),
}

fn the_worked_example() -> Vec<Call> {
    let part = under(THE_EXAMPLE);
    let given = blocks(&part, "json");
    assert_eq!(given.len(), 1, "the worked example is one session");
    let calls: Vec<Value> = serde_json::from_str(given[0])
        .unwrap_or_else(|e| panic!("the worked example is not a JSON list: {e}"));
    calls
        .iter()
        .map(|call| {
            let keys: Vec<&str> = call
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect();
            let shown = match keys[..] {
                ["arguments", "increment", "tool"] => Shown::Increment(call["increment"].clone()),
                ["arguments", "refused", "tool"] => {
                    Shown::Refused(call["refused"].as_str().unwrap().to_string())
                }
                ["accepted_unscheduled", "arguments", "tool"] => Shown::Report(call[FIELD].clone()),
                _ => panic!("an entry of the example holds {keys:?}"),
            };
            Call {
                tool: call["tool"].as_str().unwrap().to_string(),
                arguments: call["arguments"].clone(),
                shown,
            }
        })
        .collect()
}

/// The worked example's calls made on a design, each answer set beside what the document shows.
fn answer_the_example(open: &Assembled) {
    let mut session = Session::on(open);
    for (at, call) in the_worked_example().iter().enumerate() {
        let at = format!("call {}, {} {}", at + 1, call.tool, call.arguments);
        match &call.shown {
            Shown::Increment(shown) => assert_eq!(
                session.write(&call.tool, &call.arguments).increment(),
                shown,
                "{at}: flo2-core (left) and interface 10, section 11 (right)"
            ),
            Shown::Refused(shown) => {
                let before = exported(open);
                assert_eq!(
                    session.write(&call.tool, &call.arguments).refusal(),
                    shown,
                    "{at}"
                );
                assert_eq!(exported(open), before, "{at}: a refusal writes nothing");
            }
            Shown::Report(shown) => assert_eq!(
                &session.report(&call.tool, call.arguments.clone())[FIELD],
                shown,
                "{at}: flo2-core (left) and interface 10, section 11 (right)"
            ),
        }
    }
}

// =================================================================================================================
// The worked example
// =================================================================================================================

#[test]
fn the_worked_example_of_the_interface_is_answered_call_for_call() {
    let calls = the_worked_example();
    assert_eq!(
        calls.iter().map(|c| c.tool.as_str()).collect::<Vec<_>>(),
        [
            "add_requirement",
            "set_requirement_status",
            "set_requirement_status",
            "add_requirement",
            "add_decision",
            "set_decision_status",
            "set_decision_status",
            "loop_status",
            "set_decision_status",
            "loop_status"
        ],
        "the worked example is one session of ten calls"
    );
    // The ask the example shows is the one sentence the interface gives, on both replies that hold it.
    let ask = the_ask();
    let asked: Vec<&Value> = calls
        .iter()
        .filter_map(|c| match &c.shown {
            Shown::Increment(field) => field.get(FIELD),
            _ => None,
        })
        .collect();
    assert_eq!(asked.len(), 2);
    for member in asked {
        assert_eq!(member["ask"], json!(ask));
    }

    let open = the_examples_design();
    answer_the_example(&open);

    // What the example says the design holds once its calls are made: both requirements and the idea accepted,
    // each scheduled for the one open increment as a plan and not as an obligation.
    for (record_type, id) in [
        ("Requirement", "req:a-report-is-dated"),
        ("Requirement", "req:an-export-is-signed"),
        ("Decision", "dec:a-second-language"),
    ] {
        assert_eq!(
            status_of(&open, record_type, id).as_deref(),
            Some("accepted"),
            "{id}"
        );
        assert_eq!(claim(&open, id, FIRST).as_deref(), Some("expected"), "{id}");
    }
}

#[test]
fn what_the_example_says_of_two_other_designs_holds() {
    let calls = the_worked_example();

    // Had the idea become the requirement, the first `loop_status` would list nothing: the requirement is accepted,
    // so the idea is answered for by it, and the requirement is scheduled.
    let open = the_examples_design();
    let mut session = Session::on(&open);
    for call in &calls[..7] {
        session.write(&call.tool, &call.arguments);
    }
    assert_eq!(session.report("loop_status", json!({}))[FIELD]["count"], 1);
    let mut batch = open
        .design()
        .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
        .unwrap();
    batch
        .put_link(
            "EVOLVES_INTO",
            "Decision",
            "dec:a-second-language",
            "Requirement",
            "req:a-report-is-dated",
            Properties::new(),
        )
        .unwrap();
    batch.commit().unwrap();
    assert_eq!(
        session.report("loop_status", json!({}))[FIELD],
        json!({"count": 0, "items": []})
    );

    // On the same design with the increment marked arrived and no other planned: the second call's reply holds no
    // `increment`, the seventh call's refusal says the design holds no open increment, and `loop_status` holds no
    // such field.
    let open = the_examples_design();
    set_status(&open, FIRST, "arrived");
    let mut session = Session::on(&open);
    for (at, call) in calls.iter().enumerate() {
        match (&call.shown, session_step(&mut session, call)) {
            (Shown::Report(_), Step::Report(reply)) => {
                assert!(reply.get(FIELD).is_none(), "call {}", at + 1)
            }
            // A call that names the increment that arrived is refused; one that names none is reflow2's.
            (_, Step::Wrote(Answered::Refused(words))) => {
                assert!(
                    call.arguments.get(SCHEDULED_FOR).is_some(),
                    "call {}: {words}",
                    at + 1
                );
                assert!(
                    words.ends_with(
                        "This design holds no open increment: plan one with plan_epoch."
                    ),
                    "call {}: {words}",
                    at + 1
                );
            }
            (_, Step::Wrote(Answered::Reply { increment, .. })) => {
                assert!(
                    call.arguments.get(SCHEDULED_FOR).is_none(),
                    "call {}",
                    at + 1
                );
                assert_eq!(increment, Value::Null, "call {}", at + 1);
            }
            _ => panic!("call {}", at + 1),
        }
    }
}

enum Step {
    Wrote(Answered),
    Report(Value),
}

fn session_step(session: &mut Session<'_>, call: &Call) -> Step {
    if call.tool == "loop_status" {
        Step::Report(session.report(&call.tool, call.arguments.clone()))
    } else {
        Step::Wrote(session.write(&call.tool, &call.arguments))
    }
}

// =================================================================================================================
// A call that names no increment
// =================================================================================================================

/// Calls of the four tools that reflow2 accepts, none naming an increment: a requirement and a decision made at
/// each status a call can leave one at, and each moved through every status its type allows.
fn calls_that_name_no_increment() -> Vec<(&'static str, Value)> {
    let mut calls = vec![
        (
            "add_requirement",
            json!({"id": "req:plain", "name": "A lamp dims", "statement": "The lamp dims at dusk."}),
        ),
        (
            "add_requirement",
            json!({"id": "req:settled", "name": "A bell rings", "statement": "The bell rings on the hour.",
                   "status": "accepted", "approver": WHO, "acted_at": AT}),
        ),
        (
            "add_decision",
            json!({"id": "dec:plain", "name": "Doors open inward", "decision": "Every door opens inward.",
                   "no_relation_note": "Searched doors; nothing near."}),
        ),
        (
            "add_decision",
            json!({"id": "dec:idea", "name": "A fountain in the yard",
                   "decision": "A fountain could stand in the yard.", "kind": "exploratory",
                   "status": "accepted", "approver": WHO, "acted_at": AT,
                   "no_relation_note": "Searched fountains and yards; nothing near."}),
        ),
    ];
    for status in [
        "accepted", "deferred", "dropped", "met", "proposed", "accepted",
    ] {
        calls.push((
            "set_requirement_status",
            json!({"requirement_id": "req:plain", "status": status, "approver": WHO, "acted_at": AT}),
        ));
    }
    for status in [
        "accepted",
        "deferred",
        "contested",
        "superseded",
        "rejected",
        "proposed",
        "accepted",
    ] {
        calls.push((
            "set_decision_status",
            json!({"decision_id": "dec:plain", "status": status, "approver": WHO, "acted_at": AT}),
        ));
    }
    calls
}

/// A design with one contributor and, when asked, one open increment that holds nothing, planned as a client plans
/// one.
fn a_design(with_an_open_increment: bool) -> Assembled {
    let open = fresh();
    put(&open, "Contributor", WHO, &[("name", "Planner")]);
    if with_an_open_increment {
        Session::on(&open).wrote(
            "plan_epoch",
            &json!({"id": "epoch:open", "name": "The open increment", "epoch_type": "milestone",
                    "sequence": 1, "status": "planned"}),
        );
    }
    open
}

/// O2 of the step's rulings: a call without the argument is never refused where reflow2 accepts it. Each call is
/// made four ways, on four designs alike: with the argument left out, sent as null, sent empty, and sent as spaces.
/// Every one is answered with a reply, the four replies are the same bytes but for the note on the text index, the
/// four designs are the same design, and nothing is scheduled. On a design with no open increment no reply holds
/// `increment` either.
#[test]
fn a_call_that_names_no_increment_is_never_refused_and_writes_what_it_wrote_before() {
    for with_an_open_increment in [false, true] {
        let ways = [None, Some(Value::Null), Some(json!("")), Some(json!("   "))];
        let designs: Vec<Assembled> = ways
            .iter()
            .map(|_| a_design(with_an_open_increment))
            .collect();
        let mut sessions: Vec<Session<'_>> = designs.iter().map(Session::on).collect();
        for (tool, args) in calls_that_name_no_increment() {
            assert!(ACCEPTING.contains(&tool));
            let mut answers = Vec::new();
            for (way, session) in ways.iter().zip(&mut sessions) {
                let mut args = args.clone();
                if let Some(sent) = way {
                    args[SCHEDULED_FOR] = sent.clone();
                }
                let answer = session.write(tool, &args);
                let Answered::Reply { increment, .. } = &answer else {
                    panic!(
                        "{tool} {args} was refused, open increment {with_an_open_increment}: {}",
                        answer.refusal()
                    );
                };
                if !with_an_open_increment {
                    assert_eq!(increment, &Value::Null, "{tool} {args}");
                }
                answers.push((answer.written(), answer.increment().clone()));
            }
            for answer in &answers[1..] {
                assert_eq!(answer, &answers[0], "{tool} {args}");
            }
        }
        let left = exported(&designs[0]);
        for design in &designs[1..] {
            assert_eq!(exported(design), left);
        }
        assert_eq!(
            scheduled(&designs[0]),
            Vec::<(String, String, String)>::new(),
            "nothing is scheduled by a call that names no increment"
        );
    }
}

/// On a design with no open increment the field is absent even when the reply holds `increment` to say what became
/// of a `working_on`: the member is never there.
#[test]
fn a_design_with_no_open_increment_is_asked_nothing_whatever_the_session_said() {
    let open = a_design(false);
    let mut session = Session::on(&open);
    let field = session.wrote(
        "add_requirement",
        &json!({"id": "req:settled", "name": "A bell rings", "statement": "The bell rings on the hour.",
                "status": "accepted", "approver": WHO, "working_on": "epoch:none"}),
    );
    assert!(field.get("not_taken").is_some(), "{field}");
    assert!(field.get(FIELD).is_none(), "{field}");
    assert_eq!(
        status_of(&open, "Requirement", "req:settled").as_deref(),
        Some("accepted")
    );
}

// =================================================================================================================
// A call that names one
// =================================================================================================================

/// Each of the four tools, accepting into the open increment in one call.
fn accepts_into(epoch: Option<&str>) -> Vec<(&'static str, &'static str, Value)> {
    let mut calls = vec![
        (
            "add_requirement",
            "req:made",
            json!({"id": "req:made", "name": "A bell rings", "statement": "The bell rings on the hour.",
                   "status": "accepted", "approver": WHO, "acted_at": AT}),
        ),
        (
            "set_requirement_status",
            "req:moved",
            json!({"requirement_id": "req:moved", "status": "accepted", "approver": WHO, "acted_at": AT}),
        ),
        (
            "add_decision",
            "dec:made",
            json!({"id": "dec:made", "name": "A fountain in the yard",
                   "decision": "A fountain could stand in the yard.", "kind": "exploratory",
                   "status": "accepted", "approver": WHO, "acted_at": AT,
                   "no_relation_note": "Searched fountains and yards; nothing near."}),
        ),
        (
            "set_decision_status",
            "dec:moved",
            json!({"decision_id": "dec:moved", "status": "accepted", "approver": WHO, "acted_at": AT}),
        ),
    ];
    if let Some(epoch) = epoch {
        for (_, _, args) in &mut calls {
            args[SCHEDULED_FOR] = json!(epoch);
        }
    }
    calls
}

/// A design with an open increment and the two records the status tools move.
fn a_design_to_accept_into() -> Assembled {
    let open = a_design(true);
    put(
        &open,
        "Requirement",
        "req:moved",
        &[
            ("name", "A lamp dims"),
            ("statement", "The lamp dims at dusk."),
        ],
    );
    put(
        &open,
        "Decision",
        "dec:moved",
        &[
            ("name", "A sundial on the wall"),
            ("decision", "A sundial could hang on the south wall."),
            ("kind", "exploratory"),
        ],
    );
    open
}

#[test]
fn each_of_the_four_tools_schedules_what_it_accepts_in_the_same_call() {
    let open = a_design_to_accept_into();
    let mut session = Session::on(&open);
    for (tool, id, args) in accepts_into(Some("epoch:open")) {
        // The id is taken with the spaces around it left off.
        let mut spaced = args.clone();
        spaced[SCHEDULED_FOR] = json!("  epoch:open ");
        let field = session.wrote(tool, &spaced);
        assert_eq!(
            claim(&open, id, "epoch:open").as_deref(),
            Some("expected"),
            "{tool}"
        );
        // The write touched the increment, and nothing is asked: the record is scheduled.
        assert_eq!(field["touched"], json!(true), "{tool}: {field}");
        assert!(field.get(FIELD).is_none(), "{tool}: {field}");
        // Sent again, the call is answered, nothing is asked, and no claim is added or moved.
        let before = scheduled(&open);
        let again = session.wrote(tool, &args);
        assert!(again.get(FIELD).is_none(), "{tool}: {again}");
        assert_eq!(scheduled(&open), before, "{tool}: the same call sent again");
    }
    assert_eq!(
        scheduled(&open),
        ["dec:made", "dec:moved", "req:made", "req:moved"].map(|id| (
            id.to_string(),
            "epoch:open".to_string(),
            "expected".to_string()
        ))
    );
    assert_eq!(
        session.report("loop_status", json!({}))[FIELD],
        json!({"count": 0, "items": []})
    );
}

/// What `scheduled_for` writes is what reflow2's tools write: a design written with it, and one written by the same
/// accepts each followed by a `schedule_for` item of `draw_edges`, are the same design with the same export.
#[test]
fn the_link_written_is_the_one_a_schedule_for_item_writes() {
    let with_the_argument = a_design_to_accept_into();
    let mut session = Session::on(&with_the_argument);
    for (tool, _, args) in accepts_into(Some("epoch:open")) {
        session.wrote(tool, &args);
    }
    let by_items = a_design_to_accept_into();
    let mut session = Session::on(&by_items);
    for (tool, id, args) in accepts_into(None) {
        session.wrote(tool, &args);
        session.wrote(
            "draw_edges",
            &json!({"edges": [{"tool": "schedule_for",
                               "arguments": {"item_id": id, "target_id": "epoch:open"}}]}),
        );
    }
    assert_eq!(exported(&with_the_argument), exported(&by_items));
}

#[test]
fn each_refusal_is_in_the_interfaces_words_and_writes_nothing() {
    let [not_accepted, no_such, not_open, withdrawn, another_type] = the_refusals();
    let open = a_design_to_accept_into();
    put(
        &open,
        "DesignEpoch",
        "epoch:done",
        &[
            ("name", "Done"),
            ("epoch_type", "milestone"),
            ("status", "arrived"),
        ],
    );
    put(&open, "Release", "rel:one", &[("name", "One")]);
    put(
        &open,
        "DesignEpoch",
        "epoch:gone",
        &[
            ("name", "Gone"),
            ("epoch_type", "milestone"),
            ("status", "planned"),
        ],
    );
    put(
        &open,
        "Decision",
        "dec:not-wanted",
        &[
            ("name", "It is not wanted"),
            ("decision", "It is not wanted."),
            ("status", "accepted"),
        ],
    );
    Session::on(&open).wrote(
        "create_edge",
        &json!({"edge_type": "OBSOLETES", "from_type": "Decision", "from_id": "dec:not-wanted",
                "to_type": "DesignEpoch", "to_id": "epoch:gone"}),
    );
    let the_open = "The open increments: 'epoch:open'.";
    let before = exported(&open);
    let mut session = Session::on(&open);

    // Each of the four tools, naming a record that is no increment: refused, and the accept is not written either.
    for (tool, id, mut args) in accepts_into(Some("epoch:none")) {
        let words = session.write(tool, &args).refusal().to_string();
        assert_eq!(
            words,
            no_such
                .replace("{epoch}", "epoch:none")
                .replace("{open}", the_open),
            "{tool}"
        );
        // An increment that arrived, and a record of another type.
        args[SCHEDULED_FOR] = json!("epoch:done");
        assert_eq!(
            session.write(tool, &args).refusal(),
            not_open
                .replace("{epoch}", "epoch:done")
                .replace("{status}", "arrived")
                .replace("{open}", the_open),
            "{tool}"
        );
        args[SCHEDULED_FOR] = json!("epoch:gone");
        assert_eq!(
            session.write(tool, &args).refusal(),
            withdrawn
                .replace("{epoch}", "epoch:gone")
                .replace("{by}", "'dec:not-wanted'")
                .replace("{open}", the_open),
            "{tool}"
        );
        args[SCHEDULED_FOR] = json!("rel:one");
        assert_eq!(
            session.write(tool, &args).refusal(),
            another_type
                .replace("{epoch}", "rel:one")
                .replace("{type}", "Release")
                .replace("{open}", the_open),
            "{tool}"
        );
        // A call that leaves the record at another status.
        args[SCHEDULED_FOR] = json!("epoch:open");
        args["status"] = json!("proposed");
        assert_eq!(
            session.write(tool, &args).refusal(),
            not_accepted
                .replace("{id}", id)
                .replace("{status}", "proposed"),
            "{tool}"
        );
        // A value that is no text is refused by the argument check, before anything runs.
        args[SCHEDULED_FOR] = json!(7);
        assert!(
            session
                .write(tool, &args)
                .refusal()
                .contains("scheduled_for"),
            "{tool}"
        );
        assert_eq!(exported(&open), before, "{tool}: a refusal writes nothing");
    }
    for mark in ["{id}", "{status}", "{epoch}", "{type}", "{open}"] {
        assert!(
            [
                &not_accepted,
                &no_such,
                &not_open,
                &withdrawn,
                &another_type
            ]
            .iter()
            .any(|words| words.contains(mark)),
            "no refusal of the interface holds {mark}"
        );
    }

    // A record made with no status lands at `proposed`: naming an increment for it is refused.
    let words = session
        .write(
            "add_requirement",
            &json!({"id": "req:lands", "name": "A gate latches", "statement": "The gate latches shut.",
                    "scheduled_for": "epoch:open"}),
        )
        .refusal()
        .to_string();
    assert_eq!(
        words,
        not_accepted
            .replace("{id}", "req:lands")
            .replace("{status}", "proposed")
    );
    assert_eq!(status_of(&open, "Requirement", "req:lands"), None);

    // The tool's own refusal comes first, in its own words: a requirement the design does not hold.
    let words = session
        .write(
            "set_requirement_status",
            &json!({"requirement_id": "req:nowhere", "status": "accepted", "approver": WHO,
                    "scheduled_for": "epoch:none"}),
        )
        .refusal()
        .to_string();
    assert!(!words.contains("scheduled_for"), "{words}");
    assert_eq!(exported(&open), before);
    // No refusal moved the session's count of writes or asked anything: the next write is answered as a first.
    let field = session.wrote(
        "add_requirement",
        &json!({"id": "req:after", "name": "A gate latches", "statement": "The gate latches shut."}),
    );
    assert!(field.get("ask").is_none(), "{field}");
}

/// The choice on a second claim (interface 10, section 11): a record already scheduled for one open increment and
/// accepted with `scheduled_for` naming another holds both claims. The call adds one link and removes none, and
/// the first claim keeps its modality.
#[test]
fn a_record_scheduled_for_another_increment_keeps_that_claim() {
    let open = a_design_to_accept_into();
    put(
        &open,
        "DesignEpoch",
        "epoch:other",
        &[
            ("name", "The other increment"),
            ("epoch_type", "milestone"),
            ("status", "planned"),
        ],
    );
    let mut session = Session::on(&open);
    session.wrote(
        "draw_edges",
        &json!({"edges": [{"tool": "schedule_for",
                           "arguments": {"item_id": "req:moved", "target_id": "epoch:other",
                                         "modality": "required"}}]}),
    );
    let field = session.wrote(
        "set_requirement_status",
        &json!({"requirement_id": "req:moved", "status": "accepted", "approver": WHO,
                "scheduled_for": "epoch:open"}),
    );
    assert_eq!(
        claim(&open, "req:moved", "epoch:other").as_deref(),
        Some("required")
    );
    assert_eq!(
        claim(&open, "req:moved", "epoch:open").as_deref(),
        Some("expected")
    );
    assert!(field.get(FIELD).is_none(), "{field}");
    // Naming the increment the record is already scheduled for writes no second link and leaves the claim's
    // modality as it was.
    session.wrote(
        "set_requirement_status",
        &json!({"requirement_id": "req:moved", "status": "accepted", "approver": WHO,
                "scheduled_for": "epoch:other"}),
    );
    assert_eq!(
        claim(&open, "req:moved", "epoch:other").as_deref(),
        Some("required")
    );
    // A record scheduled for another open increment and accepted with no increment named is asked nothing: it is
    // scheduled.
    session.wrote(
        "draw_edges",
        &json!({"edges": [{"tool": "schedule_for",
                           "arguments": {"item_id": "dec:moved", "target_id": "epoch:other"}}]}),
    );
    let field = session.wrote(
        "set_decision_status",
        &json!({"decision_id": "dec:moved", "status": "accepted", "approver": WHO}),
    );
    assert!(field.get(FIELD).is_none(), "{field}");
}

// =================================================================================================================
// What a write is asked, whichever tool accepted
// =================================================================================================================

#[test]
fn a_write_that_accepts_and_names_no_increment_is_asked_once() {
    let open = a_design_to_accept_into();
    let mut session = Session::on(&open);
    let ask = the_ask();
    let the_open = json!([{"epoch_id": "epoch:open", "name": "The open increment"}]);
    // Four later writes, each of a record of its own that is accepted by nothing.
    let later = [
        ("req:later-1", "A gate latches", "The gate latches shut."),
        ("req:later-2", "A well is covered", "The well has a cover."),
        ("req:later-3", "A path is lit", "The path is lit at night."),
        (
            "req:later-4",
            "A roof drains",
            "The roof drains to the tank.",
        ),
    ];
    for ((tool, id, args), (later_id, name, statement)) in accepts_into(None).into_iter().zip(later)
    {
        let field = session.wrote(tool, &args);
        let member = &field[FIELD];
        assert_eq!(member["count"], json!(1), "{tool}: {field}");
        assert_eq!(member["items"][0]["item_id"], json!(id), "{tool}");
        assert_eq!(member["open"], the_open, "{tool}");
        assert_eq!(member["ask"], json!(ask), "{tool}");
        assert_eq!(
            member
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["ask", "count", "items", "open"],
            "{tool}"
        );
        // Once: the same accept sent again changes no status, and is asked nothing.
        let again = session.wrote(tool, &args);
        assert!(again.get(FIELD).is_none(), "{tool}: {again}");
        // Nor is any later write.
        let later = session.wrote(
            "add_requirement",
            &json!({"id": later_id, "name": name, "statement": statement}),
        );
        assert!(later.get(FIELD).is_none(), "{tool}: {later}");
    }
    // A record moved away from `accepted` and accepted again is accepted anew, and is asked again.
    session.wrote(
        "set_requirement_status",
        &json!({"requirement_id": "req:moved", "status": "deferred", "approver": WHO}),
    );
    let anew = session.wrote(
        "set_requirement_status",
        &json!({"requirement_id": "req:moved", "status": "accepted", "approver": WHO}),
    );
    assert_eq!(anew[FIELD]["count"], json!(1), "{anew}");

    // A decision that is not an idea is accepted and asked nothing: `kind` `choice`, and no `kind`.
    for (id, kind, name, decision) in [
        (
            "dec:choice",
            Some("choice"),
            "Roofs are slate",
            "Every roof is slate.",
        ),
        ("dec:ruling", None, "Floors are oak", "Every floor is oak."),
    ] {
        let mut args = json!({"id": id, "name": name, "decision": decision, "status": "accepted",
                              "approver": WHO, "no_relation_note": "Searched roofs and floors; nothing near."});
        if let Some(kind) = kind {
            args["kind"] = json!(kind);
        }
        let field = session.wrote("add_decision", &args);
        assert!(field.get(FIELD).is_none(), "{id}: {field}");
    }
    // The report lists the four, the net behind the four asks.
    let listed = session.report("loop_status", json!({}));
    assert_eq!(listed[FIELD]["count"], json!(4));
}

/// A record accepted through `create_node` or `create_nodes` is asked about as one accepted through its own tool,
/// and each call the interface names places it: the typed accept with `scheduled_for`, a `schedule_for` item of
/// `draw_edges`, and `plan_epoch` with `steps` on the open increment.
#[test]
fn a_record_accepted_through_create_node_is_asked_about_and_placed_by_the_typed_accept() {
    let open = a_design(true);
    let mut session = Session::on(&open);
    let one = session.wrote(
        "create_node",
        &json!({"node_type": "Requirement", "id": "req:one", "approver": WHO,
                "props": {"name": "A bell rings", "statement": "The bell rings on the hour.",
                          "status": "accepted"}}),
    );
    assert_eq!(
        one[FIELD]["items"],
        json!([{"item_id": "req:one", "item_type": "Requirement", "name": "A bell rings"}]),
        "{one}"
    );
    let several = session.wrote(
        "create_nodes",
        &json!({"nodes": [
            {"node_type": "Actor", "id": "act:visitor", "props": {"name": "Visitor"}},
            {"node_type": "Requirement", "id": "req:two", "approver": WHO,
             "props": {"name": "A lamp dims", "statement": "The lamp dims at dusk.", "status": "accepted"}},
            {"node_type": "Requirement", "id": "req:three",
             "props": {"name": "A gate latches", "statement": "The gate latches shut."}},
            {"node_type": "Decision", "id": "dec:idea", "approver": WHO,
             "props": {"name": "A fountain in the yard", "decision": "A fountain could stand in the yard.",
                       "kind": "exploratory", "status": "accepted"}},
            {"node_type": "Decision", "id": "dec:ruling", "approver": WHO,
             "props": {"name": "Walls are stone", "decision": "Walls are stone.", "status": "accepted"}}
        ]}),
    );
    let member = &several[FIELD];
    assert_eq!(member["count"], json!(2), "{several}");
    assert_eq!(
        member["items"],
        json!([
            {"item_id": "dec:idea", "item_type": "Decision", "name": "A fountain in the yard"},
            {"item_id": "req:two", "item_type": "Requirement", "name": "A lamp dims"}
        ])
    );
    assert_eq!(member["ask"], json!(the_ask()));
    assert_eq!(
        session.report("loop_status", json!({}))[FIELD]["count"],
        json!(3)
    );

    // The call the ask names: the typed accept with `scheduled_for`, whichever tool accepted the record.
    let placed = session.wrote(
        "set_requirement_status",
        &json!({"requirement_id": "req:one", "status": "accepted", "approver": WHO,
                "scheduled_for": "epoch:open"}),
    );
    assert!(placed.get(FIELD).is_none(), "{placed}");
    assert_eq!(
        claim(&open, "req:one", "epoch:open").as_deref(),
        Some("expected")
    );
    let placed = session.wrote(
        "set_decision_status",
        &json!({"decision_id": "dec:idea", "status": "accepted", "approver": WHO,
                "scheduled_for": "epoch:open"}),
    );
    assert!(placed.get(FIELD).is_none(), "{placed}");
    assert_eq!(
        claim(&open, "dec:idea", "epoch:open").as_deref(),
        Some("expected")
    );
    assert_eq!(
        session.report("loop_status", json!({}))[FIELD]["count"],
        json!(1)
    );
    // And the other way the interface names: the increment planned again with the record as a step.
    session.wrote(
        "plan_epoch",
        &json!({"id": "epoch:open", "steps": [{"item_id": "req:two"}]}),
    );
    assert_eq!(
        session.report("loop_status", json!({}))[FIELD],
        json!({"count": 0, "items": []})
    );
}

// =================================================================================================================
// The two reports
// =================================================================================================================

/// A design with an open increment and this many requirements accepted and scheduled for nothing, put directly.
fn with_accepted(n: usize) -> Assembled {
    let open = a_design(true);
    for i in 0..n {
        accepted(&open, i);
    }
    open
}

/// One requirement put directly, accepted and scheduled for nothing.
fn accepted(open: &Assembled, i: usize) {
    let (id, name, statement) = (
        format!("req:{i:02}"),
        format!("Requirement {i}"),
        format!("Requirement {i} holds."),
    );
    put(
        open,
        "Requirement",
        &id,
        &[
            ("name", name.as_str()),
            ("statement", statement.as_str()),
            ("status", "accepted"),
        ],
    );
}

fn item(i: usize) -> Value {
    json!({"item_id": format!("req:{i:02}"), "item_type": "Requirement", "name": format!("Requirement {i}")})
}

#[test]
fn the_reports_list_the_first_ten_and_graph_report_lists_every_one_when_asked() {
    let (full_list, not_computed) = the_reports_sentences();
    let open = with_accepted(12);
    let session = Session::on(&open);
    let first_ten = json!({
        "count": 12,
        "items": (0..10).map(item).collect::<Vec<_>>(),
        "not_shown": 2,
        "full_list": full_list,
    });
    for (tool, args) in [
        ("loop_status", json!({})),
        ("loop_status", json!({"contributor_id": WHO})),
        ("graph_report", json!({})),
        (
            "graph_report",
            json!({"format": "json", "include_verifications": true}),
        ),
    ] {
        let reply = session.report(tool, args.clone());
        assert_eq!(reply[FIELD], first_ten, "{tool} {args}");
        // The field is flo2-core's own, and by its name the first member of the reply as written.
        assert_eq!(
            reply.as_object().unwrap().keys().next().map(String::as_str),
            Some(FIELD),
            "{tool} {args}"
        );
    }
    // Every one, with the argument that lists every open increment.
    let every = session.report("graph_report", json!({"include_open_increments": true}));
    assert_eq!(
        every[FIELD],
        json!({"count": 12, "items": (0..12).map(item).collect::<Vec<_>>()})
    );
    // The field is put on after the reply is held to its size: at a size that cuts the reply it is whole.
    for tool in ["loop_status", "graph_report"] {
        let held = session.report(tool, json!({"budget_chars": 600}));
        assert_eq!(held[FIELD], first_ten, "{tool}");
    }
    // The document holds none of it.
    match session.read("graph_report", &json!({"format": "markdown"})) {
        Reply::Prose(text) => assert!(!text.contains(FIELD), "{text}"),
        Reply::Data(reply) => panic!("{reply:?}"),
    }
    // With no time left the field says so and holds nothing else; the rest of the reply stands.
    let no_time = session.report("loop_status", json!({"time_budget_ms": 0}));
    assert_eq!(no_time[FIELD], json!({"not_computed": not_computed}));
    assert!(no_time.as_object().unwrap().len() > 1, "{no_time}");

    // Ten or fewer are all shown, with no word of a fuller list; none is a count of 0.
    let open = with_accepted(10);
    let ten = Session::on(&open).report("loop_status", json!({}));
    assert_eq!(
        ten[FIELD],
        json!({"count": 10, "items": (0..10).map(item).collect::<Vec<_>>()})
    );
    let open = with_accepted(0);
    for tool in ["loop_status", "graph_report"] {
        assert_eq!(
            Session::on(&open).report(tool, json!({}))[FIELD],
            json!({"count": 0, "items": []}),
            "{tool}"
        );
    }
}

/// It is not a debt: the field moves neither `clean` nor `next`. `clean` is the one `checks`' own report gives,
/// which knows nothing of the field, and no line of `next` speaks of it.
#[test]
fn what_is_listed_is_counted_against_nothing() {
    let open = with_accepted(3);
    let reply = Session::on(&open).report("loop_status", json!({}));
    assert_eq!(reply[FIELD]["count"], json!(3));
    let view = open.design().view();
    let report = checks::reports::loop_status::loop_status_for(
        &view,
        &open.views().of(&view),
        None,
        checks::Until::none(),
        &planning::AsItRuns,
    )
    .unwrap();
    assert_eq!(
        reply["clean"],
        serde_json::to_value(&report).unwrap()["clean"]
    );
    let about_it = reply["next"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|line| {
            line.as_str()
                .is_some_and(|l| l.contains(FIELD) || l.contains("scheduled for nothing"))
        })
        .count();
    assert_eq!(about_it, 0, "{}", reply["next"]);
}

#[test]
fn a_design_with_no_open_increment_holds_no_field_on_either_report() {
    // Accepted requirements scheduled for nothing, an increment that was deferred, one that arrived and a planned
    // release: none of them is an open increment.
    let open = fresh();
    put(&open, "Contributor", WHO, &[("name", "Planner")]);
    for (id, status) in [("epoch:put-off", "deferred"), ("epoch:done", "arrived")] {
        put(
            &open,
            "DesignEpoch",
            id,
            &[
                ("name", id),
                ("epoch_type", "milestone"),
                ("status", status),
            ],
        );
    }
    put(&open, "Release", "rel:one", &[("name", "One")]);
    for i in 0..3 {
        accepted(&open, i);
    }
    let session = Session::on(&open);
    for (tool, args) in [
        ("loop_status", json!({})),
        ("loop_status", json!({"contributor_id": WHO})),
        ("loop_status", json!({"budget_chars": 600})),
        ("loop_status", json!({"time_budget_ms": 0})),
        ("graph_report", json!({})),
        ("graph_report", json!({"include_open_increments": true})),
        ("graph_report", json!({"budget_chars": 600})),
    ] {
        let reply = session.report(tool, args.clone());
        assert!(reply.get(FIELD).is_none(), "{tool} {args}");
        assert!(
            !serde_json::to_string(&reply).unwrap().contains(FIELD),
            "{tool} {args}"
        );
    }
    // The same design once an increment is planned: the field is there, with the three.
    put(
        &open,
        "DesignEpoch",
        "epoch:open",
        &[
            ("name", "The open increment"),
            ("epoch_type", "milestone"),
            ("status", "planned"),
        ],
    );
    for tool in ["loop_status", "graph_report"] {
        assert_eq!(
            session.report(tool, json!({}))[FIELD]["count"],
            json!(3),
            "{tool}"
        );
    }
}
