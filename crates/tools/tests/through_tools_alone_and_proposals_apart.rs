//! Two rules of the knowledge graph template, confirmed by test where the review of 2026-12-17 read them as largely
//! met: the template item planned for build 6, "tests hold that nothing reaches the store but through a tool, and
//! that an unagreed proposal reaches no output".
//!
//! **Access.** Nothing reads or writes the design but a served tool, and each tool is handed only what its access
//! says: a read a view, a write a batch committed on its reply, and the import alone the design. The list of tools is
//! the served list, so a tool served later is held without a line here. A read writes nothing, for every read
//! served, asked with nothing and about a record; and a write refused writes nothing, for every write served that
//! needs an argument, asked with none. A write that commits answers with what it wrote. A read held to a size
//! keeps it, and names what it withheld.
//!
//! **Lanes.** A record at `proposed` is not listed as agreed: what a report lists as accepted and owed holds only
//! records that are accepted. An acceptance names who and when: the approver's signature, with its date, or, with
//! no approver, nobody's name said aloud or the call refused.
//!
//! Where a rule's test already stood in part it is named here and not written twice: what a read held to a size
//! keeps is held field by field in `get_node_and_scan_nodes.rs`; the four tools that accept and the list of what is
//! accepted and scheduled for nothing in `accepting_names_the_increment.rs`; and news under a proposed choice in
//! `reflow2_doubt_and_repair.rs`.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Duration;

use graph::{Expect, Properties, Reader as _, Value as GraphValue, WriterFacts};
use serde_json::{Value, json};
use tools::list::Access;
use tools::served::Handler;
use tools::{assemble::Assembled, key_spaces, put_together};
use tools::{served_tool, served_tools};

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{Called, call};

/// The design's id.
const DESIGN: &str = "7777777777777777";

/// The four tools of `hub` (interface 8, section 5): the only ones handed the finder, by which another design is
/// reached (interface 7, section 3).
const OF_HUB: [&str; 4] = [
    "external_dependency",
    "upstream_status",
    "send_to_design",
    "receive_from_design",
];

fn fresh() -> Assembled {
    let store = store::Store::open(
        &store::Place::Memory,
        &key_spaces(),
        store::OpenMode::MakeNew,
    )
    .unwrap();
    put_together(
        &store::Place::Memory,
        store,
        Some((DESIGN.into(), "through tools alone".into())),
    )
    .unwrap()
}

/// A record put directly, with the text properties given: how a test sets the scene, never how a client writes.
fn put(open: &Assembled, record_type: &str, id: &str, pairs: &[(&str, &str)]) {
    let mut batch = open
        .design()
        .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
        .unwrap();
    let properties: Properties = pairs
        .iter()
        .map(|(k, v)| (k.to_string(), GraphValue::String(v.to_string())))
        .collect();
    batch
        .put_record(record_type, id, properties, Expect::Either)
        .unwrap();
    batch.commit().unwrap();
}

/// The design as its export holds it, without stamps: every record and every link.
fn exported(open: &Assembled) -> Value {
    serde_json::to_value(exchange::export(&open.design().view(), DESIGN, false).unwrap()).unwrap()
}

/// A call the test expects answered.
fn ok(open: &Assembled, tool: &str, args: Value) -> (Value, Called) {
    let called = call(open, tool, &args);
    let reply = called
        .answer
        .clone()
        .unwrap_or_else(|w| panic!("{tool} {args} was refused: {w}"));
    (reply, called)
}

/// A design written through the tools: a person, an open increment, requirements, a function, and a decision.
fn a_design() -> Assembled {
    let open = fresh();
    put(
        &open,
        "Contributor",
        "who:owner",
        &[("name", "The owner"), ("kind", "person")],
    );
    put(
        &open,
        "DesignEpoch",
        "epoch:next",
        &[("name", "The next increment"), ("status", "planned")],
    );
    for (id, name) in [
        ("req:agreed", "An agreed need"),
        ("req:proposed", "A proposed need"),
    ] {
        ok(
            &open,
            "add_requirement",
            json!({"id": id, "name": name, "statement": format!("{name}, said in a sentence.")}),
        );
    }
    ok(
        &open,
        "set_requirement_status",
        json!({"requirement_id": "req:agreed", "status": "accepted", "approver": "who:owner"}),
    );
    ok(
        &open,
        "add_capability",
        json!({"id": "cap:does-it", "name": "Does it", "description": "Does what is asked.", "status": "planned"}),
    );
    open
}

// ---- Access -------------------------------------------------------------------------------------------------

