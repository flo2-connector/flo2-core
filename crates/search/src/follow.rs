//! Taking lists in (detailed design 5, `follow.rs`): the one worker of the process, catching up before an ask, and
//! confirming to `graph` (choices T3, T4; interface 5, sections 3 and 4).
//!
//! `graph` rings a bell after each commit and starts no thread (choice G6). The bell puts the design on the
//! worker's queue once, however many commits ring it before the worker gets to it, and returns at once. The worker
//! takes in every list of that design that is ready, through the newest view, with one index commit (T3). An ask
//! on a view at commit N whose index is behind N takes the ready lists in itself, on its own thread, under the same
//! lock as the worker, so the two never do it twice (interface 5, rule 5).
//!
//! A writer is opened only while lists are taken in or a rebuild runs, with one indexing thread (T4); with one
//! worker, at most one is open at a time, beside any a caller's catch-up opens.
//!
//! What only reads is apart from what follows the design: [`touched`] reads the lists, [`replace`] reads each
//! record they name through the read asks of `graph` and writes it to an open writer, and [`check`] compares what
//! the index's last commit carried with the design's id and the reader's full-text mark. None names a view or a
//! design, so each is tested against a stand-in reader. [`Follower::take_in`] follows the design: the lists after a
//! commit number are asked of the newest view, and the commit confirmed is told to the design. Both are reached
//! through the traits `graph` states for a follower ([`TellsFollowers`], [`CommitView`]; 2026-12-23), so following, replaying,
//! rebuilding and failing are tested on the stand-in design `graph` ships, with no open design.

use std::collections::HashSet;
use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError, Weak};

use graph::{
    Change, Changes, CommitNumber, CommitView, FollowerId, ListsAfter, Reader, Record, StopSignal,
    TellsFollowers,
};

use crate::index::{FORMAT, Stamp, TextIndex, Writing};
use crate::{Definitions, IndexPlace, Rebuilt, SearchError, Why};

/// The name the index follows behind under; `graph` keeps its confirmations in the design's `meta`.
pub(crate) const NAME: &str = "search";

/// What is guarded by one design's lock: the index and where it stands.
pub(crate) struct State {
    /// The design, until it is let go.
    pub(crate) design: Option<Arc<dyn TellsFollowers>>,
    pub(crate) index: TextIndex,
    /// The commit number the index's last commit carried.
    pub(crate) at: CommitNumber,
    /// What the index's last commit carried when it was opened, checked against the design at the first list
    /// taken in or the first ask (a view cannot be had before the design is sealed).
    pub(crate) kept: Option<Stamp>,
    pub(crate) checked: bool,
    /// Why the index cannot be trusted, when it cannot: the next list taken in, or the next ask, rebuilds.
    pub(crate) untrusted: Option<Why>,
    /// Rebuilds not yet reported beside an answer.
    pub(crate) reports: Vec<Rebuilt>,
}

/// One design's index, following behind.
pub(crate) struct Follower {
    pub(crate) definitions: Definitions,
    /// The derived results: the record counts an empty search compares with the index (choice T7), and a hit's linked
    /// records.
    pub(crate) views: Box<dyn views::Results>,
    id: OnceLock<FollowerId>,
    state: Mutex<State>,
    /// On the worker's queue and not yet taken off it.
    queued: AtomicBool,
    held: AtomicBool,
    /// Closed by a test: every list taken in, and every rebuild, then stops at the gate, its writer open, until the
    /// gate is opened.
    gate_closed: Mutex<bool>,
    gate_moved: Condvar,
    /// How many are stopped at the gate now.
    at_the_gate: AtomicUsize,
    index_commits: AtomicU64,
    rebuilds: AtomicU64,
}

impl fmt::Debug for Follower {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = self.lock();
        f.debug_struct("Follower")
            .field("index", &state.index)
            .field("at", &state.at)
            .field("untrusted", &state.untrusted)
            .finish()
    }
}

impl State {
    /// The design's id, which each document carries and every search requires (settled 2026-12-07).
    pub(crate) fn design_id(&self) -> Result<String, SearchError> {
        self.design
            .as_ref()
            .map(|design| design.design_id())
            .ok_or(SearchError::Closed)
    }
}

