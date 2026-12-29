//! A write says what it read of the records it rests on, and is refused when one has changed since (interface 10,
//! section 11, "Every write: the argument `as_read`" and "the reply field `records_written`"), through the program's own stages.

use callpath::session::{
    Allows, CallFacts, Connection, Counts, Established, Increments, Named, Stop, WayOfRunning,
};
use callpath::{OpenDesign, Program, Stage, Trace};
use rmcp::ErrorData;
use rmcp::model::CallToolResult;
use serde_json::{Map, Value, json};
use store::{OpenMode, Place, Store};

fn connection() -> Connection {
    Connection {
        way: WayOfRunning::OwnMachine,
        allows: Allows {
            open_files: true,
            reach_out: true,
            read_only: false,
        },
        protocol_version: None,
        client: None,
        program_version: callpath::VERSION,
        program_stale: Some(false),
        through_shell: false,
        working_folder: None,
        design_folder: None,
        export_note: None,
        serves_many: false,
        machine: "this-machine".into(),
    }
}

/// A call's facts on one connection: the tester writes, and the memory of the increment is the connection's.
fn facts(memory: &Increments) -> CallFacts {
    CallFacts {
        writes_for: Named {
            id: Some("who:tester".into()),
            established: Established::CallerSaid,
        },
        acting_agent: Named {
            id: None,
            established: Established::Nobody("no agent was named on this call"),
        },
        seat: None,
        design_owners: Vec::new(),
        increments: memory.clone(),
        stop: Stop::default(),
        ..CallFacts::nobody_named()
    }
}

fn args(v: Value) -> Option<Map<String, Value>> {
    match v {
        Value::Object(m) => Some(m),
        _ => None,
    }
}

/// An empty design in memory, put together as the program puts one together.
fn empty_design(id: &str) -> OpenDesign {
    let store =
        Store::open(&Place::Memory, &callpath::key_spaces(), OpenMode::MakeNew).expect("a store");
    callpath::put_together(
        &Place::Memory,
        store,
        Some((id.into(), "the increment".into())),
    )
    .expect("a design")
}

/// One call through the stages, with the text index caught up after it.
fn traced(
    program: &Program,
    design: &OpenDesign,
    name: &str,
    a: Value,
    facts: &CallFacts,
) -> (Result<CallToolResult, ErrorData>, Trace) {
    let mut trace = Trace::default();
    // The text index's worker is held back from the design while the call runs, and what the call wrote is taken in on
    // this thread once it has answered. The trace counts a stage by what the store read while it ran, whoever read it,
    // and `import_graph` commits inside its handler, so the worker, woken by that commit, could read inside the
    // handler's count: on a loaded machine the same import counted 241, 243 or 245 reads, and 241 in each of 300 with
    // the worker held (2026-12-23). Let in on purpose, by a pause after that commit, it fails the reading of the
    // increment below; held, it does not.
    design.search().hold(true);
    let result = match program.prepare_traced(
        name,
        args(a),
        &connection(),
        facts,
        &Counts::default(),
        &mut trace,
    ) {
        Stage::Ready(ready) => program.run_traced(design, ready, facts, &mut trace),
        Stage::Answered(answer) => answer,
    };
    design
        .search()
        .wait_confirmed()
        .expect("the index confirmed");
    design.search().hold(false);
    (result, trace)
}

fn call(
    program: &Program,
    design: &OpenDesign,
    name: &str,
    a: Value,
    facts: &CallFacts,
) -> Result<CallToolResult, ErrorData> {
    traced(program, design, name, a, facts).0
}

/// A reply's data.
fn data(result: &Result<CallToolResult, ErrorData>) -> Value {
    let result = result
        .as_ref()
        .unwrap_or_else(|e| panic!("refused: {}", e.message));
    assert_ne!(
        result.is_error,
        Some(true),
        "refused: {}",
        bytes(&Ok(result.clone()))
    );
    serde_json::to_value(result).unwrap()["structuredContent"].clone()
}

/// A reply or a refusal as the client is sent it, byte for byte.
fn bytes(result: &Result<CallToolResult, ErrorData>) -> String {
    match result {
        Ok(r) => serde_json::to_string(r).unwrap(),
        Err(e) => serde_json::to_string(e).unwrap(),
    }
}

/// A design with one requirement, `req:plan`, and two sessions on it.
struct Two {
    program: Program,
    design: OpenDesign,
    sessions: [Increments; 2],
}

