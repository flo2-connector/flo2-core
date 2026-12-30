//! A session that says another increment while the one it leaves is finished is refused until that one is marked: as
//! arrived, or as finished and waiting for the owner, which is a question put to them about it (the owner's word of
//! 2026-12-28; interface 10, section 11, "Every write: the argument `working_on`"), through the program's own stages, on a
//! plan for a village park.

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

/// One session on one design.
struct Session {
    program: Program,
    design: OpenDesign,
    facts: CallFacts,
}

impl Session {
    fn call(&self, tool: &str, a: Value) -> Result<Value, String> {
        let reply = call(&self.program, &self.design, tool, a, &self.facts);
        match &reply {
            Err(refused) => Err(refused.message.to_string()),
            Ok(r) if r.is_error == Some(true) => Err(bytes(&reply)),
            Ok(_) => Ok(data(&reply)),
        }
    }

    fn ok(&self, tool: &str, a: Value) -> Value {
        let sent = a.clone();
        self.call(tool, a)
            .unwrap_or_else(|words| panic!("{tool} {sent}: {words}"))
    }
}

const DRAINS: &str = "epoch:the-ground-drains";
const TREES: &str = "epoch:the-trees-stand";
const BENCHES: &str = "epoch:people-can-sit";

/// The park: the ground is drained, then the trees are planted, then there are benches. The drains are laid and were
/// tried; nothing else is done. The session has said that it is on the drains.
fn park() -> Session {
    let made = Session {
        program: Program::new(callpath::VERSION).expect("the call path"),
        design: empty_design("0123456789abcdef"),
        facts: facts(&Increments::default()),
    };
    for (id, kind) in [("who:tester", "person"), ("who:helper", "automated_agent")] {
        let who =
            json!({"node_type": "Contributor", "id": id, "props": {"name": id, "kind": kind}});
        data(&call(
            &made.program,
            &made.design,
            "create_node",
            who,
            &CallFacts::nobody_named(),
        ));
    }
    for (id, name, status) in [
        ("ver:storm", "A storm's rain is gone by morning", "passing"),
        ("ver:shade", "There is shade at noon", "planned"),
        ("ver:sit", "Forty people sit at once", "planned"),
    ] {
        made.ok(
            "add_verification",
            json!({"id": id, "name": name, "status": status}),
        );
    }
    for (id, name, sequence, step) in [
        (DRAINS, "The ground drains", 1, "ver:storm"),
        (TREES, "The trees stand", 2, "ver:shade"),
        (BENCHES, "People can sit", 3, "ver:sit"),
    ] {
        made.ok(
            "plan_epoch",
            json!({"id": id, "name": name, "epoch_type": "milestone", "sequence": sequence,
                "steps": [{"item_id": step}]}),
        );
    }
    let on = made.ok("add_requirement", need("req:dry", DRAINS));
    assert_eq!(on["increment"]["epoch_id"], DRAINS, "{on}");
    made
}

/// A need recorded while the session says it is on `epoch`.
fn need(id: &str, epoch: &str) -> Value {
    json!({"id": id, "name": id, "statement": "The paths stay dry.", "working_on": epoch})
}

impl Session {
    /// The words of the refusal of a call that writes nothing.
    fn refused(&self, name: &str, a: Value) -> String {
        let at = |s: &Self| {
            let needs = s.ok(
                "scan_nodes",
                json!({"node_type": "Requirement", "limit": 200}),
            );
            let plan = s.ok("get_node", json!({"id": TREES, "include_edges": true}));
            format!("{} {plan}", needs["nodes"])
        };
        let before = at(self);
        let words = self.call(name, a).expect_err("a refusal");
        assert_eq!(at(self), before, "a refused call writes nothing");
        assert!(words.contains("is not marked"), "{words}");
        words
    }

    /// The increment a write that says nothing of it is answered with.
    fn is_on(&self) -> Value {
        let id = "req:elsewhere";
        self.ok(
            "add_requirement",
            json!({"id": id, "name": "Elsewhere", "statement": "It is quiet."}),
        )["increment"]["epoch_id"]
            .clone()
    }
}

#[test]
fn going_on_from_a_finished_increment_is_refused_until_it_is_marked_arrived() {
    let s = park();
    let words = s.refused("add_requirement", need("req:roots", TREES));
    for said in [
        "Nothing was written",
        DRAINS,
        "The ground drains",
        "add_epoch",
        "arrived",
        "ask_question",
    ] {
        assert!(words.contains(said), "{said}: {words}");
    }
    assert_eq!(s.is_on(), DRAINS, "the session is where it was");

    s.ok("add_epoch", json!({"id": DRAINS, "status": "arrived"}));
    let on = s.ok("add_requirement", need("req:roots", TREES));
    assert_eq!(on["increment"]["epoch_id"], TREES, "{on}");
}