impl Follower {
    /// Open the index at `place` and register with `design` (detailed design 5, section 3, "Attaching, once").
    pub(crate) fn attach(
        design: Arc<dyn TellsFollowers>,
        mut definitions: Definitions,
        place: &IndexPlace,
        views: Box<dyn views::Results>,
    ) -> Result<Arc<Follower>, SearchError> {
        definitions.record_types.sort();
        definitions.record_types.dedup();
        let (index, set_aside) = TextIndex::open(place)?;
        let kept = index.stamp();
        let at = CommitNumber::new(kept.as_ref().map_or(0, |s| s.commit));
        let checked = set_aside.is_some();
        let untrusted = set_aside.map(Why::Unreadable);
        let follower = Arc::new(Follower {
            definitions,
            views,
            id: OnceLock::new(),
            state: Mutex::new(State {
                design: Some(Arc::clone(&design)),
                index,
                at,
                kept,
                checked,
                untrusted,
                reports: Vec::new(),
            }),
            queued: AtomicBool::new(false),
            held: AtomicBool::new(false),
            gate_closed: Mutex::new(false),
            gate_moved: Condvar::new(),
            at_the_gate: AtomicUsize::new(0),
            index_commits: AtomicU64::new(0),
            rebuilds: AtomicU64::new(0),
        });
        // The bell holds the follower weakly: the design holds the bell, and the follower holds the design.
        let weak = Arc::downgrade(&follower);
        let id = design.register_follower(NAME, Box::new(move |_| ring(&weak)))?;
        let _ = follower.id.set(id);
        Ok(follower)
    }

