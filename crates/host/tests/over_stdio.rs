//! The check "a coding agent uses it on a person's own machine", run by a program over the program's input and
//! output. The program is started as a coding agent's client starts it, on the default place in an empty folder, so
//! the first write makes the design (choice R2). A client writes records and a link, reads them back, and exports the
//! design to a file; after the program restarts, the design is as it was left and exports with the same content hash.

#![cfg(feature = "rocksdb")]

use std::io::{BufRead as _, BufReader, Write as _};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};

struct Session {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    next: u64,
    /// The answer to the session's `initialize`.
    opened: Value,
    /// Every message the program sent that answered no request this session was waiting on.
    strays: Vec<Value>,
}

impl Session {
    fn start(folder: &Path) -> Self {
        Self::start_as(folder, "over-stdio-test")
    }

    /// A session whose client gives `client` as its name in `initialize`.
    fn start_as(folder: &Path, client: &str) -> Self {
        // The session goes through the holder the program starts (detailed design 13, choice R7); a short idle time
        // keeps that holder from outliving the test by a minute.
        let mut child = Command::new(env!("CARGO_BIN_EXE_flo2-core"))
            .current_dir(folder)
            .env("FLO2_CORE_HOLDER_IDLE", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("the program starts");
        let input = child.stdin.take().unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        let mut session = Session {
            child,
            input,
            output,
            next: 1,
            opened: Value::Null,
            strays: Vec::new(),
        };
        let opened = session.ask(
            "initialize",
            json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": client, "version": "1"}
            }),
        );
        assert_eq!(opened["result"]["serverInfo"]["name"], "flo2-core");
        session.opened = opened;
        session.tell("notifications/initialized", json!({}));
        session
    }

    fn tell(&mut self, method: &str, params: Value) {
        let line = json!({"jsonrpc": "2.0", "method": method, "params": params});
        writeln!(self.input, "{line}").unwrap();
        self.input.flush().unwrap();
    }

    fn ask(&mut self, method: &str, params: Value) -> Value {
        let id = self.next;
        self.next += 1;
        let line = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(self.input, "{line}").unwrap();
        self.input.flush().unwrap();
        loop {
            let mut reply = String::new();
            assert!(
                self.output.read_line(&mut reply).unwrap() > 0,
                "the program ended before it answered"
            );
            let reply: Value = serde_json::from_str(&reply).expect("one JSON message per line");
            if reply["id"] == json!(id) {
                return reply;
            }
            self.strays.push(reply);
        }
    }

    fn call(&mut self, tool: &str, args: Value) -> Value {
        self.ask("tools/call", json!({"name": tool, "arguments": args}))
    }

    /// Send one line, as a client sends it, and wait for nothing.
    fn send(&mut self, message: &Value) {
        writeln!(self.input, "{message}").unwrap();
        self.input.flush().unwrap();
    }

    /// Close the input, as a client does when it ends, and wait for the program to close the design and end.
    fn stop(self) {
        let Session {
            mut child, input, ..
        } = self;
        drop(input);
        let status = child.wait().unwrap();
        assert!(status.success(), "the program ended with {status}");
    }
}

/// The export document's links, as (type, from, to).
fn links(document: &Value) -> Vec<(String, String, String)> {
    document["edges"]
        .as_array()
        .expect("an export document lists its links")
        .iter()
        .map(|e| {
            let field = |name: &str| e[name].as_str().unwrap().to_string();
            (field("edge_type"), field("from_id"), field("to_id"))
        })
        .collect()
}

