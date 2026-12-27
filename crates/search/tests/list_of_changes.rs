//! The checks of interface 5 (`docs/interfaces/05-list-of-changes.md`), section 9, that are about the text index,
//! and the checks of detailed design 5, section 8, about taking lists in, replaying and rebuilding. Each runs on
//! the stand-ins `graph` and `views` ship (`<check>::in_memory`), and on `graph`'s open design over RocksDB
//! (`<check>::on_rocksdb`) with `search`'s `rocksdb` feature.

mod common;

use common::{Backend, Closed, Fixture, batch, ids, on_both_backends, req, write_req};
use search::Why;

/// Interface 5, section 9: "A search asked on a view at commit N finds a record written in commit N", whether the
/// worker has taken the list in yet or not (rule 5).
fn a_search_on_a_view_at_commit_n_finds_a_record_written_in_commit_n(backend: Backend) {
    let fixture = Fixture::new(backend, "at-n");
    let open = fixture.make();
    for n in 0..20 {
        // Every other record is written with the worker held back, so only the ask can take its list in.
        open.search.hold(n % 2 == 0);
        let id = format!("req:{n}");
        write_req(
            &open.design,
            &id,
            &format!("Requirement {n}"),
            &format!("The valve word{n} closes."),
        );
        let view = open.design.view();
        let found = open
            .search
            .search(&*view, &format!("word{n}"), None, 10, None)
            .unwrap();
        assert_eq!(
            ids(&found),
            [id],
            "on the view at commit {}",
            view.commit_number()
        );
    }
    assert_eq!(
        open.search.rebuilds(),
        1,
        "the new index was built once, and every other list taken in"
    );
}

/// The same of a record deleted: a search on the view at the commit that deletes it does not find it, and does not
/// give it as `stale` either, which would say the index still holds it.
fn a_search_on_a_view_at_commit_n_does_not_find_a_record_deleted_in_commit_n(backend: Backend) {
    let fixture = Fixture::new(backend, "deleted-at-n");
    let open = fixture.make();
    for n in 0..4 {
        write_req(
            &open.design,
            &format!("req:{n}"),
            &format!("Requirement {n}"),
            &format!("The valve word{n} closes."),
        );
    }
    let find = |n: usize| {
        open.search
            .search(&*open.design.view(), &format!("word{n}"), None, 10, None)
            .unwrap()
    };
    for n in 0..4 {
        assert_eq!(ids(&find(n)), [format!("req:{n}")]);
        // Every other list is left for the ask itself to take in.
        open.search.hold(n % 2 == 0);
        let mut b = batch(&open.design);
        b.delete_record("Requirement", &format!("req:{n}"));
        b.commit();
        let found = find(n);
        assert!(found.hits.is_empty(), "req:{n}: {:?}", ids(&found));
        assert!(found.stale.is_empty(), "req:{n}: {:?}", found.stale);
        open.search.hold(false);
    }
    assert_eq!(open.search.rebuilds(), 1, "nothing was built again");
}

/// Interface 5, section 9: "With the program killed between the store's commit and the index taking the list in,
/// the next search is correct and no scan was made (counted at the store)"; detailed design 5, section 8: "the
/// next open replays the missing lists and rebuilds nothing". Here the design is taken apart without waiting for
/// the index; on RocksDB, `the_program_killed_after_its_commit` also kills a real process.
fn stopped_between_the_commit_and_the_index_the_next_search_replays_the_list_and_scans_nothing(
    backend: Backend,
) {
    let fixture = Fixture::new(backend, "stopped");
    let open = fixture.make();
    many_records(&open.design, 300);
    let first = open
        .search
        .search(&*open.design.view(), "filler", None, 5, None)
        .unwrap();
    assert_eq!(first.rebuilt.len(), 1, "the new index is built once");
    let closed = fixture.close(open);

    let open = fixture.reopen(closed);
    open.search.hold(true);
    write_req(
        &open.design,
        "req:late",
        "Late",
        "The heliostat tracks the sun.",
    );
    let closed = fixture.stop(open);

    the_next_search_replays_and_scans_nothing(&fixture, closed);
}

/// What the next life of a stopped design finds: the record written last, from the list replayed, with nothing
/// rebuilt, and fewer than 50 values and keys read of a design of 300 records (counted at the store, or on the
/// stand-in by the asks made of it).
fn the_next_search_replays_and_scans_nothing(fixture: &Fixture, closed: Closed) {
    let open = fixture.reopen(closed);
    let before = open.design.read();
    let found = open
        .search
        .search(&*open.design.view(), "heliostat", None, 10, None)
        .unwrap();
    let read = open.design.read() - before;
    assert_eq!(ids(&found), ["req:late"]);
    assert!(
        found.rebuilt.is_empty(),
        "nothing rebuilt: {:?}",
        found.rebuilt
    );
    assert_eq!(
        (open.search.rebuilds(), open.search.index_commits()),
        (0, 1),
        "one list replayed"
    );
    assert!(
        read < 50,
        "{read} values and keys read of the design: a scan"
    );
    assert_eq!(found.searched, 301);
}

