//! No rule of `kinds` reads every record of a type, but for the short list choice K4 names (interface 4, section
//! 9; interface 13, rule 8; detailed design 6, choice K4). Build 5, step 11.
//!
//! A call made at 1,000 and at 10,000 records (`reads_do_not_grow.rs`) shows that the calls it makes read no more
//! on the larger design. It cannot show it for a path it does not take, a refusal for example, or for a type its
//! design holds one record of. So the sources are read too: every place `kinds` asks `graph` for all the records
//! of a type, all the links of a type, or a count of a type must be in `NAMED` below, file by file, with how many
//! times and why. A new one fails here until it is judged and choice K4's list names it.
//!
//! An ask narrowed by a key, by one record's links or by an indexed property is not a whole-type read and is not
//! counted here.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// The three asks of `graph` that read a whole type.
const WHOLE_TYPE_ASKS: [&str; 3] = [".records_of_type(", ".links_of_type(", ".count_records("];

/// Choice K4's list as the sources hold it: the file under `crates/kinds/src`, why it reads a whole type, and how
/// many times it asks each of `WHOLE_TYPE_ASKS`, in that order.
const NAMED: &[(&str, &str, [usize; 3])] = &[
    (
        "common/described_source.rs",
        "the project record, linked to a source when the design first says it describes it; a design holds one. The count is \
         a test's",
        [1, 0, 1],
    ),
    (
        "common/owners_word.rs",
        "the project record, for the owner's word; a design holds one",
        [1, 0, 0],
    ),
    (
        "common/pin.rs",
        "the project record, linked to each design it is declared to depend on; a design holds one",
        [1, 0, 0],
    ),
    (
        "epoch.rs",
        "every epoch, only when `add_epoch` is refused for want of a sequence, to suggest one",
        [1, 0, 0],
    ),
    (
        "epoch/includes_all.rs",
        "`release_includes_all`: every artifact, component and release, the statuses of every capability, decision, \
         requirement and verification, and the withdrawing links",
        [3, 1, 0],
    ),
    (
        "project_start.rs",
        "the project record, when a design is started; a design holds one",
        [1, 0, 1],
    ),
    (
        "question.rs",
        "every question, only when `answer_question` is refused for a question nobody recorded, to name the ones \
         that are, as reflow2 does (added to choice K4's list with build 5, step 11, when this test found it)",
        [1, 0, 0],
    ),
    (
        "requirement/handoff.rs",
        "every requirement, only when `upstream_status` is asked, for the ones another design sent here: what marks \
         one as received is no indexed property, and reflow2 reads every one too",
        [1, 0, 0],
    ),
    (
        "typed_links/spine.rs",
        "the project record, for the top of the ladder of levels; a design holds one",
        [1, 0, 0],
    ),
];

fn kinds_sources() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/host sits two folders below the workspace root")
        .join("crates/kinds/src")
}

fn rust_files(folder: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(folder)
        .expect("a folder of sources")
        .map(|e| e.expect("an entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Each file of `kinds` that makes a whole-type ask, with how many times it makes each. Test code is counted with
/// the rest: a test that reads a whole type is named here too, so nothing is left to how a file is cut.
fn found() -> BTreeMap<String, [usize; 3]> {
    let root = kinds_sources();
    let mut files = Vec::new();
    rust_files(&root, &mut files);
    assert!(files.len() > 20, "the sources of `kinds` were found");
    let mut found = BTreeMap::new();
    for file in files {
        let text = fs::read_to_string(&file).expect("a source file");
        let counts = WHOLE_TYPE_ASKS.map(|ask| text.matches(ask).count());
        if counts.iter().any(|&n| n > 0) {
            let name = file
                .strip_prefix(&root)
                .expect("under the sources")
                .to_string_lossy()
                .replace('\\', "/");
            found.insert(name, counts);
        }
    }
    found
}

#[test]
fn no_rule_of_kinds_reads_a_whole_type_but_for_the_named_list() {
    let found = found();
    let named: BTreeMap<String, [usize; 3]> = NAMED
        .iter()
        .map(|(file, _, counts)| ((*file).to_string(), *counts))
        .collect();
    let mut wrong = Vec::new();
    for (file, counts) in &found {
        match named.get(file) {
            None => wrong.push(format!(
                "{file} reads a whole type and is not named: {counts:?} of {WHOLE_TYPE_ASKS:?}"
            )),
            Some(expected) if expected != counts => wrong.push(format!(
                "{file}: named with {expected:?}, found {counts:?} of {WHOLE_TYPE_ASKS:?}"
            )),
            Some(_) => {}
        }
    }
    for file in named.keys() {
        if !found.contains_key(file) {
            wrong.push(format!(
                "{file} is named and no longer reads a whole type: take it off the list"
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "whole-type reads in `kinds` that choice K4's list does not hold as written here:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn every_named_read_says_why() {
    for (file, why, counts) in NAMED {
        assert!(why.len() > 20, "{file} says why it reads a whole type");
        assert!(counts.iter().sum::<usize>() > 0, "{file} names a read");
    }
}
