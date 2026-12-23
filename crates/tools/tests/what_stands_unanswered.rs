//! What stands unanswered in the whole design, as the gap list, the loop's reading and an export say it, through
//! the served tools and on a stored design: step 4 of the increment "a change leaves something owed" (interface 10,
//! section 11, "`detect_gaps` and `loop_status`: the reply field `unanswered`" and "`export_graph`: the reply field
//! `unanswered_left_out`"; detailed design 11, "What stands unanswered, in three replies").
//!
//! Each call is made as the call path makes it, the argument check and then the handler. The design is held in a
//! store on disk when the tests are built with the `rocksdb` feature, and in memory otherwise. reflow2 0.105.0 has
//! no such field, so there is no answer of reflow2's to set these beside: what reflow2 answers is held by the
//! comparisons, which take the fields off by name and are made on designs where nothing stands unanswered. What is
//! held here is flo2-core's own: the interface's worked example, read out of the document, field for field; that a
//! reply holds the field when something stands unanswered and none when nothing does; that an answer in words, given
//! with the ids a row carries, clears the row; that `clean` is reflow2's while the field says the design does not
//! read clean; the export's count, without the times and not with them; a link drawn behind a source whose words did
//! not change; the cut to a share of `budget_chars`; a scoped list; and a reading out of time.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use checks::Until;
use checks::reports::loop_status::loop_status_for;
use graph::{Expect, Properties, Reader, Value as GraphValue, WriterFacts};
use serde_json::{Value, json};
use tools::assemble::{Assembled, key_spaces, put_together};
use tools::increment::Wrote;
use tools::left_unanswered::after_a_write;

#[path = "shared/added.rs"]
#[allow(dead_code)]
mod added;

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;

/// The time every record here is first written at, before the clock is moved on.
const SET_UP: &str = "2026-12-18T09:00:00.000000Z";

/// The field of `detect_gaps`' and `loop_status`' replies, and of `export_graph`'s.
const FIELD: &str = "unanswered";
const LEFT_OUT: &str = "unanswered_left_out";

/// A design in a store, the clock its times are read from, which the test moves, and the folder it is held in when
/// it is on disk, removed when the design is dropped.
struct Design {
    open: Option<Assembled>,
    clock: Arc<Mutex<String>>,
    folder: Option<PathBuf>,
}

/// A folder of its own for each design on disk.
static FOLDERS: AtomicUsize = AtomicUsize::new(0);

impl Design {
    fn new() -> Self {
        let folder = cfg!(feature = "rocksdb").then(|| {
            std::env::temp_dir().join(format!(
                "flo2-core-what-stands-unanswered-{}-{}",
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
            Some(("0123456789abcdef".into(), "what stands unanswered".into())),
        )
        .unwrap();
        let clock = Arc::new(Mutex::new(SET_UP.to_string()));
        let read = Arc::clone(&clock);
        open.design()
            .set_clock(Arc::new(move || read.lock().unwrap().clone()));
        Design {
            open: Some(open),
            clock,
            folder,
        }
    }

    fn open(&self) -> &Assembled {
        self.open.as_ref().expect("the design is open")
    }

    /// Move the clock to `time`.
    fn at(&self, time: &str) {
        *self.clock.lock().unwrap() = time.to_string();
    }

    fn batch(&self) -> graph::Batch {
        self.open()
            .design()
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap()
    }

    /// A record put directly, with the text properties given: what another session wrote.
    fn put(&self, record_type: &str, id: &str, pairs: &[(&str, &str)]) {
        let mut batch = self.batch();
        let properties: Properties = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), GraphValue::String(v.to_string())))
            .collect();
        batch
            .put_record(record_type, id, properties, Expect::Either)
            .unwrap();
        batch.commit().unwrap();
    }

    /// A link put directly, each end given with its type.
    fn link(&self, link_type: &str, from: (&str, &str), to: (&str, &str)) {
        let mut batch = self.batch();
        // A function here is all of its need, and says so: what a link leaves unsaid has a field and tests of its own.
        let says = match link_type {
            "SATISFIES" => graph::props! {"coverage" => "full"},
            _ => Properties::new(),
        };
        batch
            .put_link(link_type, from.0, from.1, to.0, to.1, says)
            .unwrap();
        batch.commit().unwrap();
    }

    /// A record marked as having answered now, as an accepted checksum or a recorded run marks it.
    fn answered(&self, record_type: &str, id: &str) {
        let mut batch = self.batch();
        batch.mark_answered(record_type, id).unwrap();
        batch.commit().unwrap();
    }