    /// Take the lock. Every value it guards is replaced whole or marked untrusted before it can be left half
    /// changed, so a poisoned lock is still sound to use.
    pub(crate) fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The lock, with the index caught up to commit number `to` or later (interface 5, rule 5).
    pub(crate) fn caught_up(
        &self,
        to: CommitNumber,
        stop: Option<&StopSignal>,
    ) -> Result<MutexGuard<'_, State>, SearchError> {
        let mut state = self.lock();
        if !(state.checked && state.untrusted.is_none() && state.at >= to) {
            self.take_in(&mut state, stop)?;
        }
        Ok(state)
    }

    /// Take in every list that is ready, through the newest view, with one index commit; or rebuild, when the index
    /// cannot be trusted or a list it needs was not kept (detailed design 5, section 3, "Taking a list in").
    /// Answers the view the index is now at. The caller holds the lock.
    pub(crate) fn take_in(
        &self,
        state: &mut State,
        stop: Option<&StopSignal>,
    ) -> Result<Arc<dyn CommitView>, SearchError> {
        let design = state.design.clone().ok_or(SearchError::Closed)?;
        let newest = design.newest();
        if !state.checked {
            if let Some(why) = check(state.kept.as_ref(), &design.design_id(), &*newest) {
                state.untrusted = Some(why);
            }
            state.checked = true;
        }
        let last = newest.commit_number();
        if state.untrusted.is_none() && state.at > last {
            state.untrusted = Some(Why::UnknownCommit {
                index: state.at.get(),
                store: last.get(),
            });
        }
        if state.untrusted.is_none() && state.at < last {
            match newest.lists_after(state.at)? {
                ListsAfter::Lists(lists) if lists.iter().all(|l| matches!(l, Changes::List(_))) => {
                    // The index failing to take a list in marks it untrusted, and it is rebuilt here, on whichever
                    // thread found it (detailed design 5, sections 5 and 6). A read of the design that failed or
                    // was stopped left the index as it was, and is passed on unchanged.
                    match self.apply(state, &*newest, &lists) {
                        Ok(()) => {}
                        Err(e @ SearchError::Index(_)) => {
                            state.untrusted = Some(Why::FailedToTakeIn(e.to_string()));
                        }
                        Err(e) => return Err(e),
                    }
                }
                _ => state.untrusted = Some(Why::ListsNotKept),
            }
        }
        if let Some(why) = state.untrusted.clone() {
            self.rebuild(state, &*newest, why, stop)?;
        }
        Ok(newest)
    }

    /// Steps 2 to 4 of taking a list in: each record a list names, of a type with full-text properties, has its
    /// document replaced from the newest view, or removed when that view no longer holds it; link entries are
    /// passed over; one commit; the commit number confirmed to `graph`. The newest view is only read here, so it
    /// is taken as the read asks of `graph`.
    fn apply(
        &self,
        state: &mut State,
        newest: &dyn Reader,
        lists: &[Changes],
    ) -> Result<(), SearchError> {
        let touched = touched(lists);
        let writing = state.index.writer(&state.design_id()?)?;
        self.wait_at_the_gate();
        replace(newest, &touched, &writing)?;
        let stamp = self.stamp(state, newest)?;
        writing.commit(&stamp)?;
        self.committed(state, stamp);
        Ok(())
    }

    /// What the next index commit carries: the newest view's commit number, the design's id, its full-text mark
    /// and the document format (choice T2). The view is only read.
    pub(crate) fn stamp(&self, state: &State, newest: &dyn Reader) -> Result<Stamp, SearchError> {
        let design = state.design.as_ref().ok_or(SearchError::Closed)?;
        Ok(Stamp {
            format: FORMAT,
            design: design.design_id(),
            fulltext_mark: newest.fulltext_mark().to_string(),
            commit: newest.commit_number().get(),
        })
    }

    /// After an index commit: where the index stands, and the commit number confirmed to `graph`, which may then
    /// drop the lists up to it (interface 5, rule 6).
    pub(crate) fn committed(&self, state: &mut State, stamp: Stamp) {
        state.at = CommitNumber::new(stamp.commit);
        state.kept = Some(stamp);
        self.index_commits.fetch_add(1, Ordering::Relaxed);
        if let (Some(design), Some(id)) = (&state.design, self.id.get()) {
            design.confirm(*id, state.at);
        }
    }

    /// Taken in by the worker: whatever is ready. A failure marked the index untrusted when the index failed, and
    /// is the next ask's to rebuild; it fails no writer (interface 15, rule 6). A panic is a failure too.
    fn take_in_ready(&self) {
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            let mut state = self.lock();
            // `held` is read again under the lock: a worker that passed the check before `hold` was set must not
            // take in what was written after it.
            if state.design.is_some() && !self.held.load(Ordering::SeqCst) {
                let _ = self.take_in(&mut state, None);
            }
        }));
        if let Err(payload) = outcome {
            let words = payload
                .downcast_ref::<&str>()
                .map(|s| (*s).to_string())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "a panic with no words".to_string());
            self.lock().untrusted = Some(Why::FailedToTakeIn(format!("it panicked: {words}")));
        }
    }

    /// Take in what is ready, and answer once the commit number confirmed is the store's last.
    pub(crate) fn wait_confirmed(&self) -> Result<CommitNumber, SearchError> {
        let mut state = self.lock();
        loop {
            let design = state.design.clone().ok_or(SearchError::Closed)?;
            let last = design.newest().commit_number();
            if state.checked && state.untrusted.is_none() && state.at == last {
                return Ok(last);
            }
            self.take_in(&mut state, None)?;
        }
    }

    pub(crate) fn let_go(&self) {
        self.lock().design = None;
    }

    pub(crate) fn rebuilt(&self) {
        self.rebuilds.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn rebuilds(&self) -> u64 {
        self.rebuilds.load(Ordering::Relaxed)
    }

    pub(crate) fn index_commits(&self) -> u64 {
        self.index_commits.load(Ordering::Relaxed)
    }

    pub(crate) fn at(&self) -> Option<CommitNumber> {
        let state = self.lock();
        (state.checked && state.untrusted.is_none()).then_some(state.at)
    }

    /// Set under the lock, so that once it returns no take-in by the worker is under way or can start while held.
    pub(crate) fn hold(&self, held: bool) {
        let _state = self.lock();
        self.held.store(held, Ordering::SeqCst);
    }

    pub(crate) fn gate(&self, closed: bool) {
        *self.gate_closed() = closed;
        self.gate_moved.notify_all();
    }

    pub(crate) fn at_the_gate(&self) -> usize {
        self.at_the_gate.load(Ordering::SeqCst)
    }

    /// Stop here while the gate is closed. It is open unless a test closed it. The gate has a lock of its own, so
    /// opening it never waits for whoever is stopped at it under the follower's lock.
    pub(crate) fn wait_at_the_gate(&self) {
        let mut closed = self.gate_closed();
        if !*closed {
            return;
        }
        self.at_the_gate.fetch_add(1, Ordering::SeqCst);
        while *closed {
            closed = self
                .gate_moved
                .wait(closed)
                .unwrap_or_else(PoisonError::into_inner);
        }
        self.at_the_gate.fetch_sub(1, Ordering::SeqCst);
    }

    /// The gate's lock. It guards one flag, so a poisoned lock is still sound to use.
    fn gate_closed(&self) -> MutexGuard<'_, bool> {
        self.gate_closed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

/// The records `lists` name, each once, in the order first named: a record created, changed or deleted. Link
/// entries, and "everything may have changed", name none.
fn touched(lists: &[Changes]) -> Vec<(&str, &str)> {
    let mut seen = HashSet::new();
    let mut touched = Vec::new();
    for changes in lists {
        let Changes::List(list) = changes else {
            continue;
        };
        for entry in &list.entries {
            let (Change::RecordCreated { record_type, id }
            | Change::RecordChanged {
                record_type, id, ..
            }
            | Change::RecordDeleted { record_type, id }) = entry
            else {
                continue;
            };
            if seen.insert((record_type.as_str(), id.as_str())) {
                touched.push((record_type.as_str(), id.as_str()));
            }
        }
    }
    touched
}

/// The reading of a list taken in: each of the `touched` records, of a type with full-text properties, has its
/// document replaced from `reading`, or removed when `reading` no longer holds the record. It commits nothing: a
/// read that fails or is stopped part-way fails it with that failure, unchanged, and the caller then lets the
/// writer go, so the index keeps what its last commit held.
fn replace(
    reading: &dyn Reader,
    touched: &[(&str, &str)],
    writing: &Writing<'_>,
) -> Result<(), SearchError> {
    for &(record_type, id) in touched {
        let names = reading.fulltext_properties(record_type)?;
        if names.is_empty() {
            continue;
        }
        match reading.record(record_type, id)? {
            Some(record) => writing.put(record_type, id, &values(names, &record))?,
            None => writing.remove(record_type, id),
        }
    }
    Ok(())
}

/// Whether the index's last commit was made for the design whose id is `design`, in this document format, over
/// `newest`'s full-text mark (choice T2); why not, when it was not.
fn check(kept: Option<&Stamp>, design: &str, newest: &dyn Reader) -> Option<Why> {
    let Some(kept) = kept else {
        return Some(Why::New);
    };
    if kept.format != FORMAT {
        return Some(Why::OtherFormat(kept.format));
    }
    if kept.design != design {
        return Some(Why::OtherDesign(kept.design.clone()));
    }
    if kept.fulltext_mark != newest.fulltext_mark() {
        return Some(Why::MarkChanged);
    }
    None
}

/// A record's full-text values, in the order of `names`: text values only, as reflow2 takes them
/// (`engine/mod.rs`, `fulltext_fields`).
pub(crate) fn values<'a>(names: &[String], record: &'a Record) -> Vec<&'a str> {
    names
        .iter()
        .filter_map(|name| record.properties.get(name).and_then(|v| v.as_str()))
        .collect()
}

