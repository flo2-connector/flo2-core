//! How long the reading of what stands unanswered behind every source takes on a design of the everyday size, beside
//! `detect_gaps` on the same design (the increment "a change leaves something owed", step 1; detailed design 7,
//! "What stands unanswered behind a source"). Step 4 of the increment puts the reading into the gap list, so it has
//! to fit inside `detect_gaps`' limit of 5 seconds with what that tool takes already.
//!
//! A time changes from one machine to the next, so this is not run with the other tests: it is run by hand, on a
//! release build with the store on disk, and what it measured is written into detailed design 7.
//!
//! ```text
//! cargo test -p tools --release --features rocksdb --test unanswered_timing -- --ignored --nocapture whole_design
//! ```
//!
//! The design is the made-up one of the everyday size (`shared/scaled_design.rs`), linked as much as a real one,
//! in three states. A design brought in from reflow2 holds no words time, so the times are put into the file the
//! design is imported from, under the two names an import brings back as a record's times (interface 11, section
//! 4, rule 9):
//!
//! - as imported: no record holds a words time, so nothing is a source that has anything behind it;
//! - every requirement, decision and interface holds a words time, and no file or check ever answered: the most
//!   that can be listed;
//! - the same, and every file and check answered later: the whole walk, with nothing to list.
//!
//! In each state the reading is timed twice, each time as a first ask at its commit; once more with a counter
//! around the view, for the asks by kind and the stored items read; and once again at the same commit, where it
//! is answered from what is kept. Seconds, sizes and counts only are printed.
//!
//! The second test times the three replies that say what stands unanswered since step 4 of the increment,
//! `detect_gaps`, `loop_status` and `export_graph` without the two times and with them, each twice as a first ask
//! at its commit, in three states: no file or check ever answered; the same with many answers recorded in words
//! through `acknowledge_gaps`, "wording only" for every item behind a quarter of the sources and "looked at" for
//! each item behind half of them, so a quarter still stands unanswered; and every file and check answered later.
//! In the first state it also times `replace_text` on a requirement with something unanswered behind it, twice: the
//! write with its commit, and the reading the call path's stage 12 makes after it, on the write's list of changes.
//! It is run alone, so that the two tests do not share the machine:
//!
//! ```text
//! cargo test -p tools --release --features rocksdb --test unanswered_timing -- --ignored --nocapture three_replies
//! ```
//!
//! The third test times `loop_status` against its limit of 5 seconds (2026-12-18, with step 6 of the increment),
//! as imported, twice as a first ask with neither carrier back from the build ever run, so its reading counts every
//! change record the design holds; then once each carrier has run a complete, recording sweep, twice more. It is run
//! alone the same way, with `carriers`.

use std::time::{Duration, Instant};

use checks::Until;
use checks::reports::behind::unanswered_in_design;
use exchange::{ExportDocument, ImportOptions};
use graph::{ReadCounter, ReadKind, Reader as _, WriterFacts};
use kinds::common::definitions::DIRECT_THREAD;
use serde_json::{Value, json};
use tools::increment::Wrote;
use tools::left_unanswered::after_a_write;
use tools::{assemble::Assembled, key_spaces, put_together};

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;

#[path = "shared/scaled_design.rs"]
#[allow(dead_code)]
mod scaled_design;

/// The everyday size: a design the size of reflow2's own.
const EVERYDAY_SIZE: usize = 9_500;

/// `detect_gaps`' limit, in seconds (docs/checks.md, section 5).
const DETECT_GAPS_LIMIT: f64 = 5.0;

/// `replace_text`'s limit, in seconds (docs/checks.md, section 5). `loop_status` and `export_graph` have none of
/// their own there, so they are printed with none.
const REPLACE_TEXT_LIMIT: f64 = 1.0;

const WORDS_AT: &str = "2026-12-17T09:00:10.000000Z";
const ANSWERED_AT: &str = "2026-12-17T09:00:20.000000Z";

/// One state of the design.
#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    AsImported,
    NothingAnswered,
    EverythingAnsweredLater,
}

