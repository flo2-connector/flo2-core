//! Build 1 of 8, shown working: over the program's input and output, a client adds one requirement to a new design,
//! reads it back, and finds it still there after the program restarts. The program is started as a coding agent's
//! client starts it, on the default place in an empty folder, so the first write makes the design (choice R2).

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

#[test]
fn a_client_adds_a_requirement_reads_it_back_and_finds_it_after_a_restart() {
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
    session.stop();

    let mut session = Session::start(&folder);
    let read = session.call("get_node", json!({"id": "req:found-after-a-restart"}));
    let node = &read["result"]["structuredContent"]["node"];
    assert_eq!(
        node["properties"]["statement"],
        "A requirement a coding agent writes is read back after the program restarts."
    );
    assert_eq!(node["graph_id"], graph_id, "the same design, by its id");
    session.stop();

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
