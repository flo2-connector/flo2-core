//! Whether a carrier back from the build is overdue, as the loop's reading says it, through the served tools and on
//! a stored design: step 6 of the increment "a change leaves something owed" (interface 10, section 11,
//! "`loop_status`: the reply field `carriers_overdue`"; detailed design 11, "Whether a carrier is overdue").
//!
//! Each call is made as the call path makes it, the argument check and then the handler, a write committed on a
//! reply. The design is held in a store on disk when the tests are built with the `rocksdb` feature, and in memory
//! otherwise. reflow2 0.105.0 has no such field: what reflow2 answers is held by the comparisons, which take the
//! field off by name. What is held here is flo2-core's own: the interface's worked example, read out of the
//! document, field for field; that each of the two carriers that write marks a complete, recording run, an empty
//! one included, and a look, a partial sweep and a refused run mark nothing; that a carrier is overdue past ten
//! change records made since it ran and not at ten; that one that never ran is counted against every change record
//! the design holds;
//! that the reply holds no added field when neither is overdue; that `clean` is false while the field is there,
//! and `open_questions` then calls nothing an all-clear; and that an import clears the marks.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use exchange::{ExportDocument, ImportOptions};
use graph::{Expect, Properties, Value as GraphValue, WriterFacts};
use serde_json::{Value, json};
use tools::{assemble::Assembled, key_spaces, put_together};

#[path = "shared/added.rs"]
#[allow(dead_code)]
mod added;

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;

/// The field of `loop_status`' reply.
const FIELD: &str = "carriers_overdue";

/// The two carriers that write, in the order the field lists them.
const FILES: &str = "reconcile_artifacts";
const CHECKS: &str = "reconcile_verification";

/// A design in a store, and the folder it is held in when it is on disk, removed when the design is dropped.
struct Design {
    open: Option<Assembled>,
    folder: Option<PathBuf>,
    changes: usize,
}

/// A folder of its own for each design on disk.
static FOLDERS: AtomicUsize = AtomicUsize::new(0);

impl Design {
    /// A design holding one registered file, and no change record.
    fn new() -> Self {
        let folder = cfg!(feature = "rocksdb").then(|| {
            std::env::temp_dir().join(format!(
                "flo2-core-carriers-overdue-{}-{}",
                std::process::id(),
                FOLDERS.fetch_add(1, Ordering::Relaxed)
            ))
        });
        let place = folder
            .clone()
            .map_or(store::Place::Memory, store::Place::Folder);
        let store = store::Store::open(&place, &key_spaces(), store::OpenMode::MakeNew).unwrap();
        let open = put_together(
            &place,
            store,
            Some(("0123456789abcdef".into(), "carriers overdue".into())),
        )
        .unwrap();
        let design = Design {
            open: Some(open),
            folder,
            changes: 0,
        };
        let mut batch = design
            .open()
            .design()
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap();
        let properties: Properties = [("name", "art:frame"), ("path", "src/frame.rs")]
            .iter()
            .map(|(k, v)| (k.to_string(), GraphValue::String(v.to_string())))
            .collect();
        batch
            .put_record("Artifact", "art:frame", properties, Expect::New)
            .unwrap();
        batch.commit().unwrap();
        design
    }

    fn open(&self) -> &Assembled {
        self.open.as_ref().expect("the design is open")
    }

    /// One call of a served tool, as the call path makes it.
    fn called(&self, tool: &str, args: &Value) -> replay::Called {
        replay::call(self.open(), tool, args)
    }

    /// One call that must answer with data; its reply.
    fn call(&self, tool: &str, args: &Value) -> Value {
        self.called(tool, args)
            .answer
            .unwrap_or_else(|e| panic!("{tool} answered no data: {e}"))
    }

    /// `n` change records more, each through `add_change_event`.
    fn record_changes(&mut self, n: usize) {
        for _ in 0..n {
            self.changes += 1;
            self.call(
                "add_change_event",
                &json!({"id": format!("chg:hive-{:03}", self.changes), "name": "The hive changed",
                        "summary": "The hive holds one frame more.", "rationale": "Made up for a test.",
                        "change_type": "documentation", "subject": "record",
                        "affected": [{"node_id": "art:frame"}]}),
            );
        }
    }

    /// A complete, recording sweep of the registered files that finds nothing to record: the one file is seen,
    /// as registered.
    fn files_reconciled(&self) {
        let called = self.called(
            FILES,
            &json!({"observed": [{"artifact_id": "art:frame", "present": true}],
                    "record_events": true, "exhaustive": true}),
        );
        assert!(called.answer.is_ok(), "the run answered");
        assert!(
            called.committed,
            "a run that records nothing commits its mark"
        );
        assert_eq!(called.changes, 0, "and its list of changes is empty");
    }

