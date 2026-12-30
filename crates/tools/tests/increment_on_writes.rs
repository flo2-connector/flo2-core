//! What a write's reply says about the increment, with each write made as the call path makes it: the argument
//! check, `working_on` taken out, the handler in a batch of its own that is committed on a reply, and then the one
//! function the call path's stage 12 asks, handed the commit's list of changes and what the session holds
//! (interface 10, section 11; detailed design 11, "An addition on every write").
//!
//! reflow2 0.105.0 has neither the argument nor the field, so there is no answer of reflow2's to set these beside.
//! What is held here is flo2-core's own: the two sessions of the interface's worked example, read out of the
//! document so that the two cannot come to differ; each sentence, in the document's words; the count and the one
//! ask; what the session takes from `working_on`; and the line, on a design the tools wrote. The stage itself, on
//! every tool that writes and through the program, is held in `crates/host/tests/the_current_increment.rs`; the two
//! readings alone, in `crates/checks/tests/the_current_increment.rs`.
//!
//! The last part holds what the increment's fourth step added: on `add_change_event`'s reply the field names every
//! open increment the recorded change touches, or says in one line that it is in none, on the call that first
//! records the change and on every revise of it; and no other tool's reply holds either member.

use std::path::PathBuf;
use std::time::Duration;

use graph::stand_in::StandInReader;
use graph::{
    Change, ChangeList, Expect, Properties, ReadKind, Reader as _, Value as GraphValue, WriterFacts,
};
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::increment::{ARGUMENT, Held, Said, Wrote, after_a_write};
use tools::list::{Access, captured_entry};
use tools::served::{Files, Given, Handler, Session as Facts};
use tools::{assemble::Assembled, key_spaces, put_together};
use tools::{served_tool, served_tools};

/// The design's id the worked example shows.
const DESIGN: &str = "0123456789abcdef";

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
        Some((DESIGN.into(), "the increment".into())),
    )
    .unwrap()
}

/// A record put directly, with the text properties given: what another session wrote.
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

    /// What stage 12 does once a write's handler has answered with a reply: the reply's `increment`, when it holds
    /// one, and the session holds what the function answered. The tool is one whose reply holds the field and
    /// nothing more.
    fn after(&mut self, wrote: &Wrote, said: &Said) -> Option<Value> {
        self.after_tool("add_requirement", wrote, said)
    }

    /// The same, for the tool that was called.
    fn after_tool(&mut self, tool: &str, wrote: &Wrote, said: &Said) -> Option<Value> {
        let view = self.open.design().view();
        let (field, held) =
            after_a_write::<tools::AsItRuns>(&view, None, tool, wrote, said, &self.held);
        self.held = held;
        field.map(Value::Object)
    }

    /// One call of a tool that writes: the reply's `increment`, when it holds one, or the words of a refusal. A
    /// refusal is answered before stage 12, so the session is not asked.
    fn call(&mut self, tool: &str, args: &Value) -> Result<Option<Value>, String> {
        let mut args: Map<String, Value> = args.as_object().cloned().expect("arguments");
        let entry = captured_entry(tool).unwrap_or_else(|| panic!("no tool `{tool}`"));
        let violations = check(&entry.input_schema, &args);
        if !violations.is_empty() {
            return Err(refusal(tool, &violations, Transport::Session));
        }
        // Stage 2 takes the general arguments out once they are checked: no handler sees them.
        args.remove("echo");
        let said = Said::of(args.remove(ARGUMENT).as_ref());
        let identity = self.open.design().identity();
        let given = Given {
            args,
            design: &identity,
            views: self.open.views(),
            search: self.open.search(),
            budget_chars: None,
            files: Files::Served,
            today: "2026-12-16".into(),
            transport: Transport::Session,
            session: Facts::default(),
        };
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
                Ok(self.after_tool(tool, &wrote, &said))
            }
            Answer::Reply(Reply::Prose(text)) => panic!("`{tool}` answered in prose: {text}"),
            Answer::Refusal(words)
            | Answer::BadArguments(words)
            | Answer::BadArgumentsWithData(words, _)
            | Answer::NotAllowed(words)
            | Answer::Failure(words) => {
                batch.discard();
                Err(words)
            }
        }
    }

    /// A call that is answered with a reply: its `increment`, or null when the reply holds none.
    fn write(&mut self, tool: &str, args: Value) -> Value {
        match self.call(tool, &args) {
            Ok(field) => field.unwrap_or(Value::Null),
            Err(words) => panic!("`{tool}` was refused: {words}"),
        }
    }

    /// A write that touches no increment: one more requirement, tied to nothing. Each has words of its own, so no
    /// two read alike.
    fn outside(&mut self, n: usize) -> Value {
        self.write("add_requirement", apart(n))
    }

    /// The same, saying which increment the session is working on.
    fn outside_working_on(&mut self, n: usize, working_on: Value) -> Value {
        let mut args = apart(n);
        args[ARGUMENT] = working_on;
        self.write("add_requirement", args)
    }
}

/// Requirements with nothing in common, each to be written once.
const APART: [(&str, &str, &str); 14] = [
    (
        "req:a-door-locks",
        "A door locks",
        "The front door locks when it is pulled shut.",
    ),
    (
        "req:rain-is-measured",
        "Rain is measured",
        "The gauge reports rainfall in millimetres each hour.",
    ),
    (
        "req:bread-rises",
        "Bread rises",
        "The dough doubles in volume within ninety minutes.",
    ),
    (
        "req:a-bell-rings",
        "A bell rings",
        "The bell sounds at noon on every weekday.",
    ),
    (
        "req:ink-dries",
        "Ink dries",
        "Printed ink is dry to the touch in ten seconds.",
    ),
    (
        "req:a-kite-flies",
        "A kite flies",
        "The kite stays aloft in a breeze of three metres a second.",
    ),
    (
        "req:tea-steeps",
        "Tea steeps",
        "Black tea steeps for four minutes at ninety-five degrees.",
    ),
    (
        "req:a-lamp-dims",
        "A lamp dims",
        "The lamp falls to half brightness after sunset.",
    ),
    (
        "req:snow-is-cleared",
        "Snow is cleared",
        "The path is cleared of snow before seven in the morning.",
    ),
    (
        "req:a-boat-floats",
        "A boat floats",
        "The hull carries four people without taking on water.",
    ),
    (
        "req:wool-is-spun",
        "Wool is spun",
        "One kilogram of fleece is spun into yarn in a day.",
    ),
    (
        "req:a-clock-chimes",
        "A clock chimes",
        "The clock strikes the hour within one second of it.",
    ),
    (
        "req:honey-is-jarred",
        "Honey is jarred",
        "Each jar holds three hundred grams of honey.",
    ),
    (
        "req:a-gate-swings",
        "A gate swings",
        "The gate opens outward through ninety degrees.",
    ),
];

fn apart(n: usize) -> Value {
    let (id, name, statement) = APART[n];
    json!({"id": id, "name": name, "statement": statement})
}

/// A design with one open increment, `epoch:one`, that holds one step: the requirement `req:scheduled`.
fn with_an_increment() -> Assembled {
    let open = fresh();
    let mut setup = Session::on(&open);
    setup.write(
        "add_requirement",
        json!({"id": "req:scheduled", "name": "A letter is stamped",
               "statement": "Every letter leaves the office with a stamp."}),
    );
    setup.write(
        "plan_epoch",
        json!({"id": "epoch:one", "name": "The first increment", "epoch_type": "milestone", "sequence": 10,
               "steps": [{"item_id": "req:scheduled"}]}),
    );
    open
}

