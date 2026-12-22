//! `hub` reaches another design only through the finder (interface 8, rule 1; detailed design 9, section 8): its
//! sources name no store, no file, no folder, no process and no network, and its manifest names no library that
//! opens any of them. Read from the crate's own sources, code only: a line of documentation may say what the module
//! does not do.

use std::path::{Path, PathBuf};

/// What reaches a store, a file, a process or the network from Rust.
const NOT_NAMED: [&str; 15] = [
    "store::",
    "Store",
    "Design::open",
    "Design::from_store",
    "std::fs",
    "std::io",
    "std::path",
    "std::net",
    "std::process",
    "std::env",
    "tokio",
    "hyper",
    "http",
    "reqwest",
    "rmcp",
];

/// The modules the module list lets `hub` use, and the library its records are written with. Nothing else may stand
/// among its dependencies.
const MAY_DEPEND_ON: [&str; 6] = [
    "graph",
    "kinds",
    "checks",
    "exchange",
    "serde",
    "serde_json",
];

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

/// The lines of `source` that name what `hub` may not reach.
fn named_in(source: &str) -> Vec<String> {
    source
        .lines()
        .enumerate()
        .filter(|(_, line)| {
            let code = line.split("//").next().unwrap_or("");
            NOT_NAMED.iter().any(|name| code.contains(name))
        })
        .map(|(n, line)| format!("{}: {}", n + 1, line.trim()))
        .collect()
}

/// What `manifest` depends on, in its tests too, that `hub` may not.
fn not_allowed_in(manifest: &str) -> Vec<String> {
    let mut on_dependencies = false;
    let mut found = Vec::new();
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            on_dependencies = line.ends_with("dependencies]");
        } else if on_dependencies && !line.is_empty() && !line.starts_with('#') {
            let name = line.split(['=', '.']).next().unwrap_or("").trim();
            if !MAY_DEPEND_ON.contains(&name) {
                found.push(name.to_string());
            }
        }
    }
    found
}

#[test]
fn the_sources_of_hub_name_no_store_file_process_or_network() {
    let mut files = Vec::new();
    rust_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    assert!(
        files.len() >= 3,
        "the crate's sources were found: {files:?}"
    );
    for file in &files {
        let named = named_in(&std::fs::read_to_string(file).unwrap());
        assert!(
            named.is_empty(),
            "`hub` names what it may not reach, in {}:\n{}",
            file.display(),
            named.join("\n")
        );
    }
    let manifest =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    assert_eq!(not_allowed_in(&manifest), Vec::<String>::new());
}

/// The reading above finds each when it is there, and does not take a line of documentation for code.
#[test]
fn a_source_that_names_one_is_found() {
    let reaches = "let s = store::Store::open(place);\nlet t = std::fs::read(path);\nlet x = 1;\n\
                   let c = std::net::TcpStream::connect(at);";
    assert_eq!(named_in(reaches).len(), 3);
    assert_eq!(
        named_in("/// It opens no store::Store.\nlet x = 1;").len(),
        0
    );
    let manifest = "[package]\nname = \"hub\"\n[dependencies]\ngraph = { path = \"../graph\" }\n\
                    ureq = \"3\"\n[dev-dependencies]\nstore = { path = \"../store\" }\n[lints]\nworkspace = true\n";
    assert_eq!(not_allowed_in(manifest), ["ureq", "store"]);
}
