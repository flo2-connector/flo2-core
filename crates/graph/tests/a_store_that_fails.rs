//! A store that fails: what `graph` does when the disk under a design gives out (interface 1, section 5, "the disk
//! or the stored data failed"; interface 3, section 5, "storage failed").
//!
//! `graph` reaches its store through `store`'s two traits, `store::OpenStore` and `store::StoreView`, so a design is
//! opened here on `store`'s stand-in (`store::stand_in::StandInStore`, built for tests only): the in-memory store
//! with a read or a commit made to fail in words the test chooses. No real store can be made to fail on demand, so
//! none of this could be shown before the traits (2026-12-17). What the stand-in does not do is in its own
//! documentation. Every design here is made up.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use common::{batch, cap, req};
use graph::{Design, Expect, GraphError, Identity, Reader, key_spaces, props};
use store::OpenStore;
use store::stand_in::{StandInStore, StoreRead};

/// The words the stand-in store fails with: `graph` hands them up unchanged.
const WORDS: &str = "IO error: the disk gave out (made up for a test)";

fn identity() -> Identity {
    Identity::new("0123456789abcdef", "a made-up design")
}

/// A design opened on a stand-in store, and the handle the test keeps to say what fails.
fn design_on_a_stand_in() -> (Design, StandInStore) {
    let store = StandInStore::new(&key_spaces()).expect("a stand-in store");
    let design = Design::from_store(schema::the_schema(), store.clone(), Some(identity()))
        .expect("a design on the stand-in store");
    (design, store)
}

/// Four requirements, `req:a` to `req:d`, and one capability that satisfies the first three, in one commit.
fn fill(design: &Design) {
    let mut b = batch(design);
    for id in ["req:a", "req:b", "req:c", "req:d"] {
        b.put_record("Requirement", id, req(id), Expect::New)
            .expect("a requirement");
    }
    b.put_record("Capability", "cap:x", cap("X"), Expect::New)
        .expect("a capability");
    for id in ["req:a", "req:b", "req:c"] {
        b.put_link(
            "SATISFIES",
            "Capability",
            "cap:x",
            "Requirement",
            id,
            props! {},
        )
        .expect("a link");
    }
    b.commit().expect("committed");
}

/// The store's words, when the answer is a storage failure.
fn storage<T: std::fmt::Debug>(answer: Result<T, GraphError>) -> String {
    match answer {
        Err(GraphError::Storage(words)) => words,
        other => panic!("a storage failure was expected, and this came: {other:?}"),
    }
}

/// The same for a stream, which cannot be printed.
fn refused<T>(stream: Result<graph::Stream<'_, T>, GraphError>) -> String {
    storage(stream.map(|_| "a stream"))
}

#[test]
fn a_read_that_fails_at_the_store_is_a_storage_failure_in_the_stores_words() {
    let (design, store) = design_on_a_stand_in();
    fill(&design);
    let view = design.view();
    assert!(view.record("Requirement", "req:a").unwrap().is_some());

    // One record is one get in `records`.
    store.fail(StoreRead::Get, Some("records"), WORDS);
    let failed = view.record("Requirement", "req:a");
    assert_eq!(failed.as_ref().unwrap_err().to_string(), WORDS);
    assert_eq!(storage(failed), WORDS);
    // A view taken after the store went bad fails alike, and an ask that makes no such read still answers.
    assert_eq!(storage(design.view().record("Capability", "cap:x")), WORDS);
    assert_eq!(view.count_records(Some("Requirement")).unwrap(), 4);
    assert_eq!(view.links_out("cap:x", None).unwrap().count(), 3);

    // Each other kind of read, where `graph` makes it.
    store.mend();
    store.fail(StoreRead::Count, Some("records"), "count");
    assert_eq!(storage(view.count_records(None)), "count");
    store.fail(StoreRead::Scan, Some("records"), "scan");
    assert_eq!(refused(view.records_of_type("Requirement")), "scan");
    store.fail(StoreRead::ScanKeys, Some("links_in"), "keys");
    assert_eq!(refused(view.links_in("req:a", None)), "keys");
    // The links at a record are read by one "get many" for each chunk of keys: the stream is handed out, and its
    // first pull fails and ends it.
    store.fail(StoreRead::GetMany, Some("links"), "many");
    let mut links = view.links_out("cap:x", None).unwrap();
    assert_eq!(storage(links.next().expect("the failure")), "many");
    assert!(links.next().is_none());

    // Mended, the same view answers again: nothing was kept of a failed read.
    store.mend();
    assert!(view.record("Requirement", "req:a").unwrap().is_some());
    assert_eq!(view.links_out("cap:x", None).unwrap().count(), 3);
}

