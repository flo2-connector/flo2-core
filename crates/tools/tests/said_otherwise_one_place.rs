//! reflow2's words that flo2-core says otherwise are kept in one place, `shared/said_otherwise.json`, and nothing
//! keeps a second copy.
//!
//! Why this is held by a test: until 2026-12-15 the tests here held these lists in Rust, and the scripts that set
//! flo2-core beside reflow2 on any export (`tools/compare-*.py`) held their own copies. The tests run on every
//! change; the scripts run only when somebody compares real designs. Build 5's steps 13 to 16 put back sentences
//! the lists had held out, in the tests' copies only, and the next comparison on real designs reported differences
//! that were the scripts' stale lists and nothing in flo2-core. Now both read the one file, and this test fails
//! when a script comes to hold words of its own again.

use std::collections::BTreeSet;
use std::path::PathBuf;

#[path = "shared/said_otherwise.rs"]
mod said_otherwise;
use said_otherwise::{lists, said_otherwise};

/// Every comparison script of the repository, by name, with its text.
fn compare_scripts() -> Vec<(String, String)> {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools");
    let mut found = Vec::new();
    for entry in std::fs::read_dir(&folder).expect("the repository holds tools/") {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if name.starts_with("compare-") && name.ends_with(".py") {
            found.push((name, std::fs::read_to_string(&path).unwrap()));
        }
    }
    found.sort();
    found
}

/// Whether a line of a script opens a tuple whose first two members are texts: `("…", "…"`, or `("…",` or `("…"`
/// with the second text on the line after. A tuple that goes on with anything else (`("every", ours["every"], …)`)
/// is no pair of words.
fn opens_a_pair_of_texts(line: &str) -> bool {
    let line = line.trim_start();
    let Some(rest) = line.strip_prefix('(') else {
        return false;
    };
    let mut chars = rest.chars();
    let Some(quote) = chars.next().filter(|c| *c == '"' || *c == '\'') else {
        return false;
    };
    // Past the first text, a backslash keeping the character after it.
    loop {
        match chars.next() {
            None => return false,
            Some('\\') => {
                chars.next();
            }
            Some(c) if c == quote => break,
            Some(_) => {}
        }
    }
    let after = chars.as_str().trim_start();
    let after = after.strip_prefix(',').map_or(after, str::trim_start);
    after.is_empty() || after.starts_with('"') || after.starts_with('\'')
}

#[test]
fn a_pair_of_texts_is_told_from_any_other_tuple() {
    for pair in [
        r#"    ("their words", "our words"),"#,
        r#"    ("their words","#,
        r#"    ('their words', ''),"#,
        r#"    ("their words that go on ""#,
        r#"    ("their \"quoted\" words", "ours"),"#,
    ] {
        assert!(opens_a_pair_of_texts(pair), "{pair}");
    }
    for other in [
        r#"    ("every", ours["every"], r2.call("graph_report", {})),"#,
        r#"    (label, "a text"),"#,
        r#"    print("a text", "another")"#,
    ] {
        assert!(!opens_a_pair_of_texts(other), "{other}");
    }
}

#[test]
fn every_list_is_whole() {
    let names = lists();
    for expected in [
        "closure_report",
        "find_tools",
        "findings",
        "graph_report",
        "loop_status",
        "parks_held",
    ] {
        assert!(names.contains(&expected), "the list `{expected}` is gone");
    }
    for name in names {
        let pairs = said_otherwise(name);
        assert!(!pairs.is_empty(), "the list `{name}` is empty");
        let mut seen = BTreeSet::new();
        for (theirs, ours) in pairs {
            assert!(
                !theirs.is_empty(),
                "`{name}` holds a pair with no words of reflow2's"
            );
            assert_ne!(theirs, ours, "`{name}` holds a pair that changes nothing");
            assert!(
                seen.insert(*theirs),
                "`{name}` holds reflow2's words twice: {theirs:?}"
            );
        }
    }
}

#[test]
fn no_compare_script_keeps_words_of_its_own() {
    let scripts = compare_scripts();
    assert!(
        scripts.len() >= 7,
        "tools/ holds {} comparison scripts, fewer than the seven this test was written beside",
        scripts.len()
    );
    let mut kept = Vec::new();
    for (script, text) in &scripts {
        // Words of the file, written out again in the script.
        for list in lists() {
            for (theirs, _) in said_otherwise(list) {
                if text.contains(theirs) {
                    kept.push(format!(
                        "{script} writes out words of the list `{list}`: {theirs:?}"
                    ));
                }
            }
        }
        // A pair written by hand: a line that opens a tuple with a text and goes on with another.
        for (n, line) in text.lines().enumerate() {
            if opens_a_pair_of_texts(line) {
                kept.push(format!(
                    "{script}, line {}: a pair of texts written in the script; words said otherwise go in \
                     crates/tools/tests/shared/said_otherwise.json",
                    n + 1
                ));
            }
        }
    }
    assert!(kept.is_empty(), "{}", kept.join("\n"));
}

#[test]
fn a_compare_script_asks_only_for_lists_the_file_holds() {
    let held = lists();
    let mut asked_at_all = 0;
    for (script, text) in compare_scripts() {
        let mut rest = text.as_str();
        while let Some(at) = rest.find("said_otherwise(") {
            let before = &rest[..at];
            let after = &rest[at + "said_otherwise(".len()..];
            rest = after;
            if before.ends_with("def ") {
                continue;
            }
            let Some(end) = after.find(')') else {
                panic!("{script}: a call of said_otherwise that does not close");
            };
            for asked in after[..end].split(',') {
                let asked = asked.trim().trim_matches('"').trim_matches('\'');
                assert!(
                    held.contains(&asked),
                    "{script} asks for the list `{asked}`, which said_otherwise.json does not hold"
                );
                asked_at_all += 1;
            }
        }
    }
    assert!(
        asked_at_all >= 5,
        "the comparison scripts ask for {asked_at_all} lists in all: they no longer read said_otherwise.json"
    );
}
