//! Work that is moved up is answered with what it needs first, which of that can start now, the longest chain, and the
//! increments pushed back (the owner's word of 2026-12-28; interface 10, section 11, "Every write: what `increment` says
//! of work that is moved sooner"), through the program's own stages, on a plan for a garden pavilion.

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

const GROUND: &str = "epoch:the-ground";
const ROOF: &str = "epoch:the-roof";
const EVENING: &str = "epoch:evenings-outside";

/// The pavilion: the ground is drained and laid, then the roof is put on, then there is light in the evening. The lamps
/// need the roof and a cable that is in no increment; nobody has said what the painting needs.
fn pavilion() -> Session {
    let made = Session {
        program: Program::new(callpath::VERSION).expect("the call path"),
        design: empty_design("0123456789abcdef"),
        facts: facts(&Increments::default()),
    };
    let who = json!({"node_type": "Contributor", "id": "who:tester",
        "props": {"name": "T", "contributor_type": "human"}});
    data(&call(
        &made.program,
        &made.design,
        "create_node",
        who,
        &CallFacts::nobody_named(),
    ));
    for (id, name) in [
        ("req:drained", "Rain runs off the ground"),
        ("req:floor", "The floor is laid"),
        ("req:roof", "The roof keeps rain out"),
        ("req:painted", "The posts are painted"),
        ("req:cable", "A cable reaches the pavilion"),
        ("req:lamps", "There is light to read by"),
    ] {
        made.ok(
            "add_requirement",
            json!({"id": id, "name": name, "statement": name}),
        );
    }
    for (id, name, sequence, steps) in [
        (
            GROUND,
            "The ground is ready",
            1,
            json!([{"item_id": "req:drained"}, {"item_id": "req:floor", "needs": ["req:drained"]}]),
        ),
        (
            ROOF,
            "The roof is on",
            2,
            json!([{"item_id": "req:roof"}, {"item_id": "req:painted"}]),
        ),
        (
            EVENING,
            "Evenings outside",
            3,
            json!([{"item_id": "req:lamps"}]),
        ),
    ] {
        let reply = made.ok(
            "plan_epoch",
            json!({"id": id, "name": name, "epoch_type": "milestone", "sequence": sequence, "steps": steps}),
        );
        assert!(said(&reply).is_null(), "a plan made in its order: {reply}");
    }
    // A need of a step in another increment, or in none, is a link of its own.
    let needs: Vec<Value> = [
        ("req:roof", "req:floor"),
        ("req:lamps", "req:roof"),
        ("req:lamps", "req:cable"),
    ]
    .iter()
    .map(|(item, needed)| {
        json!({"tool": "depends_on", "arguments": {"from_id": item, "to_id": needed}})
    })
    .collect();
    let drawn = made.ok("draw_edges", json!({"edges": needs}));
    assert!(
        said(&drawn).is_null(),
        "a need drawn moves nothing: {drawn}"
    );
    made
}

/// The member of the reply this test is about.
fn said(reply: &Value) -> &Value {
    &reply["increment"]["sooner"]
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

    /// The item is put in the increment as well, which is how it is moved up.
    fn schedule(&self, item: &str, epoch: &str) -> Value {
        self.ok(
            "draw_edges",
            json!({"edges": [{"tool": "schedule_for", "arguments": {"item_id": item, "target_id": epoch}}]}),
        )
    }
}

