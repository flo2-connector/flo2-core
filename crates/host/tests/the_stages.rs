//! The points of interface 7 (`docs/interfaces/07-a-tool.md`), section 9, and of interface 13
//! (`docs/interfaces/13-what-a-kind-offers.md`), section 8, that are about the stages `callpath` puts around a
//! handler, held through the stages as the program runs them, on designs in memory, with each call's `Trace`.
//!
//! The stages marked "step 4" that are built are 3 (cleaning), 8 (the receipt), 9 (the hints a reply offers, since
//! build 6, step 4) and 12 (the open increment); stage 10 has nothing to hold until there is something to remove.

use callpath::session::{
    Allows, CallFacts, Connection, Counts, Established, Increments, Named, Stop, WayOfRunning,
};
use callpath::{OpenDesign, Program, Stage, StepFour, Trace};
use rmcp::ErrorData;
use rmcp::model::CallToolResult;
use serde_json::{Map, Value, json};
use store::{OpenMode, Place, Store};

const DESIGN_ID: &str = "0123456789abcdef";

/// A long statement: over the 200 characters a receipt gives by their size.
/// A requirement's hint, in reflow2's words, as a write says it when its end-of-batch hints are due.
const LOOP_HINT: &str = "loop: when this capture batch lands, run detect_gaps (detect-and-ask) — loop_status says what's owed";

const LONG: &str = "The heater brings the room from ten to twenty degrees within forty minutes, at any supply \
     voltage between 207 and 253 volts, and holds it there within half a degree until the thermostat is set lower or \
     the overheat cut-out trips, whichever comes first.";

