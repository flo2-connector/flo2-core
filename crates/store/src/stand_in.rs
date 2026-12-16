//! A stand-in for an open store, for tests: the in-memory store with failures put in. The module above reaches a
//! store through [`OpenStore`] and a view of it through [`StoreView`], so a test hands it this in the real store's
//! place and sees what it does when storage fails. It is built only with the `stand-in` feature, which a module
//! turns on for its tests.
//!
//! What it does as a [`Store`] does, because inside it is one, made in memory:
//!
//! - every ask of [`OpenStore`] and of [`StoreView`], with the in-memory store's own answers: a view never changes,
//!   a commit is whole or not at all, the commit number goes up by one, a key space it was not made with is
//!   refused, and what the store reports of itself is counted as the store counts it;
//! - a failure it was told to make is the failure a real disk gives, [`StoreError::Storage`], carrying the words
//!   the test chose, unchanged.
//!
//! What a test tells it, at any time, also after the module above holds it (cloned, it is the same store):
//!
//! - **a kind of read fails** ([`StandInStore::fail`]): every get, get many, scan, scan of keys or count, in one
//!   key space or in all of them;
//! - **every read fails from the n-th on** ([`StandInStore::fail_from_read`]): the store answers for a while and
//!   then goes bad, and stays bad;
//! - **a scan fails part-way** ([`StandInStore::fail_scans_after`]): it hands out so many entries, then the
//!   failure, then it ends;
//! - **the n-th commit fails** ([`StandInStore::fail_commit`]): nothing of its batch is written and the commit
//!   number does not move; the commits before and after it go through;
//! - **no failure any more** ([`StandInStore::mend`]).
//!
//! What it does not do:
//!
//! - **It keeps nothing on disk.** It is the in-memory store: its commit number starts at zero, it refuses "copy
//!   while open", closing it writes nothing, and nothing is there to open again. What only RocksDB shows (a commit
//!   cut off by a kill, a second process, the memory limit, a folder held by a view) it cannot show.
//! - **It does not fail of itself.** Every failure is one a test asked for, with the test's own words. It does not
//!   say which failures a real disk gives, how often, or with what message.
//! - **It fails a whole ask, or a scan after so many entries.** It does not hand out a damaged value, a short
//!   answer to "get many", or a key out of order: a stored value that does not read is the module above's own
//!   failure, and is tested there with a real store.
//! - **A failed commit writes nothing.** It does not stand for a commit the disk took and then reported as failed.
//! - **It does not fail taking a view, closing, or the asks about the store itself** (its key spaces, whether it is
//!   read-only, its last commit number, what it reports of itself).
//! - **It counts an ask, not a pull.** "From the n-th read on" counts each get, get many, scan, scan of keys and
//!   count once, when it is asked; an entry pulled from a scan is not a read of its own. A scan asked for before
//!   the store went bad reads on to its end.
//! - **It is as slow as the in-memory store**, whose commit copies each key space it changes: it says nothing about
//!   time.

use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::{
    Batch, CommitNumber, Direction, KeyRange, KeyScan, KeySpace, OpenMode, OpenStore, Place, Scan,
    Store, StoreError, StoreStats, StoreView, View, lock,
};

/// A kind of read asked of a view: what [`StandInStore::fail`] is told to fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StoreRead {
    /// One value by its key.
    Get,
    /// Several values by their keys.
    GetMany,
    /// A scan of key and value pairs.
    Scan,
    /// A scan of keys alone.
    ScanKeys,
    /// A count of the keys under a prefix.
    Count,
}

/// A kind of read made to fail: in one key space, or in all when none was named.
#[derive(Debug)]
struct FailingRead {
    read: StoreRead,
    key_space: Option<String>,
    message: String,
}

/// Scans made to fail part-way: in one key space, or in all when none was named.
#[derive(Debug)]
struct FailingScan {
    key_space: Option<String>,
    entries: u64,
    message: String,
}

