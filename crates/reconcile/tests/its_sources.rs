//! `reconcile` reads through the view it is handed and through nothing else, and writes nothing (interface 17,
//! rules 1 and 2): its sources name no file, no clock, no network, no process, no store and no write batch. Read from the crate's own sources, code only: a
//! line of documentation may say what the module does not do.

use std::path::{Path, PathBuf};

fn rust_files(folder: &Path, into: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, into);
        } else if path.extension().is_some_and(|e| e == "rs") {
            into.push(path);
        }
    }
}

#[test]
fn the_sources_of_reconcile_name_no_file_clock_network_process_store_or_batch() {
    const NOT_NAMED: [&str; 13] = [
        // It writes nothing: what is to be recorded is returned (interface 17, rule 2).
        "Batch",
        "put_record",
        "change_record",
        "put_link",
        "std::fs",
        "std::io",
        "std::time",
        "std::net",
        "std::process",
        "std::env",
        "std::thread",
        "store::",
        "Instant",
    ];
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    assert!(
        files.len() >= 6,
        "the crate's sources were found: {files:?}"
    );
    let mut named = Vec::new();
    for file in &files {
        let text = std::fs::read_to_string(file).unwrap();
        for (n, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            for name in NOT_NAMED {
                if code.contains(name) {
                    named.push(format!("{}:{}: {}", file.display(), n + 1, line.trim()));
                }
            }
        }
    }
    assert!(
        named.is_empty(),
        "`reconcile` names what it may not reach:\n{}",
        named.join("\n")
    );
}

/// Its manifest names `graph` and no other module, in its tests too.
#[test]
fn the_manifest_of_reconcile_names_graph_and_no_other_module() {
    let manifest =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    let modules: Vec<&str> = manifest
        .lines()
        .filter(|line| line.contains("path = \"../"))
        .map(|line| line.split('=').next().unwrap_or("").trim())
        .collect();
    assert_eq!(modules, ["graph"]);
}
