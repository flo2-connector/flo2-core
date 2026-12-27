//! What a write left unanswered, through the served tools and on a real design: step 3 of the increment "a change
//! leaves something owed" (interface 10, section 11, "Every write: the reply field `left_unanswered`"; detailed
//! design 11, "An addition on every write").
//!
//! Each write is made as the call path makes it: the argument check, then the handler in a batch of its own that is
//! committed on a reply, and then the one function the call path's stage 12 asks for this field, handed a view of
//! the design after the commit and the commit's list of changes. reflow2 0.105.0 has no such field, so there is no
//! answer of reflow2's to set these beside. What is held here is flo2-core's own: the interface's worked example,
//! read out of the document, field for field; an exact count, a count that reads "or more", and the first five
//! items; that the ids the field hands out are taken by `acknowledge_gaps` and clear what they name; an allowance
//! spent before the first item; many sources in one write; that a write which leaves nothing unanswered, or changes
//! no source's words, gets no field, so its reply is what it was; the field when nothing could be read; and that
//! what the reading reads is held to the allowance, counted at the store.
//!
//! The stage itself, on every tool that writes and through the program, is held in
//! `crates/host/tests/the_current_increment.rs`, and what it reads beside the rest of a call in
//! `crates/host/tests/reads_do_not_grow.rs`. The reading alone, on stand-ins, is held in
//! `crates/checks/tests/unanswered_behind_a_source.rs`.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use graph::stand_in::StandInReader;
use graph::{
    Change, ChangeList, Expect, Properties, ReadKind, Reader, Value as GraphValue, WriterFacts,
};
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::increment::Wrote;
use tools::left_unanswered::{ALLOWANCE, FIELD, after_a_write};
use tools::list::captured_entry;
use tools::served::{Files, Given, Handler, Session};
use tools::served_tool;
use tools::{assemble::Assembled, key_spaces, put_together};

#[path = "shared/added.rs"]
#[allow(dead_code)]
mod added;

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;

/// The time every record of a design here is first written at, before the clock is moved on.
const SET_UP: &str = "2026-12-17T09:00:00.000000Z";

/// A design in memory and the clock its times are read from, which the test moves.
struct Design {
    open: Assembled,
    clock: Arc<Mutex<String>>,
}

impl Design {
    fn new() -> Self {
        let store = store::Store::open(
            &store::Place::Memory,
            &key_spaces(),
            store::OpenMode::MakeNew,
        )
        .unwrap();
        let open = put_together(
            &store::Place::Memory,
            store,
            Some(("0123456789abcdef".into(), "left unanswered".into())),
        )
        .unwrap();
        let clock = Arc::new(Mutex::new(SET_UP.to_string()));
        let read = Arc::clone(&clock);
        open.design()
            .set_clock(Arc::new(move || read.lock().unwrap().clone()));
        Design { open, clock }
    }

    /// Move the clock to `time`.
    fn at(&self, time: &str) {
        *self.clock.lock().unwrap() = time.to_string();
    }

    fn batch(&self) -> graph::Batch {
        self.open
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
        batch
            .put_link(link_type, from.0, from.1, to.0, to.1, Properties::new())
            .unwrap();
        batch.commit().unwrap();
    }

    /// A record marked as having answered now, as an accepted checksum or a recorded run marks it.
    fn answered(&self, record_type: &str, id: &str) {
        let mut batch = self.batch();
        batch.mark_answered(record_type, id).unwrap();
        batch.commit().unwrap();
    }

    /// What the store has read so far: the values it copied out and the keys it passed over.
    fn read_so_far(&self) -> u64 {
        let stats = self.open.design().store_stats();
        stats.values_copied_out + stats.keys_passed_over
    }

    /// What stage 12 answers for a write that changed what `wrote` says, on the design as it stands now: the field,
    /// what the store read for it, and what the reading took of its allowance. The text index's follower is waited
    /// for first, so that nothing it reads on its own thread is counted.
    fn left(&self, wrote: &Wrote) -> Left {
        self.open.search().wait_confirmed().unwrap();
        let view = self.open.design().view();
        let before = self.read_so_far();
        let (field, took) = after_a_write::<tools::AsItRuns>(&view, wrote);
        let read = self.read_so_far() - before;
        assert!(
            read <= took,
            "the store read {read}, and the reading took {took}"
        );
        Left { field, read, took }
    }