/// `count` requirements in one batch.
fn many_records(design: &common::TestDesign, count: usize) {
    let mut b = common::batch(design);
    for i in 0..count {
        b.put_record(
            "Requirement",
            &format!("req:filler-{i:03}"),
            req(
                &format!("Filler {i}"),
                "A filler record that holds a word or two.",
            ),
        );
    }
    b.commit();
}

/// Detailed design 5, section 8: "with an index from an older backup it rebuilds, and says so". The lists after
/// the backup's commit were confirmed and dropped since, so they cannot be replayed (interface 5, rule 7).
fn an_index_from_an_older_backup_is_rebuilt_and_says_so(backend: Backend) {
    let fixture = Fixture::new(backend, "older-index");
    let open = fixture.make();
    write_req(&open.design, "req:a", "A", "The anemometer reads the wind.");
    open.search
        .search(&*open.design.view(), "wind", None, 10, None)
        .unwrap();
    let closed = fixture.close(open);
    let backup = fixture.folder.join("index-backup");
    copy_folder(&fixture.index_folder(), &backup);

    let open = fixture.reopen(closed);
    for (id, word) in [
        ("req:b", "barometer"),
        ("req:c", "compass"),
        ("req:d", "dial"),
    ] {
        write_req(&open.design, id, id, &format!("The {word} is read."));
        open.search.wait_confirmed().unwrap();
    }
    let closed = fixture.close(open);
    std::fs::remove_dir_all(fixture.index_folder()).unwrap();
    copy_folder(&backup, &fixture.index_folder());

    let open = fixture.reopen(closed);
    let found = open
        .search
        .search(&*open.design.view(), "compass", None, 10, None)
        .unwrap();
    assert_eq!(ids(&found), ["req:c"]);
    let why: Vec<(Why, u64)> = found
        .rebuilt
        .iter()
        .map(|r| (r.why.clone(), r.records))
        .collect();
    assert_eq!(why, [(Why::ListsNotKept, 4)]);
}

/// Interface 5, rule 7: an index that holds a commit number the store does not know is built again from a view,
/// and that is reported. The store is made again with the same id and fewer commits, as a store restored from an
/// older backup is.
fn a_store_that_does_not_know_the_indexs_commit_has_its_index_rebuilt_and_says_so(
    backend: Backend,
) {
    let fixture = Fixture::new(backend, "older-store");
    let open = fixture.make();
    for (id, word) in [
        ("req:a", "anvil"),
        ("req:b", "bellows"),
        ("req:c", "crucible"),
    ] {
        write_req(&open.design, id, id, &format!("The {word} is used."));
    }
    let index_at = open.search.wait_confirmed().unwrap();
    drop(fixture.close(open));

    let open = fixture.make_again();
    write_req(&open.design, "req:a", "a", "The anvil is used.");
    let store_at = open.design.view().commit_number();
    assert!(store_at < index_at);
    let found = open
        .search
        .search(&*open.design.view(), "bellows anvil", None, 10, None)
        .unwrap();
    assert_eq!(
        ids(&found),
        ["req:a"],
        "the record the store does not hold is gone"
    );
    let why: Vec<Why> = found.rebuilt.iter().map(|r| r.why.clone()).collect();
    assert_eq!(
        why,
        [Why::UnknownCommit {
            index: index_at.get(),
            store: store_at.get()
        }]
    );
}

/// Detailed design 5, section 8: "many lists taken in make one index commit" (choice T3).
fn lists_ready_together_are_taken_in_with_one_index_commit(backend: Backend) {
    let fixture = Fixture::new(backend, "one-commit");
    let open = fixture.make();
    write_req(&open.design, "req:first", "First", "The first one.");
    open.search
        .search(&*open.design.view(), "first", None, 10, None)
        .unwrap();
    // Held first, then counted: once `hold` returns, no take-in by the worker is under way.
    open.search.hold(true);
    let commits = open.search.index_commits();
    for i in 0..12 {
        write_req(
            &open.design,
            &format!("req:{i}"),
            "Many",
            &format!("Lists word{i}."),
        );
    }
    for i in 0..12 {
        let found = open
            .search
            .search(&*open.design.view(), &format!("word{i}"), None, 10, None)
            .unwrap();
        assert_eq!(ids(&found), [format!("req:{i}")]);
    }
    assert_eq!(
        open.search.index_commits() - commits,
        1,
        "twelve lists, one index commit"
    );
    assert_eq!(open.search.rebuilds(), 1);
}

