//! A change names the steps it finishes, each reads done by its own evidence, and the write that leaves an increment with
//! nothing open asks whether to close it (the owner's word of 2026-12-28; interface 10, section 11, "`add_change_event`:
//! the argument `finishes`"), through the program's own stages, on a plan for a garden wall.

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

const WALL: &str = "epoch:the-wall";

impl Session {
    /// A design with one open increment that holds the steps named, which are there already.
    fn new() -> Self {
        let made = Session {
            program: Program::new(callpath::VERSION).expect("the call path"),
            design: empty_design("0123456789abcdef"),
            facts: facts(&Increments::default()),
        };
        for (id, name) in [("who:tester", "T"), ("who:owner", "The owner")] {
            let who = json!({"node_type": "Contributor", "id": id,
                "props": {"name": name, "contributor_type": "human"}});
            let reply = call(
                &made.program,
                &made.design,
                "create_node",
                who,
                &CallFacts::nobody_named(),
            );
            data(&reply);
        }
        made.ok(
            "add_epoch",
            json!({"id": WALL, "name": "The garden wall", "status": "planned",
                "epoch_type": "milestone", "sequence": 1}),
        );
        made
    }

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

    fn plan(&self, steps: &[&str]) {
        let steps: Vec<Value> = steps.iter().map(|s| json!({"item_id": s})).collect();
        self.ok("plan_epoch", json!({"id": WALL, "steps": steps}));
    }

    fn change(&self, finishes: Value) -> Value {
        self.ok("add_change_event", changed("chg:one", finishes))
    }

    fn outcome(&self, step: &str) -> String {
        let delta = self.ok("arrival_delta", json!({"target_id": WALL}));
        ["items", "added_after_baseline"]
            .iter()
            .flat_map(|list| delta[*list].as_array().expect("a list").clone())
            .find(|item| item["item_id"] == step)
            .unwrap_or_else(|| panic!("no {step} in {delta}"))["outcome"]
            .as_str()
            .expect("an outcome")
            .to_string()
    }
}

fn changed(id: &str, finishes: Value) -> Value {
    json!({"id": id, "name": "The wall stands", "change_type": "new_feature", "answers": [], "finishes": finishes})
}

#[test]
fn a_function_named_finished_says_what_it_lacks_and_reads_done_once_it_is_shown() {
    let s = Session::new();
    s.ok(
        "add_capability",
        json!({"id": "cap:keep-wind-out", "name": "Keep the wind out", "description": "Shelter."}),
    );
    s.ok(
        "add_capability",
        json!({"id": "cap:drain", "name": "Let water through", "description": "Drainage."}),
    );
    s.plan(&["cap:keep-wind-out", "cap:drain"]);

    let reply = s.change(json!([{"item_id": "cap:keep-wind-out"}]));
    let step = &reply["finishes"][0];
    assert_eq!(
        (&step["reads_done"], &step["epoch_id"]),
        (&json!(false), &json!(WALL))
    );
    let missing = step["missing"].to_string();
    assert!(
        missing.contains("link_artifact") && missing.contains("add_verification"),
        "{missing}"
    );
    assert_eq!(reply["changed"][0]["node_id"], "cap:keep-wind-out");
    assert_eq!(s.outcome("cap:keep-wind-out"), "outstanding");

    s.ok(
        "link_artifact",
        json!({"artifact_id": "art:wall", "name": "The wall", "artifact_type": "document",
        "location": "wall.md", "target_id": "cap:keep-wind-out"}),
    );
    s.ok(
        "add_verification",
        json!({"id": "ver:candle", "name": "A candle stays lit", "method": "demonstration",
        "status": "passing", "verifies": [{"target_id": "cap:keep-wind-out"}]}),
    );
    let reply = s.change(json!([{"item_id": "cap:keep-wind-out"}]));
    assert_eq!(
        reply["finishes"],
        json!([{"item_id": "cap:keep-wind-out", "epoch_id": WALL, "reads_done": true}])
    );
    assert!(reply["increment"].get("nothing_left").is_none(), "{reply}");
    assert_eq!(s.outcome("cap:keep-wind-out"), "delivered");
}

