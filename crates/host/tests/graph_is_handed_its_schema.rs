//! `graph` reads no schema of its own: the schema is handed to it when a design is opened.
//!
//! `schema` offers the one schema of the program through two functions, `the_schema()` and
//! `try_the_schema()`. Until 2026-12-15 `graph` called the first in twenty places, so a design could
//! only ever be read by the schema built into the program, and `graph` could not be tried with any
//! other. Opening a design now takes the schema; the design keeps it, and a view and a batch read it
//! from the design. That holds only while no new call creeps back in, and nothing in the build refuses
//! one: `graph` may use `schema`, for its types. This file reads `graph`'s source, by Rust's own
//! tokens, and fails on either function's name.
//!
//! Read: every `.rs` file under `crates/graph/src/`, and since 2026-12-27 those of the shared `graph` it is built on, at the
//! commit flo2-core is built with (`shared/the_modules.rs`). Not read: code that is only built for tests (an
//! item under `#[cfg(test)]` or `#[test]`, and a file such an item names with `mod name;`), which
//! plays the caller and hands a schema in; attributes, which hold the documentation and its examples;
//! and `crates/graph/tests/`, which is a caller too.

use std::fs;
use std::path::{Path, PathBuf};

use proc_macro2::{Delimiter, TokenStream, TokenTree};

#[path = "shared/the_modules.rs"]
#[allow(dead_code)]
mod the_modules;

/// The two functions of `schema` that hand out the one schema of the program.
const THE_PROGRAMS_OWN: [&str; 2] = ["the_schema", "try_the_schema"];

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/host sits two folders below the workspace root")
        .to_path_buf()
}

fn is_punct(tree: Option<&TokenTree>, c: char) -> bool {
    matches!(tree, Some(TokenTree::Punct(p)) if p.as_char() == c)
}

/// What one file's reading found.
#[derive(Default)]
struct Read {
    /// Each place one of the two names stands: its line and the name.
    calls: Vec<(usize, String)>,
    /// The modules this file declares for tests only, `#[cfg(test)] mod name;`.
    test_modules: Vec<String>,
}

fn read(tokens: TokenStream, found: &mut Read) {
    let trees: Vec<TokenTree> = tokens.into_iter().collect();
    let mut at = 0;
    while at < trees.len() {
        if is_punct(trees.get(at), '#') {
            let inner_attribute = is_punct(trees.get(at + 1), '!');
            let group_at = at + 1 + usize::from(inner_attribute);
            if let Some(TokenTree::Group(group)) = trees.get(group_at)
                && group.delimiter() == Delimiter::Bracket
            {
                let attribute: String = group
                    .stream()
                    .to_string()
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .collect();
                at = group_at + 1;
                if !inner_attribute && (attribute == "cfg(test)" || attribute == "test") {
                    at = pass_over_the_item(&trees, at, found);
                }
                continue;
            }
        }
        match &trees[at] {
            TokenTree::Group(group) => read(group.stream(), found),
            TokenTree::Ident(word) => {
                let word = word.to_string();
                if THE_PROGRAMS_OWN.contains(&word.as_str()) {
                    found.calls.push((trees[at].span().start().line, word));
                }
            }
            _ => {}
        }
        at += 1;
    }
}

/// Step over the item a test-only attribute sits on: through its body in braces, or to its `;`.
/// Returns where reading goes on.
fn pass_over_the_item(trees: &[TokenTree], from: usize, found: &mut Read) -> usize {
    let mut at = from;
    while at < trees.len() {
        match &trees[at] {
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => return at + 1,
            TokenTree::Punct(p) if p.as_char() == ';' => {
                let word = (from..at)
                    .find(|&i| matches!(trees.get(i), Some(TokenTree::Ident(w)) if w == "mod"));
                if let Some(word) = word
                    && let Some(TokenTree::Ident(name)) = trees.get(word + 1)
                {
                    found.test_modules.push(name.to_string());
                }
                return at + 1;
            }
            _ => at += 1,
        }
    }
    at
}

fn read_source(source: &str) -> Read {
    let mut found = Read::default();
    read(
        source.parse().expect("the source reads as Rust tokens"),
        &mut found,
    );
    found
}

fn rust_files(folder: &Path, into: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(folder)
        .unwrap_or_else(|e| panic!("{}: {e}", folder.display()))
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            rust_files(&path, into);
        } else if path.extension().is_some_and(|x| x == "rs") {
            into.push(path);
        }
    }
}

#[test]
fn graphs_source_reads_no_schema_of_its_own() {
    let root = workspace_root();
    let mut files = Vec::new();
    rust_files(&root.join("crates/graph/src"), &mut files);
    let shared = the_modules::shared(&root)["shared_graph"].join("src");
    rust_files(&shared, &mut files);
    assert!(
        files.len() >= 10,
        "graph's files are in crates/graph/src and in the shared graph: {} found",
        files.len()
    );
    let mut found: Vec<(PathBuf, Read)> = Vec::new();
    let mut only_for_tests: Vec<PathBuf> = Vec::new();
    for file in files {
        let read = read_source(&fs::read_to_string(&file).unwrap());
        let below = match file.file_stem().and_then(|s| s.to_str()) {
            Some("lib" | "mod") => file.parent().unwrap().to_path_buf(),
            _ => file.with_extension(""),
        };
        for module in &read.test_modules {
            only_for_tests.push(below.join(format!("{module}.rs")));
            only_for_tests.push(below.join(module));
        }
        found.push((file, read));
    }
    let mut breaches = Vec::new();
    for (file, read) in &found {
        if only_for_tests.iter().any(|t| file.starts_with(t)) {
            continue;
        }
        for (line, name) in &read.calls {
            breaches.push(format!(
                "{}:{line}: `{name}`",
                file.strip_prefix(&root).unwrap_or(file).display()
            ));
        }
    }
    assert!(
        breaches.is_empty(),
        "`graph` reads the program's own schema, where it is to read the one its design was opened with \
         (the design keeps it):\n{}",
        breaches.join("\n")
    );
}

#[test]
fn a_call_is_found_wherever_the_code_puts_it() {
    // The check must fail on a breach, not only pass on a clean tree.
    let found = read_source(
        r#"
        fn version() -> u32 { schema::the_schema().version() }
        fn inside(x: Option<u32>) -> u32 {
            x.unwrap_or_else(|| { let s = schema::try_the_schema().unwrap(); s.version() })
        }
        use schema::the_schema as ours;
        "#,
    );
    let names: Vec<&str> = found.calls.iter().map(|(_, n)| n.as_str()).collect();
    assert_eq!(names, ["the_schema", "try_the_schema", "the_schema"]);
    assert_eq!(found.calls[0].0, 2, "the line is the call's own");
}

#[test]
fn code_built_only_for_tests_and_the_documentation_may_name_it() {
    let found = read_source(
        r#"
        //! let design = Design::in_memory(graph::settings(schema::the_schema()), "id", "name").unwrap();
        /// Opened with `schema::the_schema()` by its caller.
        fn open(schema: &'static Schema) {}
        #[cfg(test)]
        fn helper() -> &'static Schema { schema::the_schema() }
        #[cfg(test)]
        mod tests {
            #[test]
            fn t() { super::open(schema::the_schema()); }
        }
        #[cfg(test)]
        mod shared;
        fn the_schema_of(design: &Design) {}
        "#,
    );
    assert!(
        found.calls.is_empty(),
        "nothing here is graph's own code reading the program's schema: {:?}",
        found.calls
    );
    assert_eq!(found.test_modules, ["shared"]);
}
