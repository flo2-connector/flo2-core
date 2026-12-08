//! Detailed design 5, section 8: "an open design with nothing to take in holds no writer, and a writer runs one
//! indexing thread" (choice T4); and lists that become ready while the worker takes one in are taken in together,
//! with one more index commit (choice T3). Its own test binary, so no other check's writer runs beside it.
//!
//! Tantivy names each indexing thread `thrd-tantivy-index<n>`, which Linux keeps as its first 15 bytes,
//! `thrd-tantivy-in`; the threads are counted from `/proc/self/task`.

#![cfg(target_os = "linux")]

mod common;

use std::time::{Duration, Instant};

use common::{Backend, Fixture, ids, write_req};
use tantivy::directory::{Directory as _, INDEX_WRITER_LOCK, MmapDirectory};

fn indexing_threads() -> usize {
    std::fs::read_dir("/proc/self/task")
        .unwrap()
        .filter_map(|task| std::fs::read_to_string(task.ok()?.path().join("comm")).ok())
        .filter(|name| name.trim_end() == "thrd-tantivy-in")
        .count()
}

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
        .search(&open.design.view(), "first", None, 10, None)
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

    let delay = Duration::from_secs(2);
    open.search.slow_down(delay);
    let commits = open.search.index_commits();
    write_req(&open.design, "req:b", "B", "The second one.");
    let deadline = Instant::now() + Duration::from_secs(10);
    while indexing_threads() == 0 {
        assert!(
            Instant::now() < deadline,
            "the worker never opened a writer"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let started = Instant::now();
    // Written while the worker takes the list before them in, with its writer open.
    for i in 0..5 {
        write_req(
            &open.design,
            &format!("req:later-{i}"),
            "Later",
            &format!("Later word{i}."),
        );
    }
    while started.elapsed() < delay / 2 {
        assert_eq!(indexing_threads(), 1, "a writer runs one indexing thread");
        assert!(writer_held(&fixture.index_folder()));
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(
        started.elapsed() < delay,
        "the five writes and the samples ran while the first list was taken in"
    );

    open.search.wait_confirmed().unwrap();
    assert_eq!(
        open.search.index_commits() - commits,
        2,
        "the list taken in, then the five ready behind it, together"
    );
    open.search.slow_down(Duration::ZERO);
    let found = open
        .search
        .search(&open.design.view(), "word4", None, 10, None)
        .unwrap();
    assert_eq!(ids(&found), ["req:later-4"]);
    assert_eq!(indexing_threads(), 0, "taken in: no indexing thread left");
    assert!(
        !writer_held(&fixture.index_folder()),
        "taken in: no writer left"
    );
}
