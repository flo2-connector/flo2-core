//! The check of interface 1 (`docs/interfaces/01-storage.md`, section 8) and of detailed design 1's own choices
//! (`docs/detailed-design/01-store.md`, section 8), run as one set against both backends: in memory always, and
//! RocksDB when the crate is built with its `rocksdb` feature.
//!
//! The checks that only RocksDB can show (a commit cut off by killing the process, a second process's open, a scan
//! larger than the memory limit, the shared budget) are in `tests/process.rs` and `tests/memory_limit.rs`.

use std::path::PathBuf;
use std::sync::Arc;
use std::thread;

use store::{
    Batch, CommitNumber, Direction, Found, KeyRange, KeySpace, OpenMode, OpenStore, Place, ReadBy,
    Store, StoreError, StoreView,
};

/// The key spaces every check opens with: one of each way of reading.
fn key_spaces() -> Vec<KeySpace> {
    vec![
        KeySpace::new("whole", ReadBy::WholeKey),
        KeySpace::new("fixed", ReadBy::FixedPrefix(4)),
        KeySpace::new("ordered", ReadBy::KeyOrder),
    ]
}

const SPACES: [&str; 3] = ["whole", "fixed", "ordered"];

/// One backend under check: where its store lives, and how it is made and opened again.
struct Backend {
    name: &'static str,
    folder: Option<tempfile::TempDir>,
}

impl Backend {
    fn all() -> Vec<Backend> {
        let mut all = vec![Backend {
            name: "memory",
            folder: None,
        }];
        if cfg!(feature = "rocksdb") {
            all.push(Backend {
                name: "rocksdb",
                folder: Some(tempfile::tempdir().expect("a temporary folder")),
            });
        }
        all
    }

    fn place(&self) -> Place {
        match &self.folder {
            None => Place::Memory,
            Some(folder) => Place::Folder(self.path(folder)),
        }
    }

    fn path(&self, folder: &tempfile::TempDir) -> PathBuf {
        folder.path().join("store")
    }

    fn on_disk(&self) -> bool {
        self.folder.is_some()
    }

    fn make(&self) -> Store {
        Store::open(&self.place(), &key_spaces(), OpenMode::MakeNew).expect("a new store")
    }

    /// Open again what `make` made. In memory there is nothing to open again: a new store is made, its commit
    /// number at zero (interface 1, rule 8).
    fn reopen(&self) -> Store {
        let mode = if self.on_disk() {
            OpenMode::OpenExisting
        } else {
            OpenMode::MakeNew
        };
        Store::open(&self.place(), &key_spaces(), mode).expect("the store opened again")
    }
}

fn put(store: &Store, key_space: &str, key: &[u8], value: &[u8]) -> CommitNumber {
    let mut batch = Batch::new();
    batch.put(key_space, key, value);
    store.commit(batch).expect("a commit")
}

fn pairs(scan: store::Scan) -> Vec<(Vec<u8>, Vec<u8>)> {
    scan.collect::<Result<_, _>>()
        .expect("a scan that does not fail")
}

fn keys(scan: store::KeyScan) -> Vec<Vec<u8>> {
    scan.collect::<Result<_, _>>()
        .expect("a key scan that does not fail")
}

// ---------------------------------------------------------------------------------------------------------------
// Interface 1, section 8
// ---------------------------------------------------------------------------------------------------------------

