//! A failed run takes the claim back in every report, though no status is changed, until a run passes (interface 10, section 11,
//! "What a failed run takes back"), through the program's own stages: a village hall and its alarm.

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

struct Hall {
    program: Program,
    design: OpenDesign,
    session: Increments,
}

impl Hall {
    /// The hall's alarm wakes the caretaker, built, and shown by a monthly drill.
    fn new() -> Self {
        let hall = Self {
            program: Program::new(callpath::VERSION).expect("the call path"),
            design: empty_design("a-village-hall"),
            session: Increments::default(),
        };
        let who = json!({"node_type": "Contributor", "id": "who:tester",
            "props": {"name": "T", "contributor_type": "human"}});
        data(&call(
            &hall.program,
            &hall.design,
            "create_node",
            who,
            &CallFacts::nobody_named(),
        ));
        hall.ok(
            "add_capability",
            json!({"id": "cap:wake", "name": "Wake the caretaker", "description": "The bell rings at the bed."}),
        );
        hall.ok(
            "add_artifact",
            json!({"id": "art:panel", "name": "The alarm panel", "artifact_type": "asset", "location": "hall/panel"}),
        );
        hall.ok(
            "draw_edges",
            json!({"edges": [{"tool": "realizes",
                "arguments": {"artifact_id": "art:panel", "target_id": "cap:wake", "completeness": "complete"}}]}),
        );
        hall.ok(
            "add_verification",
            json!({"id": "ver:drill", "name": "The monthly drill", "method": "test", "status": "passing",
                "verifies": [{"target_id": "cap:wake"}]}),
        );
        hall.ok(
            "set_capability_status",
            json!({"capability_id": "cap:wake", "status": "verified"}),
        );
        hall
    }

    fn answer(&self, tool: &str, a: Value) -> Result<CallToolResult, ErrorData> {
        call(&self.program, &self.design, tool, a, &facts(&self.session))
    }

    fn ok(&self, tool: &str, a: Value) -> Value {
        data(&self.answer(tool, a))
    }

    /// A run of the drill is fed back.
    fn ran(&self, outcome: &str, on: &str) {
        self.ok(
            "reconcile_verification",
            json!({"observed": [{"verification_id": "ver:drill", "outcome": outcome}],
                "record_events": true, "detected_at": on}),
        );
    }

    fn loops(&self) -> Value {
        self.ok("loop_status", json!({"budget_chars": 200_000}))
    }

    /// Whether the gap that says nothing proves the function is open, and its evidence.
    fn unproven(&self) -> Option<String> {
        let found = self.ok("detect_gaps", json!({"budget_chars": 200_000}));
        let gaps = found["items"].as_array().expect("the findings").clone();
        let mut its = gaps
            .into_iter()
            .filter(|g| g["gap_source"] == "status_contradiction");
        its.next()
            .map(|g| g["evidence"].as_str().unwrap().to_string())
    }
}

#[test]
fn a_failed_run_takes_the_claim_back_until_a_run_passes() {
    let hall = Hall::new();
    let before = hall.loops();
    assert!(before.get("no_longer_shown").is_none(), "{before}");
    let claimed = &before["shown_or_claimed"];
    assert_eq!(
        (
            &claimed["functions_checked"],
            &claimed["shown"],
            &claimed["claimed"]
        ),
        (&json!(1), &json!(0), &json!(1)),
        "a check nobody can run again claims, and shows nothing: {before}"
    );
    assert_eq!(hall.unproven(), None);

    for (outcome, on) in [("failed", "2026-12-05"), ("skipped", "2026-12-06")] {
        hall.ran(outcome, on);
        let status = hall.loops();
        assert_eq!(status["clean"], false);
        let row = &status["no_longer_shown"]["first"][0];
        assert_eq!(
            (&row["check"], &row["failed_on"], &row["takes_back"]),
            (&json!("ver:drill"), &json!("2026-12-05"), &json!(1)),
            "{status}"
        );
        assert_eq!(row["first"][0]["node_id"], "cap:wake");
        let evidence = hall.unproven().expect("the claim is asked about");
        assert!(
            evidence
                .contains("'ver:drill' says passing and failed when it last ran, on 2026-12-05"),
            "{evidence}"
        );
        let report = hall.ok("graph_report", json!({"budget_chars": 200_000}));
        assert_eq!(report["no_longer_shown"], status["no_longer_shown"]);
        let document = bytes(&hall.answer("graph_report", json!({"format": "markdown"})));
        assert!(
            document.contains("**The monthly drill** failed when it last ran, on 2026-12-05"),
            "{document}"
        );
    }
    // No status was changed, and marking the check by hand gives nothing back.
    hall.ok(
        "set_verification_status",
        json!({"verification_id": "ver:drill", "status": "passing"}),
    );
    assert!(hall.loops().get("no_longer_shown").is_some());
    let held = hall.ok("get_node", json!({"id": "cap:wake"}));
    assert_eq!(held["node"]["properties"]["status"], "verified");

    hall.ran("passed", "2026-12-07");
    let after = hall.loops();
    assert!(after.get("no_longer_shown").is_none(), "{after}");
    assert!(
        after.get("shown_or_claimed").is_none(),
        "a run was fed back, so it can be run again: {after}"
    );
    assert_eq!(hall.unproven(), None);
}