#[test]
fn a_commit_that_fails_at_the_store_leaves_the_design_as_it_was() {
    let (design, store) = design_on_a_stand_in();
    let rung = Arc::new(AtomicU64::new(0));
    let bell = Arc::clone(&rung);
    design
        .register_follower(
            "a made-up follower",
            Box::new(move |_| {
                bell.fetch_add(1, Ordering::Relaxed);
            }),
        )
        .unwrap();
    fill(&design);
    let before = design.commit_number();
    assert_eq!(rung.load(Ordering::Relaxed), 1);

    store.fail_commit(1, WORDS);
    let mut b = batch(&design);
    b.put_record("Requirement", "req:new", req("new"), Expect::New)
        .unwrap();
    assert!(b.delete_record("Requirement", "req:a").unwrap());
    b.set_name("a name that is not kept");
    assert!(b.record("Requirement", "req:new").unwrap().is_some());
    // The batch's caller is told of the storage failure, in the store's words.
    assert_eq!(storage(b.commit()), WORDS);

    // The commit number has not moved, at the design or at its store, and the next view shows nothing of the batch.
    assert_eq!(design.commit_number(), before);
    assert_eq!(store.last_commit_number().get(), before.get());
    let view = design.view();
    assert_eq!(view.commit_number(), before);
    assert!(view.record("Requirement", "req:new").unwrap().is_none());
    assert!(view.record("Requirement", "req:a").unwrap().is_some());
    assert_eq!(view.count_records(Some("Requirement")).unwrap(), 4);
    assert_eq!(view.links_out("cap:x", None).unwrap().count(), 3);
    assert_eq!(design.identity(), identity());
    assert_eq!(
        rung.load(Ordering::Relaxed),
        1,
        "no bell for a failed commit"
    );

    // The writer is let go: the same writes made again commit, and take the next number.
    let mut b = batch(&design);
    b.put_record("Requirement", "req:new", req("new"), Expect::New)
        .unwrap();
    let receipt = b.commit().unwrap();
    assert!(receipt.committed);
    assert_eq!(receipt.commit.get(), before.get() + 1);
    assert_eq!(design.commit_number(), receipt.commit);
    assert!(
        design
            .view()
            .record("Requirement", "req:new")
            .unwrap()
            .is_some()
    );
    assert_eq!(rung.load(Ordering::Relaxed), 2);
}

#[test]
fn a_scan_that_fails_part_way_ends_the_stream_with_the_storage_failure() {
    let (design, store) = design_on_a_stand_in();
    fill(&design);
    let view = design.view();

    // The records of a type are one scan of `records`: two records come, then the failure, then the stream ends.
    store.fail_scans_after(2, Some("records"), WORDS);
    let mut records = view.records_of_type("Requirement").unwrap();
    assert!(records.next().expect("the first").is_ok());
    assert!(records.next().expect("the second").is_ok());
    assert_eq!(storage(records.next().expect("the failure")), WORDS);
    assert!(records.next().is_none(), "a stream ends after a failure");
    drop(records);
    // A type with no more records than that reads to its end.
    assert_eq!(view.records_of_type("Capability").unwrap().count(), 1);

    // The links at a record are found by a scan of keys, a chunk at a time: a failure among a chunk's keys comes in
    // place of that chunk's links, and ends the stream.
    store.mend();
    store.fail_scans_after(1, Some("links_out"), WORDS);
    let mut links = view.links_out("cap:x", None).unwrap();
    assert_eq!(storage(links.next().expect("the failure")), WORDS);
    assert!(links.next().is_none());
    drop(links);
    // The other end's key space is not touched by it.
    assert_eq!(view.links_in("req:a", None).unwrap().count(), 1);
}

