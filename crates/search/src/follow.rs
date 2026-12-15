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

use std::collections::HashSet;
use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError, Weak};

use graph::{
    Change, Changes, CommitNumber, Design, FollowerId, ListsAfter, Reader, Record, StopSignal, View,
};

use crate::index::{FORMAT, Stamp, TextIndex};
use crate::{Definitions, IndexPlace, Rebuilt, SearchError, Why};

/// The name the index follows behind under; `graph` keeps its confirmations in the design's `meta`.
pub(crate) const NAME: &str = "search";

/// What is guarded by one design's lock: the index and where it stands.
pub(crate) struct State {
    /// The design, until it is let go.
    pub(crate) design: Option<Design>,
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
    /// The derived results, for the record counts an empty search compares with the index (choice T7).
    pub(crate) views: views::Views,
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
            .map(|design| design.identity().id)
            .ok_or(SearchError::Closed)
    }
}

impl Follower {
    /// Open the index at `place` and register with `design` (detailed design 5, section 3, "Attaching, once").
    pub(crate) fn attach(
        design: &Design,
        mut definitions: Definitions,
        place: &IndexPlace,
        views: views::Views,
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
                design: Some(design.clone()),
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
    ) -> Result<View, SearchError> {
        let design = state.design.clone().ok_or(SearchError::Closed)?;
        let newest = design.view();
        if !state.checked {
            if let Some(why) = check(state.kept.as_ref(), &design, &newest) {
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
                    match self.apply(state, &newest, &lists) {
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
            self.rebuild(state, &newest, why, stop)?;
        }
        Ok(newest)
    }

    /// Steps 2 to 4 of taking a list in: each record a list names, of a type with full-text properties, has its
    /// document replaced from the newest view, or removed when that view no longer holds it; link entries are
    /// passed over; one commit; the commit number confirmed to `graph`.
    fn apply(
        &self,
        state: &mut State,
        newest: &View,
        lists: &[Changes],
    ) -> Result<(), SearchError> {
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
        let writing = state.index.writer(&state.design_id()?)?;
        self.wait_at_the_gate();
        for (record_type, id) in touched {
            let names = newest.fulltext_properties(record_type)?;
            if names.is_empty() {
                continue;
            }
            match newest.record(record_type, id)? {
                Some(record) => writing.put(record_type, id, &values(names, &record))?,
                None => writing.remove(record_type, id),
            }
        }
        let stamp = self.stamp(state, newest)?;
        writing.commit(&stamp)?;
        self.committed(state, stamp);
        Ok(())
    }

    /// What the next index commit carries: the newest view's commit number, the design's id, its full-text mark
    /// and the document format (choice T2).
    pub(crate) fn stamp(&self, state: &State, newest: &View) -> Result<Stamp, SearchError> {
        let design = state.design.as_ref().ok_or(SearchError::Closed)?;
        Ok(Stamp {
            format: FORMAT,
            design: design.identity().id,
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
            let last = design.view().commit_number();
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

/// Whether the index's last commit was made for this design, in this document format, over this full-text mark
/// (choice T2); why not, when it was not.
fn check(kept: Option<&Stamp>, design: &Design, newest: &View) -> Option<Why> {
    let Some(kept) = kept else {
        return Some(Why::New);
    };
    if kept.format != FORMAT {
        return Some(Why::OtherFormat(kept.format));
    }
    if kept.design != design.identity().id {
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
