//! What a write's reply says of a function it left built with no requirement behind it, with each write made as
//! the call path makes it: the argument check, the handler in a batch of its own that is committed on a reply, and
//! then the one function the call path's stage 12 asks, handed the commit's list of changes (interface 10, section
//! 11, "Every write: what `increment` says of a function built with no requirement"; detailed design 11, "A
//! function built with no requirement is named").
//!
//! reflow2 0.105.0 has no such member, so there is no answer of reflow2's to set these beside. What is held here is
//! flo2-core's own: the interface's worked example, read out of the document so that the two cannot come to differ;
//! the sentence, in the document's words; each served tool that can leave a function so; the writes that say
//! nothing; the first ten with the count; a design with no open increment, where no reply holds the member; and a
//! reading that fails, which is said as any failure of the stage is and refuses nothing.
//!
//! The stage itself, on every tool that writes and through the program, is held in
//! `crates/host/tests/the_current_increment.rs`; the reading alone, on stand-ins, in
//! `crates/checks/tests/a_function_built_with_no_requirement.rs`.

use std::path::PathBuf;
use std::time::Duration;

use graph::stand_in::StandInReader;
use graph::{
    Change, ChangeList, CommitNumber, Expect, Properties, ReadKind, Value as GraphValue,
    WriterFacts,
};
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::increment::{ARGUMENT, Held, Said, Wrote, after_a_write};
use tools::list::captured_entry;
use tools::served::{Files, Given, Handler, Session as Facts};
use tools::served_tool;
use tools::{assemble::Assembled, key_spaces, put_together};

/// The design's id the worked example shows.
const DESIGN: &str = "0123456789abcdef";

/// The member of a write's `increment` this file is about.
const MEMBER: &str = "built_with_no_requirement";

/// The heading of the member's part of interface 10.
const THE_PART: &str = "Every write: what `increment` says of a function built with no requirement";
const THE_EXAMPLE: &str = "**A worked example.**";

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
        Some((DESIGN.into(), "a built function".into())),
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

/// A link put directly, each end given with its type.
fn link(open: &Assembled, link_type: &str, from: (&str, &str), to: (&str, &str)) {
    let mut batch = open
        .design()
        .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
        .unwrap();
    batch
        .put_link(link_type, from.0, from.1, to.0, to.1, Properties::new())
        .unwrap();
    batch.commit().unwrap();
}

/// A function put directly, at this status, named after its id.
fn function(open: &Assembled, id: &str, status: &str) {
    put(
        open,
        "Capability",
        id,
        &[("name", id), ("description", id), ("status", status)],
    );
}

/// A requirement put directly, scheduled for nothing.
fn requirement(open: &Assembled, id: &str) {
    put(open, "Requirement", id, &[("name", id), ("statement", id)]);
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
            today: "2026-12-17".into(),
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
                let view = self.open.design().view();
                let (field, held) =
                    after_a_write::<tools::AsItRuns>(&view, None, tool, &wrote, &said, &self.held);
                self.held = held;
                Ok(field.map(Value::Object))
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

    /// The same, for a write whose reply must name these functions and no others, in this order: the ids the
    /// member names. None when the reply holds no member.
    fn names(&mut self, tool: &str, args: Value) -> Option<Vec<String>> {
        named(&self.write(tool, args))
    }
}

/// The ids a reply's `increment` names as built with no requirement, or none when it holds no such member. The
/// member is held to its shape on the way: the count is whole, and the line is there.
fn named(increment: &Value) -> Option<Vec<String>> {
    let member = increment.get(MEMBER)?;
    let items = member["items"].as_array().expect("the member lists items");
    let not_shown = member.get("not_shown").and_then(Value::as_u64).unwrap_or(0);
    assert_eq!(
        member["count"].as_u64().unwrap(),
        items.len() as u64 + not_shown,
        "{member}"
    );
    assert_eq!(member["line"], the_line(), "{member}");
    for item in items {
        assert_eq!(item["item_type"], "Capability", "{item}");
        assert!(
            matches!(item["status"].as_str(), Some("realized" | "verified")),
            "{item}"
        );
    }
    Some(
        items
            .iter()
            .map(|item| item["item_id"].as_str().unwrap().to_string())
            .collect(),
    )
}