impl Two {
    fn new() -> Self {
        let two = Self {
            program: Program::new(callpath::VERSION).expect("the call path"),
            design: empty_design("the-shared-design"),
            sessions: [Increments::default(), Increments::default()],
        };
        let who = json!({"node_type": "Contributor", "id": "who:tester",
            "props": {"name": "T", "contributor_type": "human"}});
        let made = call(
            &two.program,
            &two.design,
            "create_node",
            who,
            &CallFacts::nobody_named(),
        );
        data(&made);
        two.ok(
            0,
            "add_requirement",
            json!({"id": "req:plan", "name": "The plan", "statement": "Line 1. Line 2."}),
        );
        two
    }

    fn ask(&self, session: usize, tool: &str, a: Value) -> Result<CallToolResult, ErrorData> {
        call(
            &self.program,
            &self.design,
            tool,
            a,
            &facts(&self.sessions[session]),
        )
    }

    fn ok(&self, session: usize, tool: &str, a: Value) -> Value {
        data(&self.ask(session, tool, a))
    }

    fn refused(&self, session: usize, tool: &str, a: Value) -> String {
        match self.ask(session, tool, a) {
            Err(e) => e.message.to_string(),
            Ok(r) => {
                assert_eq!(r.is_error, Some(true), "{}", bytes(&Ok(r.clone())));
                serde_json::to_value(&r).unwrap()["content"][0]["text"]
                    .as_str()
                    .unwrap()
                    .to_string()
            }
        }
    }

    /// The mark and the statement of a requirement, as `get_node` gives them.
    fn read(&self, session: usize, id: &str) -> (String, String) {
        let reply = self.ok(session, "get_node", json!({"id": id}));
        let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
        (
            text(&reply["node"]["as_read"]),
            text(&reply["node"]["properties"]["statement"]),
        )
    }
}

fn change(id: &str, old: &str, new: &str, read: &Value) -> Value {
    json!({"node_id": id, "field": "statement", "old": old, "new": new, "as_read": read})
}

#[test]
fn of_two_sessions_that_read_one_record_the_second_to_write_is_told_what_changed() {
    let two = Two::new();
    let (first, _) = two.read(0, "req:plan");
    let (second, _) = two.read(1, "req:plan");
    assert_eq!((first.len(), &first), (12, &second));

    let reply = two.ok(
        0,
        "replace_text",
        change(
            "req:plan",
            "Line 1",
            "Line one",
            &json!({"req:plan": first}),
        ),
    );
    let wrote = &reply["records_written"]["records"];
    assert_eq!(wrote.as_array().unwrap().len(), 1, "{wrote}");
    assert_eq!(wrote[0]["node_id"], "req:plan");
    assert!(wrote[0]["last_changed_before"].is_string());
    let now = wrote[0]["as_read"].as_str().unwrap().to_string();
    assert_ne!(now, first);
    assert_eq!(two.read(1, "req:plan").0, now);

    // The second still holds what it read, and says so.
    let sent = json!({"req:plan": second});
    let whole = json!({"id": "req:plan", "name": "The plan", "statement": "Line 1. Line two.", "as_read": sent});
    for (tool, a) in [
        (
            "replace_text",
            change("req:plan", "Line 2", "Line two", &sent),
        ),
        ("add_requirement", whole),
        (
            "delete_node",
            json!({"node_type": "Requirement", "id": "req:plan", "as_read": sent}),
        ),
    ] {
        let words = two.refused(1, tool, a);
        assert!(
            words.starts_with("Nothing was written: "),
            "{tool}: {words}"
        );
        for part in ["'req:plan' has changed since", "`statement`", &now] {
            assert!(words.contains(part), "{tool}, {part}: {words}");
        }
        assert_eq!(
            two.read(1, "req:plan"),
            (now.clone(), "Line one. Line 2.".into()),
            "{tool}"
        );
    }

    // With the mark the first session's write gave, it goes through, and both lines stand.
    let sent = json!({"req:plan": now});
    two.ok(
        1,
        "replace_text",
        change("req:plan", "Line 2", "Line two", &sent),
    );
    assert_eq!(two.read(0, "req:plan").1, "Line one. Line two.");
}

