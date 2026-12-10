//! The count of indexing threads `one_writer.rs` reads counts the threads that still run: a thread already joined
//! is not one (root cause 2026-12-10). Its own test program, so the threads it makes meet no other check's count.

#![cfg(target_os = "linux")]

mod common;

use common::indexing_threads;

#[test]
fn a_thread_already_joined_is_not_counted() {
    for round in 0..2000 {
        std::thread::Builder::new()
            .name("thrd-tantivy-index9".into())
            .spawn(|| {})
            .unwrap()
            .join()
            .unwrap();
        assert_eq!(
            indexing_threads(),
            0,
            "round {round}: a thread already joined is counted"
        );
    }
}