    /// One call of a served tool, as the call path makes it; its reply, which must be data.
    fn call(&self, tool: &str, args: &Value) -> Value {
        replay::call(self.open(), tool, args)
            .answer
            .unwrap_or_else(|e| panic!("{tool} answered no data: {e}"))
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

/// The design the worked example starts from, the one of step 3's example: two requirements delivered by one
/// function, with two files that build it and a check drawn straight to the first requirement, all written at nine
/// o'clock; the frame's checksum accepted five seconds later.
fn the_examples_design() -> Design {
    let design = Design::new();
    for id in ["req:hive", "req:honey"] {
        design.put(
            "Requirement",
            id,
            &[("name", id), ("statement", "The hive holds ten frames.")],
        );
    }
    design.put(
        "Capability",
        "cap:keeps-bees",
        &[("name", "Keeps bees"), ("description", "Keeps bees.")],
    );
    for id in ["req:hive", "req:honey"] {
        design.link(
            "SATISFIES",
            ("Capability", "cap:keeps-bees"),
            ("Requirement", id),
        );
    }
    for id in ["art:frame", "art:smoker"] {
        design.put("Artifact", id, &[("name", id), ("path", id)]);
        design.link(
            "REALIZES",
            ("Artifact", id),
            ("Capability", "cap:keeps-bees"),
        );
    }
    design.put(
        "Verification",
        "ver:hive-inspected",
        &[("name", "The hive is inspected"), ("status", "planned")],
    );
    design.link(
        "VERIFIES",
        ("Verification", "ver:hive-inspected"),
        ("Requirement", "req:hive"),
    );
    design.at("2026-12-18T09:00:05.000000Z");
    design.answered("Artifact", "art:frame");
    design
}

/// The sources a field lists, each with the ids of its items.
fn rows(field: &Value) -> Vec<(String, Vec<String>)> {
    field["sources"]
        .as_array()
        .expect("the field lists its sources")
        .iter()
        .map(|row| {
            (
                row["source"].as_str().unwrap().to_string(),
                row["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|item| item["id"].as_str().unwrap().to_string())
                    .collect(),
            )
        })
        .collect()
}

fn listed(rows: &[(&str, &[&str])]) -> Vec<(String, Vec<String>)> {
    rows.iter()
        .map(|(source, items)| {
            (
                source.to_string(),
                items.iter().map(|i| i.to_string()).collect(),
            )
        })
        .collect()
}

/// Every source of `design` answered in words, "wording only", with the ids the gap list hands out.
fn answer_everything(design: &Design) {
    let reply = design.call("detect_gaps", &json!({}));
    let Some(field) = reply.get(FIELD) else {
        return;
    };
    let gaps: Vec<Value> = field["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            json!({"gap_id": row["wording_only_gap_id"], "affected_ids": [row["source"]],
                   "reason": "Wording only: the sentence was made shorter and asks for nothing new."})
        })
        .collect();
    design.call("acknowledge_gaps", &json!({ "gaps": gaps }));
}

// =================================================================================================================
// The document
// =================================================================================================================

const THE_FIELD: &str = "`detect_gaps` and `loop_status`: the reply field `unanswered`";
const THE_EXAMPLE: &str = "**A worked example.**";

/// The part of interface 10 under a heading, up to the next heading of its level.
fn under(heading: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/interfaces/10-the-tools-as-a-client-sees-them.md");
    let document =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let heading = format!("\n### {heading}\n");
    let part = &document[document
        .find(&heading)
        .unwrap_or_else(|| panic!("interface 10 has no heading {heading:?}"))
        + heading.len()..];
    part[..part.find("\n### ").unwrap_or(part.len())].to_string()
}

/// The worked example: each call a tool, its arguments, and the added fields its reply holds, each by name, null
/// for one it does not hold.
fn the_worked_example() -> Vec<(String, Value, serde_json::Map<String, Value>)> {
    let part = under(THE_FIELD);
    let part = &part[part
        .find(THE_EXAMPLE)
        .expect("interface 10 gives a worked example")..];
    let block = part
        .split("```json\n")
        .nth(1)
        .and_then(|rest| rest.split("\n```").next())
        .expect("the worked example is a JSON block");
    let calls: Value = serde_json::from_str(block)
        .unwrap_or_else(|e| panic!("the worked example is not JSON: {e}"));
    calls
        .as_array()
        .expect("a list of calls")
        .iter()
        .map(|call| {
            let keys: Vec<&String> = call.as_object().unwrap().keys().collect();
            assert_eq!(keys, ["arguments", "fields", "tool"]);
            (
                call["tool"].as_str().unwrap().to_string(),
                call["arguments"].clone(),
                call["fields"].as_object().unwrap().clone(),
            )
        })
        .collect()
}

