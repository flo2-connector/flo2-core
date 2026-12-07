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
}

impl Session {
    fn start(folder: &Path) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_flo2-core"))
            .current_dir(folder)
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
        };
        let opened = session.ask(
            "initialize",
            json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "over-stdio-test", "version": "1"}
            }),
        );
        assert_eq!(opened["result"]["serverInfo"]["name"], "flo2-core");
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
        }
    }

    fn call(&mut self, tool: &str, args: Value) -> Value {
        self.ask("tools/call", json!({"name": tool, "arguments": args}))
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
            "add_requirement",
            "create_edge",
            "export_graph",
            "get_node",
            "import_graph"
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

    // A second record, and a link between the two.
    let added = session.call(
        "add_requirement",
        json!({
            "id": "req:its-link-is-found-after-a-restart",
            "name": "Its link is found after a restart",
            "statement": "A link a coding agent draws is read back after the program restarts."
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

    // The link read back (get_node gives a record's links from build 3), then the design exported to a file.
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