/// One more open increment that holds no steps.
fn plan_empty(open: &Assembled, id: &str, sequence: i64) {
    Session::on(open).write(
        "plan_epoch",
        json!({"id": id, "name": format!("The increment {id}"), "epoch_type": "milestone",
               "sequence": sequence}),
    );
}

/// The increment the design works out, with nothing said: the first in the line that has unfinished work.
fn worked_out(open: &Assembled) -> Value {
    planning::increment::current::<planning::AsItRuns>(&open.design().view(), None, None)
        .unwrap()
        .current
        .into()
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

const THE_FIELD: &str = "Every write: the reply field `increment`";
const THE_SENTENCES: &str = "**The sentences**";
const THE_EXAMPLE: &str = "**A worked example.**";

/// The tool that records a change: the one tool whose reply's `increment` holds `change_touches`.
const CHANGE: &str = "add_change_event";

/// The two sessions of the worked example: each a list of calls, each call a tool, its arguments and the
/// `increment` its reply holds.
fn the_worked_example() -> Vec<Vec<(String, Value, Value)>> {
    let part = under(THE_FIELD);
    let part = &part[part
        .find(THE_EXAMPLE)
        .expect("interface 10 gives a worked example")..];
    blocks(part, "json")
        .into_iter()
        .map(|block| {
            let calls: Value = serde_json::from_str(block)
                .unwrap_or_else(|e| panic!("the worked example is not JSON: {e}"));
            calls
                .as_array()
                .expect("a session is a list of calls")
                .iter()
                .map(|call| {
                    let keys: Vec<&String> = call.as_object().unwrap().keys().collect();
                    assert_eq!(keys, ["arguments", "increment", "tool"]);
                    (
                        call["tool"].as_str().unwrap().to_string(),
                        call["arguments"].clone(),
                        call["increment"].clone(),
                    )
                })
                .collect()
        })
        .collect()
}

/// The sentences as the document gives them, field by field in its order: `ask`, `not_taken`, `no_longer`,
/// `none_because`, `not_read` and `change_in_none`.
fn the_sentences() -> Vec<Vec<String>> {
    let part = under(THE_FIELD);
    let part = &part[part
        .find(THE_SENTENCES)
        .expect("interface 10 gives the sentences")..];
    let part = &part[..part.find(THE_EXAMPLE).unwrap()];
    blocks(part, "text")
        .into_iter()
        .map(|block| block.lines().map(str::to_string).collect())
        .collect()
}

/// The design the worked example of `plan_epoch` left: three capabilities and a requirement, and the increment the
/// example's call plans with them as its steps, read out of the same document.
fn left_by_the_plan_example() -> Assembled {
    let open = fresh();
    for id in [
        "cap:store-opens",
        "cap:record-is-written",
        "cap:record-is-read",
    ] {
        put(
            &open,
            "Capability",
            id,
            &[("name", id), ("description", id)],
        );
    }
    put(
        &open,
        "Requirement",
        "req:nothing-is-lost",
        &[
            ("name", "req:nothing-is-lost"),
            ("statement", "req:nothing-is-lost"),
        ],
    );
    let part = under("`plan_epoch`: the reply field `plan`");
    let part = &part[part.find(THE_EXAMPLE).unwrap()..];
    let planned: Value = serde_json::from_str(blocks(part, "json")[0]).unwrap();
    // The only increment so far: the reply says the write touched it, and it is the one worked out.
    assert_eq!(
        Session::on(&open).write("plan_epoch", planned),
        json!({"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
               "touched": true})
    );
    open
}

#[test]
fn the_worked_examples_of_the_interface_are_answered_field_for_field() {
    let sessions = the_worked_example();
    assert_eq!(
        sessions.iter().map(Vec::len).collect::<Vec<_>>(),
        [8, 4],
        "the worked example is one session of eight writes and one of four"
    );
    let open = left_by_the_plan_example();
    for (n, calls) in sessions.iter().enumerate() {
        // Each session starts with nothing said and nothing counted, on the design the one before left.
        let mut session = Session::on(&open);
        for (at, (tool, arguments, increment)) in calls.iter().enumerate() {
            assert_eq!(
                &session.write(tool, arguments.clone()),
                increment,
                "session {}, call {}, `{tool}`: flo2-core (left) and interface 10, section 11 (right)",
                n + 1,
                at + 1
            );
        }
    }
}

// =================================================================================================================
// The sentences
// =================================================================================================================

#[test]
fn each_sentence_is_said_in_the_words_of_the_interface() {
    let sentences = the_sentences();
    assert_eq!(
        sentences.iter().map(Vec::len).collect::<Vec<_>>(),
        [2, 3, 3, 3, 1, 1],
        "two `ask`, three `not_taken`, three `no_longer`, three `none_because`, one `not_read` and one \
         `change_in_none`"
    );
    let said = |template: &str, with: &[(&str, &str)]| -> Value {
        let mut text = template.to_string();
        for (mark, value) in with {
            text = text.replace(mark, value);
        }
        assert!(
            !text.contains('{'),
            "a mark was left in the sentence: {text}"
        );
        Value::String(text)
    };

    // `ask`: on the third write in a row outside every open increment.
    let open = with_an_increment();
    let mut session = Session::on(&open);
    session.outside(0);
    session.outside(1);
    assert_eq!(
        session.outside(2)["ask"],
        said(&sentences[0][0], &[("{epoch}", "epoch:one")])
    );
    // The same, where nothing says which of several the session is on; and why none is named.
    let several = with_two_increments();
    let mut among = Session::on(&several);
    let n = [("{n}", "2")];
    assert_eq!(among.outside(1)["none_because"], said(&sentences[3][2], &n));
    among.outside(2);
    assert_eq!(among.outside(3)["ask"], said(&sentences[0][1], &n));

    // `not_taken`: an id no DesignEpoch holds, and one that is not open.
    put(
        &open,
        "DesignEpoch",
        "epoch:done",
        &[("name", "Done"), ("status", "arrived")],
    );
    assert_eq!(
        session.outside_working_on(3, json!("epoch:nowhere"))["not_taken"],
        said(&sentences[1][0], &[("{id}", "epoch:nowhere")])
    );
    assert_eq!(
        session.outside_working_on(4, json!("epoch:done"))["not_taken"],
        said(
            &sentences[1][2],
            &[("{id}", "epoch:done"), ("{status}", "arrived")]
        )
    );

    // `no_longer`: the increment the session said was closed, here by the session's own call; and one that another
    // session took out of the design.
    plan_empty(&open, "epoch:two", 20);
    plan_empty(&open, "epoch:three", 30);
    assert_eq!(
        session.outside_working_on(5, json!("epoch:two"))["by"],
        "session"
    );
    put(&open, "Contributor", "who:owner", &[("name", "Owner")]);
    let closed = session.write(
        "close_increment",
        json!({"epoch_id": "epoch:two", "how": "deferred", "approver": "who:owner"}),
    );
    assert_eq!(
        closed["no_longer"],
        said(
            &sentences[2][2],
            &[("{id}", "epoch:two"), ("{status}", "deferred")]
        )
    );
    assert_eq!(
        session.outside_working_on(6, json!("epoch:three"))["by"],
        "session"
    );
    let mut batch = open
        .design()
        .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
        .unwrap();
    assert!(batch.delete_record("DesignEpoch", "epoch:three").unwrap());
    batch.commit().unwrap();
    assert_eq!(
        session.outside(7)["no_longer"],
        said(&sentences[2][0], &[("{id}", "epoch:three")])
    );
    // Both, for an increment an accepted decision withdrew, here by the session's own write.
    plan_empty(&open, "epoch:four", 40);
    assert_eq!(
        session.outside_working_on(8, json!("epoch:four"))["by"],
        "session"
    );
    let decided = [
        ("name", "No fourth"),
        ("decision", "The fourth is not made."),
        ("status", "accepted"),
    ];
    put(&open, "Decision", "dec:no-fourth", &decided);
    let withdrew = session.write(
        "create_edge",
        json!({"edge_type": "OBSOLETES", "from_id": "dec:no-fourth", "to_id": "epoch:four"}),
    );
    assert_eq!(
        withdrew["no_longer"],
        said(&sentences[2][1], &[("{id}", "epoch:four")])
    );
    assert_eq!(
        session.outside_working_on(9, json!("epoch:four"))["not_taken"],
        said(&sentences[1][1], &[("{id}", "epoch:four")])
    );

    // `none_because`: open increments that hold no unfinished work, counted; and a design with no open increment,
    // where the field is there only because something is said of `working_on`.
    let bare = fresh();
    let planned = Session::on(&bare).write(
        "plan_epoch",
        json!({"id": "epoch:bare", "name": "Bare", "epoch_type": "milestone", "sequence": 1}),
    );
    assert_eq!(
        planned,
        json!({"touched": false, "also_touched": ["epoch:bare"],
               "none_because": said(&sentences[3][0], &[("{n}", "1")])})
    );
    let none = fresh();
    assert_eq!(
        Session::on(&none).outside_working_on(0, json!("epoch:nowhere")),
        json!({"touched": false,
               "not_taken": said(&sentences[1][0], &[("{id}", "epoch:nowhere")]),
               "none_because": said(&sentences[3][1], &[])})
    );

    // `not_read`: the reading fails after the write, with the failure's own words.
    let failing = StandInReader::new().failing(
        ReadKind::RecordsByProperty,
        None,
        "the stand-in's disk failed",
    );
    let (field, _) = after_a_write::<tools::AsItRuns>(
        &failing,
        None,
        "add_requirement",
        &Wrote::Nothing,
        &Said::Nothing,
        &Held::default(),
    );
    assert_eq!(
        Value::Object(field.unwrap()),
        json!({"touched": null,
               "not_read": said(&sentences[4][0], &[("{failure}", "the stand-in's disk failed")])})
    );

    // `change_in_none`: a change recorded on a record that is scheduled nowhere and delivers nothing.
    let open = with_an_increment();
    let mut session = Session::on(&open);
    session.outside(0);
    assert_eq!(
        session.write(CHANGE, change("chg:apart", &[APART[0].0]))["change_in_none"],
        said(&sentences[5][0], &[])
    );
    assert_eq!(sentences[5][0], "This change is in no open increment.");
}

// =================================================================================================================
// The count, and the one ask
// =================================================================================================================

fn asked(field: &Value) -> bool {
    assert_eq!(field["touched"], false, "{field}");
    field.get("ask").is_some()
}

#[test]
fn the_ask_is_put_once_and_again_only_after_the_count_was_back_at_none() {
    let open = with_an_increment();
    let mut session = Session::on(&open);
    assert!(!asked(&session.outside(0)));
    assert!(!asked(&session.outside(1)));
    assert!(asked(&session.outside(2)), "the third in a row is asked");
    // Later writes outside every open increment hold the field without the ask.
    for n in 3..7 {
        let field = session.outside(n);
        assert!(!asked(&field), "write {n}");
        assert_eq!(field["epoch_id"], "epoch:one");
    }
    // A write that touches the increment: the scheduled requirement's own words are changed.
    let back = session.write(
        "replace_text",
        json!({"node_id": "req:scheduled", "field": "statement",
               "new": "Every letter leaves the office with a stamp and a date."}),
    );
    assert_eq!(
        back,
        json!({"epoch_id": "epoch:one", "name": "The first increment", "by": "worked_out", "touched": true})
    );
    // Three more in a row are asked once more, and only on the third.
    assert!(!asked(&session.outside(7)));
    assert!(!asked(&session.outside(8)));
    assert!(asked(&session.outside(9)));
    assert!(!asked(&session.outside(10)));
}

#[test]
fn a_write_that_changed_nothing_a_check_only_call_and_a_refusal_are_not_counted_and_reset_nothing()
{
    let open = with_an_increment();
    let mut session = Session::on(&open);
    session.outside(0);
    session.outside(1);
    // The same requirement sent again changes nothing: its commit holds no change.
    let before = open.design().view().commit_number();
    let again = session.outside(1);
    assert_eq!(open.design().view().commit_number(), before);
    assert_eq!(
        again,
        json!({"epoch_id": "epoch:one", "name": "The first increment", "by": "worked_out", "touched": false}),
        "not counted: a third counted write would have been asked"
    );
    // A check-only call: its batch is discarded, and its reply holds the field.
    assert_eq!(
        session.after(&Wrote::Nothing, &Said::Nothing).unwrap(),
        again
    );
    // A refusal holds no field and the session is not asked.
    let held = session.held.clone();
    let refused = session
        .call(
            "replace_text",
            &json!({"node_id": "req:none", "field": "statement", "new": "S"}),
        )
        .expect_err("no such record");
    assert!(refused.contains("req:none"), "{refused}");
    assert_eq!(session.held, held);
    // Nothing was reset either: the next write outside is the third, and is asked.
    assert!(asked(&session.outside(2)));
}

#[test]
fn a_write_that_changes_an_epochs_record_brings_the_count_back_to_none() {
    let open = with_an_increment();
    plan_empty(&open, "epoch:two", 20);
    put(&open, "Contributor", "who:owner", &[("name", "Owner")]);
    let mut session = Session::on(&open);
    session.outside(0);
    session.outside(1);
    // Closing another increment: once the write is done that increment is not open, so the write touches no open
    // increment, and it is read by the record it changed.
    let closed = session.write(
        "close_increment",
        json!({"epoch_id": "epoch:two", "how": "deferred", "approver": "who:owner"}),
    );
    assert_eq!(
        closed,
        json!({"epoch_id": "epoch:one", "name": "The first increment", "by": "worked_out", "touched": false})
    );
    assert!(!asked(&session.outside(2)));
    assert!(!asked(&session.outside(3)));
    assert!(asked(&session.outside(4)));
    // Planning one is the same, and is said to have touched the one it planned.
    let planned = session.write(
        "plan_epoch",
        json!({"id": "epoch:three", "name": "Three", "epoch_type": "milestone", "sequence": 30}),
    );
    assert_eq!(planned["also_touched"], json!(["epoch:three"]));
    assert!(!asked(&session.outside(5)));
    assert!(!asked(&session.outside(6)));
    assert!(asked(&session.outside(7)));
}

#[test]
fn the_count_starts_again_when_another_increment_is_current_and_goes_to_none_when_none_is() {
    let open = with_an_increment();
    plan_empty(&open, "epoch:two", 20);
    let mut session = Session::on(&open);
    session.outside(0);
    session.outside(1);
    // The session says another increment: the count starts again for that one, and this write is its first.
    let first = session.outside_working_on(2, json!("epoch:two"));
    assert_eq!(first["epoch_id"], "epoch:two");
    assert!(!asked(&first));
    assert!(!asked(&session.outside(3)));
    let third = session.outside(4);
    assert!(
        third["ask"].as_str().unwrap().contains("'epoch:two'"),
        "{third}"
    );

    // No increment is current once the only step of the only open increment needs no more work: a question, which
    // another session answers.
    let open = fresh();
    let question = |status: &str| {
        put(
            &open,
            "Question",
            "q:which-glue",
            &[
                ("question", "Which glue holds the spine?"),
                ("answer", "Hide glue."),
                ("status", status),
            ],
        );
    };
    question("asked");
    Session::on(&open).write(
        "plan_epoch",
        json!({"id": "epoch:one", "name": "The first increment", "epoch_type": "milestone", "sequence": 10,
               "steps": [{"item_id": "q:which-glue"}]}),
    );
    let mut session = Session::on(&open);
    assert_eq!(session.outside(0)["epoch_id"], "epoch:one");
    session.outside(1);
    question("answered");
    let none = session.outside(2);
    assert!(none.get("epoch_id").is_none() && none.get("ask").is_none());
    assert!(
        none["none_because"]
            .as_str()
            .unwrap()
            .contains("the 1 open")
    );
    // The question is open again: the count was at none, so the third write from here is the one asked.
    question("asked");
    assert!(!asked(&session.outside(3)));
    assert!(!asked(&session.outside(4)));
    assert!(asked(&session.outside(5)));
}

#[test]
fn an_import_and_a_list_past_the_limit_are_not_read_and_bring_the_count_back_to_none() {
    let entries = |many: usize| ChangeList {
        entries: vec![
            Change::RecordChanged {
                record_type: "Requirement".into(),
                id: "req:scheduled".into(),
                properties: vec!["statement".into()],
            };
            many
        ],
        ..ChangeList::default()
    };
    for not_read in [
        Wrote::NotRead,
        Wrote::Changes(entries(graph::LIST_LIMIT + 1)),
    ] {
        let open = with_an_increment();
        let mut session = Session::on(&open);
        session.outside(0);
        session.outside(1);
        assert_eq!(
            session.after(&not_read, &Said::Nothing).unwrap(),
            json!({"epoch_id": "epoch:one", "name": "The first increment", "by": "worked_out",
                   "touched": null})
        );
        // The count went back to none: had it stood at two, the next write outside would have been asked.
        assert!(!asked(&session.outside(2)));
        assert!(!asked(&session.outside(3)));
        assert!(asked(&session.outside(4)));
    }
    // A list of exactly the limit is read.
    let open = with_an_increment();
    let mut session = Session::on(&open);
    assert_eq!(
        session
            .after(&Wrote::Changes(entries(graph::LIST_LIMIT)), &Said::Nothing)
            .unwrap()["touched"],
        true
    );
}

// =================================================================================================================
// What the session takes from `working_on`
// =================================================================================================================

/// The increment a reply names and how it came to be the one: `epoch_id` and `by`.
fn named(field: &Value) -> (&str, &str) {
    (
        field["epoch_id"].as_str().unwrap_or(""),
        field["by"].as_str().unwrap_or(""),
    )
}

#[test]
fn working_on_is_taken_for_the_sessions_later_writes_until_it_is_cleared() {
    let open = with_an_increment();
    plan_empty(&open, "epoch:two", 20);
    let mut session = Session::on(&open);
    // Nothing said, and a null: the design works it out.
    assert_eq!(named(&session.outside(0)), ("epoch:one", "worked_out"));
    assert_eq!(
        named(&session.outside_working_on(1, Value::Null)),
        ("epoch:one", "worked_out")
    );
    // An open increment, with spaces around its id: taken, though it holds no steps, and held for later writes
    // that say nothing.
    assert_eq!(
        session.outside_working_on(2, json!("  epoch:two ")),
        json!({"epoch_id": "epoch:two", "name": "The increment epoch:two", "by": "session", "touched": false})
    );
    assert_eq!(named(&session.outside(3)), ("epoch:two", "session"));
    assert_eq!(
        named(&session.outside_working_on(4, Value::Null)),
        ("epoch:two", "session")
    );
    // Another session on the same design holds nothing of it.
    assert_eq!(
        named(
            &Session::on(&open)
                .after(&Wrote::Nothing, &Said::Nothing)
                .unwrap()
        ),
        ("epoch:one", "worked_out")
    );
    // Saying another one moves the session to it.
    assert_eq!(
        named(&session.outside_working_on(5, json!("epoch:one"))),
        ("epoch:one", "session")
    );
    assert_eq!(named(&session.outside(6)), ("epoch:one", "session"));
    // Empty clears it, and so do spaces only: the current increment is worked out again from that call on.
    session.outside_working_on(7, json!("epoch:two"));
    assert_eq!(
        named(&session.outside_working_on(8, json!(""))),
        ("epoch:one", "worked_out")
    );
    assert_eq!(named(&session.outside(9)), ("epoch:one", "worked_out"));
    session.outside_working_on(10, json!("epoch:two"));
    assert_eq!(
        named(&session.outside_working_on(11, json!("   "))),
        ("epoch:one", "worked_out")
    );
}

#[test]
fn a_working_on_that_is_not_an_open_increment_is_not_taken_and_the_write_is_made() {
    let open = with_an_increment();
    plan_empty(&open, "epoch:two", 20);
    put(
        &open,
        "DesignEpoch",
        "epoch:done",
        &[("name", "Done"), ("status", "arrived")],
    );
    let mut session = Session::on(&open);
    for (n, wrong) in ["epoch:nowhere", "epoch:done", "req:scheduled"]
        .into_iter()
        .enumerate()
    {
        // With nothing said before, the current increment is worked out; the write is made as sent.
        let before = open.design().view().commit_number();
        let field = session.outside_working_on(n, json!(wrong));
        assert_ne!(open.design().view().commit_number(), before, "{wrong}");
        assert_eq!(named(&field), ("epoch:one", "worked_out"), "{wrong}");
        assert!(
            field["not_taken"].as_str().unwrap().contains(wrong),
            "{field}"
        );
        // Said once: the next reply holds nothing of it.
        assert!(
            session
                .after(&Wrote::Nothing, &Said::Nothing)
                .unwrap()
                .get("not_taken")
                .is_none()
        );
    }
    // With an increment said before, the session is as it was.
    session.outside_working_on(3, json!("epoch:two"));
    let field = session.outside_working_on(4, json!("epoch:nowhere"));
    assert_eq!(named(&field), ("epoch:two", "session"));
    assert!(field.get("not_taken").is_some() && field.get("no_longer").is_none());
    assert_eq!(named(&session.outside(5)), ("epoch:two", "session"));
    // A value that is neither text nor null is refused by the argument check, as for any argument, and a refused
    // call that names an open increment is not taken: the session is as it was.
    let refused = session
        .call("add_requirement", &{
            let mut args = apart(6);
            args[ARGUMENT] = json!(7);
            args
        })
        .expect_err("a number is not an id");
    assert!(refused.contains(ARGUMENT), "{refused}");
    let held = session.held.clone();
    session
        .call(
            "replace_text",
            &json!({"node_id": "req:none", "field": "statement", "new": "S", "working_on": "epoch:one"}),
        )
        .expect_err("no such record");
    assert_eq!(session.held, held);
    assert_eq!(named(&session.outside(6)), ("epoch:two", "session"));
}

#[test]
fn what_the_session_said_is_dropped_once_when_its_increment_stops_being_open() {
    let open = with_an_increment();
    plan_empty(&open, "epoch:two", 20);
    put(&open, "Contributor", "who:owner", &[("name", "Owner")]);
    let mut session = Session::on(&open);
    session.outside_working_on(0, json!("epoch:two"));
    // Another session closes it. The next reply of this one says so, once, and works the increment out.
    Session::on(&open).write(
        "close_increment",
        json!({"epoch_id": "epoch:two", "how": "deferred", "approver": "who:owner"}),
    );
    let field = session.outside(1);
    assert_eq!(named(&field), ("epoch:one", "worked_out"));
    assert!(
        field["no_longer"]
            .as_str()
            .unwrap()
            .contains("reads `deferred` now")
    );
    let field = session.outside(2);
    assert_eq!(named(&field), ("epoch:one", "worked_out"));
    assert!(field.get("no_longer").is_none(), "{field}");
    // A check-only call's reply says it too, and the session drops it then.
    plan_empty(&open, "epoch:three", 30);
    session.outside_working_on(3, json!("epoch:three"));
    Session::on(&open).write(
        "close_increment",
        json!({"epoch_id": "epoch:three", "how": "dropped", "reason": "It is no longer meant.",
               "approver": "who:owner"}),
    );
    let field = session.after(&Wrote::Nothing, &Said::Nothing).unwrap();
    assert!(
        field["no_longer"]
            .as_str()
            .unwrap()
            .contains("reads `dropped` now")
    );
    assert!(session.outside(4).get("no_longer").is_none());
    // Saying an open one on the call that finds the old one closed: the new one is taken, and nothing is said of
    // the old one, which was not the one to go by.
    plan_empty(&open, "epoch:four", 40);
    plan_empty(&open, "epoch:five", 50);
    session.outside_working_on(5, json!("epoch:four"));
    Session::on(&open).write(
        "close_increment",
        json!({"epoch_id": "epoch:four", "how": "deferred", "approver": "who:owner"}),
    );
    let field = session.outside_working_on(6, json!("epoch:five"));
    assert_eq!(named(&field), ("epoch:five", "session"));
    assert!(field.get("no_longer").is_none(), "{field}");
}

#[test]
fn a_design_with_no_open_increment_holds_no_field_and_nothing_is_counted() {
    let open = fresh();
    let mut session = Session::on(&open);
    for n in 0..4 {
        assert_eq!(session.outside(n), Value::Null, "write {n}");
    }
    // Epochs that arrived or were closed are not increments to work on.
    put(
        &open,
        "DesignEpoch",
        "epoch:done",
        &[("name", "Done"), ("status", "arrived")],
    );
    put(
        &open,
        "DesignEpoch",
        "epoch:put-off",
        &[("name", "Put off"), ("status", "deferred")],
    );
    for n in 4..8 {
        assert_eq!(session.outside(n), Value::Null, "write {n}");
    }
    assert_eq!(
        session.after(&Wrote::NotRead, &Said::Nothing),
        None,
        "an import"
    );
    assert_eq!(session.after(&Wrote::Nothing, &Said::Clear), None);
    assert_eq!(
        session.held,
        Held::default(),
        "nothing was said and nothing counted"
    );
    // The first increment planned is the first reply to hold the field, and nothing was counted before it.
    let planned = session.write(
        "plan_epoch",
        json!({"id": "epoch:one", "name": "One", "epoch_type": "milestone", "sequence": 1,
               "steps": [{"item_id": APART[0].0}]}),
    );
    assert_eq!(
        planned,
        json!({"epoch_id": "epoch:one", "name": "One", "by": "worked_out", "touched": true})
    );
    assert!(!asked(&session.outside(8)));
    assert!(!asked(&session.outside(9)));
    assert!(asked(&session.outside(10)));
}

#[test]
fn a_reading_that_fails_is_said_in_the_field_and_the_session_is_left_as_it_was() {
    // What a session holds after it said an increment and wrote twice outside it.
    let open = with_an_increment();
    let mut session = Session::on(&open);
    session.outside_working_on(0, json!("epoch:one"));
    session.outside(1);
    let held = session.held.clone();
    assert_ne!(held, Held::default());
    // The first reading fails, and then the reading of an increment's plan.
    let planned = graph::props! {"name" => "One", "status" => "planned"};
    for failing in [
        StandInReader::new().failing(ReadKind::RecordsByProperty, None, "the index is gone"),
        StandInReader::new()
            .with_record("DesignEpoch", "epoch:one", planned)
            .failing(ReadKind::LinksIn, None, "the plan is gone"),
    ] {
        for wrote in [Wrote::Nothing, Wrote::NotRead] {
            let (field, after) = after_a_write::<tools::AsItRuns>(
                &failing,
                None,
                CHANGE,
                &wrote,
                &Said::Clear,
                &held,
            );
            let field = field.expect("the failure is said");
            assert_eq!(
                field.keys().collect::<Vec<_>>(),
                ["not_read", "touched"],
                "{field:?}"
            );
            assert_eq!(field["touched"], Value::Null);
            assert!(field["not_read"].as_str().unwrap().ends_with(" is gone."));
            assert_eq!(after, held, "the session is as it was");
        }
    }
}

// =================================================================================================================
// What a write touches, and the line, on a design the tools wrote
// =================================================================================================================

#[test]
fn a_write_is_read_by_what_its_list_of_changes_names() {
    let open = with_an_increment();
    plan_empty(&open, "epoch:two", 20);
    let mut session = Session::on(&open);
    let touched = |field: &Value| {
        // The increment worked out is named while the other holds no step, and from then on where the write touched it.
        let expected = match field.get("none_because") {
            None => ("epoch:one", "worked_out"),
            Some(_) => {
                assert_eq!(field["touched"], false, "{field}");
                ("", "")
            }
        };
        assert_eq!(named(field), expected, "{field}");
        (
            field["touched"].clone(),
            field.get("also_touched").cloned().unwrap_or(Value::Null),
        )
    };
    let one = (json!(true), Value::Null);
    let neither = (json!(false), Value::Null);
    // A capability that satisfies the scheduled requirement: the link it draws ends at the scheduled record.
    let capability = session.write(
        "add_capability",
        json!({"id": "cap:stamps", "name": "Stamps a letter",
               "description": "Puts a stamp on each letter as it leaves.", "satisfies": "req:scheduled"}),
    );
    assert_eq!(touched(&capability), one);
    // Its own words changed later: a capability that satisfies a scheduled requirement.
    let reworded = session.write(
        "replace_text",
        json!({"node_id": "cap:stamps", "field": "description",
               "new": "Puts a stamp on each letter before it leaves."}),
    );
    assert_eq!(touched(&reworded), one);
    // A file is outside every increment until it realizes that capability; from then on a change to the file
    // touches the increment.
    let file = session.write(
        "add_artifact",
        json!({"id": "art:stamper", "name": "The stamper", "location": "src/stamper.rs",
               "artifact_type": "code"}),
    );
    assert_eq!(touched(&file), neither);
    let realizes = session.write(
        "realizes",
        json!({"artifact_id": "art:stamper", "target_id": "cap:stamps"}),
    );
    assert_eq!(touched(&realizes), one);
    let file_changed = session.write(
        "replace_text",
        json!({"node_id": "art:stamper", "field": "name", "new": "The letter stamper"}),
    );
    assert_eq!(touched(&file_changed), one);
    // A check that verifies the capability.
    let check = session.write(
        "add_verification",
        json!({"id": "ver:stamps", "name": "A letter leaves stamped", "method": "test",
               "verifies": [{"target_id": "cap:stamps"}]}),
    );
    assert_eq!(touched(&check), one);
    // A step added to the other open increment touches that one, and not the current one.
    session.outside(0);
    let other = session.write(
        "plan_epoch",
        json!({"id": "epoch:two", "steps": [{"item_id": APART[0].0}]}),
    );
    assert_eq!(touched(&other), (json!(false), json!(["epoch:two"])));
    assert_eq!(other["none_because"], NOT_SAID_WHICH);
    // A link between an item of each touches both.
    let both = session.write(
        "create_edge",
        json!({"edge_type": "DEPENDS_ON", "from_id": APART[0].0, "to_id": "req:scheduled"}),
    );
    assert_eq!(touched(&both), (json!(true), json!(["epoch:two"])));
    // Taking an item off an increment's schedule touches that increment: the link taken off ends at its record.
    // The tools take one off only once the plan is on record, so the list is the one such a write commits.
    let taken_off = session
        .after(
            &Wrote::Changes(ChangeList {
                entries: vec![Change::LinkDeleted {
                    link_type: "SCHEDULED_FOR".into(),
                    from: APART[0].0.into(),
                    to: "epoch:two".into(),
                }],
                ..ChangeList::default()
            }),
            &Said::Nothing,
        )
        .unwrap();
    assert_eq!(touched(&taken_off), (json!(false), json!(["epoch:two"])));
    // A record that is scheduled nowhere and delivers nothing touches nothing, whatever is done to it.
    session.outside(1);
    let after = session.write(
        "replace_text",
        json!({"node_id": APART[1].0, "field": "statement", "new": "The gauge reports rainfall each hour."}),
    );
    assert_eq!(touched(&after), neither);
}

#[test]
fn the_line_is_precedes_then_sequence_then_the_order_of_making_on_a_design_the_tools_wrote() {
    let open = fresh();
    let mut setup = Session::on(&open);
    setup.outside(0);
    setup.outside(1);
    // Two increments with the same `sequence`, each with a step. The one whose id sorts last is made first.
    setup.write(
        "plan_epoch",
        json!({"id": "epoch:z-made-first", "name": "Made first", "epoch_type": "milestone", "sequence": 5,
               "steps": [{"item_id": APART[0].0}]}),
    );
    setup.write(
        "plan_epoch",
        json!({"id": "epoch:a-made-later", "name": "Made later", "epoch_type": "milestone", "sequence": 5,
               "steps": [{"item_id": APART[1].0}]}),
    );
    assert_eq!(
        worked_out(&open),
        "epoch:z-made-first",
        "by the order of making"
    );
    // The lower `sequence` goes first, whichever was made first.
    setup.write(
        "plan_epoch",
        json!({"id": "epoch:a-made-later", "sequence": 4}),
    );
    assert_eq!(worked_out(&open), "epoch:a-made-later", "by `sequence`");
    // A PRECEDES link from the other puts that one first, against `sequence`: the increment made last week that
    // comes before the one made a month ago is the other way round here, and is held on a stand-in in `checks`.
    setup.write(
        "create_edge",
        json!({"edge_type": "PRECEDES", "from_id": "epoch:z-made-first", "to_id": "epoch:a-made-later"}),
    );
    assert_eq!(worked_out(&open), "epoch:z-made-first", "by PRECEDES");
    // PRECEDES drawn the other way too is a circle: the two stand by `sequence` again, and no write fails.
    let circle = setup.write(
        "create_edge",
        json!({"edge_type": "PRECEDES", "from_id": "epoch:a-made-later", "to_id": "epoch:z-made-first"}),
    );
    assert_eq!(circle["epoch_id"], "epoch:a-made-later", "{circle}");
    assert_eq!(worked_out(&open), "epoch:a-made-later", "a circle");
}

// =================================================================================================================
// A recorded change: `change_touches` and `change_in_none`
// =================================================================================================================

/// The one line, as the owner's requirement has it.
const IN_NONE: &str = "This change is in no open increment.";

/// Why no increment is named, on a design with two open ones and nothing that says which.
const NOT_SAID_WHICH: &str = "No increment is named, because 2 are open and nothing says which one this session is on: \
                              say it with `working_on`.";

/// A change recorded with `add_change_event`: its id and the records it changed.
fn change(id: &str, affected: &[&str]) -> Value {
    let affected: Vec<Value> = affected
        .iter()
        .map(|node_id| json!({"node_id": node_id}))
        .collect();
    json!({"id": id, "name": format!("The change {id}"), "change_type": "refactor",
           "detected_at": "2026-12-16", "affected": affected})
}

/// The two members of a reply's `increment`, null for one it does not hold.
fn members(field: &Value) -> (Value, Value) {
    (
        field.get("change_touches").cloned().unwrap_or(Value::Null),
        field.get("change_in_none").cloned().unwrap_or(Value::Null),
    )
}

/// `with_an_increment()` and a second open increment, `epoch:two`, that holds one step: the requirement
/// `APART[0]`. `epoch:one` has the lower `sequence`, so it is the first in the line; nothing says which of the two a
/// session is on.
fn with_two_increments() -> Assembled {
    let open = with_an_increment();
    let mut setup = Session::on(&open);
    setup.outside(0);
    setup.write(
        "plan_epoch",
        json!({"id": "epoch:two", "name": "The second increment", "epoch_type": "milestone", "sequence": 20,
               "steps": [{"item_id": APART[0].0}]}),
    );
    open
}

fn one() -> Value {
    json!({"epoch_id": "epoch:one", "name": "The first increment"})
}

fn two() -> Value {
    json!({"epoch_id": "epoch:two", "name": "The second increment"})
}

#[test]
fn a_recorded_change_names_every_open_increment_it_touches_or_says_it_is_in_none() {
    let open = with_two_increments();
    let mut session = Session::on(&open);
    session.outside(1);
    // The current increment: the change names its one step.
    assert_eq!(
        session.write(CHANGE, change("chg:current", &["req:scheduled"])),
        json!({"epoch_id": "epoch:one", "name": "The first increment", "by": "worked_out", "touched": true,
               "change_touches": [one()]})
    );
    // Another open one: the first in the line has nothing to do with the write and is not named, and the list names the
    // one that has.
    assert_eq!(
        session.write(CHANGE, change("chg:other", &[APART[0].0])),
        json!({"touched": false, "also_touched": ["epoch:two"], "change_touches": [two()],
               "none_because": NOT_SAID_WHICH})
    );
    // Two: the current one included, in order of id.
    assert_eq!(
        session.write(CHANGE, change("chg:both", &[APART[0].0, "req:scheduled"])),
        json!({"epoch_id": "epoch:one", "name": "The first increment", "by": "worked_out", "touched": true,
               "also_touched": ["epoch:two"], "change_touches": [one(), two()]})
    );
    // None: a record scheduled nowhere, and a change that names no record at all. The list is there and empty, and
    // the line is the whole of what is said.
    for (id, affected) in [("chg:apart", &[APART[1].0][..]), ("chg:bare", &[][..])] {
        assert_eq!(
            session.write(CHANGE, change(id, affected)),
            json!({"touched": false, "change_touches": [], "change_in_none": IN_NONE,
                   "none_because": NOT_SAID_WHICH}),
            "{id}"
        );
    }
    // A change in no open increment is a write outside like any other: the third in a row is asked, and holds the
    // line too.
    let third = session.write(CHANGE, change("chg:third", &[APART[1].0]));
    assert!(asked(&third), "{third}");
    assert_eq!(members(&third), (json!([]), json!(IN_NONE)));
    // The session said the other increment: it is current, and the list still names every one the change touches.
    let mut said = change("chg:said", &["req:scheduled"]);
    said[ARGUMENT] = json!("epoch:two");
    assert_eq!(
        session.write(CHANGE, said),
        json!({"epoch_id": "epoch:two", "name": "The second increment", "by": "session", "touched": false,
               "also_touched": ["epoch:one"], "change_touches": [one()]})
    );
}

/// With several increments open, a write that has nothing to do with any names none: not the oldest, which it would be
/// told of on every write. One that touches the first is told of it, and so is one whose session said which it is on,
/// or whose design draws one before all the others.
#[test]
fn an_unrelated_open_increment_is_never_named_as_the_current_one() {
    let open = with_two_increments();
    let mut session = Session::on(&open);
    let unnamed = json!({"touched": false, "none_because": NOT_SAID_WHICH});
    for n in 1..3 {
        assert_eq!(session.outside(n), unnamed, "write {n}");
    }
    let third = session.outside(3);
    let ask = third["ask"].as_str().unwrap();
    assert!(!ask.contains("epoch:"), "{ask}");
    assert_eq!(session.outside(4), unnamed, "asked once");
    // A call that wrote nothing, and an import, whose changes are not read, name none either.
    let nothing = session.after(&Wrote::Nothing, &Said::Nothing).unwrap();
    assert_eq!(nothing, unnamed);
    let import = session.after(&Wrote::NotRead, &Said::Nothing).unwrap();
    assert_eq!(
        import,
        json!({"touched": null, "none_because": NOT_SAID_WHICH})
    );

    let touching = session.write(
        "replace_text",
        json!({"node_id": "req:scheduled", "field": "statement", "new": "Every letter is stamped and dated."}),
    );
    assert_eq!(named(&touching), ("epoch:one", "worked_out"));
    assert_eq!(touching["touched"], true);

    let said = session.outside_working_on(5, json!("epoch:two"));
    assert_eq!(named(&said), ("epoch:two", "session"));
    assert_eq!(named(&session.outside(6)), ("epoch:two", "session"));

    // The owner draws the two in order: the design says which comes first.
    let mut other = Session::on(&open);
    other.write(
        "create_edge",
        json!({"edge_type": "PRECEDES", "from_id": "epoch:one", "to_id": "epoch:two"}),
    );
    assert_eq!(named(&other.outside(7)), ("epoch:one", "worked_out"));
}

#[test]
fn an_increment_a_change_touches_is_named_with_its_name_cut_as_the_fields_own_is() {
    let open = fresh();
    let mut session = Session::on(&open);
    session.outside(0);
    let long =
        "An increment whose name runs on well past the seventy-six characters a name is shown in";
    assert!(long.chars().count() > 76);
    let planned = session.write(
        "plan_epoch",
        json!({"id": "epoch:long", "name": long, "epoch_type": "milestone", "sequence": 1,
               "steps": [{"item_id": APART[0].0}]}),
    );
    assert_eq!(planned["name_cut"], true, "{planned}");
    let field = session.write(CHANGE, change("chg:long", &[APART[0].0]));
    assert_eq!(
        field["change_touches"],
        json!([{"epoch_id": "epoch:long", "name": planned["name"], "name_cut": true}])
    );
    assert_ne!(planned["name"], long);
}

#[test]
fn a_change_that_names_a_file_that_realizes_a_scheduled_function_touches_its_increment() {
    let open = fresh();
    let mut session = Session::on(&open);
    session.write(
        "add_capability",
        json!({"id": "cap:stamps", "name": "Stamps a letter",
               "description": "Puts a stamp on each letter as it leaves."}),
    );
    session.write(
        "plan_epoch",
        json!({"id": "epoch:one", "name": "The first increment", "epoch_type": "milestone", "sequence": 10,
               "steps": [{"item_id": "cap:stamps"}]}),
    );
    for (id, location) in [
        ("art:stamper", "src/stamper.rs"),
        ("art:readme", "README.md"),
    ] {
        session.write(
            "add_artifact",
            json!({"id": id, "name": location, "location": location, "checksum": "aa"}),
        );
    }
    session.write(
        "realizes",
        json!({"artifact_id": "art:stamper", "target_id": "cap:stamps"}),
    );
    let touches = json!({"epoch_id": "epoch:one", "name": "The first increment", "by": "worked_out",
                         "touched": true,
                         "change_touches": [{"epoch_id": "epoch:one", "name": "The first increment"}]});
    // The scheduled function itself, and the file that realizes it.
    assert_eq!(
        session.write(CHANGE, change("chg:function", &["cap:stamps"])),
        touches
    );
    assert_eq!(
        session.write(CHANGE, change("chg:file", &["art:stamper"])),
        touches
    );
    // The file named only by the checksum the change accepts: the change is drawn CHANGED to it all the same.
    let mut accepted = change("chg:accepted", &[]);
    accepted["checksums"] = json!([{"artifact_id": "art:stamper", "checksum": "bb"}]);
    assert_eq!(session.write(CHANGE, accepted), touches);
    // A file that realizes nothing scheduled is in no open increment.
    assert_eq!(
        members(&session.write(CHANGE, change("chg:readme", &["art:readme"]))),
        (json!([]), json!(IN_NONE))
    );
}

#[test]
fn a_revise_of_a_recorded_change_is_read_as_the_change_it_is() {
    let open = with_two_increments();
    let mut session = Session::on(&open);
    let touches_one = json!({"epoch_id": "epoch:one", "name": "The first increment", "by": "worked_out",
                             "touched": true, "change_touches": [one()]});
    assert_eq!(
        session.write(CHANGE, change("chg:fix", &["req:scheduled"])),
        touches_one
    );
    session.outside(1);
    session.outside(2);
    // A revise that sends only the rationale writes the event's record and no link. It is read as touching the
    // increment the change is in, where the list alone read it as a write outside: `touched` is true, the list
    // names the increment, and the count is back at none, so this third write is not asked and neither are the
    // next two.
    let before = open.design().view().commit_number();
    let revised = session.write(
        CHANGE,
        json!({"id": "chg:fix", "rationale": "The stamp was missing on letters sent abroad."}),
    );
    assert_ne!(open.design().view().commit_number(), before);
    assert_eq!(revised, touches_one);
    assert!(!asked(&session.outside(3)));
    assert!(!asked(&session.outside(4)));
    assert!(asked(&session.outside(5)));
    // What such a revise commits, handed as its list: the event's record alone. The reading follows the event.
    let the_event_alone = Wrote::Changes(ChangeList {
        entries: vec![Change::RecordChanged {
            record_type: "ChangeEvent".into(),
            id: "chg:fix".into(),
            properties: vec!["rationale".into()],
        }],
        ..ChangeList::default()
    });
    assert_eq!(
        session
            .after_tool(CHANGE, &the_event_alone, &Said::Nothing)
            .unwrap(),
        touches_one
    );
    // Another tool that changes the event's record is read the same way for `touched`, and holds neither member.
    let reworded = session.write(
        "replace_text",
        json!({"node_id": "chg:fix", "field": "rationale",
               "new": "The stamp was missing on every letter sent abroad."}),
    );
    assert_eq!(
        reworded,
        json!({"epoch_id": "epoch:one", "name": "The first increment", "by": "worked_out", "touched": true})
    );
    // A revise that adds one record the change touched, of the other increment: the list names both increments,
    // not only the one the new record brings.
    let widened = session.write(
        CHANGE,
        json!({"id": "chg:fix", "affected": [{"node_id": APART[0].0}]}),
    );
    assert_eq!(
        widened,
        json!({"epoch_id": "epoch:one", "name": "The first increment", "by": "worked_out", "touched": true,
               "also_touched": ["epoch:two"], "change_touches": [one(), two()]})
    );
    // The same call again changes nothing: its commit holds no change, the field is the one any write that
    // changed nothing holds, and neither member is there.
    let before = open.design().view().commit_number();
    let again = session.write(
        CHANGE,
        json!({"id": "chg:fix", "affected": [{"node_id": APART[0].0}]}),
    );
    assert_eq!(open.design().view().commit_number(), before);
    assert_eq!(
        again,
        json!({"touched": false, "none_because": NOT_SAID_WHICH})
    );
    // A revise of a change that is in no open increment says so again.
    session.write(CHANGE, change("chg:apart", &[APART[1].0]));
    let apart = session.write(
        CHANGE,
        json!({"id": "chg:apart", "summary": "The gauge was read at the wrong hour."}),
    );
    assert_eq!(members(&apart), (json!([]), json!(IN_NONE)));
    assert_eq!(apart["touched"], false);
}

#[test]
fn neither_member_is_there_when_nothing_was_written_or_the_changes_were_not_read() {
    let open = with_an_increment();
    let mut session = Session::on(&open);
    session.write(CHANGE, change("chg:fix", &["req:scheduled"]));
    let entries = |many: usize| ChangeList {
        entries: vec![
            Change::RecordChanged {
                record_type: "ChangeEvent".into(),
                id: "chg:fix".into(),
                properties: vec!["summary".into()],
            };
            many
        ],
        ..ChangeList::default()
    };
    // Not read: `touched` is null, and nothing is said of the change.
    for not_read in [
        Wrote::NotRead,
        Wrote::Changes(entries(graph::LIST_LIMIT + 1)),
    ] {
        assert_eq!(
            session
                .after_tool(CHANGE, &not_read, &Said::Nothing)
                .unwrap(),
            json!({"epoch_id": "epoch:one", "name": "The first increment", "by": "worked_out",
                   "touched": null})
        );
    }
    // Nothing written: a discarded batch, and a commit that holds no change.
    for nothing in [Wrote::Nothing, Wrote::Changes(entries(0))] {
        assert_eq!(
            session
                .after_tool(CHANGE, &nothing, &Said::Nothing)
                .unwrap(),
            json!({"epoch_id": "epoch:one", "name": "The first increment", "by": "worked_out",
                   "touched": false})
        );
    }
    // A list of exactly the limit is read, and the members are there.
    let read = session
        .after_tool(
            CHANGE,
            &Wrote::Changes(entries(graph::LIST_LIMIT)),
            &Said::Nothing,
        )
        .unwrap();
    assert_eq!(read["touched"], true);
    assert_eq!(read["change_touches"][0]["epoch_id"], "epoch:one");
    // A reading that fails says so and nothing else.
    let failing =
        StandInReader::new().failing(ReadKind::RecordsByProperty, None, "the index is gone");
    let (field, _) = after_a_write::<tools::AsItRuns>(
        &failing,
        None,
        CHANGE,
        &Wrote::Changes(entries(1)),
        &Said::Nothing,
        &Held::default(),
    );
    assert_eq!(
        field.unwrap().keys().collect::<Vec<_>>(),
        ["not_read", "touched"]
    );
}

#[test]
fn no_other_tool_that_writes_holds_either_member_for_the_same_list_of_changes() {
    let open = with_an_increment();
    let mut setup = Session::on(&open);
    setup.outside(0);
    setup.write(CHANGE, change("chg:fix", &["req:scheduled"]));
    setup.write(CHANGE, change("chg:apart", &[APART[0].0]));
    let view = open.design().view();
    let mut others = 0;
    for (event, touches) in [("chg:fix", true), ("chg:apart", false)] {
        let wrote = Wrote::Changes(ChangeList {
            entries: vec![Change::RecordChanged {
                record_type: "ChangeEvent".into(),
                id: event.into(),
                properties: vec!["summary".into()],
            }],
            ..ChangeList::default()
        });
        let field_of = |tool: &str| {
            let (field, _) = after_a_write::<tools::AsItRuns>(
                &view,
                None,
                tool,
                &wrote,
                &Said::Nothing,
                &Held::default(),
            );
            field.expect("the design holds an open increment")
        };
        let mut of_the_change = field_of(CHANGE);
        assert_eq!(of_the_change["touched"], touches);
        assert!(of_the_change.remove("change_touches").is_some());
        assert_eq!(of_the_change.remove("change_in_none").is_none(), touches);
        for tool in served_tools() {
            let name = tool.entry.name.as_str();
            if tool.access() != Access::Writes || name == CHANGE {
                continue;
            }
            // The same field less the two members: what every write's reply holds, and nothing of the change.
            assert_eq!(field_of(name), of_the_change, "{name}");
            others += 1;
        }
    }
    assert_eq!(others, 2 * 52, "every other served tool that writes, twice");
}

#[test]
fn a_design_with_no_open_increment_answers_a_recorded_change_with_no_field() {
    let open = fresh();
    let mut session = Session::on(&open);
    session.outside(0);
    assert_eq!(
        session.write(CHANGE, change("chg:apart", &[APART[0].0])),
        Value::Null
    );
    assert_eq!(
        session.write(CHANGE, json!({"id": "chg:apart", "summary": "Said again."})),
        Value::Null
    );
    // The one reply that holds the field on such a design, because it has something to say of `working_on`: the
    // rule is the same there, and the line is true of a design with no open increment.
    let mut sent = change("chg:other", &[APART[0].0]);
    sent[ARGUMENT] = json!("epoch:nowhere");
    let field = session.write(CHANGE, sent);
    assert!(field.get("not_taken").is_some(), "{field}");
    assert_eq!(members(&field), (json!([]), json!(IN_NONE)));
    assert_eq!(field["touched"], false);
}