#[test]
fn a_change_that_touches_a_step_and_does_not_name_it_is_asked_about_it() {
    let s = Session::new();
    s.ok(
        "add_capability",
        json!({"id": "cap:drain", "name": "Let water through", "description": "Drainage."}),
    );
    s.plan(&["cap:drain"]);
    s.ok(
        "link_artifact",
        json!({"artifact_id": "art:pipe", "name": "The pipe", "artifact_type": "document",
        "location": "pipe.md", "target_id": "cap:drain"}),
    );

    // The change names the file; the step is what the file realizes.
    let mut a = changed("chg:pipe", Value::Null);
    a["affected"] = json!([{"node_id": "art:pipe"}]);
    let asked = s.ok("add_change_event", a.clone());
    assert!(asked.get("finishes").is_none(), "{asked}");
    let steps = &asked["steps_not_named"];
    assert_eq!(steps["count"], 1);
    assert_eq!(
        steps["items"],
        json!([{"item_id": "cap:drain", "name": "Let water through", "epoch_id": WALL}])
    );
    assert!(steps["ask"].as_str().unwrap().contains("'chg:pipe'"));

    // Named, it is answered and not asked about; done, it is not asked about at all.
    a["finishes"] = json!([{"item_id": "cap:drain"}]);
    let named = s.ok("add_change_event", a.clone());
    assert!(named.get("steps_not_named").is_none(), "{named}");
    s.ok(
        "add_verification",
        json!({"id": "ver:rain", "name": "A bucket runs off", "status": "passing",
        "verifies": [{"target_id": "cap:drain"}]}),
    );
    a["finishes"] = Value::Null;
    a["id"] = json!("chg:later");
    assert!(s.ok("add_change_event", a).get("steps_not_named").is_none());
}

#[test]
fn an_idea_reads_done_by_what_it_became_and_only_by_what_is_scheduled_with_it() {
    let s = Session::new();
    s.ok("add_decision", json!({"id": "dec:shelter", "name": "A sheltered corner", "kind": "exploratory",
        "decision": "Build a wall to sit behind.", "no_relation_note": "The first one.", "status": "accepted",
        "approver": "who:owner"}));
    s.plan(&["dec:shelter"]);
    let reply = s.change(json!([{"item_id": "dec:shelter"}]));
    assert!(
        reply["finishes"][0]["missing"][0]
            .as_str()
            .unwrap()
            .contains("`became`"),
        "{reply}"
    );

    // Something it became that is scheduled nowhere says nothing of this increment.
    s.ok(
        "add_capability",
        json!({"id": "cap:elsewhere", "name": "Cast shade", "description": "Shade.",
        "status": "realized"}),
    );
    s.ok(
        "create_edge",
        json!({"edge_type": "EVOLVES_INTO", "from_id": "dec:shelter", "to_id": "cap:elsewhere"}),
    );
    s.ok(
        "add_verification",
        json!({"id": "ver:shade", "name": "It is cool", "status": "passing",
        "verifies": [{"target_id": "cap:elsewhere"}]}),
    );
    assert_eq!(s.outcome("dec:shelter"), "outstanding");

    s.ok(
        "add_capability",
        json!({"id": "cap:keep-wind-out", "name": "Keep the wind out", "description": "Shelter."}),
    );
    let reply = s.change(json!([{"item_id": "dec:shelter", "became": ["cap:keep-wind-out"]}]));
    let drawn = reply["edges_drawn"].to_string();
    assert!(
        drawn.contains("dec:shelter EVOLVES_INTO cap:keep-wind-out")
            && drawn.contains(&format!("cap:keep-wind-out SCHEDULED_FOR {WALL}")),
        "{drawn}"
    );
    assert_eq!(reply["finishes"][0]["reads_done"], false);
    assert!(
        reply["finishes"][0]["missing"]
            .to_string()
            .contains("'cap:keep-wind-out'"),
        "{reply}"
    );
    assert!(
        reply.get("steps_not_named").is_none(),
        "naming the idea named what it became: {reply}"
    );

    s.ok(
        "link_artifact",
        json!({"artifact_id": "art:wall", "name": "The wall", "artifact_type": "document",
        "location": "wall.md", "target_id": "cap:keep-wind-out"}),
    );
    // The write that shows the last step done is the one that asks, and it names no step itself.
    let last = s.ok(
        "add_verification",
        json!({"id": "ver:candle", "name": "A candle stays lit", "status": "passing",
        "verifies": [{"target_id": "cap:keep-wind-out"}]}),
    );
    let left = &last["increment"]["nothing_left"][0];
    assert_eq!(
        (&left["epoch_id"], &left["steps_done"]),
        (&json!(WALL), &json!(2)),
        "{last}"
    );
    assert!(left["ask"].as_str().unwrap().contains("Ask the owner"));
    assert_eq!(s.outcome("dec:shelter"), "delivered");
    // Asked once; the increment itself is as it was.
    let again = s.change(json!([{"item_id": "dec:shelter"}]));
    assert_eq!(again["finishes"][0]["reads_done"], true);
    assert!(again["increment"].get("nothing_left").is_none(), "{again}");
    let epoch = s.ok("get_node", json!({"id": WALL}));
    assert_eq!(epoch["node"]["properties"]["status"], "planned");
}

