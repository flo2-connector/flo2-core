//! Build 2 of 8, shown working: the shell's `--import FILE` (and `-`) runs `import_graph` through `callpath`, and
//! `export_graph` from the shell gives the same design back (detailed design 13, choice R8; interface 11).

#![cfg(feature = "rocksdb")]

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

fn folder(name: &str) -> PathBuf {
    let f = std::env::temp_dir().join(format!(
        "flo2-core-shell-import-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&f);
    std::fs::create_dir_all(&f).unwrap();
    f
}

fn program(folder: &Path, args: &[&str], input: Option<&str>) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_flo2-core"))
        .current_dir(folder)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    if let Some(input) = input {
        stdin.write_all(input.as_bytes()).unwrap();
    }
    drop(stdin);
    child.wait_with_output().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

const DOCUMENT: &str = r#"{"graph_id":"abcdabcdabcdabcd","nodes":[
  {"node_type":"Requirement","node_id":"req:a","properties":{"name":"A","statement":"S"}},
  {"node_type":"Capability","node_id":"cap:a","properties":{"name":"C","description":"D"}}],
 "edges":[{"edge_type":"SATISFIES","from_id":"cap:a","to_id":"req:a"},
  {"edge_type":"SATISFIES","from_id":"cap:a","to_id":"req:gone"}]}"#;

#[test]
fn a_file_is_imported_from_the_shell_and_exported_back() {
    let f = folder("file");
    std::fs::write(f.join("d.json"), DOCUMENT).unwrap();
    let out = program(&f, &["--import", "d.json"], None);
    let said = text(&out.stderr);
    assert!(out.status.success(), "{said}");
    assert!(out.stdout.is_empty(), "nothing on the output");
    assert!(said.contains("flo2-core: this store was empty, so it takes the imported design's name (abcdabcdabcdabcd)\n"), "{said}");
    assert!(
        said.contains("flo2-core: imported 2 node(s) and 1 edge(s) into ./.flo2/graph\n"),
        "{said}"
    );
    assert!(
        said.contains("flo2-core: this import materialised 6 value(s) the document did not state"),
        "{said}"
    );
    assert!(
        said.contains(
            "flo2-core: 1 edge(s) had endpoints not in the document and not already in the graph, so they were not \
             written:\n  SATISFIES cap:a -> req:gone (endpoint not in the document or the graph)\n"
        ),
        "{said}"
    );
    let out = program(
        &f,
        &[
            "--call",
            "export_graph",
            "--args",
            r#"{"path":"back.json"}"#,
        ],
        None,
    );
    assert!(out.status.success(), "{}", text(&out.stderr));
    let receipt: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(receipt["wrote"], "created");
    assert_eq!(receipt["nodes"], 2);
    let back: Value =
        serde_json::from_str(&std::fs::read_to_string(f.join("back.json")).unwrap()).unwrap();
    assert_eq!(back["graph_id"], "abcdabcdabcdabcd");
    assert_eq!(back["content_hash"], receipt["content_hash"]);

    // The export, imported from the input into another folder, comes back with the same hash.
    let g = folder("input");
    let exported = std::fs::read_to_string(f.join("back.json")).unwrap();
    let out = program(&g, &["--import", "-"], Some(&exported));
    assert!(out.status.success(), "{}", text(&out.stderr));
    let out = program(&g, &["--call", "export_graph"], None);
    let again: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(again["content_hash"], back["content_hash"]);
    let _ = std::fs::remove_dir_all(&f);
    let _ = std::fs::remove_dir_all(&g);
}

/// What the import took out of the file's words, and what it kept of the ones it replaced, are said on the error stream
/// with where, as reflow2's lines on the rest are.
#[test]
fn an_import_from_the_shell_says_what_it_took_out_and_where_the_words_it_replaced_are_kept() {
    let f = folder("kept");
    for (statement, says) in [
        (
            "The\u{200B} lid shuts.",
            "flo2-core: Hidden characters were removed before this was stored: 1 hidden formatting character(s).",
        ),
        (
            "The lid is oak.",
            "flo2-core: This import REPLACED content on 1 node(s) the design already held",
        ),
    ] {
        let document = json!({"nodes": [{"node_type": "Requirement", "node_id": "req:a",
            "properties": {"name": "A", "statement": statement}}]});
        std::fs::write(f.join("d.json"), document.to_string()).unwrap();
        let out = program(&f, &["--import", "d.json"], None);
        let said = text(&out.stderr);
        assert!(out.status.success() && said.contains(says), "{said}");
        let place = match statement.contains('\u{200B}') {
            true => "\n  node req:a.statement\n",
            false => "\n  req:a: snap:epoch:preserved-on-write:req:a\n",
        };
        assert!(said.contains(place), "{said}");
    }
    let _ = std::fs::remove_dir_all(&f);
}

#[test]
fn a_refused_import_from_the_shell_writes_nothing_and_says_why() {
    let f = folder("refused");
    let faulty = json!({"nodes": [
        {"node_type": "Requirement", "node_id": "req:a", "properties": {"name": "A", "statement": "S"}},
        {"node_type": "Requirement", "node_id": "req:b", "properties": {"name": "B", "statement": "S"}}],
        "edges": [{"edge_type": "NO_SUCH_EDGE", "from_id": "req:a", "to_id": "req:b"}]});
    std::fs::write(f.join("d.json"), faulty.to_string()).unwrap();
    let out = program(&f, &["--import", "d.json"], None);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        text(&out.stderr),
        "Error: failed to import the design\n\nCaused by:\n    Validation error on GraphExport.nodes/edges: 1 item(s) \
         in this document are invalid, and NOTHING was written — the import is all-or-nothing. Every one is \
         listed so you can fix them in one edit rather than learning them one import at a time:\n      - edges[0] \
         NO_SUCH_EDGE req:a -> req:b: Unknown edge type: NO_SUCH_EDGE\n"
    );
    let out = program(
        &f,
        &["--call", "get_node", "--args", r#"{"id":"req:a"}"#],
        None,
    );
    let reply: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(reply["node"].is_null(), "{reply}");
    let _ = std::fs::remove_dir_all(&f);
}

/// As reflow2's `a_guessed_update_tool_is_pointed_at_the_revise_path_through_the_door` holds: a tool name nothing serves
/// is refused from the shell with how a record is changed, and no design is made for it.
#[test]
fn a_guessed_name_is_told_from_the_shell_how_a_record_is_changed() {
    let f = folder("guessed");
    let out = program(
        &f,
        &[
            "--call",
            "update_node",
            "--args",
            r#"{"id":"art:x","status":"realized"}"#,
        ],
        None,
    );
    assert_eq!(out.status.code(), Some(1));
    let said = text(&out.stderr);
    for words in [
        "no tool named `update_node` is served.",
        "with the same id",
        "add_artifact",
        "--call takes a served tool name;",
        "find_tools",
    ] {
        assert!(said.contains(words), "{words}: {said}");
    }
    assert_eq!(std::fs::read_dir(&f).unwrap().count(), 0, "nothing is made");
    let _ = std::fs::remove_dir_all(&f);
}