#[test]
fn every_served_tool_is_handed_only_what_its_access_says() {
    let mut names = BTreeSet::new();
    for tool in served_tools() {
        let name = tool.entry.name.as_str();
        assert!(names.insert(name), "{name} is served once");
        match (&tool.handler, tool.access()) {
            (Handler::Reads(_), Access::Reads) | (Handler::Writes(_), Access::Writes) => {
                assert!(!OF_HUB.contains(&name), "{name} is handed the finder");
            }
            // A change's spread is carried into a hub's other designs by `callpath`, before the handler runs: it is
            // handed what was found there and no finder (interface 8, section 3).
            (Handler::ReadsCarried(_), Access::Reads) => assert_eq!(
                name, "propagate_from",
                "only a change's walk is handed what it was carried into"
            ),
            // So is what the other designs say of one another.
            (Handler::ReadsPlaced(_), Access::Reads) => assert!(
                ["loop_status", "open_questions"].contains(&name),
                "{name} says nothing of what the loop is owed, and is handed what other designs say"
            ),
            // And what a page is drawn from, when it is asked for.
            (Handler::ReadsPictured(_), Access::Reads) => {
                assert_eq!(name, "graph_report", "only the report writes a page")
            }
            (Handler::ReadsAcross(_), Access::Reads)
            | (Handler::WritesAcross(_), Access::Writes) => assert!(
                OF_HUB.contains(&name),
                "{name} is handed the finder, and is no tool of `hub`"
            ),
            (Handler::Imports(_), Access::Writes) => assert_eq!(
                name, "import_graph",
                "only the import is handed the design itself"
            ),
            (_, access) => panic!("{name} is marked {access:?} and handed something else"),
        }
        assert!(
            served_tool(name).is_some_and(|found| std::ptr::eq(found, tool)),
            "{name} is found as served"
        );
    }
    // Every kept tool reflow2 published is served, or is one of the two a later build serves; no other name is.
    let toolsnaps =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/reflow2-0.105.0/toolsnaps");
    let mut kept = BTreeSet::new();
    for entry in std::fs::read_dir(&toolsnaps).unwrap() {
        let file = entry.unwrap().file_name().to_string_lossy().to_string();
        kept.insert(file.trim_end_matches(".json").to_string());
    }
    for name in &kept {
        assert!(served_tool(name).is_some(), "{name} is served");
    }
    for name in names {
        assert!(kept.contains(name), "{name} is a kept tool");
    }
    for name in [
        "use_another_tool",
        "list_skills",
        "describe_designs",
        "reflow2_start_design",
        "set_violation_status",
    ] {
        assert!(served_tool(name).is_none(), "{name} reaches nothing here");
    }
}

#[test]
fn a_read_writes_nothing_and_a_refused_write_writes_nothing() {
    let open = a_design();
    let before = exported(&open);
    for tool in served_tools() {
        let name = tool.entry.name.as_str();
        match tool.access() {
            Access::Reads => {
                // Asked with nothing, and asked about a record the design holds: answered or refused, it writes
                // nothing.
                for args in [json!({}), json!({"id": "req:agreed"})] {
                    let called = call(&open, name, &args);
                    assert!(!called.committed, "{name} {args} committed");
                    assert_eq!(exported(&open), before, "{name} {args} changed the design");
                }
            }
            Access::Writes => {
                let required = tool
                    .entry
                    .input_schema
                    .get("required")
                    .and_then(Value::as_array)
                    .is_some_and(|r| !r.is_empty());
                if !required || name == "import_graph" {
                    continue;
                }
                let called = call(&open, name, &json!({}));
                assert!(called.answer.is_err(), "{name} with nothing was answered");
                assert!(!called.committed, "{name} refused, and committed");
                assert_eq!(
                    exported(&open),
                    before,
                    "{name} refused, and changed the design"
                );
            }
        }
    }
}

#[test]
fn a_write_that_commits_answers_with_what_it_wrote() {
    let open = a_design();
    for (tool, args, id) in [
        (
            "add_requirement",
            json!({"id": "req:another", "name": "Another need", "statement": "Another need, in a sentence."}),
            "req:another",
        ),
        (
            "add_capability",
            json!({"id": "cap:another", "name": "Another", "description": "Does another thing.", "status": "planned"}),
            "cap:another",
        ),
        (
            "create_node",
            json!({"node_type": "Question", "id": "q:which", "props": {"question": "Which way is it done?"}}),
            "q:which",
        ),
    ] {
        let (reply, called) = ok(&open, tool, args.clone());
        assert!(called.committed && called.changes > 0, "{tool} {args}");
        assert!(
            reply.to_string().contains(id),
            "{tool}'s reply names what it wrote: {reply}"
        );
    }
    let (reply, called) = ok(
        &open,
        "draw_edges",
        json!({"edges": [{"tool": "satisfies",
                          "arguments": {"from_id": "cap:does-it", "to_id": "req:agreed"}}]}),
    );
    assert!(called.committed && called.changes > 0, "{reply}");
    assert!(
        open.design()
            .view()
            .link("SATISFIES", "cap:does-it", "req:agreed")
            .unwrap()
            .is_some(),
        "the link is written"
    );
    assert!(
        reply.to_string().contains("cap:does-it"),
        "draw_edges' reply names what it drew: {reply}"
    );
}