fn ids(of: &[&str]) -> Option<Vec<String>> {
    Some(of.iter().map(|id| id.to_string()).collect())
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

/// The one sentence, as the document gives it.
fn the_line() -> String {
    let part = under(THE_PART);
    let given = blocks(&part, "text");
    assert_eq!(given.len(), 1, "the part gives one sentence");
    given[0].to_string()
}

/// The worked example: one session, each call a tool, its arguments and the `increment` its reply holds.
fn the_worked_example() -> Vec<(String, Value, Value)> {
    let part = under(THE_PART);
    let part = &part[part
        .find(THE_EXAMPLE)
        .expect("interface 10 gives a worked example")..];
    let given = blocks(part, "json");
    assert_eq!(given.len(), 1, "the worked example is one session");
    let calls: Value = serde_json::from_str(given[0])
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
    requirement(&open, "req:nothing-is-lost");
    let part = under("`plan_epoch`: the reply field `plan`");
    let part = &part[part.find(THE_EXAMPLE).unwrap()..];
    let planned: Value = serde_json::from_str(blocks(part, "json")[0]).unwrap();
    assert_eq!(
        Session::on(&open).write("plan_epoch", planned),
        json!({"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
               "touched": true})
    );
    open
}

#[test]
fn the_worked_example_of_the_interface_is_answered_field_for_field() {
    let calls = the_worked_example();
    assert_eq!(calls.len(), 5, "the worked example is five writes");
    let open = left_by_the_plan_example();
    let mut session = Session::on(&open);
    for (at, (tool, arguments, increment)) in calls.iter().enumerate() {
        assert_eq!(
            &session.write(tool, arguments.clone()),
            increment,
            "call {}, `{tool}`: flo2-core (left) and interface 10, section 11 (right)",
            at + 1
        );
    }
    // The example shows the member on the first and the fourth reply, and on no other.
    let with_the_member: Vec<usize> = calls
        .iter()
        .enumerate()
        .filter(|(_, (_, _, increment))| increment.get(MEMBER).is_some())
        .map(|(at, _)| at + 1)
        .collect();
    assert_eq!(with_the_member, [1, 4]);
}

/// The sentence is one line of about 300 to 350 characters, and each reply that holds the member holds it word for
/// word: `named` compares every member's `line` with the document's.
#[test]
fn the_line_is_the_one_sentence_the_interface_gives() {
    let line = the_line();
    assert!(!line.contains('\n'));
    let length = line.chars().count();
    assert!((300..=350).contains(&length), "{length} characters");
    let open = left_by_the_plan_example();
    let increment = Session::on(&open).write(
        "set_capability_status",
        json!({"capability_id": "cap:store-opens", "status": "realized"}),
    );
    assert_eq!(increment[MEMBER]["line"], line);
    assert_eq!(
        increment[MEMBER]["items"],
        json!([{"item_id": "cap:store-opens", "item_type": "Capability", "name": "cap:store-opens",
                "status": "realized"}])
    );
    assert_eq!(
        increment[MEMBER]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        ["count", "items", "line"]
    );
}

// =================================================================================================================
// Which writes say it
// =================================================================================================================

/// Each served tool that can mark a function built says it, whichever it is: the reading is of the list of changes.
#[test]
fn whichever_tool_marks_a_function_built_the_reply_names_it() {
    let open = left_by_the_plan_example();
    let mut session = Session::on(&open);
    // The typed tool, on a function that is a step of the increment.
    assert_eq!(
        session.names(
            "set_capability_status",
            json!({"capability_id": "cap:store-opens", "status": "realized"}),
        ),
        ids(&["cap:store-opens"])
    );
    // The tool that makes a function, with a status.
    assert_eq!(
        session.names(
            "add_capability",
            json!({"id": "cap:a-bell-is-rung", "name": "A bell is rung",
                   "description": "Rings the bell at noon on every weekday.", "status": "verified"}),
        ),
        ids(&["cap:a-bell-is-rung"])
    );
    // The generic write of one record.
    assert_eq!(
        session.names(
            "create_node",
            json!({"node_type": "Capability", "id": "cap:ink-is-dried",
                   "props": {"name": "Ink is dried", "description": "Dries printed ink in ten seconds.",
                             "status": "realized"}}),
        ),
        ids(&["cap:ink-is-dried"])
    );
    // The generic write of several: the two that are built are named, in order of id, and the planned one is not.
    assert_eq!(
        session.names(
            "create_nodes",
            json!({"nodes": [
                {"node_type": "Capability", "id": "cap:wool-is-spun",
                 "props": {"name": "Wool is spun", "description": "Spins a kilogram of fleece in a day.",
                           "status": "verified"}},
                {"node_type": "Capability", "id": "cap:tea-is-steeped",
                 "props": {"name": "Tea is steeped", "description": "Steeps black tea for four minutes.",
                           "status": "realized"}},
                {"node_type": "Capability", "id": "cap:snow-is-cleared",
                 "props": {"name": "Snow is cleared", "description": "Clears the path before seven."}}]}),
        ),
        ids(&["cap:tea-is-steeped", "cap:wool-is-spun"])
    );
    // The text edit, on `status`: the schema lets the value move from one allowed value to another.
    assert_eq!(
        session.write(
            "set_capability_status",
            json!({"capability_id": "cap:record-is-read", "status": "in_progress"}),
        )[MEMBER],
        Value::Null
    );
    assert_eq!(
        session.names(
            "replace_text",
            json!({"node_id": "cap:record-is-read", "field": "status", "old": "in_progress",
                   "new": "realized"}),
        ),
        ids(&["cap:record-is-read"])
    );
    // Marked built again, with still nothing behind it: named again.
    assert_eq!(
        session.names(
            "set_capability_status",
            json!({"capability_id": "cap:store-opens", "status": "verified"}),
        ),
        ids(&["cap:store-opens"])
    );
}

/// The write that takes the requirement out from behind a built function says it too: the last link deleted, the
/// requirement deleted, and the function replaced.
#[test]
fn the_write_that_takes_the_requirement_from_behind_a_built_function_names_it() {
    let open = left_by_the_plan_example();
    requirement(&open, "req:a-door-locks");
    requirement(&open, "req:rain-is-measured");
    for (id, status) in [
        ("cap:two-behind", "realized"),
        ("cap:one-behind", "verified"),
        ("cap:not-built", "in_progress"),
        ("cap:replaced", "realized"),
    ] {
        function(&open, id, status);
        link(
            &open,
            "SATISFIES",
            ("Capability", id),
            ("Requirement", "req:a-door-locks"),
        );
    }
    link(
        &open,
        "SATISFIES",
        ("Capability", "cap:two-behind"),
        ("Requirement", "req:rain-is-measured"),
    );
    let mut session = Session::on(&open);
    // One of two links deleted says nothing.
    assert_eq!(
        session.names(
            "delete_edge",
            json!({"edge_type": "SATISFIES", "from_id": "cap:two-behind", "to_id": "req:rain-is-measured"}),
        ),
        None
    );
    // A function replaced keeps its stored status and loses its links to the one that takes its place, which
    // does not withdraw it: the reply names the replaced function.
    assert_eq!(
        session.names(
            "add_capability",
            json!({"id": "cap:successor", "name": "A kite is flown",
                   "description": "Keeps a kite aloft in a light breeze.", "replaces": ["cap:replaced"]}),
        ),
        ids(&["cap:replaced"])
    );
    // The requirement deleted: every built function it alone stood behind is named, in order of id. The function
    // that is not built is not, and neither is the successor, which is not built.
    assert_eq!(
        session.names(
            "delete_node",
            json!({"node_type": "Requirement", "id": "req:a-door-locks"}),
        ),
        ids(&["cap:one-behind", "cap:two-behind"])
    );
}

/// A write that deletes a requirement many functions rest on names the first ten, in order of id, and counts the
/// rest.
#[test]
fn the_first_ten_are_named_and_the_rest_are_counted() {
    let open = left_by_the_plan_example();
    requirement(&open, "req:a-door-locks");
    for n in 0..12 {
        let id = format!("cap:many-{n:02}");
        function(&open, &id, "realized");
        link(
            &open,
            "SATISFIES",
            ("Capability", id.as_str()),
            ("Requirement", "req:a-door-locks"),
        );
    }
    let increment = Session::on(&open).write(
        "delete_node",
        json!({"node_type": "Requirement", "id": "req:a-door-locks"}),
    );
    let member = &increment[MEMBER];
    assert_eq!(member["count"], 12);
    assert_eq!(member["not_shown"], 2);
    let shown: Vec<String> = (0..10).map(|n| format!("cap:many-{n:02}")).collect();
    assert_eq!(named(&increment), Some(shown));
}

/// The writes that say nothing: a function with a requirement behind it, one that is not built, and a later write
/// that changes nothing the reading reads of a function already named.
#[test]
fn a_write_that_leaves_no_function_so_says_nothing() {
    let open = left_by_the_plan_example();
    let mut session = Session::on(&open);
    // Made built in the call that draws its link.
    assert_eq!(
        session.names(
            "add_capability",
            json!({"id": "cap:a-write-is-flushed", "name": "A write is flushed",
                   "description": "Flushes each write to disk before the call is answered.",
                   "status": "realized", "satisfies": "req:nothing-is-lost"}),
        ),
        None
    );
    // Marked built with the requirement already behind it.
    assert_eq!(
        session.names(
            "set_capability_status",
            json!({"capability_id": "cap:a-write-is-flushed", "status": "verified"}),
        ),
        None
    );
    // Not built: made with no status, and moved to `in_progress`.
    assert_eq!(
        session.names(
            "add_capability",
            json!({"id": "cap:a-list-is-paged", "name": "A list is paged",
                   "description": "Answers a long list a page at a time."}),
        ),
        None
    );
    assert_eq!(
        session.names(
            "set_capability_status",
            json!({"capability_id": "cap:a-list-is-paged", "status": "in_progress"}),
        ),
        None
    );
    // Named once, by the write that marks it.
    assert_eq!(
        session.names(
            "set_capability_status",
            json!({"capability_id": "cap:a-list-is-paged", "status": "realized"}),
        ),
        ids(&["cap:a-list-is-paged"])
    );
    // The same status sent again moves no status, so the list of changes shows none and nothing is said.
    assert_eq!(
        session.names(
            "set_capability_status",
            json!({"capability_id": "cap:a-list-is-paged", "status": "realized"}),
        ),
        None
    );
    // Its description edited, a link drawn from it to another record, and a requirement written beside it: none
    // changes what the reading reads of it, and nothing is said.
    assert_eq!(
        session.names(
            "replace_text",
            json!({"node_id": "cap:a-list-is-paged", "field": "description", "old": "a page at a time",
                   "new": "fifty rows at a time"}),
        ),
        None
    );
    assert_eq!(
        session.names(
            "create_edge",
            json!({"edge_type": "DEPENDS_ON", "from_id": "cap:a-list-is-paged",
                   "to_id": "cap:a-write-is-flushed"}),
        ),
        None
    );
    assert_eq!(
        session.names(
            "add_requirement",
            json!({"id": "req:a-gate-swings", "name": "A gate swings",
                   "statement": "The gate opens outward through ninety degrees."}),
        ),
        None
    );
    // The link drawn: nothing is said, by that write or by the next that marks the function.
    assert_eq!(
        session.names(
            "draw_edges",
            json!({"edges": [{"tool": "satisfies",
                              "arguments": {"from_id": "cap:a-list-is-paged", "to_id": "req:a-gate-swings"}}]}),
        ),
        None
    );
    assert_eq!(
        session.names(
            "set_capability_status",
            json!({"capability_id": "cap:a-list-is-paged", "status": "verified"}),
        ),
        None
    );
}

// =================================================================================================================
// What the design says to leave alone, and the write that takes that back
// =================================================================================================================

#[test]
fn a_withdrawn_function_is_not_named_until_the_withdrawal_is_taken_back() {
    let open = left_by_the_plan_example();
    function(&open, "cap:a-lamp-dims", "in_progress");
    put(
        &open,
        "Decision",
        "dec:the-lamp-goes",
        &[
            ("name", "The lamp goes"),
            ("decision", "The lamp is taken out of the design."),
            ("status", "accepted"),
        ],
    );
    link(
        &open,
        "OBSOLETES",
        ("Decision", "dec:the-lamp-goes"),
        ("Capability", "cap:a-lamp-dims"),
    );
    let mut session = Session::on(&open);
    assert_eq!(
        session.names(
            "set_capability_status",
            json!({"capability_id": "cap:a-lamp-dims", "status": "realized"}),
        ),
        None
    );
    assert_eq!(
        session.names(
            "delete_edge",
            json!({"edge_type": "OBSOLETES", "from_id": "dec:the-lamp-goes", "to_id": "cap:a-lamp-dims"}),
        ),
        ids(&["cap:a-lamp-dims"])
    );
}

#[test]
fn a_function_under_an_open_deferral_is_not_named_until_the_deferral_ends() {
    let open = left_by_the_plan_example();
    function(&open, "cap:a-boat-floats", "in_progress");
    put(
        &open,
        "TemporalFact",
        "fact:the-boat-is-explained-later",
        &[
            ("name", "The boat is explained later"),
            ("subject_id", "cap:a-boat-floats"),
            ("fact_type", "deferred_derivation"),
            ("statement", "Why the boat is here is recovered later."),
        ],
    );
    let mut session = Session::on(&open);
    assert_eq!(
        session.names(
            "set_capability_status",
            json!({"capability_id": "cap:a-boat-floats", "status": "realized"}),
        ),
        None
    );
    // The marker deleted: the link the store keeps from the function to it goes with it, and is in the list.
    assert_eq!(
        session.names(
            "delete_node",
            json!({"node_type": "TemporalFact", "id": "fact:the-boat-is-explained-later"}),
        ),
        ids(&["cap:a-boat-floats"])
    );
}

#[test]
fn a_function_whose_finding_is_acknowledged_is_not_named_until_that_is_taken_back() {
    let open = left_by_the_plan_example();
    function(&open, "cap:honey-is-jarred", "in_progress");
    // The finding as `detect_gaps` gives it, and its acknowledgement by the served tool.
    let found =
        tools::on_checks::findings::<tools::AsItRuns>(&open.design().view(), open.views()).unwrap();
    let finding = found
        .open
        .iter()
        .find(|f| {
            f.gap_source == checks::FindingName::UnmotivatedCapability
                && f.affected_ids == ["cap:honey-is-jarred".to_string()]
        })
        .expect("the gap lists the function");
    let mut session = Session::on(&open);
    session.write(
        "acknowledge_gaps",
        json!({"gaps": [{"gap_id": finding.id, "affected_ids": ["cap:honey-is-jarred"],
                         "reason": "The jars are filled by hand, and no need is recorded for it."}]}),
    );
    assert_eq!(
        session.names(
            "set_capability_status",
            json!({"capability_id": "cap:honey-is-jarred", "status": "realized"}),
        ),
        None
    );
    // The acknowledging decision deleted: its governing link is deleted before it, and is in the list.
    let acknowledged_by = format!(
        "decision:ack:{}",
        finding.id.strip_prefix("gap:").expect("a finding's id")
    );
    assert_eq!(
        session.names(
            "delete_node",
            json!({"node_type": "Decision", "id": acknowledged_by}),
        ),
        ids(&["cap:honey-is-jarred"])
    );
}

// =================================================================================================================
// A design with no open increment, and a reading that fails
// =================================================================================================================

/// On a design with no open increment no reply holds the field, so none holds the member: each of the writes that
/// names a function on a design with an open increment is answered with no `increment` at all here. And the reply
/// that holds `increment` only to say that what was sent is no open increment holds no member either.
#[test]
fn on_a_design_with_no_open_increment_no_reply_holds_the_member() {
    let open = fresh();
    requirement(&open, "req:a-door-locks");
    function(&open, "cap:behind", "realized");
    link(
        &open,
        "SATISFIES",
        ("Capability", "cap:behind"),
        ("Requirement", "req:a-door-locks"),
    );
    function(&open, "cap:under-way", "in_progress");
    let mut session = Session::on(&open);
    for (tool, arguments) in [
        (
            "add_capability",
            json!({"id": "cap:a-bell-is-rung", "name": "A bell is rung",
                   "description": "Rings the bell at noon on every weekday.", "status": "realized"}),
        ),
        (
            "set_capability_status",
            json!({"capability_id": "cap:a-bell-is-rung", "status": "verified"}),
        ),
        (
            "create_node",
            json!({"node_type": "Capability", "id": "cap:ink-is-dried",
                   "props": {"name": "Ink is dried", "description": "Dries printed ink in ten seconds.",
                             "status": "realized"}}),
        ),
        (
            "create_nodes",
            json!({"nodes": [{"node_type": "Capability", "id": "cap:wool-is-spun",
                              "props": {"name": "Wool is spun",
                                        "description": "Spins a kilogram of fleece in a day.",
                                        "status": "verified"}}]}),
        ),
        (
            "replace_text",
            json!({"node_id": "cap:under-way", "field": "status", "old": "in_progress", "new": "realized"}),
        ),
        (
            "delete_edge",
            json!({"edge_type": "SATISFIES", "from_id": "cap:behind", "to_id": "req:a-door-locks"}),
        ),
        (
            "delete_node",
            json!({"node_type": "Requirement", "id": "req:a-door-locks"}),
        ),
    ] {
        assert_eq!(
            session.write(tool, arguments),
            Value::Null,
            "`{tool}` on a design with no open increment"
        );
    }
    // What was sent with `working_on` is no open increment: the field says so, and holds no member.
    let increment = session.write(
        "set_capability_status",
        json!({"capability_id": "cap:a-bell-is-rung", "status": "realized", "working_on": "epoch:nowhere"}),
    );
    assert!(increment.get("not_taken").is_some(), "{increment}");
    assert_eq!(increment.get(MEMBER), None, "{increment}");
}

/// A write whose list of changes is not read says nothing of a function: `touched` is null, and the member is not
/// there.
#[test]
fn a_write_whose_changes_are_not_read_says_nothing() {
    let open = left_by_the_plan_example();
    function(&open, "cap:a-clock-chimes", "realized");
    let view = open.design().view();
    for wrote in [Wrote::Nothing, Wrote::NotRead] {
        let (field, _) = after_a_write::<tools::AsItRuns>(
            &view,
            None,
            "import_graph",
            &wrote,
            &Said::Nothing,
            &Held::default(),
        );
        let field = Value::Object(field.expect("the design holds an open increment"));
        assert_eq!(field.get(MEMBER), None, "{field}");
    }
}

/// A reading that fails is said in the field's `not_read`, in the words every failure of the stage is said in; the
/// write was made before the stage read anything, and stands.
#[test]
fn a_reading_that_fails_is_said_in_not_read_and_refuses_nothing() {
    let design = || {
        StandInReader::new()
            .with_record(
                "DesignEpoch",
                "epoch:one",
                graph::props! {"name" => "One", "status" => "planned"},
            )
            .with_record(
                "Capability",
                "cap:a-clock-chimes",
                graph::props! {"name" => "A clock chimes", "status" => "realized"},
            )
    };
    let wrote = Wrote::Changes(ChangeList {
        before: CommitNumber::new(1),
        after: CommitNumber::new(2),
        entries: vec![Change::RecordChanged {
            record_type: "Capability".into(),
            id: "cap:a-clock-chimes".into(),
            properties: vec!["status".into()],
        }],
    });
    // The reader as it stands: the member names the function.
    let whole = design();
    let (field, _) = after_a_write::<tools::AsItRuns>(
        &whole,
        None,
        "set_capability_status",
        &wrote,
        &Said::Nothing,
        &Held::default(),
    );
    let field = Value::Object(field.expect("the design holds an open increment"));
    assert_eq!(named(&field), ids(&["cap:a-clock-chimes"]));
    // The same reader with the one ask of the index only this reading makes, failing.
    let failing = design().failing(
        ReadKind::RecordsByProperty,
        Some("TemporalFact"),
        "the markers are gone",
    );
    let (field, _) = after_a_write::<tools::AsItRuns>(
        &failing,
        None,
        "set_capability_status",
        &wrote,
        &Said::Nothing,
        &Held::default(),
    );
    let field = field.expect("the failure is said");
    assert_eq!(
        field.keys().collect::<Vec<_>>(),
        ["not_read", "touched"],
        "{field:?}"
    );
    assert_eq!(field["touched"], Value::Null);
    let said = field["not_read"].as_str().unwrap();
    assert!(said.ends_with("the markers are gone."), "{said}");
    assert!(said.starts_with("The call was carried out"), "{said}");
}
