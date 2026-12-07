//! The in-memory backend, for tests: one ordered map per key space, each behind a shared pointer (detailed design
//! 1, section 3). A view copies the pointers, not the maps. A commit makes new maps for the key spaces it changes
//! and swaps them in, so a view taken before keeps the old ones.

// Provenance: the ordered maps and the in-order loop over a batch come from reflow2 0.105.0
// `crates/reflow2-core/src/foundation/store/backend.rs` (`MemoryBackend`), changed to copy-on-write maps with a
// commit number of their own.

use std::collections::BTreeMap;
use std::ops::Bound;
use std::sync::{Arc, Mutex};

use crate::{
    Batch, CommitNumber, Counters, Direction, Entry, KeyRange, Spaces, Step, StoreError,
    ViewTicket, lock, next_prefix,
};

/// One key space: `BTreeMap`, so a prefix or a range is a range of the map, in RocksDB's byte order.
type Map = BTreeMap<Vec<u8>, Vec<u8>>;

/// The store as of one commit.
#[derive(Debug)]
struct State {
    commit: CommitNumber,
    maps: Vec<Arc<Map>>,
}

#[derive(Debug)]
pub(crate) struct MemoryStore {
    /// The last commit. Locked only to copy the pointer out or swap a new one in, so taking a view never waits
    /// on a commit's work.
    current: Mutex<Arc<State>>,
    /// One commit at a time (rule 3).
    commit_lock: Mutex<()>,
}

impl MemoryStore {
    /// A new store: its commit number starts at zero (interface 1, rule 8).
    pub(crate) fn new(key_spaces: usize) -> Self {
        MemoryStore {
            current: Mutex::new(Arc::new(State {
                commit: CommitNumber::ZERO,
                maps: (0..key_spaces).map(|_| Arc::new(Map::new())).collect(),
            })),
            commit_lock: Mutex::new(()),
        }
    }

    fn current(&self) -> Arc<State> {
        Arc::clone(&lock(&self.current))
    }

    pub(crate) fn last_commit_number(&self) -> CommitNumber {
        lock(&self.current).commit
    }

    pub(crate) fn view(
        &self,
        spaces: Arc<Spaces>,
        counters: Arc<Counters>,
        ticket: ViewTicket,
    ) -> MemoryView {
        MemoryView {
            state: self.current(),
            spaces,
            counters,
            _ticket: ticket,
        }
    }

    /// Apply a batch, its key spaces already checked, and answer the new commit number. The changed maps are
    /// copies; nothing is seen until the new state is swapped in whole.
    pub(crate) fn commit(&self, batch: Batch, spaces: &[usize]) -> CommitNumber {
        let _one_at_a_time = lock(&self.commit_lock);
        let before = self.current();
        let mut maps = before.maps.clone();
        for (step, &space) in batch.steps.into_iter().zip(spaces) {
            // The first step in a key space copies its map (a view may hold the old one); later steps change the
            // copy in place.
            let map = Arc::make_mut(&mut maps[space]);
            match step {
                Step::Put { key, value, .. } => {
                    map.insert(key, value);
                }
                Step::Delete { key, .. } => {
                    map.remove(&key);
                }
                Step::DeletePrefix { prefix, .. } => delete_prefix(map, &prefix),
            }
        }
        let after = before.commit.next();
        *lock(&self.current) = Arc::new(State {
            commit: after,
            maps,
        });
        after
    }
}

/// Remove every key under `prefix`, as a range of the map.
fn delete_prefix(map: &mut Map, prefix: &[u8]) {
    let mut from_prefix = map.split_off(prefix);
    // With no key past the prefix (empty, or all 0xFF), every key from the prefix on starts with it.
    if let Some(end) = next_prefix(prefix) {
        let mut past = from_prefix.split_off(end.as_slice());
        map.append(&mut past);
    }
}

/// The entries of `map` between two bounds. `BTreeMap::range` panics on a start after the end, or on one key
/// excluded at both ends; both are an empty range here.
fn entries<'m>(
    map: &'m Map,
    low: Bound<&[u8]>,
    high: Bound<&[u8]>,
) -> Option<std::collections::btree_map::Range<'m, Vec<u8>, Vec<u8>>> {
    if let (Bound::Included(l) | Bound::Excluded(l), Bound::Included(h) | Bound::Excluded(h)) =
        (low, high)
    {
        let both_excluded = matches!((low, high), (Bound::Excluded(_), Bound::Excluded(_)));
        if l > h || (l == h && both_excluded) {
            return None;
        }
    }
    Some(map.range::<[u8], _>((low, high)))
}

