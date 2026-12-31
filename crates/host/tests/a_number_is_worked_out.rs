//! A number is worked out in the call that saves it, its calculation kept, and it follows the quantities it came from
//! (interface 10, section 11), through the program's own stages: a small drone, from its parts' weights to a decision.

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

/// A design with the weights of a drone's parts and the thrust of its motors, each with where it came from.
struct Drone {
    program: Program,
    design: OpenDesign,
    session: Increments,
}

impl Drone {
    fn new() -> Self {
        let drone = Self {
            program: Program::new(callpath::VERSION).expect("the call path"),
            design: empty_design("a-small-drone"),
            session: Increments::default(),
        };
        let who = json!({"node_type": "Contributor", "id": "who:tester",
            "props": {"name": "T", "contributor_type": "human"}});
        data(&call(
            &drone.program,
            &drone.design,
            "create_node",
            who,
            &CallFacts::nobody_named(),
        ));
        for (id, name, limit, unit) in [
            ("con:frame", "Weight of the frame", 62.0, "g"),
            ("con:battery", "Weight of the battery", 0.09, "kg"),
            ("con:thrust", "What the four motors lift", 480.0, "g"),
        ] {
            drone.ok(
                "add_constraint",
                json!({"id": id, "name": name, "statement": name, "limit": limit, "unit": unit,
                    "direction": "setpoint", "limit_basis": "measured", "limit_source": "the kitchen scale"}),
            );
        }
        drone
    }

    fn ask(&self, tool: &str, a: Value) -> Result<CallToolResult, ErrorData> {
        let facts = facts(&self.session);
        call(&self.program, &self.design, tool, a, &facts)
    }

    fn ok(&self, tool: &str, a: Value) -> Value {
        data(&self.ask(tool, a))
    }

    fn holds(&self, id: &str) -> Value {
        self.ok("get_node", json!({"id": id}))["node"]["properties"].clone()
    }

    /// The total weight, worked out from the parts, and a decision that rests on it.
    fn with_a_total_and_a_decision(self) -> Self {
        let total = self.ok(
            "add_constraint",
            json!({"id": "con:total", "name": "Weight of the whole drone", "statement": "What it weighs ready to fly.",
                "calculation": {"formula": "frame + battery", "result": "total", "unit": "g",
                    "inputs": [{"name": "frame", "from": "con:frame"}, {"name": "battery", "from": "con:battery"}]}}),
        );
        assert_eq!(total["worked_out"][0]["value"], "152 g", "{total}");
        let decided = self.ok(
            "add_decision",
            json!({"id": "dec:motors", "name": "The four small motors", "decision": "The four small motors stay.",
                "calculations": [{"result": "lift", "formula": "thrust / total",
                    "inputs": [{"name": "thrust", "from": "con:thrust"}, {"name": "total", "from": "con:total"}]}]}),
        );
        let lift = &decided["worked_out"][0];
        assert_eq!(lift["exact"], "60/19", "{decided}");
        assert_eq!(lift["calculation"], "art:calculation:dec:motors:lift");
        self
    }
}

#[test]
fn a_changed_weight_is_followed_to_the_total_and_the_decision_in_the_same_write() {
    let drone = Drone::new().with_a_total_and_a_decision();
    let reply = drone.ok(
        "add_constraint",
        json!({"id": "con:battery", "limit": 0.098}),
    );
    assert_eq!(drone.holds("con:total")["limit"], json!(160.0));
    let again = reply["worked_out_again"].as_array().unwrap();
    let find = |result: &str| again.iter().find(|a| a["result"] == result).unwrap();
    assert_eq!(find("total")["now"], "160 g");
    assert_eq!(find("total")["rests_on_it"], json!(["con:total"]));
    assert_eq!(find("lift")["now"], "3");
    assert_eq!(find("lift")["rests_on_it"], json!(["dec:motors"]));
    let kept = json!({"id": "art:calculation:con:total"});
    let kept = drone.ok("get_node", kept)["node"].clone();
    assert_eq!(kept["run_again"]["reads"], "holds", "{kept}");
    assert_eq!(kept["run_again"]["gives"][0]["value"], "160 g");
    // Nothing is owed a re-run, since it was done.
    let status = drone.ok("loop_status", json!({"budget_chars": 200_000}));
    assert!(!status.to_string().contains("quantity_changed"), "{status}");
}

