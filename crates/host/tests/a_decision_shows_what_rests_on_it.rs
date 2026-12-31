//! Settling a decision shows what already rests on it, and where that is much the person is asked first (interface 10, section
//! 11, "What rests on a decision"), through the program's own stages: a small house on its foundation.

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

struct House {
    program: Program,
    design: OpenDesign,
    session: Increments,
}

impl House {
    /// The foundation decided but not settled, with `built` drawn parts and `decided` decisions on it.
    fn new(built: usize, decided: usize) -> Self {
        let house = Self {
            program: Program::new(callpath::VERSION).expect("the call path"),
            design: empty_design("a-small-house"),
            session: Increments::default(),
        };
        let who = json!({"node_type": "Contributor", "id": "who:tester",
            "props": {"name": "T", "contributor_type": "human"}});
        data(&call(
            &house.program,
            &house.design,
            "create_node",
            who,
            &CallFacts::nobody_named(),
        ));
        house.ok(
            "add_decision",
            json!({"id": "dec:slab", "name": "A slab on the ground", "decision": "It stands on a slab, with no cellar."}),
        );
        for n in 0..built {
            let (part, drawing) = (format!("cmp:part-{n}"), format!("art:drawing-{n}"));
            house.ok(
                "create_nodes",
                json!({"nodes": [
                    {"node_type": "Component", "id": part, "props": {"name": format!("Part {n}"), "purpose": "It stands on the slab."}},
                    {"node_type": "Artifact", "id": drawing, "props": {"name": format!("Drawing {n}"), "artifact_type": "drawing"}}]}),
            );
            house.ok(
                "create_edges",
                json!({"edges": [
                    {"edge_type": "REALIZES", "from_id": drawing, "to_id": part},
                    {"edge_type": "GOVERNED_BY", "from_id": part, "to_id": "dec:slab"}]}),
            );
        }
        for n in 0..decided {
            let id = format!("dec:on-it-{n}");
            house.ok(
                "create_node",
                json!({"node_type": "Decision", "id": id,
                    "props": {"name": format!("Choice {n}"), "decision": "It follows from the slab."}}),
            );
            house.ok(
                "create_edges",
                json!({"edges": [{"edge_type": "DEPENDS_ON", "from_id": id, "to_id": "dec:slab"}]}),
            );
        }
        house
    }

    fn ask(&self, tool: &str, a: Value) -> Result<CallToolResult, ErrorData> {
        let facts = facts(&self.session);
        call(&self.program, &self.design, tool, a, &facts)
    }

    fn ok(&self, tool: &str, a: Value) -> Value {
        data(&self.ask(tool, a))
    }

    /// The words the call is refused in.
    fn refused(&self, tool: &str, a: Value) -> String {
        match self.ask(tool, a) {
            Err(e) => e.message.to_string(),
            Ok(result) => {
                assert_eq!(result.is_error, Some(true), "it was not refused");
                bytes(&Ok(result))
            }
        }
    }

    fn status(&self, id: &str) -> Value {
        self.ok("get_node", json!({"id": id}))["node"]["properties"]["status"].clone()
    }
}

fn accept(id: &str) -> Value {
    json!({"decision_id": id, "status": "accepted", "approver": "who:tester"})
}

#[test]
fn with_fewer_than_five_the_count_is_said_and_the_decision_is_settled() {
    let house = House::new(3, 1);
    let settled = house.ok("set_decision_status", accept("dec:slab"));
    let on = &settled["rests_on_what_was_settled"][0];
    assert_eq!(
        (&on["built"], &on["decisions"], &on["first"][0]["node_id"]),
        (&json!(3), &json!(1), &json!("dec:on-it-0")),
        "{settled}"
    );
    assert_eq!(house.status("dec:slab"), "accepted");
    // It is settled now, and a later change of its words settles nothing.
    let later = house.ok(
        "add_decision",
        json!({"id": "dec:slab", "rationale": "The ground is dry."}),
    );
    assert!(later.get("rests_on_what_was_settled").is_none(), "{later}");
}

#[test]
fn with_five_every_tool_that_could_settle_it_is_refused_until_the_person_was_asked() {
    let house = House::new(4, 1);
    for (tool, call) in [
        ("set_decision_status", accept("dec:slab")),
        (
            "add_decision",
            json!({"id": "dec:slab", "status": "accepted", "approver": "who:tester"}),
        ),
        (
            "create_node",
            json!({"node_type": "Decision", "id": "dec:slab", "approver": "who:tester",
                "props": {"name": "A slab on the ground", "decision": "It stands on a slab.", "status": "accepted"}}),
        ),
    ] {
        let words = house.refused(tool, call);
        for part in ["4 built thing(s)", "1 other decision(s)", "if_undone"] {
            assert!(words.contains(part), "{tool}, {part}: {words}");
        }
        assert_eq!(house.status("dec:slab"), "proposed", "{tool}");
    }
    let nothing = json!({"id": "dec:slab", "if_undone": {}});
    assert!(
        house
            .refused("add_decision", nothing)
            .contains("holds no answer")
    );
    house.ok(
        "add_decision",
        json!({"id": "dec:slab", "if_undone": {"undoing_costs": "The house comes down.", "capped": true,
            "if_right": "No water ever stands under it."}}),
    );
    let settled = house.ok("set_decision_status", accept("dec:slab"));
    assert_eq!(settled["rests_on_what_was_settled"][0]["built"], 4);
    assert_eq!(house.status("dec:slab"), "accepted");
}

/// The decision that replaces it is asked about what rested on the one it replaces, and an answer in the same call is enough.
#[test]
fn a_decision_that_replaces_one_much_rests_on_is_asked_about_too() {
    let house = House::new(5, 0);
    house.ok(
        "add_decision",
        json!({"id": "dec:slab", "status": "accepted", "approver": "who:tester",
            "if_undone": {"rather_not_say": true}}),
    );
    let piles = |more: Value| {
        let mut call = json!({"id": "dec:piles", "name": "Piles into the rock", "status": "accepted",
            "approver": "who:tester", "decision": "It stands on piles instead.", "replaces": ["dec:slab"]});
        call.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        call
    };
    let words = house.refused("add_decision", piles(json!({})));
    assert!(words.contains("dec:slab, which it replaces"), "{words}");
    assert_eq!(house.status("dec:slab"), "accepted");
    let replaced = house.ok(
        "add_decision",
        piles(json!({"if_undone": {"undoing_costs": "Five parts drawn again."}})),
    );
    let on = &replaced["rests_on_what_was_settled"][0];
    assert_eq!(
        (&on["built"], &on["replaces"]),
        (&json!(5), &json!(["dec:slab"])),
        "{replaced}"
    );
}