fn high_bound(past: Option<&[u8]>) -> Bound<&[u8]> {
    past.map_or(Bound::Unbounded, Bound::Excluded)
}

#[derive(Debug)]
pub(crate) struct MemoryView {
    state: Arc<State>,
    spaces: Arc<Spaces>,
    counters: Arc<Counters>,
    _ticket: ViewTicket,
}

impl MemoryView {
    pub(crate) fn commit_number(&self) -> CommitNumber {
        self.state.commit
    }

    fn map(&self, key_space: &str) -> Result<&Map, StoreError> {
        Ok(&self.state.maps[self.spaces.index(key_space)?])
    }

    pub(crate) fn get(&self, key_space: &str, key: &[u8]) -> Result<Option<Vec<u8>>, StoreError> {
        let value = self.map(key_space)?.get(key).cloned();
        self.counters.copied(u64::from(value.is_some()));
        Ok(value)
    }

    pub(crate) fn get_many<K: AsRef<[u8]>>(
        &self,
        key_space: &str,
        keys: &[K],
    ) -> Result<Vec<Option<Vec<u8>>>, StoreError> {
        let map = self.map(key_space)?;
        let values: Vec<Option<Vec<u8>>> = keys
            .iter()
            .map(|key| map.get(key.as_ref()).cloned())
            .collect();
        self.counters
            .copied(values.iter().filter(|value| value.is_some()).count() as u64);
        Ok(values)
    }

    pub(crate) fn count(&self, key_space: &str, prefix: &[u8]) -> Result<u64, StoreError> {
        let map = self.map(key_space)?;
        let past = next_prefix(prefix);
        let keys = entries(map, Bound::Included(prefix), high_bound(past.as_deref()))
            .map_or(0, |range| range.count()) as u64;
        self.counters.passed(keys);
        Ok(keys)
    }
}

/// A scan over the in-memory backend: it holds its view, and finds the next key after the last one it gave, so it
/// copies out one entry at a time.
#[derive(Debug)]
pub(crate) struct MemoryCursor {
    view: Arc<MemoryView>,
    space: usize,
    low: Vec<u8>,
    past: Option<Vec<u8>>,
    direction: Direction,
    with_values: bool,
    last: Option<Vec<u8>>,
    done: bool,
}

impl MemoryCursor {
    pub(crate) fn new(
        view: Arc<MemoryView>,
        key_space: &str,
        range: &KeyRange,
        direction: Direction,
        with_values: bool,
    ) -> Result<Self, StoreError> {
        let space = view.spaces.index(key_space)?;
        let (low, past) = range.bounds();
        Ok(MemoryCursor {
            view,
            space,
            low,
            past,
            direction,
            with_values,
            last: None,
            done: false,
        })
    }

    pub(crate) fn next_entry(&mut self) -> Option<Result<Entry, StoreError>> {
        if self.done {
            return None;
        }
        let found = {
            let map = &self.view.state.maps[self.space];
            let (low, high) = match (self.direction, self.last.as_deref()) {
                (Direction::Forwards, Some(last)) => {
                    (Bound::Excluded(last), high_bound(self.past.as_deref()))
                }
                (Direction::Backwards, Some(last)) => {
                    (Bound::Included(self.low.as_slice()), Bound::Excluded(last))
                }
                (_, None) => (
                    Bound::Included(self.low.as_slice()),
                    high_bound(self.past.as_deref()),
                ),
            };
            let mut range = entries(map, low, high);
            let next = match self.direction {
                Direction::Forwards => range.as_mut().and_then(Iterator::next),
                Direction::Backwards => range.as_mut().and_then(DoubleEndedIterator::next_back),
            };
            next.map(|(key, value)| (key.clone(), self.with_values.then(|| value.clone())))
        };
        match found {
            None => {
                self.done = true;
                None
            }
            Some((key, value)) => {
                self.view.counters.passed(1);
                if value.is_some() {
                    self.view.counters.copied(1);
                }
                self.last = Some(key.clone());
                Some(Ok((key, value)))
            }
        }
    }
}
