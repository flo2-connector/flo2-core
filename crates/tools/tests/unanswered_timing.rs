//! How long the reading of what stands unanswered behind every source takes on a design of the everyday size, beside
//! `detect_gaps` on the same design (the increment "a change leaves something owed", step 1; detailed design 7,
//! "What stands unanswered behind a source"). Step 4 of the increment puts the reading into the gap list, so it has
//! to fit inside `detect_gaps`' limit of 5 seconds with what that tool takes already.
//!
//! A time changes from one machine to the next, so this is not run with the other tests: it is run by hand, on a
//! release build with the store on disk, and what it measured is written into detailed design 7.
//!
//! ```text
//! cargo test -p tools --release --features rocksdb --test unanswered_timing -- --ignored --nocapture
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

use std::time::{Duration, Instant};

use checks::Until;
use checks::reports::behind::unanswered_in_design;
use exchange::{ExportDocument, ImportOptions};
use graph::{ReadCounter, ReadKind, WriterFacts};
use kinds::common::definitions::DIRECT_THREAD;
use serde_json::{Value, json};
use tools::assemble::{Assembled, key_spaces, put_together};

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
