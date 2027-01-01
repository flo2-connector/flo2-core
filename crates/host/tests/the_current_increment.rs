//! Stage 12 of the call path, through the program's own stages: what every write's reply says about the increment
//! (interface 10, section 11; interface 7, section 4, stage 12; interface 9, section 2).
//!
//! The owner's rule comes first: on a design that holds no open increment, every write is answered byte for byte as
//! it is with the stage left out. One script of calls, which calls every served tool that writes, is run twice on
//! two designs alike, through the call path and through the call path with stage 12 left out. On a design with no
//! open increment the two replies are the same bytes; on a design with one, the first is the second and the one
//! field more. A tool served later that writes fails this test until the script calls it. Since step 3 of the
//! increment "a change leaves something owed" the stage puts a second field on a write's reply, `left_unanswered`,
//! only when the write left something unanswered or what it left could not be read: such a reply is the reply with
//! the stage left out and that field more, and the script's writes that hold it are named.
//!
//! The rest holds what the stage is handed: that a read and a refusal never hold the field and move no count, that
//! `echo` leaves it whole, that `working_on` reaches no handler, and that the memory is the connection's, so two
//! connections on one design do not share a count and one connection keeps a count for each design. The program
//! asks no hub yet (interface 7, stage 1), so a hub with two designs is held here as one connection's memory on
//! two open designs. The field itself, its sentences and the count are held in
//! `crates/tools/tests/increment_on_writes.rs`.
//!
//! The increment's fourth step put two members more in the field, on `add_change_event`'s reply only. The script
//! holds that no other tool's reply has either. And one run of recorded changes on two designs alike, with the stage
//! and with it left out, holds that nothing is stored for them: `loop_status` answers the same on both, and the two
//! exports are the same.
//!
//! The increment's eighth step put one member more in the field: the functions a write left built with no
//! requirement behind them, and one line. A second script, of the writes that can leave a function so, is run the
//! same two ways on a design with an open increment and on one with none. No write is refused; with an increment
//! open each reply is the reply with the stage left out and the one field more, and with none it is the same
//! bytes; `detect_gaps` answers the same on both designs and keeps listing each function; and the two exports are
//! the same.

use std::collections::{BTreeMap, BTreeSet};

use callpath::session::{
    Allows, CallFacts, Connection, Counts, Established, Increments, Named, Stop, WayOfRunning,
};
use callpath::{OpenDesign, Program, Stage, StepFour, Trace};
use rmcp::ErrorData;
use rmcp::model::CallToolResult;
use serde_json::{Map, Value, json};
use store::{OpenMode, Place, Store};

const DESIGN_ID: &str = "0123456789abcdef";

/// The fields `callpath` puts on every write's reply, from the one place they are kept.
fn added_on_every_write() -> Vec<String> {
    let kept: Value = serde_json::from_str(include_str!("../../tools/tests/shared/added.json"))
        .expect("added.json is JSON");
    kept["on_every_write"]
        .as_array()
        .expect("added.json holds `on_every_write`")
        .iter()
        .map(|row| row["field"].as_str().unwrap().to_string())
        .collect()
}

/// The field this test is about, by the name the list keeps it under.
fn field() -> String {
    let kept = added_on_every_write();
    assert_eq!(
        kept,
        [
            "increment",
            LEFT_UNANSWERED,
            WITH_NO_MODULE,
            "records_written",
            "held_elsewhere",
            "may_belong_lower",
            "worked_out_again",
            "budgets_moved",
            "origin_not_said",
            "rests_on_what_was_settled",
            "rested_on_what_ended",
            "names_not_linked",
            "a_risk_happened"
        ],
        "thirteen fields are on every write's reply"
    );
    kept[0].clone()
}

/// The other field stage 12 puts on a write's reply, since step 3 of the increment "a change leaves something
/// owed": what the write left unanswered (interface 10, section 11). A reply holds it only when the write changed a
/// source's words and left something behind it unanswered, or when what it left could not be read, so it is taken
/// off with the field this test is about and where it stood is listed (`Ran::left_unanswered`). It is held in
/// `crates/tools/tests/what_a_write_left_unanswered.rs`.
const LEFT_UNANSWERED: &str = "left_unanswered";

/// The third field stage 12 puts on a write's reply, since step 7 of the increment "a change leaves something
/// owed": a function the write left with no module delivering it (interface 10, section 11). A reply holds it only
/// when the write made a function with no module, or took the last one from it, on a design that holds a component
/// or a flow, so it is taken off before a reply is set beside the one made with the stage left out, and where it
/// stood is listed. It is held in `crates/tools/tests/a_function_with_no_module.rs`.
const WITH_NO_MODULE: &str = "with_no_module";

/// A reply as the client is sent it, as JSON, with `with_no_module` taken off its data; and the field, when the
/// reply held it.
fn with_no_module_taken_off(result: &Result<CallToolResult, ErrorData>) -> (Value, Option<Value>) {
    let mut sent = match result {
        Ok(r) => serde_json::to_value(r).unwrap(),
        Err(e) => serde_json::to_value(e).unwrap(),
    };
    let taken = sent
        .get_mut("structuredContent")
        .and_then(Value::as_object_mut)
        .and_then(|data| data.remove(WITH_NO_MODULE));
    (sent, taken)
}

/// The ids a `with_no_module` names.
fn ids_without_a_module(field: &Value) -> Vec<String> {
    field["ids"]
        .as_array()
        .unwrap_or_else(|| panic!("{field}"))
        .iter()
        .map(|id| id.as_str().unwrap().to_string())
        .collect()
}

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

/// A call's facts on one connection, which names no seat: the tester writes, and what is kept of the increment is the
/// connection's.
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