/// The made-up design in one state, as a document to import, with its counts of records and links.
fn document(state: State) -> (ExportDocument, usize, usize) {
    let (stamp, mut doc, count, links) =
        scaled_design::document_linked_as_the_everyday(EVERYDAY_SIZE);
    let sources: Vec<&str> = DIRECT_THREAD.iter().map(|s| s.record_type).collect();
    let items: Vec<&str> = DIRECT_THREAD
        .iter()
        .flat_map(|s| s.rows)
        .map(|row| row.item.record_type)
        .collect();
    if state != State::AsImported {
        for node in doc["nodes"].as_array_mut().expect("records") {
            let of = node["node_type"].as_str().expect("a type").to_string();
            if sources.contains(&of.as_str()) {
                node["properties"][graph::STAMP_WORDS] = json!(WORDS_AT);
            }
            if state == State::EverythingAnsweredLater && items.contains(&of.as_str()) {
                node["properties"][graph::STAMP_ANSWERED] = json!(ANSWERED_AT);
            }
        }
    }
    doc["stamp"] = stamp;
    (
        serde_json::from_value(doc).expect("a document"),
        count,
        links,
    )
}

/// The document imported into a new design: on disk under `folder` when built with the store on disk, in memory
/// otherwise.
fn imported(doc: &ExportDocument, folder: &std::path::Path) -> Assembled {
    let place = if cfg!(feature = "rocksdb") {
        store::Place::Folder(folder.to_path_buf())
    } else {
        store::Place::Memory
    };
    let store = store::Store::open(&place, &key_spaces(), store::OpenMode::MakeNew)
        .expect("the store opened");
    let open = put_together(
        &place,
        store,
        Some(("6666666666666666".into(), "timing".into())),
    )
    .expect("the design put together");
    exchange::import(
        open.design(),
        doc,
        ImportOptions::default(),
        &tools::on_exchange::settling(),
        &mut tools::on_exchange::keeping_earlier::<tools::AsItRuns>(),
        WriterFacts::nobody("timing"),
        Duration::from_secs(60),
    )
    .unwrap_or_else(|e| {
        panic!(
            "the import was refused ({} characters, not printed)",
            e.to_string().len()
        )
    });
    open.search().wait_confirmed().expect("the index confirmed");
    open
}

/// One commit that changes no record: every result kept for one commit is let go of, so the next ask is a first
/// ask again.
fn next_commit(open: &Assembled, n: usize) {
    let mut batch = open
        .design()
        .batch(Duration::from_secs(10), WriterFacts::nobody("timing"))
        .expect("a batch");
    batch.set_name(format!("timing {n}"));
    batch.commit().expect("committed");
}

