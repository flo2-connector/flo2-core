//! reflow2 0.105.0's own server tests, sorted (build 8 of 8, step 7; docs/checks.md, section 6). The list is
//! `reflow2-0.105.0/server-tests.tsv`: every test function of reflow2's server crate that calls a tool flo2-core keeps,
//! each once, with what holds here what it asserts: reflow2's own answers to its calls, made again on the program; a
//! test of flo2-core; or the row or the document that names the difference. This holds the list to what it points to.
//! That it names every such test is counted from reflow2's source by `tools/reflow2-tests/count.py`, which needs a clone
//! of reflow2 and so does not run here.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[path = "../../tools/tests/shared/captures.rs"]
#[allow(dead_code)]
mod captures;

const LIST: &str = include_str!("reflow2-0.105.0/server-tests.tsv");

/// The tests sorted, and how many of each kind, as docs/checks.md gives them.
const SORTED: [(&str, usize); 3] = [("covered", 708), ("difference", 353), ("not covered", 2)];

/// A line of the list.
struct Line<'a> {
    test: &'a str,
    how: &'a str,
    held_by: Vec<&'a str>,
    note: &'a str,
}

fn lines() -> Vec<Line<'static>> {
    let lines = LIST.lines().filter(|line| !line.starts_with('#'));
    lines
        .map(|line| {
            let mut columns = line.split('\t');
            let mut next = || columns.next().unwrap_or_default();
            Line {
                test: next(),
                how: next(),
                held_by: next().split("; ").filter(|by| !by.is_empty()).collect(),
                note: next(),
            }
        })
        .collect()
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A file's text with each run of spaces and line breaks made one space, read once.
fn text<'a>(read: &'a mut BTreeMap<String, String>, file: &str) -> &'a str {
    read.entry(file.into()).or_insert_with(|| {
        let text = std::fs::read_to_string(root().join(file));
        let text = text.unwrap_or_else(|e| panic!("{file}: {e}"));
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    })
}

/// How each row of interface 10, section 8, opens.
fn rows() -> Vec<String> {
    let path = root().join("docs/interfaces/10-the-tools-as-a-client-sees-them.md");
    let text = std::fs::read_to_string(path).unwrap();
    let section = text
        .split("\n## 8.")
        .nth(1)
        .unwrap()
        .split("\n## 9.")
        .next()
        .unwrap();
    let rows = section.lines().filter_map(|line| line.strip_prefix("| "));
    rows.skip(1).map(String::from).collect()
}

#[test]
fn every_test_is_named_once_and_counted_by_kind() {
    let mut named = BTreeSet::new();
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    for line in lines() {
        assert!(named.insert(line.test), "{} is named twice", line.test);
        assert!(
            line.test.starts_with("src/") || line.test.starts_with("tests/"),
            "{}",
            line.test
        );
        *kinds.entry(line.how).or_default() += 1;
    }
    assert_eq!(kinds, BTreeMap::from(SORTED));
    assert_eq!(named.len(), 1063);
}

#[test]
fn every_capture_test_row_and_document_a_line_points_to_is_there() {
    let captured: BTreeSet<String> = captures::all()
        .iter()
        .map(|design| format!("{}/{}", design.capture, design.name))
        .collect();
    let rows = rows();
    let mut read = BTreeMap::new();
    let mut wrong = Vec::new();
    for line in lines() {
        if line.how == "not covered" {
            assert!(!line.note.is_empty(), "{} says nothing of why", line.test);
            continue;
        }
        assert!(!line.held_by.is_empty(), "{} points to nothing", line.test);
        let named = |by: &str| by.starts_with("row: ") || by.starts_with("doc: ");
        if line.how == "difference" {
            assert!(
                line.held_by.iter().any(|by| named(by)),
                "{} names no decision",
                line.test
            );
        } else {
            assert!(
                !line.held_by.iter().all(|by| named(by)),
                "{} is held by nothing that runs",
                line.test
            );
        }
        for by in &line.held_by {
            let there = match by.split_once(": ") {
                Some(("capture", design)) => captured.contains(design),
                Some(("test", test)) => test.split_once("::").is_some_and(|(file, name)| {
                    text(&mut read, file).contains(&format!("fn {name}("))
                }),
                Some(("row", words)) => {
                    rows.iter().filter(|row| row.starts_with(words)).count() == 1
                }
                Some(("doc", at)) => at
                    .split_once(": ")
                    .is_some_and(|(file, words)| text(&mut read, file).contains(words)),
                _ => false,
            };
            if !there {
                wrong.push(format!("{}: {by}", line.test));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} point to what is not there:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
