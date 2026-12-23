//! `store`: Keyed storage and batches for one design: a commit is whole or not at all, and a read works on a
//! point-in-time view.
//!
//! It keeps interface 1 (`docs/interfaces/01-storage.md`) as detailed design 1 (`docs/detailed-design/01-store.md`)
//! says. It knows nothing of records, links or the schema: a key space is a name and a read pattern, and keys and
//! values are bytes in plain byte order. It uses no other module.
//!
//! Two backends: in memory (for tests, always built) and RocksDB (built with the crate's `rocksdb` feature). Both
//! keep every rule of interface 1, and one set of checks runs against both (`tests/check_interface.rs`).
//!
//! The module above reaches a store through two traits written here: [`OpenStore`], every ask of an open store, and
//! [`StoreView`], every ask of a view of one. [`Store`] and [`View`] answer them, and so can another form of a
//! store: with the `stand-in` feature, `stand_in::StandInStore` is the in-memory store with failures put in, for
//! the tests of the module above.

// Provenance: `next_prefix` and the batch of put, delete and delete-under-a-prefix come from reflow2 0.105.0
// `crates/reflow2-core/src/foundation/store/keys.rs` and `backend.rs`.

mod memory;
#[cfg(feature = "rocksdb")]
mod rocks;
/// A stand-in for an open store, for the tests of the module that reaches a store through [`OpenStore`]. Built only
/// with the `stand-in` feature.
#[cfg(feature = "stand-in")]
pub mod stand_in;

use std::any::Any;
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// The format number this program writes into a store it makes, and the highest it opens.
#[cfg(feature = "rocksdb")]
pub(crate) const FORMAT_NUMBER: u64 = 1;

/// The memory every store of the process shares when `set_memory_limit` was not called before the first open
/// (choice C6: reflow2's number, to be set again from the 100-at-once run).
pub const DEFAULT_MEMORY_LIMIT: usize = 128 * 1024 * 1024;

/// Table files one store keeps open (choice C6). Declared without the `rocksdb` feature, so that `host` can check
/// the process's file limit against it at start: the number it checks must be the number a store opens with. No
/// module asks for it yet (2026-12-15).
pub const MAX_OPEN_FILES_PER_STORE: i32 = 64;

// ---------------------------------------------------------------------------------------------------------------
// The words of the interface
// ---------------------------------------------------------------------------------------------------------------

/// A whole number that goes up by one with each commit that changed something (choice C2). A new store is at
/// zero; its first commit is one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct CommitNumber(u64);

impl CommitNumber {
    /// The number of a store no commit has changed.
    pub const ZERO: CommitNumber = CommitNumber(0);

    /// The number as a plain whole number.
    pub fn get(self) -> u64 {
        self.0
    }

    #[cfg(feature = "rocksdb")]
    pub(crate) fn from_u64(n: u64) -> Self {
        CommitNumber(n)
    }

    pub(crate) fn next(self) -> Self {
        CommitNumber(self.0 + 1)
    }
}

impl fmt::Display for CommitNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// How a key space is read (choice C5). `store` turns it into the backend's settings; it never learns what a
/// key means.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReadBy {
    /// One key at a time: RocksDB keeps a bloom filter on whole keys.
    WholeKey,
    /// Under a prefix of this many bytes, and by whole key: RocksDB keeps a prefix extractor of that length and a
    /// bloom filter on prefixes and whole keys. The length is more than zero.
    FixedPrefix(usize),
    /// In key order, across prefixes of any length: no filter.
    KeyOrder,
}

/// A named map from a key to a value, kept in key order, and how it is read.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KeySpace {
    name: String,
    read_by: ReadBy,
}

impl KeySpace {
    /// A key space with this name, read this way.
    pub fn new(name: impl Into<String>, read_by: ReadBy) -> Self {
        KeySpace {
            name: name.into(),
            read_by,
        }
    }

    /// Its name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// How it is read.
    pub fn read_by(&self) -> ReadBy {
        self.read_by
    }
}

/// What an open asks of the place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OpenMode {
    /// Make a new store; refused where a store already is.
    MakeNew,
    /// Open a store that is there; refused where none is.
    OpenExisting,
    /// Open a store that is there, and refuse every commit.
    ReadOnly,
}

impl OpenMode {
    pub(crate) fn words(self) -> &'static str {
        match self {
            OpenMode::MakeNew => "make new",
            OpenMode::OpenExisting => "open existing",
            OpenMode::ReadOnly => "open read-only",
        }
    }
}

/// Where a store is kept.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Place {
    /// A folder on disk (RocksDB).
    Folder(PathBuf),
    /// In memory, for tests, and for a design read from its export for the calls that ask for it. Holds nothing before a
    /// store is made in it, and nothing after it is closed.
    Memory,
}

/// One step of a batch. A user builds a batch by its three asks and never handles a step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Step {
    /// Put this value at this key.
    Put {
        key_space: String,
        key: Vec<u8>,
        value: Vec<u8>,
    },
    /// Delete this key. Deleting a key that is absent is not a failure.
    Delete { key_space: String, key: Vec<u8> },
    /// Delete every key under this prefix: one range delete on RocksDB (choice C4).
    DeletePrefix { key_space: String, prefix: Vec<u8> },
}

impl Step {
    /// The key space the step writes in.
    pub(crate) fn key_space(&self) -> &str {
        match self {
            Step::Put { key_space, .. }
            | Step::Delete { key_space, .. }
            | Step::DeletePrefix { key_space, .. } => key_space,
        }
    }
}

