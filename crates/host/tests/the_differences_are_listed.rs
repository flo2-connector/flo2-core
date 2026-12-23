//! docs/differences-from-reflow2.md, which the owner accepts flo2-core from (build 8 of 8, step 7): every difference
//! interface 10, section 8, names is on it, each once, pointed to by how its row opens, and so is every difference the
//! comparisons met that no document names.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Value, json};

#[path = "../../tools/tests/shared/as_here.rs"]
#[allow(dead_code)]
mod as_here;

fn document(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// How each row of interface 10, section 8, reads.
fn rows() -> Vec<String> {
    let text = document("docs/interfaces/10-the-tools-as-a-client-sees-them.md");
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

/// The rows the list points to: the words in quotation marks in the last column of its tables.
fn pointed_to(list: &str) -> Vec<String> {
    let (_, list) = list
        .split_once("\n## The full list\n")
        .expect("the full list");
    let lines = list.lines().filter_map(|line| line.strip_suffix("\" |"));
    lines
        .filter_map(|line| Some(line.rsplit_once("| \"")?.1.to_string()))
        .collect()
}

#[test]
fn every_row_of_section_8_is_on_the_list_once() {
    let rows = rows();
    let pointed_to = pointed_to(&document("docs/differences-from-reflow2.md"));
    assert!(rows.len() > 100, "{} rows read", rows.len());
    let mut wrong = Vec::new();
    for row in &rows {
        let times = pointed_to
            .iter()
            .filter(|words| row.starts_with(*words))
            .count();
        if times != 1 {
            let opens: String = row.chars().take(80).collect();
            wrong.push(format!("{times} times on the list: {opens}"));
        }
    }
    for words in &pointed_to {
        let opens = rows.iter().filter(|row| row.starts_with(words)).count();
        if opens != 1 {
            wrong.push(format!("opens {opens} rows of section 8: {words}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn every_difference_no_document_names_is_said_to_the_owner() {
    let kept: Value = serde_json::from_str(include_str!(
        "../../tools/tests/shared/answered_otherwise.json"
    ))
    .unwrap();
    let found = kept["calls"].as_array().unwrap().iter();
    let found: Vec<&Value> = found.filter(|row| row["found"] == json!(true)).collect();
    // None since 2026-12-23, when the owner settled the four that were found. One found later is kept with `found`, and
    // is said on the page before this holds again.
    let whys: BTreeSet<&str> = found
        .iter()
        .map(|row| row["why"].as_str().unwrap())
        .collect();
    assert_eq!(whys.len(), 0, "{whys:#?}");
    let list = document("docs/differences-from-reflow2.md");
    assert!(list.contains(
        "**Four differences were found that no document had named, and the owner settled each on 2026-12-23.**"
    ));
}

/// The one place of differences points to where each was decided; a row of section 8 it points to is there.
#[test]
fn every_difference_the_comparisons_use_points_to_a_row_that_is_there() {
    let rows = rows();
    let here = as_here::AsHere::new();
    let rules = as_here::RULES.iter().map(|(_, decided)| *decided);
    let single = here
        .calls()
        .iter()
        .map(|row| row["where"].as_str().unwrap());
    let mut pointers = 0;
    for pointer in rules.chain(single) {
        if let Some(opens) = pointer.strip_prefix("section 8: ") {
            let found = rows.iter().filter(|row| row.starts_with(opens)).count();
            assert_eq!(found, 1, "{found} rows open so: {opens}");
            pointers += 1;
        }
    }
    assert!(pointers > 40, "{pointers} pointers read");
}

/// The words of the schema's descriptions are read from the table that says them, and are not in the file of words too.
#[test]
fn no_words_of_the_schemas_are_kept_twice() {
    let here = as_here::AsHere::new();
    let kept: Value =
        serde_json::from_str(include_str!("../../tools/tests/shared/said_otherwise.json")).unwrap();
    let lists = kept["lists"].as_object().unwrap().values();
    let pairs = lists.flat_map(|list| list["pairs"].as_array().unwrap());
    let theirs: Vec<&str> = pairs.map(|pair| pair["theirs"].as_str().unwrap()).collect();
    assert!(theirs.len() > 50, "{} pairs read", theirs.len());
    for edit in 0..here.schemas_met().0 {
        let words = here.schemas_words(edit);
        let twice = theirs
            .iter()
            .find(|theirs| theirs.contains(words) || words.contains(**theirs));
        assert_eq!(
            twice, None,
            "said by crates/schema/src/said_otherwise.rs too"
        );
    }
}