#[test]
fn a_client_writes_records_and_a_link_exports_and_finds_the_same_design_after_a_restart() {
    let folder = std::env::temp_dir().join(format!("flo2-core-over-stdio-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let place = folder.join(".flo2").join("graph");

    let mut session = Session::start(&folder);
    let listed = session.ask("tools/list", json!({}));
    let names: Vec<&str> = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "acknowledge_gaps",
            "add_artifact",
            "add_capability",
            "add_change_event",
            "add_component",
            "add_constraint",
            "add_decision",
            "add_epoch",
            "add_interface",
            "add_release",
            "add_requirement",
            "add_verification",
            "answer_question",
            "arrival_delta",
            "ask_question",
            "authored_by",
            "choices_in_doubt",
            "claim_region",
            "close_increment",
            "closure_report",
            "coverage_report",
            "create_edge",
            "create_edges",
            "create_node",
            "create_nodes",
            "delete_edge",
            "delete_node",
            "describe_schema",
            "design_identity",
            "detect_gaps",
            "draw_edges",
            "export_graph",
            "external_dependency",
            "find_tools",
            "gap_to_prompt",
            "genesis",
            "get_instructions",
            "get_node",
            "get_skill",
            "governed_by",
            "graph_report",
            "import_graph",
            "link_artifact",
            "loop_status",
            "mint_seat",
            "open_questions",
            "plan_epoch",
            "propagate_from",
            "realizes",
            "receive_from_design",
            "reconcile_artifacts",
            "reconcile_verification",
            "record_finding",
            "release_claim",
            "release_includes_all",
            "repair_report",
            "replace_text",
            "review_relations",
            "scan_nodes",
            "search_design",
            "send_to_design",
            "set_artifact_checksums",
            "set_capability_status",
            "set_closure_criterion",
            "set_decision_status",
            "set_interface_spec",
            "set_quality_target",
            "set_requirement_lineage",
            "set_requirement_status",
            "set_verification_status",
            "snapshot_before_change",
            "unclaimed_findings",
            "upstream_status",
            "what_next",
        ]
    );

    let before = session.call("get_node", json!({"id": "req:found-after-a-restart"}));
    assert_eq!(
        before["result"]["isError"], true,
        "a read before the first write: {before}"
    );
    assert!(!place.exists(), "a read made nothing");

    let added = session.call(
        "add_requirement",
        json!({
            "id": "req:found-after-a-restart",
            "name": "A requirement is found after a restart",
            "statement": "A requirement a coding agent writes is read back after the program restarts."
        }),
    );
    let receipt = &added["result"]["structuredContent"];
    assert_eq!(receipt["node_id"], "req:found-after-a-restart", "{added}");
    assert_eq!(receipt["properties"]["status"], "proposed");
    assert!(place.exists(), "the first write made the design");

    let read = session.call("get_node", json!({"id": "req:found-after-a-restart"}));
    let node = &read["result"]["structuredContent"]["node"];
    assert_eq!(node["node_type"], "Requirement");
    assert_eq!(node["discontinued"], false);
    let graph_id = node["graph_id"].clone();

    // A second record, and a link between the two. Its words read close to the first's, so since build 3 the
    // near-match check refuses it unless the call says the first was read and judged a different thing, as reflow2
    // 0.105.0's check does (detailed design 6, choice K2).
    let added = session.call(
        "add_requirement",
        json!({
            "id": "req:its-link-is-found-after-a-restart",
            "name": "Its link is found after a restart",
            "statement": "A link a coding agent draws is read back after the program restarts.",
            "distinct_from": ["req:found-after-a-restart"]
        }),
    );
    assert_eq!(
        added["result"]["structuredContent"]["node_id"], "req:its-link-is-found-after-a-restart",
        "{added}"
    );
    let drawn = session.call(
        "create_edge",
        json!({
            "edge_type": "DEPENDS_ON",
            "from_id": "req:its-link-is-found-after-a-restart",
            "to_id": "req:found-after-a-restart"
        }),
    );
    let receipt = &drawn["result"]["structuredContent"];
    assert_eq!(receipt["edge_type"], "DEPENDS_ON", "{drawn}");
    assert_eq!(receipt["graph_id"], graph_id);
    let read = session.call(
        "get_node",
        json!({"id": "req:its-link-is-found-after-a-restart"}),
    );
    assert_eq!(
        read["result"]["structuredContent"]["node"]["properties"]["name"],
        "Its link is found after a restart"
    );

    // The link read back from both of its ends, then the design exported to a file.
    for (id, direction, other) in [
        (
            "req:its-link-is-found-after-a-restart",
            "out",
            "req:found-after-a-restart",
        ),
        (
            "req:found-after-a-restart",
            "in",
            "req:its-link-is-found-after-a-restart",
        ),
    ] {
        let read = session.call("get_node", json!({"id": id, "include_edges": true}));
        let edges = &read["result"]["structuredContent"]["edges"];
        assert_eq!(edges["total"], 1, "{read}");
        assert_eq!(edges["items"][0]["edge_type"], "DEPENDS_ON", "{read}");
        assert_eq!(edges["items"][0]["direction"], direction, "{read}");
        assert_eq!(edges["items"][0]["other"]["node_id"], other, "{read}");
    }
    let document = session.call("export_graph", json!({}));
    let document = &document["result"]["structuredContent"];
    assert_eq!(document["graph_id"], graph_id);
    let written_links = [(
        "DEPENDS_ON".to_string(),
        "req:its-link-is-found-after-a-restart".to_string(),
        "req:found-after-a-restart".to_string(),
    )];
    assert_eq!(links(document), written_links);
    let exported = session.call("export_graph", json!({"path": "before-the-restart.json"}));
    let before_restart = &exported["result"]["structuredContent"];
    assert_eq!(before_restart["wrote"], "created", "{exported}");
    assert_eq!(
        (
            before_restart["nodes"].as_u64(),
            before_restart["edges"].as_u64()
        ),
        (Some(2), Some(1))
    );
    let hash_before = before_restart["content_hash"].clone();
    assert!(hash_before.is_string(), "{exported}");
    assert_eq!(document["content_hash"], hash_before);
    session.stop();

    // A new program process: the design is as it was left.
    let mut session = Session::start(&folder);
    let read = session.call("get_node", json!({"id": "req:found-after-a-restart"}));
    let node = &read["result"]["structuredContent"]["node"];
    assert_eq!(
        node["properties"]["statement"],
        "A requirement a coding agent writes is read back after the program restarts."
    );
    assert_eq!(node["graph_id"], graph_id, "the same design, by its id");
    let read = session.call(
        "get_node",
        json!({"id": "req:its-link-is-found-after-a-restart"}),
    );
    let node = &read["result"]["structuredContent"]["node"];
    assert_eq!(
        node["properties"]["statement"],
        "A link a coding agent draws is read back after the program restarts."
    );
    let exported = session.call("export_graph", json!({"path": "after-the-restart.json"}));
    let after_restart = &exported["result"]["structuredContent"];
    assert_eq!(after_restart["wrote"], "created", "{exported}");
    assert_eq!(
        after_restart["content_hash"], hash_before,
        "the export after the restart has the same content hash"
    );
    session.stop();

    // The two files say so too, and hold the link.
    let file = |name: &str| -> Value {
        serde_json::from_str(&std::fs::read_to_string(folder.join(name)).unwrap()).unwrap()
    };
    let (before_file, after_file) = (
        file("before-the-restart.json"),
        file("after-the-restart.json"),
    );
    assert_eq!(before_file["content_hash"], hash_before);
    assert_eq!(after_file["content_hash"], hash_before);
    assert_eq!(links(&after_file), written_links);

    let identity: Value = serde_json::from_str(
        &std::fs::read_to_string(folder.join(".flo2").join("graph.id.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(identity["graph_id"], graph_id);
    assert_eq!(identity["origin"], "minted");
    std::fs::remove_dir_all(&folder).unwrap();
}

/// Build 2 of 8 over the input and output: a design imported into an empty folder takes the file's id, a link is
/// drawn with `create_edge` and read back, the design is exported to a file, and all of it is found after a restart.
#[test]
fn a_client_imports_draws_a_link_and_exports_and_finds_it_after_a_restart() {
    let folder =
        std::env::temp_dir().join(format!("flo2-core-over-stdio-b2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();

    let mut session = Session::start(&folder);
    let imported = session.call(
        "import_graph",
        json!({"document": {"graph_id": "abcdabcdabcdabcd", "nodes": [
            {"node_type": "Requirement", "node_id": "req:a", "properties": {"name": "A", "statement": "S"}},
            {"node_type": "Decision", "node_id": "dec:a",
             "properties": {"name": "Drop A", "decision": "A goes", "status": "accepted"}}]}}),
    );
    let report = &imported["result"]["structuredContent"];
    assert_eq!(report["nodes_written"], 2, "{imported}");
    assert_eq!(report["adopted_identity"], "abcdabcdabcdabcd");
    assert_eq!(report["settled_without_approver"]["count"], 1, "{imported}");

    let drawn = session.call(
        "create_edge",
        json!({"edge_type": "OBSOLETES", "from_id": "dec:a", "to_id": "req:a"}),
    );
    assert_eq!(
        drawn["result"]["structuredContent"]["edge_type"], "OBSOLETES",
        "{drawn}"
    );
    let read = session.call("get_node", json!({"id": "req:a"}));
    assert_eq!(
        read["result"]["structuredContent"]["node"]["discontinued"],
        true
    );

    let refused = session.call(
        "create_edge",
        json!({"edge_type": "NO_SUCH", "from_id": "dec:a", "to_id": "req:a"}),
    );
    assert_eq!(refused["error"]["code"], -32602, "{refused}");
    assert!(
        refused["error"]["message"]
            .as_str()
            .unwrap()
            .starts_with("Unknown edge type: NO_SUCH\n\n")
    );

    let exported = session.call("export_graph", json!({"path": "design.json"}));
    let receipt = &exported["result"]["structuredContent"];
    assert_eq!(receipt["wrote"], "created", "{exported}");
    assert_eq!(
        (receipt["nodes"].as_u64(), receipt["edges"].as_u64()),
        (Some(2), Some(1))
    );
    session.stop();

    // The identity file followed the import; the design opens again and holds the link.
    let identity: Value = serde_json::from_str(
        &std::fs::read_to_string(folder.join(".flo2").join("graph.id.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(identity["graph_id"], "abcdabcdabcdabcd");
    assert_eq!(identity["origin"], "adopted");
    let mut session = Session::start(&folder);
    let read = session.call("get_node", json!({"id": "req:a"}));
    assert_eq!(
        read["result"]["structuredContent"]["node"]["discontinued"],
        true
    );
    assert_eq!(
        read["result"]["structuredContent"]["node"]["graph_id"],
        "abcdabcdabcdabcd"
    );
    let again = session.call(
        "export_graph",
        json!({"path": "design.json", "overwrite": true}),
    );
    assert_eq!(
        again["result"]["structuredContent"]["wrote"], "unchanged",
        "{again}"
    );
    session.stop();
    std::fs::remove_dir_all(&folder).unwrap();
}

/// Build 3 of 8 over the input and output: a record's links read with `get_node`, a bad `include_edges` refused
/// before it runs, a type listed with `scan_nodes`, and the vocabulary and one tool asked of `describe_schema`.
#[test]
fn a_client_reads_a_records_links_lists_a_type_and_asks_the_vocabulary() {
    let folder =
        std::env::temp_dir().join(format!("flo2-core-over-stdio-b3-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();

    let mut session = Session::start(&folder);
    let imported = session.call(
        "import_graph",
        json!({"document": {"graph_id": "bcdebcdebcdebcde", "nodes": [
            {"node_type": "Requirement", "node_id": "req:r", "properties": {"name": "R", "statement": "S"}},
            {"node_type": "Capability", "node_id": "cap:c",
             "properties": {"name": "An edge reader", "description": "Reads.", "status": "realized"}},
            {"node_type": "Component", "node_id": "cmp:e",
             "properties": {"name": "Engine", "purpose": "Runs.", "status": "planned"}}],
            "edges": [
            {"edge_type": "SATISFIES", "from_id": "cap:c", "to_id": "req:r",
             "properties": {"evidence": "the reader returns every edge"}},
            {"edge_type": "ALLOCATED_TO", "from_id": "cap:c", "to_id": "cmp:e", "properties": {}}]}}),
    );
    assert_eq!(
        imported["result"]["structuredContent"]["nodes_written"], 3,
        "{imported}"
    );

    let read = session.call(
        "get_node",
        json!({"id": "req:r", "include_edges": {"direction": "in"}}),
    );
    let reply = &read["result"]["structuredContent"];
    assert_eq!(reply["node"]["node_id"], "req:r", "{read}");
    let edge = &reply["edges"]["items"][0];
    assert_eq!(edge["edge_type"], "SATISFIES", "{read}");
    assert_eq!(edge["other"]["name"], "An edge reader");
    assert_eq!(
        edge["properties"]["evidence"],
        "the reader returns every edge"
    );

    // A filter that does not fit the published schema is refused before the handler runs, naming the fault.
    for (filter, words) in [
        (json!({"direction": "up"}), "both"),
        (json!({"edge_type": ["SATISFIES"]}), "edge_types"),
        (json!("yes"), "include_edges"),
    ] {
        let refused = session.call("get_node", json!({"id": "req:r", "include_edges": filter}));
        assert_eq!(refused["result"]["isError"], true, "{refused}");
        let text = refused["result"]["content"][0]["text"].as_str().unwrap();
        assert!(
            text.contains("was refused before it ran") && text.contains(words),
            "{text}"
        );
    }
    // An edge type the schema does not declare is refused by the handler, with the nearest name.
    let refused = session.call(
        "get_node",
        json!({"id": "req:r", "include_edges": {"edge_types": ["satisfies"]}}),
    );
    assert_eq!(refused["error"]["code"], -32602, "{refused}");
    assert!(
        refused["error"]["message"]
            .as_str()
            .unwrap()
            .contains("Did you mean SATISFIES?"),
        "{refused}"
    );

    let listed = session.call(
        "scan_nodes",
        json!({"node_type": "Component", "brief": true}),
    );
    let page = &listed["result"]["structuredContent"];
    assert_eq!(page["total"], 1, "{listed}");
    assert_eq!(
        page["items"][0]["built_reading"]["reads_as"], "built",
        "{listed}"
    );
    assert_eq!(page["items"][0]["discontinued"], false);

    let vocabulary = session.call("describe_schema", json!({}));
    let vocabulary = &vocabulary["result"]["structuredContent"];
    assert_eq!(vocabulary["node_types"].as_array().unwrap().len(), 28);
    assert_eq!(vocabulary["edge_types"].as_array().unwrap().len(), 71);
    let tool = session.call("describe_schema", json!({"tool": "scan_nodes"}));
    assert_eq!(
        tool["result"]["structuredContent"]["form"], "brief",
        "{tool}"
    );
    let mixed = session.call(
        "describe_schema",
        json!({"tool": "get_node", "node_type": "Requirement"}),
    );
    assert_eq!(mixed["error"]["code"], -32602, "{mixed}");
    session.stop();
    std::fs::remove_dir_all(&folder).unwrap();
}

/// Build 3 of 8 over the input and output, on a design set up by import: `search_design` finds a record by its
/// words with its linked records, and `add_requirement` refuses a near duplicate of an imported requirement in
/// reflow2's words, writes nothing, and lets it through once `distinct_from` names what was read.
#[test]
fn a_client_searches_the_design_and_is_refused_a_near_duplicate_until_it_names_what_it_read() {
    let folder = std::env::temp_dir().join(format!(
        "flo2-core-over-stdio-b3-search-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();

    let mut session = Session::start(&folder);
    let imported = session.call(
        "import_graph",
        json!({"document": {"graph_id": "cdefcdefcdefcdef", "nodes": [
            {"node_type": "Requirement", "node_id": "req:offline-sync", "properties": {
                "name": "The reading store heals a lost reading",
                "statement": "A lost reading heals itself because the outdoor unit sends cumulative totals \
                              rather than deltas, so a dropped packet costs nothing."}},
            {"node_type": "Capability", "node_id": "cap:totals", "properties": {
                "name": "Send cumulative totals", "description": "The unit sends running totals."}}],
            "edges": [
            {"edge_type": "DEPENDS_ON", "from_id": "cap:totals", "to_id": "req:offline-sync",
             "properties": {}}]}}),
    );
    assert_eq!(
        imported["result"]["structuredContent"]["nodes_written"], 2,
        "{imported}"
    );

    let found = session.call("search_design", json!({"query": "lost reading heals"}));
    let reply = &found["result"]["structuredContent"];
    assert_eq!(reply["hits"][0]["node_id"], "req:offline-sync", "{found}");
    assert_eq!(reply["limit"], 10);
    assert_eq!(reply["searched"], 2);
    assert_eq!(
        reply["hits"][0]["linked"],
        json!([{"node_id": "cap:totals", "relation": "DEPENDS_ON", "direction": "in"}]),
        "{found}"
    );

    let near = json!({
        "id": "req:cumulative-totals",
        "name": "Lost readings heal themselves",
        "statement": "The outdoor unit sends cumulative totals rather than deltas so that a lost reading \
                      heals itself and a dropped packet costs nothing."
    });
    let refused = session.call("add_requirement", near.clone());
    assert_eq!(refused["error"]["code"], -32602, "{refused}");
    let words = refused["error"]["message"].as_str().unwrap();
    assert!(
        words.starts_with(
            "The design already says something close to this, so `req:cumulative-totals` was NOT created."
        ) && words.contains("  req:offline-sync (Requirement) — The reading store heals a lost reading"),
        "{words}"
    );
    let absent = session.call(
        "scan_nodes",
        json!({"node_type": "Requirement", "brief": true}),
    );
    assert_eq!(
        absent["result"]["structuredContent"]["total"], 1,
        "{absent}"
    );

    let mut deliberate = near;
    deliberate["distinct_from"] = json!(["req:offline-sync"]);
    let added = session.call("add_requirement", deliberate);
    let receipt = &added["result"]["structuredContent"];
    assert_eq!(receipt["node_id"], "req:cumulative-totals", "{added}");
    assert_eq!(
        receipt["search_first"]["near_matches"][0]["node_id"], "req:offline-sync",
        "{added}"
    );
    session.stop();
    std::fs::remove_dir_all(&folder).unwrap();
}

/// Build 4 of 8 over the input and output: a write names who it is for in the call's metadata. One for a
/// contributor the design holds credits them with an author link; one for an id that is no contributor is refused
/// before any batch is opened, in reflow2's words in a reply marked as an error, and nothing is written.
#[test]
fn a_write_credits_the_contributor_it_is_for_and_one_for_nobody_known_is_refused() {
    let folder =
        std::env::temp_dir().join(format!("flo2-core-over-stdio-b4-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();

    let mut session = Session::start(&folder);
    let imported = session.call(
        "import_graph",
        json!({"document": {"graph_id": "b4b4b4b4b4b4b4b4", "nodes": [
            {"node_type": "Contributor", "node_id": "who:ann", "properties": {"name": "Ann"}}]}}),
    );
    assert_eq!(
        imported["result"]["structuredContent"]["nodes_written"], 1,
        "{imported}"
    );
    let write_for = |session: &mut Session, id: &str, who: &str| {
        session.ask(
            "tools/call",
            json!({"name": "add_requirement",
                   "arguments": {"id": id, "name": "A", "statement": "S"},
                   "_meta": {"reflow2/writes_for": who}}),
        )
    };

    let refused = write_for(&mut session, "req:b", "who:nobody");
    assert_eq!(refused["result"]["isError"], true, "{refused}");
    let words = refused["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        words.starts_with(
            "This call writes for 'who:nobody', and nothing was written: Validation error on \
             Contributor.contributor_id: "
        ),
        "{words}"
    );

    let written = write_for(&mut session, "req:a", "who:ann");
    assert_ne!(written["result"]["isError"], true, "{written}");
    let exported = session.call("export_graph", json!({"path": "credited.json"}));
    assert_eq!(
        exported["result"]["structuredContent"]["wrote"], "created",
        "{exported}"
    );
    session.stop();

    let document: Value =
        serde_json::from_str(&std::fs::read_to_string(folder.join("credited.json")).unwrap())
            .unwrap();
    let ids: Vec<&str> = document["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["node_id"].as_str().unwrap())
        .collect();
    assert!(ids.contains(&"req:a") && !ids.contains(&"req:b"), "{ids:?}");
    assert_eq!(
        links(&document),
        [(
            "AUTHORED_BY".to_string(),
            "req:a".to_string(),
            "who:ann".to_string()
        )]
    );
    std::fs::remove_dir_all(&folder).unwrap();
}

/// The second step after build 5, over the input and output: `plan_epoch` is listed with the argument flo2-core
/// adds (interface 10, section 11); one call plans an increment and gives its steps, each is scheduled for it and
/// what each needs first is drawn, and the receipt carries the increment's plan whole; a call with a step that
/// names nothing is refused and writes nothing; the same call sent again writes nothing; and the plan is found
/// after a restart.
#[test]
fn a_client_plans_an_increment_with_its_steps_and_finds_the_plan_after_a_restart() {
    let folder =
        std::env::temp_dir().join(format!("flo2-core-over-stdio-steps-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();

    let mut session = Session::start(&folder);
    let listed = session.ask("tools/list", json!({}));
    let entry = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "plan_epoch")
        .expect("plan_epoch is listed")
        .clone();
    let steps = &entry["inputSchema"]["properties"]["steps"];
    assert!(
        steps["description"].as_str().is_some_and(
            |words| words.ends_with("flo2-core's own: reflow2 0.105.0 does not take it.")
        ),
        "{steps}"
    );
    assert_eq!(steps["items"]["required"], json!(["item_id"]));
    assert_eq!(entry["inputSchema"]["required"], json!(["id"]));

    let imported = session.call(
        "import_graph",
        json!({"document": {"graph_id": "abababababababab", "nodes": [
            {"node_type": "Capability", "node_id": "cap:store-opens", "properties": {
                "name": "The store opens", "description": "A store is opened in a folder."}},
            {"node_type": "Capability", "node_id": "cap:record-is-written", "properties": {
                "name": "A record is written", "description": "One record goes into the open store."}},
            {"node_type": "Requirement", "node_id": "req:nothing-is-lost", "properties": {
                "name": "Nothing is lost", "statement": "What was written is there after a restart."}}],
            "edges": []}}),
    );
    assert_eq!(
        imported["result"]["structuredContent"]["nodes_written"], 3,
        "{imported}"
    );

    let planned = json!({
        "id": "epoch:first-write",
        "name": "A first write",
        "epoch_type": "milestone",
        "sequence": 30,
        "steps": [
            {"item_id": "cap:store-opens"},
            {"item_id": "cap:record-is-written", "needs": ["cap:store-opens"], "modality": "required"},
            {"item_id": "req:nothing-is-lost", "needs": ["cap:record-is-written"]}
        ]
    });
    let answered = session.call("plan_epoch", planned.clone());
    let receipt = &answered["result"]["structuredContent"];
    assert_eq!(receipt["node_id"], "epoch:first-write", "{answered}");
    assert_eq!(receipt["properties"]["status"], "planned");
    assert_eq!(
        receipt["plan"],
        json!({
            "scheduled": [
                {"item_id": "cap:store-opens", "item_type": "Capability", "modality": "expected",
                 "already_scheduled": false},
                {"item_id": "cap:record-is-written", "item_type": "Capability", "modality": "required",
                 "already_scheduled": false},
                {"item_id": "req:nothing-is-lost", "item_type": "Requirement", "modality": "expected",
                 "already_scheduled": false}
            ],
            "needs": [
                {"item_id": "cap:record-is-written", "needed_id": "cap:store-opens", "already_drawn": false},
                {"item_id": "req:nothing-is-lost", "needed_id": "cap:record-is-written", "already_drawn": false}
            ],
            "items": 3,
            "critical_path": ["cap:store-opens", "cap:record-is-written", "req:nothing-is-lost"]
        }),
        "the receipt leaves the plan whole: {answered}"
    );

    // What the call wrote, read back: the three claims on the increment, and a step's two links.
    let read = session.call(
        "get_node",
        json!({"id": "epoch:first-write", "include_edges": true}),
    );
    let edges = &read["result"]["structuredContent"]["edges"];
    assert_eq!(edges["total"], 3, "{read}");
    assert!(
        edges["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|e| e["edge_type"] == "SCHEDULED_FOR" && e["direction"] == "in"),
        "{read}"
    );
    let the_plan = [
        ("DEPENDS_ON", "cap:record-is-written", "cap:store-opens"),
        ("DEPENDS_ON", "req:nothing-is-lost", "cap:record-is-written"),
        (
            "SCHEDULED_FOR",
            "cap:record-is-written",
            "epoch:first-write",
        ),
        ("SCHEDULED_FOR", "cap:store-opens", "epoch:first-write"),
        ("SCHEDULED_FOR", "req:nothing-is-lost", "epoch:first-write"),
    ]
    .map(|(t, from, to)| (t.to_string(), from.to_string(), to.to_string()));
    let sorted = |document: &Value| {
        let mut found = links(document);
        found.sort();
        found
    };
    let document = session.call("export_graph", json!({}));
    assert_eq!(sorted(&document["result"]["structuredContent"]), the_plan);
    let hash = document["result"]["structuredContent"]["content_hash"].clone();
    assert!(hash.is_string(), "{document}");

    // A step that names nothing: the call is refused whole, the other steps and the epoch's new name included.
    let mut wrong = planned.clone();
    wrong["name"] = json!("Renamed by a call that is refused");
    wrong["steps"]
        .as_array_mut()
        .unwrap()
        .push(json!({"item_id": "cap:nobody-made-it", "needs": ["cap:store-opens"]}));
    let refused = session.call("plan_epoch", wrong);
    assert_eq!(refused["error"]["code"], -32602, "{refused}");
    assert_eq!(
        refused["error"]["message"],
        "Validation error on DesignEpoch.steps: the steps given for 'epoch:first-write' were not scheduled, and \
         nothing was written, the increment's own fields included: 'cap:nobody-made-it' names no record of this \
         design; a step is a record that is already there, so make it with its own tool first, or check the id."
    );
    // A step that does not fit the argument's published description is refused before the call runs.
    let mut unfit = planned.clone();
    unfit["steps"][0]["modality"] = json!("achieved");
    let refused = session.call("plan_epoch", unfit);
    assert_eq!(refused["result"]["isError"], true, "{refused}");
    let words = refused["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        words.starts_with(
            "`plan_epoch` was refused before it ran: its arguments do not fit its published input schema, so \
             nothing was read or written. 1 problem"
        ) && words.contains(
            "`steps[0].modality`: expected one of `expected`, `required`, or null; got the string \"achieved\"."
        ),
        "{refused}"
    );
    let document = session.call("export_graph", json!({}));
    assert_eq!(
        document["result"]["structuredContent"]["content_hash"], hash,
        "a refused call wrote nothing"
    );

    // The same call again: each step and need was there, and nothing is written.
    let again = session.call("plan_epoch", planned);
    let plan = &again["result"]["structuredContent"]["plan"];
    assert!(
        plan["scheduled"]
            .as_array()
            .unwrap()
            .iter()
            .all(|s| s["already_scheduled"] == true)
            && plan["needs"]
                .as_array()
                .unwrap()
                .iter()
                .all(|n| n["already_drawn"] == true),
        "{again}"
    );
    assert_eq!(plan["items"], 3);
    assert_eq!(
        plan["critical_path"],
        json!([
            "cap:store-opens",
            "cap:record-is-written",
            "req:nothing-is-lost"
        ])
    );
    let document = session.call("export_graph", json!({}));
    assert_eq!(
        document["result"]["structuredContent"]["content_hash"], hash,
        "the same call again wrote nothing"
    );
    session.stop();

    // A new program process: the plan is as it was left, and a call with no steps says what the increment holds.
    let mut session = Session::start(&folder);
    let document = session.call("export_graph", json!({}));
    assert_eq!(
        document["result"]["structuredContent"]["content_hash"],
        hash
    );
    assert_eq!(sorted(&document["result"]["structuredContent"]), the_plan);
    let bare = session.call("plan_epoch", json!({"id": "epoch:first-write"}));
    let plan = &bare["result"]["structuredContent"]["plan"];
    assert_eq!(plan["scheduled"], json!([]), "{bare}");
    assert_eq!(plan["needs"], json!([]));
    assert_eq!(plan["items"], 3);
    assert_eq!(
        plan["critical_path"],
        json!([
            "cap:store-opens",
            "cap:record-is-written",
            "req:nothing-is-lost"
        ])
    );
    session.stop();
    std::fs::remove_dir_all(&folder).unwrap();
}

/// Interface 10, section 11, and interface 9, section 2: over the program's input and output, every write's reply
/// says which increment is current and whether the write touched it; the third write in a row outside every open
/// increment is asked, once; `working_on` holds for the connection's later writes; and a new connection starts
/// from the increment the design works out, with nothing counted.
#[test]
fn a_client_is_told_the_current_increment_on_every_write_and_is_asked_once() {
    let folder = std::env::temp_dir().join(format!(
        "flo2-core-over-stdio-increment-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let apart = [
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
    ];
    let outside = |session: &mut Session, n: usize, working_on: Option<&str>| -> Value {
        let (id, name, statement) = apart[n];
        let mut arguments = json!({"id": id, "name": name, "statement": statement});
        if let Some(said) = working_on {
            arguments["working_on"] = json!(said);
        }
        let reply = session.call("add_requirement", arguments);
        assert_ne!(reply["result"]["isError"], true, "{reply}");
        reply["result"]["structuredContent"].clone()
    };

    let mut session = Session::start(&folder);
    // The list a client is sent shows the argument on a tool that writes, and on none that reads.
    let listed = session.ask("tools/list", json!({}));
    let shows = |tool: &str| -> bool {
        listed["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"] == tool)
            .unwrap_or_else(|| panic!("{tool} is listed"))["inputSchema"]["properties"]
            .get("working_on")
            .is_some()
    };
    assert!(shows("add_requirement") && shows("plan_epoch") && shows("import_graph"));
    assert!(!shows("get_node") && !shows("loop_status"));

    // A design with no increment: a write's reply holds no `increment`.
    let first = session.call(
        "add_requirement",
        json!({"id": "req:scheduled", "name": "A letter is stamped",
               "statement": "Every letter leaves the office with a stamp."}),
    );
    assert_ne!(first["result"]["isError"], true, "{first}");
    assert!(
        first["result"]["structuredContent"]
            .get("increment")
            .is_none(),
        "{first}"
    );
    // The increment is planned with one step: from here every write's reply holds the field.
    let planned = session.call(
        "plan_epoch",
        json!({"id": "epoch:one", "name": "The first increment", "epoch_type": "milestone", "sequence": 10,
               "steps": [{"item_id": "req:scheduled"}]}),
    );
    let current =
        json!({"epoch_id": "epoch:one", "name": "The first increment", "by": "worked_out"});
    let with = |touched: bool| -> Value {
        let mut field = current.clone();
        field["touched"] = json!(touched);
        field
    };
    assert_eq!(
        planned["result"]["structuredContent"]["increment"],
        with(true),
        "{planned}"
    );
    assert_eq!(outside(&mut session, 0, None)["increment"], with(false));
    assert_eq!(outside(&mut session, 1, None)["increment"], with(false));
    // A read between them holds no field and is not counted.
    let read = session.call("get_node", json!({"id": "epoch:one"}));
    assert!(
        read["result"]["structuredContent"]
            .get("increment")
            .is_none(),
        "{read}"
    );
    // The third write outside is asked, in one sentence that names the increment and four served tools.
    let third = outside(&mut session, 2, None);
    let ask = third["increment"]["ask"]
        .as_str()
        .unwrap_or_else(|| panic!("the third write is asked: {third}"));
    assert!(ask.starts_with("The last three writes touched no open increment:"));
    assert!(ask.contains("'epoch:one'") && ask.contains("close_increment"));
    // The fourth is not asked again.
    assert_eq!(outside(&mut session, 3, None)["increment"], with(false));

    // A second increment, and the session says it is working on that one: it holds for the later writes of this
    // connection.
    let second = session.call(
        "plan_epoch",
        json!({"id": "epoch:two", "name": "The second increment", "epoch_type": "milestone", "sequence": 20}),
    );
    assert_eq!(
        second["result"]["structuredContent"]["increment"]["also_touched"],
        json!(["epoch:two"]),
        "{second}"
    );
    let said = json!({"epoch_id": "epoch:two", "name": "The second increment", "by": "session",
                      "touched": false});
    assert_eq!(
        outside(&mut session, 4, Some("epoch:two"))["increment"],
        said
    );
    let reworded = session.call(
        "replace_text",
        json!({"node_id": "req:a-door-locks", "field": "statement", "new": "The front door locks itself."}),
    );
    assert_eq!(
        reworded["result"]["structuredContent"]["increment"], said,
        "{reworded}"
    );
    session.stop();

    // A new connection: what the last one said is gone, and nothing is counted from before.
    let mut session = Session::start(&folder);
    assert_eq!(outside(&mut session, 5, None)["increment"], with(false));
    session.stop();
    std::fs::remove_dir_all(&folder).unwrap();
}

/// A small design, with records and a link, for the checks below.
fn a_small_design() -> Value {
    json!({"graph_id": "5555555555555555", "nodes": [
        {"node_type": "Requirement", "node_id": "req:the-pump-starts",
         "properties": {"name": "The pump starts", "statement": "The pump starts within two seconds."}},
        {"node_type": "Requirement", "node_id": "req:the-tank-fills",
         "properties": {"name": "The tank fills", "statement": "The tank fills within an hour."}},
        {"node_type": "Capability", "node_id": "cap:pumping",
         "properties": {"name": "Pumping", "description": "Moves water from the well to the tank."}},
        {"node_type": "Decision", "node_id": "dec:one-pump",
         "properties": {"name": "One pump", "decision": "One pump serves the tank.", "status": "proposed"}}],
     "edges": [{"edge_type": "SATISFIES", "from_id": "cap:pumping", "to_id": "req:the-pump-starts"}]})
}

/// The reads the checks below make, each with its arguments.
fn the_reads() -> Vec<(&'static str, Value)> {
    vec![
        ("get_node", json!({"id": "req:the-pump-starts"})),
        ("scan_nodes", json!({"node_type": "Requirement"})),
        ("search_design", json!({"query": "pump"})),
        ("describe_schema", json!({"tool": "add_requirement"})),
        ("detect_gaps", json!({})),
        ("what_next", json!({})),
        ("get_instructions", json!({})),
        ("get_skill", json!({"name": "genesis"})),
        ("find_tools", json!({"query": "record a requirement"})),
        ("graph_report", json!({})),
        ("loop_status", json!({})),
    ]
}

/// Three writes, made the same way on each design that needs them.
fn the_first_writes(session: &mut Session) {
    let imported = session.call("import_graph", json!({"document": a_small_design()}));
    assert_ne!(imported["result"]["isError"], true, "{imported}");
    for (id, name, statement) in [
        (
            "req:a-valve-closes",
            "A valve closes",
            "The valve closes within a second of a stop.",
        ),
        (
            "req:a-float-switch-trips",
            "A float switch trips",
            "The float switch trips when the tank is full.",
        ),
    ] {
        let added = session.call(
            "add_requirement",
            json!({"id": id, "name": name, "statement": statement}),
        );
        assert_ne!(added["result"]["isError"], true, "{added}");
    }
}

/// A reply as it is compared: each time a record was written becomes `<time>`, and each folder `<folder>`, for two
/// designs written the same way were written at different moments in different folders; and the time a call took
/// to answer (`elapsed_ms`, in `loop_status`' `time_budget`) becomes `<duration>`, for it is measured, not said.
fn as_compared(reply: &Value, folders: &[&Path]) -> Value {
    fn walk(v: &mut Value, folders: &[String]) {
        match v {
            Value::String(s) => {
                let b = s.as_bytes();
                let is_time = b.len() >= 19
                    && b[4] == b'-'
                    && b[7] == b'-'
                    && b[10] == b'T'
                    && b[13] == b':'
                    && b[..4].iter().all(u8::is_ascii_digit);
                if is_time {
                    *s = "<time>".into();
                } else {
                    for folder in folders {
                        *s = s.replace(folder.as_str(), "<folder>");
                    }
                }
            }
            Value::Array(items) => items.iter_mut().for_each(|i| walk(i, folders)),
            Value::Object(map) => {
                for (key, value) in map.iter_mut() {
                    if key == "elapsed_ms" {
                        *value = Value::String("<duration>".into());
                    } else {
                        walk(value, folders);
                    }
                }
            }
            _ => {}
        }
    }
    let mut reply = reply.clone();
    if let Some(map) = reply.as_object_mut() {
        map.remove("id");
    }
    let folders: Vec<String> = folders.iter().map(|f| f.display().to_string()).collect();
    walk(&mut reply, &folders);
    reply
}

/// Interface 9, section 8: the same tool call gives the same reply on a connection that has made a hundred calls
/// and on a new one, apart from the counts. Over the program's input and output, through the holder, on two designs
/// written the same way: on one, a connection makes a hundred calls (an import, two writes and the reads below in
/// turn), then each read and a write; on the other, the same import and writes are made over a connection that then
/// closes, and a new connection makes the same reads and the same write. Every reply is the same, the times the
/// records were written, the folders and the time `loop_status` took set aside, except `loop_status`' `session`
/// block, which holds the counts: over a hundred calls on the one connection, and the ten reads before it on the
/// other. Neither design has an open increment, so no write's reply holds `increment` and `what_next` holds no
/// `current_increment`.
#[test]
fn the_same_call_gives_the_same_reply_after_a_hundred_calls_as_on_a_new_connection() {
    let base = std::env::temp_dir().join(format!("flo2-core-over-stdio-d2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    // Both project folders have one name, which a design is labelled by.
    let (one, other) = (base.join("1").join("pump"), base.join("2").join("pump"));
    std::fs::create_dir_all(&one).unwrap();
    std::fs::create_dir_all(&other).unwrap();
    let write = json!({"id": "req:a-gauge-reads-level", "name": "A gauge reads the level",
                       "statement": "The gauge shows the water level to the nearest centimetre."});

    // A hundred calls on one connection: the import and two writes, then the reads in turn.
    let mut long = Session::start(&one);
    the_first_writes(&mut long);
    let reads = the_reads();
    for n in 3..100 {
        let (tool, args) = &reads[n % reads.len()];
        let reply = long.call(tool, args.clone());
        assert!(reply.get("result").is_some(), "call {n}, {tool}: {reply}");
        assert_ne!(
            reply["result"]["isError"], true,
            "call {n}, {tool}: {reply}"
        );
    }
    let mut after_a_hundred: Vec<Value> = reads
        .iter()
        .map(|(tool, args)| long.call(tool, args.clone()))
        .collect();
    after_a_hundred.push(long.call("add_requirement", write.clone()));
    long.stop();

    // The same design on the other folder, written over a connection that has closed; then a new connection.
    let mut first = Session::start(&other);
    the_first_writes(&mut first);
    first.stop();
    let mut new = Session::start(&other);
    let mut on_a_new_one: Vec<Value> = reads
        .iter()
        .map(|(tool, args)| new.call(tool, args.clone()))
        .collect();
    on_a_new_one.push(new.call("add_requirement", write));
    new.stop();

    let folders = [one.as_path(), other.as_path()];
    let called: Vec<&str> = reads
        .iter()
        .map(|(tool, _)| *tool)
        .chain(["add_requirement"])
        .collect();
    for ((tool, after), new) in called.iter().zip(&after_a_hundred).zip(&on_a_new_one) {
        assert!(after.get("result").is_some(), "{tool}: {after}");
        assert_ne!(after["result"]["isError"], true, "{tool}: {after}");
        let (mut after, mut new) = (as_compared(after, &folders), as_compared(new, &folders));
        if *tool == "loop_status" {
            let counted = |reply: &mut Value| -> Value {
                reply["result"]["structuredContent"]
                    .as_object_mut()
                    .and_then(|m| m.remove("session"))
                    .expect("loop_status says the session's counts")
            };
            let (long_counts, new_counts) = (counted(&mut after), counted(&mut new));
            assert!(
                long_counts["reads"].as_u64() >= Some(97) && long_counts["writes"] == 3,
                "{long_counts}"
            );
            assert_eq!(new_counts["reads"], 10, "{new_counts}");
            assert_eq!(new_counts["writes"], 0, "{new_counts}");
        }
        assert_eq!(
            after, new,
            "{tool}: the reply after a hundred calls, and on a new connection"
        );
    }
    let _ = std::fs::remove_dir_all(&base);
}

/// Interface 10, sections 3, 8 and 9: the reply has one shape for every client, whatever name it gives in
/// `initialize`. reflow2 0.105.0 shapes the text beside a reply's data by that name: one sentence for `claude-code`,
/// the data again as text for a name starting `grok` and for any name it has not measured, and no text at all for a
/// name holding `opencode`. Here four sessions on one design, each giving one of those names, make the same calls in
/// the same order, and are answered alike, the time `loop_status` took set aside, the opening and the tool list
/// too; and every reply with data carries one sentence of text beside it, never the data again and never nothing.
#[test]
fn the_reply_has_one_shape_whatever_name_the_client_gives() {
    let folder =
        std::env::temp_dir().join(format!("flo2-core-over-stdio-e5-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let mut first = Session::start(&folder);
    the_first_writes(&mut first);
    first.stop();

    let mut calls = the_reads();
    calls.push((
        "create_nodes",
        json!({"check_only": true, "nodes": [
            {"node_type": "Actor", "id": "act:an-operator", "props": {"name": "An operator"}}]}),
    ));
    let mut answered: Vec<(&str, Vec<Value>)> = Vec::new();
    for client in [
        "claude-code",
        "grok-shell-flo2-core",
        "opencode",
        "a-client-nobody-has-measured",
    ] {
        let mut session = Session::start_as(&folder, client);
        let mut replies = vec![as_compared(&session.opened, &[]), {
            let listed = session.ask("tools/list", json!({}));
            as_compared(&listed, &[])
        }];
        for (tool, args) in &calls {
            let reply = session.call(tool, args.clone());
            assert_ne!(
                reply["result"]["isError"], true,
                "{client}, {tool}: {reply}"
            );
            let result = &reply["result"];
            if let Some(data) = result.get("structuredContent") {
                let content = result["content"]
                    .as_array()
                    .expect("a reply carries content");
                assert_eq!(content.len(), 1, "{client}, {tool}: one block of text");
                let text = content[0]["text"].as_str().unwrap_or_default();
                assert!(!text.is_empty(), "{client}, {tool}: the text is not empty");
                assert_ne!(
                    serde_json::from_str::<Value>(text).ok().as_ref(),
                    Some(data),
                    "{client}, {tool}: the text is not the data again"
                );
            }
            replies.push(as_compared(&reply, &[]));
        }
        session.stop();
        answered.push((client, replies));
    }
    let (first_client, first_replies) = &answered[0];
    for (client, replies) in &answered[1..] {
        for (n, (one, other)) in first_replies.iter().zip(replies).enumerate() {
            assert_eq!(
                one, other,
                "message {n}: {first_client} and {client} are answered alike"
            );
        }
    }
    let _ = std::fs::remove_dir_all(&folder);
}

/// Interface 9, section 8, and rule 7: a call the client cancels writes nothing. Over the program's input and
/// output, through the holder, a client sends a write of two thousand records and, on the same line's heels, its
/// cancellation. rmcp cancels the call, `host` raises the call's stop signal, and `callpath` discards its batch:
/// none of the records is written, no answer to the cancelled call is sent, and the session goes on. Without the
/// stop signal the write would commit, its answer dropped by rmcp. That a stopped call stops reading is held with
/// the read counter in `the_stages.rs`.
#[test]
fn a_write_the_client_cancels_writes_nothing() {
    let folder =
        std::env::temp_dir().join(format!("flo2-core-over-stdio-d4-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let mut session = Session::start(&folder);
    the_first_writes(&mut session);

    let nodes: Vec<Value> = (0..2_000)
        .map(|i| {
            json!({"node_type": "Actor", "id": format!("act:a{i:04}"),
                   "props": {"name": format!("Actor {i:04}")}})
        })
        .collect();
    let cancelled_id = 9_000;
    session.send(
        &json!({"jsonrpc": "2.0", "id": cancelled_id, "method": "tools/call",
                         "params": {"name": "create_nodes", "arguments": {"nodes": nodes.clone()}}}),
    );
    session.tell(
        "notifications/cancelled",
        json!({"requestId": cancelled_id, "reason": "the client gave up"}),
    );

    // The session goes on, and none of the records is there.
    for id in ["act:a0000", "act:a1999"] {
        let read = session.call("get_node", json!({"id": id}));
        assert!(
            read["result"]["structuredContent"]["node"].is_null()
                && read["result"]["structuredContent"]["empty_because"].is_string(),
            "{id} was not written: {read}"
        );
    }
    let listed = session.call("scan_nodes", json!({"node_type": "Actor", "brief": true}));
    assert_eq!(
        listed["result"]["structuredContent"]["total"], 0,
        "no actor was written: {listed}"
    );
    let read = session.call("get_node", json!({"id": "req:a-valve-closes"}));
    assert_eq!(
        read["result"]["structuredContent"]["node"]["node_id"], "req:a-valve-closes",
        "{read}"
    );
    assert!(
        session
            .strays
            .iter()
            .all(|m| m["id"] != json!(cancelled_id)),
        "no answer to the cancelled call was sent: {:?}",
        session.strays
    );
    // The same write, not cancelled, writes every record: it was the cancellation that wrote nothing.
    let written = session.call("create_nodes", json!({"nodes": nodes}));
    assert_ne!(written["result"]["isError"], true, "{written}");
    assert!(written.get("result").is_some(), "{written}");
    let listed = session.call("scan_nodes", json!({"node_type": "Actor", "brief": true}));
    assert_eq!(
        listed["result"]["structuredContent"]["total"], 2_000,
        "{listed}"
    );
    session.stop();
    let _ = std::fs::remove_dir_all(&folder);
}