/// The worked example, called as the document gives it: each reply holds each added field the document shows, and
/// none it shows as null.
#[test]
fn the_worked_example_is_answered_field_for_field() {
    let design = the_examples_design();
    let example = the_worked_example();
    assert!(example.len() >= 4);
    for (at, (tool, arguments, fields)) in example.iter().enumerate() {
        design.at(&format!("2026-12-18T09:00:{:02}.000000Z", 10 + 10 * at));
        let reply = design.call(tool, arguments);
        for (name, shown) in fields {
            assert_eq!(
                reply.get(name).cloned().unwrap_or(Value::Null),
                *shown,
                "call {at}, {tool}, `{name}`: the reply's (left) and the document's (right)"
            );
        }
    }
}

/// Each field is there while something stands unanswered and gone once nothing does, and the reply is then what
/// the tool answers with no added field: nothing of it names one, and every other field is as it was.
#[test]
fn each_field_is_there_while_something_stands_unanswered_and_gone_when_nothing_does() {
    let design = the_examples_design();
    design.at("2026-12-18T09:00:10.000000Z");
    let reworded =
        json!({"node_id": "req:hive", "field": "statement", "old": "ten", "new": "twelve"});
    design.call("replace_text", &reworded);
    let gaps = design.call("detect_gaps", &json!({}));
    assert_eq!(
        rows(&gaps[FIELD]),
        listed(&[
            (
                "req:hive",
                &["art:frame", "art:smoker", "ver:hive-inspected"]
            ),
            ("req:honey", &["art:smoker"]),
        ])
    );
    assert_eq!(gaps[FIELD]["source_count"], 2);
    assert_eq!(gaps[FIELD]["item_count"], 4);
    let status = design.call("loop_status", &json!({}));
    assert_eq!(rows(&status[FIELD]), rows(&gaps[FIELD]));
    assert_eq!(status[FIELD]["reads_clean"], false);
    let export = design.call("export_graph", &json!({}));
    assert!(export.get(LEFT_OUT).is_some());
    // Beside the field, no top field that is neither reflow2's nor named in the one place (step 5).
    for (tool, reply) in [("detect_gaps", &gaps), ("loop_status", &status)] {
        assert_eq!(added::unnamed(tool, reply), Vec::<String>::new(), "{tool}");
    }

    design.at("2026-12-18T09:00:20.000000Z");
    answer_everything(&design);
    for (tool, field) in [
        ("detect_gaps", FIELD),
        ("loop_status", FIELD),
        ("export_graph", LEFT_OUT),
    ] {
        let reply = design.call(tool, &json!({}));
        assert!(reply.get(field).is_none(), "{tool}");
        assert_eq!(added::without_added(tool, reply.clone()), reply, "{tool}");
        // The export, set beside this one, which is reflow2's (section 8): the designs the files under `captured/`
        // hold keep four of the top fields of reflow2's document, so they cannot say which are reflow2's.
        if tool == "export_graph" {
            assert_eq!(
                added::unnamed_beside(tool, &export, &reply),
                Vec::<String>::new()
            );
        }
    }
}

/// The ids a row carries are taken by `acknowledge_gaps`: "looked at" for one item leaves it out of the next list,
/// and "wording only" for the source takes its row off.
#[test]
fn an_answer_in_words_given_with_a_rows_ids_clears_it() {
    let design = the_examples_design();
    design.at("2026-12-18T09:00:10.000000Z");
    design.call(
        "replace_text",
        &json!({"node_id": "req:hive", "field": "statement", "old": "ten", "new": "twelve"}),
    );
    let field = design.call("detect_gaps", &json!({}))[FIELD].clone();
    let hive = &field["sources"][0];
    assert_eq!(hive["source"], "req:hive");
    let smoker = &hive["items"][1];
    assert_eq!(smoker["id"], "art:smoker");
    design.at("2026-12-18T09:00:20.000000Z");
    design.call(
        "acknowledge_gaps",
        &json!({"gaps": [{"gap_id": smoker["gap_id"], "affected_ids": ["art:smoker", "req:hive"],
                "reason": "Looked at, no change needed: the smoker is as the requirement now says."}]}),
    );
    let field = design.call("detect_gaps", &json!({}))[FIELD].clone();
    assert_eq!(
        rows(&field),
        listed(&[
            ("req:hive", &["art:frame", "ver:hive-inspected"]),
            ("req:honey", &["art:smoker"]),
        ])
    );
    design.call(
        "acknowledge_gaps",
        &json!({"gaps": [{"gap_id": field["sources"][1]["wording_only_gap_id"], "affected_ids": ["req:honey"],
                "reason": "Wording only: the sentence was made shorter and asks for nothing new."}]}),
    );
    let field = design.call("loop_status", &json!({}))[FIELD].clone();
    assert_eq!(
        rows(&field),
        listed(&[("req:hive", &["art:frame", "ver:hive-inspected"])])
    );
    assert_eq!(field["item_count"], 2);
}