/// Detailed design 5, section 8: "an empty search on an index short of the store rebuilds and finds the record"
/// (choice T7). A record's document is taken out of the index behind its back, its stamp kept, so nothing but the
/// count can tell.
fn an_empty_search_on_an_index_short_of_the_store_rebuilds_and_finds_the_record(backend: Backend) {
    let fixture = Fixture::new(backend, "short");
    let open = fixture.make();
    write_req(&open.design, "req:a", "Alpha", "The alpha record.");
    write_req(&open.design, "req:b", "Bravo", "The bravo record.");
    write_req(&open.design, "req:c", "Charlie", "The charlie record.");
    open.search
        .search(&*open.design.view(), "alpha", None, 10, None)
        .unwrap();
    let closed = fixture.close(open);
    take_a_document_out(&fixture.index_folder(), "Requirement", "req:b");

    let open = fixture.reopen(closed);
    let alpha = open
        .search
        .search(&*open.design.view(), "alpha", None, 10, None)
        .unwrap();
    assert_eq!(
        (ids(&alpha), alpha.rebuilt.len()),
        (vec!["req:a".to_string()], 0),
        "a search that finds is not checked"
    );
    let bravo = open
        .search
        .search(&*open.design.view(), "bravo", None, 10, None)
        .unwrap();
    assert_eq!(ids(&bravo), ["req:b"]);
    let why: Vec<Why> = bravo.rebuilt.iter().map(|r| r.why.clone()).collect();
    assert_eq!(
        why,
        [Why::CountsDiffered {
            indexed: 2,
            searchable: 3
        }]
    );
    let nothing = open
        .search
        .search(&*open.design.view(), "zulu", None, 10, None)
        .unwrap();
    assert!(
        nothing.hits.is_empty() && nothing.rebuilt.is_empty(),
        "an index the count agrees with is not rebuilt"
    );
}

on_both_backends!(
    a_search_on_a_view_at_commit_n_finds_a_record_written_in_commit_n,
    a_search_on_a_view_at_commit_n_does_not_find_a_record_deleted_in_commit_n,
    stopped_between_the_commit_and_the_index_the_next_search_replays_the_list_and_scans_nothing,
    an_index_from_an_older_backup_is_rebuilt_and_says_so,
    a_store_that_does_not_know_the_indexs_commit_has_its_index_rebuilt_and_says_so,
    lists_ready_together_are_taken_in_with_one_index_commit,
    an_empty_search_on_an_index_short_of_the_store_rebuilds_and_finds_the_record,
);

/// Take one record's document out of a closed index, keeping what its last commit carried. The document's key is
/// the record's type and id joined by a zero byte (`index.rs`).
fn take_a_document_out(folder: &std::path::Path, record_type: &str, id: &str) {
    let index = tantivy::Index::open_in_dir(folder).unwrap();
    let payload = index.load_metas().unwrap().payload.expect("a stamp");
    let uid = index.schema().get_field("uid").unwrap();
    let mut writer = index
        .writer_with_num_threads::<tantivy::TantivyDocument>(1, 15_000_000)
        .unwrap();
    writer.delete_term(tantivy::Term::from_field_text(
        uid,
        &format!("{record_type}\u{0}{id}"),
    ));
    let mut prepared = writer.prepare_commit().unwrap();
    prepared.set_payload(&payload);
    prepared.commit().unwrap();
    writer.wait_merging_threads().unwrap();
}

fn copy_folder(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_file() {
            std::fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
        }
    }
}

/// The child's folder, handed to it by `the_program_killed_after_its_commit`.
#[cfg(feature = "rocksdb")]
const CHILD_FOLDER: &str = "SEARCH_CHECK_KILLED_CHILD_FOLDER";

/// Interface 5, section 9, on RocksDB with a real process: a child process opens the design, writes a record with
/// the worker held back, and is killed (`abort`) before the index takes the list in. The next open replays the
/// list, rebuilds nothing and scans nothing.
#[cfg(feature = "rocksdb")]
#[test]
fn the_program_killed_after_its_commit_loses_nothing_and_the_next_open_scans_nothing() {
    let fixture = Fixture::new(Backend::RocksDb, "killed");
    let open = fixture.make();
    many_records(&open.design, 300);
    open.search
        .search(&*open.design.view(), "filler", None, 5, None)
        .unwrap();
    drop(fixture.close(open));

    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "the_child_killed_after_its_commit",
            "--test-threads",
            "1",
            "--nocapture",
        ])
        .env(CHILD_FOLDER, &fixture.folder)
        .status()
        .unwrap();
    assert!(!status.success(), "the child was killed: {status}");

    the_next_search_replays_and_scans_nothing(&fixture, Closed::left_on_disk());
}

/// The child of the check above. Run on its own, with no folder handed to it, it does nothing.
#[cfg(feature = "rocksdb")]
#[test]
fn the_child_killed_after_its_commit() {
    let Some(folder) = std::env::var_os(CHILD_FOLDER) else {
        return;
    };
    let fixture = Fixture {
        backend: Backend::RocksDb,
        folder: folder.into(),
    };
    let open = fixture.reopen(Closed::left_on_disk());
    open.search.hold(true);
    write_req(
        &open.design,
        "req:late",
        "Late",
        "The heliostat tracks the sun.",
    );
    std::process::abort();
}