/// The bell: put the design on the worker's queue, unless it is on it already.
fn ring(weak: &Weak<Follower>) {
    let Some(follower) = weak.upgrade() else {
        return;
    };
    if !follower.queued.swap(true, Ordering::SeqCst) {
        let _ = worker().send(weak.clone());
    }
}

/// The one worker of the process (choice T3), started with the first design attached. Should it fail to start,
/// nothing is lost: each ask catches up on its own thread.
fn worker() -> &'static Sender<Weak<Follower>> {
    static WORKER: OnceLock<Sender<Weak<Follower>>> = OnceLock::new();
    WORKER.get_or_init(|| {
        let (send, receive) = channel::<Weak<Follower>>();
        let _ = std::thread::Builder::new()
            .name("search-worker".into())
            .spawn(move || {
                for weak in receive {
                    let Some(follower) = weak.upgrade() else {
                        continue;
                    };
                    follower.queued.store(false, Ordering::SeqCst);
                    if !follower.held.load(Ordering::SeqCst) {
                        follower.take_in_ready();
                    }
                }
            });
        send
    })
}

#[cfg(test)]
mod tests {
    use graph::stand_in::StandInReader;
    use graph::{ChangeList, GraphError, ReadKind, props};

    use crate::index::tests::{TEST_DESIGN, stamp};
    use crate::rebuild::tests::{filled, found};