/// The failures a test asked for.
#[derive(Debug, Default)]
struct Failures {
    reads: Vec<FailingRead>,
    /// The reads still answered before every read fails, and the failure's words.
    from_read: Option<(u64, String)>,
    scans: Vec<FailingScan>,
    /// The commits still taken before the one that fails, and the failure's words.
    commit: Option<(u64, String)>,
}

fn named(key_space: &Option<String>, asked: &str) -> bool {
    key_space.as_deref().is_none_or(|name| name == asked)
}

fn storage(message: &str) -> StoreError {
    StoreError::Storage {
        message: message.to_string(),
    }
}

/// What every handle on one stand-in store, and every view of it, shares.
#[derive(Debug)]
struct Shared {
    store: Store,
    failures: Mutex<Failures>,
}

impl Shared {
    /// One read is asked: refused for a key space the store was not made with, as the store refuses it; then
    /// failed when the store has gone bad, or when this kind of read was made to fail.
    fn read(&self, read: StoreRead, key_space: &str) -> Result<(), StoreError> {
        self.store.spaces.index(key_space)?;
        let mut failures = lock(&self.failures);
        if let Some((answered, message)) = &mut failures.from_read {
            if *answered == 0 {
                return Err(storage(message));
            }
            *answered -= 1;
        }
        match failures
            .reads
            .iter()
            .find(|failing| failing.read == read && named(&failing.key_space, key_space))
        {
            Some(failing) => Err(storage(&failing.message)),
            None => Ok(()),
        }
    }

    /// How many entries a scan asked for now hands out before it fails, and the failure's words; `None` when it
    /// reads to its end.
    fn scan_fails_after(&self, key_space: &str) -> Option<(u64, String)> {
        lock(&self.failures)
            .scans
            .iter()
            .find(|failing| named(&failing.key_space, key_space))
            .map(|failing| (failing.entries, failing.message.clone()))
    }
}

/// The in-memory store with failures put in: it answers [`OpenStore`], and its views answer [`StoreView`]. Cloned,
/// it is the same store, so a test keeps one handle to say what fails and gives the other to the module above. The
/// module's own documentation says what it does as a store does and what it does not do.
#[derive(Debug, Clone)]
pub struct StandInStore {
    shared: Arc<Shared>,
}

impl StandInStore {
    /// A new store in memory with these key spaces, holding nothing, at commit number zero, with no failure asked
    /// for.
    pub fn new(key_spaces: &[KeySpace]) -> Result<StandInStore, StoreError> {
        let store = Store::open(&Place::Memory, key_spaces, OpenMode::MakeNew)?;
        Ok(StandInStore {
            shared: Arc::new(Shared {
                store,
                failures: Mutex::new(Failures::default()),
            }),
        })
    }

    /// From now on every ask of the kind `read` fails with [`StoreError::Storage`] carrying `message`. With a
    /// `key_space`, only the asks in that key space fail. The ask itself fails: a scan made to fail hands out no
    /// stream.
    pub fn fail(&self, read: StoreRead, key_space: Option<&str>, message: &str) {
        lock(&self.shared.failures).reads.push(FailingRead {
            read,
            key_space: key_space.map(str::to_string),
            message: message.to_string(),
        });
    }

    /// The `n`-th read asked from now, counted from 1, and every read after it fail with [`StoreError::Storage`]
    /// carrying `message`; the reads before it are answered. A read is one get, get many, scan, scan of keys or
    /// count, in any key space, counted when it is asked. Asked again, the count starts again.
    pub fn fail_from_read(&self, n: u64, message: &str) {
        lock(&self.shared.failures).from_read = Some((n.saturating_sub(1), message.to_string()));
    }