/// `clean` is the one reflow2's reading gives, whatever stands unanswered, while the field beside it says the
/// design does not read clean. The reading is asked of `checks` directly here, as reflow2's report is.
#[test]
fn clean_is_reflow2s_while_the_field_says_the_design_does_not_read_clean() {
    let design = the_examples_design();
    design.at("2026-12-18T09:00:10.000000Z");
    design.call(
        "replace_text",
        &json!({"node_id": "req:hive", "field": "statement", "old": "ten", "new": "twelve"}),
    );
    let reply = design.call("loop_status", &json!({}));
    let view = design.open().design().view();
    let reflow2s = loop_status_for(&view, &design.open().views().of(&view), None, Until::none())
        .unwrap()
        .clean;
    assert_eq!(reply["clean"], reflow2s);
    assert_eq!(reply[FIELD]["reads_clean"], false);
    assert!(
        reply[FIELD]["clean_note"]
            .as_str()
            .unwrap()
            .contains("until flo2-core is through build 8")
    );
    // Nothing of reflow2's reply moved: no line of `next` names what stands unanswered.
    assert!(
        reply["next"]
            .as_array()
            .unwrap()
            .iter()
            .all(|line| !line.as_str().unwrap_or("").contains("unanswered"))
    );
}

/// An export that does not carry the two times says how many items it leaves out, in the reply or the receipt of a
/// file written; one that carries them says nothing more.
#[test]
fn an_export_without_the_times_counts_what_it_leaves_out_and_one_with_them_does_not() {
    let design = the_examples_design();
    let counted = json!({"source_count": 2, "item_count": 3});
    for arguments in [
        json!({}),
        json!({"stamps": true}),
        json!({"words_and_answer_stamps": true}),
    ] {
        let reply = design.call("export_graph", &arguments);
        assert_eq!(reply[LEFT_OUT]["source_count"], counted["source_count"]);
        assert_eq!(reply[LEFT_OUT]["item_count"], counted["item_count"]);
        // The document is as it was: the field is no part of what an import reads.
        let mut document = reply.clone();
        document.as_object_mut().unwrap().remove(LEFT_OUT);
        let doc: exchange::ExportDocument = serde_json::from_value(reply).unwrap();
        assert_eq!(doc.to_value().unwrap(), document);
    }
    let with = design.call(
        "export_graph",
        &json!({"stamps": true, "words_and_answer_stamps": true}),
    );
    assert!(with.get(LEFT_OUT).is_none());

    let file = std::env::temp_dir().join(format!(
        "flo2-core-what-stands-unanswered-{}.json",
        std::process::id()
    ));
    let receipt = design.call("export_graph", &json!({"path": file.display().to_string()}));
    assert_eq!(receipt[LEFT_OUT]["item_count"], counted["item_count"]);
    let written = std::fs::read_to_string(&file).unwrap();
    std::fs::remove_file(&file).unwrap();
    assert!(!written.contains(LEFT_OUT), "the file holds no such field");
}