/// What the increment is to show: one weight is changed, and the total, the margin and the decision resting on it are all
/// named in the reply of that one call.
#[test]
fn a_changed_weight_names_the_total_the_margin_and_the_decision_on_it() {
    let drone = Drone::new();
    for part in ["cmp:frame", "cmp:battery"] {
        drone.ok(
            "add_component",
            json!({"id": part, "name": part, "description": "A part of the drone."}),
        );
    }
    let new = drone.ok(
        "add_constraint",
        json!({"id": "con:mass", "name": "All-up mass", "statement": "It may weigh no more than this.", "limit": 180.0,
            "unit": "g", "margin": 25.0, "limit_source": "the rules of the race", "constrains": [
                {"target_id": "cmp:frame", "source": "con:frame"},
                {"target_id": "cmp:battery", "source": "con:battery"}]}),
    );
    let budget = &new["budgets_moved"][0];
    assert_eq!(
        (&budget["total"], &budget["left"]),
        (&json!(152.0), &json!(28.0)),
        "{new}"
    );
    assert_eq!(
        (&budget["margin_is_kept"], budget.get("was")),
        (&json!(true), None)
    );
    drone.ok(
        "add_decision",
        json!({"id": "dec:battery", "name": "The big battery", "decision": "The big battery stays.",
            "calculations": [{"result": "share", "formula": "battery / mass",
                "inputs": [{"name": "battery", "from": "con:battery"}, {"name": "mass", "from": "con:mass"}]}]}),
    );
    let heavier = drone.ok(
        "add_constraint",
        json!({"id": "con:battery", "limit": 0.098}),
    );
    let budget = &heavier["budgets_moved"][0];
    assert_eq!(
        (&budget["total"], &budget["left"]),
        (&json!(160.0), &json!(20.0)),
        "{heavier}"
    );
    assert_eq!(
        (&budget["margin_is_kept"], &budget["reads"]),
        (&json!(false), &json!("within"))
    );
    assert_eq!(
        budget["was"],
        json!({"total": 152.0, "left": 28.0, "reads": "within"})
    );
    assert_eq!(budget["rests_on_it"], json!(["dec:battery"]));
    assert_eq!(
        heavier["worked_out_again"][0]["rests_on_it"],
        json!(["dec:battery"])
    );
    let whole = drone.ok("closure_report", json!({}));
    assert_eq!(whole["each_budget"][0]["left"], 20.0, "{whole}");
}

/// A decision's number is named in the reply of the call that states it, and never refused; it is named no more once the
/// calculation is kept, a quantity gives it, or the person said whose word it is.
#[test]
fn a_decisions_number_is_named_until_it_has_an_origin() {
    let drone = Drone::new();
    let decide = |more: Value| {
        let mut call = json!({"id": "dec:flight", "name": "Short flights", "status": "accepted", "approver": "who:tester",
            "decision": "It flies with the 90 g battery for 7 minutes, from a cell bought for $12."});
        call.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        drone.ok("add_decision", call)
    };
    let numbers = |field: &Value| -> Vec<String> {
        let of = field["decisions"][0]["numbers"].as_array();
        let all = of.into_iter().flatten();
        all.map(|n| n["number"].as_str().unwrap().to_string())
            .collect()
    };
    let owed = || {
        let status = drone.ok("loop_status", json!({"budget_chars": 200_000}));
        numbers(&status["numbers_with_no_origin"])
    };
    let said = decide(json!({}));
    assert_eq!(
        numbers(&said["origin_not_said"]),
        ["90 g", "7 min", "$12"],
        "{said}"
    );
    assert_eq!(drone.holds("dec:flight")["status"], "accepted");
    assert_eq!(owed(), ["90 g", "7 min", "$12"]);
    let worked_out = decide(json!({"calculations": [{"result": "flight", "unit": "min",
        "formula": "charge / current",
        "inputs": [{"name": "charge", "value": "0.7 Ah", "source": "the cell's data sheet"},
            {"name": "current", "value": "6 A", "source": "measured on the stand"}]}]}));
    assert_eq!(
        numbers(&worked_out["origin_not_said"]),
        ["90 g", "$12"],
        "{worked_out}"
    );
    drone.ok(
        "record_finding",
        json!({"id": "fact:cell", "name": "The cell on the scale", "fact_type": "finding", "basis": "measured",
            "statement": "The cell weighs 90 g.", "subject_id": "dec:flight"}),
    );
    assert_eq!(owed(), ["$12"]);
    let status = drone.ok("loop_status", json!({"budget_chars": 200_000}));
    let under = &status["numbers_with_no_origin"]["decisions"][0]["numbers"][0]["answer_under"];
    let answered = drone.ok(
        "acknowledge_gaps",
        json!({"gaps": [{"gap_id": under, "affected_ids": ["dec:flight"],
            "reason": "I paid it at the counter.", "approver": "who:tester"}]}),
    );
    let row = &answered["recorded_answers"][0];
    assert_eq!(
        (&row["number"], &row["origin_is_answered"]),
        (&json!("$12"), &json!(true)),
        "{answered}"
    );
    assert!(owed().is_empty());
}

#[test]
fn a_number_follows_whichever_tool_changes_it() {
    let drone = Drone::new().with_a_total_and_a_decision();
    let mut whole = drone.holds("con:frame");
    whole["limit"] = json!(70.0);
    let whole: Map<String, Value> = whole
        .as_object()
        .unwrap()
        .iter()
        .filter(|(k, _)| ["name", "statement", "limit", "unit", "direction"].contains(&k.as_str()))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let node = json!({"node_type": "Constraint", "id": "con:frame", "props": whole});
    let reply = drone.ok("create_nodes", json!({"nodes": [node]}));
    assert_eq!(drone.holds("con:total")["limit"], json!(160.0), "{reply}");
    assert_eq!(
        reply["worked_out_again"].as_array().map(Vec::len),
        Some(2),
        "{reply}"
    );
}

#[test]
fn a_calculation_refused_writes_nothing_and_names_the_units() {
    let drone = Drone::new();
    let refused = drone.ask(
        "add_decision",
        json!({"id": "dec:x", "name": "X", "decision": "X.", "calculations": [{"result": "sum", "formula": "frame + span",
            "inputs": [{"name": "frame", "from": "con:frame"}, {"name": "span", "value": "250 mm", "source": "the plan"}]}]}),
    );
    let words = bytes(&refused);
    assert!(words.contains("Nothing was written"), "{words}");
    let gone = bytes(&drone.ask("get_node", json!({"id": "dec:x"})));
    assert!(
        gone.contains("dec:x") && !gone.contains("\"properties\""),
        "{gone}"
    );
}
