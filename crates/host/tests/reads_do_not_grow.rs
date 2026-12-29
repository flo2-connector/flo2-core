//! The check "reads do not grow with the size of the design", its build-3 part (split on the owner's word on
//! 2026-12-07; the kinds' rules and the checks are build 5's). A counter at the storage boundary counts what each
//! call reads: the values the store copied out and the keys a scan or a count passed over. The same calls are made on
//! a design of 1,000 records and one of 10,000, through `callpath`'s stages as the program runs them. It passes when
//! the work outside a tool's own job stays the same at both sizes: opening a design, the stages around a handler, a
//! fixed-size write and listing the tools; and a read of one record by each of build 3's read tools reads the same
//! number of stored items at both sizes. Build 4's writes are held the same way, one fixed-size call each.
//!
//! Opening is measured where the program opens a design, a store in a folder (with RocksDB only), from before the
//! store opens until the text index has caught up with it: whatever the index reads to be ready is the open's. The
//! index is kept beside the store (interface 7, on the owner's word of 2026-12-07); kept in memory, it was built
//! again from every record at each open, 2,002 stored items at 1,000 records and 20,002 at 10,000.
//! In memory a design is reopened for the other calls too, and that open's cost is printed, not held: memory keeps
//! no text index between opens, so it is always rebuilt there.
//!
//! What a first ask builds and then keeps (`views`' count of a type) is the cost of that one ask, not of every
//! call: each is asked once before the measured calls, and its cost is printed beside them, not held to a number.
//!
//! A call whose job is to read a whole type (choice K4: `release_includes_all`, and `add_epoch`'s refusal of a new
//! epoch with no sequence, which reads every epoch to suggest one) reads more on a larger design by its nature. Its
//! cost is printed beside the others, not held, so the time it takes on flo2.io's largest design can be set by
//! measurement. The refusal of an answer to a question nobody recorded, which names the questions that are, is one
//! of these (found by `whole_type_reads.rs` with build 5, step 11), and so are `get_skill` and `describe_schema`
//! asked about one tool, which read a design's lessons (choice L4 of detailed design 11; build 6, step 3).
//!
//! A report whose job is to read the whole design (the gap checks, the loop's debt, what to do next, the open
//! questions, the design's report, what stands between it and closure, the whole export, and what a change
//! reaches) reads more on a larger design by its nature too. Each is held to growing no faster than the
//! design: on the design ten times larger it reads at most eleven times as much (build 5, step 11). What each
//! check reads, ask by ask, is held check by check in `crates/tools/tests/reads_of_the_checks.rs`.

use std::cell::RefCell;
use std::collections::BTreeMap;

use callpath::session::{
    Allows, CallFacts, Connection, Counts, Established, Increments, Named, Stop, WayOfRunning,
};
use callpath::{Program, Stage, Trace};
use serde_json::{Map, Value, json};
use store::{OpenMode, Place, Store};

const DESIGN_ID: &str = "0123456789abcdef";