    use super::*;

    fn record(make: fn(String, String) -> Change, record_type: &str, id: &str) -> Change {
        make(record_type.to_string(), id.to_string())
    }

    fn created(record_type: String, id: String) -> Change {
        Change::RecordCreated { record_type, id }
    }

    fn changed(record_type: String, id: String) -> Change {
        Change::RecordChanged {
            record_type,
            id,
            properties: vec!["statement".into()],
        }
    }

    fn deleted(record_type: String, id: String) -> Change {
        Change::RecordDeleted { record_type, id }
    }

    /// Two commits' lists over the made-up design of `rebuild`'s tests: the first changes `req:one`, deletes
    /// `req:two` and makes `req:brief`; the second makes `req:new` and a snapshot, changes `req:one` again and
    /// deletes `req:brief`. A link entry stands among them.
    fn lists() -> Vec<Changes> {
        let list = |before: u64, entries: Vec<Change>| {
            Changes::List(ChangeList {
                before: CommitNumber::new(before),
                after: CommitNumber::new(before + 1),
                entries,
            })
        };
        vec![
            list(
                1,
                vec![
                    record(changed, "Requirement", "req:one"),
                    Change::LinkCreated {
                        link_type: "DECOMPOSES".into(),
                        from: "req:one".into(),
                        to: "req:brief".into(),
                    },
                    record(deleted, "Requirement", "req:two"),
                    record(created, "Requirement", "req:brief"),
                ],
            ),
            list(
                2,
                vec![
                    record(created, "Requirement", "req:new"),
                    record(created, "Snapshot", "snap:two"),
                    record(changed, "Requirement", "req:one"),
                    record(deleted, "Requirement", "req:brief"),
                ],
            ),
        ]
    }

    /// The made-up design as it stands after both commits.
    fn newest() -> StandInReader {
        StandInReader::new()
            .with_fulltext("Requirement", &["name", "statement"])
            .with_fulltext("Decision", &["name", "rationale"])
            .with_record(
                "Requirement",
                "req:one",
                props! {"name" => "Start", "statement" => "The motor starts within two seconds."},
            )
            .with_record(
                "Requirement",
                "req:new",
                props! {"name" => "Sound", "statement" => "The alarm sounds on a fault."},
            )
            .with_record(
                "Decision",
                "dec:one",
                props! {"name" => "One pump", "rationale" => "A pump is cheaper than a tank."},
            )
            .with_record(
                "Snapshot",
                "snap:two",
                props! {"name" => "Frozen", "statement" => "The motor as it stood."},
            )
    }

    #[test]
    fn the_records_the_lists_name_are_each_named_once_in_the_order_first_named() {
        let lists = lists();
        assert_eq!(
            touched(&lists),
            [
                ("Requirement", "req:one"),
                ("Requirement", "req:two"),
                ("Requirement", "req:brief"),
                ("Requirement", "req:new"),
                ("Snapshot", "snap:two"),
            ]
        );
        let everything = [Changes::EverythingMayHaveChanged {
            before: CommitNumber::new(1),
            after: CommitNumber::new(2),
        }];
        assert!(touched(&everything).is_empty());
    }

