//! Which parts of the program ask the evaluator. None does yet: a reply that comes to rest on it changes, and a reply
//! changes only in the step that says so. The list here grows with those steps, one line for each file.

use std::path::{Path, PathBuf};

/// The files of `checks` outside the unit that ask it, from the crate's `src` folder.
const WHO_ASKS: [&str; 0] = [];

fn files_under(folder: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files_under(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Whether a line of code names the unit or hands delivery an evaluator: a comment does not count, and nor does the
/// line that declares the unit.
fn names_the_unit(line: &str) -> bool {
    let code = line.split("//").next().unwrap_or("").trim();
    code != "mod reasoning;"
        && (code.contains("reasoning::")
            || code.contains("::reasoning")
            || code.contains(".standing_with("))
}

#[test]
fn nothing_outside_the_unit_asks_it_yet() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    files_under(&src, &mut files);
    assert!(files.len() > 50, "the whole crate is read: {}", files.len());
    let mut asking = Vec::new();
    for file in files {
        let from_src = file.strip_prefix(&src).unwrap();
        if from_src.starts_with("reasoning") {
            continue;
        }
        if std::fs::read_to_string(&file)
            .unwrap()
            .lines()
            .any(names_the_unit)
        {
            asking.push(from_src.display().to_string());
        }
    }
    asking.sort();
    assert_eq!(asking, WHO_ASKS);
}

#[test]
fn a_use_of_the_unit_is_seen() {
    assert!(names_the_unit("use crate::reasoning::Reasoning;"));
    assert!(names_the_unit("    use crate::reasoning;"));
    assert!(names_the_unit("deliveries.standing_with(id, &mut steps)"));
    assert!(!names_the_unit("//! see `crate::reasoning`"));
    assert!(!names_the_unit("mod reasoning;"));
}