/// A design of `size` records: half requirements in a chain of DEPENDS_ON links, half capabilities each satisfying
/// one, plus the contributor who writes, one record about a pump (the only one a search for "pump" finds), a
/// decision that requirement is governed by, two components and a flow.
fn document(size: usize) -> Value {
    let pairs = (size - 6) / 2;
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
    for i in 0..pairs {
        nodes.push(json!({"node_type": "Requirement", "node_id": format!("req:{i:05}"),
            "properties": {"name": format!("Requirement {i}"), "statement": format!("Requirement {i} holds.")}}));
        nodes.push(json!({"node_type": "Capability", "node_id": format!("cap:{i:05}"),
            "properties": {"name": format!("Capability {i}"), "description": format!("Capability {i} does it.")}}));
        edges.push(json!({"edge_type": "SATISFIES", "from_id": format!("cap:{i:05}"), "to_id": format!("req:{i:05}")}));
        if i > 0 {
            edges.push(
                json!({"edge_type": "DEPENDS_ON", "from_id": format!("req:{i:05}"),
                              "to_id": format!("req:{:05}", i - 1)}),
            );
        }
    }
    json!({"graph_id": DESIGN_ID, "nodes": nodes, "edges": edges})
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

fn the_tester() -> CallFacts {
    let tester = Named {
        id: Some("who:tester".into()),
        established: Established::CallerSaid,
    };
    CallFacts {
        writes_for: tester.clone(),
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

fn args(v: Value) -> Option<Map<String, Value>> {
    match v {
        Value::Object(m) => Some(m),
        _ => None,
    }
}

/// The most stored items a call may read outside its handler: the stages around it, the commit, the text index
/// taking in what it wrote, and since 2026-12-16 stage 12, which reads the increment after every write (interface 7,
/// section 9: "a fixed, small number"). The largest measured on 2026-12-16 was 40, by `replace_text` on a design
/// with an open increment, over the 91 calls measured, the same at 1,000 and at 10,000 records; it is printed
/// beside this bound on each run. With stage 12 left out the largest was 26, by `close_increment`, and the bound
/// was 32: the stage reads the open increments from the index and the first unfinished item of the current one,
/// which is what it costs a write, and nothing that grows with the design.
/// Measured again on 2026-12-17 with the three accepts of the increment's seventh step, over 94 calls: the largest
/// is still 40, by `replace_text`, and the three read 34 (an accept that names its increment), 39 (an accept that
/// names none) and 31 (an idea made accepted) outside their handlers, the same at both sizes.
/// Measured again the same day with the four writes of the increment's eighth step, over 98 calls: the largest is
/// still 40, by `replace_text`. The four read 39 (a function marked built with a requirement behind it), 30 (its
/// last requirement taken from behind it), 37 (the same function marked built again, with none) and 31 (a function
/// made built with none) outside their handlers, the same at both sizes. Set beside the same test run on the tree
/// without the step, that is three stored items more for the first and one more for each of the others, and none
/// of the other 94 calls reads more.
/// Measured again the same day with the ids that touch an open increment kept by `views` and changed in place at
/// each commit, over 102 calls: the largest is still 40, by `replace_text`. Three of the calls are made with the
/// ids of an increment kept: a write that names nothing of a plan reads 35 outside its handler, one item scheduled
/// for that increment reads 29, its commit's asks for the ids that are new among them, and the walk reads none.
/// The same at both sizes. A write that schedules many items at once for such an increment asks at its commit
/// what a build asks for each, which follows the write's own size and not the design's; it is timed in
/// `tool_timing.rs`.
/// Measured again the same day with the walk made once more after the item was scheduled, over 103 calls: the
/// largest is still 40, by `replace_text`, and that walk reads none outside its handler, at both sizes.
/// Measured again the same day with stage 12's reading of what a write left unanswered, which is counted apart and
/// held to its own allowance, [`THE_READING`], over 121 calls: the call nearest its bound is
/// `set_capability_status`, 39 for one record. From that day the bound is for a call's first record, and
/// [`EACH_FURTHER_RECORD`] is added for each further one; no call is held apart.
/// Measured again on 2026-12-18 with stage 12's reading of a function no module delivers, which is held within this
/// bound, over 128 calls: the call nearest its bound is still `set_capability_status`, 39 for one record. A function
/// made with no module reads 35 outside its handler, one made with its module 35, and its one module taken from it
/// 35; `create_nodes` making 1, 2, 5 and 10 functions with none reads 35, 40, 55 and 80, 5 for each further record,
/// and the mix below now reads 31, 38, 50 and 70: two stored items more wherever a write makes a function with no
/// module, for whether the design holds a module. The same at both sizes.
const OUTSIDE_THE_HANDLER: u64 = 48;

/// The stored items a call may read outside its handler for each record past the first that its commit makes,
/// changes or deletes, counted from its list of changes (`Trace::records_written`), not from its arguments. A
/// call may read outside its handler, less stage 12's reading, at most 48 stored items for the first record its
/// commit makes, changes or deletes and 8 more for each further one, the records counted from its list of
/// changes. Reads still never grow with the design, only with how many records the caller asked to write;
/// lowering the cost of each further record belongs to the planned limit fix on large writes. Measured on
/// 2026-12-17, the same at 1,000 and at 10,000 records (`crates/host/tests/reads_do_not_grow.rs`):
/// `create_nodes` making 1, 2, 5 and 10 requirements reads 31, 36, 51 and 76 outside its handler, 5 for each
/// further record; making a mix of a requirement, a function and files, 31, 36, 48 and 68, 4 to 5 for each; and
/// `set_artifact_checksums` accepting 1, 2, 5 and 10 files, whose list of changes names two records for each
/// file, reads 43, 58, 103 and 178 for 2, 4, 10 and 20 records, 7.5 for each. So 8, the smallest whole number
/// that holds a write of any size at 7.5 for each further record: 7 holds every call measured, but not an
/// accept of 14 files or more.
const EACH_FURTHER_RECORD: u64 = 8;

/// What a call that wrote `records` records may read outside its handler.
fn allowed(records: u64) -> u64 {
    OUTSIDE_THE_HANDLER + EACH_FURTHER_RECORD * records.saturating_sub(1)
}

/// The stored items stage 12 may read for what a write left unanswered: the owner's allowance of 2026-12-17,
/// `tools::left_unanswered::ALLOWANCE`, which this test cannot name, since `host` uses `callpath` alone. It is held
/// apart from [`OUTSIDE_THE_HANDLER`]: what a call reads outside its handler is counted here less that reading, and
/// the reading is held to this number (interface 10, section 11, "Every write: the reply field `left_unanswered`").
/// What the reading takes of the allowance is counted, which is what `callpath` counts for it: what it counted for
/// each ask, and two kept back for a view's first looks. Measured on 2026-12-17, the same at 1,000 and at 10,000
/// records: the most is 12, by `create_nodes` making five requirements, then 11 by `replace_text` on a requirement
/// with one function and three files behind it; each other write that changed a source's words or standing takes
/// 3 to 5 (a record, its times, the two first looks, and an ask that found nothing), and the rest none.
const THE_READING: u64 = 96;

thread_local! {
    /// Each call measured, in order, with what it read outside its handler, less what stage 12 read for what the
    /// write left unanswered.
    static OUTSIDE: RefCell<Vec<(String, u64, u64)>> = const { RefCell::new(Vec::new()) };
    /// Each call measured, in order, with what stage 12 read for what the write left unanswered.
    static LEFT_UNANSWERED: RefCell<Vec<(String, u64)>> = const { RefCell::new(Vec::new()) };
}

/// What the store has read so far: values copied out and keys passed over.
fn read_so_far(design: &callpath::OpenDesign) -> u64 {
    let stats = design.design().store_stats();
    stats.values_copied_out + stats.keys_passed_over
}

struct Measured {
    /// Calls held to the same count at both sizes, by name.
    held: BTreeMap<&'static str, u64>,
    /// First asks that build what later calls keep, printed only.
    first: BTreeMap<&'static str, u64>,
    /// Calls whose job reads a whole type (choice K4), printed only.
    whole_type: BTreeMap<&'static str, u64>,
    /// Reports whose job reads the whole design, held to growing no faster than the design.
    whole_design: BTreeMap<&'static str, u64>,
    /// The reports of [`ASKED_AGAIN`] asked a second time on the same commit, held to a share of the first ask.
    again: BTreeMap<&'static str, u64>,
    /// What each call made once the ids that touch an open increment were kept read outside its handler, by the
    /// same names as in `held`.
    ids_kept: BTreeMap<&'static str, u64>,
    /// The writes made to measure what each further record costs outside the handler: each with the records its
    /// list of changes names and what it read outside its handler, less stage 12's reading.
    per_record: Vec<(String, u64, u64)>,
}

/// The reports that run every gap check, every defect check or both, and so read far less when asked again of a
/// commit whose findings are kept; and the share of its first ask each is held to when asked again. Measured on
/// 2026-12-15 at 1,000 and 10,000 records: `detect_gaps` reads nothing, `loop_status` and `open_questions` a
/// twentieth, and `graph_report` a third, since it also reads the design's shape, which is not kept. Since 2026-12-23
/// what is not kept is read from what the view holds.
const ASKED_AGAIN: [(&str, u64); 4] = [
    ("detect_gaps", 10),
    ("loop_status", 10),
    ("open_questions", 10),
    ("graph_report", 2),
];

/// Run one call, wait for the text index to take in what it wrote, and say what the store read meanwhile. A call
/// made to be refused must be refused; any other must answer.
fn call(
    program: &Program,
    design: &callpath::OpenDesign,
    name: &str,
    a: Value,
    facts: &CallFacts,
) -> u64 {
    run(program, design, name, a, facts, false)
}

fn refused(program: &Program, design: &callpath::OpenDesign, name: &str, a: Value) -> u64 {
    run(program, design, name, a, &CallFacts::nobody_named(), true)
}

fn run(
    program: &Program,
    design: &callpath::OpenDesign,
    name: &str,
    a: Value,
    facts: &CallFacts,
    to_be_refused: bool,
) -> u64 {
    let before = read_so_far(design);
    let mut trace = Trace::default();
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
    let read = read_so_far(design) - before;
    // Interface 7, rule 11, and interface 13: on every call measured, no stage walks the arguments twice, and the
    // credit is asked once for each batch committed.
    assert!(
        trace.argument_passes.iter().all(|&n| n <= 1),
        "{name}: {:?}",
        trace.argument_passes
    );
    assert_eq!(trace.credits_asked, trace.commits, "{name}");
    OUTSIDE.with(|outside| {
        outside.borrow_mut().push((
            name.to_string(),
            read - trace.handler_reads - trace.left_unanswered_reads,
            trace.records_written,
        ));
    });
    LEFT_UNANSWERED.with(|reading| {
        reading
            .borrow_mut()
            .push((name.to_string(), trace.left_unanswered_reads));
    });
    let was_refused = match &result {
        Err(_) => true,
        Ok(r) => r.is_error == Some(true),
    };
    // Only whether it was refused is said: the reply is never printed.
    assert_eq!(
        was_refused, to_be_refused,
        "{name}: refused {was_refused}, expected {to_be_refused}"
    );
    read
}

/// The design taken apart and opened again in memory, with the index caught up, so that it holds nothing worked out or
/// read before; and what its store had read until then.
fn opened_again(design: callpath::OpenDesign) -> (callpath::OpenDesign, store::StoreStats) {
    let store = design.take_apart().expect("taken apart");
    let before = store.stats();
    let design = callpath::put_together(&Place::Memory, store, None).expect("opened again");
    design
        .search()
        .wait_confirmed()
        .expect("the index confirmed");
    (design, before)
}

fn measure(size: usize) -> Measured {
    let program = Program::new(callpath::VERSION).expect("the call path");
    let store =
        Store::open(&Place::Memory, &callpath::key_spaces(), OpenMode::MakeNew).expect("a store");
    let design = callpath::put_together(
        &Place::Memory,
        store,
        Some((DESIGN_ID.into(), "size check".into())),
    )
    .expect("a design");
    let nobody = CallFacts::nobody_named();
    let imported = program
        .run_call(
            &design,
            "import_graph",
            args(json!({"document": document(size)})),
            &connection(),
            &nobody,
            &Counts::default(),
        )
        .expect("the import ran");
    assert_ne!(
        imported.is_error,
        Some(true),
        "the import was refused: {:?}",
        imported.content
    );
    design
        .search()
        .wait_confirmed()
        .expect("the index confirmed");

    let mut held = BTreeMap::new();
    let mut first = BTreeMap::new();

    // Opening again in memory, with the index caught up: printed only (see the module's note).
    let (mut design, before) = opened_again(design);
    let after = design.design().store_stats();
    first.insert(
        "opening in memory (index rebuilt)",
        (after.values_copied_out + after.keys_passed_over)
            - (before.values_copied_out + before.keys_passed_over),
    );
    #[cfg(feature = "rocksdb")]
    held.insert("opening the design", opening_on_disk(size));

    // Listing the tools and the stages around a handler that refuse before it runs.
    let before = read_so_far(&design);
    let _ = program.list_tools();
    held.insert("listing the tools", read_so_far(&design) - before);
    held.insert(
        "an unknown tool",
        refused(&program, &design, "no_such_tool", json!({})),
    );
    held.insert(
        "an argument refused",
        refused(&program, &design, "get_node", json!({"no_such": 1})),
    );

    // What a first ask builds and later calls keep.
    first.insert(
        "first search (builds the index)",
        call(
            &program,
            &design,
            "search_design",
            json!({"query": "pump"}),
            &nobody,
        ),
    );
    first.insert(
        "first scan of a type (views counts it)",
        call(
            &program,
            &design,
            "scan_nodes",
            json!({"node_type": "Requirement", "limit": 1}),
            &nobody,
        ),
    );

    // A read of one record by each of build 3's read tools.
    held.insert(
        "get_node",
        call(
            &program,
            &design,
            "get_node",
            json!({"id": "req:00010"}),
            &nobody,
        ),
    );
    held.insert(
        "get_node with its links",
        call(
            &program,
            &design,
            "get_node",
            json!({"id": "req:00010", "include_edges": true}),
            &nobody,
        ),
    );
    held.insert(
        "get_node held to a size",
        call(
            &program,
            &design,
            "get_node",
            json!({"id": "req:00010", "budget_chars": 400}),
            &nobody,
        ),
    );
    held.insert(
        "get_node of no such record",
        call(
            &program,
            &design,
            "get_node",
            json!({"id": "req:no-such-record"}),
            &nobody,
        ),
    );
    held.insert(
        "scan_nodes, one record",
        call(
            &program,
            &design,
            "scan_nodes",
            json!({"node_type": "Requirement", "limit": 1}),
            &nobody,
        ),
    );
    held.insert(
        "search_design, one hit",
        call(
            &program,
            &design,
            "search_design",
            json!({"query": "pump"}),
            &nobody,
        ),
    );
    held.insert(
        "describe_schema",
        call(&program, &design, "describe_schema", json!({}), &nobody),
    );
    // The opening instructions are held in the program and read nothing of the design (build 6, step 3).
    held.insert(
        "get_instructions",
        call(&program, &design, "get_instructions", json!({}), &nobody),
    );

    // A fixed-size write, by a named writer, with its near-match check.
    held.insert("add_requirement", call(&program, &design, "add_requirement",
        json!({"id": "req:a-valve-closes", "name": "A valve closes",
               "statement": "The relief valve closes within half a second of the pressure falling."}),
        &the_tester()));
    held.insert(
        "get_node after the write",
        call(
            &program,
            &design,
            "get_node",
            json!({"id": "req:a-valve-closes"}),
            &nobody,
        ),
    );

    // Build 4's other fixed-size writes: a capability and a constraint with their near-match checks and their
    // links, and the status moves, one of them signed and reading the prose of what its decision governs.
    held.insert("add_capability", call(&program, &design, "add_capability",
        json!({"id": "cap:a-valve-closes", "name": "The valve closes",
               "description": "The relief valve closes within half a second of the line pressure falling.",
               "satisfies": "req:a-valve-closes", "allocated_to": "comp:frame"}),
        &the_tester()));
    held.insert(
        "set_capability_status",
        call(
            &program,
            &design,
            "set_capability_status",
            json!({"capability_id": "cap:00001", "status": "realized"}),
            &the_tester(),
        ),
    );
    held.insert("add_constraint", call(&program, &design, "add_constraint",
        json!({"id": "con:the-valve-is-quick", "name": "The valve is quick",
               "statement": "The relief valve closes in under half a second at every line pressure it meets.",
               "limit": 0.5, "unit": "s", "constrains": [{"target_id": "comp:frame", "contribution": 0.1}]}),
        &the_tester()));
    held.insert(
        "set_decision_status",
        call(
            &program,
            &design,
            "set_decision_status",
            json!({"decision_id": "dec:power", "status": "accepted", "approver": "who:tester"}),
            &the_tester(),
        ),
    );
    held.insert(
        "set_quality_target",
        call(
            &program,
            &design,
            "set_quality_target",
            json!({"decision_id": "dec:power", "quality_target": "reliability"}),
            &the_tester(),
        ),
    );
    // Build 4's delivery records: epochs and releases, files and their checksums, and changes.
    let tester = the_tester();
    let mut write = |name: &'static str, a: Value| {
        held.insert(name, call(&program, &design, name, a, &tester));
    };
    write(
        "add_epoch",
        json!({"id": "epoch:one", "name": "Build one", "epoch_type": "milestone", "sequence": 10}),
    );
    write(
        "plan_epoch",
        json!({"id": "epoch:two", "name": "Build two", "epoch_type": "milestone", "sequence": 20}),
    );
    write(
        "add_release",
        json!({"id": "rel:one", "name": "One", "version": "1.0.0"}),
    );
    write(
        "add_artifact",
        json!({"id": "art:valve", "name": "valve.rs", "location": "src/valve.rs", "checksum": "aa"}),
    );
    write(
        "link_artifact",
        json!({"artifact_id": "art:pump", "name": "pump.rs", "target_id": "cap:00001",
        "checksum": "bb"}),
    );
    write(
        "realizes",
        json!({"artifact_id": "art:valve", "target_type": "Component", "target_id": "comp:frame"}),
    );
    write(
        "set_artifact_checksums",
        json!({"accepts": [{"artifact_id": "art:valve", "checksum": "cc",
        "disposition": "design_holds", "change_type": "refactor"}]}),
    );
    write(
        "snapshot_before_change",
        json!({"epoch_id": "epoch:one", "change_event_id": "chg:valve",
        "name": "The valve requirement is tightened", "target_id": "req:00010", "change_type": "requirement_creep",
        "action": "modified"}),
    );
    write(
        "add_change_event",
        json!({"id": "chg:pump", "name": "The pump file moved", "change_type": "refactor",
        "detected_at": "2026-12-09", "affected": [{"node_id": "req:00010"}],
        "checksums": [{"artifact_id": "art:pump", "checksum": "dd"}]}),
    );
    // Build 4's decisions and typed links: a new decision with its near-match check, a link to an accepted decision
    // that reads the prose it settles, a signature, and a relation judged.
    write(
        "add_decision",
        json!({"id": "dec:logs", "name": "Logs are kept a year",
        "decision": "Every log line is kept for twelve months.", "rationale": "Audits look back a year.",
        "no_relation_note": "Searched logs and keeping; nothing near."}),
    );
    write(
        "governed_by",
        json!({"from_id": "req:00010", "to_id": "dec:power"}),
    );
    write(
        "authored_by",
        json!({"from_id": "req:00010", "contributor_id": "who:tester", "role": "reviewer"}),
    );
    write(
        "review_relations",
        json!({"node_id": "req:00010", "links": [{"relation": "BLOCKS", "other_id": "req:00020",
        "evidence": "Ten waits on twenty."}]}),
    );
    // Many typed links in one call, each through its own tool's body: a decision, a decomposition walked up for a
    // circle, an allocation and a satisfaction; a spend on a budget, a component moved on the spine (reading the
    // design's ladder), a step of a flow with its part, and an item scheduled for an epoch. Then the item's claim
    // moved from `expected` to `required`, which reads whether the epoch's plan is on the record: it is not, so the
    // item fails and nothing is written.
    write(
        "draw_edges",
        json!({"edges": [
            {"tool": "governed_by", "arguments": {"from_id": "req:00020", "to_id": "dec:power"}},
            {"tool": "decomposes", "arguments": {"from_id": "req:00020", "to_id": "req:00010"}},
            {"tool": "allocate", "arguments": {"from_id": "cap:00001", "to_id": "comp:frame"}},
            {"tool": "satisfies", "arguments": {"from_id": "cap:00002", "to_id": "req:00010"}},
            {"tool": "constrains", "arguments": {"constraint_id": "con:the-valve-is-quick", "target_id": "comp:valve",
                                                 "contribution": 0.4, "unit": "s"}},
            {"tool": "move_component", "arguments": {"child_id": "comp:valve", "new_parent_id": "comp:frame"}},
            {"tool": "part_of_flow", "arguments": {"capability_id": "cap:00001", "flow_id": "flow:make",
                                                   "step_order": 1, "puts_together": ["comp:valve"]}},
            {"tool": "schedule_for", "arguments": {"item_id": "req:00020", "target_id": "epoch:two"}}
        ]}),
    );
    // Build 4's checks and findings: a check of a capability, its run recorded, and a finding about a component with
    // its cause and the step its lesson is for.
    write(
        "add_verification",
        json!({"id": "ver:valve", "name": "The valve closes in time", "method": "test",
        "verifies": [{"target_id": "cap:00001"}]}),
    );
    write(
        "set_verification_status",
        json!({"verification_id": "ver:valve", "status": "failing", "last_run_at": "2026-12-10",
        "findings": "Closed in 0.7 s."}),
    );
    write(
        "record_finding",
        json!({"id": "fact:valve-slow", "subject_id": "comp:valve", "statement": "The valve closed in 0.7 s.",
        "caused_by": "ver:valve", "cause_evidence": "The check's run measured it.", "steps": ["root-cause"]}),
    );
    // Build 5's comparisons with what the outside reports: a registered file seen changed, and a run that disagrees
    // with the check's recorded status, each recorded; then a sweep of paths. None reads more on a larger design:
    // a file and a check are read by their ids, and the drift events and the registered files are the only types
    // read whole.
    write(
        "reconcile_artifacts",
        json!({"observed": [{"artifact_id": "art:valve", "present": true, "checksum": "ee",
        "realizes": ["comp:frame"]}], "record_events": true, "detected_at": "2026-12-15T09:00:00Z"}),
    );
    write(
        "reconcile_verification",
        json!({"observed": [{"verification_id": "ver:valve", "outcome": "passed"}], "record_events": true,
        "detected_at": "2026-12-15T09:00:00Z"}),
    );
    write(
        "coverage_report",
        json!({"observed": [{"path": "src/valve.rs", "mass": 120}, {"path": "docs/readme.md", "mass": 40},
        {"path": "target/debug/valve", "mass": 9000}], "exclusions": ["target"], "swept_at": "2026-12-15"}),
    );
    // Build 5's two reports on what was recorded: the choices bad news stands behind, and the repairs. Each reads
    // whole the types it reports on (the checks, the drift events and the findings; the changes), and from each
    // piece of bad news a walk of two links, so neither reads more because the design holds more of anything else.
    write("choices_in_doubt", json!({}));
    write("repair_report", json!({}));
    // Build 5 step 16's three: a part with its near-match check, an interface with both its sides named, and what
    // its consumer must agree with. Each reads the records it names, whatever else the design holds. The part's
    // words are unlike any record's here: the near-match check reads each near record it names, six at most, and
    // which ones reach half the new record's score moves with how rare their words are in the design (measured
    // 2026-12-15 with words close to the valve's: one near record named at 1,000 records, two at 10,000, one read
    // more).
    write(
        "add_component",
        json!({"id": "comp:gauge", "name": "Tank dial",
               "description": "Shows how full the header tank is on a dial mounted beside the door of the shed.",
               "level": "component", "kind": "module"}),
    );
    write(
        "add_interface",
        json!({"id": "ifc:line-pressure", "name": "Line pressure reading", "description": "The pressure of the line, twice a second.",
               "provided_by": ["comp:gauge"], "consumed_by": ["comp:valve"]}),
    );
    write(
        "set_interface_spec",
        json!({"interface_id": "ifc:line-pressure", "medium": "electrical", "paradigm": "streaming",
               "payload_format": "binary", "auth": "none", "transport_security": "physical", "units": ["pressure=kPa"]}),
    );
    // Build 4's questions: one put to the tester in a batch, about the valve and what it serves (its number in the
    // batch read by the batch's name), then answered by them and drawn from the decision it became.
    write(
        "ask_question",
        json!({"id": "question:valve-time", "question": "Is 0.5 s quick enough for the valve?",
        "asked_of": "who:tester", "about": ["comp:valve", "cap:00001"], "batch": "round-1"}),
    );
    write(
        "answer_question",
        json!({"question_id": "question:valve-time", "answer": "Yes, as the power decision says.",
        "answered_by": "who:tester", "record": "dec:power", "note": "The decision holds the limit."}),
    );
    // Build 4's project start: the design started, what closure means for it declared, and a second start, which
    // finds the Project there and writes nothing.
    write(
        "genesis",
        json!({"project_id": "proj:valves", "name": "The valve rig", "domain": "hardware"}),
    );
    write(
        "set_closure_criterion",
        json!({"project_id": "proj:valves", "legs": ["traceability", "budgets"], "threshold": 90}),
    );
    // Build 4's records of any type: a standard recorded, then several records at once, one of them a decision
    // settled and signed. Its revise is below.
    write(
        "create_node",
        json!({"node_type": "EnvironmentRule", "id": "env:ifc", "props": {"name": "Models are IFC",
        "rule_type": "standard", "statement": "Every building model is an IFC 4 file."}}),
    );
    write(
        "create_nodes",
        json!({"nodes": [{"node_type": "Actor", "id": "act:visitor", "props": {"name": "Visitor"}},
        {"node_type": "Decision", "id": "dec:brass", "props": {"name": "Valves are brass",
        "decision": "Valves are brass.", "status": "accepted"}, "approver": "who:tester"}]}),
    );
    // Build 4's links of any type and its deletes: two links in one call, one of them deleted again; a record deleted
    // by its type, and below one by its id's prefix.
    write(
        "create_edges",
        json!({"edges": [{"edge_type": "DEPENDS_ON", "from_id": "act:visitor", "to_id": "dec:brass"},
        {"edge_type": "SATISFIES", "from_id": "cap:00001", "to_id": "req:00020"}]}),
    );
    write(
        "delete_edge",
        json!({"edge_type": "DEPENDS_ON", "from_id": "act:visitor", "to_id": "dec:brass"}),
    );
    write(
        "delete_node",
        json!({"node_type": "Actor", "id": "act:visitor"}),
    );
    held.insert(
        "delete_node, by its prefix",
        call(
            &program,
            &design,
            "delete_node",
            json!({"id": "dec:brass"}),
            &tester,
        ),
    );
    // Build 4's text edited in place and the design's identity: one sentence of the standard replaced, a dated line
    // added to it, the design renamed, and its identity read.
    held.insert(
        "replace_text",
        call(
            &program,
            &design,
            "replace_text",
            json!({"node_id": "env:ifc", "field": "statement", "old": "an IFC 4 file", "new": "an IFC 4 file or later"}),
            &tester,
        ),
    );
    held.insert(
        "replace_text, an addition",
        call(
            &program,
            &design,
            "replace_text",
            json!({"node_id": "env:ifc", "field": "statement", "new": "2026-12-11: checked."}),
            &tester,
        ),
    );
    held.insert(
        "design_identity",
        call(
            &program,
            &design,
            "design_identity",
            json!({"label": "The valve rig"}),
            &tester,
        ),
    );
    held.insert(
        "design_identity, read",
        call(&program, &design, "design_identity", json!({}), &tester),
    );
    // Build 4's intent handed between designs: a piece received from another design, and a requirement and a
    // decision of this one sent there.
    held.insert(
        "receive_from_design",
        call(
            &program,
            &design,
            "receive_from_design",
            json!({"id": "req:a-valve-part", "name": "The valve's part", "statement": "The valve opens in 2 s.",
            "from_design": "a1b2c3d4e5f60718", "from_node_id": "req:the-plant", "kind": "piece"}),
            &tester,
        ),
    );
    held.insert(
        "send_to_design",
        call(
            &program,
            &design,
            "send_to_design",
            json!({"node_id": "req:the-pump", "to_design": "a1b2c3d4e5f60718", "to_node_id": "req:the-pump-part",
            "kind": "piece"}),
            &tester,
        ),
    );
    held.insert(
        "send_to_design, a decision",
        call(
            &program,
            &design,
            "send_to_design",
            json!({"node_id": "dec:power", "to_design": "a1b2c3d4e5f60718", "to_node_id": "req:the-power-rule",
            "kind": "derived"}),
            &tester,
        ),
    );
    held.insert(
        "genesis, already started",
        call(
            &program,
            &design,
            "genesis",
            json!({"project_id": "proj:other", "name": "Another rig"}),
            &tester,
        ),
    );
    held.insert(
        "create_node, a revise",
        call(
            &program,
            &design,
            "create_node",
            json!({"node_type": "EnvironmentRule", "id": "env:ifc",
            "props": {"statement": "Every building model is an IFC 4.3 file.", "authority": "buildingSMART"}}),
            &tester,
        ),
    );
    held.insert(
        "draw_edges moving a plan",
        call(
            &program,
            &design,
            "draw_edges",
            json!({"edges": [{"tool": "schedule_for", "arguments": {"item_id": "req:00020",
            "target_id": "epoch:two", "modality": "required"}}]}),
            &tester,
        ),
    );
    // Build 5, step 11: the two requirement setters, the last writes of `kinds` this test had not made.
    held.insert(
        "set_requirement_lineage",
        call(
            &program,
            &design,
            "set_requirement_lineage",
            json!({"requirement_id": "req:00030", "lineage": "derived"}),
            &tester,
        ),
    );
    held.insert(
        "set_requirement_status",
        call(
            &program,
            &design,
            "set_requirement_status",
            json!({"requirement_id": "req:00030", "status": "deferred"}),
            &tester,
        ),
    );
    // A claim reads its contributor and its seed, and a release the one link (build 7, step 6).
    held.insert(
        "claim_region",
        call(
            &program,
            &design,
            "claim_region",
            json!({"contributor_id": "who:tester", "seed_id": "req:00030", "seat": "agent-7"}),
            &tester,
        ),
    );
    held.insert(
        "release_claim",
        call(
            &program,
            &design,
            "release_claim",
            json!({"contributor_id": "who:tester", "seed_id": "req:00030"}),
            &tester,
        ),
    );
    // What arrived at one moment is about that moment's plan, not the whole design.
    held.insert(
        "arrival_delta",
        call(
            &program,
            &design,
            "arrival_delta",
            json!({"target_id": "epoch:two"}),
            &tester,
        ),
    );
    // The first step after build 5: the planned epoch is closed as deferred on the tester's word, its one
    // unfinished item dropped from it, the plan's snapshot filed in the epoch that arrived. It reads the epoch, what
    // is scheduled for it with each item's delivery, the epoch's snapshots and the records it names, whatever else
    // the design holds.
    held.insert(
        "close_increment",
        call(
            &program,
            &design,
            "close_increment",
            json!({"epoch_id": "epoch:two", "how": "deferred", "reason": "The valve comes first.",
            "approver": "who:tester", "recorded_in": "epoch:one",
            "leftovers": [{"item_id": "req:00020", "fate": "dropped", "reason": "Not this year."}]}),
            &tester,
        ),
    );
    // The second step after build 5: an increment planned with its steps, three of them in the middle of the long
    // chain of requirements. It reads each step's record, what is scheduled for the increment, and the DEPENDS_ON
    // links out of each step; the chain on either side of the steps is not walked. One need was drawn before the
    // call (the chain's own) and two are new.
    held.insert(
        "plan_epoch with steps",
        call(
            &program,
            &design,
            "plan_epoch",
            json!({"id": "epoch:steps", "name": "Build with steps", "epoch_type": "milestone",
            "sequence": 30, "steps": [
                {"item_id": "req:00010"},
                {"item_id": "req:00011", "needs": ["req:00010"]},
                {"item_id": "req:00012", "needs": ["req:00010"], "modality": "required"},
                {"item_id": "cap:00030", "needs": ["req:00012"]}
            ]}),
            &tester,
        ),
    );
    // The seventh step of the increment "increments have teeth": accepting names the increment. An increment is
    // open here (`epoch:steps`), so stage 12 reads what each accept left scheduled for nothing. Three accepts: one
    // that names the increment, which is scheduled inside the handler and asked nothing after; one that names none,
    // of a requirement a capability satisfies, which is the dearest reading after a write (the requirement, its
    // links, what carries it and its delivery); and an idea accepted as it is made, naming none. Each reads the
    // same at both sizes, and what each reads outside its handler is under the bound below.
    held.insert(
        "set_requirement_status, accepted into an increment",
        call(
            &program,
            &design,
            "set_requirement_status",
            json!({"requirement_id": "req:00040", "status": "accepted", "approver": "who:tester",
            "scheduled_for": "epoch:steps"}),
            &tester,
        ),
    );
    held.insert(
        "set_requirement_status, accepted and scheduled for nothing",
        call(
            &program,
            &design,
            "set_requirement_status",
            json!({"requirement_id": "req:00041", "status": "accepted", "approver": "who:tester"}),
            &tester,
        ),
    );
    held.insert(
        "add_decision, an idea accepted and scheduled for nothing",
        call(
            &program,
            &design,
            "add_decision",
            json!({"id": "dec:a-second-pump", "name": "A second pump stands by",
            "decision": "A second pump could stand by for the first.", "kind": "exploratory",
            "status": "accepted", "approver": "who:tester",
            "no_relation_note": "Searched pumps and standing by; nothing near."}),
            &tester,
        ),
    );
    let mut whole_type = BTreeMap::new();
    // A design's lessons are every recorded fact and design rule whose `steps` name the skill or tool (choice L4 of
    // detailed design 11): two whole types, and for `get_skill` a third, every contributor, for the reader's lens,
    // as reflow2 0.105.0 reads them (build 6, step 3).
    whole_type.insert(
        "get_skill",
        call(
            &program,
            &design,
            "get_skill",
            json!({"name": "root-cause"}),
            &nobody,
        ),
    );
    whole_type.insert(
        "describe_schema about one tool",
        call(
            &program,
            &design,
            "describe_schema",
            json!({"tool": "get_node"}),
            &nobody,
        ),
    );
    whole_type.insert(
        "answer_question, nobody recorded it",
        run(
            &program,
            &design,
            "answer_question",
            json!({"question_id": "question:nobody-asked", "answer": "Yes."}),
            &the_tester(),
            true,
        ),
    );
    whole_type.insert(
        "release_includes_all",
        call(
            &program,
            &design,
            "release_includes_all",
            json!({"release_id": "rel:one"}),
            &the_tester(),
        ),
    );
    whole_type.insert(
        "add_epoch with no sequence",
        run(
            &program,
            &design,
            "add_epoch",
            json!({"id": "epoch:three", "name": "Build three", "epoch_type": "milestone"}),
            &the_tester(),
            true,
        ),
    );

    // The pins (build 8, step 2). A declaration reads the pins there are and the project; the pass over them reads
    // every requirement, for the ones another design sent here.
    held.insert(
        "external_dependency",
        call(
            &program,
            &design,
            "external_dependency",
            json!({"id": "dep:valve", "name": "valve", "source": "https://designs.example", "version": "v1",
                   "graph_id": "bbbbbbbbbbbbbbbb", "design_address": "https://designs.example/b",
                   "relation": ["part_of"]}),
            &the_tester(),
        ),
    );
    whole_type.insert(
        "upstream_status",
        call(&program, &design, "upstream_status", json!({}), &nobody),
    );

    // The eighth step of the increment "increments have teeth": a function built with no requirement is named. An
    // increment is open here (`epoch:steps`), so stage 12 reads each function these writes changed something of.
    // Four writes: a function marked built with a requirement behind it, which is read no further than its one
    // link; the last requirement taken from behind it; the same function marked built again, with none, which is
    // the reading that asks the most (the record, its links, the markers that name it and its acknowledgement), and
    // an ask that finds nothing reads no stored item; and a function made built with no requirement named. Each
    // reads the same at both sizes, and what each reads outside its handler is under the bound above.
    held.insert(
        "set_capability_status, built with a requirement behind it",
        call(
            &program,
            &design,
            "set_capability_status",
            json!({"capability_id": "cap:00032", "status": "realized"}),
            &tester,
        ),
    );
    held.insert(
        "delete_edge, the last requirement from behind a built function",
        call(
            &program,
            &design,
            "delete_edge",
            json!({"edge_type": "SATISFIES", "from_id": "cap:00032", "to_id": "req:00032"}),
            &tester,
        ),
    );
    held.insert(
        "set_capability_status, built with no requirement behind it",
        call(
            &program,
            &design,
            "set_capability_status",
            json!({"capability_id": "cap:00032", "status": "verified"}),
            &tester,
        ),
    );
    held.insert(
        "add_capability, built with no requirement behind it",
        call(
            &program,
            &design,
            "add_capability",
            json!({"id": "cap:a-kiln-fires", "name": "A kiln fires",
            "description": "Brings the kiln to one thousand degrees within three hours of lighting.",
            "status": "realized"}),
            &tester,
        ),
    );

    // The reports that read the whole design, last, so that each reads what the calls above left. `loop_status` is
    // given time enough to finish: a run cut short would read less.
    //
    // The findings of a whole run of the checks are kept with the view they were worked out on (interface 6,
    // section 8), so a report asked after another on the same commit reads far less. A small write before each
    // puts every one of them on a commit nothing has been asked of. A design in use is also held in memory by the
    // reports that read the whole of it, from one commit to the next (2026-12-23; detailed design 3, section 6), so
    // each is asked of the design opened again, and so measures what the report reads by itself. `propagate_from` is the
    // last: the calls after it are asked of a design whose network it has built.
    let mut whole_design = BTreeMap::new();
    let mut again = BTreeMap::new();
    for (i, (name, a)) in [
        ("detect_gaps", json!({})),
        ("loop_status", json!({"time_budget_ms": 600_000})),
        ("what_next", json!({})),
        ("open_questions", json!({})),
        ("graph_report", json!({})),
        ("closure_report", json!({})),
        ("export_graph", json!({})),
        ("propagate_from", json!({"seed_ids": ["req:the-pump"]})),
    ]
    .into_iter()
    .enumerate()
    {
        design = opened_again(design).0;
        call(
            &program,
            &design,
            "replace_text",
            json!({"node_id": "env:ifc", "field": "statement", "new": format!("Read again, {i}.")}),
            &tester,
        );
        whole_design.insert(
            name,
            call(&program, &design, name, a.clone(), &the_tester()),
        );
        // The same report asked again, nothing written in between: what it reads with the findings kept.
        if ASKED_AGAIN.iter().any(|(report, _)| *report == name) {
            again.insert(name, call(&program, &design, name, a, &the_tester()));
        }
    }

    // `propagate_from` once more (2026-12-17), from a record far along the chain of requirements. The walk above
    // holds the open increment's own record, so its reading of which open increments the radius reaches asks the
    // index and nothing more. This walk does not reach the increment, so the increment's plan is read from the
    // increment's side, to its end: what is scheduled for it, what satisfies that, and the files and checks of
    // both. What that reads follows the plan and not the design, so it is held to one count at both sizes.
    held.insert(
        "propagate_from, a plan not reached",
        call(
            &program,
            &design,
            "propagate_from",
            json!({"seed_ids": ["req:00400"]}),
            &the_tester(),
        ),
    );

    // That call was the first to ask about the increment from outside its own record, so the ids that touch it are
    // kept from here on, and each commit changes them in place (2026-12-17; detailed design 4, "The ids chained to
    // a record"). Three calls with the ids kept, each held to one count at both sizes, and what each reads outside
    // its handler is under the bound above:
    //
    // - a write that names nothing of a plan, whose commit reads nothing for the kept ids;
    // - the same walk again, which now reads the walk and the index and no plan;
    // - one item scheduled for the increment, a requirement a function satisfies: its commit asks what a build
    //   asks for the two ids that are new (what satisfies the requirement, and the files and checks of both).
    //
    // And a fourth, the same walk after that last write. The link that schedules an item ends at the increment's
    // record, which the design network does not hold, so the network and the measure stand through the write
    // (2026-12-17; detailed design 4, section 3) and the walk reads what it read before the write: no record of
    // the design to build either again. Until that day any coupling link written dropped both, and this walk read
    // the whole design.
    let mut ids_kept = BTreeMap::new();
    let last_outside = || OUTSIDE.with(|outside| outside.borrow().last().expect("a call").1);
    let name = "replace_text, the ids of a plan kept";
    held.insert(
        name,
        call(
            &program,
            &design,
            "replace_text",
            json!({"node_id": "env:ifc", "field": "statement", "new": "Read with the ids kept."}),
            &tester,
        ),
    );
    ids_kept.insert(name, last_outside());
    let name = "propagate_from, a plan not reached, its ids kept";
    held.insert(
        name,
        call(
            &program,
            &design,
            "propagate_from",
            json!({"seed_ids": ["req:00400"]}),
            &the_tester(),
        ),
    );
    ids_kept.insert(name, last_outside());
    let name = "draw_edges, one item scheduled onto a plan whose ids are kept";
    held.insert(
        name,
        call(
            &program,
            &design,
            "draw_edges",
            json!({"edges": [{"tool": "schedule_for", "arguments": {"item_id": "req:00050",
            "target_id": "epoch:steps"}}]}),
            &tester,
        ),
    );
    ids_kept.insert(name, last_outside());
    let name = "propagate_from, a plan not reached, after one item was scheduled";
    held.insert(
        name,
        call(
            &program,
            &design,
            "propagate_from",
            json!({"seed_ids": ["req:00400"]}),
            &the_tester(),
        ),
    );
    ids_kept.insert(name, last_outside());

    // What a write left unanswered (2026-12-17, step 3 of the increment "a change leaves something owed"): the
    // statement of a requirement with nothing behind it changed; a requirement with one function and three files
    // behind it, written here so that each holds a words time, and its statement changed, which leaves the three
    // unanswered; then five requirements made in one write. Stage 12
    // reads for its field within an allowance of its own, held apart below. Nothing here is named "pump", and none
    // of it is linked to a record a call above reads.
    held.insert(
        "replace_text, a requirement with nothing behind it",
        call(
            &program,
            &design,
            "replace_text",
            json!({"node_id": "req:the-pump", "field": "statement", "old": "two", "new": "three"}),
            &tester,
        ),
    );
    held.insert(
        "create_nodes, a requirement, a function and three files",
        call(
            &program,
            &design,
            "create_nodes",
            json!({"nodes": [
            {"node_type": "Requirement", "id": "req:hive", "props": {"name": "The hive holds ten frames",
             "statement": "The hive holds ten frames."}},
            {"node_type": "Capability", "id": "cap:keeps-bees", "props": {"name": "Keeps bees",
             "description": "Keeps bees in the hive."}},
            {"node_type": "Artifact", "id": "art:frame", "props": {"name": "Frame", "path": "hive/frame.txt"}},
            {"node_type": "Artifact", "id": "art:smoker", "props": {"name": "Smoker", "path": "hive/smoker.txt"}},
            {"node_type": "Artifact", "id": "art:lid", "props": {"name": "Lid", "path": "hive/lid.txt"}}]}),
            &tester,
        ),
    );
    held.insert(
        "create_edges, the three files behind the requirement",
        call(
            &program,
            &design,
            "create_edges",
            json!({"edges": [
            {"edge_type": "SATISFIES", "from_id": "cap:keeps-bees", "to_id": "req:hive"},
            {"edge_type": "REALIZES", "from_id": "art:frame", "to_id": "cap:keeps-bees"},
            {"edge_type": "REALIZES", "from_id": "art:smoker", "to_id": "cap:keeps-bees"},
            {"edge_type": "REALIZES", "from_id": "art:lid", "to_id": "cap:keeps-bees"}]}),
            &tester,
        ),
    );
    held.insert(
        "replace_text, a requirement with files behind it",
        call(
            &program,
            &design,
            "replace_text",
            json!({"node_id": "req:hive", "field": "statement", "old": "ten", "new": "twelve"}),
            &tester,
        ),
    );
    held.insert(
        "create_nodes, five requirements",
        call(
            &program,
            &design,
            "create_nodes",
            json!({"nodes": (0..5).map(|n| json!({"node_type": "Requirement", "id": format!("req:new-{n}"),
                "props": {"name": format!("New requirement {n}"), "statement": format!("New {n} holds.")}}))
                .collect::<Vec<_>>()}),
            &tester,
        ),
    );

    // A function no module delivers (2026-12-18, step 7 of the increment "a change leaves something owed"): one
    // made with no module, which the reply names; one made with its module, which it does not; and that module
    // taken from it, which leaves it with none. Stage 12 reads for the field within the bound held here.
    held.insert(
        "add_capability, a function no module delivers",
        call(
            &program,
            &design,
            "add_capability",
            json!({"id": "cap:the-churn", "name": "The churn turns", "description": "Turns the cream to butter."}),
            &tester,
        ),
    );
    held.insert(
        "add_capability, a function with its module",
        call(
            &program,
            &design,
            "add_capability",
            json!({"id": "cap:the-press", "name": "The press closes", "description": "Presses the curd.",
            "allocated_to": "comp:frame"}),
            &tester,
        ),
    );
    held.insert(
        "delete_edge, a function's one module taken from it",
        call(
            &program,
            &design,
            "delete_edge",
            json!({"edge_type": "ALLOCATED_TO", "from_id": "cap:the-press", "to_id": "comp:frame"}),
            &tester,
        ),
    );

    // What each further record a write makes or changes costs outside its handler: writes that make 1, 2, 5 and 10
    // records in one call, requirements alone and a mix (a requirement, a function, then files); and writes that
    // change 1, 2, 5 and 10 files' checksums in one call, each round a new checksum, on ten files made first.
    let mut per_record = Vec::new();
    let last = || {
        OUTSIDE.with(|outside| {
            let last = outside.borrow();
            let (_, read, records) = last.last().expect("a call");
            (*records, *read)
        })
    };
    for n in [1_usize, 2, 5, 10] {
        let nodes: Vec<Value> = (0..n)
            .map(|i| {
                json!({"node_type": "Requirement", "id": format!("req:only-{n}-{i}"),
                    "props": {"name": format!("Only {n} {i}"), "statement": format!("Only {n} {i} holds.")}})
            })
            .collect();
        call(
            &program,
            &design,
            "create_nodes",
            json!({ "nodes": nodes }),
            &tester,
        );
        let (records, read) = last();
        per_record.push((format!("create_nodes, {n} requirements"), records, read));
        let nodes: Vec<Value> = (0..n)
            .map(|i| match i {
                0 => json!({"node_type": "Requirement", "id": format!("req:mix-{n}"),
                    "props": {"name": format!("Mix {n}"), "statement": format!("Mix {n} holds.")}}),
                1 => json!({"node_type": "Capability", "id": format!("cap:mix-{n}"),
                    "props": {"name": format!("Mix {n}"), "description": format!("Does mix {n}.")}}),
                _ => json!({"node_type": "Artifact", "id": format!("art:mix-{n}-{i}"),
                    "props": {"name": format!("Mix {n} {i}"), "path": format!("mix/{n}/{i}.txt")}}),
            })
            .collect();
        call(
            &program,
            &design,
            "create_nodes",
            json!({ "nodes": nodes }),
            &tester,
        );
        let (records, read) = last();
        per_record.push((format!("create_nodes, a mix of {n}"), records, read));
        // Functions alone, none with a module: each is named in the reply's `with_no_module`.
        let nodes: Vec<Value> = (0..n)
            .map(|i| {
                json!({"node_type": "Capability", "id": format!("cap:only-{n}-{i}"),
                    "props": {"name": format!("Only {n} {i}"), "description": format!("Does only {n} {i}.")}})
            })
            .collect();
        call(
            &program,
            &design,
            "create_nodes",
            json!({ "nodes": nodes }),
            &tester,
        );
        let (records, read) = last();
        per_record.push((format!("create_nodes, {n} functions"), records, read));
    }
    let files: Vec<Value> = (0..10)
        .map(|i| {
            json!({"node_type": "Artifact", "id": format!("art:sum-{i}"),
                "props": {"name": format!("Sum {i}"), "path": format!("sum/{i}.txt")}})
        })
        .collect();
    call(
        &program,
        &design,
        "create_nodes",
        json!({ "nodes": files }),
        &tester,
    );
    for (n, checksum) in [(1_usize, "a1"), (2, "b2"), (5, "c3"), (10, "d4")] {
        let accepts: Vec<Value> = (0..n)
            .map(|i| {
                json!({"artifact_id": format!("art:sum-{i}"), "checksum": checksum,
                    "disposition": "design_holds", "change_type": "refactor"})
            })
            .collect();
        call(
            &program,
            &design,
            "set_artifact_checksums",
            json!({ "accepts": accepts }),
            &tester,
        );
        let (records, read) = last();
        per_record.push((format!("set_artifact_checksums, {n} files"), records, read));
    }

    Measured {
        held,
        first,
        whole_type,
        whole_design,
        again,
        ids_kept,
        per_record,
    }
}

/// Open a design of `size` records the way the program does: the store in a folder, opened as host's
/// `open_existing` opens it and put together by the same call, with its place. Change the two together. Counted from
/// before the store opens until the text index has caught up.
#[cfg(feature = "rocksdb")]
fn opening_on_disk(size: usize) -> u64 {
    let folder = std::env::temp_dir().join(format!(
        "flo2-core-reads-do-not-grow-{size}-{}",
        std::process::id()
    ));
    let place = Place::Folder(folder.join("graph"));
    {
        let store = Store::open(&place, &callpath::key_spaces(), OpenMode::MakeNew)
            .expect("a store on disk");
        let design =
            callpath::put_together(&place, store, Some((DESIGN_ID.into(), "size check".into())))
                .expect("a design on disk");
        let imported = Program::new(callpath::VERSION)
            .expect("the call path")
            .run_call(
                &design,
                "import_graph",
                args(json!({"document": document(size)})),
                &connection(),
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
            .take_apart()
            .expect("taken apart")
            .close()
            .expect("closed");
    }
    let store =
        Store::open(&place, &callpath::key_spaces(), OpenMode::OpenExisting).expect("opened");
    let before = store.stats();
    let design = callpath::put_together(&place, store, None).expect("put together");
    design
        .search()
        .wait_confirmed()
        .expect("the index confirmed");
    let after = design.design().store_stats();
    design
        .take_apart()
        .expect("taken apart")
        .close()
        .expect("closed");
    std::fs::remove_dir_all(&folder).expect("the folder removed");
    (after.values_copied_out + after.keys_passed_over)
        - (before.values_copied_out + before.keys_passed_over)
}

#[test]
fn the_same_calls_read_the_same_number_of_stored_items_on_a_design_ten_times_larger() {
    let small = measure(1_000);
    let small_outside = OUTSIDE.with(|o| std::mem::take(&mut *o.borrow_mut()));
    let small_reading = LEFT_UNANSWERED.with(|o| std::mem::take(&mut *o.borrow_mut()));
    let large = measure(10_000);
    let large_outside = OUTSIDE.with(|o| std::mem::take(&mut *o.borrow_mut()));
    let large_reading = LEFT_UNANSWERED.with(|o| std::mem::take(&mut *o.borrow_mut()));
    println!("{:<36} {:>10} {:>10}", "call", "1,000", "10,000");
    for (name, n) in &small.held {
        println!("{name:<36} {n:>10} {:>10}", large.held[name]);
    }
    for (name, n) in &small.first {
        println!(
            "{name:<36} {n:>10} {:>10}   (first ask only)",
            large.first[name]
        );
    }
    for (name, n) in &small.whole_type {
        println!(
            "{name:<36} {n:>10} {:>10}   (reads a whole type, choice K4)",
            large.whole_type[name]
        );
    }
    for (name, n) in &small.whole_design {
        println!(
            "{name:<36} {n:>10} {:>10}   (reads the whole design)",
            large.whole_design[name]
        );
    }
    let faster: Vec<_> = small
        .whole_design
        .iter()
        .filter(|(name, n)| large.whole_design[*name] > **n * 11)
        .map(|(name, n)| {
            format!(
                "{name}: {n} at 1,000 records, {} at 10,000",
                large.whole_design[name]
            )
        })
        .collect();
    assert!(
        faster.is_empty(),
        "a report's reads grew faster than the design:\n{}",
        faster.join("\n")
    );
    for (name, n) in &small.again {
        println!(
            "{:<36} {n:>10} {:>10}   (asked again, nothing written in between)",
            format!("{name}, again"),
            large.again[name]
        );
    }
    let worked_out_again: Vec<_> = [&small, &large]
        .into_iter()
        .flat_map(|at| {
            at.again
                .iter()
                .filter(|(name, n)| {
                    let share = ASKED_AGAIN
                        .iter()
                        .find(|(report, _)| report == *name)
                        .map_or(1, |(_, share)| *share);
                    **n * share > at.whole_design[*name]
                })
                .map(|(name, n)| {
                    format!(
                        "{name}: {} the first time, {n} asked again",
                        at.whole_design[*name]
                    )
                })
        })
        .collect();
    assert!(
        worked_out_again.is_empty(),
        "a report asked again of an unchanged design read more than its share of what it read the first time, so \
         the findings were not kept with the view (interface 6, section 8):\n{}",
        worked_out_again.join("\n")
    );
    let grew: Vec<_> = small
        .held
        .iter()
        .filter(|(name, n)| large.held[*name] != **n)
        .map(|(name, n)| {
            format!(
                "{name}: {n} at 1,000 records, {} at 10,000",
                large.held[name]
            )
        })
        .collect();
    assert!(
        grew.is_empty(),
        "reads grew with the design:\n{}",
        grew.join("\n")
    );

    // The ids that touch an open increment, kept (2026-12-17): the walk that read the plan reads no more once the ids
    // are kept. It read less until 2026-12-23; since then a walk is answered from what the view holds in memory, the
    // plan too, and that the ids are built once and then changed in place is counted by `views`' own tests
    // (`Views::builds`). Each line is what the call read, then what it read outside its handler, at both sizes.
    for (name, outside) in &small.ids_kept {
        println!(
            "  ids kept: {name}: read {} and {}; outside its handler {outside} and {}",
            small.held[name], large.held[name], large.ids_kept[name]
        );
    }
    for at in [&small, &large] {
        let whole = at.held["propagate_from, a plan not reached"];
        let kept = "propagate_from, a plan not reached, its ids kept";
        assert!(
            at.held[kept] <= whole,
            "{kept}: {} stored items read, and {whole} when the plan was read",
            at.held[kept]
        );
        // The walk after an item was scheduled reads what the walk before it read: the network and the measure
        // stood through the write, and the ids were changed in its commit.
        let after = "propagate_from, a plan not reached, after one item was scheduled";
        assert_eq!(
            at.held[after], at.held[kept],
            "{after}: stored items read, against the same walk before the write"
        );
    }

    // Interface 7, section 9: a call on a design of 10,000 records reads a fixed, small number of stored items
    // outside its handler. The same calls are made in the same order at both sizes.
    assert_eq!(
        small_outside.iter().map(|(n, _, _)| n).collect::<Vec<_>>(),
        large_outside.iter().map(|(n, _, _)| n).collect::<Vec<_>>(),
        "the same calls at both sizes"
    );
    let outside_grew: Vec<String> = small_outside
        .iter()
        .zip(&large_outside)
        .filter(|((_, a, m), (_, b, n))| a != b || m != n)
        .map(|((name, a, m), (_, b, n))| {
            format!("{name}: {a} for {m} records at 1,000 records, {b} for {n} at 10,000")
        })
        .collect();
    assert!(
        outside_grew.is_empty(),
        "reads outside the handler grew with the design:\n{}",
        outside_grew.join("\n")
    );
    // Each call in the order made, with the records its list of changes names and what it read outside its handler
    // at both sizes: the figures the documents quote for a call are read off these lines.
    for (at, ((name, a, records), (_, b, _))) in
        small_outside.iter().zip(&large_outside).enumerate()
    {
        println!(
            "outside its handler, call {at:>3}: {name:<28} {records:>4} records {a:>6} {b:>6}"
        );
    }
    // The writes made to measure what each further record costs, at both sizes.
    assert_eq!(small.per_record, large.per_record);
    for (name, records, read) in &large.per_record {
        println!(
            "for each further record: {name:<36} {records:>4} records {read:>6} outside its handler"
        );
    }
    // Interface 7, section 9: every call is held to 48 for the first record it makes, changes or deletes and to
    // EACH_FURTHER_RECORD for each further one, counted from its list of changes. No call is held apart.
    let over: Vec<String> = large_outside
        .iter()
        .filter(|(_, read, records)| *read > allowed(*records))
        .map(|(name, read, records)| {
            format!("{name}: {read} stored items outside its handler, for {records} records, of {} allowed", allowed(*records))
        })
        .collect();
    let most = large_outside
        .iter()
        .max_by_key(|(_, read, records)| (*read as i64) - (allowed(*records) as i64))
        .expect("calls were measured");
    println!(
        "nearest its bound: {} ({}), {} records, of {} allowed, over {} calls",
        most.1,
        most.0,
        most.2,
        allowed(most.2),
        large_outside.len()
    );
    assert!(over.is_empty(), "{}", over.join("\n"));

    // What stage 12 read for what a write left unanswered: within its allowance, and the same at both sizes.
    assert_eq!(small_reading.len(), large_reading.len());
    for ((name, a), (_, b)) in small_reading.iter().zip(&large_reading) {
        if *a > 0 || *b > 0 {
            println!(
                "what the write left unanswered: {name:<28} {a:>6} {b:>6}, of {THE_READING} allowed"
            );
        }
        assert_eq!(a, b, "{name}: the reading grew with the design");
        assert!(
            *b <= THE_READING,
            "{name}: the reading read {b} stored items, of {THE_READING} allowed"
        );
    }
    assert!(
        large_reading
            .iter()
            .any(|(name, n)| name == "replace_text" && *n > 0),
        "a write left something unanswered and the reading read it"
    );
}
