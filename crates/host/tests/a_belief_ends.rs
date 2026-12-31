//! A belief about the world is kept, and the write that says it is true no longer names everything that rested on it (interface
//! 10, section 11, "A belief that stops being true"), through the program's own stages: a small bakery and its mill.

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

struct Bakery {
    program: Program,
    design: OpenDesign,
    session: Increments,
}

impl Bakery {
    /// The bakery believes that the mill keeps grinding, and buys its flour each day for that.
    fn new() -> Self {
        let bakery = Self {
            program: Program::new(callpath::VERSION).expect("the call path"),
            design: empty_design("a-small-bakery"),
            session: Increments::default(),
        };
        let who = json!({"node_type": "Contributor", "id": "who:tester",
            "props": {"name": "T", "contributor_type": "human"}});
        data(&call(
            &bakery.program,
            &bakery.design,
            "create_node",
            who,
            &CallFacts::nobody_named(),
        ));
        bakery.ok(
            "add_component",
            json!({"id": "cmp:shelf", "name": "One small shelf", "description": "It holds flour for a day."}),
        );
        let said = bakery.ok(
            "record_finding",
            json!({"id": "fact:mill", "name": "The mill keeps grinding", "fact_type": "belief", "valid_from": "2026-03-01",
                "statement": "The mill down the road grinds rye all year.", "source": "The miller", "subject_id": "cmp:shelf"}),
        );
        assert!(said.get("rested_on_what_ended").is_none(), "{said}");
        bakery.ok(
            "add_decision",
            json!({"id": "dec:fresh", "name": "Flour is bought each day", "decision": "Nothing is stored.",
                "status": "accepted", "approver": "who:tester"}),
        );
        bakery.ok(
            "draw_edges",
            json!({"edges": [
                {"tool": "depends_on", "arguments": {"from_id": "dec:fresh", "to_id": "fact:mill"}},
                {"tool": "governed_by", "arguments": {"from_id": "cmp:shelf", "to_id": "dec:fresh"}}]}),
        );
        bakery
    }

    fn ok(&self, tool: &str, a: Value) -> Value {
        let facts = facts(&self.session);
        data(&call(&self.program, &self.design, tool, a, &facts))
    }

    fn loops(&self) -> Value {
        self.ok("loop_status", json!({"budget_chars": 200_000}))
    }
}

#[test]
fn the_write_that_ends_a_belief_names_what_rested_on_it_until_it_is_answered() {
    let bakery = Bakery::new();
    assert!(bakery.loops().get("rests_on_what_ended").is_none());
    let reply = bakery.ok(
        "record_finding",
        json!({"id": "fact:mill", "subject_id": "cmp:shelf", "valid_to": "2026-12-01"}),
    );
    let one = &reply["rested_on_what_ended"]["beliefs"][0];
    assert_eq!(
        (&one["belief"], &one["since"], &one["rested_on_it"]),
        (&json!("fact:mill"), &json!("2026-12-01"), &json!(2)),
        "{reply}"
    );
    assert_eq!(
        one["first"],
        json!([
            {"node_id": "dec:fresh", "node_type": "Decision", "name": "Flour is bought each day"},
            {"node_id": "cmp:shelf", "node_type": "Component", "name": "One small shelf", "through": "dec:fresh"}])
    );

    let status = bakery.loops();
    assert_eq!(status["clean"], false);
    let field = &status["rests_on_what_ended"];
    assert_eq!(
        (&field["count"], &field["on_beliefs"]),
        (&json!(1), &json!(1)),
        "{field}"
    );
    let under = &field["beliefs"][0]["first"][0]["answer_under"];
    let answered = bakery.ok(
        "acknowledge_gaps",
        json!({"gaps": [{"gap_id": under, "affected_ids": ["dec:fresh", "fact:mill"],
            "reason": "Another mill delivers each day.", "approver": "who:tester"}]}),
    );
    let row = &answered["recorded_answers"][0];
    assert_eq!(
        (&row["node_id"], &row["stands_without"]),
        (&json!("dec:fresh"), &json!("fact:mill")),
        "{answered}"
    );
    assert!(bakery.loops().get("rests_on_what_ended").is_none());
}

/// Whichever tool ends it: here the general record writer.
#[test]
fn a_belief_is_ended_by_any_tool() {
    let bakery = Bakery::new();
    let reply = bakery.ok(
        "create_nodes",
        json!({"nodes": [{"node_type": "TemporalFact", "id": "fact:mill",
            "props": {"subject_id": "cmp:shelf", "valid_to": "2026-12-01"}}]}),
    );
    assert_eq!(
        reply["rested_on_what_ended"]["beliefs"][0]["rested_on_it"], 2,
        "{reply}"
    );
}
