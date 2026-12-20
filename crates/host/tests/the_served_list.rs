//! The list a client is sent (build 6, step 6; interface 10, rule 3 and section 10; detailed design 11, "The tool
//! list" and choice L2; requirement 1 of the checks).
//!
//! - It holds exactly the tools built, in reflow2's order: of the 74 kept tools captured in `crates/tools/list.json`,
//!   every one the call path runs, and no other. 70 in build 6; the four still to be built are named with the build
//!   that brings each, and all 74 are listed by build 8 (the owner's word of 2026-12-18).
//! - A hub's list is the plain list with `member` on every tool, and nothing else differs.
//! - Listing reads no stored record: the counter at the storage boundary stands still while both forms are made into
//!   the reply, on a design that holds records.
//! - Its size is measured: the bytes of the list as the protocol's reply carries it, in both forms. The design
//!   states no limit; the size is recorded in detailed design 11, "The tool list", and held here, so a change to it
//!   is seen and the record moves with it.
//!
//! What each entry says, against reflow2 0.105.0's published entries, is held in `crates/tools/tests/the_served_list.rs`.

use std::path::Path;

use callpath::Program;
use callpath::session::{
    Allows, CallFacts, Connection, Counts, Established, Increments, Named, WayOfRunning,
};
use serde_json::{Map, Value, json};
use store::{OpenMode, Place, Store};

/// The kept tools not listed yet, each with the build that lists it.
const NOT_BUILT_YET: &[(&str, &str)] = &[
    ("claim_region", "build 7"),
    ("external_dependency", "build 8"),
    ("release_claim", "build 7"),
    ("upstream_status", "build 8"),
];

/// The bytes of the list a client is sent, in its plain form and in a hub's, as measured on 2026-12-20 with the 70
/// tools of build 6 (detailed design 11, "The tool list").
const PLAIN_BYTES: usize = 279_307;
const ON_A_HUB_BYTES: usize = 322_510;

/// The 74 kept tools, in reflow2's order, from the captured list.
fn the_74() -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools/list.json");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let file: Value = serde_json::from_str(&text).unwrap();
    file["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_string())
        .collect()
}

fn names(listed: &Value) -> Vec<String> {
    listed["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_string())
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
        serves_many: false,
        machine: "this-machine".into(),
    }
}

fn nobody() -> CallFacts {
    CallFacts {
        writes_for: Named {
            id: None,
            established: Established::Nobody("nobody was named on this call"),
        },
        acting_agent: Named {
            id: None,
            established: Established::Nobody("no agent was named on this call"),
        },
        seat: None,
        design_owners: Vec::new(),
        increments: Increments::default(),
    }
}

/// A design of 1,000 records: requirements, each with a capability that satisfies it.
fn document() -> Value {
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for i in 0..500 {
        nodes.push(json!({"node_type": "Requirement", "node_id": format!("req:{i:04}"),
            "properties": {"name": format!("Requirement {i}"), "statement": format!("Requirement {i} holds.")}}));
        nodes.push(json!({"node_type": "Capability", "node_id": format!("cap:{i:04}"),
            "properties": {"name": format!("Capability {i}"), "description": format!("Capability {i} does it.")}}));
        edges.push(json!({"edge_type": "SATISFIES", "from_id": format!("cap:{i:04}"), "to_id": format!("req:{i:04}")}));
    }
    json!({"graph_id": "0123456789abcdef", "nodes": nodes, "edges": edges})
}

#[test]
fn the_list_holds_exactly_the_tools_built_in_reflow2s_order() {
    let program = Program::new(callpath::VERSION).expect("the call path");
    let listed = names(&serde_json::to_value(program.list_tools()).unwrap());
    let built: Vec<String> = the_74()
        .into_iter()
        .filter(|name| program.writes(name).is_some())
        .collect();
    assert_eq!(listed, built);
    assert_eq!(listed.len(), 70, "70 of the 74 are built in build 6");
    let not_listed: Vec<String> = the_74()
        .into_iter()
        .filter(|name| !listed.contains(name))
        .collect();
    let named: Vec<String> = NOT_BUILT_YET.iter().map(|(t, _)| t.to_string()).collect();
    assert_eq!(
        not_listed, named,
        "the kept tools not listed are the ones still to be built"
    );
}