    /// One call of a tool that writes, as the call path makes it: the reply with the field put on as stage 12 puts
    /// it, what the write changed, and the stored items the reading read.
    fn write(&self, tool: &str, args: &Value) -> Written {
        let mut args: Map<String, Value> = args.as_object().cloned().expect("arguments");
        let entry = captured_entry(tool).unwrap_or_else(|| panic!("no tool `{tool}`"));
        let violations = check(&entry.input_schema, &args);
        assert!(
            violations.is_empty(),
            "{tool}: {}",
            refusal(tool, &violations, Transport::Session)
        );
        args.remove("echo");
        let identity = self.open.design().identity();
        let given = Given {
            args,
            design: &identity,
            views: self.open.views(),
            search: self.open.search(),
            budget_chars: None,
            files: Files::Served,
            today: "2026-12-17".into(),
            transport: Transport::Session,
            session: Session::default(),
        };
        let Handler::Writes(handler) = served_tool(tool).unwrap().handler else {
            panic!("`{tool}` does not write in a batch of the call path's");
        };
        let mut batch = self.batch();
        let Answer::Reply(Reply::Data(mut reply)) = handler(&given, &mut batch) else {
            panic!("`{tool}` did not answer with data");
        };
        let wrote = Wrote::Changes(batch.commit().unwrap().changes);
        let handlers = reply.clone();
        let Left { field, read, took } = self.left(&wrote);
        if let Some(field) = &field {
            reply.insert(FIELD.into(), field.clone());
        }
        Written {
            reply: Value::Object(reply),
            handlers: Value::Object(handlers),
            field,
            wrote,
            read,
            took,
        }
    }
}

/// What stage 12 answered for one write.
#[derive(Debug, PartialEq)]
struct Left {
    /// The field.
    field: Option<Value>,
    /// What the store read for it: the values it copied out and the keys it passed over.
    read: u64,
    /// What the reading took of its allowance, which `callpath` counts for it.
    took: u64,
}

/// What one write answered.
struct Written {
    /// The reply, with the field when there is one.
    reply: Value,
    /// The reply as the handler answered it.
    handlers: Value,
    /// The field.
    field: Option<Value>,
    /// What the write changed, as stage 12 is handed it.
    wrote: Wrote,
    /// What the store read for the field.
    read: u64,
    /// What the reading took of its allowance.
    took: u64,
}

/// A requirement put directly.
fn requirement(design: &Design, id: &str) {
    design.put(
        "Requirement",
        id,
        &[("name", id), ("statement", &format!("{id} holds."))],
    );
}

/// A function that delivers `requirement`, built by `files` files with ids `art:<tag>-<n>`, put directly.
fn delivered_by(design: &Design, requirement: &str, function: &str, tag: &str, files: usize) {
    design.put(
        "Capability",
        function,
        &[("name", function), ("description", function)],
    );
    design.link(
        "SATISFIES",
        ("Capability", function),
        ("Requirement", requirement),
    );
    for n in 0..files {
        let file = format!("art:{tag}-{n:03}");
        design.put("Artifact", &file, &[("name", &file), ("path", &file)]);
        design.link("REALIZES", ("Artifact", &file), ("Capability", function));
    }
}

/// The statement of `id` changed through the served tool.
fn reworded(design: &Design, id: &str) -> Written {
    design.write(
        "replace_text",
        &json!({"node_id": id, "field": "statement", "old": "holds.", "new": "holds, as reworded."}),
    )
}