#[test]
fn a_write_that_says_nothing_is_made_and_its_reply_says_when_the_record_had_last_changed() {
    let two = Two::new();
    let reply = two.ok(
        1,
        "replace_text",
        change("req:plan", "Line 1", "Line one", &Value::Null),
    );
    assert!(reply["records_written"]["records"][0]["last_changed_before"].is_string());
    // A record just made had none before, and a write of a link alone writes no record.
    let made = two.ok(
        1,
        "add_capability",
        json!({"id": "cap:a", "name": "A", "description": "Does a thing."}),
    );
    let row = &made["records_written"]["records"][0];
    assert_eq!(row["node_id"], "cap:a");
    assert_eq!(row.get("last_changed_before"), None);
    let link = json!({"edge_type": "SATISFIES", "from_id": "cap:a", "to_id": "req:plan",
        "from_type": "Capability", "to_type": "Requirement"});
    let drawn = two.ok(1, "create_edge", link);
    assert_eq!(drawn.get("records_written"), None, "{drawn}");
    // Neither is a link part of a record's mark, nor does a refused write or a read hold the field.
    let (mark, _) = two.read(0, "cap:a");
    assert_eq!(json!(mark), row["as_read"]);
    let listed = two.ok(0, "scan_nodes", json!({"node_type": "Capability"}));
    assert_eq!(listed["items"][0]["as_read"], row["as_read"]);
    assert_eq!(listed.get("records_written"), None);
    let brief = two.ok(
        0,
        "scan_nodes",
        json!({"node_type": "Capability", "brief": true}),
    );
    assert_eq!(brief["items"][0].get("as_read"), None);
}

#[test]
fn a_record_that_is_gone_or_a_value_that_is_no_mark_refuses_the_write_and_one_put_back_does_not() {
    let two = Two::new();
    let add =
        |read: Value| json!({"id": "req:other", "name": "O", "statement": "S.", "as_read": read});
    let words = two.refused(
        0,
        "add_requirement",
        add(json!({"req:gone": "0123456789ab"})),
    );
    assert!(
        words.contains("'req:gone' is not in this design"),
        "{words}"
    );
    for not_a_mark in ["", "0123", "not a mark at all"] {
        let words = two.refused(0, "add_requirement", add(json!({"req:plan": not_a_mark})));
        assert!(words.contains("is not a mark"), "{not_a_mark}: {words}");
    }
    // A record the write does not itself change may be named, and one written over and put back reads as it was.
    let (mark, _) = two.read(0, "req:plan");
    two.ok(
        1,
        "replace_text",
        change("req:plan", "Line 1", "Line one", &Value::Null),
    );
    assert!(
        two.refused(0, "add_requirement", add(json!({"req:plan": mark})))
            .contains("`statement`")
    );
    two.ok(
        1,
        "replace_text",
        change("req:plan", "Line one", "Line 1", &Value::Null),
    );
    two.ok(
        0,
        "add_requirement",
        add(json!({"req:plan": mark.to_uppercase()})),
    );
}

#[test]
fn an_import_is_asked_what_it_read_too() {
    let two = Two::new();
    let (mark, _) = two.read(0, "req:plan");
    let mut document = two.ok(0, "export_graph", json!({}));
    for node in document["nodes"].as_array_mut().unwrap() {
        if node["node_id"] == "req:plan" {
            node["properties"]["statement"] = json!("From the file.");
        }
    }
    two.ok(
        1,
        "replace_text",
        change("req:plan", "Line 1", "Line one", &Value::Null),
    );
    let import = |mark: &str| json!({"document": document, "as_read": {"req:plan": mark}});
    let words = two.refused(0, "import_graph", import(&mark));
    assert!(words.contains("'req:plan' has changed since"), "{words}");
    let (now, statement) = two.read(0, "req:plan");
    assert_eq!(statement, "Line one. Line 2.");
    two.ok(0, "import_graph", import(&now));
    assert_eq!(two.read(0, "req:plan").1, "From the file.");
}

#[test]
fn what_a_write_replaces_is_kept_past_64_writes() {
    let two = Two::new();
    let say = |n: usize| json!({"id": "req:plan", "name": "The plan", "statement": format!("Said {n} times.")});
    for n in 1..=70 {
        let reply = two.ok(n % 2, "add_requirement", say(n));
        let revision = &reply["revision"];
        assert!(
            revision["prior_state_preserved_in"].is_string(),
            "{n}: {revision}"
        );
    }
    let kept = two.ok(0, "scan_nodes", json!({"node_type": "Snapshot"}));
    assert_eq!(kept["total"], 70);
}