#[test]
fn a_hubs_list_is_the_plain_list_with_member_on_every_tool_and_nothing_else() {
    let program = Program::new(callpath::VERSION).expect("the call path");
    let plain = serde_json::to_value(program.list_tools()).unwrap();
    let mut on_a_hub = serde_json::to_value(program.list_tools_on_a_hub()).unwrap();
    assert_eq!(names(&on_a_hub), names(&plain));
    let mut words = None;
    for (tool, before) in on_a_hub["tools"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .zip(plain["tools"].as_array().unwrap())
    {
        let name = tool["name"].clone();
        let required = tool["inputSchema"].get("required").cloned();
        assert!(
            !required
                .iter()
                .flat_map(|r| r.as_array().into_iter().flatten())
                .any(|r| r == "member"),
            "{name}: `member` is required"
        );
        let schema = tool["inputSchema"].as_object_mut().unwrap();
        let properties = schema["properties"].as_object_mut().unwrap();
        let member = properties
            .remove("member")
            .unwrap_or_else(|| panic!("{name} has no `member`"));
        // The same argument on every tool: optional, a design's id, in reflow2's words but one tool left out.
        assert_eq!(member["type"], json!(["string", "null"]), "{name}");
        assert_eq!(member["default"], Value::Null, "{name}");
        let said = member["description"].as_str().unwrap().to_string();
        assert!(said.starts_with("THROUGH A HUB'S ADDRESS ONLY: the graph_id of one design"));
        assert!(
            !said.contains("usage_report"),
            "a tool flo2-core does not keep"
        );
        assert_eq!(
            words.get_or_insert_with(|| said.clone()).as_str(),
            said.as_str(),
            "{name}"
        );
        // A tool that takes no argument is given a list of them for `member` alone.
        if properties.is_empty() && before["inputSchema"].get("properties").is_none() {
            schema.remove("properties");
        }
        assert_eq!(
            &*tool, before,
            "{name}: the hub's form differs by more than `member`"
        );
    }
}

#[test]
fn listing_reads_no_stored_record_and_its_size_is_measured() {
    let program = Program::new(callpath::VERSION).expect("the call path");
    let store =
        Store::open(&Place::Memory, &callpath::key_spaces(), OpenMode::MakeNew).expect("a store");
    let design = callpath::put_together(
        &Place::Memory,
        store,
        Some(("0123456789abcdef".into(), "list".into())),
    )
    .expect("a design");
    let mut args = Map::new();
    args.insert("document".into(), document());
    let imported = program
        .run_call(
            &design,
            "import_graph",
            Some(args),
            &connection(),
            &nobody(),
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

    let read = || {
        let stats = design.design().store_stats();
        (stats.values_copied_out, stats.keys_passed_over)
    };
    let before = read();
    let plain = serde_json::to_value(program.list_tools()).unwrap();
    let on_a_hub = serde_json::to_value(program.list_tools_on_a_hub()).unwrap();
    assert_eq!(read(), before, "listing the tools read a stored record");
    // The counter counts: a read of one record moves it.
    let mut one = Map::new();
    one.insert("id".into(), json!("req:0000"));
    let got = program
        .run_call(
            &design,
            "get_node",
            Some(one),
            &connection(),
            &nobody(),
            &Counts::default(),
        )
        .expect("get_node ran");
    assert_ne!(got.is_error, Some(true), "{:?}", got.content);
    assert_ne!(read(), before, "reading one record moved the counter");

    let (plain, on_a_hub) = (plain.to_string().len(), on_a_hub.to_string().len());
    println!(
        "LIST bytes: plain {plain}, on a hub {on_a_hub}, `member` adds {}",
        on_a_hub - plain
    );
    assert_eq!(
        (plain, on_a_hub),
        (PLAIN_BYTES, ON_A_HUB_BYTES),
        "the list's size moved: record it"
    );
}