    /// A complete, recording run of the feeding back of test results with nothing in it.
    fn checks_reconciled(&self) {
        let called = self.called(CHECKS, &json!({"record_events": true, "exhaustive": true}));
        assert!(called.answer.is_ok(), "the run of nothing answered");
        assert!(called.committed, "a run of nothing commits its mark");
        assert_eq!(called.changes, 0, "and its list of changes is empty");
    }

    /// `loop_status`' reply.
    fn loop_status(&self) -> Value {
        self.call("loop_status", &json!({}))
    }
}

impl Drop for Design {
    fn drop(&mut self) {
        // The design is closed before its folder is removed.
        self.open.take();
        if let Some(folder) = &self.folder {
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}

/// The field's rows as (tool, changes since, overdue, never ran).
fn rows(reply: &Value) -> Vec<(String, u64, bool, bool)> {
    reply[FIELD]["carriers"]
        .as_array()
        .unwrap_or_else(|| panic!("the reply holds `{FIELD}`"))
        .iter()
        .map(|row| {
            (
                row["tool"].as_str().unwrap().to_string(),
                row["changes_since"].as_u64().unwrap(),
                row["overdue"].as_bool().unwrap(),
                row.get("never_ran").is_some_and(|n| n == true),
            )
        })
        .collect()
}

/// That the reply holds no field: and no field flo2-core adds at all but the one that is on every reply, so it is
/// reflow2's.
fn holds_none(reply: &Value) {
    assert!(reply.get(FIELD).is_none(), "no carrier is overdue");
    let mut reply = reply.clone();
    assert!(reply.as_object_mut().unwrap().remove("looked").is_some());
    assert_eq!(added::without_added("loop_status", reply.clone()), reply);
}

#[test]
fn a_carrier_that_never_ran_is_overdue_once_more_than_ten_change_records_are_held() {
    let mut design = Design::new();
    holds_none(&design.loop_status());
    design.record_changes(10);
    holds_none(&design.loop_status());
    design.record_changes(1);
    let reply = design.loop_status();
    assert_eq!(
        rows(&reply),
        [
            (FILES.to_string(), 11, true, true),
            (CHECKS.to_string(), 11, true, true)
        ]
    );
    assert_eq!(reply[FIELD]["limit"], 10);
    // Beside the field, no top field that is neither reflow2's nor named in the one place (step 5).
    assert_eq!(added::unnamed("loop_status", &reply), Vec::<String>::new());
}

#[test]
fn each_carrier_marks_a_complete_recording_run_an_empty_one_included_and_no_other() {
    let mut design = Design::new();
    design.record_changes(11);
    // A refused run is not a run: its batch is let go of, and nothing is marked.
    let refused = design.called(FILES, &json!({"observed": []}));
    assert!(refused.answer.is_err() && !refused.committed);
    assert_eq!(
        rows(&design.loop_status())[0],
        (FILES.to_string(), 11, true, true)
    );
    // A look marks nothing, and nor does a recording sweep that is not complete: each commits nothing.
    for (tool, args) in [
        (
            FILES,
            json!({"observed": [{"artifact_id": "art:frame", "present": true}], "exhaustive": true}),
        ),
        (
            FILES,
            json!({"observed": [{"artifact_id": "art:frame", "present": true}], "record_events": true}),
        ),
        (CHECKS, json!({"exhaustive": true})),
        (CHECKS, json!({"record_events": true})),
    ] {
        let called = design.called(tool, &args);
        assert!(called.answer.is_ok() && !called.committed, "{tool} {args}");
    }
    assert_eq!(
        rows(&design.loop_status()),
        [
            (FILES.to_string(), 11, true, true),
            (CHECKS.to_string(), 11, true, true)
        ]
    );
    // The feeding back of test results, complete and recording, with nothing in it: its row is cleared, and the
    // other is still overdue.
    design.checks_reconciled();
    assert_eq!(
        rows(&design.loop_status()),
        [
            (FILES.to_string(), 11, true, true),
            (CHECKS.to_string(), 0, false, false)
        ]
    );
    // The comparison of the registered files, complete and recording, finding nothing: neither is overdue, and the
    // field is gone.
    design.files_reconciled();
    holds_none(&design.loop_status());
    let view = design.open().design().view();
    let runs = view.runs().unwrap();
    assert!(runs.ran_at(FILES).unwrap() > runs.ran_at(CHECKS).unwrap());
}

#[test]
fn a_carrier_is_overdue_past_ten_change_records_made_since_it_ran_and_not_at_ten() {
    let mut design = Design::new();
    design.record_changes(30);
    design.files_reconciled();
    design.checks_reconciled();
    holds_none(&design.loop_status());
    design.record_changes(10);
    holds_none(&design.loop_status());
    design.record_changes(1);
    assert_eq!(
        rows(&design.loop_status()),
        [
            (FILES.to_string(), 11, true, false),
            (CHECKS.to_string(), 11, true, false)
        ]
    );
    // One run again clears only its own row; the field stays while the other is overdue.
    design.checks_reconciled();
    design.record_changes(2);
    assert_eq!(
        rows(&design.loop_status()),
        [
            (FILES.to_string(), 13, true, false),
            (CHECKS.to_string(), 2, false, false)
        ]
    );
}

#[test]
fn clean_is_false_while_a_carrier_is_overdue() {
    let mut design = Design::new();
    design.record_changes(11);
    let reply = design.loop_status();
    assert_eq!(reply["clean"], false);
    assert_eq!(reply[FIELD]["reads_clean"], false);
    assert!(
        reply[FIELD]["clean_note"]
            .as_str()
            .unwrap()
            .contains("`clean` is false")
    );
    // Nothing of reflow2's reply names the carriers: no line of `next` says a carrier is overdue.
    assert!(
        !reply["next"]
            .as_array()
            .unwrap()
            .iter()
            .any(|line| line.as_str().unwrap_or_default().contains("overdue"))
    );
}

#[test]
fn no_open_question_is_not_an_all_clear_while_a_carrier_is_overdue() {
    let said = "an overdue comparison with the build";
    let mut design = Design::new();
    design.record_changes(10);
    let hint = |design: &Design| {
        let reply = design.call("open_questions", &json!({}));
        assert_eq!(reply["count"], 0);
        reply["loop_hint"].as_str().unwrap().to_string()
    };
    assert!(!hint(&design).contains(said));
    design.record_changes(1);
    let now = hint(&design);
    assert!(
        now.contains("not an all-clear") && now.contains(said),
        "{now}"
    );
}

#[test]
fn an_import_clears_the_marks() {
    let mut design = Design::new();
    design.record_changes(11);
    design.files_reconciled();
    design.checks_reconciled();
    holds_none(&design.loop_status());
    // The design's own export, with one record more, brought back in: what the import brought was reconciled
    // nowhere here.
    let mut doc = design.call("export_graph", &json!({}));
    doc["nodes"].as_array_mut().unwrap().push(json!({
        "node_type": "Artifact", "node_id": "art:smoker",
        "properties": {"name": "art:smoker", "path": "src/smoker.rs"}}));
    let doc: ExportDocument = serde_json::from_value(doc).unwrap();
    exchange::import(
        design.open().design(),
        &doc,
        ImportOptions {
            merge: true,
            ..ImportOptions::default()
        },
        &tools::on_exchange::settling(),
        &mut tools::on_exchange::keeping_earlier::<tools::AsItRuns>(),
        WriterFacts::nobody("a test"),
        Duration::from_secs(10),
    )
    .unwrap();
    let view = design.open().design().view();
    let runs = view.runs().unwrap();
    assert_eq!((runs.ran_at(FILES), runs.ran_at(CHECKS)), (None, None));
    assert_eq!(
        rows(&design.loop_status()),
        [
            (FILES.to_string(), 11, true, true),
            (CHECKS.to_string(), 11, true, true)
        ]
    );
}

/// The worked example interface 10 gives under the field's heading, as JSON.
fn the_worked_example() -> Value {
    let document = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/interfaces/10-the-tools-as-a-client-sees-them.md"),
    )
    .unwrap();
    let heading = "### `loop_status`: the reply field `carriers_overdue`";
    let part = &document[document.find(heading).expect("the heading")..];
    let example = &part[part
        .find("**A worked example.**")
        .expect("the worked example")..];
    let block = example
        .split("```json\n")
        .nth(1)
        .and_then(|rest| rest.split("\n```").next())
        .expect("the example's JSON");
    serde_json::from_str(block).expect("the example is JSON")
}

#[test]
fn the_interfaces_worked_example_is_what_the_loop_reading_answers() {
    let mut design = Design::new();
    design.record_changes(9);
    design.checks_reconciled();
    design.record_changes(3);
    let reply = design.loop_status();
    assert_eq!(reply[FIELD], the_worked_example());
    // And as it says after: the comparison of the files, recording nothing, clears the field.
    design.files_reconciled();
    holds_none(&design.loop_status());
}