/// "A view taken before a commit still reads the old values after it."
#[test]
fn a_view_taken_before_a_commit_still_reads_the_old_values_after_it() {
    for backend in Backend::all() {
        let store = backend.make();
        for space in SPACES {
            let mut batch = Batch::new();
            batch
                .put(space, "keyA0001", "one")
                .put(space, "keyA0002", "two");
            store.commit(batch).unwrap();
        }
        let before = store.view().unwrap();
        for space in SPACES {
            let mut batch = Batch::new();
            batch
                .put(space, "keyA0001", "changed")
                .delete(space, "keyA0002")
                .put(space, "keyA0003", "three")
                .delete_prefix(space, "zzzz");
            store.commit(batch).unwrap();
        }
        let after = store.view().unwrap();
        assert!(
            after.commit_number() > before.commit_number(),
            "{}",
            backend.name
        );
        for space in SPACES {
            let label = format!("{} {space}", backend.name);
            assert_eq!(
                before.get(space, b"keyA0001").unwrap(),
                Some(b"one".to_vec()),
                "{label}"
            );
            assert_eq!(
                before.get(space, b"keyA0002").unwrap(),
                Some(b"two".to_vec()),
                "{label}"
            );
            assert_eq!(before.get(space, b"keyA0003").unwrap(), None, "{label}");
            assert_eq!(before.count(space, b"keyA").unwrap(), 2, "{label}");
            assert_eq!(
                pairs(
                    before
                        .scan(space, KeyRange::prefix("keyA"), Direction::Forwards)
                        .unwrap()
                ),
                vec![
                    (b"keyA0001".to_vec(), b"one".to_vec()),
                    (b"keyA0002".to_vec(), b"two".to_vec())
                ],
                "{label}"
            );
            assert_eq!(
                after.get(space, b"keyA0001").unwrap(),
                Some(b"changed".to_vec()),
                "{label}"
            );
            assert_eq!(after.get(space, b"keyA0002").unwrap(), None, "{label}");
            assert_eq!(after.count(space, b"keyA").unwrap(), 2, "{label}");
        }
        // A scan taken before a commit, pulled after it, still reads its view.
        let scan = before
            .scan("ordered", KeyRange::all(), Direction::Forwards)
            .unwrap();
        put(&store, "ordered", b"keyA0000", b"zero");
        assert_eq!(pairs(scan).len(), 2, "{}", backend.name);
        store.close().unwrap();
    }
}

/// "A batch whose commit is cut off leaves all of it or none of it" is RocksDB only: `tests/process.rs`. What can
/// be shown on both backends is that a commit refused part way (its last step names an unknown key space) leaves
/// nothing of the batch.
#[test]
fn a_refused_commit_leaves_nothing_of_its_batch() {
    for backend in Backend::all() {
        let store = backend.make();
        let mut batch = Batch::new();
        batch
            .put("ordered", "a", "1")
            .put("whole", "b", "2")
            .put("nowhere", "c", "3");
        let refused = store.commit(batch).expect_err("an unknown key space");
        assert_eq!(
            refused,
            StoreError::UnknownKeySpace {
                name: "nowhere".to_string()
            },
            "{}",
            backend.name
        );
        let view = store.view().unwrap();
        assert_eq!(view.commit_number(), CommitNumber::ZERO, "{}", backend.name);
        assert_eq!(view.get("ordered", b"a").unwrap(), None, "{}", backend.name);
        assert_eq!(view.get("whole", b"b").unwrap(), None, "{}", backend.name);
        store.close().unwrap();
    }
}

/// "'Delete every key under this prefix' removes an earlier put of the same batch and keeps a later one."
#[test]
fn delete_under_a_prefix_removes_an_earlier_put_of_the_same_batch_and_keeps_a_later_one() {
    for backend in Backend::all() {
        let store = backend.make();
        for space in SPACES {
            let label = format!("{} {space}", backend.name);
            let mut setup = Batch::new();
            setup
                .put(space, "pref0001", "stored")
                .put(space, "prez0001", "outside");
            store.commit(setup).unwrap();

            let mut batch = Batch::new();
            batch
                .put(space, "pref0002", "earlier")
                .delete_prefix(space, "pref")
                .put(space, "pref0003", "later");
            store.commit(batch).unwrap();

            let view = store.view().unwrap();
            assert_eq!(
                view.get(space, b"pref0001").unwrap(),
                None,
                "{label}: a key stored before"
            );
            assert_eq!(
                view.get(space, b"pref0002").unwrap(),
                None,
                "{label}: an earlier put"
            );
            assert_eq!(
                view.get(space, b"pref0003").unwrap(),
                Some(b"later".to_vec()),
                "{label}: a later put"
            );
            assert_eq!(
                view.get(space, b"prez0001").unwrap(),
                Some(b"outside".to_vec()),
                "{label}: outside"
            );
            assert_eq!(view.count(space, b"pref").unwrap(), 1, "{label}");
        }
        store.close().unwrap();
    }
}