/// An ordered list of steps across any of the key spaces, committed whole or not at all, in the order given.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Batch {
    steps: Vec<Step>,
}

impl Batch {
    /// An empty batch.
    pub fn new() -> Self {
        Batch::default()
    }

    /// Put `value` at `key`.
    pub fn put(
        &mut self,
        key_space: &str,
        key: impl Into<Vec<u8>>,
        value: impl Into<Vec<u8>>,
    ) -> &mut Self {
        self.steps.push(Step::Put {
            key_space: key_space.to_string(),
            key: key.into(),
            value: value.into(),
        });
        self
    }

    /// Delete `key`.
    pub fn delete(&mut self, key_space: &str, key: impl Into<Vec<u8>>) -> &mut Self {
        self.steps.push(Step::Delete {
            key_space: key_space.to_string(),
            key: key.into(),
        });
        self
    }

    /// Delete every key under `prefix`: also a value this batch put there earlier; a value put after it stays.
    pub fn delete_prefix(&mut self, key_space: &str, prefix: impl Into<Vec<u8>>) -> &mut Self {
        self.steps.push(Step::DeletePrefix {
            key_space: key_space.to_string(),
            prefix: prefix.into(),
        });
        self
    }

    /// How many steps.
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    /// Whether it has no step.
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }
}

/// Which keys a scan visits.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum KeyRange {
    /// Every key that starts with these bytes (every key, when empty).
    Prefix(Vec<u8>),
    /// Every key from `first` to `last`, both included. Empty when `first` is after `last`.
    // The last key is included, as the first is (interface 1, section 3, "Scan").
    Between { first: Vec<u8>, last: Vec<u8> },
}

impl KeyRange {
    /// Every key under `prefix`.
    pub fn prefix(prefix: impl Into<Vec<u8>>) -> Self {
        KeyRange::Prefix(prefix.into())
    }

    /// Every key from `first` to `last`, both included.
    pub fn between(first: impl Into<Vec<u8>>, last: impl Into<Vec<u8>>) -> Self {
        KeyRange::Between {
            first: first.into(),
            last: last.into(),
        }
    }

    /// Every key of the key space.
    pub fn all() -> Self {
        KeyRange::Prefix(Vec::new())
    }

    /// The lowest key included, and the first key past the range (`None`: no key is past it).
    pub(crate) fn bounds(&self) -> (Vec<u8>, Option<Vec<u8>>) {
        match self {
            KeyRange::Prefix(prefix) => (prefix.clone(), next_prefix(prefix)),
            KeyRange::Between { first, last } => {
                // The key right after `last` in byte order is `last` followed by a zero byte.
                let mut past = last.clone();
                past.push(0);
                (first.clone(), Some(past))
            }
        }
    }
}

/// Which way a scan goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    /// Lowest key first.
    Forwards,
    /// Highest key first.
    Backwards,
}

/// Whether each commit is forced onto the disk before it answers (choice C3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Durability {
    /// The commit's write-ahead log entry is synced before the commit answers: it survives a power cut.
    ForcedOntoDisk,
    /// The operating system decides when the entry reaches the disk: a crash of the program alone still loses
    /// nothing, a power cut may.
    LeftToSystem,
}

/// What a store reports of itself (detailed design 1, sections 6 and 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoreStats {
    /// Views held right now, each scan's view included.
    pub views_held: usize,
    /// How long the oldest view still held has been held.
    pub oldest_view_age: Option<Duration>,
    /// Values copied out of the backend since the store opened: by a get, a get many or a scan of pairs. A count
    /// and a key scan add nothing.
    pub values_copied_out: u64,
    /// Keys passed over since the store opened: each key a scan (of pairs or of keys alone) hands out, and each key
    /// a count counts. A get adds nothing. With `values_copied_out`, it shows that a step reads no more than it
    /// should, key scans and counts included (owner's word, 2026-12-06).
    pub keys_passed_over: u64,
}

/// The process's shared memory budget, and how much of it is in use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryUse {
    /// Bytes in use: RocksDB's block cache, with every store's write buffers charged to it.
    pub in_use: usize,
    /// The limit every store of the process shares.
    pub limit: usize,
}

/// What was found at a place that is not what was asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Found {
    /// No store is there.
    NoStore,
    /// A store is there.
    AStore,
    /// The place holds files, and a copy needs an empty one.
    NotEmpty,
    /// A RocksDB folder with no format number: not a store this program made.
    NotAStore,
    /// The store has no key space of this name, and a read-only open cannot add one.
    NoSuchKeySpace(String),
    /// An in-memory place holds nothing until a store is made in it.
    NothingInMemory,
}

impl fmt::Display for Found {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Found::NoStore => f.write_str("no store"),
            Found::AStore => f.write_str("a store"),
            Found::NotEmpty => f.write_str("a place that is not empty"),
            Found::NotAStore => f.write_str(
                "a RocksDB folder with no format number, which this program did not make",
            ),
            Found::NoSuchKeySpace(name) => write!(f, "a store with no key space `{name}`"),
            Found::NothingInMemory => {
                f.write_str("nothing: an in-memory place holds nothing until a store is made")
            }
        }
    }
}