fn ids(row: &Value) -> Vec<&str> {
    row["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["id"].as_str().unwrap())
        .collect()
}

// =================================================================================================================
// The document
// =================================================================================================================

const THE_FIELD: &str = "Every write: the reply field `left_unanswered`";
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

/// The worked example: each call a tool, its arguments, and the field its reply holds, or null for none.
fn the_worked_example() -> Vec<(String, Value, Value)> {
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
            assert_eq!(keys, ["arguments", FIELD, "tool"]);
            (
                call["tool"].as_str().unwrap().to_string(),
                call["arguments"].clone(),
                call[FIELD].clone(),
            )
        })
        .collect()
}

/// The design the worked example starts from: two requirements delivered by one function, with two files that
/// build it and a check drawn straight to the first requirement, all written at nine o'clock; the frame's checksum
/// accepted five seconds later.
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
    design.at("2026-12-17T09:00:05.000000Z");
    design.answered("Artifact", "art:frame");
    design
}

/// The worked example, called as the document gives it: each reply holds the field the document shows, and nothing
/// else of it differs from the handler's reply. A call the document shows with no field gets none.
#[test]
fn the_worked_example_is_answered_field_for_field() {
    let design = the_examples_design();
    let example = the_worked_example();
    assert!(!example.is_empty());
    for (at, (tool, arguments, shown)) in example.iter().enumerate() {
        design.at(&format!("2026-12-17T09:00:{:02}.000000Z", 10 + 10 * at));
        let written = design.write(tool, arguments);
        assert_eq!(
            written.field.clone().unwrap_or(Value::Null),
            *shown,
            "call {at}, {tool}: the reply's field (left) and the document's (right)"
        );
        let mut reply = written.reply.clone();
        reply.as_object_mut().unwrap().remove(FIELD);
        assert_eq!(reply, written.handlers, "call {at}, {tool}");
    }
}

/// The ids the field hands out are the ones `acknowledge_gaps` takes: "looked at" given for one item leaves it out
/// of what the same write's list is read as now, and "wording only" for the source leaves nothing, so the field is
/// absent. Each is told as an answer in the tool's reply.
#[test]
fn the_ids_the_field_hands_out_are_taken_by_acknowledge_gaps_and_clear() {
    let design = the_examples_design();
    let (tool, arguments, _) = the_worked_example().remove(0);
    design.at("2026-12-17T09:00:10.000000Z");
    let written = design.write(&tool, &arguments);
    let field = written.field.expect("the field");
    let row = &field["sources"][0];
    assert_eq!(ids(row), ["art:frame", "art:smoker", "ver:hive-inspected"]);
    let smoker = &row["items"][1];
    design.at("2026-12-17T09:00:20.000000Z");
    let reply = replay::call(
        &design.open,
        "acknowledge_gaps",
        &json!({"gaps": [{"gap_id": smoker["gap_id"], "affected_ids": ["art:smoker", "req:hive"],
                "reason": "Looked at, no change needed: the smoker is as the requirement now says."}]}),
    )
    .answer
    .expect("the acknowledgement is taken");
    assert_eq!(reply["recorded_answers"][0]["item"], "art:smoker");
    let again = design
        .left(&written.wrote)
        .field
        .expect("two items still stand");
    assert_eq!(again["sources"][0]["count"], 2);
    assert_eq!(
        ids(&again["sources"][0]),
        ["art:frame", "ver:hive-inspected"]
    );

    let reply = replay::call(
        &design.open,
        "acknowledge_gaps",
        &json!({"gaps": [{"gap_id": row["wording_only_gap_id"], "affected_ids": ["req:hive"],
                "reason": "Wording only: the sentence was made shorter and asks for nothing new."}]}),
    )
    .answer
    .expect("the acknowledgement is taken");
    assert_eq!(reply["recorded_answers"][0]["all"], true);
    assert_eq!(design.left(&written.wrote).field, None);
}

