//! Detailed design 5, section 8: "an open design with nothing to take in holds no writer, and a writer runs one
//! indexing thread" (choice T4); and lists that become ready while the worker takes one in are taken in together,
//! with one more index commit (choice T3). Its own test binary, so no other check's writer runs beside it.
//!
//! The indexing threads are counted by `common::indexing_threads`, which leaves out a thread already joined.

#![cfg(target_os = "linux")]

mod common;

use std::time::Duration;

use common::{Backend, Fixture, OpenGate, ids, indexing_threads, wait_until, write_req};
use tantivy::directory::{Directory as _, INDEX_WRITER_LOCK, MmapDirectory};

/// Whether a writer holds the index in `folder`: another writer's lock cannot be had.
fn writer_held(folder: &std::path::Path) -> bool {
    let directory = MmapDirectory::open(folder).unwrap();
    directory.acquire_lock(&INDEX_WRITER_LOCK).is_err()
}

#[test]
fn an_open_design_with_nothing_to_take_in_holds_no_writer_and_a_writer_runs_one_indexing_thread() {
    let fixture = Fixture::new(Backend::Memory, "one-writer");
    let open = fixture.make();
    write_req(&open.design, "req:a", "A", "The first one.");
    open.search
        .search(&*open.design.view(), "first", None, 10, None)
        .unwrap();
    open.search.wait_confirmed().unwrap();
    assert_eq!(
        indexing_threads(),
        0,
        "nothing to take in: no indexing thread"
    );
    assert!(
        !writer_held(&fixture.index_folder()),
        "nothing to take in: no writer"
    );

    open.search.gate(true);
    let _opened_again = OpenGate(&open.search);
    let commits = open.search.index_commits();
    write_req(&open.design, "req:b", "B", "The second one.");
    wait_until("the worker stopped at the gate, its writer open", || {
        open.search.at_the_gate() == 1
    });
    // Written while the worker takes the list before them in, with its writer open.
    for i in 0..5 {
        write_req(
            &open.design,
            &format!("req:later-{i}"),
            "Later",
            &format!("Later word{i}."),
        );
    }
    for _ in 0..5 {
        assert_eq!(indexing_threads(), 1, "a writer runs one indexing thread");
        assert!(writer_held(&fixture.index_folder()));
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(
        open.search.at_the_gate(),
        1,
        "the five writes and the samples ran while the first list was taken in"
    );

    open.search.gate(false);
    open.search.wait_confirmed().unwrap();
    assert_eq!(
        open.search.index_commits() - commits,
        2,
        "the list taken in, then the five ready behind it, together"
    );
    let found = open
        .search
        .search(&*open.design.view(), "word4", None, 10, None)
        .unwrap();
    assert_eq!(ids(&found), ["req:later-4"]);
    assert_eq!(indexing_threads(), 0, "taken in: no indexing thread left");
    assert!(
        !writer_held(&fixture.index_folder()),
        "taken in: no writer left"
    );
}