#[test]
fn a_check_reads_done_when_it_passes_and_a_decision_when_it_is_accepted() {
    let s = Session::new();
    s.ok(
        "add_capability",
        json!({"id": "cap:stand", "name": "Stand", "description": "It stands."}),
    );
    s.ok(
        "add_verification",
        json!({"id": "ver:push", "name": "Push it", "verifies": [{"target_id": "cap:stand"}]}),
    );
    s.ok(
        "add_decision",
        json!({"id": "dec:stone", "name": "Which stone", "kind": "choice", "decision": "Open."}),
    );
    s.ok(
        "add_decision",
        json!({"id": "dec:unsaid", "name": "Which gate", "decision": "Oak.", "status": "accepted",
        "approver": "who:owner"}),
    );
    s.ok(
        "add_decision",
        json!({"id": "dec:moat", "name": "A moat", "kind": "exploratory", "decision": "Dig one.",
        "no_relation_note": "None."}),
    );
    s.plan(&["ver:push", "dec:stone", "dec:unsaid", "dec:moat"]);
    let named = |id: &str| json!([{"item_id": id}]);
    for (id, says) in [
        ("ver:push", "`planned`"),
        ("dec:stone", "`proposed`"),
        ("dec:moat", "`proposed`"),
    ] {
        let reply = s.change(named(id));
        let missing = reply["finishes"][0]["missing"].to_string();
        assert!(missing.contains(says), "{id}: {missing}");
        assert_eq!(s.outcome(id), "outstanding");
    }
    s.ok(
        "set_verification_status",
        json!({"verification_id": "ver:push", "status": "passing"}),
    );
    s.ok(
        "set_decision_status",
        json!({"decision_id": "dec:stone", "status": "accepted", "approver": "who:owner"}),
    );
    s.ok(
        "set_decision_status",
        json!({"decision_id": "dec:moat", "status": "rejected"}),
    );
    assert_eq!(s.outcome("ver:push"), "delivered");
    assert_eq!(s.outcome("dec:stone"), "delivered");
    assert_eq!(
        s.outcome("dec:moat"),
        "discontinued",
        "nobody owes an idea that was turned down"
    );
    // One that does not say it is an idea is a ruling that was due, and it was given.
    assert_eq!(s.outcome("dec:unsaid"), "delivered");
}

#[test]
fn what_is_no_step_is_refused_and_nothing_is_written() {
    let s = Session::new();
    s.ok(
        "add_capability",
        json!({"id": "cap:stand", "name": "Stand", "description": "It stands."}),
    );
    s.ok(
        "add_capability",
        json!({"id": "cap:hold", "name": "Hold ivy", "description": "It holds ivy."}),
    );
    s.plan(&["cap:stand"]);
    for (finishes, says) in [
        (
            json!([{"item_id": "cap:hold"}]),
            "scheduled for no open increment",
        ),
        (json!([{"item_id": "cap:none"}]), "cap:none"),
        (
            json!([{"item_id": "cap:stand"}, {"item_id": "cap:stand"}]),
            "named twice",
        ),
        (
            json!([{"item_id": "cap:stand", "became": ["cap:hold"]}]),
            "`became` goes with an idea",
        ),
    ] {
        let words = s
            .call("add_change_event", changed("chg:no", finishes))
            .unwrap_err();
        assert!(words.contains(says), "{words}");
        assert!(s.ok("get_node", json!({"id": "chg:no"}))["node"].is_null());
    }
}