#[test]
#[ignore = "a timing, run by hand on a release build: see this file's note"]
fn the_reading_of_the_whole_design_is_timed_beside_detect_gaps() {
    let on = if cfg!(feature = "rocksdb") {
        "on disk"
    } else {
        "in memory"
    };
    let root = std::env::temp_dir().join(format!("flo2-core-unanswered-{}", std::process::id()));
    let mut worst: f64 = 0.0;
    for (at, state) in [
        State::AsImported,
        State::NothingAnswered,
        State::EverythingAnsweredLater,
    ]
    .into_iter()
    .enumerate()
    {
        let (doc, count, links) = document(state);
        let folder = root.join(format!("state-{at}"));
        std::fs::create_dir_all(&folder).expect("a folder");
        let open = imported(&doc, &folder);
        println!("TIME state {state:?}: {count} records, {links} links, {on}");

        // What `views` keeps current is built by its first ask, whoever asks: not this reading's cost.
        let started = Instant::now();
        let view = open.design().view();
        views::Kept::is_withdrawn(&open.views().of(&view), "no such record").expect("the set");
        println!(
            "TIME   the withdrawn set, first ask      {:>9.3} s",
            started.elapsed().as_secs_f64()
        );

        // Twice as a first ask.
        let mut listed = (0, 0);
        for run in 0..2 {
            next_commit(&open, 10 * at + run);
            let view = open.design().view();
            let started = Instant::now();
            let found = unanswered_in_design(
                &view,
                &open.views().of(&view),
                &DIRECT_THREAD,
                Until::none(),
            )
            .expect("the reading");
            let seconds = started.elapsed().as_secs_f64();
            worst = worst.max(seconds);
            listed = (
                found.len(),
                found.iter().map(|u| u.items.len()).sum::<usize>(),
            );
            println!(
                "TIME   the whole-design reading, run {}    {seconds:>9.3} s   {} sources, {} items listed",
                run + 1,
                listed.0,
                listed.1
            );
            // Again at the same commit: from what is kept.
            let started = Instant::now();
            let again = unanswered_in_design(
                &view,
                &open.views().of(&view),
                &DIRECT_THREAD,
                Until::none(),
            )
            .expect("the reading");
            assert!(std::sync::Arc::ptr_eq(&found, &again));
            println!(
                "TIME   the same again, kept              {:>9.6} s",
                started.elapsed().as_secs_f64()
            );
        }

        // Once with a counter: the asks by kind, and the stored items read.
        next_commit(&open, 10 * at + 5);
        let counter = ReadCounter::new();
        let view = open.design().view().with_counter(counter.clone());
        let stored = |open: &Assembled| {
            let stats = open.design().store_stats();
            stats.values_copied_out + stats.keys_passed_over
        };
        let before = stored(&open);
        let found = unanswered_in_design(
            &view,
            &open.views().of(&view),
            &DIRECT_THREAD,
            Until::none(),
        )
        .expect("the reading");
        assert_eq!(
            (
                found.len(),
                found.iter().map(|u| u.items.len()).sum::<usize>()
            ),
            listed
        );
        println!(
            "TIME   asks: {} in all; every record of a type {}, by the index {}, a record's times {}, \
             the links into a record {}, one record {}; stored items read {}",
            counter.total(),
            counter.get(ReadKind::RecordsOfType),
            counter.get(ReadKind::RecordsByProperty),
            counter.get(ReadKind::Stamps),
            counter.get(ReadKind::LinksIn),
            counter.get(ReadKind::Record),
            stored(&open) - before
        );
        match state {
            State::AsImported | State::EverythingAnsweredLater => assert_eq!(listed, (0, 0)),
            State::NothingAnswered => assert!(listed.1 > 0, "something is listed"),
        }

        // `detect_gaps` on the same design, as the call path makes the call, twice as a first ask.
        for run in 0..2 {
            next_commit(&open, 10 * at + 7 + run);
            let started = Instant::now();
            let called = replay::call(&open, "detect_gaps", &json!({}));
            let seconds = started.elapsed().as_secs_f64();
            let bytes = called
                .answer
                .as_ref()
                .map(|v: &Value| v.to_string().len())
                .unwrap_or_else(|refusal| {
                    panic!("detect_gaps refused ({} characters)", refusal.len())
                });
            println!(
                "TIME   detect_gaps, run {}                 {seconds:>9.3} s   limit {DETECT_GAPS_LIMIT} s   ({bytes} bytes)",
                run + 1
            );
            assert!(
                seconds <= DETECT_GAPS_LIMIT,
                "detect_gaps took {seconds:.3} s"
            );
        }
        open.take_apart()
            .expect("taken apart")
            .close()
            .expect("closed");
    }
    if root.exists() {
        std::fs::remove_dir_all(&root).expect("the folders removed");
    }
    assert!(
        worst <= DETECT_GAPS_LIMIT,
        "the reading took {worst:.3} s, more than detect_gaps is allowed in all"
    );
}

/// The three states of the second test.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Answers {
    NothingAnswered,
    ManyAnsweredInWords,
    EverythingAnsweredLater,
}

/// One call as the call path makes it, as a first ask at a commit of its own: its seconds and its reply.
fn first_ask(open: &Assembled, n: usize, tool: &str, args: &Value) -> (f64, Value) {
    next_commit(open, n);
    let started = Instant::now();
    let called = replay::call(open, tool, args);
    let seconds = started.elapsed().as_secs_f64();
    let reply = called
        .answer
        .unwrap_or_else(|refusal| panic!("{tool} refused ({} characters)", refusal.len()));
    (seconds, reply)
}

/// What a reply's field says in counts: absent, or its sources and items and how many rows it lists.
fn counts(reply: &Value, field: &str) -> String {
    match reply.get(field) {
        None => "field absent".to_string(),
        Some(f) => format!(
            "field: {} sources, {} items, {} rows listed",
            f["source_count"],
            f["item_count"],
            f.get("sources")
                .and_then(Value::as_array)
                .map_or(0, Vec::len)
        ),
    }
}

/// Many answers in words, through `acknowledge_gaps` as a person gives them: "wording only" for every item behind
/// each source whose place in the list leaves 1 when divided by 4, and "looked at" for each item behind those that
/// leave 2 or 3. The sources that leave 0 stand unanswered still. Returns the answers given.
fn answer_many_in_words(open: &Assembled) -> usize {
    let view = open.design().view();
    let found = unanswered_in_design(
        &view,
        &open.views().of(&view),
        &DIRECT_THREAD,
        Until::none(),
    )
    .expect("the reading");
    let mut gaps = Vec::new();
    for (at, row) in found.iter().enumerate() {
        match at % 4 {
            0 => {}
            1 => gaps.push(json!({"gap_id": row.wording_only_gap_id, "affected_ids": [row.source],
                    "reason": "Wording only: the sentence was made shorter and asks for nothing new."})),
            _ => gaps.extend(row.items.iter().map(|item| {
                json!({"gap_id": item.gap_id, "affected_ids": [item.id, row.source],
                       "reason": "Looked at, no change needed: it is as the source now says."})
            })),
        }
    }
    let given = gaps.len();
    for chunk in gaps.chunks(50) {
        let called = replay::call(open, "acknowledge_gaps", &json!({ "gaps": chunk }));
        assert!(called.answer.is_ok(), "the answers were recorded");
    }
    given
}