/// The same rule where no key bounds the prefix from above: the empty prefix (every key) and a prefix of `0xFF`
/// bytes, which RocksDB cannot delete as one range.
#[test]
fn delete_under_a_prefix_with_no_key_past_it_keeps_the_same_rule() {
    for backend in Backend::all() {
        let store = backend.make();
        let label = backend.name;
        let mut setup = Batch::new();
        setup
            .put("ordered", [0xFE], "below")
            .put("ordered", [0xFF], "ff")
            .put("ordered", [0xFF, 0x00], "ff 00")
            .put("ordered", [0xFF, 0xFF, 0x01], "ff ff 01");
        store.commit(setup).unwrap();

        let mut batch = Batch::new();
        batch
            .put("ordered", [0xFF, 0xFF, 0xFF, 0x02], "earlier")
            .delete_prefix("ordered", [0xFF])
            .put("ordered", [0xFF, 0xFF, 0x03], "later");
        store.commit(batch).unwrap();
        let view = store.view().unwrap();
        assert_eq!(
            keys(
                view.scan_keys("ordered", KeyRange::all(), Direction::Forwards)
                    .unwrap()
            ),
            vec![vec![0xFE], vec![0xFF, 0xFF, 0x03]],
            "{label}"
        );

        let mut everything = Batch::new();
        everything
            .put("ordered", "x", "earlier")
            .delete_prefix("ordered", "")
            .put("ordered", "y", "later");
        store.commit(everything).unwrap();
        let view = store.view().unwrap();
        assert_eq!(
            keys(
                view.scan_keys("ordered", KeyRange::all(), Direction::Forwards)
                    .unwrap()
            ),
            vec![b"y".to_vec()],
            "{label}"
        );
        store.close().unwrap();
    }
}

/// "A count and a key scan copy no value out (counted at the backend)."
#[test]
fn a_count_and_a_key_scan_copy_no_value_out() {
    for backend in Backend::all() {
        let store = backend.make();
        let mut batch = Batch::new();
        for i in 0..200u32 {
            batch.put("fixed", format!("tttt{i:04}"), vec![7u8; 1000]);
        }
        store.commit(batch).unwrap();
        let view = store.view().unwrap();
        let before = store.stats().values_copied_out;
        let keys_before = store.stats().keys_passed_over;

        assert_eq!(
            view.count("fixed", b"tttt").unwrap(),
            200,
            "{}",
            backend.name
        );
        assert_eq!(view.count("fixed", b"").unwrap(), 200, "{}", backend.name);
        for direction in [Direction::Forwards, Direction::Backwards] {
            let listed = keys(
                view.scan_keys("fixed", KeyRange::prefix("tttt"), direction)
                    .unwrap(),
            );
            assert_eq!(listed.len(), 200, "{} {direction:?}", backend.name);
        }
        assert_eq!(
            store.stats().values_copied_out,
            before,
            "{}: no value copied out",
            backend.name
        );
        // But every key they pass over is counted (owner's word, 2026-12-06): two counts and two key scans of 200.
        assert_eq!(
            store.stats().keys_passed_over,
            keys_before + 800,
            "{}: the keys passed over",
            backend.name
        );

        // The counter does count: a scan of pairs and a get each copy values out.
        assert_eq!(
            pairs(
                view.scan("fixed", KeyRange::prefix("tttt"), Direction::Forwards)
                    .unwrap()
            )
            .len(),
            200
        );
        view.get("fixed", b"tttt0001").unwrap();
        assert_eq!(
            store.stats().values_copied_out,
            before + 201,
            "{}",
            backend.name
        );
        // A scan of pairs passes over its keys too; a get passes over none.
        assert_eq!(
            store.stats().keys_passed_over,
            keys_before + 1000,
            "{}",
            backend.name
        );
        store.close().unwrap();
    }
}