/// A file drawn behind a function after everything behind its requirements answered: the requirements' words did
/// not change, so the write's own field, which reads only the sources the write changed, says nothing, and the gap
/// list names the file behind both requirements.
#[test]
fn a_link_drawn_behind_an_unchanged_source_shows_in_the_gap_list() {
    let design = the_examples_design();
    design.at("2026-12-18T09:00:10.000000Z");
    design.answered("Artifact", "art:smoker");
    design.answered("Verification", "ver:hive-inspected");
    assert!(design.call("detect_gaps", &json!({})).get(FIELD).is_none());
    design.at("2026-12-18T09:00:20.000000Z");
    design.put(
        "Artifact",
        "art:veil",
        &[("name", "art:veil"), ("path", "art:veil")],
    );
    let drawn = replay::call(
        design.open(),
        "create_edge",
        &json!({"edge_type": "REALIZES", "from_id": "art:veil", "to_id": "cap:keeps-bees"}),
    );
    assert!(drawn.committed);
    let view = design.open().design().view();
    let list = graph::ChangeList {
        before: view.commit_number(),
        after: view.commit_number(),
        entries: vec![graph::Change::LinkCreated {
            link_type: "REALIZES".into(),
            from: "art:veil".into(),
            to: "cap:keeps-bees".into(),
        }],
    };
    assert_eq!(after_a_write(&view, &Wrote::Changes(list)).0, None);
    let field = design.call("detect_gaps", &json!({}))[FIELD].clone();
    assert_eq!(
        rows(&field),
        listed(&[("req:hive", &["art:veil"]), ("req:honey", &["art:veil"])])
    );
}

/// Many sources: five are listed, the rest counted, and the counts are whole. A smaller `budget_chars` lists fewer,
/// down to none, and the counts are still whole.
#[test]
fn the_field_lists_five_sources_within_a_quarter_of_budget_chars_and_counts_them_all() {
    let design = Design::new();
    for n in 0..7 {
        let requirement = format!("req:frame-{n}");
        design.put(
            "Requirement",
            &requirement,
            &[("name", &requirement), ("statement", "A frame holds.")],
        );
        let file = format!("art:frame-{n}");
        let function = format!("cap:frame-{n}");
        design.put(
            "Capability",
            &function,
            &[("name", &function), ("description", "Holds.")],
        );
        design.link(
            "SATISFIES",
            ("Capability", &function),
            ("Requirement", &requirement),
        );
        design.put("Artifact", &file, &[("name", &file), ("path", &file)]);
        design.link("REALIZES", ("Artifact", &file), ("Capability", &function));
    }
    let field = design.call("detect_gaps", &json!({}))[FIELD].clone();
    assert_eq!(field["source_count"], 7);
    assert_eq!(field["item_count"], 7);
    assert_eq!(field["sources"].as_array().unwrap().len(), 5);
    assert_eq!(field["not_shown"], 2);
    assert!(field["full_list"].is_string());
    let mut listed_before = usize::MAX;
    for budget in [8_000_u64, 4_000, 2_000, 400] {
        let field = design.call("detect_gaps", &json!({"budget_chars": budget}))[FIELD].clone();
        let listed = field["sources"].as_array().unwrap().len();
        assert!(listed <= listed_before, "{budget}");
        listed_before = listed;
        let size = serde_json::to_string(&field).unwrap().len() as u64;
        assert!(listed == 0 || size <= budget / 4, "{budget}: {size}");
        assert_eq!(field["source_count"], 7);
        assert_eq!(field["not_shown"], 7 - listed);
    }
    assert_eq!(listed_before, 0);
}

/// With `scope`, the field counts and lists only the sources in scope, or with an item in it.
#[test]
fn a_scoped_gap_list_says_what_stands_unanswered_in_its_scope() {
    let design = the_examples_design();
    design.put(
        "Requirement",
        "req:wax",
        &[("name", "req:wax"), ("statement", "The wax is kept.")],
    );
    design.put(
        "Verification",
        "ver:wax-weighed",
        &[("name", "The wax is weighed"), ("status", "planned")],
    );
    design.link(
        "VERIFIES",
        ("Verification", "ver:wax-weighed"),
        ("Requirement", "req:wax"),
    );
    let whole = design.call("detect_gaps", &json!({}))[FIELD].clone();
    assert_eq!(whole["source_count"], 3);
    let scoped =
        design.call("detect_gaps", &json!({"scope": "req:wax", "depth": 1}))[FIELD].clone();
    assert_eq!(rows(&scoped), listed(&[("req:wax", &["ver:wax-weighed"])]));
    assert_eq!(scoped["source_count"], 1);
}

/// A loop reading whose time is used before the reading ends says so in the field, and nothing else in it.
#[test]
fn a_loop_reading_out_of_time_says_the_field_was_not_read() {
    let design = the_examples_design();
    let reply = design.call("loop_status", &json!({"time_budget_ms": 0}));
    let field = reply[FIELD].as_object().expect("the field");
    assert_eq!(field.len(), 1);
    assert!(
        field["not_computed"]
            .as_str()
            .unwrap()
            .contains("time_budget_ms")
    );
}