/// The failures of detailed design 1, section 5, and the three this build adds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// The place is not what the open (or the copy) asked for: which ask, and what was found.
    PlaceMismatch {
        place: String,
        asked: &'static str,
        found: Found,
    },
    /// Another process holds the store open (RocksDB's lock file). Also given when this process already has it
    /// open.
    HeldByAnotherProcess { place: String },
    /// The store was made by a later format than this program knows.
    FormatTooNew { found: u64, known: u64 },
    /// A commit was asked of a store opened read-only.
    ReadOnly,
    /// The key space is not one the store was opened with.
    UnknownKeySpace { name: String },
    /// The disk or the stored data failed: the backend's own message, unchanged.
    Storage { message: String },
    // The three below have been in the failure tables of interface 1 and detailed design 1 since 2026-12-15. Two
    // are refusals the design named in prose (the in-memory backend refuses "copy while open"; the memory limit is
    // "set once, before the first store opens"); the third is an open given key spaces it cannot keep.
    /// The in-memory backend refuses this ask.
    NotInMemory { ask: &'static str },
    /// The memory limit is already fixed for this process: set once already, or a store has opened.
    MemoryLimitFixed { limit: usize },
    /// The key spaces given to an open cannot be kept: an empty or repeated name, or a prefix length of zero.
    BadKeySpaces { reason: String },
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::PlaceMismatch {
                place,
                asked,
                found,
            } => {
                write!(f, "asked to {asked} at {place}, and found {found} there")
            }
            StoreError::HeldByAnotherProcess { place } => {
                write!(f, "the store at {place} is held by another process")
            }
            StoreError::FormatTooNew { found, known } => write!(
                f,
                "the store's format number is {found}, and this program knows formats up to {known}"
            ),
            StoreError::ReadOnly => {
                f.write_str("the store is open read-only, and refuses every commit")
            }
            StoreError::UnknownKeySpace { name } => {
                write!(
                    f,
                    "the store was not opened with a key space named `{name}`"
                )
            }
            StoreError::Storage { message } => f.write_str(message),
            StoreError::NotInMemory { ask } => {
                write!(f, "an in-memory store keeps no files, and refuses to {ask}")
            }
            StoreError::MemoryLimitFixed { limit } => write!(
                f,
                "the memory limit is already fixed at {limit} bytes for this process; it is set once, before the first store opens"
            ),
            StoreError::BadKeySpaces { reason } => {
                write!(f, "the key spaces cannot be kept: {reason}")
            }
        }
    }
}

impl std::error::Error for StoreError {}

// ---------------------------------------------------------------------------------------------------------------
// Process-wide settings: the memory limit, and whether commits are forced onto the disk
// ---------------------------------------------------------------------------------------------------------------

/// Set the memory every store of this process shares: RocksDB's block cache, with every store's write buffers
/// charged to it, so one number bounds both across all open designs. Once per process, before the first store
/// opens; refused after that.
pub fn set_memory_limit(bytes: usize) -> Result<(), StoreError> {
    #[cfg(feature = "rocksdb")]
    {
        rocks::set_memory_limit(bytes)
    }
    #[cfg(not(feature = "rocksdb"))]
    {
        let mut set_now = false;
        let limit = *MEMORY_LIMIT.get_or_init(|| {
            set_now = true;
            bytes
        });
        if set_now {
            Ok(())
        } else {
            Err(StoreError::MemoryLimitFixed { limit })
        }
    }
}

#[cfg(not(feature = "rocksdb"))]
static MEMORY_LIMIT: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

/// The shared memory budget's use and limit. The in-memory backend is not charged to it.
pub fn memory_in_use() -> MemoryUse {
    #[cfg(feature = "rocksdb")]
    {
        rocks::memory_in_use()
    }
    #[cfg(not(feature = "rocksdb"))]
    {
        MemoryUse {
            in_use: 0,
            limit: *MEMORY_LIMIT.get_or_init(|| DEFAULT_MEMORY_LIMIT),
        }
    }
}

// Choice C3 is measured in the 100-at-once run of build 8. Until then every commit is forced onto the disk (what C3
// keeps if the speed limits hold), and the run switches it here (detailed design 1, choice C3).
static FORCE_EACH_COMMIT: AtomicBool = AtomicBool::new(true);

/// Set, for every store of the process, whether a commit is forced onto the disk before it answers (choice C3).
/// The write-ahead log is on either way.
pub fn set_commit_durability(durability: Durability) {
    FORCE_EACH_COMMIT.store(durability == Durability::ForcedOntoDisk, Ordering::Relaxed);
}