#[test]
fn a_read_held_to_a_size_keeps_it_and_names_what_it_withheld() {
    let open = fresh();
    let long = "A need said at length. ".repeat(400);
    for i in 0..20 {
        put(
            &open,
            "Requirement",
            &format!("req:{i:02}"),
            &[
                ("name", &format!("Need {i}")),
                ("statement", &long),
                ("status", "proposed"),
            ],
        );
    }
    let (page, _) = ok(
        &open,
        "scan_nodes",
        json!({"node_type": "Requirement", "budget_chars": 10_000}),
    );
    assert!(page.to_string().chars().count() <= 10_000, "{page}");
    assert_eq!(page["total"], 20, "every one is counted");
    let returned = page["returned"].as_u64().unwrap();
    assert!(returned < 20, "the size bites: {page}");
    assert_eq!(
        page["omitted"],
        20 - returned,
        "what was withheld is counted"
    );
    assert_eq!(page["capped_by"], "size", "and why");

    let (held, _) = ok(
        &open,
        "get_node",
        json!({"id": "req:00", "budget_chars": 3000}),
    );
    assert!(held.to_string().chars().count() <= 3000, "{held}");
    assert_eq!(held["node"]["node_id"], "req:00", "the id survives");
    assert_eq!(
        held["budget"]["applied"], true,
        "what was cut is said: {held}"
    );
}

// ---- Lanes --------------------------------------------------------------------------------------------------

#[test]
fn a_proposed_record_is_not_listed_as_agreed() {
    let open = a_design();
    let status = |id: &str| {
        open.design()
            .view()
            .record("Requirement", id)
            .unwrap()
            .and_then(|r| {
                r.properties
                    .get("status")
                    .and_then(GraphValue::as_str)
                    .map(String::from)
            })
    };
    assert_eq!(status("req:proposed").as_deref(), Some("proposed"));
    assert_eq!(status("req:agreed").as_deref(), Some("accepted"));
    // What the reports list as accepted and owed to no increment holds the accepted need and not the proposed one.
    for (tool, args) in [
        ("loop_status", json!({})),
        ("graph_report", json!({"include_open_increments": true})),
    ] {
        let (reply, _) = ok(&open, tool, args.clone());
        let listed: Vec<&str> = reply["accepted_unscheduled"]["items"]
            .as_array()
            .unwrap_or_else(|| panic!("{tool} {args}: {reply}"))
            .iter()
            .filter_map(|item| item["item_id"].as_str())
            .collect();
        assert_eq!(listed, vec!["req:agreed"], "{tool} {args}");
    }
}

#[test]
fn an_acceptance_names_who_and_when() {
    let open = a_design();
    // With an approver: the signature is drawn, naming who, and the record keeps when it was accepted.
    let signature = open
        .design()
        .view()
        .link("AUTHORED_BY", "req:agreed", "who:owner")
        .unwrap()
        .expect("the approver's signature is drawn");
    let roles = signature
        .properties
        .get("roles")
        .map(|r| format!("{r:?}"))
        .unwrap_or_default();
    assert!(roles.contains("approver"), "{:?}", signature.properties);
    let stamped =
        serde_json::to_value(exchange::export(&open.design().view(), DESIGN, true).unwrap())
            .unwrap();
    let agreed = stamped["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["id"] == "req:agreed" || n["node_id"] == "req:agreed")
        .unwrap_or_else(|| panic!("the export holds the record: {stamped}"));
    assert!(
        agreed.to_string().contains("server_changed_at"),
        "the record says when it last changed, its acceptance: {agreed}"
    );
    // Given when the owner gave the word, the signature carries it.
    ok(
        &open,
        "add_requirement",
        json!({"id": "req:dated", "name": "A dated need", "statement": "A dated need, in a sentence."}),
    );
    ok(
        &open,
        "set_requirement_status",
        json!({"requirement_id": "req:dated", "status": "accepted", "approver": "who:owner",
               "acted_at": "2026-12-20"}),
    );
    let dated = open
        .design()
        .view()
        .link("AUTHORED_BY", "req:dated", "who:owner")
        .unwrap()
        .expect("the approver's signature is drawn");
    assert!(
        format!("{:?}", dated.properties.get("approved_at")).contains("2026-12-20"),
        "the signature says when: {:?}",
        dated.properties
    );
    // With none: refused with nothing written, or written saying aloud that it carries nobody's name.
    let before = exported(&open);
    let called = call(
        &open,
        "set_requirement_status",
        &json!({"requirement_id": "req:proposed", "status": "accepted"}),
    );
    match &called.answer {
        Err(words) => {
            assert!(words.contains("nobody's name"), "{words}");
            assert_eq!(exported(&open), before, "a refusal writes nothing");
        }
        Ok(reply) => assert!(
            reply.to_string().contains("NOBODY'S NAME"),
            "an acceptance with no approver says so: {reply}"
        ),
    }
    let view = open.design().view();
    assert!(
        view.links_out("req:proposed", Some("AUTHORED_BY"))
            .unwrap()
            .next()
            .is_none(),
        "no signature is drawn in nobody's name"
    );
}