    /// From now on a scan, of pairs or of keys alone, hands out `entries` entries and then fails with
    /// [`StoreError::Storage`] carrying `message`, and ends; a scan that holds no more than `entries` entries reads
    /// to its end with no failure. With a `key_space`, only the scans in that key space fail. A scan asked for
    /// before this is not changed.
    pub fn fail_scans_after(&self, entries: u64, key_space: Option<&str>, message: &str) {
        lock(&self.shared.failures).scans.push(FailingScan {
            key_space: key_space.map(str::to_string),
            entries,
            message: message.to_string(),
        });
    }

    /// The `n`-th commit asked from now, counted from 1, fails with [`StoreError::Storage`] carrying `message`:
    /// nothing of its batch is written and the commit number does not move. The commits before it and after it go
    /// through. A batch with no step commits nothing and is not counted, and neither is a commit the store refuses
    /// for a key space it was not made with. Asked again, the count starts again.
    pub fn fail_commit(&self, n: u64, message: &str) {
        lock(&self.shared.failures).commit = Some((n.saturating_sub(1), message.to_string()));
    }

    /// No failure any more: every read and every commit is answered as the in-memory store answers it.
    pub fn mend(&self) {
        *lock(&self.shared.failures) = Failures::default();
    }
}

impl OpenStore for StandInStore {
    fn key_spaces(&self) -> &[KeySpace] {
        self.shared.store.key_spaces()
    }

    fn is_read_only(&self) -> bool {
        self.shared.store.is_read_only()
    }

    fn view(&self) -> Result<Arc<dyn StoreView>, StoreError> {
        Ok(Arc::new(StandInView {
            view: self.shared.store.view()?,
            shared: Arc::clone(&self.shared),
        }))
    }

    fn commit(&self, batch: Batch) -> Result<CommitNumber, StoreError> {
        // What the store refuses or answers before it writes comes first, as it does in the store.
        self.shared.store.spaces.resolve(&batch)?;
        if !batch.is_empty() {
            let mut failures = lock(&self.shared.failures);
            if let Some((taken, message)) = &mut failures.commit {
                if *taken == 0 {
                    let failed = storage(message);
                    failures.commit = None;
                    return Err(failed);
                }
                *taken -= 1;
            }
        }
        self.shared.store.commit(batch)
    }

    fn last_commit_number(&self) -> CommitNumber {
        self.shared.store.last_commit_number()
    }

    /// Nothing is on disk to finish writing. The store is let go with its last handle and its last view.
    fn close(self: Box<Self>) -> Result<(), StoreError> {
        Ok(())
    }

    fn copy_while_open(&self, into: &Path) -> Result<CommitNumber, StoreError> {
        self.shared.store.copy_while_open(into)
    }

    fn stats(&self) -> StoreStats {
        self.shared.store.stats()
    }
}

/// A view of the stand-in store: the in-memory store's view, asked whether a read fails before each read.
#[derive(Debug)]
struct StandInView {
    view: View,
    shared: Arc<Shared>,
}

/// What a scan made to fail part-way hands out: `entries` of the scan's own, then the failure. The scan it wraps
/// ends it after that.
fn failing_after<T>(
    scan: impl Iterator<Item = Result<T, StoreError>>,
    entries: u64,
    message: String,
) -> impl Iterator<Item = Result<T, StoreError>> {
    let mut handed = 0;
    scan.map(move |entry| {
        if handed == entries {
            return Err(storage(&message));
        }
        handed += 1;
        entry
    })
}

impl StoreView for StandInView {
    fn commit_number(&self) -> CommitNumber {
        self.view.commit_number()
    }

    fn get(&self, key_space: &str, key: &[u8]) -> Result<Option<Vec<u8>>, StoreError> {
        self.shared.read(StoreRead::Get, key_space)?;
        self.view.get(key_space, key)
    }

    fn get_many(
        &self,
        key_space: &str,
        keys: &[Vec<u8>],
    ) -> Result<Vec<Option<Vec<u8>>>, StoreError> {
        self.shared.read(StoreRead::GetMany, key_space)?;
        self.view.get_many(key_space, keys)
    }

