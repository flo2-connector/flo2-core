//! Nothing flo2-core works out is kept on disk without its rule, the rule's version and the point its inputs were read at (the
//! knowledge graph template's fifth rule; the owner's words of 2026-12-17 and 2027-01-01). One such result is kept, the text
//! index, and its mark says all three; one that does not fit is made again and never read.
//!
//! What is held in memory alone is gone when the program stops, so the program that reads it is the one that made it, and the
//! program's version is the rule's.

#![cfg(feature = "rocksdb")]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use callpath::session::{CallFacts, Counts, WayOfRunning};
use callpath::{OpenDesign, Program};
use serde_json::{Value, json};
use store::{OpenMode, Place, Store};

#[path = "shared/on_a_hub.rs"]
#[allow(dead_code)]
mod on_a_hub;
use on_a_hub::{args, connection};

const DESIGN: &str = "0123456789abcdef";

/// What each key space of a design's store holds. `said` is what somebody wrote and the program's own record of each commit;
/// `found by` is a way to what was said, written in the commit that says it, so it is never of another point than the design.
const KEPT: [(&str, &str); 8] = [
    ("meta", "said"),
    ("records", "said"),
    ("id_types", "found by"),
    ("links", "said"),
    ("links_out", "found by"),
    ("links_in", "found by"),
    ("index", "found by"),
    ("changes", "said"),
];

struct Kitchen {
    program: Program,
    folder: PathBuf,
}

impl Drop for Kitchen {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

impl Kitchen {
    fn new() -> Self {
        let folder = std::env::temp_dir().join(format!("kept-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        Self {
            program: Program::new(callpath::VERSION).expect("the call path"),
            folder,
        }
    }

    fn open(&self, mode: OpenMode) -> OpenDesign {
        let new = matches!(mode, OpenMode::MakeNew);
        let new = new.then(|| (DESIGN.to_string(), "A kitchen".to_string()));
        let place = Place::Folder(self.folder.join("graph"));
        let store = Store::open(&place, &callpath::key_spaces(), mode).expect("a store");
        callpath::put_together(&place, store, new).expect("a design")
    }

    fn close(design: OpenDesign) {
        design
            .take_apart()
            .expect("taken apart")
            .close()
            .expect("closed");
    }

    fn says(&self, design: &OpenDesign, tool: &str, given: Value) -> Value {
        let connection = connection(WayOfRunning::OwnMachine);
        let (facts, counts) = (CallFacts::nobody_named(), Counts::default());
        let reply = self
            .program
            .run_call(design, tool, args(&given), &connection, &facts, &counts);
        let reply = reply.unwrap_or_else(|e| panic!("{tool}: {}", e.message));
        assert_ne!(reply.is_error, Some(true), "{tool}: {reply:?}");
        serde_json::to_value(reply).unwrap()["structuredContent"].clone()
    }

    fn index(&self) -> PathBuf {
        self.folder.join("graph.search")
    }
}

/// The names in a folder.
fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// The mark the text index at `folder` was kept with.
fn mark(folder: &Path) -> Value {
    let kept = std::fs::read_to_string(folder.join("meta.json")).expect("the index's own record");
    let kept: Value = serde_json::from_str(&kept).unwrap();
    serde_json::from_str(kept["payload"].as_str().expect("its mark")).unwrap()
}

/// The index at `folder` marked with `member` said to be `said`.
fn marked(folder: &Path, member: &str, said: Value) {
    let at = folder.join("meta.json");
    let mut kept: Value = serde_json::from_str(&std::fs::read_to_string(&at).unwrap()).unwrap();
    let mut mark = mark(folder);
    mark[member] = said;
    kept["payload"] = json!(mark.to_string());
    std::fs::write(&at, kept.to_string()).unwrap();
}

#[test]
fn the_text_index_is_the_one_result_kept_and_it_names_its_rule_version_and_point() {
    let kitchen = Kitchen::new();
    let design = kitchen.open(OpenMode::MakeNew);
    let oven = json!({"id": "req:oven", "name": "Bread is baked", "statement": "The oven bakes four loaves."});
    kitchen.says(&design, "add_requirement", oven);
    let bake = json!({"id": "cap:bake", "name": "Bake", "description": "Heats the loaves through.",
        "satisfies": "req:oven", "coverage": "full"});
    kitchen.says(&design, "add_capability", bake);
    // Each report that is worked out over the whole design, so that one that began to keep its answer would leave it here.
    for (tool, given) in [
        ("detect_gaps", json!({})),
        ("loop_status", json!({})),
        ("graph_report", json!({"format": "markdown"})),
        ("closure_report", json!({})),
        (
            "coverage_report",
            json!({"observed": [{"path": "kitchen/oven"}]}),
        ),
        ("what_next", json!({})),
        ("repair_report", json!({})),
        ("reasoning_report", json!({})),
        ("propagate_from", json!({"seed_ids": ["req:oven"]})),
        ("search_design", json!({"query": "loaves"})),
    ] {
        kitchen.says(&design, tool, given);
    }
    let at = design
        .search()
        .wait_confirmed()
        .expect("the index confirmed")
        .get();
    Kitchen::close(design);

    assert_eq!(
        names(&kitchen.folder),
        ["graph", "graph.search"],
        "the design, and the one result kept beside it: another needs its rule, the rule's version and the point its \
         inputs were read at, and a case here"
    );
    let held: BTreeMap<String, ()> = callpath::key_spaces()
        .iter()
        .map(|space| (space.name().to_string(), ()))
        .collect();
    let known: BTreeMap<String, ()> = KEPT
        .iter()
        .map(|(name, _)| (name.to_string(), ()))
        .collect();
    assert_eq!(
        held, known,
        "a key space is told here to hold what was said, or a way to it written in the same commit"
    );
    let first = mark(&kitchen.index());
    assert!(
        first["format"].as_u64().is_some_and(|n| n > 0),
        "the rule's version: {first}"
    );
    assert_eq!(first["design"], DESIGN, "whose inputs: {first}");
    assert_eq!(first["commit"], at, "the point they were read at: {first}");

    // An index made by another version of its rule, for another design, or at a point the design is past: each is brought to
    // what it should be before it is asked.
    for (member, said) in [
        ("format", json!(first["format"].as_u64().unwrap() - 1)),
        ("design", json!("fedcba9876543210")),
        ("commit", json!(at - 1)),
    ] {
        marked(&kitchen.index(), member, said);
        let design = kitchen.open(OpenMode::OpenExisting);
        design
            .search()
            .wait_confirmed()
            .expect("the index confirmed");
        let found = kitchen.says(&design, "search_design", json!({"query": "loaves"}));
        assert_eq!(
            found["hits"].as_array().map(Vec::len),
            Some(2),
            "{member}: {found}"
        );
        Kitchen::close(design);
        assert_eq!(mark(&kitchen.index()), first, "{member}");
    }
}