fn connection(read_only: bool) -> Connection {
    Connection {
        way: WayOfRunning::OwnMachine,
        allows: Allows {
            open_files: true,
            reach_out: true,
            read_only,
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

fn writing_for(id: &str) -> CallFacts {
    CallFacts {
        writes_for: Named {
            id: Some(id.into()),
            established: Established::CallerSaid,
        },
        acting_agent: Named {
            id: None,
            established: Established::Nobody("no agent was named on this call"),
        },
        seat: None,
        design_owners: Vec::new(),
        increments: Increments::default(),
        stop: Stop::default(),
        ..CallFacts::nobody_named()
    }
}

fn tester() -> CallFacts {
    writing_for("who:tester")
}

fn args(v: Value) -> Option<Map<String, Value>> {
    match v {
        Value::Object(m) => Some(m),
        _ => None,
    }
}

/// The records most checks write between.
fn records() -> Vec<Value> {
    vec![
        json!({"node_type": "Contributor", "node_id": "who:tester", "properties": {"name": "Tester"}}),
        json!({"node_type": "Requirement", "node_id": "req:a",
               "properties": {"name": "The pump starts", "statement": "The pump starts within two seconds."}}),
        json!({"node_type": "Requirement", "node_id": "req:b",
               "properties": {"name": "The tank fills", "statement": "The tank fills within an hour."}}),
        json!({"node_type": "Artifact", "node_id": "art:a",
               "properties": {"name": "The pump's wiring", "location": "wiring.pdf", "artifact_type": "drawing"}}),
        json!({"node_type": "Release", "node_id": "rel:1", "properties": {"name": "The first release"}}),
    ]
}

/// A design in memory holding these records, put together as the program puts one together.
fn design_of(program: &Program, nodes: Vec<Value>) -> OpenDesign {
    design_with(program, nodes, Vec::new())
}

/// A design in memory holding these records and links, put together as the program puts one together.
fn design_with(program: &Program, nodes: Vec<Value>, edges: Vec<Value>) -> OpenDesign {
    let store =
        Store::open(&Place::Memory, &callpath::key_spaces(), OpenMode::MakeNew).expect("a store");
    let design = callpath::put_together(
        &Place::Memory,
        store,
        Some((DESIGN_ID.into(), "the stages".into())),
    )
    .expect("a design");
    let imported = program
        .run_call(
            &design,
            "import_graph",
            args(json!({"document": {"graph_id": DESIGN_ID, "nodes": nodes, "edges": edges}})),
            &connection(false),
            &CallFacts::nobody_named(),
            &Counts::default(),
        )
        .expect("the import ran");
    assert_ne!(imported.is_error, Some(true), "the import was refused");
    design
        .search()
        .wait_confirmed()
        .expect("the index confirmed");
    design
}

/// One call through the stages, and what it did.
struct Called {
    result: Result<CallToolResult, ErrorData>,
    trace: Trace,
    /// Whether the call went past the stages that need no design.
    reached_the_design: bool,
    /// What the store read, the text index's catching up included.
    read: u64,
}

impl Called {
    fn refused(&self) -> bool {
        match &self.result {
            Err(_) => true,
            Ok(r) => r.is_error == Some(true),
        }
    }

    /// The words of a refusal: a stage's, in a reply marked as an error, or a handler's, in an error.
    fn words(&self) -> String {
        match &self.result {
            Ok(r) => serde_json::to_value(r).unwrap()["content"][0]["text"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            Err(e) => e.message.to_string(),
        }
    }

    fn data(&self) -> Value {
        let result = self.result.as_ref().expect("a reply");
        serde_json::to_value(result).unwrap()["structuredContent"].clone()
    }
}

fn read_so_far(design: &OpenDesign) -> u64 {
    let stats = design.design().store_stats();
    stats.values_copied_out + stats.keys_passed_over
}

fn call_on(
    program: &Program,
    design: &OpenDesign,
    name: &str,
    a: Value,
    facts: &CallFacts,
    connection: &Connection,
) -> Called {
    let mut trace = Trace::default();
    // The text index's worker is held back from the design while the call runs, and what the call wrote is taken
    // in on this thread once it has answered. The trace counts each stage by what the store read while it ran, and
    // the worker, taking in a write on its own thread, could otherwise read inside a stage's count: on a loaded
    // machine its reading of a new requirement fell inside stage 12's, and was taken off what the call read
    // outside its handler (11 where 13 was read; 2 runs in 60 on two busy cores, 2026-12-21).
    design.search().hold(true);
    let before = read_so_far(design);
    let (result, reached_the_design) = match program.prepare_traced(
        name,
        args(a),
        connection,
        facts,
        &Counts::default(),
        &mut trace,
    ) {
        Stage::Ready(ready) => (program.run_traced(design, ready, facts, &mut trace), true),
        Stage::Answered(answer) => (answer, false),
    };
    design
        .search()
        .wait_confirmed()
        .expect("the index confirmed");
    design.search().hold(false);
    Called {
        result,
        trace,
        reached_the_design,
        read: read_so_far(design) - before,
    }
}

fn call(program: &Program, design: &OpenDesign, name: &str, a: Value, facts: &CallFacts) -> Called {
    call_on(program, design, name, a, facts, &connection(false))
}

fn program() -> Program {
    Program::new(callpath::VERSION).expect("the call path")
}

// ---- interface 7, section 9 ---------------------------------------------------------------------------------------

/// A call with an argument the tool does not declare is refused before the handler runs: the call never reaches
/// the design, and its arguments are never handed to a handler.
#[test]
fn an_argument_the_tool_does_not_declare_is_refused_before_the_handler_runs() {
    let program = program();
    let design = design_of(&program, records());
    for (tool, a) in [
        ("get_node", json!({"id": "req:a", "nmae": 1})),
        (
            "add_requirement",
            json!({"id": "req:c", "name": "N", "statement": "S", "nmae": 1}),
        ),
    ] {
        let before = design.design().commit_number();
        let called = call(&program, &design, tool, a, &tester());
        assert!(called.refused(), "{tool}");
        assert!(!called.reached_the_design, "{tool} reached the design");
        assert_eq!(called.trace.stages, [1, 2], "{tool}");
        assert_eq!(
            called.trace.argument_passes[5], 0,
            "{tool}: no handler was handed them"
        );
        assert!(
            called
                .words()
                .starts_with(&format!("`{tool}` was refused before it ran")),
            "{tool}"
        );
        assert_eq!(design.design().commit_number(), before);
    }
}

/// A handler's refusal leaves the design unchanged; a reply commits exactly once.
#[test]
fn a_handlers_refusal_changes_nothing_and_a_reply_commits_exactly_once() {
    let program = program();
    let design = design_of(&program, records());

    let before = design.design().commit_number();
    let refused = call(
        &program,
        &design,
        "replace_text",
        json!({"node_id": "req:none", "field": "statement", "new": "Something else."}),
        &tester(),
    );
    assert!(refused.refused());
    assert!(refused.reached_the_design);
    assert_eq!(
        design.design().commit_number(),
        before,
        "a refusal changes nothing"
    );
    assert_eq!((refused.trace.commits, refused.trace.discards), (0, 1));

    let replied = call(
        &program,
        &design,
        "add_requirement",
        json!({"id": "req:c", "name": "The gate latches", "statement": "The gate latches when it swings shut."}),
        &tester(),
    );
    assert!(!replied.refused(), "{}", replied.words());
    assert_eq!((replied.trace.commits, replied.trace.discards), (1, 0));
    assert_ne!(design.design().commit_number(), before, "a reply commits");
    let after_one = design.design().commit_number();
    let read_back = call(
        &program,
        &design,
        "get_node",
        json!({"id": "req:c"}),
        &tester(),
    );
    assert!(!read_back.refused());
    assert_eq!(
        design.design().commit_number(),
        after_one,
        "one commit, and a read commits nothing"
    );
}

/// Every served tool that declares `check_only` is called with it, and `release_includes_all` without `apply`: the
/// commit number is the same before and after, and the call path discards the batch (interface 7, rule 5).
#[test]
fn a_check_only_call_changes_nothing() {
    let program = program();
    let tools = serde_json::to_value(program.list_tools()).unwrap();
    let mut declaring: Vec<String> = tools["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["inputSchema"]["properties"].get("check_only").is_some())
        .map(|t| t["name"].as_str().unwrap().to_string())
        .collect();
    declaring.sort();
    let cases = [
        (
            "acknowledge_gaps",
            json!({"check_only": true, "gaps": [
                {"gap_id": "gap:00000000000000ff", "affected_ids": ["req:a"], "reason": "Met elsewhere.",
                 "approver": "who:tester"}]}),
        ),
        (
            "create_edges",
            json!({"check_only": true, "edges": [
                {"edge_type": "DEPENDS_ON", "from_id": "req:a", "to_id": "req:b"}]}),
        ),
        (
            "create_nodes",
            json!({"check_only": true, "nodes": [
                {"node_type": "Actor", "id": "act:two", "props": {"name": "Two"}}]}),
        ),
        (
            "draw_edges",
            json!({"check_only": true, "edges": [
                {"tool": "depends_on", "arguments": {"from_id": "req:a", "to_id": "req:b"}}]}),
        ),
        (
            "import_graph",
            json!({"check_only": true, "document": {"graph_id": DESIGN_ID, "nodes": [
                {"node_type": "Actor", "node_id": "act:x", "properties": {"name": "X"}}], "edges": []}}),
        ),
        (
            "set_artifact_checksums",
            json!({"check_only": true, "accepts": [
                {"artifact_id": "art:a", "checksum": "sha256:00", "disposition": "baseline_established"}]}),
        ),
    ];
    let named: Vec<&str> = cases.iter().map(|(tool, _)| *tool).collect();
    assert_eq!(
        declaring, named,
        "every served tool that declares check_only has a case"
    );

    let design = design_of(&program, records());
    let mut checks = cases.to_vec();
    checks.push(("release_includes_all", json!({"release_id": "rel:1"})));
    for (tool, a) in checks {
        let before = design.design().commit_number();
        let opened = design.design().batches_opened();
        let called = call(&program, &design, tool, a, &tester());
        assert!(!called.refused(), "{tool}: {}", called.words());
        assert_eq!(
            design.design().commit_number(),
            before,
            "{tool} changed nothing"
        );
        if tool != "import_graph" && tool != "release_includes_all" {
            // The call path discarded its batch, whatever the handler answered.
            assert_eq!(
                (
                    called.trace.commits,
                    called.trace.discards,
                    called.trace.credits_asked
                ),
                (0, 1, 0),
                "{tool}"
            );
            assert_eq!(design.design().batches_opened(), opened + 1, "{tool}");
        }
    }
}

/// What every stage's own check shows, on a fresh design each: the checks of a stage left out are not asked.
fn every_stage_check(program: &Program, left_out: Option<StepFour>) {
    let label = format!("{left_out:?} left out");

    // Stage 1: an unknown tool, in reflow2's words.
    let design = design_of(program, records());
    let unknown = call(program, &design, "no_such_tool", json!({}), &tester());
    assert!(
        unknown
            .words()
            .starts_with("tool not found: no tool named `no_such_tool`"),
        "{label}"
    );
    assert_eq!(unknown.trace.stages, [1], "{label}");

    // Stage 2: an argument not declared, and a bad `echo`, refused before running.
    let undeclared = call(program, &design, "get_node", json!({"nmae": 1}), &tester());
    assert!(
        undeclared.refused() && !undeclared.reached_the_design,
        "{label}"
    );
    let echo = call(
        program,
        &design,
        "add_requirement",
        json!({"id": "req:c", "name": "N", "statement": "S", "echo": "all"}),
        &tester(),
    );
    // Refused by stage 2: the form the tool served already lists `echo`'s two values.
    assert!(echo.refused() && !echo.reached_the_design, "{label}");
    assert_eq!(echo.trace.stages, [1, 2], "{label}");

    // Stage 3: a write's text cleaned, and the note of what was cleaned; an id holding a hidden character refused.
    if left_out != Some(StepFour::Clean) {
        let cleaned = call(
            program,
            &design,
            "add_requirement",
            json!({"id": "req:clean", "name": "The lid\u{200B} seals", "statement": "The lid seals against driving rain."}),
            &tester(),
        );
        assert!(!cleaned.refused(), "{label}: {}", cleaned.words());
        assert!(
            cleaned.data().get("sanitized").is_some(),
            "{label}: the note is there"
        );
        let stored = call(
            program,
            &design,
            "get_node",
            json!({"id": "req:clean"}),
            &tester(),
        );
        assert_eq!(
            stored.data()["node"]["properties"]["name"],
            "The lid seals",
            "{label}"
        );
        let hidden_id = call(
            program,
            &design,
            "add_requirement",
            json!({"id": "req:hid\u{200B}den", "name": "N", "statement": "S"}),
            &tester(),
        );
        assert!(
            hidden_id.refused() && !hidden_id.reached_the_design,
            "{label}"
        );
    } else {
        let not_cleaned = call(
            program,
            &design,
            "add_requirement",
            json!({"id": "req:clean", "name": "The lid\u{200B} seals", "statement": "The lid seals against driving rain."}),
            &tester(),
        );
        assert!(!not_cleaned.refused(), "{label}: {}", not_cleaned.words());
        assert!(!not_cleaned.trace.stages.contains(&3), "{label}");
        assert!(not_cleaned.data().get("sanitized").is_none(), "{label}");
    }

    // Stage 4: a write on a design served for reading only, and a writer the design does not hold.
    let read_only = call_on(
        program,
        &design,
        "add_requirement",
        json!({"id": "req:c", "name": "N", "statement": "S"}),
        &tester(),
        &connection(true),
    );
    assert!(
        read_only.refused() && !read_only.reached_the_design,
        "{label}"
    );
    assert!(read_only.words().contains("READ-ONLY"), "{label}");
    let opened = design.design().batches_opened();
    let stranger = call(
        program,
        &design,
        "add_requirement",
        json!({"id": "req:c", "name": "N", "statement": "S"}),
        &writing_for("who:stranger"),
    );
    assert!(stranger.refused(), "{label}");
    assert!(
        stranger
            .words()
            .starts_with("This call writes for 'who:stranger'"),
        "{label}"
    );
    assert_eq!(
        design.design().batches_opened(),
        opened,
        "{label}: no batch was opened"
    );

    // Stages 5 to 7: a reply commits once with the writer's credit; a refusal and a check are discarded.
    let before = design.design().commit_number();
    let written = call(
        program,
        &design,
        "add_requirement",
        json!({"id": "req:long", "name": "The heater warms the room", "statement": LONG}),
        &tester(),
    );
    assert!(!written.refused(), "{label}: {}", written.words());
    assert_eq!(
        (
            written.trace.credits_asked,
            written.trace.commits,
            written.trace.discards
        ),
        (1, 1, 0),
        "{label}"
    );
    assert_ne!(design.design().commit_number(), before, "{label}");
    let before = design.design().commit_number();
    let refused = call(
        program,
        &design,
        "replace_text",
        json!({"node_id": "req:none", "field": "statement", "new": "S"}),
        &tester(),
    );
    assert!(refused.refused(), "{label}");
    assert_eq!(
        (
            refused.trace.credits_asked,
            refused.trace.commits,
            refused.trace.discards
        ),
        (0, 0, 1),
        "{label}"
    );
    assert_eq!(design.design().commit_number(), before, "{label}");

    // Stage 8: a write's reply as a receipt, a long value given by its size; `echo: "node"` gives it whole.
    let long_value = &written.data()["properties"]["statement"];
    if left_out != Some(StepFour::Receipt) {
        assert!(
            long_value.is_null(),
            "{label}: the long value is given by its size"
        );
        assert!(
            written.data()["elided"]["statement"].is_number(),
            "{label}: {}",
            written.data()
        );
        let whole = call(
            program,
            &design,
            "add_requirement",
            json!({"id": "req:long", "name": "The heater warms the room", "statement": LONG, "echo": "node"}),
            &tester(),
        );
        assert!(!whole.refused(), "{label}: {}", whole.words());
        assert!(whole.trace.stages.contains(&8), "{label}");
    } else {
        assert!(!written.trace.stages.contains(&8), "{label}");
        assert_eq!(
            long_value, LONG,
            "{label}: the reply as the handler built it"
        );
    }

    // Stage 9: the hints the reply offers, put on it last, and their names in the notes beside it.
    let notes = written
        .result
        .as_ref()
        .ok()
        .and_then(|r| r.meta.as_ref())
        .and_then(|m| m.0.get("reflow2/cues"))
        .cloned();
    if left_out != Some(StepFour::Hints) {
        assert_eq!(written.trace.stages.last(), Some(&9), "{label}");
        let items = written.data()["cues"]["items"].clone();
        assert!(
            items.as_array().is_some_and(|i| !i.is_empty()),
            "{label}: {}",
            written.data()
        );
        let notes = notes.expect("the names of the hints offered");
        assert!(
            notes
                .as_array()
                .unwrap()
                .contains(&json!("loop_hint/detect_gaps")),
            "{label}: {notes}"
        );
        // A refusal offers no hint.
        assert!(
            !refused.result.as_ref().is_ok_and(|r| r.meta.is_some()),
            "{label}"
        );
    } else {
        assert!(!written.trace.stages.contains(&9), "{label}");
        assert!(written.data().get("cues").is_none(), "{label}");
        assert!(notes.is_none(), "{label}");
    }
}

/// Interface 7, rule 9: with any one stage marked "step 4" left out, every other stage's checks still pass.
#[test]
fn with_any_one_step_four_stage_left_out_every_other_stages_checks_still_pass() {
    every_stage_check(&program(), None);
    for stage in [
        StepFour::Clean,
        StepFour::Receipt,
        StepFour::Increment,
        StepFour::Hints,
    ] {
        let program = Program::leaving_out(callpath::VERSION, &[stage]).expect("the call path");
        every_stage_check(&program, Some(stage));
    }
    // Stage 3's note does not ride on stage 8: with the receipt left out, a cleaned write still says what was
    // cleaned.
    let program =
        Program::leaving_out(callpath::VERSION, &[StepFour::Receipt]).expect("the call path");
    let design = design_of(&program, records());
    let cleaned = call(
        &program,
        &design,
        "add_requirement",
        json!({"id": "req:clean", "name": "The lid\u{200B} seals", "statement": "The lid seals against driving rain."}),
        &tester(),
    );
    assert!(cleaned.data().get("sanitized").is_some());
}

/// Detailed design 12, choice P3: over one connection that sends no seat, an end-of-batch hint offered on a write is
/// held back on the next write over it, and offered again once the call it names is made; another connection is
/// offered it on its own first write.
#[test]
fn a_hint_offered_over_a_connection_is_held_back_there_until_it_is_acted_on() {
    let program = program();
    let design = design_of(&program, records());
    let one = tester();
    let write = |facts: &CallFacts, id: &str| {
        let called = call(
            &program,
            &design,
            "add_requirement",
            json!({"id": id, "name": "The valve closes", "statement": "The valve closes within a second."}),
            facts,
        );
        assert!(!called.refused(), "{id}: {}", called.words());
        called.data()
    };
    let first = write(&one, "req:p1");
    assert_eq!(first["loop_hint"], LOOP_HINT);
    assert!(first.get("cues").is_some(), "{first}");
    let second = write(&one, "req:p2");
    assert_ne!(second["loop_hint"], LOOP_HINT);
    assert!(
        second.get("cues").is_none(),
        "the held-back hint offers nothing: {second}"
    );
    // Another connection, the same writer: offered whole.
    let other = write(&tester(), "req:p3");
    assert_eq!(other["loop_hint"], LOOP_HINT);
    // The call the hint names, made over the first connection: the hint is offered there again.
    let gaps = call(&program, &design, "detect_gaps", json!({}), &one);
    assert!(!gaps.refused(), "{}", gaps.words());
    let after = write(&one, "req:p4");
    assert_eq!(after["loop_hint"], LOOP_HINT);
}

/// Calls refused before a design is named for them count in the 25 calls an end-of-batch hint is held back for, as
/// reflow2 counts every call of a session (detailed design 12, "The table of hints held back").
#[test]
fn calls_refused_before_a_design_is_named_count_in_the_25() {
    let program = program();
    let design = design_of(&program, records());
    let one = tester();
    let counts = Counts::default();
    let through = |name: &str, a: Value| -> Value {
        let mut trace = Trace::default();
        let result = match program.prepare_traced(
            name,
            args(a),
            &connection(false),
            &one,
            &counts,
            &mut trace,
        ) {
            Stage::Ready(ready) => program.run_traced(&design, ready, &one, &mut trace),
            Stage::Answered(answer) => answer,
        };
        result.map_or(Value::Null, |r| {
            serde_json::to_value(r).unwrap()["structuredContent"].clone()
        })
    };
    let write = |id: &str| {
        through(
            "add_requirement",
            json!({"id": id, "name": "The lamp dims", "statement": "The lamp dims at dusk."}),
        )["loop_hint"]
            .clone()
    };
    assert_eq!(write("req:q1"), LOOP_HINT);
    assert_ne!(write("req:q2"), LOOP_HINT, "held back on the next write");
    // Two calls made; 24 refused before a design is named make 26, past the 25.
    for _ in 0..24 {
        assert_eq!(through("no_such_tool", json!({})), Value::Null);
    }
    assert_eq!(write("req:q3"), LOOP_HINT, "offered again");
}

/// Interface 7, rule 11: no stage walks a call's arguments more than once. Stage 2 checks them, stage 3 cleans a
/// write's, and stage 6 hands them to the handler; no other stage walks them.
#[test]
fn no_stage_walks_a_calls_arguments_more_than_once() {
    let program = program();
    let design = design_of(&program, records());
    for (tool, a, cleaned) in [
        ("get_node", json!({"id": "req:a"}), false),
        (
            "add_requirement",
            json!({"id": "req:c", "name": "The gate latches", "statement": "The gate latches when it swings shut."}),
            true,
        ),
        (
            "create_nodes",
            json!({"check_only": true, "nodes": [{"node_type": "Actor", "id": "act:two", "props": {"name": "Two"}}]}),
            true,
        ),
        (
            "import_graph",
            json!({"document": {"graph_id": DESIGN_ID, "nodes": [
                {"node_type": "Actor", "node_id": "act:x", "properties": {"name": "X"}}], "edges": []}}),
            false,
        ),
    ] {
        let called = call(&program, &design, tool, a, &tester());
        assert!(!called.refused(), "{tool}: {}", called.words());
        let passes = called.trace.argument_passes;
        let mut expected = [0; 10];
        expected[1] = 1;
        expected[2] = u32::from(cleaned);
        expected[5] = 1;
        assert_eq!(passes, expected, "{tool}");
    }
}

// ---- interface 13, section 8 --------------------------------------------------------------------------------------

/// `callpath` asks for the writer's credit exactly once for each batch it commits, and never for one it discards.
#[test]
fn the_writers_credit_is_asked_once_for_each_batch_committed() {
    let program = program();
    let design = design_of(&program, records());
    for (tool, a, commits) in [
        (
            "add_requirement",
            json!({"id": "req:c", "name": "The gate latches", "statement": "The gate latches when it swings shut."}),
            true,
        ),
        (
            "create_nodes",
            json!({"nodes": [{"node_type": "Actor", "id": "act:two", "props": {"name": "Two"}},
                             {"node_type": "Actor", "id": "act:three", "props": {"name": "Three"}}]}),
            true,
        ),
        (
            "create_edge",
            json!({"edge_type": "DEPENDS_ON", "from_id": "req:a", "to_id": "req:b"}),
            true,
        ),
        (
            "replace_text",
            json!({"node_id": "req:a", "field": "statement", "new": "The pump starts within one second."}),
            true,
        ),
        (
            "replace_text",
            json!({"node_id": "req:none", "field": "statement", "new": "S"}),
            false,
        ),
        (
            "create_nodes",
            json!({"check_only": true, "nodes": [{"node_type": "Actor", "id": "act:four", "props": {"name": "Four"}}]}),
            false,
        ),
    ] {
        let called = call(&program, &design, tool, a, &tester());
        assert_eq!(
            called.refused(),
            !commits && tool == "replace_text",
            "{tool}"
        );
        let expected = u32::from(commits);
        assert_eq!(
            (called.trace.credits_asked, called.trace.commits),
            (expected, expected),
            "{tool}"
        );
    }
}

/// A design of the records above and `extra` contributors more.
fn with_contributors(program: &Program, extra: usize) -> OpenDesign {
    let mut nodes = records();
    for i in 0..extra {
        nodes.push(
            json!({"node_type": "Contributor", "node_id": format!("who:c{i:04}"),
                          "properties": {"name": format!("Contributor {i:04}")}}),
        );
    }
    nodes.push(json!({"node_type": "Contributor", "node_id": "who:bot",
                      "properties": {"name": "A bot", "kind": "automated_agent"}}));
    design_of(program, nodes)
}

/// A write naming a writer the design does not hold is refused before its batch is opened, and reads the same at
/// one contributor and at a thousand: no contributor is scanned.
#[test]
fn a_writer_the_design_does_not_hold_is_refused_before_a_batch_is_opened_and_no_contributor_is_scanned()
 {
    let program = program();
    let mut person_as_agent = tester();
    person_as_agent.acting_agent = Named {
        id: Some("who:tester".into()),
        established: Established::CallerSaid,
    };
    let refusals: [(&str, CallFacts); 3] = [
        ("an id no contributor holds", writing_for("who:stranger")),
        ("a name given in place of an id", writing_for("Tester")),
        ("a person named as the acting agent", person_as_agent),
    ];
    let mut reads: Vec<Vec<u64>> = Vec::new();
    for extra in [0, 1_000] {
        let design = with_contributors(&program, extra);
        let mut at_this_size = Vec::new();
        for (what, facts) in &refusals {
            let opened = design.design().batches_opened();
            let before = design.design().commit_number();
            let called = call(
                &program,
                &design,
                "add_requirement",
                json!({"id": "req:c", "name": "The gate latches", "statement": "The gate latches when it swings shut."}),
                facts,
            );
            assert!(called.refused(), "{what}");
            assert!(called.reached_the_design, "{what}: checked on the design");
            assert_eq!(
                design.design().batches_opened(),
                opened,
                "{what}: no batch was opened"
            );
            assert_eq!(design.design().commit_number(), before, "{what}");
            at_this_size.push(called.read);
        }
        reads.push(at_this_size);
    }
    assert_eq!(
        reads[0], reads[1],
        "the stored items each refusal read, at 1 contributor and at 1,001"
    );
}

// ---- interface 9, section 8 ---------------------------------------------------------------------------------------

/// What a call read outside its handler and the two readings stage 12 counts apart: the stages around it, the
/// establishing of its caller among them, its commit, and what the text index read to take in what it wrote.
fn read_outside_the_handler(called: &Called) -> u64 {
    called
        .read
        .saturating_sub(called.trace.handler_reads)
        .saturating_sub(called.trace.increment_reads)
        .saturating_sub(called.trace.left_unanswered_reads)
}

/// Establishing the caller of a call that succeeds reads the same on a design of ten contributors as on one of ten
/// thousand: the writer and the acting agent are each read by their id, and no contributor is scanned (interface
/// 9, section 8; the refusals are held above). A write names both, and a read names both too, which reads none.
#[test]
fn a_call_that_succeeds_reads_the_same_to_establish_its_caller_at_ten_contributors_and_at_ten_thousand()
 {
    let program = program();
    let mut both_named = tester();
    both_named.acting_agent = Named {
        id: Some("who:bot".into()),
        established: Established::CallerSaid,
    };
    let mut reads: Vec<Vec<u64>> = Vec::new();
    // `with_contributors` adds the tester and the bot to those it is asked for.
    for (contributors, extra) in [(10, 8), (10_000, 9_998)] {
        let design = with_contributors(&program, extra);
        let mut at_this_size = Vec::new();
        for (tool, a) in [
            (
                "add_requirement",
                json!({"id": "req:c", "name": "The gate latches",
                       "statement": "The gate latches when it swings shut."}),
            ),
            ("get_node", json!({"id": "req:a"})),
        ] {
            let before = design.design().commit_number();
            let called = call(&program, &design, tool, a, &both_named);
            assert!(
                !called.refused(),
                "{tool} at {contributors}: {}",
                called.words()
            );
            if tool == "add_requirement" {
                assert_ne!(
                    design.design().commit_number(),
                    before,
                    "the write committed"
                );
                assert_eq!(called.trace.credits_asked, 1);
            }
            at_this_size.push(read_outside_the_handler(&called));
        }
        reads.push(at_this_size);
    }
    assert_eq!(
        reads[0], reads[1],
        "the stored items each call read outside its handler, at 10 contributors and at 10,000"
    );
}

/// A design of the records above and `requirements` requirements more, each depending on the next.
fn with_requirements(program: &Program, requirements: usize) -> OpenDesign {
    let mut nodes = records();
    for i in 0..requirements {
        nodes.push(json!({"node_type": "Requirement", "node_id": format!("req:n{i:05}"),
            "properties": {"name": format!("Requirement {i}"), "statement": format!("Requirement {i} holds.")}}));
    }
    let edges: Vec<Value> = (1..requirements)
        .map(|i| {
            json!({"edge_type": "DEPENDS_ON", "from_id": format!("req:n{:05}", i - 1),
                   "to_id": format!("req:n{i:05}")})
        })
        .collect();
    design_with(program, nodes, edges)
}

/// A cancelled call stops reading and writes nothing (interface 9, section 8 and rule 7). The stop signal `host`
/// raises when a client cancels a call, or its connection closes, is the one in the call's facts; `callpath` puts
/// it around the call's view or batch. Raised before a read, the read ends at its first pull on a stream; raised
/// while a read runs, the read counter stops rising within a few stored items of the moment it was raised; raised
/// before a write commits, the batch is discarded and the design is as it was. The call's answer is never sent:
/// rmcp drops the answer to a cancelled call. That `host` raises it when rmcp cancels a call is held in
/// `over_stdio.rs`.
#[test]
fn a_cancelled_call_stops_reading_and_writes_nothing() {
    let program = program();
    let design = with_requirements(&program, 3_000);

    // Not stopped: what the read reads whole.
    let whole = call(&program, &design, "export_graph", json!({}), &tester());
    assert!(!whole.refused(), "{}", whole.words());
    let all = whole.trace.handler_reads;
    assert!(all > 6_000, "the export reads every record and link: {all}");

    // Raised before the read: it ends at its first pull, having read almost nothing.
    let stopped = tester();
    stopped.stop.raise();
    let called = call(&program, &design, "export_graph", json!({}), &stopped);
    assert!(called.refused(), "a stopped read gives no reply");
    assert!(
        called.trace.handler_reads * 100 < all,
        "raised before the read: {} of {all} stored items read",
        called.trace.handler_reads
    );

    // Raised while the read runs, once it has read a tenth of what it reads whole: it reads little more after.
    let facts = tester();
    let raise_at = read_so_far(&design) + all / 10;
    let done = std::sync::atomic::AtomicBool::new(false);
    let (called, read_when_raised) = std::thread::scope(|scope| {
        let watcher = scope.spawn(|| {
            loop {
                let read = read_so_far(&design);
                if read >= raise_at {
                    facts.stop.raise();
                    return Some(read);
                }
                if done.load(std::sync::atomic::Ordering::SeqCst) {
                    return None;
                }
                std::hint::spin_loop();
            }
        });
        let called = call(&program, &design, "export_graph", json!({}), &facts);
        done.store(true, std::sync::atomic::Ordering::SeqCst);
        (called, watcher.join().unwrap())
    });
    let read_when_raised = read_when_raised.expect("the signal was raised while the read ran");
    let read_after = read_so_far(&design) - read_when_raised;
    assert!(
        called.refused(),
        "a read stopped while it runs gives no reply"
    );
    assert!(
        read_after * 10 < all,
        "{read_after} stored items read after the signal was raised, of {all} read whole"
    );
    assert!(
        called.trace.handler_reads < all,
        "the stopped read read less than the whole: {} of {all}",
        called.trace.handler_reads
    );

    // Raised before a write commits: nothing is written, and the batch is discarded.
    let before = design.design().commit_number();
    let stopped = tester();
    stopped.stop.raise();
    let written = call(
        &program,
        &design,
        "add_requirement",
        json!({"id": "req:cancelled", "name": "Never written", "statement": "This write was cancelled."}),
        &stopped,
    );
    assert!(written.refused(), "a stopped write gives no reply");
    assert_eq!(
        design.design().commit_number(),
        before,
        "a stopped write writes nothing"
    );
    assert_eq!(
        (written.trace.commits, written.trace.discards),
        (0, 1),
        "its batch was discarded"
    );
    let read_back = call(
        &program,
        &design,
        "get_node",
        json!({"id": "req:cancelled"}),
        &tester(),
    );
    assert!(
        read_back.refused() || read_back.data()["node"].is_null(),
        "the record is not there"
    );
}

/// The file of `requirements` requirements in a line, each saying `said`, for an import into a design that holds
/// the same records.
fn a_file_of_requirements(requirements: usize, said: &str) -> (Vec<Value>, Vec<Value>) {
    let nodes: Vec<Value> = (0..requirements)
        .map(|i| {
            json!({"node_type": "Requirement", "node_id": format!("req:f{i:05}"),
                   "properties": {"name": format!("Requirement {i}"), "statement": format!("{said} {i} holds.")}})
        })
        .collect();
    let edges: Vec<Value> = (1..requirements)
        .map(|i| {
            json!({"edge_type": "DEPENDS_ON", "from_id": format!("req:f{:05}", i - 1),
                   "to_id": format!("req:f{i:05}")})
        })
        .collect();
    (nodes, edges)
}

/// Whether the record says this, read through `get_node`.
fn says(program: &Program, design: &OpenDesign, id: &str, words: &str) -> bool {
    let read = call(program, design, "get_node", json!({"id": id}), &tester());
    !read.refused() && read.data()["node"].to_string().contains(words)
}

/// A cancelled import writes nothing, and a cancelled check ends (interface 9, rule 7). `import_graph` opens its
/// own batch, in `exchange`; the call's stop signal is handed to it, and `exchange` puts it around that batch and
/// the view it writes over, and looks at it before each record and link of the file. The design holds the file's
/// 3,000 records, so a check of the file reads each of them; the file changes every one. Raised before the import,
/// or while it runs, the batch is let go: the commit number is unchanged, every record still says what it said, and
/// the call ends in the words of a stopped write. Raised while it runs, the walk reads little more after.
#[test]
fn a_cancelled_import_writes_nothing_and_a_cancelled_check_ends() {
    let program = program();
    let (mut nodes, edges) = a_file_of_requirements(3_000, "Held");
    nodes.extend(records());
    let design = design_with(&program, nodes, edges);
    let (nodes, edges) = a_file_of_requirements(3_000, "Changed");
    let file = json!({"graph_id": DESIGN_ID, "nodes": nodes, "edges": edges});
    let (first, last) = ("req:f00000", "req:f02999");
    let as_held = |design: &OpenDesign| {
        says(&program, design, first, "Held 0 holds.")
            && says(&program, design, last, "Held 2999 holds.")
    };

    // Not stopped, a check: it reads every record of the file the design holds, would write them, and writes
    // nothing.
    let before = design.design().commit_number();
    let checked = call(
        &program,
        &design,
        "import_graph",
        json!({"document": file, "check_only": true}),
        &tester(),
    );
    assert!(!checked.refused(), "{}", checked.words());
    assert_eq!(checked.data()["would_be_refused"], false);
    assert_eq!(design.design().commit_number(), before);
    let whole = checked.trace.handler_reads;
    assert!(
        whole > 3_000,
        "the check reads the design for every record of the file: {whole}"
    );

    // Raised before a check: it ends, as stopped, having read almost nothing.
    let stopped = tester();
    stopped.stop.raise();
    let called = call(
        &program,
        &design,
        "import_graph",
        json!({"document": file, "check_only": true}),
        &stopped,
    );
    assert!(called.refused(), "a stopped check gives no report");
    assert!(
        called.words().contains("was stopped before it wrote")
            && called.words().contains("Nothing was written"),
        "{}",
        called.words()
    );
    assert!(
        called.trace.handler_reads * 100 < whole,
        "raised before the check: {} of {whole} stored items read",
        called.trace.handler_reads
    );
    assert_eq!(design.design().commit_number(), before);

    // Raised before an import: nothing is written.
    let stopped = tester();
    stopped.stop.raise();
    let called = call(
        &program,
        &design,
        "import_graph",
        json!({"document": file}),
        &stopped,
    );
    assert!(called.refused(), "a stopped import gives no report");
    assert!(
        called.words().contains("Nothing was written"),
        "{}",
        called.words()
    );
    assert_eq!(
        design.design().commit_number(),
        before,
        "a stopped import writes nothing"
    );
    assert!(as_held(&design), "every record still says what it said");

    // Raised while an import runs, once it has read a tenth of what the check read whole: it reads little more
    // after, and writes nothing.
    let facts = tester();
    let raise_at = read_so_far(&design) + whole / 10;
    let done = std::sync::atomic::AtomicBool::new(false);
    let (called, read_when_raised) = std::thread::scope(|scope| {
        let watcher = scope.spawn(|| {
            loop {
                let read = read_so_far(&design);
                if read >= raise_at {
                    facts.stop.raise();
                    return Some(read);
                }
                if done.load(std::sync::atomic::Ordering::SeqCst) {
                    return None;
                }
                std::hint::spin_loop();
            }
        });
        let called = call(
            &program,
            &design,
            "import_graph",
            json!({"document": file}),
            &facts,
        );
        done.store(true, std::sync::atomic::Ordering::SeqCst);
        (called, watcher.join().unwrap())
    });
    let read_when_raised = read_when_raised.expect("the signal was raised while the import ran");
    let read_after = read_so_far(&design) - read_when_raised;
    assert!(
        called.refused(),
        "an import stopped while it runs gives no report"
    );
    assert!(
        read_after * 10 < whole,
        "{read_after} stored items read after the signal was raised, of {whole} read whole"
    );
    assert_eq!(
        design.design().commit_number(),
        before,
        "an import stopped while it runs writes nothing"
    );
    assert!(as_held(&design), "every record still says what it said");

    // Not stopped: the same file is written whole, so what the stopped calls left unwritten was the file.
    let imported = call(
        &program,
        &design,
        "import_graph",
        json!({"document": file}),
        &tester(),
    );
    assert!(!imported.refused(), "{}", imported.words());
    assert_ne!(design.design().commit_number(), before);
    assert!(
        says(&program, &design, first, "Changed 0 holds.")
            && says(&program, &design, last, "Changed 2999 holds.")
    );
}

/// A claim made on one connection is honoured on another that passes the same seat to the claim tools (interface 9,
/// section 8; build 7 of 8, step 6). Two connections write for the same person, each with its own memory of the
/// session: the seat one passes is the claim's on both, so the second connection's claim of the same record under
/// that seat is the same claim, made again, and it releases it. The seat a gateway names for the caller names no
/// claim's owner, as in reflow2: where neither connection passes a seat, each claims under its own.
#[test]
fn a_claim_made_on_one_connection_is_honoured_on_another_that_passes_the_same_seat() {
    let program = program();
    let design = design_of(&program, records());
    let (one, other) = (tester(), tester());
    let claim = |facts: &CallFacts, a: Value| {
        let called = call(&program, &design, "claim_region", a, facts);
        assert!(!called.refused(), "{}", called.words());
        called.data()
    };
    let release = |facts: &CallFacts| {
        let called = call(
            &program,
            &design,
            "release_claim",
            json!({"contributor_id": "who:tester", "seed_id": "req:a"}),
            facts,
        );
        assert!(!called.refused(), "{}", called.words());
        called.data()["released"].clone()
    };
    let made = claim(
        &one,
        json!({"contributor_id": "who:tester", "seed_id": "req:a", "seat": "agent-7", "note": "Rewiring."}),
    );
    assert_eq!(
        (&made["seat"], &made["note"]),
        (&json!("agent-7"), &json!("Rewiring."))
    );
    let again = claim(
        &other,
        json!({"contributor_id": "who:tester", "seed_id": "req:a", "seat": "agent-7", "depth": 1}),
    );
    assert_eq!(
        (&again["seat"], &again["depth"]),
        (&json!("agent-7"), &json!(1))
    );
    let node = call(
        &program,
        &design,
        "get_node",
        json!({"id": "who:tester", "include_edges": {"edge_types": ["CLAIMS"]}}),
        &other,
    );
    let edges = node.data()["edges"]["items"].clone();
    assert_eq!(
        edges.as_array().map(Vec::len),
        Some(1),
        "one claim: {edges}"
    );
    assert_eq!(edges[0]["properties"]["seat"], "agent-7");
    assert_eq!(
        release(&other),
        json!(true),
        "the other connection releases it"
    );
    assert_eq!(release(&one), json!(false), "and it is gone on the first");

    // The seat the gateway names for the caller, the same on both connections, is not the claim's when the call
    // passes none: each connection's own is.
    let (one, other) = (
        tester().with_seat(Some("gateway-seat-9")),
        tester().with_seat(Some("gateway-seat-9")),
    );
    let made = claim(
        &one,
        json!({"contributor_id": "who:tester", "seed_id": "req:a"}),
    );
    assert_ne!(made["seat"], "gateway-seat-9");
    assert_eq!(made["liveness"], "live");
    let again = claim(
        &other,
        json!({"contributor_id": "who:tester", "seed_id": "req:a"}),
    );
    assert_ne!(again["seat"], "gateway-seat-9");
    assert_ne!(again["seat"], made["seat"], "each connection's own seat");
    assert_eq!(release(&other), json!(true));
    assert_eq!(release(&one), json!(false));
}

/// With no seat passed or named, each connection's claims carry its own seat, the same on each of its calls and not
/// another connection's, as reflow2 makes one for each session: this machine, this process and a mint, read `live`.
/// A connection whose protocol version keeps no session has none, and its claim is refused in reflow2's words.
#[test]
fn with_no_seat_named_each_connection_claims_under_its_own() {
    let program = program();
    let design = design_of(&program, records());
    let (one, other) = (tester(), tester());
    let seat_of = |facts: &CallFacts, connection: &Connection| {
        let called = call_on(
            &program,
            &design,
            "claim_region",
            json!({"contributor_id": "who:tester", "seed_id": "req:a"}),
            facts,
            connection,
        );
        (
            called.refused(),
            called.words(),
            if called.refused() {
                Value::Null
            } else {
                called.data()
            },
        )
    };
    let (_, _, first) = seat_of(&one, &connection(false));
    let (_, _, second) = seat_of(&one, &connection(false));
    let (_, _, elsewhere) = seat_of(&other, &connection(false));
    let seat = first["seat"].as_str().unwrap().to_string();
    assert!(
        seat.starts_with(&format!("this-machine:{}:", std::process::id())),
        "{seat}"
    );
    assert_eq!(first["liveness"], "live");
    assert_eq!(
        second["seat"], first["seat"],
        "the same seat on each call of a connection"
    );
    assert_ne!(
        elsewhere["seat"], first["seat"],
        "another connection's is its own"
    );
    // A connection's seat passed on another reads `live` while its connection lasts, and `gone` once it has gone,
    // as reflow2 reads a seat it made for a session.
    let passed = |facts: &CallFacts| {
        let called = call(
            &program,
            &design,
            "claim_region",
            json!({"contributor_id": "who:tester", "seed_id": "req:b", "seat": &seat}),
            facts,
        );
        called.data()["liveness"].clone()
    };
    assert_eq!(passed(&other), "live");
    drop(one);
    assert_eq!(passed(&other), "gone");
    let mut sessionless = connection(false);
    sessionless.protocol_version = Some("2026-07-28".into());
    let (refused, words, _) = seat_of(&tester(), &sessionless);
    assert!(refused);
    assert!(
        words.contains("WHAT WORKS: call `mint_seat` once"),
        "{words}"
    );
}