    fn scan(
        &self,
        key_space: &str,
        range: KeyRange,
        direction: Direction,
    ) -> Result<Scan, StoreError> {
        self.shared.read(StoreRead::Scan, key_space)?;
        let scan = self.view.scan(key_space, range, direction)?;
        Ok(match self.shared.scan_fails_after(key_space) {
            Some((entries, message)) => Scan::over(failing_after(scan, entries, message)),
            None => scan,
        })
    }

    fn scan_keys(
        &self,
        key_space: &str,
        range: KeyRange,
        direction: Direction,
    ) -> Result<KeyScan, StoreError> {
        self.shared.read(StoreRead::ScanKeys, key_space)?;
        let scan = self.view.scan_keys(key_space, range, direction)?;
        Ok(match self.shared.scan_fails_after(key_space) {
            Some((entries, message)) => KeyScan::over(failing_after(scan, entries, message)),
            None => scan,
        })
    }

    fn count(&self, key_space: &str, prefix: &[u8]) -> Result<u64, StoreError> {
        self.shared.read(StoreRead::Count, key_space)?;
        self.view.count(key_space, prefix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ReadBy;

    const WORDS: &str = "the disk gave out (made up for a test)";

    /// A stand-in store with two key spaces, and five keys `k0`..`k4` in `first` put by one commit.
    fn filled() -> StandInStore {
        let store = StandInStore::new(&[
            KeySpace::new("first", ReadBy::KeyOrder),
            KeySpace::new("second", ReadBy::WholeKey),
        ])
        .unwrap();
        let mut batch = Batch::new();
        for n in 0..5 {
            batch.put("first", format!("k{n}"), format!("value {n}"));
        }
        batch.put("second", "only", "one");
        assert_eq!(store.commit(batch).unwrap().get(), 1);
        store
    }

    fn failed<T: std::fmt::Debug>(answer: Result<T, StoreError>) -> String {
        match answer {
            Err(StoreError::Storage { message }) => message,
            other => panic!("a storage failure was expected, and this came: {other:?}"),
        }
    }

    #[test]
    fn with_no_failure_asked_for_it_answers_as_the_in_memory_store_does() {
        let store = filled();
        assert_eq!(store.key_spaces().len(), 2);
        assert!(!store.is_read_only());
        assert_eq!(store.last_commit_number().get(), 1);
        let view = store.view().unwrap();
        assert_eq!(view.commit_number().get(), 1);
        assert_eq!(view.get("first", b"k3").unwrap(), Some(b"value 3".to_vec()));
        assert_eq!(
            view.get_many("first", &[b"k1".to_vec(), b"absent".to_vec()])
                .unwrap(),
            [Some(b"value 1".to_vec()), None]
        );
        let pairs: Vec<_> = view
            .scan("first", KeyRange::all(), Direction::Backwards)
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(pairs.len(), 5);
        assert_eq!(pairs[0], (b"k4".to_vec(), b"value 4".to_vec()));
        let keys: Vec<_> = view
            .scan_keys("first", KeyRange::prefix("k"), Direction::Forwards)
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(keys.len(), 5);
        assert_eq!(view.count("first", b"k").unwrap(), 5);
        // A view never changes, and the store's own figures are the in-memory store's.
        let mut more = Batch::new();
        more.delete_prefix("first", "k");
        assert_eq!(store.commit(more).unwrap().get(), 2);
        assert_eq!(view.count("first", b"k").unwrap(), 5);
        assert_eq!(store.view().unwrap().count("first", b"k").unwrap(), 0);
        assert!(store.stats().values_copied_out >= 7);
        // What the in-memory store refuses, it refuses in the same words.
        assert!(matches!(
            view.get("no such space", b"k"),
            Err(StoreError::UnknownKeySpace { .. })
        ));
        assert!(matches!(
            store.copy_while_open(Path::new("anywhere")),
            Err(StoreError::NotInMemory { .. })
        ));
        assert!(Box::new(store).close().is_ok());
    }

    #[test]
    fn a_chosen_kind_of_read_fails_in_the_tests_words_and_the_others_answer() {
        let store = filled();
        let view = store.view().unwrap();
        store.fail(StoreRead::Get, Some("first"), WORDS);
        assert_eq!(failed(view.get("first", b"k1")), WORDS);
        // Another key space, and another kind of read in the same one, still answer.
        assert_eq!(view.get("second", b"only").unwrap(), Some(b"one".to_vec()));
        assert_eq!(view.count("first", b"k").unwrap(), 5);
        assert_eq!(
            view.get_many("first", &[b"k1".to_vec()]).unwrap(),
            [Some(b"value 1".to_vec())]
        );
        // A view taken after the failure was asked for fails alike: the failure is the store's.
        assert_eq!(failed(store.view().unwrap().get("first", b"k1")), WORDS);

        // With no key space named, the kind fails in every key space; each kind can be chosen.
        store.fail(StoreRead::GetMany, None, "many");
        store.fail(StoreRead::Scan, None, "scan");
        store.fail(StoreRead::ScanKeys, None, "keys");
        store.fail(StoreRead::Count, None, "count");
        assert_eq!(failed(view.get_many("second", &[b"only".to_vec()])), "many");
        assert_eq!(
            failed(view.scan("first", KeyRange::all(), Direction::Forwards)),
            "scan"
        );
        assert_eq!(
            failed(view.scan_keys("second", KeyRange::all(), Direction::Forwards)),
            "keys"
        );
        assert_eq!(failed(view.count("second", b"")), "count");
        // A key space the store was not made with is refused as the store refuses it, failure or no failure.
        assert!(matches!(
            view.count("no such space", b""),
            Err(StoreError::UnknownKeySpace { .. })
        ));

        store.mend();
        assert_eq!(view.get("first", b"k1").unwrap(), Some(b"value 1".to_vec()));
        assert_eq!(view.count("second", b"").unwrap(), 1);
    }

    #[test]
    fn from_the_third_read_on_every_read_fails_and_a_scan_asked_before_reads_on() {
        let store = filled();
        let view = store.view().unwrap();
        // Reads asked before the count starts are not counted.
        assert_eq!(view.count("first", b"").unwrap(), 5);
        store.fail_from_read(3, WORDS);
        let mut open = view
            .scan_keys("first", KeyRange::all(), Direction::Forwards)
            .unwrap();
        assert_eq!(open.next().unwrap().unwrap(), b"k0");
        assert!(view.get("second", b"only").unwrap().is_some());
        // The third read, of any kind in any key space, and every one after it.
        assert_eq!(failed(view.count("first", b"")), WORDS);
        assert_eq!(failed(view.get("second", b"only")), WORDS);
        assert_eq!(
            failed(view.scan("first", KeyRange::all(), Direction::Forwards)),
            WORDS
        );
        // A pull is not a read: the scan asked for before the store went bad reads to its end.
        assert_eq!(open.count(), 4);
        // Taking a view and the asks about the store itself do not fail.
        assert_eq!(store.view().unwrap().commit_number().get(), 1);
        assert_eq!(store.last_commit_number().get(), 1);
    }

    #[test]
    fn a_scan_made_to_fail_part_way_hands_out_its_entries_then_the_failure_then_ends() {
        let store = filled();
        let view = store.view().unwrap();
        let before = view
            .scan("first", KeyRange::all(), Direction::Forwards)
            .unwrap();
        store.fail_scans_after(2, Some("first"), WORDS);

        let mut pairs = view
            .scan("first", KeyRange::all(), Direction::Forwards)
            .unwrap();
        assert_eq!(pairs.next().unwrap().unwrap().0, b"k0");
        assert_eq!(pairs.next().unwrap().unwrap().0, b"k1");
        assert_eq!(failed(pairs.next().unwrap()), WORDS);
        assert!(pairs.next().is_none(), "after a failure a scan ends");
        assert!(pairs.next().is_none());

        let mut keys = view
            .scan_keys("first", KeyRange::all(), Direction::Backwards)
            .unwrap();
        assert_eq!(keys.next().unwrap().unwrap(), b"k4");
        assert_eq!(keys.next().unwrap().unwrap(), b"k3");
        assert_eq!(failed(keys.next().unwrap()), WORDS);
        assert!(keys.next().is_none());

        // A scan that holds no more entries than that reads to its end; so does one in another key space, and one
        // asked for before.
        let two = view
            .scan_keys("first", KeyRange::between("k0", "k1"), Direction::Forwards)
            .unwrap();
        assert_eq!(two.map(Result::unwrap).count(), 2);
        let other = view
            .scan("second", KeyRange::all(), Direction::Forwards)
            .unwrap();
        assert_eq!(other.map(Result::unwrap).count(), 1);
        assert_eq!(before.map(Result::unwrap).count(), 5);
    }

    #[test]
    fn the_second_commit_fails_and_writes_nothing_and_the_ones_around_it_go_through() {
        let store = filled();
        store.fail_commit(2, WORDS);
        let put = |key: &str| {
            let mut batch = Batch::new();
            batch.put("second", key, "v").delete("first", "k0");
            batch
        };
        // A batch with no step commits nothing and is not counted; nor is one the store refuses.
        assert_eq!(store.commit(Batch::new()).unwrap().get(), 1);
        let mut wrong = Batch::new();
        wrong.put("no such space", "k", "v");
        assert!(matches!(
            store.commit(wrong),
            Err(StoreError::UnknownKeySpace { .. })
        ));

        assert_eq!(store.commit(put("a")).unwrap().get(), 2);
        assert_eq!(failed(store.commit(put("b"))), WORDS);
        assert_eq!(
            store.last_commit_number().get(),
            2,
            "the number has not moved"
        );
        let view = store.view().unwrap();
        assert_eq!(view.commit_number().get(), 2);
        assert_eq!(
            view.get("second", b"b").unwrap(),
            None,
            "nothing of the batch"
        );
        assert!(view.get("second", b"a").unwrap().is_some());
        // The same batch asked again goes through, and takes the next number.
        assert_eq!(store.commit(put("b")).unwrap().get(), 3);
        assert_eq!(store.commit(put("c")).unwrap().get(), 4);
        assert!(store.view().unwrap().get("second", b"b").unwrap().is_some());
    }

    #[test]
    fn cloned_it_is_the_same_store_and_goes_to_any_thread_behind_the_traits() {
        fn shared<T: Send + Sync>() {}
        shared::<StandInStore>();
        shared::<Arc<dyn OpenStore>>();
        shared::<Arc<dyn StoreView>>();

        let kept = filled();
        let given: Arc<dyn OpenStore> = Arc::new(kept.clone());
        let view = given.view().unwrap();
        kept.fail(StoreRead::Count, None, WORDS);
        assert_eq!(failed(view.count("first", b"")), WORDS);
        kept.fail_commit(1, WORDS);
        let mut batch = Batch::new();
        batch.put("second", "x", "y");
        assert_eq!(failed(given.commit(batch)), WORDS);
        assert_eq!(kept.last_commit_number().get(), 1);
        // The real store answers the same two traits, and is known for what it is behind them.
        let real: Arc<dyn OpenStore> = Arc::new(
            Store::open(
                &Place::Memory,
                &[KeySpace::new("first", ReadBy::KeyOrder)],
                OpenMode::MakeNew,
            )
            .unwrap(),
        );
        let any: Arc<dyn std::any::Any + Send + Sync> = real;
        assert!(any.downcast::<Store>().is_ok());
        let any: Arc<dyn std::any::Any + Send + Sync> = given;
        assert!(any.downcast::<Store>().is_err());
    }
}