#[test]
fn an_item_moved_up_is_answered_with_its_path_and_what_is_pushed_back() {
    let s = pavilion();
    let reply = s.schedule("req:lamps", GROUND);
    let want = json!({
        "items": [{"item_id": "req:lamps", "name": "There is light to read by", "epoch_id": GROUND}],
        "needs_first": [
            {"item_id": "req:cable", "name": "A cable reaches the pavilion", "epoch_id": null},
            {"item_id": "req:drained", "name": "Rain runs off the ground", "epoch_id": GROUND},
            {"item_id": "req:floor", "name": "The floor is laid", "epoch_id": GROUND},
            {"item_id": "req:roof", "name": "The roof keeps rain out", "epoch_id": ROOF, "planned_later": true},
        ],
        "can_start_now": ["req:cable", "req:drained"],
        "longest_chain": ["req:drained", "req:floor", "req:roof", "req:lamps"],
        "pushed_back": [{"epoch_id": ROOF, "name": "The roof is on"}],
        "steps": 5,
        "no_needs_recorded": 2,
    });
    assert_eq!(said(&reply), &want, "{reply}");
    // It informs: the item is where the call put it.
    let plan = s.ok("arrival_delta", json!({"target_id": GROUND}));
    assert!(plan.to_string().contains("req:lamps"), "{plan}");
    // The next write, which moves nothing, says nothing of it.
    let next = s.ok(
        "replace_text",
        json!({"node_id": "req:roof", "field": "statement", "old": "rain", "new": "rain and snow"}),
    );
    assert!(said(&next).is_null(), "{next}");
}

#[test]
fn an_item_with_no_need_recorded_says_so() {
    let s = pavilion();
    let reply = s.schedule("req:painted", GROUND);
    let said = said(&reply);
    assert_eq!(said["needs_first"], json!([]));
    let note = said["note"].as_str().expect("a sentence");
    assert!(note.starts_with("No need is recorded"), "{note}");
    assert_eq!(
        (&said["steps"], &said["no_needs_recorded"]),
        (&json!(1), &json!(1))
    );
    assert_eq!(said["can_start_now"], json!(["req:painted"]));
}

#[test]
fn a_whole_increment_moved_up_is_answered_the_same_way() {
    let s = pavilion();
    let reply = s.ok("plan_epoch", json!({"id": EVENING, "sequence": 0}));
    let said = said(&reply);
    assert_eq!(
        said["increments"],
        json!([{"epoch_id": EVENING, "name": "Evenings outside", "unfinished": 1}])
    );
    assert!(said.get("items").is_none(), "{said}");
    let needed: Vec<&str> = said["needs_first"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|row| row["item_id"].as_str().expect("an id"))
        .collect();
    assert_eq!(
        needed,
        ["req:cable", "req:drained", "req:floor", "req:roof"]
    );
    let back: Vec<&Value> = said["pushed_back"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|row| &row["epoch_id"])
        .collect();
    assert_eq!(back, [GROUND, ROOF]);
}

#[test]
fn a_call_that_is_refused_moves_nothing() {
    let s = pavilion();
    // One of the two could be carried out, and a batch is all or nothing: so nothing was moved, and nothing is said of it.
    let refused = s.ok(
        "draw_edges",
        json!({"edges": [
            {"tool": "schedule_for", "arguments": {"item_id": "req:lamps", "target_id": GROUND}},
            {"tool": "schedule_for", "arguments": {"item_id": "req:none", "target_id": GROUND}},
        ]}),
    );
    assert_eq!(refused["applied"], false, "{refused}");
    assert!(said(&refused).is_null(), "{refused}");
    let plan = s.ok("arrival_delta", json!({"target_id": GROUND}));
    assert!(!plan.to_string().contains("req:lamps"), "{plan}");
}

/// The answer is made from the plan and the needs, whatever else the design holds.
#[test]
fn what_is_read_for_it_does_not_grow_with_the_design() {
    let read = |others: usize| {
        let s = pavilion();
        for of in (0..others).collect::<Vec<_>>().chunks(100) {
            let nodes: Vec<Value> = of
                .iter()
                .map(|n| {
                    json!({"node_type": "Requirement", "id": format!("req:other-{n}"),
                        "props": {"name": format!("Another need, {n}"), "statement": "Something else.", "status": "proposed"}})
                })
                .collect();
            s.ok("create_nodes", json!({"nodes": nodes}));
        }
        let edges = json!({"edges": [{"tool": "schedule_for",
            "arguments": {"item_id": "req:lamps", "target_id": GROUND}}]});
        let (reply, trace) = traced(&s.program, &s.design, "draw_edges", edges, &s.facts);
        assert!(!said(&data(&reply)).is_null());
        trace.increment_reads
    };
    assert_eq!(read(0), read(600));
}