#[test]
#[ignore = "a timing, run by hand on a release build: see this file's note"]
fn the_three_replies_and_a_write_are_timed_with_what_stands_unanswered() {
    let on = if cfg!(feature = "rocksdb") {
        "on disk"
    } else {
        "in memory"
    };
    let root = std::env::temp_dir().join(format!(
        "flo2-core-unanswered-replies-{}",
        std::process::id()
    ));
    let mut worst_gaps: f64 = 0.0;
    let mut worst_write: f64 = 0.0;
    for (at, state) in [
        Answers::NothingAnswered,
        Answers::ManyAnsweredInWords,
        Answers::EverythingAnsweredLater,
    ]
    .into_iter()
    .enumerate()
    {
        let (doc, count, links) = document(match state {
            Answers::EverythingAnsweredLater => State::EverythingAnsweredLater,
            _ => State::NothingAnswered,
        });
        let folder = root.join(format!("state-{at}"));
        std::fs::create_dir_all(&folder).expect("a folder");
        let open = imported(&doc, &folder);
        println!("TIME state {state:?}: {count} records, {links} links, {on}");
        if state == Answers::ManyAnsweredInWords {
            println!(
                "TIME   answers given in words: {}",
                answer_many_in_words(&open)
            );
        }
        // What `views` keeps current is built by its first ask, whoever asks: not these replies' cost.
        let view = open.design().view();
        views::Kept::is_withdrawn(&open.views().of(&view), "no such record").expect("the set");

        let n = 100 * at;
        for run in 0..2 {
            let (seconds, reply) = first_ask(&open, n + run, "detect_gaps", &json!({}));
            worst_gaps = worst_gaps.max(seconds);
            println!(
                "TIME   detect_gaps, run {}                     {seconds:>9.3} s   limit {DETECT_GAPS_LIMIT} s   ({} bytes; {})",
                run + 1,
                reply.to_string().len(),
                counts(&reply, "unanswered")
            );
        }
        for run in 0..2 {
            let (seconds, reply) = first_ask(&open, n + 10 + run, "loop_status", &json!({}));
            println!(
                "TIME   loop_status, run {}                     {seconds:>9.3} s   no limit of its own   ({} bytes; {}; clean {})",
                run + 1,
                reply.to_string().len(),
                counts(&reply, "unanswered"),
                reply["clean"]
            );
        }
        for (label, args) in [
            ("without the two times", json!({})),
            (
                "with the two times   ",
                json!({"stamps": true, "words_and_answer_stamps": true}),
            ),
        ] {
            for run in 0..2 {
                let (seconds, reply) = first_ask(&open, n + 20 + run, "export_graph", &args);
                let left_out =
                    reply
                        .get("unanswered_left_out")
                        .map_or("field absent".to_string(), |f| {
                            format!(
                                "{} sources, {} items left out",
                                f["source_count"], f["item_count"]
                            )
                        });
                println!(
                    "TIME   export_graph {label}, run {}  {seconds:>9.3} s   no limit of its own   ({} bytes; {left_out})",
                    run + 1,
                    reply.to_string().len()
                );
            }
        }
        if state == Answers::NothingAnswered {
            let view = open.design().view();
            let found = unanswered_in_design(
                &view,
                &open.views().of(&view),
                &DIRECT_THREAD,
                Until::none(),
            )
            .expect("the reading");
            let source = found
                .iter()
                .find(|row| row.source_type == "Requirement")
                .expect("a requirement with something behind it")
                .source
                .clone();
            for run in 0..2 {
                let (write, reply) = first_ask(
                    &open,
                    n + 30 + run,
                    "replace_text",
                    &json!({"node_id": source, "field": "statement",
                            "new": format!("A sentence written to time a write, run {}.", run + 1)}),
                );
                assert!(reply.is_object(), "replace_text answered with data");
                // Stage 12 of the call path, as the program runs it after the write's commit, on the write's list
                // of changes: the source's words changed.
                let view = open.design().view();
                let list = graph::ChangeList {
                    before: view.commit_number(),
                    after: view.commit_number(),
                    entries: vec![graph::Change::RecordChanged {
                        record_type: "Requirement".into(),
                        id: source.clone(),
                        properties: vec!["statement".into()],
                    }],
                };
                let started = Instant::now();
                let (left, read) = after_a_write::<tools::AsItRuns>(&view, &Wrote::Changes(list));
                let reading = started.elapsed().as_secs_f64();
                let seconds = write + reading;
                worst_write = worst_write.max(seconds);
                let left = left.map_or("field absent".to_string(), |f| {
                    format!("{} items behind it", f["sources"][0]["count"])
                });
                println!(
                    "TIME   replace_text on a source, run {}        {seconds:>9.3} s   limit {REPLACE_TEXT_LIMIT} s   \
                     (the write {write:.3} s, stage 12 {reading:.4} s, {read} stored items read; {left})",
                    run + 1
                );
            }
        }
        open.take_apart()
            .expect("taken apart")
            .close()
            .expect("closed");
    }
    if root.exists() {
        std::fs::remove_dir_all(&root).expect("the folders removed");
    }
    assert!(
        worst_gaps <= DETECT_GAPS_LIMIT,
        "detect_gaps took {worst_gaps:.3} s"
    );
    assert!(
        worst_write <= REPLACE_TEXT_LIMIT,
        "replace_text took {worst_write:.3} s"
    );
}