/// A design of 100 records, as `reads_do_not_grow.rs` makes one: requirements in a chain, a capability satisfying
/// each, the contributor who writes, a decision, two components and a flow. With `open`, it also holds one open
/// increment with one step.
fn document(open: bool) -> Value {
    let mut nodes = vec![
        json!({"node_type": "Contributor", "node_id": "who:tester", "properties": {"name": "Tester"}}),
        json!({"node_type": "Requirement", "node_id": "req:the-pump",
               "properties": {"name": "The pump starts", "statement": "The pump starts within two seconds."}}),
        json!({"node_type": "Decision", "node_id": "dec:power",
               "properties": {"name": "Power comes from the mains", "decision": "The system runs on mains power."}}),
        json!({"node_type": "Component", "node_id": "comp:frame",
               "properties": {"name": "Frame", "purpose": "Holds every part."}}),
        json!({"node_type": "Component", "node_id": "comp:valve",
               "properties": {"name": "Valve", "purpose": "Lets the water through."}}),
        json!({"node_type": "Flow", "node_id": "flow:make",
               "properties": {"name": "Put the frame together", "flow_type": "assembly"}}),
    ];
    let mut edges =
        vec![json!({"edge_type": "GOVERNED_BY", "from_id": "req:the-pump", "to_id": "dec:power"})];
    for i in 0..47 {
        nodes.push(json!({"node_type": "Requirement", "node_id": format!("req:{i:05}"),
            "properties": {"name": format!("Requirement {i}"), "statement": format!("Requirement {i} holds.")}}));
        nodes.push(json!({"node_type": "Capability", "node_id": format!("cap:{i:05}"),
            "properties": {"name": format!("Capability {i}"), "description": format!("Capability {i} does it.")}}));
        edges.push(
            json!({"edge_type": "SATISFIES", "from_id": format!("cap:{i:05}"),
                          "to_id": format!("req:{i:05}")}),
        );
        if i > 0 {
            edges.push(
                json!({"edge_type": "DEPENDS_ON", "from_id": format!("req:{i:05}"),
                              "to_id": format!("req:{:05}", i - 1)}),
            );
        }
    }
    if open {
        nodes.push(json!({"node_type": "DesignEpoch", "node_id": "epoch:open",
            "properties": {"name": "The open increment", "epoch_type": "milestone", "sequence": 5,
                           "status": "planned"}}));
        edges.push(
            json!({"edge_type": "SCHEDULED_FOR", "from_id": "req:00040", "to_id": "epoch:open"}),
        );
    }
    json!({"graph_id": DESIGN_ID, "nodes": nodes, "edges": edges})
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
    // What a write says of the records it wrote is no part of stage 12, and holds the times of each design's own writes:
    // taken off, and held in `what_a_write_read.rs`.
    let result = result.map(|mut reply| {
        if let Some(Value::Object(data)) = reply.structured_content.as_mut() {
            data.remove("records_written");
        }
        reply
    });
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

/// A design holding `document`, imported through the call path by a session of its own.
fn design_of(program: &Program, document: Value) -> OpenDesign {
    let design = empty_design(
        document["graph_id"]
            .as_str()
            .expect("the document names its design"),
    );
    let imported = call(
        program,
        &design,
        "import_graph",
        json!({"document": document}),
        &CallFacts::nobody_named(),
    )
    .expect("the import ran");
    assert_ne!(imported.is_error, Some(true), "the import was refused");
    design
}

fn refused(result: &Result<CallToolResult, ErrorData>) -> bool {
    match result {
        Err(_) => true,
        Ok(r) => r.is_error == Some(true),
    }
}

/// A reply or a refusal as the client is sent it, byte for byte.
fn bytes(result: &Result<CallToolResult, ErrorData>) -> String {
    match result {
        Ok(r) => serde_json::to_string(r).unwrap(),
        Err(e) => serde_json::to_string(e).unwrap(),
    }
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

/// The `increment` of a reply's data, or null when it holds none.
fn increment(result: &Result<CallToolResult, ErrorData>) -> Value {
    data(result).get(field()).cloned().unwrap_or(Value::Null)
}

/// Whether the design holds an open increment now, asked of the design itself with a read.
fn holds_an_open_increment(program: &Program, design: &OpenDesign) -> bool {
    let scanned = call(
        program,
        design,
        "scan_nodes",
        json!({"node_type": "DesignEpoch", "limit": 200, "budget_chars": 1_000_000}),
        &CallFacts::nobody_named(),
    );
    data(&scanned)["items"]
        .as_array()
        .expect("a scan lists its records")
        .iter()
        .any(|epoch| epoch["properties"]["status"] == "planned")
}

/// The first gap the design's checks find: `gap_to_prompt` and `acknowledge_gaps` are handed one.
fn a_gap(program: &Program, design: &OpenDesign) -> Value {
    fn first(v: &Value) -> Option<&Value> {
        match v {
            Value::Object(o) => {
                if o.get("id")
                    .and_then(Value::as_str)
                    .is_some_and(|id| id.starts_with("gap:"))
                {
                    return Some(v);
                }
                o.values().find_map(first)
            }
            Value::Array(items) => items.iter().find_map(first),
            _ => None,
        }
    }
    let found = call(
        program,
        design,
        "detect_gaps",
        json!({}),
        &CallFacts::nobody_named(),
    );
    first(&data(&found)).expect("the design has a gap").clone()
}

/// A requirement tied to nothing: a write that touches no increment. Each has words of its own.
fn outside(n: usize) -> Value {
    const APART: [(&str, &str, &str); 8] = [
        (
            "req:a-door-locks",
            "A door locks",
            "The front door locks when it is pulled shut.",
        ),
        (
            "req:rain-is-measured",
            "Rain is measured",
            "The gauge reports rainfall in millimetres each hour.",
        ),
        (
            "req:bread-rises",
            "Bread rises",
            "The dough doubles in volume within ninety minutes.",
        ),
        (
            "req:a-bell-rings",
            "A bell rings",
            "The bell sounds at noon on every weekday.",
        ),
        (
            "req:ink-dries",
            "Ink dries",
            "Printed ink is dry to the touch in ten seconds.",
        ),
        (
            "req:a-kite-flies",
            "A kite flies",
            "The kite stays aloft in a breeze of three metres a second.",
        ),
        (
            "req:tea-steeps",
            "Tea steeps",
            "Black tea steeps for four minutes at ninety-five degrees.",
        ),
        (
            "req:a-lamp-dims",
            "A lamp dims",
            "The lamp falls to half brightness after sunset.",
        ),
    ];
    let (id, name, statement) = APART[n];
    json!({"id": id, "name": name, "statement": statement})
}

// =================================================================================================================
// Every tool that writes, with the stage and with it left out
// =================================================================================================================

/// One call of every served tool that writes, most of them `reads_do_not_grow.rs`' own, in an order that leaves no
/// increment open until the last calls: the epoch added first has arrived, and `plan_epoch` is first called on
/// that one. `gap` is a gap of the design the script starts on.
fn the_writes(gap: &Value) -> Vec<(&'static str, Value)> {
    let gap_id = gap["id"].as_str().unwrap();
    vec![
        ("gap_to_prompt", json!({"gap": gap})),
        (
            "acknowledge_gaps",
            json!({"gaps": [{"gap_id": gap_id, "reason": "It is met elsewhere.",
            "approver": "who:tester", "acted_at": "2026-12-16"}]}),
        ),
        (
            "import_graph",
            json!({"document": {"graph_id": DESIGN_ID, "nodes": [
            {"node_type": "Actor", "node_id": "act:brought-in", "properties": {"name": "Brought in"}}],
            "edges": []}}),
        ),
        (
            "add_requirement",
            json!({"id": "req:a-valve-closes", "name": "A valve closes",
            "statement": "The relief valve closes within half a second of the pressure falling."}),
        ),
        (
            "add_capability",
            json!({"id": "cap:a-valve-closes", "name": "The valve closes",
            "description": "The relief valve closes within half a second of the line pressure falling.",
            "satisfies": "req:a-valve-closes", "allocated_to": "comp:frame"}),
        ),
        (
            "set_capability_status",
            json!({"capability_id": "cap:00001", "status": "realized"}),
        ),
        (
            "add_constraint",
            json!({"id": "con:the-valve-is-quick", "name": "The valve is quick",
            "statement": "The relief valve closes in under half a second at every line pressure it meets.",
            "limit": 0.5, "unit": "s", "constrains": [{"target_id": "comp:frame", "contribution": 0.1}]}),
        ),
        (
            "set_decision_status",
            json!({"decision_id": "dec:power", "status": "accepted",
            "approver": "who:tester"}),
        ),
        (
            "set_quality_target",
            json!({"decision_id": "dec:power", "quality_target": "reliability"}),
        ),
        (
            "add_epoch",
            json!({"id": "epoch:one", "name": "Build one", "epoch_type": "milestone",
            "sequence": 10}),
        ),
        // `plan_epoch` on an epoch that has arrived keeps its status, so no increment is open after it.
        (
            "plan_epoch",
            json!({"id": "epoch:one", "description": "The first build, which has arrived."}),
        ),
        (
            "add_release",
            json!({"id": "rel:one", "name": "One", "version": "1.0.0"}),
        ),
        ("release_includes_all", json!({"release_id": "rel:one"})),
        (
            "add_artifact",
            json!({"id": "art:valve", "name": "valve.rs", "location": "src/valve.rs",
            "checksum": "aa"}),
        ),
        (
            "link_artifact",
            json!({"artifact_id": "art:pump", "name": "pump.rs", "target_id": "cap:00001",
            "checksum": "bb"}),
        ),
        (
            "realizes",
            json!({"artifact_id": "art:valve", "target_type": "Component", "target_id": "comp:frame"}),
        ),
        (
            "set_artifact_checksums",
            json!({"accepts": [{"artifact_id": "art:valve", "checksum": "cc",
            "disposition": "design_holds", "change_type": "refactor"}]}),
        ),
        (
            "snapshot_before_change",
            json!({"epoch_id": "epoch:one", "change_event_id": "chg:valve",
            "name": "The valve requirement is tightened", "target_id": "req:00010",
            "change_type": "requirement_creep", "action": "modified"}),
        ),
        (
            "add_change_event",
            json!({"id": "chg:pump", "name": "The pump file moved", "change_type": "refactor",
            "detected_at": "2026-12-09", "affected": [{"node_id": "req:00010"}],
            "checksums": [{"artifact_id": "art:pump", "checksum": "dd"}]}),
        ),
        (
            "add_decision",
            json!({"id": "dec:logs", "name": "Logs are kept a year",
            "decision": "Every log line is kept for twelve months.", "rationale": "Audits look back a year.",
            "no_relation_note": "Searched logs and keeping; nothing near."}),
        ),
        (
            "governed_by",
            json!({"from_id": "req:00010", "to_id": "dec:power"}),
        ),
        (
            "authored_by",
            json!({"from_id": "req:00010", "contributor_id": "who:tester", "role": "reviewer"}),
        ),
        (
            "review_relations",
            json!({"node_id": "req:00010", "links": [{"relation": "BLOCKS",
            "other_id": "req:00020", "evidence": "Ten waits on twenty."}]}),
        ),
        (
            "draw_edges",
            json!({"edges": [
            {"tool": "governed_by", "arguments": {"from_id": "req:00020", "to_id": "dec:power"}},
            {"tool": "decomposes", "arguments": {"from_id": "req:00020", "to_id": "req:00010"}}]}),
        ),
        (
            "add_verification",
            json!({"id": "ver:valve", "name": "The valve closes in time", "method": "test",
            "verifies": [{"target_id": "cap:00001"}]}),
        ),
        (
            "set_verification_status",
            json!({"verification_id": "ver:valve", "status": "failing",
            "last_run_at": "2026-12-10", "findings": "Closed in 0.7 s."}),
        ),
        (
            "record_finding",
            json!({"id": "fact:valve-slow", "subject_id": "comp:valve",
            "statement": "The valve closed in 0.7 s.", "caused_by": "ver:valve",
            "cause_evidence": "The check's run measured it.", "steps": ["root-cause"]}),
        ),
        (
            "reconcile_artifacts",
            json!({"observed": [{"artifact_id": "art:valve", "present": true,
            "checksum": "ee", "realizes": ["comp:frame"]}], "record_events": true,
            "detected_at": "2026-12-15T09:00:00Z"}),
        ),
        (
            "reconcile_verification",
            json!({"observed": [{"verification_id": "ver:valve", "outcome": "passed"}],
            "record_events": true, "detected_at": "2026-12-15T09:00:00Z"}),
        ),
        (
            "add_component",
            json!({"id": "comp:gauge", "name": "Tank dial",
            "description": "Shows how full the header tank is on a dial mounted beside the door of the shed.",
            "level": "component", "kind": "module"}),
        ),
        (
            "add_interface",
            json!({"id": "ifc:line-pressure", "name": "Line pressure reading",
            "description": "The pressure of the line, twice a second.",
            "provided_by": ["comp:gauge"], "consumed_by": ["comp:valve"]}),
        ),
        (
            "set_interface_spec",
            json!({"interface_id": "ifc:line-pressure", "medium": "electrical",
            "paradigm": "streaming", "payload_format": "binary", "auth": "none",
            "transport_security": "physical", "units": ["pressure=kPa"]}),
        ),
        (
            "ask_question",
            json!({"id": "question:valve-time", "question": "Is 0.5 s quick enough for the valve?",
            "asked_of": "who:tester", "about": ["comp:valve", "cap:00001"], "batch": "round-1"}),
        ),
        (
            "answer_question",
            json!({"question_id": "question:valve-time",
            "answer": "Yes, as the power decision says.", "answered_by": "who:tester", "record": "dec:power",
            "note": "The decision holds the limit."}),
        ),
        (
            "genesis",
            json!({"project_id": "proj:valves", "name": "The valve rig", "domain": "hardware"}),
        ),
        (
            "set_closure_criterion",
            json!({"project_id": "proj:valves", "legs": ["traceability", "budgets"],
            "threshold": 90}),
        ),
        (
            "create_node",
            json!({"node_type": "EnvironmentRule", "id": "env:ifc", "props": {
            "name": "Models are IFC", "rule_type": "standard",
            "statement": "Every building model is an IFC 4 file."}}),
        ),
        (
            "create_nodes",
            json!({"nodes": [
            {"node_type": "Actor", "id": "act:visitor", "props": {"name": "Visitor"}},
            {"node_type": "Decision", "id": "dec:brass", "props": {"name": "Valves are brass",
             "decision": "Valves are brass.", "status": "accepted"}, "approver": "who:tester"}]}),
        ),
        (
            "create_edge",
            json!({"edge_type": "DEPENDS_ON", "from_id": "req:00030", "to_id": "req:00012"}),
        ),
        (
            "create_edges",
            json!({"edges": [
            {"edge_type": "DEPENDS_ON", "from_id": "act:visitor", "to_id": "dec:brass"},
            {"edge_type": "SATISFIES", "from_id": "cap:00001", "to_id": "req:00020"}]}),
        ),
        (
            "add_inference",
            json!({"id": "inf:brass", "rule": "all", "premises": ["req:00012"], "conclusion": "dec:brass",
            "warrant": "Brass takes the pressure asked for."}),
        ),
        (
            "delete_edge",
            json!({"edge_type": "DEPENDS_ON", "from_id": "act:visitor", "to_id": "dec:brass"}),
        ),
        (
            "delete_node",
            json!({"node_type": "Actor", "id": "act:visitor"}),
        ),
        (
            "replace_text",
            json!({"node_id": "env:ifc", "field": "statement", "old": "an IFC 4 file",
            "new": "an IFC 4 file or later"}),
        ),
        ("design_identity", json!({"label": "The valve rig"})),
        (
            "receive_from_design",
            json!({"id": "req:a-valve-part", "name": "The valve's part",
            "statement": "The valve opens in 2 s.", "from_design": "a1b2c3d4e5f60718",
            "from_node_id": "req:the-plant", "kind": "piece"}),
        ),
        (
            "send_to_design",
            json!({"node_id": "req:the-pump", "to_design": "a1b2c3d4e5f60718",
            "to_node_id": "req:the-pump-part", "kind": "piece"}),
        ),
        (
            "set_requirement_lineage",
            json!({"requirement_id": "req:00030", "lineage": "derived"}),
        ),
        (
            "external_dependency",
            json!({"id": "dep:the-valve", "name": "The valve's design", "source": "https://designs.example",
            "version": "v1", "graph_id": "a1b2c3d4e5f60718", "relation": ["part_of"]}),
        ),
        (
            "set_requirement_status",
            json!({"requirement_id": "req:00030", "status": "deferred"}),
        ),
        (
            "claim_region",
            json!({"contributor_id": "who:tester", "seed_id": "req:00030", "seat": "agent-7",
            "note": "The pump's limits."}),
        ),
        (
            "release_claim",
            json!({"contributor_id": "who:tester", "seed_id": "req:00030"}),
        ),
        // A check-only call and a write that changes nothing, each answered with a reply.
        (
            "create_nodes",
            json!({"check_only": true, "nodes": [
            {"node_type": "Actor", "id": "act:only-checked", "props": {"name": "Only checked"}}]}),
        ),
        ("design_identity", json!({"label": "The valve rig"})),
        // From here an increment is open, until it is closed.
        (
            "plan_epoch",
            json!({"id": "epoch:two", "name": "Build two", "epoch_type": "milestone",
            "sequence": 20}),
        ),
        (
            "draw_edges",
            json!({"edges": [
            {"tool": "schedule_for", "arguments": {"item_id": "req:00020", "target_id": "epoch:two"}}]}),
        ),
        (
            "add_requirement",
            json!({"id": "req:a-kiln-fires", "name": "A kiln fires",
                   "statement": "The kiln reaches one thousand degrees within three hours of lighting."}),
        ),
        (
            "close_increment",
            json!({"epoch_id": "epoch:two", "how": "deferred",
            "reason": "The valve comes first.", "approver": "who:tester", "recorded_in": "epoch:one",
            "leftovers": [{"item_id": "req:00020", "fate": "dropped", "reason": "Not this year."}]}),
        ),
    ]
}

/// What running the script on one design showed.
struct Ran {
    /// The tools answered with a reply while the design held no open increment once the call was done.
    with_none_open: BTreeSet<&'static str>,
    /// The tools answered with a reply while it held one.
    with_one_open: BTreeSet<&'static str>,
    /// Every `increment` a reply held, in order.
    fields: Vec<(&'static str, Value)>,
    /// Every `left_unanswered` a reply held, in order.
    left_unanswered: Vec<(&'static str, Value)>,
    /// Every `with_no_module` a reply held, in order.
    with_no_module: Vec<(&'static str, Value)>,
}

/// Run the script on two designs alike, one through the call path and one through the call path with stage 12
/// left out, each as one session. Every call must be answered with a reply.
fn run_the_script(open: bool) -> Ran {
    let whole = Program::new(callpath::VERSION).expect("the call path");
    let without =
        Program::leaving_out(callpath::VERSION, &[StepFour::Increment]).expect("the call path");
    let (with_stage, bare) = (
        design_of(&whole, document(open)),
        design_of(&without, document(open)),
    );
    let gap = a_gap(&whole, &with_stage);
    assert_eq!(gap, a_gap(&without, &bare), "the two designs are alike");
    let (ours, theirs) = (Increments::default(), Increments::default());
    let field = field();
    let mut ran = Ran {
        with_none_open: BTreeSet::new(),
        with_one_open: BTreeSet::new(),
        fields: Vec::new(),
        left_unanswered: Vec::new(),
        with_no_module: Vec::new(),
    };
    for (at, (tool, a)) in the_writes(&gap).into_iter().enumerate() {
        assert_eq!(
            whole.writes(tool),
            Some(true),
            "{tool} is a tool that writes"
        );
        let (with, trace) = traced(&whole, &with_stage, tool, a.clone(), &facts(&ours));
        let (left_out, bare_trace) = traced(&without, &bare, tool, a, &facts(&theirs));
        assert!(
            !refused(&left_out),
            "call {at}, {tool}, was refused: {}",
            bytes(&left_out)
        );
        assert!(
            trace.stages.contains(&12),
            "call {at}, {tool}: stage 12 ran"
        );
        assert!(
            !bare_trace.stages.contains(&12),
            "call {at}, {tool}: stage 12 is left out"
        );
        assert_eq!(bare_trace.increment_reads, 0, "call {at}, {tool}");
        // A handler reads no more with the stage than without it. It may read less: a view finds once whether a
        // key space holds nothing, and the stage, which reads the view the commit left, may find it first.
        assert!(
            trace.handler_reads <= bare_trace.handler_reads,
            "call {at}, {tool}: {} and {}",
            trace.handler_reads,
            bare_trace.handler_reads
        );
        let is_open = holds_an_open_increment(&without, &bare);
        assert_eq!(
            is_open,
            holds_an_open_increment(&whole, &with_stage),
            "call {at}, {tool}: the stage writes nothing"
        );
        // What the write left unanswered, taken off first and listed: the stage's other field.
        let mut replied = data(&with);
        let left = replied.as_object_mut().unwrap().remove(LEFT_UNANSWERED);
        // And a function the write left with no module, the stage's third field.
        let without_a_module = replied.as_object_mut().unwrap().remove(WITH_NO_MODULE);
        let held_left = left.is_some() || without_a_module.is_some();
        if let Some(left) = left {
            assert!(left.is_object(), "call {at}, {tool}: {left}");
            ran.left_unanswered.push((tool, left));
        }
        if let Some(field) = without_a_module {
            ran.with_no_module.push((tool, field));
        }
        if is_open {
            // The reply is the reply with the stage left out and the one field more.
            let said = replied
                .as_object_mut()
                .unwrap()
                .remove(&field)
                .unwrap_or_else(|| panic!("call {at}, {tool}: the reply holds no `{field}`"));
            assert!(said.is_object(), "call {at}, {tool}: {said}");
            assert_eq!(replied, data(&left_out), "call {at}, {tool}");
            let mut as_sent = serde_json::to_value(with.as_ref().unwrap()).unwrap();
            as_sent["structuredContent"] = replied;
            assert_eq!(
                as_sent.to_string(),
                serde_json::to_value(left_out.as_ref().unwrap())
                    .unwrap()
                    .to_string(),
                "call {at}, {tool}: nothing but the field differs"
            );
            ran.fields.push((tool, said));
            ran.with_one_open.insert(tool);
        } else if held_left {
            // A write that left something unanswered: the reply with the stage left out and that field more.
            assert_eq!(replied, data(&left_out), "call {at}, {tool}");
            let mut as_sent = serde_json::to_value(with.as_ref().unwrap()).unwrap();
            as_sent["structuredContent"] = replied;
            assert_eq!(
                as_sent.to_string(),
                serde_json::to_value(left_out.as_ref().unwrap())
                    .unwrap()
                    .to_string(),
                "call {at}, {tool}: nothing but the field differs"
            );
            ran.with_none_open.insert(tool);
        } else {
            // The owner's rule: byte for byte the reply it was before the stage.
            assert_eq!(bytes(&with), bytes(&left_out), "call {at}, {tool}");
            ran.with_none_open.insert(tool);
        }
    }
    ran
}

/// The writes of the script whose replies held `left_unanswered`, the same with an open increment and with none:
/// the import, whose changes are not listed, and the writes that change a source's words with something behind it
/// that has not answered since.
fn left_unanswered_by(ran: &Ran) -> Vec<(&'static str, Value)> {
    ran.left_unanswered
        .iter()
        .map(|(tool, left)| {
            let said = if left.get("not_read").is_some() {
                json!("not_read")
            } else {
                json!(
                    left["sources"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|row| row["source"].clone())
                        .collect::<Vec<_>>()
                )
            };
            (*tool, said)
        })
        .collect()
}

/// The served tools that write, by the mark each is listed with.
fn the_tools_that_write(program: &Program) -> BTreeSet<String> {
    serde_json::to_value(program.list_tools()).unwrap()["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|tool| tool["annotations"]["readOnlyHint"] != true)
        .map(|tool| tool["name"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn a_design_with_no_open_increment_answers_every_write_byte_for_byte_as_with_the_stage_left_out() {
    let ran = run_the_script(false);
    let writing = the_tools_that_write(&Program::new(callpath::VERSION).unwrap());
    assert_eq!(writing.len(), 53, "the served tools that write");
    let covered: BTreeSet<String> = ran.with_none_open.iter().map(|t| t.to_string()).collect();
    assert_eq!(
        covered, writing,
        "every served tool that writes (right) is answered byte for byte on a design with no open increment (left)"
    );
    // The script's last calls plan an increment and close it: the field is there exactly while it is open.
    assert_eq!(
        ran.fields.iter().map(|(tool, _)| *tool).collect::<Vec<_>>(),
        ["plan_epoch", "draw_edges", "add_requirement"]
    );
    assert_eq!(left_unanswered_by(&ran), the_writes_that_left_something());
    assert_eq!(
        with_no_module_by(&ran),
        the_writes_that_left_a_function_with_no_module()
    );
}

/// The writes of the script whose replies held `with_no_module`, each with the functions it named.
fn with_no_module_by(ran: &Ran) -> Vec<(&'static str, Vec<String>)> {
    ran.with_no_module
        .iter()
        .map(|(tool, field)| (*tool, ids_without_a_module(field)))
        .collect()
}

/// The writes of the script whose replies say a function was left with no module, and the functions: none, since
/// the script's one function is made with its module (`allocated_to`), and the script's other writes make no
/// function and take no module from one. The writes that do are in [`the_writes_about_functions`].
fn the_writes_that_left_a_function_with_no_module() -> Vec<(&'static str, Vec<String>)> {
    Vec::new()
}

/// The writes of the script whose replies say what they left unanswered, and what each says: `not_read`, or the
/// sources it names.
fn the_writes_that_left_something() -> Vec<(&'static str, Value)> {
    vec![("import_graph", json!("not_read"))]
}

#[test]
fn on_a_design_with_an_open_increment_every_writes_reply_is_the_reply_before_and_the_one_field_more()
 {
    let ran = run_the_script(true);
    let writing = the_tools_that_write(&Program::new(callpath::VERSION).unwrap());
    let covered: BTreeSet<String> = ran.with_one_open.iter().map(|t| t.to_string()).collect();
    assert_eq!(covered, writing);
    assert!(ran.with_none_open.is_empty(), "{:?}", ran.with_none_open);
    assert_eq!(left_unanswered_by(&ran), the_writes_that_left_something());
    assert_eq!(
        with_no_module_by(&ran),
        the_writes_that_left_a_function_with_no_module()
    );
    let mut named = 0;
    for (tool, said) in &ran.fields {
        // No call of the script touches the open increment's one step, so the increment worked out is the same on
        // every reply; an import's changes are not read. Once a call of the script has given another increment a step,
        // nothing says which of the two it is, and the reply names none and says so.
        if said.get("none_because").is_some() {
            assert_eq!(said.get("epoch_id"), None, "{tool}: {said}");
            assert_eq!(said.get("by"), None, "{tool}: {said}");
        } else {
            assert_eq!(said["epoch_id"], "epoch:open", "{tool}: {said}");
            assert_eq!(said["by"], "worked_out", "{tool}");
            named += 1;
        }
        let touched = if *tool == "import_graph" {
            Value::Null
        } else {
            json!(false)
        };
        assert_eq!(said["touched"], touched, "{tool}: {said}");
        // What a recorded change touches is said on `add_change_event`'s reply and on no other tool's. The
        // script's change names a requirement and a file that are in no open increment.
        let members = (
            said.get("change_touches").cloned(),
            said.get("change_in_none").cloned(),
        );
        if *tool == "add_change_event" {
            assert_eq!(
                members,
                (Some(json!([])), Some(json!(CHANGE_IN_NONE))),
                "{tool}: {said}"
            );
        } else {
            assert_eq!(members, (None, None), "{tool}: {said}");
        }
    }
    assert!(
        named > 0 && named < ran.fields.len(),
        "both are met: {named} of {}",
        ran.fields.len()
    );
    assert_eq!(
        ran.fields
            .iter()
            .filter(|(tool, _)| *tool == "add_change_event")
            .count(),
        1
    );
    // Where the script is asked: on the third write in a row outside every open increment, each time the count
    // has been back at none. The import is not read (none); `add_epoch` and `plan_epoch` change an epoch's record
    // (none), and so do two writes that make an epoch of their own: `genesis`, its baseline, and the first write
    // that keeps a revised record's earlier content, the epoch those snapshots are pinned to.
    let asked: Vec<&str> = ran
        .fields
        .iter()
        .filter(|(_, said)| said.get("ask").is_some())
        .map(|(tool, _)| *tool)
        .collect();
    assert_eq!(
        asked,
        [
            "set_capability_status",
            "link_artifact",
            "create_nodes",
            "set_requirement_lineage"
        ]
    );
    assert!(
        ran.fields
            .iter()
            .any(|(tool, said)| *tool == "plan_epoch"
                && said["also_touched"] == json!(["epoch:two"]))
    );
}

// =================================================================================================================
// A recorded change is stored nowhere
// =================================================================================================================

/// The one line `add_change_event`'s reply holds for a change in no open increment.
const CHANGE_IN_NONE: &str = "This change is in no open increment.";

/// Where two values differ, as paths, the first few.
fn differences(ours: &Value, theirs: &Value, at: &str, found: &mut Vec<String>) {
    if found.len() >= 8 || ours == theirs {
        return;
    }
    match (ours, theirs) {
        (Value::Object(a), Value::Object(b)) => {
            let keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
            for key in keys {
                differences(
                    a.get(key).unwrap_or(&Value::Null),
                    b.get(key).unwrap_or(&Value::Null),
                    &format!("{at}/{key}"),
                    found,
                );
            }
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            for (n, (a, b)) in a.iter().zip(b).enumerate() {
                differences(a, b, &format!("{at}/{n}"), found);
            }
        }
        _ => found.push(format!("{at}: {ours} and {theirs}")),
    }
}

/// `loop_status`' reply as the client is sent it, less the one number that is the time the call took.
fn loop_status(program: &Program, design: &OpenDesign) -> Value {
    let answered = call(
        program,
        design,
        "loop_status",
        json!({}),
        &CallFacts::nobody_named(),
    );
    assert!(!refused(&answered), "{}", bytes(&answered));
    let mut sent = serde_json::to_value(answered.unwrap()).unwrap();
    let took = sent["structuredContent"]["time_budget"]
        .as_object_mut()
        .expect("loop_status says the time it was given")
        .remove("elapsed_ms");
    assert!(took.is_some_and(|ms| ms.is_u64()));
    sent
}

/// "Never counted against clean" (interface 10, section 11, "A recorded change"): nothing is stored for what the
/// stage says, so no report can count it. One run of recorded changes, a change inside the open increment, one
/// outside every open increment and a revise of each, is made on two designs alike, through the call path and
/// through the call path with stage 12 left out. `loop_status` then answers the same on both, byte for byte, and
/// the two exports are the same bytes.
#[test]
fn what_is_said_of_a_recorded_change_is_stored_nowhere_so_loop_status_and_the_export_are_the_same()
{
    let whole = Program::new(callpath::VERSION).expect("the call path");
    let without =
        Program::leaving_out(callpath::VERSION, &[StepFour::Increment]).expect("the call path");
    let (with_stage, bare) = (
        design_of(&whole, document(true)),
        design_of(&without, document(true)),
    );
    let at_the_start = loop_status(&whole, &with_stage);
    assert_eq!(at_the_start, loop_status(&without, &bare));
    let (ours, theirs) = (Increments::default(), Increments::default());
    let open = json!([{"epoch_id": "epoch:open", "name": "The open increment"}]);
    // Each call, whether it touches the open increment, and the two members its reply holds.
    let changes = [
        (
            json!({"id": "chg:inside", "name": "Requirement forty is tightened",
                   "change_type": "requirement_creep", "detected_at": "2026-12-16",
                   "affected": [{"node_id": "req:00040"}]}),
            true,
            (Some(open.clone()), None),
        ),
        (
            json!({"id": "chg:outside", "name": "Requirement ten is reworded",
                   "change_type": "documentation", "detected_at": "2026-12-16",
                   "affected": [{"node_id": "req:00010"}]}),
            false,
            (Some(json!([])), Some(json!(CHANGE_IN_NONE))),
        ),
        // A revise of each: the call sends none of what the change changed.
        (
            json!({"id": "chg:inside", "rationale": "Two seconds was too long for the smallest pump."}),
            true,
            (Some(open.clone()), None),
        ),
        (
            json!({"id": "chg:outside", "summary": "Its statement names the pump by its part number."}),
            false,
            (Some(json!([])), Some(json!(CHANGE_IN_NONE))),
        ),
    ];
    for (at, (a, touched, members)) in changes.into_iter().enumerate() {
        let with = call(
            &whole,
            &with_stage,
            "add_change_event",
            a.clone(),
            &facts(&ours),
        );
        let left_out = call(&without, &bare, "add_change_event", a, &facts(&theirs));
        // Never a refusal: the change is recorded as sent, whatever it touches.
        let said = increment(&with);
        assert_eq!(said["touched"], touched, "call {at}: {said}");
        assert_eq!(
            (
                said.get("change_touches").cloned(),
                said.get("change_in_none").cloned()
            ),
            members,
            "call {at}: {said}"
        );
        assert!(said.get("ask").is_none(), "call {at}: {said}");
        let mut replied = data(&with);
        replied.as_object_mut().unwrap().remove(&field());
        assert_eq!(replied, data(&left_out), "call {at}");
    }
    // `loop_status` answers the same on both, `clean` with the rest, and it is the design after the changes that
    // is read: the answer is not the one at the start.
    let (ours, theirs) = (
        loop_status(&whole, &with_stage),
        loop_status(&without, &bare),
    );
    let mut found = Vec::new();
    differences(&ours, &theirs, "", &mut found);
    assert!(found.is_empty(), "{found:#?}");
    assert_eq!(ours.to_string(), theirs.to_string());
    assert!(ours["structuredContent"]["clean"].is_boolean());
    assert_eq!(
        ours["structuredContent"]["clean"],
        theirs["structuredContent"]["clean"]
    );
    assert_ne!(ours, at_the_start, "the recorded changes are read");
    // The two designs are the same design: nothing of what the stage said is in either.
    let export = |program: &Program, design: &OpenDesign| {
        let exported = call(
            program,
            design,
            "export_graph",
            json!({}),
            &CallFacts::nobody_named(),
        );
        assert!(!refused(&exported));
        bytes(&exported)
    };
    let (ours, theirs) = (export(&whole, &with_stage), export(&without, &bare));
    assert_eq!(ours, theirs);
    assert!(ours.contains("chg:outside") && ours.contains("chg:inside"));
    for said in ["change_touches", "change_in_none", CHANGE_IN_NONE] {
        assert!(!ours.contains(said), "{said}");
    }
}

// =================================================================================================================
// A function built with no requirement is named, and the write is never refused
// =================================================================================================================

/// The member of the field that names the functions a write left built with no requirement behind them.
const BUILT_WITH_NONE: &str = "built_with_no_requirement";

/// The writes that can leave a function built with no requirement behind it, one after another on one design:
/// each a tool, its arguments, and the functions its reply names on a design with an open increment. Every served
/// tool that can mark a function built in a write whose changes are read is here, and so is each way a
/// requirement goes from behind a built function.
fn the_writes_about_functions() -> Vec<(&'static str, Value, Vec<&'static str>)> {
    vec![
        // Made built, with no requirement named.
        (
            "add_capability",
            json!({"id": "cap:a-kiln-fires", "name": "A kiln fires",
                   "description": "Brings the kiln to one thousand degrees within three hours of lighting.",
                   "status": "realized"}),
            vec!["cap:a-kiln-fires"],
        ),
        // Marked built with a requirement behind it; the requirement taken out; and marked built again.
        (
            "set_capability_status",
            json!({"capability_id": "cap:00002", "status": "realized"}),
            vec![],
        ),
        (
            "delete_edge",
            json!({"edge_type": "SATISFIES", "from_id": "cap:00002", "to_id": "req:00002"}),
            vec!["cap:00002"],
        ),
        (
            "set_capability_status",
            json!({"capability_id": "cap:00002", "status": "verified"}),
            vec!["cap:00002"],
        ),
        // The generic writes.
        (
            "create_node",
            json!({"node_type": "Capability", "id": "cap:ink-is-dried",
                   "props": {"name": "Ink is dried", "description": "Dries printed ink in ten seconds.",
                             "status": "realized"}}),
            vec!["cap:ink-is-dried"],
        ),
        (
            "create_nodes",
            json!({"nodes": [
                {"node_type": "Capability", "id": "cap:wool-is-spun",
                 "props": {"name": "Wool is spun", "description": "Spins a kilogram of fleece in a day.",
                           "status": "verified"}},
                {"node_type": "Capability", "id": "cap:tea-is-steeped",
                 "props": {"name": "Tea is steeped", "description": "Steeps black tea for four minutes.",
                           "status": "realized"}}]}),
            vec!["cap:tea-is-steeped", "cap:wool-is-spun"],
        ),
        // The text edit on `status`, of a function that is under way and has lost its requirement.
        (
            "set_capability_status",
            json!({"capability_id": "cap:00003", "status": "in_progress"}),
            vec![],
        ),
        (
            "delete_edge",
            json!({"edge_type": "SATISFIES", "from_id": "cap:00003", "to_id": "req:00003"}),
            vec![],
        ),
        (
            "replace_text",
            json!({"node_id": "cap:00003", "field": "status", "old": "in_progress", "new": "realized"}),
            vec!["cap:00003"],
        ),
        // The requirement deleted from behind a built function.
        (
            "set_capability_status",
            json!({"capability_id": "cap:00005", "status": "realized"}),
            vec![],
        ),
        (
            "delete_node",
            json!({"node_type": "Requirement", "id": "req:00005"}),
            vec!["cap:00005"],
        ),
        // A built function replaced: its link moves to the function that takes its place.
        (
            "set_capability_status",
            json!({"capability_id": "cap:00006", "status": "realized"}),
            vec![],
        ),
        (
            "add_capability",
            json!({"id": "cap:a-kiln-is-banked", "name": "A kiln is banked",
                   "description": "Banks the kiln overnight so that it lights quickly in the morning.",
                   "replaces": ["cap:00006"]}),
            vec!["cap:00006"],
        ),
    ]
}

/// The functions `detect_gaps` lists as `unmotivated_capability` around `seed`, by id.
fn listed_as_unmotivated(program: &Program, design: &OpenDesign, seed: &str) -> BTreeSet<String> {
    fn walk(v: &Value, found: &mut BTreeSet<String>) {
        match v {
            Value::Object(o) => {
                if o.get("gap_source").and_then(Value::as_str) == Some("unmotivated_capability") {
                    let about = o.get("affected_ids").and_then(Value::as_array);
                    for id in about.into_iter().flatten().filter_map(Value::as_str) {
                        found.insert(id.to_string());
                    }
                }
                for inner in o.values() {
                    walk(inner, found);
                }
            }
            Value::Array(items) => {
                for inner in items {
                    walk(inner, found);
                }
            }
            _ => {}
        }
    }
    let answered = call(
        program,
        design,
        "detect_gaps",
        json!({"scope": seed, "depth": 1, "budget_chars": 1_000_000}),
        &CallFacts::nobody_named(),
    );
    let mut found = BTreeSet::new();
    walk(&data(&answered), &mut found);
    found
}

/// Run [`the_writes_about_functions`] on two designs alike, through the call path and through the call path with
/// stage 12 left out, each as one session. Answers every function a reply named.
///
/// No write is refused, with the stage or without it. On a design with an open increment each reply is the reply
/// with the stage left out and the one field more, and the field names the functions the script says. On a design
/// with none each reply is byte for byte the reply with the stage left out. Either way nothing is stored for what
/// was said: `detect_gaps` answers the same on both designs and the two exports are the same bytes; and the gap
/// keeps listing each function, whether a reply named it or not.
fn run_the_writes_about_functions(open: bool) -> BTreeSet<&'static str> {
    let whole = Program::new(callpath::VERSION).expect("the call path");
    let without =
        Program::leaving_out(callpath::VERSION, &[StepFour::Increment]).expect("the call path");
    let (with_stage, bare) = (
        design_of(&whole, document(open)),
        design_of(&without, document(open)),
    );
    let (ours, theirs) = (Increments::default(), Increments::default());
    let field = field();
    let mut named = BTreeSet::new();
    let mut left_so = BTreeSet::new();
    let mut moduleless = BTreeSet::new();
    for (at, (tool, a, names)) in the_writes_about_functions().into_iter().enumerate() {
        let with = call(&whole, &with_stage, tool, a.clone(), &facts(&ours));
        let left_out = call(&without, &bare, tool, a, &facts(&theirs));
        // Never a refusal: the write is made as sent, whatever it leaves.
        assert!(
            !refused(&left_out),
            "call {at}, {tool}: {}",
            bytes(&left_out)
        );
        assert!(!refused(&with), "call {at}, {tool}: {}", bytes(&with));
        left_so.extend(names.iter().copied());
        // A function the write made with no module, the stage's third field, taken off first and listed.
        let (sent, without_a_module) = with_no_module_taken_off(&with);
        if let Some(field) = &without_a_module {
            moduleless.extend(ids_without_a_module(field));
        }
        if !open {
            // The owner's rule: byte for byte the reply it was before the stage, that field aside.
            if without_a_module.is_none() {
                assert_eq!(bytes(&with), bytes(&left_out), "call {at}, {tool}");
            }
            assert_eq!(
                sent.to_string(),
                serde_json::to_value(left_out.as_ref().unwrap())
                    .unwrap()
                    .to_string(),
                "call {at}, {tool}"
            );
            assert!(data(&with).get(&field).is_none(), "call {at}, {tool}");
            continue;
        }
        let said = increment(&with);
        let shown: Vec<&str> = said[BUILT_WITH_NONE]["items"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item["item_id"].as_str())
                    .collect()
            })
            .unwrap_or_default();
        assert_eq!(shown, names, "call {at}, {tool}: {said}");
        assert_eq!(
            said.get(BUILT_WITH_NONE).is_some(),
            !names.is_empty(),
            "call {at}, {tool}: {said}"
        );
        if !names.is_empty() {
            assert_eq!(
                said[BUILT_WITH_NONE]["count"],
                names.len(),
                "call {at}, {tool}: {said}"
            );
            assert!(
                said[BUILT_WITH_NONE]["line"]
                    .as_str()
                    .is_some_and(|line| line.ends_with("The write was made as sent.")),
                "call {at}, {tool}: {said}"
            );
        }
        // No call here touches the open increment's one step.
        assert_eq!(said["touched"], false, "call {at}, {tool}: {said}");
        // The reply is the reply with the stage left out and the one field more.
        let mut replied = data(&with);
        let removed = replied.as_object_mut().unwrap().remove(&field);
        assert!(removed.is_some(), "call {at}, {tool}");
        replied.as_object_mut().unwrap().remove(WITH_NO_MODULE);
        assert_eq!(replied, data(&left_out), "call {at}, {tool}");
        let mut as_sent = serde_json::to_value(with.as_ref().unwrap()).unwrap();
        as_sent["structuredContent"] = replied;
        assert_eq!(
            as_sent.to_string(),
            serde_json::to_value(left_out.as_ref().unwrap())
                .unwrap()
                .to_string(),
            "call {at}, {tool}: nothing but the field differs"
        );
        named.extend(names);
    }
    // The gap keeps listing each one, on both designs, whatever a reply said of it.
    for function in &left_so {
        for (program, design) in [(&whole, &with_stage), (&without, &bare)] {
            assert!(
                listed_as_unmotivated(program, design, function).contains(*function),
                "`detect_gaps` lists {function}"
            );
        }
    }
    // Nothing is stored for what was said: `detect_gaps` answers the same on both designs, and the two designs
    // export the same bytes.
    let asked = |program: &Program, design: &OpenDesign, tool: &str, a: Value| {
        let answered = call(program, design, tool, a, &CallFacts::nobody_named());
        assert!(!refused(&answered), "{tool}: {}", bytes(&answered));
        bytes(&answered)
    };
    let every_gap = json!({"budget_chars": 1_000_000});
    assert_eq!(
        asked(&whole, &with_stage, "detect_gaps", every_gap.clone()),
        asked(&without, &bare, "detect_gaps", every_gap)
    );
    let (ours, theirs) = (
        asked(&whole, &with_stage, "export_graph", json!({})),
        asked(&without, &bare, "export_graph", json!({})),
    );
    assert_eq!(ours, theirs);
    assert!(ours.contains("cap:a-kiln-fires") && ours.contains("cap:a-kiln-is-banked"));
    // The functions made here with no module are said in the stage's third field, whether or not an increment is
    // open, and each is one `detect_gaps` lists as `unallocated_capability`.
    assert_eq!(
        moduleless.iter().map(String::as_str).collect::<Vec<_>>(),
        [
            "cap:a-kiln-fires",
            "cap:a-kiln-is-banked",
            "cap:ink-is-dried",
            "cap:tea-is-steeped",
            "cap:wool-is-spun"
        ]
    );
    let listed = data(&call(
        &whole,
        &with_stage,
        "detect_gaps",
        json!({"budget_chars": 1_000_000}),
        &CallFacts::nobody_named(),
    ));
    for function in &moduleless {
        assert!(
            listed["items"].as_array().unwrap().iter().any(|item| {
                item["gap_source"] == "unallocated_capability"
                    && item["affected_ids"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|id| id == function)
            }),
            "`detect_gaps` lists {function} as unallocated"
        );
    }
    for said in [BUILT_WITH_NONE, "Built, with no requirement behind it"] {
        assert!(!ours.contains(said), "{said}");
    }
    named
}

#[test]
fn a_function_built_with_no_requirement_is_named_and_the_write_is_never_refused() {
    let named = run_the_writes_about_functions(true);
    assert_eq!(
        named.into_iter().collect::<Vec<_>>(),
        [
            "cap:00002",
            "cap:00003",
            "cap:00005",
            "cap:00006",
            "cap:a-kiln-fires",
            "cap:ink-is-dried",
            "cap:tea-is-steeped",
            "cap:wool-is-spun"
        ]
    );
}

#[test]
fn on_a_design_with_no_open_increment_a_write_that_leaves_a_function_so_is_answered_byte_for_byte()
{
    assert!(run_the_writes_about_functions(false).is_empty());
}

// =================================================================================================================
// What the stage is handed
// =================================================================================================================

/// A design with one open increment that holds one step, and the program.
fn with_an_increment() -> (Program, OpenDesign) {
    let program = Program::new(callpath::VERSION).expect("the call path");
    let design = design_of(&program, document(true));
    (program, design)
}

fn asked(said: &Value) -> bool {
    assert_eq!(said["touched"], false, "{said}");
    said.get("ask").is_some()
}

#[test]
fn a_read_and_a_refusal_never_hold_the_field_and_move_no_count() {
    let (program, design) = with_an_increment();
    let session = Increments::default();
    let write = |n: usize| {
        increment(&call(
            &program,
            &design,
            "add_requirement",
            outside(n),
            &facts(&session),
        ))
    };
    assert!(!asked(&write(0)));
    assert!(!asked(&write(1)));
    // Reads: the stage does not run, and no reply holds the field.
    for (tool, a) in [
        (
            "get_node",
            json!({"id": "epoch:open", "include_edges": true}),
        ),
        ("scan_nodes", json!({"node_type": "DesignEpoch"})),
        ("loop_status", json!({})),
        ("arrival_delta", json!({"target_id": "epoch:open"})),
        ("graph_report", json!({})),
    ] {
        let (result, trace) = traced(&program, &design, tool, a, &facts(&session));
        assert!(!refused(&result), "{tool}");
        assert!(!trace.stages.contains(&12), "{tool}: {:?}", trace.stages);
        assert_eq!(trace.increment_reads, 0, "{tool}");
        let sent = serde_json::to_value(result.unwrap()).unwrap();
        assert!(sent["structuredContent"].get(field()).is_none(), "{tool}");
    }
    // Refusals, in both shapes: before the handler ran, and the handler's own. Neither holds the field, and a
    // `working_on` on a refused call is not taken.
    for (tool, a) in [
        (
            "add_requirement",
            json!({"id": "req:x", "name": "N", "statement": "S", "nmae": 1,
                                   "working_on": "epoch:open"}),
        ),
        (
            "add_requirement",
            json!({"id": "req:x", "name": "N", "statement": "S", "working_on": 7}),
        ),
        (
            "replace_text",
            json!({"node_id": "req:none", "field": "statement", "new": "S",
                                "working_on": "epoch:open"}),
        ),
    ] {
        let (result, trace) = traced(&program, &design, tool, a, &facts(&session));
        assert!(refused(&result), "{tool}");
        assert!(!trace.stages.contains(&12), "{tool}: {:?}", trace.stages);
        assert!(
            !bytes(&result).contains("epoch:open"),
            "{tool}: {}",
            bytes(&result)
        );
    }
    // A check-only call holds the field, and is not counted.
    let checked = call(
        &program,
        &design,
        "create_nodes",
        json!({"check_only": true, "nodes": [{"node_type": "Actor", "id": "act:two", "props": {"name": "Two"}}]}),
        &facts(&session),
    );
    assert_eq!(
        increment(&checked),
        json!({"epoch_id": "epoch:open", "name": "The open increment", "by": "worked_out", "touched": false})
    );
    // Nothing above was counted and nothing was reset: the next write outside is the third, and is asked. The
    // refused calls' `working_on` was not taken, so the increment is still the one worked out.
    let third = write(2);
    assert!(asked(&third));
    assert_eq!(third["by"], "worked_out");
}

#[test]
fn a_receipt_and_echo_leave_the_field_whole_and_working_on_reaches_no_handler() {
    let (program, design) = with_an_increment();
    let session = Increments::default();
    let long =
        "The heater warms the room to twenty degrees within ten minutes of being switched on. "
            .repeat(8);
    let other_long =
        "A lantern lights the whole yard from dusk until the first bus leaves in the morning. "
            .repeat(8);
    let expected = json!({"epoch_id": "epoch:open", "name": "The open increment", "by": "session",
                          "touched": false});
    // A receipt gives a long value by its size and leaves the field as it is.
    let (receipt, trace) = traced(
        &program,
        &design,
        "add_requirement",
        json!({"id": "req:long", "name": "The heater warms the room", "statement": long,
               "working_on": "epoch:open"}),
        &facts(&session),
    );
    assert!(data(&receipt)["elided"]["statement"].is_number());
    assert_eq!(increment(&receipt), expected);
    assert_eq!(
        &trace.stages[trace.stages.len() - 3..],
        [8, 12, 9],
        "{:?}",
        trace.stages
    );
    // Stage 2 checks the arguments, stage 3 cleans a write's, stage 6 hands them over: `working_on` adds no pass.
    let mut passes = [0; 10];
    (passes[1], passes[2], passes[5]) = (1, 1, 1);
    assert_eq!(trace.argument_passes, passes);
    // `echo: "node"` gives the record whole, and the same field. The session said the increment on the call
    // before, and it holds.
    let whole = call(
        &program,
        &design,
        "add_requirement",
        json!({"id": "req:long-too", "name": "A lantern lights the yard", "statement": other_long,
               "echo": "node"}),
        &facts(&session),
    );
    assert!(data(&whole)["properties"]["statement"].is_string());
    assert_eq!(increment(&whole), expected);
    // No handler saw the argument: the record holds no property of that name.
    let stored = call(
        &program,
        &design,
        "get_node",
        json!({"id": "req:long", "budget_chars": 100_000}),
        &CallFacts::nobody_named(),
    );
    assert!(!bytes(&stored).contains("working_on"));
}

#[test]
fn two_connections_on_one_design_do_not_share_a_count_or_what_was_said() {
    let (program, design) = with_an_increment();
    call(
        &program,
        &design,
        "plan_epoch",
        json!({"id": "epoch:other", "name": "The other", "epoch_type": "milestone", "sequence": 50}),
        &facts(&Increments::default()),
    )
    .expect("planned");
    let (first, second) = (Increments::default(), Increments::default());
    let write = |n: usize, session: &Increments, working_on: Option<&str>| {
        let mut a = outside(n);
        if let Some(id) = working_on {
            a["working_on"] = json!(id);
        }
        increment(&call(
            &program,
            &design,
            "add_requirement",
            a,
            &facts(session),
        ))
    };
    assert!(!asked(&write(0, &first, None)));
    assert!(!asked(&write(1, &first, None)));
    // The second connection's first write is its first: not asked, though it is the design's third in a row.
    let other = write(2, &second, Some("epoch:other"));
    assert!(!asked(&other));
    assert_eq!(
        (other["epoch_id"].as_str(), other["by"].as_str()),
        (Some("epoch:other"), Some("session"))
    );
    // The first connection's third is asked, about the increment it was worked out for: what the second said is
    // not the first's.
    let third = write(3, &first, None);
    assert!(asked(&third));
    assert_eq!(
        (third["epoch_id"].as_str(), third["by"].as_str()),
        (Some("epoch:open"), Some("worked_out"))
    );
    assert!(!asked(&write(4, &second, None)));
    let asked_of_the_second = write(5, &second, None);
    assert!(asked(&asked_of_the_second));
    assert!(
        asked_of_the_second["ask"]
            .as_str()
            .unwrap()
            .contains("'epoch:other'")
    );
    // A call handed no memory, as one from the shell is, starts from nothing each time.
    for n in 6..8 {
        let alone = increment(&call(
            &program,
            &design,
            "add_requirement",
            outside(n),
            &facts(&Increments::default()),
        ));
        assert!(!asked(&alone));
        assert_eq!(alone["by"], "worked_out");
    }
}

/// The fault found on flo2.io on 2026-12-28: its gateway sends every caller of a design over one connection, and what one
/// said it was working on was applied to the others, other people among them.
#[test]
fn callers_on_one_connection_do_not_share_a_count_or_what_was_said() {
    let (program, design) = with_an_increment();
    for (tool, a) in [
        (
            "plan_epoch",
            json!({"id": "epoch:other", "name": "The other", "epoch_type": "milestone", "sequence": 50}),
        ),
        (
            "create_node",
            json!({"node_type": "Contributor", "id": "who:second", "props": {"name": "Second"}}),
        ),
    ] {
        call(&program, &design, tool, a, &facts(&Increments::default())).expect("written");
    }
    let connection = Increments::default();
    let by = |who: &str, seat: Option<&str>| {
        let mut facts = facts(&connection).with_seat(seat);
        facts.writes_for.id = Some(who.into());
        facts
    };
    let write = |n: usize, facts: &CallFacts, working_on: Option<&str>| {
        let mut a = outside(n);
        if let Some(id) = working_on {
            a["working_on"] = json!(id);
        }
        increment(&call(&program, &design, "add_requirement", a, facts))
    };
    let said = |facts: &CallFacts| {
        let reply = call(&program, &design, "what_next", json!({}), facts);
        data(&reply)["current_increment"]["epoch_id"].clone()
    };
    let (first, second) = (
        by("who:tester", Some("door:1")),
        by("who:tester", Some("door:2")),
    );
    let (another_person, no_seat) = (by("who:second", Some("door:3")), by("who:tester", None));
    let held = write(0, &first, Some("epoch:other"));
    assert_eq!(held["by"], "session");
    // Nobody else on the connection said anything, so for each the increment is worked out, on a write and on a read.
    for (n, other) in [&second, &another_person, &no_seat].into_iter().enumerate() {
        assert_eq!(said(other), "epoch:open");
        let theirs = write(n + 1, other, None);
        assert_eq!(
            (theirs["epoch_id"].as_str(), theirs["by"].as_str()),
            (Some("epoch:open"), Some("worked_out"))
        );
        // Four writes over the connection by now touched nothing open, and nobody made three of them.
        assert!(!asked(&theirs));
    }
    // What a second caller says leaves the first where it was.
    assert_eq!(write(4, &second, Some("epoch:open"))["by"], "session");
    assert_eq!(said(&first), "epoch:other");
    let again = write(5, &first, None);
    assert_eq!(
        (again["epoch_id"].as_str(), again["by"].as_str()),
        (Some("epoch:other"), Some("session"))
    );
    // The first caller's own third is asked.
    assert!(asked(&write(6, &first, None)));
}

#[test]
fn one_connection_keeps_a_count_and_what_it_said_for_each_design_apart() {
    let program = Program::new(callpath::VERSION).expect("the call path");
    let session = Increments::default();
    let designs: Vec<OpenDesign> = ["aaaaaaaaaaaaaaaa", "bbbbbbbbbbbbbbbb"]
        .into_iter()
        .map(|id| {
            let design = design_of(
                &program,
                json!({"graph_id": id, "edges": [], "nodes": [
                    {"node_type": "Contributor", "node_id": "who:tester", "properties": {"name": "Tester"}}]}),
            );
            for (tool, a) in [
                ("add_requirement", json!({"id": "req:scheduled", "name": "A letter is stamped",
                                           "statement": "Every letter leaves the office with a stamp."})),
                ("plan_epoch", json!({"id": "epoch:one", "name": "One", "epoch_type": "milestone",
                                      "sequence": 1, "steps": [{"item_id": "req:scheduled"}]})),
                ("plan_epoch", json!({"id": "epoch:two", "name": "Two", "epoch_type": "milestone",
                                      "sequence": 2})),
            ] {
                data(&call(&program, &design, tool, a, &facts(&Increments::default())));
            }
            design
        })
        .collect();
    let write = |design: usize, n: usize, working_on: Option<&str>| {
        let mut a = outside(n);
        if let Some(id) = working_on {
            a["working_on"] = json!(id);
        }
        increment(&call(
            &program,
            &designs[design],
            "add_requirement",
            a,
            &facts(&session),
        ))
    };
    // Two writes outside on each design: four by the connection, and no count has reached three.
    assert!(!asked(&write(0, 0, None)));
    assert!(!asked(&write(1, 0, None)));
    assert!(!asked(&write(0, 1, None)));
    assert!(!asked(&write(1, 1, None)));
    // The third on each is asked, each about its own design's increment.
    assert!(asked(&write(0, 2, None)));
    assert!(asked(&write(1, 2, None)));
    // What the connection says on one design is not said on the other, though the ids are the same.
    assert_eq!(write(0, 3, Some("epoch:two"))["by"], "session");
    let other = write(1, 3, None);
    assert_eq!(
        (other["epoch_id"].as_str(), other["by"].as_str()),
        (Some("epoch:one"), Some("worked_out"))
    );
    assert_eq!(write(0, 4, None)["epoch_id"], "epoch:two");
}

#[test]
fn every_served_tool_that_writes_lists_the_argument_and_what_it_adds_to_the_list_is_counted() {
    let program = Program::new(callpath::VERSION).expect("the call path");
    let listed = serde_json::to_value(program.list_tools()).unwrap();
    let mut without = listed.clone();
    let (mut writing, mut reading) = (0, 0);
    // How many bytes the argument adds to each entry, and to how many entries.
    let mut added_to_each: BTreeMap<usize, usize> = BTreeMap::new();
    for tool in without["tools"].as_array_mut().unwrap() {
        let writes = tool["annotations"]["readOnlyHint"] != true;
        let before = tool.to_string().len();
        // Looked for, not indexed: indexing a tool that takes no argument would add the key to it.
        let taken = tool
            .get_mut("inputSchema")
            .and_then(|schema| schema.get_mut("properties"))
            .and_then(Value::as_object_mut)
            .and_then(|properties| properties.remove("working_on"));
        assert_eq!(taken.is_some(), writes, "{}", tool["name"]);
        if let Some(argument) = taken {
            writing += 1;
            *added_to_each
                .entry(before - tool.to_string().len())
                .or_default() += 1;
            let words = argument["description"].as_str().unwrap();
            assert!(words.chars().count() <= 170, "{}", words.chars().count());
            assert!(words.ends_with("flo2-core's own: reflow2 0.105.0 does not take it."));
            // Optional: no tool requires it.
            let required = tool["inputSchema"]["required"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            assert!(!required.contains(&json!("working_on")), "{}", tool["name"]);
        } else {
            reading += 1;
        }
    }
    assert_eq!(
        (writing, reading),
        (53, 23),
        "of the 76 tools served, 53 write"
    );
    // The bytes the argument adds to the list a client is sent.
    assert_eq!(added_to_each, BTreeMap::from([(234, 53)]));
    assert_eq!(listed.to_string().len() - without.to_string().len(), 12_402);
}

// =================================================================================================================
// What a read is handed of the session: `what_next`'s `current_increment`
// =================================================================================================================

/// The field flo2-core adds to `what_next`'s reply, from the one place it is kept.
fn what_next_field() -> String {
    let kept: Value = serde_json::from_str(include_str!("../../tools/tests/shared/added.json"))
        .expect("added.json is JSON");
    let of_the_tool: Vec<String> = kept["fields"]
        .as_array()
        .expect("added.json holds `fields`")
        .iter()
        .filter(|row| row["tool"] == "what_next")
        .map(|row| row["field"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(of_the_tool, ["current_increment"]);
    of_the_tool[0].clone()
}

/// One call of `what_next` through the stages: what its reply says of the current increment, or null. The stage
/// that puts `increment` on a write's reply does not run for it.
fn next_in(program: &Program, design: &OpenDesign, facts: &CallFacts) -> Value {
    let (result, trace) = traced(program, design, "what_next", json!({}), facts);
    assert!(!trace.stages.contains(&12), "{:?}", trace.stages);
    assert_eq!(trace.increment_reads, 0);
    let reply = data(&result);
    assert!(
        reply.get(field()).is_none(),
        "a read's reply holds no `increment`"
    );
    reply.get(what_next_field()).cloned().unwrap_or(Value::Null)
}

/// The design with one open increment that holds a step, and a second open increment, later in the line, that
/// holds none.
fn with_two_increments() -> (Program, OpenDesign) {
    let (program, design) = with_an_increment();
    data(&call(
        &program,
        &design,
        "plan_epoch",
        json!({"id": "epoch:other", "name": "The other", "epoch_type": "milestone", "sequence": 50}),
        &facts(&Increments::default()),
    ));
    (program, design)
}

#[test]
fn what_a_session_said_on_a_write_is_the_increment_what_next_answers_inside() {
    let (program, design) = with_two_increments();
    let (first, second) = (Increments::default(), Increments::default());
    // Nothing said yet: the increment the design works out, on either connection.
    for session in [&first, &second] {
        let before = next_in(&program, &design, &facts(session));
        assert_eq!(
            (before["epoch_id"].as_str(), before["by"].as_str()),
            (Some("epoch:open"), Some("worked_out"))
        );
        assert_eq!(before["items"][0]["item_id"], "req:00040");
    }
    // The first connection names its increment on a write. The write's reply and the read that follows name the
    // same increment, the same way.
    let mut a = outside(0);
    a["working_on"] = json!("epoch:other");
    let wrote = increment(&call(
        &program,
        &design,
        "add_requirement",
        a,
        &facts(&first),
    ));
    assert_eq!(
        (wrote["epoch_id"].as_str(), wrote["by"].as_str()),
        (Some("epoch:other"), Some("session"))
    );
    let read = next_in(&program, &design, &facts(&first));
    for member in ["epoch_id", "name", "by"] {
        assert_eq!(read[member], wrote[member], "{member}: {read}");
    }
    assert_eq!(
        read,
        json!({"epoch_id": "epoch:other", "name": "The other", "by": "session",
               "scheduled": 0, "delivered": 0, "withdrawn": 0, "shown": 0, "not_shown": 0, "items": []})
    );
    // What the first said is its own: the second connection, on the same design, is answered with the one worked
    // out, and so is a call handed no memory.
    for other in [facts(&second), CallFacts::nobody_named()] {
        let read = next_in(&program, &design, &other);
        assert_eq!(
            (read["epoch_id"].as_str(), read["by"].as_str()),
            (Some("epoch:open"), Some("worked_out"))
        );
    }
    // A single call from the shell has said nothing: it is its own connection, with an empty memory.
    let through_shell = Connection {
        through_shell: true,
        ..connection()
    };
    let alone = match program.prepare(
        "what_next",
        args(json!({})),
        &through_shell,
        &CallFacts::nobody_named(),
        &Counts::default(),
    ) {
        Stage::Ready(ready) => program.run(&design, ready, &CallFacts::nobody_named()),
        Stage::Answered(answer) => answer,
    };
    assert_eq!(data(&alone)[what_next_field()]["by"], "worked_out");
    // The first connection is still answered inside its own.
    assert_eq!(
        next_in(&program, &design, &facts(&first))["epoch_id"],
        "epoch:other"
    );
}

#[test]
fn what_next_changes_nothing_of_the_session_however_often_it_is_asked() {
    let (program, design) = with_two_increments();
    let session = Increments::default();
    let write = |n: usize, working_on: Option<&str>| {
        let mut a = outside(n);
        if let Some(id) = working_on {
            a["working_on"] = json!(id);
        }
        increment(&call(
            &program,
            &design,
            "add_requirement",
            a,
            &facts(&session),
        ))
    };
    // The count of writes outside the increments is not moved and not put back by a read between them: the third
    // write outside is still the one that is asked.
    assert!(!asked(&write(0, None)));
    next_in(&program, &design, &facts(&session));
    assert!(!asked(&write(1, None)));
    for _ in 0..3 {
        next_in(&program, &design, &facts(&session));
    }
    assert!(asked(&write(2, None)));

    // The session names the other increment, which then arrives, marked by another connection. The read works the
    // current increment out and says that the word no longer holds, however often it is asked.
    assert_eq!(write(3, Some("epoch:other"))["by"], "session");
    assert_eq!(
        next_in(&program, &design, &facts(&session))["epoch_id"],
        "epoch:other"
    );
    data(&call(
        &program,
        &design,
        "add_epoch",
        json!({"id": "epoch:other", "status": "arrived"}),
        &facts(&Increments::default()),
    ));
    let said = "'epoch:other', which this session said it was working on, reads `arrived` now, so the current \
                increment is worked out again.";
    for _ in 0..3 {
        let read = next_in(&program, &design, &facts(&session));
        assert_eq!(
            (read["epoch_id"].as_str(), read["by"].as_str()),
            (Some("epoch:open"), Some("worked_out"))
        );
        assert_eq!(read["no_longer"], said, "{read}");
    }
    // The session's next write still says it, in the same sentence, once: the reads let go of nothing. After it
    // no read says it.
    let next = write(4, None);
    assert_eq!(next["no_longer"], said, "{next}");
    assert_eq!(next["by"], "worked_out");
    assert!(
        next_in(&program, &design, &facts(&session))
            .get("no_longer")
            .is_none()
    );
    assert!(write(5, None).get("no_longer").is_none());
}

#[test]
fn an_increment_one_connection_named_and_another_closed_is_said_on_the_firsts_read() {
    let (program, design) = with_two_increments();
    let (first, second) = (Increments::default(), Increments::default());
    let mut a = outside(0);
    a["working_on"] = json!("epoch:other");
    let wrote = increment(&call(
        &program,
        &design,
        "add_requirement",
        a,
        &facts(&first),
    ));
    assert_eq!(wrote["by"], "session");
    // The second connection closes the increment the first one named.
    data(&call(
        &program,
        &design,
        "close_increment",
        json!({"epoch_id": "epoch:other", "how": "deferred", "reason": "Not this season.",
               "approver": "who:tester"}),
        &facts(&second),
    ));
    // The first connection's read is answered with the increment worked out, and is told what became of the one
    // it named, in the sentence its next write says.
    let read = next_in(&program, &design, &facts(&first));
    assert_eq!(
        (read["epoch_id"].as_str(), read["by"].as_str()),
        (Some("epoch:open"), Some("worked_out"))
    );
    let said = read["no_longer"]
        .as_str()
        .expect("the read says it")
        .to_string();
    assert_eq!(
        said,
        "'epoch:other', which this session said it was working on, reads `deferred` now, so the current increment \
         is worked out again."
    );
    // The second connection named nothing, and is told nothing of it.
    assert!(
        next_in(&program, &design, &facts(&second))
            .get("no_longer")
            .is_none()
    );
    let next = increment(&call(
        &program,
        &design,
        "add_requirement",
        outside(1),
        &facts(&first),
    ));
    assert_eq!(next["no_longer"], said.as_str());
}

#[test]
fn one_connection_is_answered_by_what_next_for_each_design_apart() {
    let program = Program::new(callpath::VERSION).expect("the call path");
    let session = Increments::default();
    let designs: Vec<OpenDesign> = ["aaaaaaaaaaaaaaaa", "bbbbbbbbbbbbbbbb"]
        .into_iter()
        .map(|id| {
            let design = design_of(
                &program,
                json!({"graph_id": id, "edges": [], "nodes": [
                    {"node_type": "Contributor", "node_id": "who:tester", "properties": {"name": "Tester"}}]}),
            );
            for (tool, a) in [
                ("add_requirement", json!({"id": "req:scheduled", "name": "A letter is stamped",
                                           "statement": "Every letter leaves the office with a stamp."})),
                ("plan_epoch", json!({"id": "epoch:one", "name": "One", "epoch_type": "milestone",
                                      "sequence": 1, "steps": [{"item_id": "req:scheduled"}]})),
                ("plan_epoch", json!({"id": "epoch:two", "name": "Two", "epoch_type": "milestone",
                                      "sequence": 2})),
            ] {
                data(&call(&program, &design, tool, a, &facts(&Increments::default())));
            }
            design
        })
        .collect();
    // Said on the first design. The ids are the same on both, and the second is still answered with the one worked
    // out.
    let mut a = outside(0);
    a["working_on"] = json!("epoch:two");
    data(&call(
        &program,
        &designs[0],
        "add_requirement",
        a,
        &facts(&session),
    ));
    let (on_the_first, on_the_second) = (
        next_in(&program, &designs[0], &facts(&session)),
        next_in(&program, &designs[1], &facts(&session)),
    );
    assert_eq!(
        (
            on_the_first["epoch_id"].as_str(),
            on_the_first["by"].as_str()
        ),
        (Some("epoch:two"), Some("session"))
    );
    assert_eq!(
        (
            on_the_second["epoch_id"].as_str(),
            on_the_second["by"].as_str()
        ),
        (Some("epoch:one"), Some("worked_out"))
    );
    assert_eq!(on_the_second["items"][0]["name"], "A letter is stamped");
}

/// Nothing is stored for the field: a design asked what is next, by a session that named its increment and by one
/// that did not, exports the same bytes as before it was asked, and `loop_status` answers the same.
#[test]
fn what_next_stores_nothing_so_the_export_is_the_same_before_and_after() {
    let (program, design) = with_two_increments();
    let session = Increments::default();
    let mut a = outside(0);
    a["working_on"] = json!("epoch:other");
    data(&call(
        &program,
        &design,
        "add_requirement",
        a,
        &facts(&session),
    ));
    let export = || {
        let exported = call(
            &program,
            &design,
            "export_graph",
            json!({}),
            &CallFacts::nobody_named(),
        );
        assert!(!refused(&exported));
        bytes(&exported)
    };
    let (before, status_before) = (export(), loop_status(&program, &design));
    for limit in [json!({}), json!({"limit": 0}), json!({"limit": 10})] {
        for asking in [facts(&session), facts(&Increments::default())] {
            let answered = call(&program, &design, "what_next", limit.clone(), &asking);
            assert!(data(&answered)[what_next_field()].is_object(), "{limit}");
        }
    }
    assert_eq!(export(), before);
    assert!(!before.contains(&what_next_field()));
    assert_eq!(loop_status(&program, &design), status_before);
}