/// Whether a commit is forced onto the disk before it answers.
#[cfg(feature = "rocksdb")]
pub(crate) fn commit_durability() -> Durability {
    if FORCE_EACH_COMMIT.load(Ordering::Relaxed) {
        Durability::ForcedOntoDisk
    } else {
        Durability::LeftToSystem
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Checks and bookkeeping shared by both backends
// ---------------------------------------------------------------------------------------------------------------

/// The key spaces a store was opened with, by name.
#[derive(Debug)]
pub(crate) struct Spaces {
    list: Vec<KeySpace>,
    by_name: HashMap<String, usize>,
}

impl Spaces {
    fn new(list: &[KeySpace]) -> Result<Self, StoreError> {
        let mut by_name = HashMap::new();
        for (i, space) in list.iter().enumerate() {
            if space.name.is_empty() {
                return Err(StoreError::BadKeySpaces {
                    reason: "a key space has an empty name".to_string(),
                });
            }
            if space.read_by == ReadBy::FixedPrefix(0) {
                return Err(StoreError::BadKeySpaces {
                    reason: format!(
                        "key space `{}` is read by a prefix of length zero",
                        space.name
                    ),
                });
            }
            if by_name.insert(space.name.clone(), i).is_some() {
                return Err(StoreError::BadKeySpaces {
                    reason: format!("key space `{}` is named twice", space.name),
                });
            }
        }
        Ok(Spaces {
            list: list.to_vec(),
            by_name,
        })
    }

    /// The index of a key space. Naming one the store was not opened with is a failure (rule 6).
    pub(crate) fn index(&self, name: &str) -> Result<usize, StoreError> {
        self.by_name
            .get(name)
            .copied()
            .ok_or_else(|| StoreError::UnknownKeySpace {
                name: name.to_string(),
            })
    }

    pub(crate) fn list(&self) -> &[KeySpace] {
        &self.list
    }

    /// The key space of each step of a batch, checked before anything is written.
    fn resolve(&self, batch: &Batch) -> Result<Vec<usize>, StoreError> {
        batch
            .steps
            .iter()
            .map(|step| self.index(step.key_space()))
            .collect()
    }
}

/// The views a store has out, so their number and the age of the oldest can be reported (section 6).
#[derive(Debug, Default)]
pub(crate) struct ViewTracker {
    next_id: AtomicU64,
    held: Mutex<BTreeMap<u64, Instant>>,
}

impl ViewTracker {
    fn ticket(self: &Arc<Self>) -> ViewTicket {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        lock(&self.held).insert(id, Instant::now());
        ViewTicket {
            tracker: Arc::clone(self),
            id,
        }
    }

    fn report(&self) -> (usize, Option<Duration>) {
        let held = lock(&self.held);
        // Ids rise with time, so the first entry is the oldest view.
        (
            held.len(),
            held.first_key_value().map(|(_, taken)| taken.elapsed()),
        )
    }
}

/// One view's place in its store's tracker; let go with the view.
#[derive(Debug)]
pub(crate) struct ViewTicket {
    tracker: Arc<ViewTracker>,
    id: u64,
}

impl Drop for ViewTicket {
    fn drop(&mut self) {
        lock(&self.tracker.held).remove(&self.id);
    }
}

/// What a store counts at the backend.
#[derive(Debug, Default)]
pub(crate) struct Counters {
    values_copied_out: AtomicU64,
    keys_passed_over: AtomicU64,
}

impl Counters {
    pub(crate) fn copied(&self, values: u64) {
        if values > 0 {
            self.values_copied_out.fetch_add(values, Ordering::Relaxed);
        }
    }

    pub(crate) fn passed(&self, keys: u64) {
        if keys > 0 {
            self.keys_passed_over.fetch_add(keys, Ordering::Relaxed);
        }
    }
}

/// Take a lock. Every value guarded in this crate is replaced whole or not at all, so a panic on another thread
/// cannot leave one half changed, and a poisoned lock is still sound to use.
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The first key after every key that starts with `prefix`, or `None` when there is none (the prefix is empty or
/// all `0xFF` bytes). From reflow2 0.105.0 `keys.rs`, for the range delete's upper bound.
pub(crate) fn next_prefix(prefix: &[u8]) -> Option<Vec<u8>> {
    let mut end = prefix.to_vec();
    while let Some(last) = end.last_mut() {
        if *last < 0xFF {
            *last += 1;
            return Some(end);
        }
        end.pop();
    }
    None
}

// ---------------------------------------------------------------------------------------------------------------
// Store
// ---------------------------------------------------------------------------------------------------------------

/// An open store: one design's keyed values. Inside, an enum of the two backends, not a trait object: two
/// backends are known, and a match costs nothing. The module above does not name this type to read or write: it
/// reaches a store through [`OpenStore`], which this type answers (since 2026-12-16).
pub struct Store {
    backend: Backend,
    spaces: Arc<Spaces>,
    views: Arc<ViewTracker>,
    counters: Arc<Counters>,
}

enum Backend {
    Memory(memory::MemoryStore),
    #[cfg(feature = "rocksdb")]
    Rocks(rocks::RocksStore),
}

impl fmt::Debug for Store {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let backend = match &self.backend {
            Backend::Memory(_) => "memory",
            #[cfg(feature = "rocksdb")]
            Backend::Rocks(_) => "rocksdb",
        };
        f.debug_struct("Store")
            .field("backend", &backend)
            .field("key_spaces", &self.spaces.list())
            .field("last_commit_number", &self.last_commit_number())
            .finish()
    }
}

impl Store {
    /// Open a store at `place` with these key spaces, as `mode` asks. The store adds one key space of its own,
    /// kept from every user, for its commit number and format number. Opening reads those two keys and scans
    /// nothing.
    pub fn open(
        place: &Place,
        key_spaces: &[KeySpace],
        mode: OpenMode,
    ) -> Result<Store, StoreError> {
        let spaces = Arc::new(Spaces::new(key_spaces)?);
        let backend = match place {
            Place::Memory => {
                if mode != OpenMode::MakeNew {
                    // An in-memory place holds nothing before a store is made in it, so "open existing" and "open
                    // read-only" are refused there, as a place that is not what the open asked for (interface 1,
                    // rule 8).
                    return Err(StoreError::PlaceMismatch {
                        place: "in memory".to_string(),
                        asked: mode.words(),
                        found: Found::NothingInMemory,
                    });
                }
                Backend::Memory(memory::MemoryStore::new(spaces.list().len()))
            }
            #[cfg(feature = "rocksdb")]
            Place::Folder(folder) => {
                Backend::Rocks(rocks::RocksStore::open(folder, &spaces, mode)?)
            }
            #[cfg(not(feature = "rocksdb"))]
            Place::Folder(_) => {
                return Err(StoreError::Storage {
                    message:
                        "this build has no on-disk store: build `store` with its `rocksdb` feature"
                            .to_string(),
                });
            }
        };
        Ok(Store {
            backend,
            spaces,
            views: Arc::new(ViewTracker::default()),
            counters: Arc::new(Counters::default()),
        })
    }

    /// The key spaces the store was opened with.
    pub fn key_spaces(&self) -> &[KeySpace] {
        self.spaces.list()
    }

    /// Whether the store refuses commits.
    pub fn is_read_only(&self) -> bool {
        match &self.backend {
            Backend::Memory(_) => false,
            #[cfg(feature = "rocksdb")]
            Backend::Rocks(rocks) => rocks.is_read_only(),
        }
    }

    /// A view of the last commit. Never waits on a commit, and a commit never waits on it.
    pub fn view(&self) -> Result<View, StoreError> {
        let ticket = self.views.ticket();
        let inner = match &self.backend {
            Backend::Memory(memory) => ViewInner::Memory(Arc::new(memory.view(
                Arc::clone(&self.spaces),
                Arc::clone(&self.counters),
                ticket,
            ))),
            #[cfg(feature = "rocksdb")]
            Backend::Rocks(rocks) => ViewInner::Rocks(Arc::new(rocks.view(
                Arc::clone(&self.spaces),
                Arc::clone(&self.counters),
                ticket,
            )?)),
        };
        Ok(View { inner })
    }

    /// Commit a batch whole or not at all, its steps in the order given, and answer the new commit number. A batch
    /// that changes nothing commits nothing and answers the current number. One commit at a time: a second waits
    /// for the first.
    pub fn commit(&self, batch: Batch) -> Result<CommitNumber, StoreError> {
        if self.is_read_only() {
            return Err(StoreError::ReadOnly);
        }
        let spaces = self.spaces.resolve(&batch)?;
        // "A batch that changes nothing" is a batch with no step (interface 1, rule 4). A batch whose steps happen
        // to leave every value as it was (deleting absent keys, putting a value already there) still counts as a
        // commit: telling the two apart would read every key of every commit, and `graph` decides "did anything
        // change" before it writes.
        if batch.is_empty() {
            return Ok(self.last_commit_number());
        }
        match &self.backend {
            Backend::Memory(memory) => Ok(memory.commit(batch, &spaces)),
            #[cfg(feature = "rocksdb")]
            Backend::Rocks(rocks) => rocks.commit(&batch, &spaces),
        }
    }

    /// The number of the last commit.
    pub fn last_commit_number(&self) -> CommitNumber {
        match &self.backend {
            Backend::Memory(memory) => memory.last_commit_number(),
            #[cfg(feature = "rocksdb")]
            Backend::Rocks(rocks) => rocks.last_commit_number(),
        }
    }

    /// Close the store: answers when everything committed is on disk, so nothing is owed at the next open. A view
    /// still held keeps the database open until it is let go, as it keeps the files it reads.
    pub fn close(self) -> Result<(), StoreError> {
        match self.backend {
            Backend::Memory(_) => Ok(()),
            #[cfg(feature = "rocksdb")]
            Backend::Rocks(rocks) => rocks.close(),
        }
    }

    /// Copy the store, while it stays open, into `into`, an empty or absent folder: a complete store as of one
    /// commit, whose number is answered. A RocksDB checkpoint: hard links on the same disk, copies elsewhere. The
    /// in-memory backend refuses it.
    pub fn copy_while_open(&self, into: impl AsRef<Path>) -> Result<CommitNumber, StoreError> {
        let into = into.as_ref();
        match &self.backend {
            Backend::Memory(_) => {
                let _ = into;
                Err(StoreError::NotInMemory {
                    ask: "copy while open",
                })
            }
            #[cfg(feature = "rocksdb")]
            Backend::Rocks(rocks) => rocks.copy_while_open(into),
        }
    }

    /// The number of views held, the age of the oldest, and the values copied out so far.
    pub fn stats(&self) -> StoreStats {
        let (views_held, oldest_view_age) = self.views.report();
        StoreStats {
            views_held,
            oldest_view_age,
            values_copied_out: self.counters.values_copied_out.load(Ordering::Relaxed),
            keys_passed_over: self.counters.keys_passed_over.load(Ordering::Relaxed),
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The two traits the module above reaches a store through
// ---------------------------------------------------------------------------------------------------------------

/// An open store, as the module above reaches it: every ask of [`Store`] but opening one, which is how a store is
/// made and stays with the type that is made.
///
/// [`Store`] answers it, and another form of a store can stand in its place: `stand_in::StandInStore` (with the
/// `stand-in` feature) is the in-memory store with a read or a commit made to fail, for a test of the module above.
/// It is held as a trait object, so each ask is in a form that takes no type of the caller's choosing: a place to
/// copy into is a path, and a view is answered as a shared [`StoreView`].
///
/// A store is shared across threads, so whatever answers this is too. It is also `Any`, so that whoever holds one
/// as a trait object can ask whether it is `store`'s own [`Store`] and take that back out (`graph` hands a
/// design's store back to whoever opened it).
pub trait OpenStore: Any + fmt::Debug + Send + Sync {
    /// The key spaces the store was opened with.
    fn key_spaces(&self) -> &[KeySpace];

    /// Whether the store refuses commits.
    fn is_read_only(&self) -> bool;

    /// A view of the last commit. Never waits on a commit, and a commit never waits on it.
    fn view(&self) -> Result<Arc<dyn StoreView>, StoreError>;

    /// Commit a batch whole or not at all, its steps in the order given, and answer the new commit number. A batch
    /// with no step commits nothing and answers the current number. After a failure nothing of the batch is in the
    /// store, and its commit number has not moved.
    fn commit(&self, batch: Batch) -> Result<CommitNumber, StoreError>;

    /// The number of the last commit.
    fn last_commit_number(&self) -> CommitNumber;

    /// Close the store: answers when everything committed is on disk, so nothing is owed at the next open.
    fn close(self: Box<Self>) -> Result<(), StoreError>;

    /// Copy the store, while it stays open, into `into`, an empty or absent folder: a complete store as of one
    /// commit, whose number is answered.
    fn copy_while_open(&self, into: &Path) -> Result<CommitNumber, StoreError>;

    /// The number of views held, the age of the oldest, and the values copied out and keys passed over so far.
    fn stats(&self) -> StoreStats;
}

impl OpenStore for Store {
    fn key_spaces(&self) -> &[KeySpace] {
        Store::key_spaces(self)
    }

    fn is_read_only(&self) -> bool {
        Store::is_read_only(self)
    }

    fn view(&self) -> Result<Arc<dyn StoreView>, StoreError> {
        Ok(Arc::new(Store::view(self)?))
    }

    fn commit(&self, batch: Batch) -> Result<CommitNumber, StoreError> {
        Store::commit(self, batch)
    }

    fn last_commit_number(&self) -> CommitNumber {
        Store::last_commit_number(self)
    }

    fn close(self: Box<Self>) -> Result<(), StoreError> {
        Store::close(*self)
    }

    fn copy_while_open(&self, into: &Path) -> Result<CommitNumber, StoreError> {
        Store::copy_while_open(self, into)
    }

    fn stats(&self) -> StoreStats {
        Store::stats(self)
    }
}

/// A view of a store, as the module above reads it: every ask of [`View`]. The store as it stood at one commit
/// number; it never changes, can be sent to any thread, and is held as long as wanted.
///
/// [`View`] answers it, and so does the view of another form of a store. It is held as a trait object, shared by
/// everything that reads the same commit, so "get many" takes its keys as a list of byte strings, where [`View`]'s
/// own takes anything that reads as bytes.
pub trait StoreView: fmt::Debug + Send + Sync {
    /// The commit number the view reads.
    fn commit_number(&self) -> CommitNumber;

    /// The value at `key`, or `None` when it is absent.
    fn get(&self, key_space: &str, key: &[u8]) -> Result<Option<Vec<u8>>, StoreError>;

    /// A value or `None` for each key, in the order asked.
    fn get_many(
        &self,
        key_space: &str,
        keys: &[Vec<u8>],
    ) -> Result<Vec<Option<Vec<u8>>>, StoreError>;

    /// A stream of key and value pairs in `range`, in key order, read as it is pulled. It holds the view.
    fn scan(
        &self,
        key_space: &str,
        range: KeyRange,
        direction: Direction,
    ) -> Result<Scan, StoreError>;

    /// A stream of the keys in `range`, in key order. No value is copied out.
    fn scan_keys(
        &self,
        key_space: &str,
        range: KeyRange,
        direction: Direction,
    ) -> Result<KeyScan, StoreError>;

    /// How many keys start with `prefix`. No value is copied out.
    fn count(&self, key_space: &str, prefix: &[u8]) -> Result<u64, StoreError>;
}

impl StoreView for View {
    fn commit_number(&self) -> CommitNumber {
        View::commit_number(self)
    }

    fn get(&self, key_space: &str, key: &[u8]) -> Result<Option<Vec<u8>>, StoreError> {
        View::get(self, key_space, key)
    }

    fn get_many(
        &self,
        key_space: &str,
        keys: &[Vec<u8>],
    ) -> Result<Vec<Option<Vec<u8>>>, StoreError> {
        View::get_many(self, key_space, keys)
    }

    fn scan(
        &self,
        key_space: &str,
        range: KeyRange,
        direction: Direction,
    ) -> Result<Scan, StoreError> {
        View::scan(self, key_space, range, direction)
    }

    fn scan_keys(
        &self,
        key_space: &str,
        range: KeyRange,
        direction: Direction,
    ) -> Result<KeyScan, StoreError> {
        View::scan_keys(self, key_space, range, direction)
    }

    fn count(&self, key_space: &str, prefix: &[u8]) -> Result<u64, StoreError> {
        View::count(self, key_space, prefix)
    }
}

// ---------------------------------------------------------------------------------------------------------------
// View
// ---------------------------------------------------------------------------------------------------------------

/// The store as it stood at one commit number. Never changes. Can be sent to any thread, cloned cheaply, and held
/// as long as wanted, after every other handle on the store is gone.
#[derive(Clone)]
pub struct View {
    inner: ViewInner,
}

#[derive(Clone)]
enum ViewInner {
    Memory(Arc<memory::MemoryView>),
    #[cfg(feature = "rocksdb")]
    Rocks(Arc<rocks::RocksView>),
}

impl fmt::Debug for View {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("View")
            .field("commit_number", &self.commit_number())
            .finish()
    }
}

impl View {
    /// The commit number the view reads.
    pub fn commit_number(&self) -> CommitNumber {
        match &self.inner {
            ViewInner::Memory(view) => view.commit_number(),
            #[cfg(feature = "rocksdb")]
            ViewInner::Rocks(view) => view.commit_number(),
        }
    }

    /// The value at `key`, or `None` when it is absent.
    pub fn get(&self, key_space: &str, key: &[u8]) -> Result<Option<Vec<u8>>, StoreError> {
        match &self.inner {
            ViewInner::Memory(view) => view.get(key_space, key),
            #[cfg(feature = "rocksdb")]
            ViewInner::Rocks(view) => view.get(key_space, key),
        }
    }

    /// A value or `None` for each key, in the order asked. RocksDB answers them in one call (choice C7).
    pub fn get_many<K: AsRef<[u8]>>(
        &self,
        key_space: &str,
        keys: &[K],
    ) -> Result<Vec<Option<Vec<u8>>>, StoreError> {
        match &self.inner {
            ViewInner::Memory(view) => view.get_many(key_space, keys),
            #[cfg(feature = "rocksdb")]
            ViewInner::Rocks(view) => view.get_many(key_space, keys),
        }
    }

    /// A stream of key and value pairs in `range`, in key order, read as it is pulled. It holds the view.
    pub fn scan(
        &self,
        key_space: &str,
        range: KeyRange,
        direction: Direction,
    ) -> Result<Scan, StoreError> {
        Ok(Scan {
            cursor: self.cursor(key_space, &range, direction, true)?,
        })
    }

    /// A stream of the keys in `range`, in key order. No value is copied out; RocksDB still reads the blocks the
    /// values sit in (detailed design 1, section 9).
    pub fn scan_keys(
        &self,
        key_space: &str,
        range: KeyRange,
        direction: Direction,
    ) -> Result<KeyScan, StoreError> {
        Ok(KeyScan {
            cursor: self.cursor(key_space, &range, direction, false)?,
        })
    }

    /// How many keys start with `prefix`. No value is copied out.
    pub fn count(&self, key_space: &str, prefix: &[u8]) -> Result<u64, StoreError> {
        match &self.inner {
            ViewInner::Memory(view) => view.count(key_space, prefix),
            #[cfg(feature = "rocksdb")]
            ViewInner::Rocks(view) => view.count(key_space, prefix),
        }
    }

    fn cursor(
        &self,
        key_space: &str,
        range: &KeyRange,
        direction: Direction,
        with_values: bool,
    ) -> Result<Cursor, StoreError> {
        match &self.inner {
            ViewInner::Memory(view) => Ok(Cursor::Memory(memory::MemoryCursor::new(
                Arc::clone(view),
                key_space,
                range,
                direction,
                with_values,
            )?)),
            #[cfg(feature = "rocksdb")]
            ViewInner::Rocks(view) => Ok(Cursor::Rocks(rocks::RocksCursor::new(
                Arc::clone(view),
                key_space,
                range,
                direction,
                with_values,
            )?)),
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Scans
// ---------------------------------------------------------------------------------------------------------------

/// One key, and its value when the scan copies values out.
pub(crate) type Entry = (Vec<u8>, Option<Vec<u8>>);

enum Cursor {
    Memory(memory::MemoryCursor),
    #[cfg(feature = "rocksdb")]
    Rocks(rocks::RocksCursor),
    /// What another form of a store view hands out ([`Scan::over`], [`KeyScan::over`]). Built only with the
    /// `stand-in` feature, as those two are: the one other form there is, is the stand-in. Measured on 2026-12-16,
    /// a build with this third form in it ran the reading tools that scan most a little slower (the loop reading by
    /// about 0.03 s of 1.6 s on a design of 9,636 records) though nothing ever made one; why a third form that is
    /// never made costs a pull anything was not found. So the program is built without it.
    #[cfg(feature = "stand-in")]
    Other(Handed),
}

impl Cursor {
    fn next_entry(&mut self) -> Option<Result<Entry, StoreError>> {
        match self {
            Cursor::Memory(cursor) => cursor.next_entry(),
            #[cfg(feature = "rocksdb")]
            Cursor::Rocks(cursor) => cursor.next_entry(),
            #[cfg(feature = "stand-in")]
            Cursor::Other(handed) => handed.next_entry(),
        }
    }
}

/// A stream another form of a store view hands out, kept to what every scan promises: after a failure, or once it
/// has ended, it is let go and nothing more is pulled from it.
#[cfg(feature = "stand-in")]
struct Handed {
    // Behind a `Mutex` that is never locked: a pull has the scan to itself and reaches the stream through
    // `get_mut`. It is there so that a scan stays `Sync`, as both backends' scans are, while the stream it is given
    // need only be `Send`.
    entries: Mutex<Option<HandedEntries>>,
}

#[cfg(feature = "stand-in")]
type HandedEntries = Box<dyn Iterator<Item = Result<Entry, StoreError>> + Send>;

#[cfg(feature = "stand-in")]
impl Handed {
    fn new(entries: impl Iterator<Item = Result<Entry, StoreError>> + Send + 'static) -> Self {
        Handed {
            entries: Mutex::new(Some(Box::new(entries))),
        }
    }

    fn next_entry(&mut self) -> Option<Result<Entry, StoreError>> {
        let entries = self
            .entries
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner);
        let next = entries.as_mut()?.next();
        if !matches!(next, Some(Ok(_))) {
            *entries = None;
        }
        next
    }
}

/// A stream of key and value pairs, pulled by the user, holding its view. Its memory stays bounded however many
/// keys it covers, and it stops reading when it is let go. After a failure it ends.
pub struct Scan {
    cursor: Cursor,
}

impl fmt::Debug for Scan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Scan").finish_non_exhaustive()
    }
}

#[cfg(feature = "stand-in")]
impl Scan {
    /// A scan that hands out what `pairs` hands out, and ends after the first failure: how another form of a store
    /// view ([`StoreView`]) answers a scan. Keeping the pairs in key order, in bounded memory, is the giver's to do.
    /// Built only with the `stand-in` feature: the stand-in is the one other form there is, and the program's scans
    /// stay the two backends' own (see the scan's third form, above).
    pub fn over(
        pairs: impl Iterator<Item = Result<(Vec<u8>, Vec<u8>), StoreError>> + Send + 'static,
    ) -> Scan {
        Scan {
            cursor: Cursor::Other(Handed::new(
                pairs.map(|pair| pair.map(|(key, value)| (key, Some(value)))),
            )),
        }
    }
}

impl Iterator for Scan {
    type Item = Result<(Vec<u8>, Vec<u8>), StoreError>;

    fn next(&mut self) -> Option<Self::Item> {
        self.cursor
            .next_entry()
            .map(|entry| entry.map(|(key, value)| (key, value.unwrap_or_default())))
    }
}

/// A stream of keys, pulled by the user, holding its view. No value is copied out. After a failure it ends.
pub struct KeyScan {
    cursor: Cursor,
}

impl fmt::Debug for KeyScan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("KeyScan").finish_non_exhaustive()
    }
}

#[cfg(feature = "stand-in")]
impl KeyScan {
    /// A key scan that hands out what `keys` hands out, and ends after the first failure: how another form of a
    /// store view ([`StoreView`]) answers a scan of keys. Built only with the `stand-in` feature, as [`Scan::over`].
    pub fn over(
        keys: impl Iterator<Item = Result<Vec<u8>, StoreError>> + Send + 'static,
    ) -> KeyScan {
        KeyScan {
            cursor: Cursor::Other(Handed::new(keys.map(|key| key.map(|key| (key, None))))),
        }
    }
}

impl Iterator for KeyScan {
    type Item = Result<Vec<u8>, StoreError>;

    fn next(&mut self) -> Option<Self::Item> {
        self.cursor
            .next_entry()
            .map(|entry| entry.map(|(key, _)| key))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // From reflow2 0.105.0 `keys.rs`'s tests of the same helper.
    #[test]
    fn next_prefix_increments_the_last_byte_and_carries_through_ff() {
        assert_eq!(next_prefix(b"g1\x00"), Some(b"g1\x01".to_vec()));
        assert_eq!(next_prefix(b"abc"), Some(b"abd".to_vec()));
        assert_eq!(next_prefix(&[b'a', 0xFF]), Some(vec![b'b']));
        assert_eq!(next_prefix(&[b'a', 0xFF, 0xFF]), Some(vec![b'b']));
        assert_eq!(next_prefix(&[0xFF, 0xFF]), None);
        assert_eq!(next_prefix(&[]), None);
    }

    #[test]
    fn a_range_between_two_keys_includes_both() {
        let (low, past) = KeyRange::between(b"b".to_vec(), b"d".to_vec()).bounds();
        assert_eq!(low, b"b");
        let past = past.expect("a range between two keys has an end");
        assert!(b"d".as_slice() < past.as_slice());
        assert!(b"d\x00".as_slice() >= past.as_slice());
    }

    #[test]
    fn key_spaces_with_an_empty_or_repeated_name_or_a_zero_prefix_are_refused() {
        let named = |name: &str| KeySpace::new(name, ReadBy::KeyOrder);
        assert!(matches!(
            Spaces::new(&[named("")]),
            Err(StoreError::BadKeySpaces { .. })
        ));
        assert!(matches!(
            Spaces::new(&[named("a"), named("a")]),
            Err(StoreError::BadKeySpaces { .. })
        ));
        assert!(matches!(
            Spaces::new(&[KeySpace::new("p", ReadBy::FixedPrefix(0))]),
            Err(StoreError::BadKeySpaces { .. })
        ));
        assert!(Spaces::new(&[named("a"), KeySpace::new("b", ReadBy::FixedPrefix(8))]).is_ok());
    }

    #[cfg(feature = "stand-in")]
    #[test]
    fn a_scan_over_another_forms_stream_hands_it_out_and_ends_after_the_first_failure() {
        let failure = || StoreError::Storage {
            message: "made up".to_string(),
        };
        let pair = |key: &str| (key.as_bytes().to_vec(), b"value".to_vec());
        let mut scan = Scan::over(
            [
                Ok(pair("a")),
                Ok(pair("b")),
                Err(failure()),
                Ok(pair("never handed out")),
            ]
            .into_iter(),
        );
        assert_eq!(scan.next(), Some(Ok(pair("a"))));
        assert_eq!(scan.next(), Some(Ok(pair("b"))));
        assert_eq!(scan.next(), Some(Err(failure())));
        assert_eq!(scan.next(), None);
        assert_eq!(scan.next(), None);

        let mut keys =
            KeyScan::over([Ok(b"a".to_vec()), Err(failure()), Ok(b"never".to_vec())].into_iter());
        assert_eq!(keys.next(), Some(Ok(b"a".to_vec())));
        assert_eq!(keys.next(), Some(Err(failure())));
        assert_eq!(keys.next(), None);
        // With no failure it reads to its end, and stays ended.
        let mut whole = KeyScan::over(std::iter::once(Ok(b"only".to_vec())));
        assert_eq!(whole.next(), Some(Ok(b"only".to_vec())));
        assert_eq!(whole.next(), None);
        assert_eq!(whole.next(), None);

        // A scan is shared across threads as it was before it could be made over another stream.
        fn shared<T: Send + Sync>() {}
        shared::<Scan>();
        shared::<KeyScan>();
    }
}