    #[test]
    fn each_record_the_lists_name_is_replaced_from_a_stand_in_reader_or_removed_when_it_is_gone() {
        let (dir, index) = filled("take-in-stand-in");
        assert_eq!(found(&index, "pump"), ["dec:one", "req:one"]);
        let (reader, lists) = (newest(), lists());
        let writing = index.writer(TEST_DESIGN).unwrap();
        replace(&reader, &touched(&lists), &writing).unwrap();
        writing.commit(&stamp(3)).unwrap();

        // The record changed holds its new words and not its old ones; the record deleted, and the one made and
        // deleted between the two lists, have no document; the record made has one; the decision is as it was.
        assert_eq!(index.reading(TEST_DESIGN).documents(), 3);
        assert_eq!(found(&index, "motor"), ["req:one"]);
        assert_eq!(found(&index, "pump"), ["dec:one"]);
        assert_eq!(found(&index, "valve"), Vec::<String>::new());
        assert_eq!(found(&index, "alarm"), ["req:new"]);
        // Each record named is read once, by its type and id, through the reader. A record whose type has no
        // full-text property is not read, and no type is read through.
        let counter = reader.counter();
        assert_eq!(counter.get(ReadKind::Record), 4);
        assert_eq!(counter.get(ReadKind::FulltextProperties), 5);
        assert_eq!(counter.total(), 9);
        drop(index);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_read_that_fails_while_lists_are_taken_in_fails_it_with_the_stores_words_and_nothing_is_committed()
     {
        let (dir, index) = filled("take-in-fails");
        let words = "the disk failed under a record";
        // The decision, named first and changed, is read and written; the requirements cannot be read.
        let mut lists = lists();
        lists.insert(
            0,
            Changes::List(ChangeList {
                before: CommitNumber::new(0),
                after: CommitNumber::new(1),
                entries: vec![record(changed, "Decision", "dec:one")],
            }),
        );
        let failing = newest()
            .with_record(
                "Decision",
                "dec:one",
                props! {"name" => "One pump", "rationale" => "A reservoir costs more."},
            )
            .failing(ReadKind::Record, Some("Requirement"), words);
        let writing = index.writer(TEST_DESIGN).unwrap();
        let failed = replace(&failing, &touched(&lists), &writing);
        assert_eq!(
            failed,
            Err(SearchError::Read(GraphError::Storage(words.to_string())))
        );
        assert_eq!(failed.unwrap_err().to_string(), words);
        assert_eq!(failing.counter().get(ReadKind::Record), 2);
        // Taking the lists in returns here, before its commit, and its writer is let go.
        drop(writing);
        assert_eq!(index.reading(TEST_DESIGN).documents(), 3);
        assert_eq!(found(&index, "pump"), ["dec:one", "req:one"]);
        assert_eq!(found(&index, "reservoir"), Vec::<String>::new());
        assert_eq!(found(&index, "valve"), ["req:two"]);
        assert_eq!(index.stamp(), Some(stamp(1)));

        // A stop signal ends a stream, and no stream is read here: a stopped reader still answers each record.
        let stopped = newest();
        stopped.stop();
        let writing = index.writer(TEST_DESIGN).unwrap();
        assert_eq!(replace(&stopped, &touched(&lists), &writing), Ok(()));
        drop(writing);
        drop(index);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_index_is_checked_against_the_designs_id_the_format_and_the_readers_full_text_mark() {
        // The stand-in reader's full-text mark is empty.
        let reader = StandInReader::new();
        let kept = Stamp {
            fulltext_mark: String::new(),
            ..stamp(4)
        };
        assert_eq!(check(None, TEST_DESIGN, &reader), Some(Why::New));
        assert_eq!(check(Some(&kept), TEST_DESIGN, &reader), None);
        assert_eq!(
            check(Some(&stamp(4)), TEST_DESIGN, &reader),
            Some(Why::MarkChanged)
        );
        assert_eq!(
            check(Some(&kept), "fedcba9876543210", &reader),
            Some(Why::OtherDesign(TEST_DESIGN.to_string()))
        );
        // Another format is said first, whatever else differs.
        let other = Stamp {
            format: FORMAT + 1,
            ..stamp(4)
        };
        assert_eq!(
            check(Some(&other), "fedcba9876543210", &reader),
            Some(Why::OtherFormat(FORMAT + 1))
        );
        assert_eq!(reader.counter().total(), 0, "the mark is no counted read");
    }
}