/// "A scan of far more keys than fit the memory limit completes in bounded memory": RocksDB only,
/// `tests/memory_limit.rs`.
///
/// "The commit number is the same after a close and an open, and higher after any commit that changed
/// something." The in-memory backend's number starts at zero each time (rule 8), so the first half is RocksDB
/// only.
#[test]
fn the_commit_number_is_the_same_after_a_close_and_an_open_and_higher_after_a_change() {
    for backend in Backend::all() {
        let store = backend.make();
        assert_eq!(
            store.last_commit_number(),
            CommitNumber::ZERO,
            "{}",
            backend.name
        );
        let first = put(&store, "whole", b"k", b"1");
        assert!(first > CommitNumber::ZERO, "{}", backend.name);
        let second = put(&store, "whole", b"k", b"2");
        assert!(second > first, "{}", backend.name);
        store.close().unwrap();

        let reopened = backend.reopen();
        if backend.on_disk() {
            assert_eq!(reopened.last_commit_number(), second, "{}", backend.name);
            assert_eq!(
                reopened.view().unwrap().commit_number(),
                second,
                "{}",
                backend.name
            );
            assert_eq!(
                reopened.view().unwrap().get("whole", b"k").unwrap(),
                Some(b"2".to_vec())
            );
        } else {
            assert_eq!(
                reopened.last_commit_number(),
                CommitNumber::ZERO,
                "{}",
                backend.name
            );
        }
        let base = if backend.on_disk() {
            second
        } else {
            CommitNumber::ZERO
        };
        let third = put(&reopened, "whole", b"k", b"3");
        assert_eq!(third.get(), base.get() + 1, "{}", backend.name);
        assert_eq!(third, reopened.last_commit_number(), "{}", backend.name);
        reopened.close().unwrap();
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Detailed design 1, section 8: the tests of its own choices
// ---------------------------------------------------------------------------------------------------------------

/// Choice C2: the commit number has no gaps over many commits, and a batch that changes nothing leaves it as it
/// was.
#[test]
fn the_commit_number_has_no_gaps_and_an_empty_batch_leaves_it() {
    for backend in Backend::all() {
        let store = backend.make();
        let mut expected = 0u64;
        for i in 0..150u32 {
            let mut batch = Batch::new();
            batch.put(SPACES[i as usize % 3], i.to_be_bytes(), "v");
            if i % 10 == 0 {
                batch.delete_prefix("ordered", [0x00]);
            }
            expected += 1;
            assert_eq!(
                store.commit(batch).unwrap().get(),
                expected,
                "{}",
                backend.name
            );
            if i % 7 == 0 {
                assert_eq!(
                    store.commit(Batch::new()).unwrap().get(),
                    expected,
                    "{}: empty",
                    backend.name
                );
                assert_eq!(
                    store.last_commit_number().get(),
                    expected,
                    "{}",
                    backend.name
                );
            }
        }
        assert_eq!(
            store.view().unwrap().commit_number().get(),
            150,
            "{}",
            backend.name
        );
        store.close().unwrap();
    }
}

/// The view's one owned value (section 3, "Take a view"): a view sent to another thread and held after every
/// other handle is dropped still reads correctly, and so does a scan made from it before.
#[test]
fn a_view_sent_to_another_thread_and_held_after_every_other_handle_is_dropped_still_reads() {
    for backend in Backend::all() {
        let store = backend.make();
        let mut batch = Batch::new();
        for i in 0..500u32 {
            batch.put("fixed", format!("held{i:04}"), format!("value {i}"));
        }
        store.commit(batch).unwrap();
        let view = store.view().unwrap();
        let scan = view
            .scan("fixed", KeyRange::prefix("held"), Direction::Backwards)
            .unwrap();
        let keys_only = view
            .scan_keys("fixed", KeyRange::prefix("held"), Direction::Forwards)
            .unwrap();
        store.close().unwrap();

        let name = backend.name;
        let reader = thread::spawn(move || {
            assert_eq!(view.count("fixed", b"held").unwrap(), 500, "{name}");
            assert_eq!(
                view.get("fixed", b"held0042").unwrap(),
                Some(b"value 42".to_vec()),
                "{name}"
            );
            let many = view
                .get_many("fixed", &[b"held0001".to_vec(), b"none".to_vec()])
                .unwrap();
            assert_eq!(many, vec![Some(b"value 1".to_vec()), None], "{name}");
            drop(view);
            let read = pairs(scan);
            assert_eq!(read.len(), 500, "{name}");
            assert_eq!(
                read[0],
                (b"held0499".to_vec(), b"value 499".to_vec()),
                "{name}"
            );
            assert_eq!(keys(keys_only).len(), 500, "{name}");
        });
        reader.join().expect("the reading thread");
    }
}

/// Rules 1 and 7: a store is shared across threads, and a view or a scan can go to any thread.
#[test]
fn a_store_a_view_and_a_scan_can_go_to_any_thread() {
    fn shared<T: Send + Sync>() {}
    fn sent<T: Send>() {}
    shared::<Store>();
    shared::<store::View>();
    sent::<store::Scan>();
    sent::<store::KeyScan>();
    // The same behind the two traits (added 2026-12-16).
    shared::<Arc<dyn OpenStore>>();
    shared::<Arc<dyn StoreView>>();
}

/// The two traits the module above reaches a store through (interface 1, section 3; added 2026-12-16): asked
/// through them, a store and a view of it answer as they do when asked directly, on both backends.
#[test]
fn a_store_and_a_view_answer_through_the_two_traits_as_they_do_directly() {
    for backend in Backend::all() {
        let name = backend.name;
        let store: Box<dyn OpenStore> = Box::new(backend.make());
        assert_eq!(store.key_spaces(), key_spaces(), "{name}");
        let held = &store.key_spaces()[0];
        assert_eq!(*held, KeySpace::new(held.name(), held.read_by()), "{name}");
        assert!(!store.is_read_only(), "{name}");
        assert_eq!(store.last_commit_number(), CommitNumber::ZERO, "{name}");
        let empty = store.view().unwrap();

        let mut batch = Batch::new();
        for i in 0..6u32 {
            batch.put("fixed", format!("item{i:04}"), format!("value {i}"));
        }
        batch.put("whole", "one", "1");
        let number = store.commit(batch).unwrap();
        assert_eq!(number.get(), 1, "{name}");
        assert_eq!(store.last_commit_number(), number, "{name}");
        // A batch with no step commits nothing; a key space the store was not opened with is refused.
        assert_eq!(store.commit(Batch::new()).unwrap(), number, "{name}");
        let mut wrong = Batch::new();
        wrong.put("no such space", "k", "v");
        assert!(
            matches!(store.commit(wrong), Err(StoreError::UnknownKeySpace { .. })),
            "{name}"
        );

        let view = store.view().unwrap();
        assert_eq!(view.commit_number(), number, "{name}");
        assert_eq!(empty.commit_number(), CommitNumber::ZERO, "{name}");
        assert_eq!(empty.count("fixed", b"item").unwrap(), 0, "{name}");
        assert_eq!(
            view.get("fixed", b"item0003").unwrap(),
            Some(b"value 3".to_vec()),
            "{name}"
        );
        assert_eq!(view.get("fixed", b"item9999").unwrap(), None, "{name}");
        assert_eq!(
            view.get_many("fixed", &[b"item0005".to_vec(), b"absent".to_vec()])
                .unwrap(),
            [Some(b"value 5".to_vec()), None],
            "{name}"
        );
        let read = pairs(
            view.scan(
                "fixed",
                KeyRange::between("item0001", "item0003"),
                Direction::Backwards,
            )
            .unwrap(),
        );
        assert_eq!(read.len(), 3, "{name}");
        assert_eq!(
            read[0],
            (b"item0003".to_vec(), b"value 3".to_vec()),
            "{name}"
        );
        assert_eq!(
            keys(
                view.scan_keys("fixed", KeyRange::prefix("item"), Direction::Forwards)
                    .unwrap()
            )
            .len(),
            6,
            "{name}"
        );
        assert_eq!(view.count("fixed", b"item").unwrap(), 6, "{name}");
        assert!(
            matches!(
                view.get("no such space", b"k"),
                Err(StoreError::UnknownKeySpace { .. })
            ),
            "{name}"
        );

        // What the store reports of itself: two views held, and the values and keys the reads above took.
        let stats = store.stats();
        assert_eq!(stats.views_held, 2, "{name}");
        assert_eq!(stats.values_copied_out, 5, "{name}");
        assert_eq!(stats.keys_passed_over, 15, "{name}");

        let into = tempfile::tempdir().expect("a temporary folder");
        let copied = store.copy_while_open(&into.path().join("copy"));
        if backend.on_disk() {
            assert_eq!(copied.unwrap(), number, "{name}");
        } else {
            assert!(
                matches!(copied, Err(StoreError::NotInMemory { .. })),
                "{name}"
            );
        }
        drop((empty, view));
        store.close().unwrap();
        // Closed through the trait, an on-disk store opens again at the same commit number.
        if backend.on_disk() {
            let again = backend.reopen();
            assert_eq!(again.last_commit_number(), number, "{name}");
            again.close().unwrap();
        }
    }
}

/// On disk, a store's folder is free again once its last view is let go.
#[test]
fn a_store_closed_with_a_view_held_opens_again_once_the_view_is_let_go() {
    for backend in Backend::all().into_iter().filter(Backend::on_disk) {
        let store = backend.make();
        put(&store, "whole", b"k", b"v");
        let view = store.view().unwrap();
        store.close().unwrap();
        let refused = Store::open(&backend.place(), &key_spaces(), OpenMode::OpenExisting)
            .expect_err("still held");
        assert!(
            matches!(refused, StoreError::HeldByAnotherProcess { .. }),
            "{refused:?}"
        );
        assert_eq!(view.get("whole", b"k").unwrap(), Some(b"v".to_vec()));
        drop(view);
        backend.reopen().close().unwrap();
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The other rules of interface 1, section 4
// ---------------------------------------------------------------------------------------------------------------

/// Rule 6: deleting a key that is absent is not a failure; naming a key space the store was not opened with is,
/// for every ask.
#[test]
fn deleting_an_absent_key_is_not_a_failure_and_an_unknown_key_space_is() {
    for backend in Backend::all() {
        let store = backend.make();
        let mut batch = Batch::new();
        batch
            .delete("whole", "never there")
            .delete_prefix("ordered", "never");
        store.commit(batch).expect("deleting absent keys");

        let unknown = || StoreError::UnknownKeySpace {
            name: "nowhere".to_string(),
        };
        let view = store.view().unwrap();
        assert_eq!(
            view.get("nowhere", b"k").unwrap_err(),
            unknown(),
            "{}",
            backend.name
        );
        assert_eq!(
            view.get_many("nowhere", &[b"k"]).unwrap_err(),
            unknown(),
            "{}",
            backend.name
        );
        assert_eq!(
            view.count("nowhere", b"").unwrap_err(),
            unknown(),
            "{}",
            backend.name
        );
        assert_eq!(
            view.scan("nowhere", KeyRange::all(), Direction::Forwards)
                .unwrap_err(),
            unknown(),
            "{}",
            backend.name
        );
        assert_eq!(
            view.scan_keys("nowhere", KeyRange::all(), Direction::Backwards)
                .unwrap_err(),
            unknown(),
            "{}",
            backend.name
        );
        let mut batch = Batch::new();
        batch.delete("nowhere", "k");
        assert_eq!(
            store.commit(batch).unwrap_err(),
            unknown(),
            "{}",
            backend.name
        );
        store.close().unwrap();
    }
}

/// A scan goes in key order, forwards or backwards, within a prefix or between a first and a last key (both
/// included); get many answers in the order asked.
#[test]
fn a_scan_keeps_key_order_both_ways_within_its_range_and_get_many_keeps_the_order_asked() {
    for backend in Backend::all() {
        let store = backend.make();
        for space in SPACES {
            let mut batch = Batch::new();
            for key in ["aaaa1", "aaaa2", "aaab1", "aab", "b", "aaaa3"] {
                batch.put(space, key, key.to_uppercase());
            }
            store.commit(batch).unwrap();
        }
        let view = store.view().unwrap();
        for space in SPACES {
            let label = format!("{} {space}", backend.name);
            let scanned = |range: KeyRange, direction| {
                keys(view.scan_keys(space, range, direction).unwrap())
                    .into_iter()
                    .map(|key| String::from_utf8(key).unwrap())
                    .collect::<Vec<_>>()
            };
            assert_eq!(
                scanned(KeyRange::prefix("aaaa"), Direction::Forwards),
                ["aaaa1", "aaaa2", "aaaa3"],
                "{label}"
            );
            assert_eq!(
                scanned(KeyRange::prefix("aaaa"), Direction::Backwards),
                ["aaaa3", "aaaa2", "aaaa1"],
                "{label}"
            );
            assert_eq!(
                scanned(KeyRange::prefix("aa"), Direction::Forwards).len(),
                5,
                "{label}"
            );
            assert_eq!(
                scanned(KeyRange::prefix("c"), Direction::Forwards),
                Vec::<String>::new(),
                "{label}"
            );
            assert_eq!(
                scanned(KeyRange::between("aaaa2", "aab"), Direction::Forwards),
                ["aaaa2", "aaaa3", "aaab1", "aab"],
                "{label}"
            );
            assert_eq!(
                scanned(KeyRange::between("aaaa2", "aab"), Direction::Backwards),
                ["aab", "aaab1", "aaaa3", "aaaa2"],
                "{label}"
            );
            assert_eq!(
                scanned(KeyRange::between("b", "a"), Direction::Forwards),
                Vec::<String>::new(),
                "{label}"
            );
            assert_eq!(
                scanned(KeyRange::all(), Direction::Backwards)
                    .first()
                    .map(String::as_str),
                Some("b")
            );
            let first = pairs(
                view.scan(space, KeyRange::prefix("aaab"), Direction::Forwards)
                    .unwrap(),
            );
            assert_eq!(
                first,
                vec![(b"aaab1".to_vec(), b"AAAB1".to_vec())],
                "{label}"
            );
            assert_eq!(
                view.get_many(space, &["b", "missing", "aaaa1"]).unwrap(),
                vec![Some(b"B".to_vec()), None, Some(b"AAAA1".to_vec())],
                "{label}"
            );
        }
        store.close().unwrap();
    }
}

/// Section 6: the store reports the number of views held and the age of the oldest; a scan holds its view.
#[test]
fn the_store_reports_the_views_held_and_the_age_of_the_oldest() {
    for backend in Backend::all() {
        let store = backend.make();
        assert_eq!(store.stats().views_held, 0, "{}", backend.name);
        assert_eq!(store.stats().oldest_view_age, None, "{}", backend.name);
        let first = store.view().unwrap();
        thread::sleep(std::time::Duration::from_millis(20));
        let second = store.view().unwrap();
        let stats = store.stats();
        assert_eq!(stats.views_held, 2, "{}", backend.name);
        assert!(
            stats.oldest_view_age.unwrap() >= std::time::Duration::from_millis(20),
            "{}",
            backend.name
        );
        let scan = first
            .scan("whole", KeyRange::all(), Direction::Forwards)
            .unwrap();
        drop(first);
        assert_eq!(
            store.stats().views_held,
            2,
            "{}: the scan holds the first view",
            backend.name
        );
        drop(scan);
        let clone = second.clone();
        drop(second);
        assert_eq!(
            store.stats().views_held,
            1,
            "{}: a clone is the same view",
            backend.name
        );
        drop(clone);
        assert_eq!(store.stats().views_held, 0, "{}", backend.name);
        store.close().unwrap();
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Opening, read-only, copy while open (sections 3 and 5)
// ---------------------------------------------------------------------------------------------------------------

/// "Make new" refuses a place that holds a store; "open existing" and "open read-only" refuse one that does not.
#[test]
fn an_open_refuses_a_place_that_is_not_what_it_asked_for() {
    for backend in Backend::all() {
        let mismatch = |mode| {
            let refused = Store::open(&backend.place(), &key_spaces(), mode).expect_err("refused");
            match refused {
                StoreError::PlaceMismatch { found, .. } => found,
                other => panic!("{}: {other:?}", backend.name),
            }
        };
        if backend.on_disk() {
            assert_eq!(mismatch(OpenMode::OpenExisting), Found::NoStore);
            assert_eq!(mismatch(OpenMode::ReadOnly), Found::NoStore);
            backend.make().close().unwrap();
            assert_eq!(mismatch(OpenMode::MakeNew), Found::AStore);
        } else {
            assert_eq!(mismatch(OpenMode::OpenExisting), Found::NothingInMemory);
            assert_eq!(mismatch(OpenMode::ReadOnly), Found::NothingInMemory);
        }
    }
}

/// A store opened read-only reads, and refuses every commit.
#[test]
fn a_read_only_store_reads_and_refuses_a_commit() {
    for backend in Backend::all().into_iter().filter(Backend::on_disk) {
        let store = backend.make();
        let number = put(&store, "ordered", b"k", b"v");
        store.close().unwrap();

        let read_only =
            Store::open(&backend.place(), &key_spaces(), OpenMode::ReadOnly).expect("read-only");
        assert!(read_only.is_read_only());
        assert_eq!(read_only.last_commit_number(), number);
        let view = read_only.view().unwrap();
        assert_eq!(view.commit_number(), number);
        assert_eq!(view.get("ordered", b"k").unwrap(), Some(b"v".to_vec()));
        let mut batch = Batch::new();
        batch.put("ordered", "k", "w");
        assert_eq!(read_only.commit(batch).unwrap_err(), StoreError::ReadOnly);
        assert_eq!(
            read_only.commit(Batch::new()).unwrap_err(),
            StoreError::ReadOnly
        );

        // A key space the store does not have cannot be added by a read-only open.
        let more = [key_spaces(), vec![KeySpace::new("later", ReadBy::KeyOrder)]].concat();
        let refused =
            Store::open(&backend.place(), &more, OpenMode::ReadOnly).expect_err("refused");
        assert!(
            matches!(&refused, StoreError::PlaceMismatch { found: Found::NoSuchKeySpace(name), .. } if name == "later"),
            "{refused:?}"
        );
        drop(view);
        read_only.close().unwrap();

        // Opened for writing, the store adds it.
        let added = Store::open(&backend.place(), &more, OpenMode::OpenExisting)
            .expect("a key space added");
        put(&added, "later", b"k", b"v");
        added.close().unwrap();
    }
}

/// Copy while open: a complete copy as of one commit number, usable as a store; the in-memory backend refuses it.
#[test]
fn a_copy_while_open_is_a_complete_store_as_of_one_commit() {
    for backend in Backend::all() {
        let store = backend.make();
        let mut batch = Batch::new();
        for i in 0..300u32 {
            batch.put("fixed", format!("copy{i:04}"), format!("{i}"));
        }
        let number = store.commit(batch).unwrap();
        let into = tempfile::tempdir().expect("a temporary folder");
        if !backend.on_disk() {
            assert_eq!(
                store.copy_while_open(into.path().join("copy")).unwrap_err(),
                StoreError::NotInMemory {
                    ask: "copy while open"
                }
            );
            continue;
        }
        // An empty folder is taken; one that holds a file is refused.
        let full = into.path().join("full");
        std::fs::create_dir(&full).unwrap();
        std::fs::write(full.join("file"), b"x").unwrap();
        assert!(matches!(
            store.copy_while_open(&full).unwrap_err(),
            StoreError::PlaceMismatch {
                found: Found::NotEmpty,
                ..
            }
        ));
        let copy_place = into.path().join("copy");
        std::fs::create_dir(&copy_place).unwrap();
        assert_eq!(store.copy_while_open(&copy_place).unwrap(), number);
        put(&store, "fixed", b"copy9999", b"after the copy");

        let copy = Store::open(
            &Place::Folder(copy_place),
            &key_spaces(),
            OpenMode::OpenExisting,
        )
        .expect("the copy");
        assert_eq!(copy.last_commit_number(), number);
        let view = copy.view().unwrap();
        assert_eq!(view.count("fixed", b"copy").unwrap(), 300);
        assert_eq!(view.get("fixed", b"copy9999").unwrap(), None);
        drop(view);
        copy.close().unwrap();
        store.close().unwrap();
    }
}

/// Copy while open, of a store opened for reading only, as a hosted program started with `--read-only` holds each
/// design: the commits that are only in the write-ahead log, as a killed program leaves them, are in the copy too,
/// and the number answered is the one the copy holds.
#[cfg(feature = "rocksdb")]
#[test]
fn a_copy_of_a_store_opened_for_reading_only_holds_the_commits_that_are_only_in_its_log() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let place = |name: &str| Place::Folder(folder.path().join(name));
    let writing = Store::open(&place("written"), &key_spaces(), OpenMode::MakeNew).unwrap();
    put(&writing, "whole", b"first", b"1");
    put(&writing, "whole", b"last", b"2");
    let number = writing.last_commit_number();
    // The files as they are while the store is open and nothing was flushed: what a kill leaves.
    let killed = folder.path().join("killed");
    std::fs::create_dir(&killed).unwrap();
    for file in std::fs::read_dir(folder.path().join("written")).unwrap() {
        let file = file.unwrap();
        std::fs::copy(file.path(), killed.join(file.file_name())).unwrap();
    }
    writing.close().unwrap();
    assert!(
        std::fs::read_dir(&killed).unwrap().all(|f| f
            .unwrap()
            .path()
            .extension()
            .is_none_or(|e| e != "sst")),
        "every commit is in the log alone"
    );

    let read_only = Store::open(&place("killed"), &key_spaces(), OpenMode::ReadOnly).unwrap();
    assert_eq!(read_only.last_commit_number(), number);
    let copied = read_only
        .copy_while_open(folder.path().join("copy"))
        .unwrap();
    assert_eq!(copied, number);
    read_only.close().unwrap();
    let copy = Store::open(&place("copy"), &key_spaces(), OpenMode::OpenExisting).unwrap();
    assert_eq!(copy.last_commit_number(), number);
    let view = copy.view().unwrap();
    assert_eq!(
        view.get("whole", b"last").unwrap().as_deref(),
        Some(&b"2"[..])
    );
    drop(view);
    copy.close().unwrap();
}
