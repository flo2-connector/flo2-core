//! A question marked in the code never merges open (docs/checks.md, section 3).
//!
//! When building shows that a design document cannot be followed as written, the builder marks the
//! place in the code. A mark is where the code and its document are known to differ, so it may
//! stand in a draft and never on main: the question is settled, by the owner or by what reflow2
//! 0.105.0 does, and the document is changed in the same pull request as the code.
//!
//! Twenty-three marks were written in build 2 and stood three builds later with their documents
//! unchanged (found on 2026-12-14). This test holds the count: it fails when a mark is added, and it
//! fails when one is taken out until `ALLOWED` is lowered in the same change, so the number only
//! goes down. It reached zero on 2026-12-15: the constant stays and the test says no mark may merge.

use std::fs;
use std::path::{Path, PathBuf};

/// The marks allowed on main. Twenty-three stood on 2026-12-14 and each was settled on 2026-12-15, in its
/// document and in the code; never raise it. While it was above zero the test also failed when a mark was taken
/// out and this was not lowered; at zero the one comparison says both.
const ALLOWED: usize = 0;

#[path = "shared/the_modules.rs"]
#[allow(dead_code)]
mod the_modules;

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/host sits two folders below the workspace root")
        .to_path_buf()
}

/// The mark, put together here so that this file does not hold one.
fn mark() -> String {
    ["DESIGN", "QUESTION"].join("-")
}

fn rust_files(folder: &Path, out: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(folder)
        .unwrap_or_else(|e| panic!("{} cannot be listed: {e}", folder.display()));
    for entry in entries {
        let path = entry.expect("a folder entry can be read").path();
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name == "target") {
                continue;
            }
            rust_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// How many marks a text holds.
fn marks_in(text: &str) -> usize {
    text.matches(mark().as_str()).count()
}

#[test]
fn no_question_mark_is_added_and_the_count_only_goes_down() {
    let root = workspace_root();
    let mut files = Vec::new();
    for folder in the_modules::crate_folders(&root).values() {
        rust_files(folder, &mut files);
    }
    files.sort();
    let mut found = Vec::new();
    let mut total = 0;
    for file in &files {
        let text = fs::read_to_string(file)
            .unwrap_or_else(|e| panic!("{} cannot be read: {e}", file.display()));
        let count = marks_in(&text);
        total += count;
        if count > 0 {
            let shown = file.strip_prefix(&root).unwrap_or(file);
            found.push(format!("{count} in {}", shown.display()));
        }
    }
    assert_eq!(
        total, ALLOWED,
        "{total} question marks stand in the code and {ALLOWED} are allowed. A mark never merges: \
         settle the question and change its document in this pull request.\n{found:#?}"
    );
}

#[test]
fn a_mark_is_counted_wherever_it_stands_in_a_file() {
    let one = mark();
    let text = format!("// {one}: first\nfn a() {{}}\n    /// {one} (second), and {one} again\n");
    assert_eq!(marks_in(&text), 3);
    assert_eq!(marks_in("// a design question, written out in words"), 0);
}