#[test]
fn the_call_that_marks_the_one_may_go_on_to_the_other() {
    let s = park();
    let on = s.ok(
        "add_epoch",
        json!({"id": DRAINS, "status": "arrived", "working_on": TREES}),
    );
    assert_eq!(on["increment"]["epoch_id"], TREES, "{on}");
}

#[test]
fn one_that_waits_for_the_owner_lets_the_session_go_on_and_is_listed_until_they_answer() {
    let s = park();
    let ask = |id: &str, of: &str| {
        json!({"id": id, "question": "Have you walked the paths after rain, and are the drains right?",
            "asked_of": of, "about": [DRAINS]})
    };
    // Put to an agent it waits for nobody's word.
    s.ok("ask_question", ask("q:helper", "who:helper"));
    s.refused("add_requirement", need("req:roots", TREES));

    let asked = s.ok("ask_question", ask("q:walked", "who:tester"));
    let on = s.ok("add_requirement", need("req:roots", TREES));
    assert_eq!(on["increment"]["epoch_id"], TREES, "{on}");
    let epoch = s.ok("get_node", json!({"id": DRAINS}));
    assert_eq!(
        epoch["node"]["properties"]["status"], "planned",
        "not read as complete"
    );
    let listed = s
        .ok("open_questions", json!({"asked_of": "who:tester"}))
        .to_string();
    assert!(listed.contains("q:walked"), "{asked}\n{listed}");
    let loop_status = s.ok("loop_status", json!({}));
    let open = loop_status["open_now"].to_string();
    assert!(open.contains("q:walked") && open.contains(DRAINS), "{open}");

    // Answered, it waits no longer, and it is still to be marked.
    s.ok(
        "answer_question",
        json!({"question_id": "q:walked", "answer": "Yes, they are right.", "answered_by": "who:tester"}),
    );
    s.ok(
        "add_requirement",
        json!({"id": "req:roots", "working_on": TREES}),
    );
    s.ok(
        "set_verification_status",
        json!({"verification_id": "ver:shade", "status": "passing"}),
    );
    s.ok(
        "add_epoch",
        json!({"id": TREES, "status": "arrived", "working_on": DRAINS}),
    );
    let words = s.refused("add_requirement", need("req:rest", BENCHES));
    assert!(words.contains(DRAINS), "{words}");
}

#[test]
fn what_is_not_going_on_from_a_finished_one_is_never_held() {
    let s = park();
    // Every other write, and the same increment said again.
    assert_eq!(s.is_on(), DRAINS);
    s.ok("add_requirement", need("req:dry", DRAINS));
    // An id that is no open increment is not taken, as before.
    let on = s.ok("add_requirement", need("req:roots", "epoch:nowhere"));
    assert!(on["increment"]["not_taken"].is_string(), "{on}");
    // One with a step still open may be left.
    s.ok(
        "set_verification_status",
        json!({"verification_id": "ver:storm", "status": "failing"}),
    );
    s.ok("add_requirement", need("req:roots", TREES));
    let on = s.ok("add_requirement", need("req:rest", BENCHES));
    assert_eq!(on["increment"]["epoch_id"], BENCHES, "{on}");
    // A session that has said none is not held.
    let new = Session {
        facts: facts(&Increments::default()),
        ..park()
    };
    let on = new.ok("add_requirement", need("req:roots", TREES));
    assert_eq!(on["increment"]["epoch_id"], TREES, "{on}");
}

#[test]
fn neither_clearing_it_nor_a_check_nor_an_import_goes_around_it() {
    let s = park();
    s.ok("add_requirement", need("req:dry", ""));
    s.refused("add_requirement", need("req:roots", TREES));

    let s = park();
    let edges =
        json!([{"tool": "schedule_for", "arguments": {"item_id": "ver:sit", "target_id": TREES}}]);
    s.refused(
        "draw_edges",
        json!({"edges": edges, "check_only": true, "working_on": TREES}),
    );
    let nothing =
        json!([{"tool": "schedule_for", "arguments": {"item_id": "ver:none", "target_id": TREES}}]);
    s.refused("draw_edges", json!({"edges": nothing, "working_on": TREES}));
    let export = json!({"nodes": [{"node_type": "Requirement", "node_id": "req:brought",
        "properties": {"name": "Brought", "statement": "It is brought."}}], "edges": []});
    s.refused(
        "import_graph",
        json!({"document": export, "working_on": TREES}),
    );
    assert_eq!(s.is_on(), DRAINS);
}
