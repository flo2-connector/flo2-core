//! A record is shown as linked to the records its own text names by exact id, from the text and not confirmed, until
//! somebody draws the link (interface 10, section 11, "What a record's text names"), through the program's own stages: a
//! small pump, a leak found in it, and the change that will mend it.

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

struct Pump {
    program: Program,
    design: OpenDesign,
    session: Increments,
}

impl Pump {
    fn new() -> Self {
        let pump = Self {
            program: Program::new(callpath::VERSION).expect("the call path"),
            design: empty_design("a-small-pump"),
            session: Increments::default(),
        };
        let who = json!({"node_type": "Contributor", "id": "who:tester",
            "props": {"name": "T", "contributor_type": "human"}});
        data(&call(
            &pump.program,
            &pump.design,
            "create_node",
            who,
            &CallFacts::nobody_named(),
        ));
        pump.ok(
            "add_component",
            json!({"id": "cmp:seal", "name": "Seal", "description": "It keeps the water in."}),
        );
        pump.ok(
            "record_finding",
            json!({"id": "fact:the-seal-leaks", "name": "The seal leaks", "fact_type": "finding",
                "statement": "Two drops an hour.", "subject_id": "cmp:seal"}),
        );
        pump
    }

    fn ok(&self, tool: &str, a: Value) -> Value {
        let facts = facts(&self.session);
        data(&call(&self.program, &self.design, tool, a, &facts))
    }

    fn read(&self, id: &str) -> Value {
        self.ok("get_node", json!({"id": id, "include_edges": true}))
    }

    fn mend(&self) -> Value {
        self.ok(
            "add_change_event",
            json!({"id": "chg:a-wider-seal", "name": "A wider seal", "change_type": "new_feature",
                "detected_at": "2026-05-04", "summary": "When merged it answers fact:the-seal-leaks."}),
        )
    }
}

/// The report this began with: a change whose own words say what it will answer, saved with no link.
#[test]
fn a_change_that_names_a_finding_is_shown_as_linked_to_it_from_both_ends() {
    let pump = Pump::new();
    let said = pump.mend();
    assert_eq!(said["changed"], json!([]), "{said}");
    let named = &said["names_not_linked"];
    assert_eq!(named["link"], "from the text, not confirmed", "{said}");
    assert_eq!(named["count"], 1, "{said}");
    assert_eq!(named["records"][0]["node_id"], "chg:a-wider-seal");
    assert_eq!(
        named["records"][0]["names"][0],
        json!({"node_id": "fact:the-seal-leaks", "node_type": "TemporalFact", "name": "The seal leaks"})
    );
    let from = pump.read("chg:a-wider-seal");
    let names = &from["named_in_text"]["names"];
    assert_eq!(names["records"][0]["node_id"], "fact:the-seal-leaks");
    assert!(from["named_in_text"].get("named_by").is_none(), "{from}");
    let to = pump.read("fact:the-seal-leaks");
    let by = &to["named_in_text"]["named_by"];
    assert_eq!(by["count"], 1, "{to}");
    assert_eq!(by["records"][0]["node_id"], "chg:a-wider-seal");
    // It is a reading and no stored link: the links drawn are as they were, and a read without links says nothing of it.
    let links = from["edges"]["items"].as_array().unwrap();
    assert!(
        links.iter().all(|link| link["edge_type"] == "AUTHORED_BY"),
        "{from}"
    );
    let brief = pump.ok("get_node", json!({"id": "chg:a-wider-seal"}));
    assert!(brief.get("named_in_text").is_none(), "{brief}");
    let status = pump.ok("loop_status", json!({"budget_chars": 200_000}));
    assert_eq!(status["named_in_text"]["in_records"], 1, "{status}");
}

/// Drawn, the link is what whoever drew it says it is, and nothing is shown from the text any more.
#[test]
fn a_link_drawn_between_the_two_ends_it_everywhere() {
    let pump = Pump::new();
    pump.mend();
    let drawn = pump.ok(
        "review_relations",
        json!({"node_id": "chg:a-wider-seal", "links": [{"relation": "MITIGATES",
            "other_id": "fact:the-seal-leaks", "evidence": "It will answer it once it is merged."}]}),
    );
    assert!(drawn.get("names_not_linked").is_none(), "{drawn}");
    for id in ["chg:a-wider-seal", "fact:the-seal-leaks"] {
        let read = pump.read(id);
        assert!(read.get("named_in_text").is_none(), "{read}");
    }
    let status = pump.ok("loop_status", json!({"budget_chars": 200_000}));
    assert!(status.get("named_in_text").is_none(), "{status}");
}

/// The pull request of another project, named in words as people write it, and the link that then says what it is to this
/// change: drawn to that project's own record of it, as the guide for a hub says.
#[test]
fn a_pull_request_of_a_pinned_project_is_shown_until_the_work_there_is_joined() {
    let pump = Pump::new();
    pump.ok(
        "external_dependency",
        json!({"id": "dep:motor", "name": "The motor's design", "source": "https://github.com/works/motor",
            "version": "main", "graph_id": "a-motor"}),
    );
    let said = pump.ok(
        "add_change_event",
        json!({"id": "chg:a-wider-seal", "name": "A wider seal", "change_type": "new_feature",
            "detected_at": "2026-05-04", "summary": "It goes in after works/motor#12."}),
    );
    let named = &said["names_not_linked"];
    assert_eq!(
        named["records"][0]["names"],
        json!([{"node_id": "dep:motor", "node_type": "Resource", "name": "The motor's design",
            "design": "a-motor", "pull_requests": ["works/motor#12"]}]),
        "{said}"
    );
    let pin = pump.read("dep:motor");
    let by = &pin["named_in_text"]["named_by"]["records"][0];
    assert_eq!(by["node_id"], "chg:a-wider-seal", "{pin}");
    assert_eq!(by["pull_requests"], json!(["works/motor#12"]), "{pin}");
    pump.ok(
        "review_relations",
        json!({"node_id": "chg:a-wider-seal", "links": [{"relation": "DEPENDS_ON",
            "other_design": "a-motor", "other_id": "chg:more-torque", "other_type": "ChangeEvent",
            "other_name": "More torque", "evidence": "The seal needs the new shaft, so works/motor#12 goes in first."}]}),
    );
    for id in ["chg:a-wider-seal", "dep:motor"] {
        let read = pump.read(id);
        assert!(read.get("named_in_text").is_none(), "{read}");
    }
}

/// A write that names nobody, or names with words that are no record's id, is answered as it was.
#[test]
fn a_write_that_names_no_record_says_nothing_of_it() {
    let pump = Pump::new();
    let said = pump.ok(
        "add_decision",
        json!({"id": "dec:rubber", "name": "Rubber is kept", "status": "proposed", "kind": "choice",
            "decision": "Note: the seal stays rubber. See fact:the-seal and https://example.org/a:b."}),
    );
    assert!(said.get("names_not_linked").is_none(), "{said}");
}