/// Behind one function with seven files the count is seven, exactly: `or_more` is false and the items are the
/// first five by id. Behind forty functions with a file each the allowance ends the walk, and the count is what it
/// read, with `or_more` true. What the reading read is never more than the allowance.
#[test]
fn the_count_is_exact_or_reads_or_more_and_the_first_five_are_named() {
    let design = Design::new();
    requirement(&design, "req:seven");
    delivered_by(&design, "req:seven", "cap:seven", "seven", 7);
    let written = reworded(&design, "req:seven");
    let row = &written.field.expect("the field")["sources"][0];
    assert_eq!(
        (row["count"].clone(), row["or_more"].clone()),
        (json!(7), json!(false))
    );
    assert_eq!(
        ids(row),
        [
            "art:seven-000",
            "art:seven-001",
            "art:seven-002",
            "art:seven-003",
            "art:seven-004"
        ]
    );
    assert!(written.took < ALLOWANCE as u64, "{}", written.took);

    requirement(&design, "req:forty");
    for n in 0..40 {
        delivered_by(
            &design,
            "req:forty",
            &format!("cap:forty-{n:03}"),
            &format!("forty-{n:03}"),
            1,
        );
    }
    let written = reworded(&design, "req:forty");
    let field = written.field.expect("the field");
    let row = &field["sources"][0];
    assert_eq!(row["or_more"], true);
    let count = row["count"].as_u64().unwrap();
    assert!(count > 5 && count < 40, "{count}");
    assert_eq!(ids(row).len(), 5);
    assert_eq!(ids(row)[0], "art:forty-000-000");
    assert!(field.get("sources_not_read").is_none());
    assert_eq!(written.took, ALLOWANCE as u64);
    assert!(written.read <= ALLOWANCE as u64, "{}", written.read);
}

/// An allowance spent before the first item: the source's row stands, with no item, a count of none and
/// `or_more` true, and the ids that answer for it in words.
#[test]
fn an_allowance_spent_before_the_first_item_leaves_the_row_with_none_and_or_more() {
    let design = Design::new();
    requirement(&design, "req:wide");
    for n in 0..ALLOWANCE + 10 {
        let function = format!("cap:wide-{n:03}");
        design.put(
            "Capability",
            &function,
            &[("name", &function), ("description", &function)],
        );
        design.link(
            "SATISFIES",
            ("Capability", &function),
            ("Requirement", "req:wide"),
        );
    }
    let written = reworded(&design, "req:wide");
    let row = &written.field.expect("the field")["sources"][0];
    assert_eq!(row["source"], "req:wide");
    assert_eq!(row["count"], 0);
    assert_eq!(row["or_more"], true);
    assert_eq!(row["items"], json!([]));
    assert!(
        row["wording_only_gap_id"]
            .as_str()
            .unwrap()
            .starts_with("gap:")
    );
    assert_eq!(written.took, ALLOWANCE as u64);
    assert!(written.read <= ALLOWANCE as u64, "{}", written.read);
}