/// `loop_status`' limit, in seconds (docs/checks.md, section 5; 2026-12-18).
const LOOP_STATUS_LIMIT: f64 = 5.0;

#[test]
#[ignore = "a timing, run by hand on a release build: see this file's note"]
fn loop_status_is_timed_with_the_carriers_never_run_and_after_both_ran() {
    let on = if cfg!(feature = "rocksdb") {
        "on disk"
    } else {
        "in memory"
    };
    let root = std::env::temp_dir().join(format!("flo2-core-carriers-{}", std::process::id()));
    let (doc, count, links) = document(State::AsImported);
    let file = doc
        .nodes
        .iter()
        .find(|n| n.node_type == "Artifact")
        .map(|n| n.node_id.clone())
        .expect("a registered file");
    let folder = root.join("as-imported");
    std::fs::create_dir_all(&folder).expect("a folder");
    let open = imported(&doc, &folder);
    let changes = open
        .design()
        .view()
        .count_records(Some("ChangeEvent"))
        .expect("the count");
    println!("TIME as imported: {count} records, {links} links, {changes} change records, {on}");
    let view = open.design().view();
    views::Kept::is_withdrawn(&open.views().of(&view), "no such record").expect("the set");
    let mut worst: f64 = 0.0;
    let mut time = |label: &str, n: usize| {
        for run in 0..2 {
            next_commit(&open, n + run);
            let started = Instant::now();
            let called = replay::call(&open, "loop_status", &json!({}));
            let seconds = started.elapsed().as_secs_f64();
            worst = worst.max(seconds);
            let reply = called.answer.unwrap_or_else(|refusal| {
                panic!("loop_status refused ({} characters)", refusal.len())
            });
            println!(
                "TIME   loop_status, {label}, run {}   {seconds:>9.3} s   limit {LOOP_STATUS_LIMIT} s   ({} bytes; \
                 carriers_overdue {})",
                run + 1,
                reply.to_string().len(),
                if reply.get("carriers_overdue").is_some() {
                    "present"
                } else {
                    "absent"
                }
            );
        }
    };
    time("neither carrier ran", 0);
    for (tool, args) in [
        (
            "reconcile_verification",
            json!({"record_events": true, "exhaustive": true}),
        ),
        (
            "reconcile_artifacts",
            json!({"observed": [{"artifact_id": file, "present": true}],
                   "record_events": true, "exhaustive": true}),
        ),
    ] {
        let called = replay::call(&open, tool, &args);
        assert!(called.answer.is_ok(), "{tool} answered");
        println!(
            "TIME   {tool} as a complete, recording sweep: committed {}, {} changes",
            called.committed, called.changes
        );
    }
    time("both ran", 10);
    open.take_apart()
        .expect("taken apart")
        .close()
        .expect("closed");
    if root.exists() {
        std::fs::remove_dir_all(&root).expect("the folders removed");
    }
    assert!(worst <= LOOP_STATUS_LIMIT, "loop_status took {worst:.3} s");
}
