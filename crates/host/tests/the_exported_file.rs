//! `loop_status` says how the file a design was last exported to stands to it: current, behind, changed by something
//! else, or missing (F-002, reported from use on 2026-12-29; interface 10, section 11, "`exported_file`"). Asked of the
//! program as a person's shell asks it, one `--call` at a time, so what is remembered is remembered on disk.

#![cfg(feature = "rocksdb")]

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let at =
            std::env::temp_dir().join(format!("flo2-core-exported-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).unwrap();
        Self(at)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn call(at: &Path, tool: &str, args: Value) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_flo2-core"))
        .current_dir(at)
        .args(["--call", tool, "--args", &args.to_string()])
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{tool}: {said}");
    serde_json::from_slice(&out.stdout).unwrap()
}

fn need(at: &Path, id: &str) {
    let args = json!({"id": id, "name": id, "statement": "The gate opens."});
    call(at, "add_requirement", args);
}

fn export(at: &Path, path: &str) {
    call(at, "export_graph", json!({"path": path, "overwrite": true}));
}

fn standing(at: &Path) -> (Value, bool) {
    let reply = call(at, "loop_status", json!({}));
    let field = reply["exported_file"].clone();
    let clean = reply["clean"].as_bool().unwrap();
    (field, clean)
}

#[test]
fn a_write_after_an_export_leaves_the_file_behind_until_the_next_export() {
    let f = Folder::new("behind");
    let at = f.0.as_path();
    need(at, "req:a");
    assert!(
        standing(at).0.is_null(),
        "never exported to a file: nothing is said"
    );

    export(at, "design.json");
    let (field, clean) = standing(at);
    assert_eq!(
        (&field["standing"], clean),
        (&json!("current"), true),
        "{field}"
    );
    assert_eq!(field["path"], "design.json");

    need(at, "req:b");
    let (field, clean) = standing(at);
    assert_eq!(
        (&field["standing"], clean),
        (&json!("behind"), false),
        "{field}"
    );
    assert_eq!(field["reads_clean"], false);

    export(at, "design.json");
    let (field, clean) = standing(at);
    assert_eq!(
        (&field["standing"], clean),
        (&json!("current"), true),
        "{field}"
    );

    // Times ride in a stamped file, and are not content: the file is current still.
    call(
        at,
        "export_graph",
        json!({"path": "design.json", "overwrite": true, "stamps": true}),
    );
    assert_eq!(standing(at).0["standing"], "current");
}

#[test]
fn a_file_somebody_else_changed_is_told_from_one_that_is_behind() {
    let (mine, theirs) = (Folder::new("mine"), Folder::new("theirs"));
    let (here, there) = (mine.0.as_path(), theirs.0.as_path());
    need(here, "req:a");
    export(here, "design.json");

    // A colleague takes the file in, adds to it and exports; importing the committed file is enough to have it followed.
    std::fs::copy(here.join("design.json"), there.join("design.json")).unwrap();
    call(there, "import_graph", json!({"path": "design.json"}));
    assert_eq!(standing(there).0["standing"], "current");
    need(there, "req:theirs");
    let (field, clean) = standing(there);
    assert_eq!(
        (&field["standing"], clean),
        (&json!("behind"), false),
        "{field}"
    );
    export(there, "design.json");

    // Their file arrives here, as a pull brings it.
    std::fs::copy(there.join("design.json"), here.join("design.json")).unwrap();
    assert_eq!(standing(here).0["standing"], "changed");
    need(here, "req:mine");
    let (field, clean) = standing(here);
    assert_eq!(
        (&field["standing"], clean),
        (&json!("changed_and_behind"), false),
        "{field}"
    );

    // Taken in, only this design's own work is left to export.
    call(
        here,
        "import_graph",
        json!({"path": "design.json", "merge": true}),
    );
    assert_eq!(standing(here).0["standing"], "behind");
    export(here, "design.json");
    assert_eq!(standing(here).0["standing"], "current");
}

#[test]
fn a_file_gone_or_spoilt_is_said_and_a_copy_elsewhere_does_not_take_its_place() {
    let (f, out) = (Folder::new("gone"), Folder::new("backup"));
    let at = f.0.as_path();
    need(at, "req:a");
    export(at, "design.json");
    let backup = out.0.join("copy.json");
    export(at, backup.to_str().unwrap());
    need(at, "req:b");
    let (field, _) = standing(at);
    assert_eq!(
        field["path"], "design.json",
        "the project's own file is the one followed"
    );

    std::fs::write(at.join("design.json"), "<<<<<<< not a design").unwrap();
    assert_eq!(standing(at).0["standing"], "unreadable");
    std::fs::remove_file(at.join("design.json")).unwrap();
    assert_eq!(standing(at).0["standing"], "missing");
}