/// Five sources in one write, each with one function and one file behind it: one allowance holds the five
/// readings, and each source has its row, in the order of the list. Then sixty sources in one write: the allowance
/// ends before the last of them, and those not come to are counted, the first five named from the list, with no
/// read. The changed come before the created.
#[test]
fn many_sources_in_one_write_share_one_allowance_and_those_not_read_are_counted() {
    let design = Design::new();
    let mut entries = Vec::new();
    for n in 0..60 {
        let id = format!("req:many-{n:03}");
        requirement(&design, &id);
        delivered_by(
            &design,
            &id,
            &format!("cap:many-{n:03}"),
            &format!("many-{n:03}"),
            1,
        );
        entries.push(Change::RecordChanged {
            record_type: "Requirement".into(),
            id,
            properties: vec!["statement".into()],
        });
    }
    let list = |entries: Vec<Change>| {
        Wrote::Changes(ChangeList {
            entries,
            ..ChangeList::default()
        })
    };
    let five = design.left(&list(entries[..5].to_vec()));
    let field = five.field.expect("the field");
    let sources: Vec<&str> = field["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["source"].as_str().unwrap())
        .collect();
    assert_eq!(
        sources,
        [
            "req:many-000",
            "req:many-001",
            "req:many-002",
            "req:many-003",
            "req:many-004"
        ]
    );
    assert!(
        field["sources"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["count"] == 1)
    );
    assert!(field.get("sources_not_read").is_none());
    println!(
        "TIME the reading, five sources with one file each: {} stored items read, {} taken of the allowance",
        five.read, five.took
    );
    assert!(five.took < ALLOWANCE as u64);

    // A created source is read after every changed one, whatever its place in the list.
    let mut mixed = vec![Change::RecordCreated {
        record_type: "Requirement".into(),
        id: "req:many-059".into(),
    }];
    mixed.extend(entries[..2].iter().cloned());
    let field = design.left(&list(mixed)).field;
    let order: Vec<&str> = field.as_ref().unwrap()["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["source"].as_str().unwrap())
        .collect();
    assert_eq!(order, ["req:many-000", "req:many-001", "req:many-059"]);

    let all = design.left(&list(entries.clone()));
    let field = all.field.expect("the field");
    let rows = field["sources"].as_array().unwrap();
    let not_read = &field["sources_not_read"];
    let count = not_read["count"].as_u64().unwrap() as usize;
    assert!(
        count > 0 && rows.len() + count == 60,
        "{} and {count}",
        rows.len()
    );
    let first: Vec<String> = (rows.len()..rows.len() + 5)
        .map(|n| format!("req:many-{n:03}"))
        .collect();
    assert_eq!(not_read["first"], json!(first));
    assert_eq!(all.took, ALLOWANCE as u64);
    assert!(all.read <= ALLOWANCE as u64, "{}", all.read);
}

/// A write that changed no source's words, or changed one with nothing unanswered behind it, gets no field: its
/// reply is the handler's. So does a source made new, with nothing behind it yet, and a file drawn behind a source
/// whose words the write did not change: that is read over the whole design, not in a write's reply.
#[test]
fn a_write_that_left_nothing_unanswered_gets_no_field() {
    let design = Design::new();
    requirement(&design, "req:alone");
    requirement(&design, "req:behind");
    delivered_by(&design, "req:behind", "cap:behind", "behind", 1);
    let writes = [
        (
            "add_requirement",
            json!({"id": "req:new", "name": "A new requirement", "statement": "Something new holds."}),
        ),
        (
            "add_capability",
            json!({"id": "cap:new", "name": "A new function", "description": "Does something new."}),
        ),
        (
            "replace_text",
            json!({"node_id": "req:alone", "field": "statement", "old": "holds.", "new": "holds now."}),
        ),
        (
            "replace_text",
            json!({"node_id": "cap:behind", "field": "description", "old": "cap:behind", "new": "It is behind."}),
        ),
        (
            "create_nodes",
            json!({"nodes": [{"node_type": "Requirement", "id": "req:new-1",
                              "props": {"name": "New 1", "statement": "One more holds."}},
                             {"node_type": "Artifact", "id": "art:new-1",
                              "props": {"name": "New file", "path": "new/file.txt"}}]}),
        ),
        // A file drawn behind `req:behind`, whose words this write does not change.
        (
            "create_edge",
            json!({"edge_type": "REALIZES", "from_id": "art:new-1", "to_id": "cap:behind"}),
        ),
    ];
    for (tool, arguments) in writes {
        let written = design.write(tool, &arguments);
        assert_eq!(written.field, None, "{tool}: {}", written.reply);
        assert_eq!(
            written.reply.to_string(),
            written.handlers.to_string(),
            "{tool}"
        );
    }
    // Nothing changed: nothing is read.
    assert_eq!(
        design.left(&Wrote::Nothing),
        Left {
            field: None,
            read: 0,
            took: 0
        }
    );
}

/// What cannot be read is said, and the write is never failed for it: an import, whose changes are not listed; a
/// list of more than 10,000 changes; and a reading that fails, with the failure.
#[test]
fn the_field_says_not_read_when_nothing_could_be_read() {
    let design = Design::new();
    let import = design.left(&Wrote::NotRead);
    assert_eq!((import.read, import.took), (0, 0));
    let field = import.field.expect("the field");
    assert_eq!(field.as_object().unwrap().len(), 1);
    assert!(field["not_read"].as_str().unwrap().contains("import"));

    let long = ChangeList {
        entries: (0..=graph::LIST_LIMIT)
            .map(|n| Change::RecordCreated {
                record_type: "Requirement".into(),
                id: format!("req:{n}"),
            })
            .collect(),
        ..ChangeList::default()
    };
    let long = design.left(&Wrote::Changes(long));
    assert_eq!((long.read, long.took), (0, 0));
    let field = long.field.expect("the field");
    assert_eq!(field.as_object().unwrap().len(), 1);
    assert!(field["not_read"].as_str().unwrap().contains("10,000"));

    let failing = StandInReader::new()
        .with_fulltext("Requirement", &["statement"])
        .failing(ReadKind::Stamps, None, "the disk gave out (made up)");
    let changed = Wrote::Changes(ChangeList {
        entries: vec![Change::RecordChanged {
            record_type: "Requirement".into(),
            id: "req:a".into(),
            properties: vec!["statement".into()],
        }],
        ..ChangeList::default()
    });
    let (field, took) = after_a_write::<tools::AsItRuns>(&failing, &changed);
    assert_eq!(took, ALLOWANCE as u64, "the whole allowance is counted");
    let field = field.expect("the field");
    assert_eq!(field.as_object().unwrap().len(), 1);
    let said = field["not_read"].as_str().unwrap();
    assert!(said.starts_with("The call was carried out"), "{said}");
    assert!(said.contains("the disk gave out (made up)"), "{said}");
}

/// The stored items the reading reads behind one function with one, five and twenty-five files: what it takes of
/// its allowance is the source's times and its record, the function's key, each file's key and times, and the two
/// kept back for a view's first looks; and what the store reads is never more. None of it reaches the allowance.
#[test]
fn what_the_reading_reads_follows_what_stands_behind_the_source() {
    let design = Design::new();
    let mut took = Vec::new();
    for files in [1, 5, 25] {
        let id = format!("req:with-{files}");
        requirement(&design, &id);
        delivered_by(
            &design,
            &id,
            &format!("cap:with-{files}"),
            &format!("with-{files}"),
            files,
        );
        let written = reworded(&design, &id);
        assert_eq!(written.field.unwrap()["sources"][0]["count"], files);
        println!(
            "TIME the reading, one function with {files} files: {} stored items read, {} taken of the allowance",
            written.read, written.took
        );
        took.push(written.took);
    }
    assert_eq!(took, [2 + 5, 2 + 13, 2 + 53]);
}

/// `graph`'s limited ask is answered by a view of the store and by the stand-in alike: the far ends of one type's
/// links into a record, in order of id, no more than asked for, with whether there are more.
#[test]
fn the_stand_in_answers_the_limited_ask_as_a_view_does() {
    let design = the_examples_design();
    let view = design.open.design().view();
    let stand_in = StandInReader::new()
        .with_link("SATISFIES", "cap:keeps-bees", "req:hive", Properties::new())
        .with_link(
            "SATISFIES",
            "cap:keeps-bees",
            "req:honey",
            Properties::new(),
        )
        .with_link("REALIZES", "art:frame", "cap:keeps-bees", Properties::new())
        .with_link(
            "REALIZES",
            "art:smoker",
            "cap:keeps-bees",
            Properties::new(),
        )
        .with_link(
            "VERIFIES",
            "ver:hive-inspected",
            "req:hive",
            Properties::new(),
        );
    for (id, link_type) in [
        ("req:hive", "SATISFIES"),
        ("req:hive", "VERIFIES"),
        ("req:hive", "DOCUMENTS"),
        ("cap:keeps-bees", "REALIZES"),
        ("req:nobody", "SATISFIES"),
    ] {
        for most in [0, 1, 2, 5] {
            assert_eq!(
                view.ends_in(id, link_type, most).unwrap(),
                stand_in.ends_in(id, link_type, most).unwrap(),
                "{id} {link_type} {most}"
            );
        }
    }
}

/// The field is one row of the list of fields on every write, under the name the code puts it on by.
#[test]
fn the_field_is_named_in_the_one_place_the_additions_are_kept() {
    assert!(
        added::added_on_every_write()
            .iter()
            .any(|(field, _)| field == FIELD)
    );
}
