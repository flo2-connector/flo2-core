//! A requirement says why it is wanted, and what the accepted ones do not say is counted (interface 10, section 11,
//! "`loop_status`: the reply field `not_said_of_requirements`"), through the program's own stages: a small ferry.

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

struct Ferry {
    program: Program,
    design: OpenDesign,
    session: Increments,
}

impl Ferry {
    fn new() -> Self {
        let ferry = Self {
            program: Program::new(callpath::VERSION).expect("the call path"),
            design: empty_design("a-small-ferry"),
            session: Increments::default(),
        };
        let who = json!({"node_type": "Contributor", "id": "who:tester",
            "props": {"name": "T", "contributor_type": "human"}});
        data(&call(
            &ferry.program,
            &ferry.design,
            "create_node",
            who,
            &CallFacts::nobody_named(),
        ));
        ferry
    }

    fn ok(&self, tool: &str, a: Value) -> Value {
        let facts = facts(&self.session);
        data(&call(&self.program, &self.design, tool, a, &facts))
    }

    fn not_said(&self) -> Value {
        let status = self.ok("loop_status", json!({"budget_chars": 200_000}));
        status["not_said_of_requirements"].clone()
    }

    fn holds(&self, id: &str) -> Value {
        self.ok("get_node", json!({"id": id}))["node"]["properties"].clone()
    }
}

/// The reason is kept in the field the record has, a second call replaces it, and null takes it away.
#[test]
fn the_reason_of_a_requirement_is_kept_with_it() {
    let ferry = Ferry::new();
    let night = |more: Value| {
        let mut call = json!({"id": "req:night", "name": "It runs at night", "statement": "The ferry crosses after dark."});
        call.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        ferry.ok("add_requirement", call)
    };
    night(json!({"rationale": "The last bus on the far side goes at ten."}));
    assert_eq!(
        ferry.holds("req:night")["rationale"],
        "The last bus on the far side goes at ten."
    );
    night(json!({"priority": "high"}));
    assert_eq!(
        ferry.holds("req:night")["rationale"],
        "The last bus on the far side goes at ten.",
        "what a call leaves out stays"
    );
    let revised = night(json!({"rationale": "The hospital is on the far side."}));
    assert_eq!(
        ferry.holds("req:night")["rationale"],
        "The hospital is on the far side."
    );
    assert_eq!(
        revised["revision"]["replaced"][0]["field"], "rationale",
        "{revised}"
    );
    night(json!({"rationale": null}));
    assert!(ferry.holds("req:night").get("rationale").is_none());
}

/// What is unsaid is counted once the requirement is accepted, and each question ends with what answers it.
#[test]
fn what_an_accepted_requirement_does_not_say_is_counted_until_it_is_said() {
    let ferry = Ferry::new();
    let night = |more: Value| {
        let mut call = json!({"id": "req:night", "name": "It runs at night", "statement": "The ferry crosses after dark."});
        call.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        ferry.ok("add_requirement", call)
    };
    night(json!({}));
    assert!(ferry.not_said().is_null(), "a thought is not asked about");
    let accepted = night(json!({"status": "accepted", "approver": "who:tester"}));
    assert_eq!(accepted["properties"]["status"], "accepted", "{accepted}");
    let field = ferry.not_said();
    assert_eq!(
        (&field["of"], &field["no_reason"], &field["no_check"]),
        (&json!(1), &json!(1), &json!(1)),
        "{field}"
    );
    let under = field["states_no_need"]["answer_under"].clone();
    assert!(under.is_string(), "{field}");

    night(
        json!({"source": "The village council", "rationale": "The hospital is on the far side."}),
    );
    let field = ferry.not_said();
    assert!(field.get("no_reason").is_none(), "{field}");
    assert!(field.get("no_source").is_none(), "{field}");
    let its_check = field["first"][0]["not_said"]["check"].clone();
    ferry.ok(
        "add_verification",
        json!({"id": "ver:crossing", "name": "A crossing at midnight", "verifies": [{"target_id": "req:night"}]}),
    );
    let field = ferry.not_said();
    assert!(field.get("first").is_none(), "{field}");
    assert_eq!(
        field["states_no_need"]["answer_under"], under,
        "the design is still asked what it is for"
    );

    ferry.ok(
        "add_requirement",
        json!({"id": "req:reach-help", "name": "Nobody is cut off from help", "kind": "business",
            "statement": "Whoever lives here reaches a doctor at any hour.", "source": "The village council"}),
    );
    let field = ferry.not_said();
    assert_eq!(field["no_need"], 1, "{field}");
    ferry.ok(
        "draw_edges",
        json!({"edges": [{"tool": "decomposes", "arguments": {"child_id": "req:night", "parent_id": "req:reach-help"}}]}),
    );
    assert!(ferry.not_said().is_null());

    // An answer given under one word is said back, and is about that word alone.
    assert!(its_check.is_string());
    let answered = ferry.ok(
        "acknowledge_gaps",
        json!({"gaps": [
            {"gap_id": its_check, "affected_ids": ["req:night"], "reason": "We would hear of it.", "approver": "who:tester"},
            {"gap_id": under, "affected_ids": [], "reason": "It is all for the council.", "approver": "who:tester"}]}),
    );
    let rows = answered["recorded_answers"].as_array().unwrap();
    assert_eq!(
        (&rows[0]["requirement_id"], &rows[0]["needs_none"]),
        (&json!("req:night"), &json!("check")),
        "{answered}"
    );
    assert_eq!(rows[1]["states_no_need"], true, "{answered}");
}