#[test]
fn a_read_that_fails_while_a_batch_is_written_fails_the_write_and_nothing_is_committed() {
    let (design, store) = design_on_a_stand_in();
    fill(&design);
    let before = design.commit_number();

    let mut b = batch(&design);
    b.put_record("Requirement", "req:first", req("first"), Expect::New)
        .unwrap();
    // The store goes bad and stays bad: the next write, which reads what is held, fails in the store's words.
    store.fail_from_read(1, WORDS);
    assert_eq!(
        storage(b.put_record("Requirement", "req:second", req("second"), Expect::New)),
        WORDS
    );
    assert_eq!(storage(b.commit()), WORDS);

    assert_eq!(design.commit_number(), before);
    assert_eq!(storage(design.view().record("Requirement", "req:a")), WORDS);
    store.mend();
    let view = design.view();
    assert_eq!(view.commit_number(), before);
    assert!(view.record("Requirement", "req:first").unwrap().is_none());
    assert_eq!(view.count_records(Some("Requirement")).unwrap(), 4);
}

#[test]
fn a_design_is_not_opened_on_a_store_whose_first_read_or_first_commit_fails() {
    // Opening reads the design's identity by one get in `meta`.
    let store = StandInStore::new(&key_spaces()).unwrap();
    store.fail(StoreRead::Get, Some("meta"), WORDS);
    assert_eq!(
        storage(Design::from_store(
            schema::the_schema(),
            store.clone(),
            Some(identity())
        )),
        WORDS
    );
    assert_eq!(store.last_commit_number().get(), 0);

    // A new store is given its identity in a first commit: when that fails, nothing was written, and the same
    // store opens afterwards as the new store it still is.
    let store = StandInStore::new(&key_spaces()).unwrap();
    store.fail_commit(1, WORDS);
    assert_eq!(
        storage(Design::from_store(
            schema::the_schema(),
            store.clone(),
            Some(identity())
        )),
        WORDS
    );
    assert_eq!(store.last_commit_number().get(), 0);
    assert!(matches!(
        Design::from_store(schema::the_schema(), store.clone(), None),
        Err(GraphError::NoIdentity)
    ));
    let design = Design::from_store(schema::the_schema(), store.clone(), Some(identity())).unwrap();
    assert_eq!(design.identity(), identity());
    assert_eq!(design.commit_number().get(), 1);
}

#[test]
fn a_design_on_a_stand_in_store_works_as_on_the_real_one_and_has_no_store_to_hand_back() {
    let (design, store) = design_on_a_stand_in();
    fill(&design);
    let real = Design::in_memory(schema::the_schema(), "0123456789abcdef", "a made-up design")
        .expect("a design on the real store");
    fill(&real);
    for d in [&design, &real] {
        let view = d.view();
        assert_eq!(view.commit_number().get(), 2);
        assert_eq!(view.count_records(None).unwrap(), 5);
        assert_eq!(view.links_out("cap:x", None).unwrap().count(), 3);
    }
    // What the store reports of itself is read through the trait, and is the same for the same work.
    let (on_stand_in, on_real) = (design.store_stats(), real.store_stats());
    assert!(on_real.values_copied_out > 0);
    assert_eq!(on_stand_in.values_copied_out, on_real.values_copied_out);
    assert_eq!(on_stand_in.keys_passed_over, on_real.keys_passed_over);
    assert_eq!(
        store.stats().values_copied_out,
        on_stand_in.values_copied_out
    );

    // The real store is handed back, to close or to open again. A stand-in is not `store::Store`: the design is
    // handed back, whole.
    let handed_back = real.into_store().expect("the real store");
    assert_eq!(handed_back.last_commit_number().get(), 2);
    let design = design
        .into_store()
        .expect_err("no `store::Store` to hand back");
    assert_eq!(design.commit_number().get(), 2);
    assert!(
        design
            .view()
            .record("Requirement", "req:a")
            .unwrap()
            .is_some()
    );
}
