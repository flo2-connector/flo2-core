//! A design holds risks, and says what one that happened threatened (interface 10, section 11, "A risk, and what it asks"), through
//! the program's own stages: a small street festival, made new and made before risks were kept.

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

/// An empty design in memory, put together as the program puts one together; `made_under` an earlier version of the schema where
/// one is given, as a program that knew no later one left it.
fn empty_design(id: &str, made_under: Option<u8>) -> OpenDesign {
    let store =
        Store::open(&Place::Memory, &callpath::key_spaces(), OpenMode::MakeNew).expect("a store");
    let Some(version) = made_under else {
        let new = Some((id.into(), "the increment".into()));
        return callpath::put_together(&Place::Memory, store, new).expect("a design");
    };
    // The design's own record: its id, its name and the version, by name, as `graph` writes them.
    let text = |s: &str| [&[0xa0 | u8::try_from(s.len()).unwrap()], s.as_bytes()].concat();
    let record = [
        vec![0x83],
        text("id"),
        text(id),
        text("name"),
        text("the increment"),
        text("schema_version"),
        vec![version],
    ]
    .concat();
    let mut first = store::Batch::new();
    first.put("meta", b"design", record);
    store.commit(first).expect("the design's own record");
    callpath::put_together(&Place::Memory, store, None).expect("a design")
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

struct Festival {
    program: Program,
    design: OpenDesign,
    session: Increments,
}

impl Festival {
    fn new(made_under: Option<u8>) -> Self {
        let festival = Self {
            program: Program::new(callpath::VERSION).expect("the call path"),
            design: empty_design("a-street-festival", made_under),
            session: Increments::default(),
        };
        let who = json!({"node_type": "Contributor", "id": "who:tester",
            "props": {"name": "T", "contributor_type": "human"}});
        data(&call(
            &festival.program,
            &festival.design,
            "create_node",
            who,
            &CallFacts::nobody_named(),
        ));
        festival.ok(
            "add_component",
            json!({"id": "cmp:lights", "name": "The lights", "description": "They light the street after dark."}),
        );
        festival
    }

    fn call(&self, tool: &str, a: Value) -> Result<CallToolResult, ErrorData> {
        call(&self.program, &self.design, tool, a, &facts(&self.session))
    }

    fn ok(&self, tool: &str, a: Value) -> Value {
        data(&self.call(tool, a))
    }

    /// The words of a call that is refused.
    fn refused(&self, tool: &str, a: Value) -> String {
        let answer = self.call(tool, a);
        assert!(
            answer.as_ref().map_or(true, |r| r.is_error == Some(true)),
            "not refused: {}",
            bytes(&answer)
        );
        bytes(&answer)
    }

    fn loops(&self) -> Value {
        self.ok("loop_status", json!({"budget_chars": 200_000}))
    }

    /// The version its store says it was made under, and the one it says it is under now: what an older program looks at.
    fn store_says(&self) -> (Option<u32>, Option<u32>) {
        let design = self.design.design();
        (design.made_under(), design.written_under())
    }

    /// The version and the number of record types an export says the design has.
    fn stamp(&self) -> (Value, bool) {
        let stamp = self.ok("export_graph", json!({}))["stamp"].clone();
        let names_a_risk = stamp.to_string().contains("\"Risk\"");
        (stamp["schema_version"].clone(), names_a_risk)
    }
}

fn the_power_may_fail() -> Value {
    json!({"node_type": "Risk", "id": "risk:power", "props": {"name": "The generator fails",
        "likelihood": "medium", "consequence": "high", "owner": "The electrician"}})
}

fn the_owners_word(id: &str) -> Value {
    json!({"id": id, "name": "This design may hold risks", "decision": "It may hold risks from now on.",
        "status": "accepted", "approver": "who:tester", "moves_schema_to": 2})
}

#[test]
fn a_design_made_new_holds_risks_and_the_write_that_says_one_happened_names_what_it_threatened() {
    let festival = Festival::new(None);
    assert!(festival.loops().get("risks").is_none());
    let made = festival.ok("create_node", the_power_may_fail());
    assert!(made.get("a_risk_happened").is_none(), "{made}");
    festival.ok(
        "create_edge",
        json!({"edge_type": "RISKS", "from_id": "risk:power", "to_id": "cmp:lights", "props": {"severity": "high"}}),
    );
    // Nothing answers it: a question, and the design is no less clean for it.
    let status = festival.loops();
    let ask = &status["risks"]["to_ask"];
    assert_eq!(
        (&status["risks"]["open"], &ask["count"]),
        (&json!(1), &json!(1)),
        "{status}"
    );
    let lacks = ask["first"][0]["lacks"].as_object().unwrap();
    assert_eq!(lacks.keys().collect::<Vec<_>>(), ["answer"]);
    let answered = festival.ok(
        "acknowledge_gaps",
        json!({"gaps": [{"gap_id": lacks["answer"], "affected_ids": ["risk:power"],
            "reason": "We take it: it is one evening.", "approver": "who:tester"}]}),
    );
    let row = &answered["recorded_answers"][0];
    assert_eq!(
        (&row["risk_id"], &row["needs_none"]),
        (&json!("risk:power"), &json!("answer")),
        "{answered}"
    );
    // Nothing is left to ask, and it is named as long as it is open.
    let before = festival.loops();
    assert!(before["risks"].get("to_ask").is_none(), "{before}");
    let watched = &before["risks"]["watched"];
    assert_eq!(
        (&watched["count"], &watched["first"][0]["risk"]),
        (&json!(1), &json!("risk:power")),
        "{before}"
    );

    let reply = festival.ok(
        "create_node",
        json!({"node_type": "Risk", "id": "risk:power", "props": {"status": "happened", "happened_at": "2026-08-14"}}),
    );
    let one = &reply["a_risk_happened"]["risks"][0];
    assert_eq!(
        (&one["risk"], &one["happened_at"], &one["threatened"]),
        (&json!("risk:power"), &json!("2026-08-14"), &json!(1)),
        "{reply}"
    );
    assert_eq!(
        one["first"],
        json!([{"node_id": "cmp:lights", "node_type": "Component", "name": "The lights"}])
    );
    let status = festival.loops();
    assert_eq!(status["clean"], false);
    let owed = &status["risks"]["happened"];
    assert_eq!(
        (&owed["count"], &owed["of_risks"]),
        (&json!(1), &json!(1)),
        "{status}"
    );
    let under = &owed["risks"][0]["first"][0]["answer_under"];
    festival.ok(
        "acknowledge_gaps",
        json!({"gaps": [{"gap_id": under, "affected_ids": ["cmp:lights", "risk:power"],
            "reason": "They run from the town's supply now.", "approver": "who:tester"}]}),
    );
    assert!(festival.loops().get("risks").is_none());
}

/// A design made before risks were kept: its owner is asked, their word is a decision, and it can be taken back until a risk is
/// written.
#[test]
fn a_design_made_before_holds_none_until_its_owner_says_so() {
    let festival = Festival::new(Some(1));
    assert_eq!(festival.stamp(), (json!(1), false));
    let words = festival.refused("create_node", the_power_may_fail());
    for said in [
        "under version 1",
        "came with version 2",
        "moves_schema_to",
        "Ask them",
        "Nothing already in it changes",
    ] {
        assert!(words.contains(said), "{said}: {words}");
    }
    let many = festival.refused("create_nodes", json!({"nodes": [the_power_may_fail()]}));
    assert!(many.contains("under version 1"), "{many}");

    // A word that is only proposed moves nothing.
    let mut proposed = the_owners_word("dec:risks");
    proposed["status"] = json!("proposed");
    proposed.as_object_mut().unwrap().remove("approver");
    let reply = festival.ok("add_decision", proposed);
    assert!(!reply.to_string().contains("undeclared"), "{reply}");
    festival.refused("create_node", the_power_may_fail());
    assert_eq!(festival.store_says(), (Some(1), Some(1)));

    let settle = json!({"decision_id": "dec:risks", "status": "accepted", "approver": "who:tester",
        "acted_at": "2026-12-31", "chose": "Yes, it may."});
    festival.ok("set_decision_status", settle.clone());
    assert_eq!(festival.stamp(), (json!(2), true));
    assert_eq!(festival.store_says(), (Some(1), Some(2)));
    // Taken back, and given again.
    festival.ok(
        "set_decision_status",
        json!({"decision_id": "dec:risks", "status": "proposed"}),
    );
    assert_eq!(festival.stamp(), (json!(1), false));
    assert_eq!(festival.store_says(), (Some(1), Some(1)));
    festival.ok("set_decision_status", settle);
    festival.ok("create_node", the_power_may_fail());

    // Now it is leaned on.
    let kept = festival.refused(
        "set_decision_status",
        json!({"decision_id": "dec:risks", "status": "proposed"}),
    );
    assert!(kept.contains("1 of type Risk"), "{kept}");
    let kept = festival.refused(
        "delete_node",
        json!({"node_type": "Decision", "id": "dec:risks"}),
    );
    assert!(kept.contains("1 of type Risk"), "{kept}");
    assert_eq!(festival.store_says(), (Some(1), Some(2)));
    festival.ok(
        "delete_node",
        json!({"node_type": "Risk", "id": "risk:power"}),
    );
    festival.ok(
        "delete_node",
        json!({"node_type": "Decision", "id": "dec:risks"}),
    );
    assert_eq!(festival.stamp(), (json!(1), false));
    assert_eq!(festival.store_says(), (Some(1), Some(1)));
}

#[test]
fn a_decision_moves_a_design_only_to_a_later_version_there_is() {
    let festival = Festival::new(Some(1));
    for (version, said) in [
        (3, "one of [1, 2]"),
        (1, "under version 1 of the schema already"),
    ] {
        let mut word = the_owners_word("dec:risks");
        word["moves_schema_to"] = json!(version);
        let words = festival.refused("add_decision", word);
        assert!(words.contains(said), "{words}");
    }
    // A decision that was accepted for something else is not made the owner's word on this.
    festival.ok(
        "add_decision",
        json!({"id": "dec:band", "name": "A band plays", "decision": "The town's own band.",
            "status": "accepted", "approver": "who:tester"}),
    );
    let words = festival.refused(
        "add_decision",
        json!({"id": "dec:band", "name": "A band plays", "moves_schema_to": 2}),
    );
    assert!(words.contains("accepted without it"), "{words}");
    // A design made new is there already.
    let words = Festival::new(None).refused("add_decision", the_owners_word("dec:risks"));
    assert!(
        words.contains("under version 2 of the schema already"),
        "{words}"
    );
}

/// A file is held to the same as a write, and one that brings the owner's word brings what it allows.
#[test]
fn a_file_that_brings_a_risk_is_refused_without_the_owners_word() {
    let held = Festival::new(Some(1));
    held.ok("add_decision", the_owners_word("dec:risks"));
    held.ok("create_node", the_power_may_fail());
    let whole = held.ok("export_graph", json!({}));

    let mut without = whole.clone();
    let records = without["nodes"].as_array_mut().unwrap();
    let all = records.len();
    records.retain(|n| n["node_id"] != "dec:risks");
    assert_eq!(records.len(), all - 1, "the owner's word is taken out");
    without["edges"]
        .as_array_mut()
        .unwrap()
        .retain(|e| e["from_id"] != "dec:risks" && e["to_id"] != "dec:risks");
    let send = |d: &Value| json!({"document": d});
    let other = Festival::new(Some(1));
    let words = other.refused("import_graph", send(&without));
    assert!(words.contains("under version 1"), "{words}");
    assert_eq!(other.store_says(), (Some(1), Some(1)));
    assert_eq!(
        other.ok("scan_nodes", json!({"node_type": "Risk"}))["count"],
        0
    );
    let brought = other.ok("import_graph", send(&whole));
    assert_eq!(
        other.ok("scan_nodes", json!({"node_type": "Risk"}))["count"],
        1,
        "{brought}"
    );
    assert_eq!(other.stamp(), (json!(2), true));
    assert_eq!(other.store_says(), (Some(1), Some(2)));
}
