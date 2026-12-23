//! The RocksDB backend (detailed design 1, sections 3 and 6), built only with the crate's `rocksdb` feature.
//!
//! One column family per key space, plus RocksDB's own default column family, which `store` keeps for itself: the
//! format number and the commit number live there, out of every user's reach. A user's key space named `N` is the
//! column family `ks/N`, so no name a user gives can reach the reserved one.

// Provenance: carries code from reflow2 0.105.0 `crates/reflow2-core/src/foundation/store/backend.rs`: the shared
// memory budget, the per-key-space options, the open and read-only open, the batch with range deletes and the
// checkpoint. Changed as detailed design 1 says: key spaces named by the user, a commit number of the store's own,
// views on snapshots, scans as streams.

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};

use rocksdb::checkpoint::Checkpoint;
use rocksdb::properties::{CUR_SIZE_ACTIVE_MEM_TABLE, CUR_SIZE_ALL_MEM_TABLES};
use rocksdb::{
    BlockBasedOptions, Cache, ColumnFamily, ColumnFamilyDescriptor, DB,
    DBRawIteratorWithThreadMode, FlushOptions, LruCacheOptions, Options, ReadOptions,
    SliceTransform, SnapshotWithThreadMode, WriteBatch, WriteBufferManager, WriteOptions,
};

use crate::{
    Batch, CommitNumber, Counters, DEFAULT_MEMORY_LIMIT, Direction, Durability, Entry,
    FORMAT_NUMBER, Found, KeyRange, KeySpace, MAX_OPEN_FILES_PER_STORE, MemoryUse, OpenMode,
    ReadBy, Spaces, Step, StoreError, ViewTicket, commit_durability, lock, next_prefix,
};

/// Each key space's write buffer (choice C6). RocksDB's default is 64 MiB; a design's key spaces are small and
/// many stores share one budget, so a buffer that size would let one busy design take the whole budget.
const WRITE_BUFFER_PER_KEY_SPACE: usize = 4 * 1024 * 1024;

/// What a write buffer takes from the budget at a time (choice C6). RocksDB takes an eighth of the buffer's full size
/// unless told, here 512 KiB, as soon as a key space holds one small write, and keeps it until that key space is
/// written out. A design has nine key spaces, so 25 designs with a little written in each held 112 MiB of a budget of
/// 128 MiB, nearly all of it empty, and left the blocks read next to nothing: with 100 callers at once every reading of
/// a whole design read its blocks from the disk's files again, and `loop_status` took up to 15 seconds (docs/checks.md,
/// section 5).
const WRITE_BUFFER_STEP: usize = 64 * 1024;

/// The least one shard of the cache holds.
const SHARD: usize = 8 * 1024 * 1024;

/// RocksDB's default column family: the store's reserved key space.
const RESERVED: &str = "default";

/// What a user's key space name is prefixed with to make its column family's name.
const USER_PREFIX: &str = "ks/";

const FORMAT_KEY: &[u8] = b"format";
const COMMIT_KEY: &[u8] = b"commit";

// ---------------------------------------------------------------------------------------------------------------
// One memory budget for every store the process opens
// ---------------------------------------------------------------------------------------------------------------

/// ONE MEMORY BUDGET FOR EVERY STORE THIS PROCESS OPENS (reflow2, 2026-09-27). Every store shares one LRU cache,
/// and the write buffers are charged to that same cache through one write-buffer manager, so a single number
/// bounds block cache plus write buffers across all stores. Index and filter blocks live in the cache too.
struct Budget {
    cache: Cache,
    write_buffers: WriteBufferManager,
    bytes: usize,
}

impl Budget {
    fn new(bytes: usize) -> Self {
        // RocksDB cuts the cache into shards by its size, to 512 KiB each for a small one, and holds each shard to its
        // part of the limit. The write buffers are charged in pieces of 256 KiB that fall where they fall, so a shard
        // could be given more of them than its part while the others filled up: twelve stores read back under 32 MiB
        // came to 32.5. In shards of 8 MiB or more the pieces even out.
        let mut shards = LruCacheOptions::default();
        shards.set_capacity(bytes);
        shards.set_num_shard_bits((bytes / SHARD).max(1).ilog2().min(6) as i32);
        let cache = Cache::new_lru_cache_opts(&shards);
        // Write buffers may use up to half the budget before flushes are forced; their memory is charged to the
        // cache, so the whole stays one number.
        let write_buffers = WriteBufferManager::new_write_buffer_manager_with_cache(
            bytes / 2,
            false,
            cache.clone(),
        );
        Budget {
            cache,
            write_buffers,
            bytes,
        }
    }
}

static BUDGET: OnceLock<Budget> = OnceLock::new();

fn budget() -> &'static Budget {
    BUDGET.get_or_init(|| Budget::new(DEFAULT_MEMORY_LIMIT))
}

pub(crate) fn set_memory_limit(bytes: usize) -> Result<(), StoreError> {
    let mut set_now = false;
    let budget = BUDGET.get_or_init(|| {
        set_now = true;
        Budget::new(bytes)
    });
    if set_now {
        Ok(())
    } else {
        Err(StoreError::MemoryLimitFixed {
            limit: budget.bytes,
        })
    }
}

pub(crate) fn memory_in_use() -> MemoryUse {
    // Asking fixes nothing: before the first open the limit can still be set.
    match BUDGET.get() {
        Some(budget) => MemoryUse {
            in_use: budget.cache.get_usage(),
            limit: budget.bytes,
        },
        None => MemoryUse {
            in_use: 0,
            limit: DEFAULT_MEMORY_LIMIT,
        },
    }
}

/// The stores open for writing in this process: whose write buffers can be written out to make room.
static OPEN_FOR_WRITING: Mutex<Vec<OpenForWriting>> = Mutex::new(Vec::new());

struct OpenForWriting {
    number: u64,
    db: Weak<DB>,
    column_families: Arc<[String]>,
}

/// A store's place among those open for writing, given up when the store is closed or dropped. Giving it up waits for
/// whoever is making room, which holds a store open while it writes it out: so a store closed is let go, and its folder
/// can be opened again at once.
struct Listed(u64);

impl Listed {
    fn new(db: &Arc<DB>, column_families: &Arc<[String]>) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        lock(&OPEN_FOR_WRITING).push(OpenForWriting {
            number,
            db: Arc::downgrade(db),
            column_families: Arc::clone(column_families),
        });
        Self(number)
    }
}

impl Drop for Listed {
    fn drop(&mut self) {
        lock(&OPEN_FOR_WRITING).retain(|open| open.number != self.0);
    }
}

/// Keep the write buffers of every open store within their share of the budget, asked before each commit.
///
/// RocksDB asks for a flush when they pass seven eighths of it, but only of one key space of the store that is being
/// written to. What the others hold stays, so with many designs open the one being written to was written out again
/// and again, a few kilobytes at a time, and the whole went over its share all the same (33.7 MB of 16, twelve stores
/// written in turn). So here the stores that hold the most are written out, whichever they are: from three quarters
/// of the share in the background, and over it while the commit waits. What cannot be written out now, as when a view
/// still reads it, is left: a commit waits for each store once and no longer.
fn make_room() {
    let buffers = &budget().write_buffers;
    let share = buffers.get_buffer_size();
    let early = share / 4 * 3;
    if buffers.get_usage() <= early {
        return;
    }
    // One at a time: a second commit finds the room the first has made.
    let open = lock(&OPEN_FOR_WRITING);
    let of = |db: &DB, names: &[String], what: &rocksdb::properties::PropName| -> usize {
        std::iter::once(RESERVED)
            .chain(names.iter().map(String::as_str))
            .filter_map(|name| {
                let cf = db.cf_handle(name)?;
                db.property_int_value_cf(cf, what).ok()?
            })
            .sum::<u64>() as usize
    };
    let mut stores: Vec<_> = open
        .iter()
        .filter_map(|store| {
            let db = store.db.upgrade()?;
            let names = &store.column_families;
            let all = of(&db, names, CUR_SIZE_ALL_MEM_TABLES);
            let still_filling = of(&db, names, CUR_SIZE_ACTIVE_MEM_TABLE);
            Some((all, all.saturating_sub(still_filling), db, names))
        })
        .collect();
    stores.sort_by_key(|(all, ..)| std::cmp::Reverse(*all));
    // What is being written out already will be let go without being asked for again.
    let mut leaving: usize = stores.iter().map(|(_, leaving, ..)| leaving).sum();
    for (all, already, db, names) in &stores {
        let used = buffers.get_usage();
        let wait = used > share;
        if !wait && used.saturating_sub(leaving) <= early {
            return;
        }
        let mut how = FlushOptions::default();
        how.set_wait(wait);
        for name in std::iter::once(RESERVED).chain(names.iter().map(String::as_str)) {
            if let Some(cf) = db.cf_handle(name) {
                // A disk that fails here fails the commit that follows, which says so.
                let _ = db.flush_cf_opt(cf, &how);
            }
        }
        leaving += all - already;
    }
}

/// A key space's options, all drawing on the one budget, tuned by how it is read (choice C5). `None` is the
/// reserved key space, read by whole key.
fn options_for(read_by: Option<ReadBy>) -> Options {
    let budget = budget();
    let mut options = Options::default();
    options.set_write_buffer_size(WRITE_BUFFER_PER_KEY_SPACE);
    options.set_arena_block_size(WRITE_BUFFER_STEP);
    let mut table = BlockBasedOptions::default();
    table.set_block_cache(&budget.cache);
    table.set_cache_index_and_filter_blocks(true);
    match read_by.unwrap_or(ReadBy::WholeKey) {
        ReadBy::WholeKey => table.set_bloom_filter(10.0, false),
        ReadBy::FixedPrefix(length) => {
            // The filter holds each key's prefix and, since it is also read by whole key, the whole key.
            options.set_prefix_extractor(SliceTransform::create_fixed_prefix(length));
            table.set_bloom_filter(10.0, false);
            table.set_whole_key_filtering(true);
        }
        ReadBy::KeyOrder => {}
    }
    options.set_block_based_table_factory(&table);
    options
}

fn column_family(space: &KeySpace) -> String {
    format!("{USER_PREFIX}{}", space.name())
}

fn storage(error: impl std::fmt::Display) -> StoreError {
    StoreError::Storage {
        message: error.to_string(),
    }
}

/// An open's failure: RocksDB's lock file refusing it is "held by another process"; anything else is RocksDB's own
/// message.
fn open_failure(error: rocksdb::Error, place: &str) -> StoreError {
    let message = error.into_string();
    // Another process: "While lock file: <folder>/LOCK: Resource temporarily unavailable". This process: "lock
    // hold by current process ... <folder>/LOCK: No locks available".
    if message.contains("/LOCK:") || message.contains("lock hold by current process") {
        StoreError::HeldByAnotherProcess {
            place: place.to_string(),
        }
    } else {
        StoreError::Storage { message }
    }
}

fn decode_number(bytes: &[u8], what: &str) -> Result<u64, StoreError> {
    <[u8; 8]>::try_from(bytes)
        .map(u64::from_be_bytes)
        .map_err(|_| StoreError::Storage {
            message: format!("the store's {what} is {} bytes long, not 8", bytes.len()),
        })
}

/// The format number of an opened RocksDB: none when this program did not make it, and a refusal when it is later
/// than the one known here.
fn known_format(db: &DB) -> Result<Option<u64>, StoreError> {
    let Some(bytes) = db.get(FORMAT_KEY).map_err(storage)? else {
        return Ok(None);
    };
    let format = decode_number(&bytes, "format number")?;
    if format > FORMAT_NUMBER {
        return Err(StoreError::FormatTooNew {
            found: format,
            known: FORMAT_NUMBER,
        });
    }
    Ok(Some(format))
}

// ---------------------------------------------------------------------------------------------------------------
// The store
// ---------------------------------------------------------------------------------------------------------------

pub(crate) struct RocksStore {
    // Declared first, so it is given up before the database is let go.
    _listed: Option<Listed>,
    db: Arc<DB>,
    read_only: bool,
    /// Each key space's column family, by the key space's index.
    column_families: Arc<[String]>,
    last: AtomicU64,
    /// One commit at a time (rule 3), held from the new number to the write (section 3, "Commit").
    commit_lock: Mutex<()>,
}

impl RocksStore {
    pub(crate) fn open(folder: &Path, spaces: &Spaces, mode: OpenMode) -> Result<Self, StoreError> {
        let place = folder.display().to_string();
        let mismatch = |found: Found| StoreError::PlaceMismatch {
            place: place.clone(),
            asked: mode.words(),
            found,
        };
        let holds_store = folder.join("CURRENT").is_file();
        match (mode, holds_store) {
            (OpenMode::MakeNew, true) => return Err(mismatch(Found::AStore)),
            (OpenMode::OpenExisting | OpenMode::ReadOnly, false) => {
                return Err(mismatch(Found::NoStore));
            }
            _ => {}
        }

        let wanted: Vec<String> = spaces.list().iter().map(column_family).collect();
        let existing = if holds_store {
            DB::list_cf(&Options::default(), folder).map_err(|e| open_failure(e, &place))?
        } else {
            Vec::new()
        };
        if mode == OpenMode::ReadOnly {
            // A read-only open cannot add a key space the store lacks (one a later `graph` names, say): that is a
            // place that is not what the open asked for, not an empty key space (interface 1, section 5).
            if let Some((space, _)) = spaces
                .list()
                .iter()
                .zip(&wanted)
                .find(|(_, cf)| !existing.contains(cf))
            {
                return Err(mismatch(Found::NoSuchKeySpace(space.name().to_string())));
            }
        }

        // Opening for writing changes a folder's files and adds the key spaces it lacks, so the format number is first
        // read without writing: the folder may be another program's, or a later version's, and those are refused as they
        // were. Until 2026-12-22 the format number was read only after the opening, and reflow2 could not open its own
        // design again. A folder that does not read so is left for the opening below to answer (another process may hold
        // it), unless that would add key spaces to it.
        if mode == OpenMode::OpenExisting {
            match DB::open_for_read_only(&Options::default(), folder, false) {
                Ok(only_read) => {
                    if known_format(&only_read)?.is_none() {
                        return Err(mismatch(Found::NotAStore));
                    }
                }
                Err(e) if wanted.iter().any(|cf| !existing.contains(cf)) => {
                    return Err(open_failure(e, &place));
                }
                Err(_) => {}
            }
        }

        // RocksDB opens every column family a store has or refuses: one this open does not name is opened too, and
        // left alone.
        let mut descriptors = vec![ColumnFamilyDescriptor::new(RESERVED, options_for(None))];
        for (space, cf) in spaces.list().iter().zip(&wanted) {
            descriptors.push(ColumnFamilyDescriptor::new(
                cf,
                options_for(Some(space.read_by())),
            ));
        }
        for cf in existing
            .iter()
            .filter(|cf| cf.as_str() != RESERVED && !wanted.contains(cf))
        {
            descriptors.push(ColumnFamilyDescriptor::new(
                cf,
                options_for(Some(ReadBy::KeyOrder)),
            ));
        }

        let budget = budget();
        let mut options = Options::default();
        options.set_write_buffer_manager(&budget.write_buffers);
        options.set_max_open_files(MAX_OPEN_FILES_PER_STORE);
        let opened = match mode {
            OpenMode::MakeNew => {
                std::fs::create_dir_all(folder).map_err(storage)?;
                options.create_if_missing(true);
                options.set_error_if_exists(true);
                options.create_missing_column_families(true);
                DB::open_cf_descriptors(&options, folder, descriptors)
            }
            OpenMode::OpenExisting => {
                options.create_missing_column_families(true);
                DB::open_cf_descriptors(&options, folder, descriptors)
            }
            OpenMode::ReadOnly => {
                DB::open_cf_descriptors_read_only(&options, folder, descriptors, false)
            }
        };
        let db = opened.map_err(|e| open_failure(e, &place))?;

        // The format number first: a store made by a later format is refused before anything else is read.
        let last = match known_format(&db)? {
            None if mode == OpenMode::MakeNew => {
                let mut first = WriteBatch::default();
                first.put(FORMAT_KEY, FORMAT_NUMBER.to_be_bytes());
                first.put(COMMIT_KEY, CommitNumber::ZERO.get().to_be_bytes());
                let mut synced = WriteOptions::default();
                synced.set_sync(true);
                db.write_opt(first, &synced).map_err(storage)?;
                CommitNumber::ZERO.get()
            }
            None => return Err(mismatch(Found::NotAStore)),
            Some(_) => {
                let commit =
                    db.get(COMMIT_KEY)
                        .map_err(storage)?
                        .ok_or_else(|| StoreError::Storage {
                            message: "the store has a format number and no commit number"
                                .to_string(),
                        })?;
                decode_number(&commit, "commit number")?
            }
        };

        let (db, column_families) = (Arc::new(db), Arc::from(wanted));
        Ok(RocksStore {
            _listed: (mode != OpenMode::ReadOnly).then(|| Listed::new(&db, &column_families)),
            db,
            read_only: mode == OpenMode::ReadOnly,
            column_families,
            last: AtomicU64::new(last),
            commit_lock: Mutex::new(()),
        })
    }

    pub(crate) fn is_read_only(&self) -> bool {
        self.read_only
    }

    pub(crate) fn last_commit_number(&self) -> CommitNumber {
        CommitNumber::from_u64(self.last.load(Ordering::Acquire))
    }

    fn handle(&self, space: usize) -> Result<&ColumnFamily, StoreError> {
        handle(&self.db, &self.column_families[space])
    }

    /// A view: a snapshot, held together with the database it reads, and the commit number read through it.
    pub(crate) fn view(
        &self,
        spaces: Arc<Spaces>,
        counters: Arc<Counters>,
        ticket: ViewTicket,
    ) -> Result<RocksView, StoreError> {
        let snapshot = SnapshotCell::new(Arc::clone(&self.db), |db| db.snapshot());
        let commit = match snapshot
            .borrow_dependent()
            .get(COMMIT_KEY)
            .map_err(storage)?
        {
            Some(bytes) => CommitNumber::from_u64(decode_number(&bytes, "commit number")?),
            None => {
                return Err(StoreError::Storage {
                    message: "the store has no commit number".to_string(),
                });
            }
        };
        Ok(RocksView {
            snapshot,
            commit,
            spaces,
            column_families: Arc::clone(&self.column_families),
            counters,
            _ticket: ticket,
        })
    }

    /// Steps 1 to 5 of section 3, "Commit": one RocksDB write batch, in the order given, with the new commit number
    /// in the same batch, written with the write-ahead log on.
    pub(crate) fn commit(
        &self,
        batch: &Batch,
        spaces: &[usize],
    ) -> Result<CommitNumber, StoreError> {
        make_room();
        let _one_at_a_time = lock(&self.commit_lock);
        let next = self.last_commit_number().next();
        let mut write = WriteBatch::default();
        for (at, (step, &space)) in batch.steps.iter().zip(spaces).enumerate() {
            let cf = self.handle(space)?;
            match step {
                Step::Put { key, value, .. } => write.put_cf(cf, key, value),
                Step::Delete { key, .. } => write.delete_cf(cf, key),
                // One range delete (choice C4). Its tombstone takes a later sequence number than every earlier
                // step of the write batch, so it also removes what the batch put there before it, and nothing put
                // after it.
                Step::DeletePrefix { prefix, .. } => match next_prefix(prefix) {
                    Some(end) => write.delete_range_cf(cf, prefix, &end),
                    None => self.delete_from(
                        &mut write,
                        cf,
                        prefix,
                        &batch.steps[..at],
                        &spaces[..at],
                        space,
                    )?,
                },
            }
        }
        write.put(COMMIT_KEY, next.get().to_be_bytes());
        let mut options = WriteOptions::default();
        options.set_sync(commit_durability() == Durability::ForcedOntoDisk);
        self.db.write_opt(write, &options).map_err(storage)?;
        self.last.store(next.get(), Ordering::Release);
        Ok(next)
    }

    /// "Delete every key under this prefix" for a prefix with no key past it (empty, or all `0xFF` bytes). Every
    /// key at or after such a prefix starts with it, so the step deletes every key from the prefix on: one range
    /// delete up to the prefix followed by one more `0xFF`, then each key at or after that bound one by one, both
    /// those in the store now (read under the commit lock, so they are the keys the batch applies to) and those an
    /// earlier step of this batch put.
    fn delete_from(
        &self,
        write: &mut WriteBatch,
        cf: &ColumnFamily,
        prefix: &[u8],
        earlier: &[Step],
        earlier_spaces: &[usize],
        space: usize,
    ) -> Result<(), StoreError> {
        let mut bound = prefix.to_vec();
        bound.push(0xFF);
        write.delete_range_cf(cf, prefix, bound.as_slice());
        let mut options = ReadOptions::default();
        options.set_total_order_seek(true);
        options.set_iterate_lower_bound(bound.clone());
        let mut keys = self.db.raw_iterator_cf_opt(cf, options);
        keys.seek(&bound);
        while let Some(key) = keys.key() {
            write.delete_cf(cf, key);
            keys.next();
        }
        keys.status().map_err(storage)?;
        for (step, &at) in earlier.iter().zip(earlier_spaces) {
            if let Step::Put { key, .. } = step
                && at == space
                && key.as_slice() >= bound.as_slice()
            {
                write.delete_cf(cf, key);
            }
        }
        Ok(())
    }

    /// Flush and let go: everything committed is on disk, and nothing is owed at the next open. A view still held
    /// keeps the database open until it is let go.
    pub(crate) fn close(self) -> Result<(), StoreError> {
        if !self.read_only {
            let _one_at_a_time = lock(&self.commit_lock);
            self.db.flush_wal(true).map_err(storage)?;
            for name in
                std::iter::once(RESERVED).chain(self.column_families.iter().map(String::as_str))
            {
                self.db.flush_cf(handle(&self.db, name)?).map_err(storage)?;
            }
        }
        Ok(())
    }

    /// A RocksDB checkpoint into an empty or absent folder, taken under the commit lock so the number answered is
    /// the one the copy holds. A store opened for reading only has its write-ahead log copied too, and the number
    /// read back from the copy ([`Self::with_its_log`]).
    pub(crate) fn copy_while_open(&self, into: &Path) -> Result<CommitNumber, StoreError> {
        if into.exists() {
            let empty = std::fs::read_dir(into).map_err(storage)?.next().is_none();
            if !empty {
                return Err(StoreError::PlaceMismatch {
                    place: into.display().to_string(),
                    asked: "copy while open into an empty place",
                    found: Found::NotEmpty,
                });
            }
            // RocksDB makes the folder itself, and refuses one that is there.
            std::fs::remove_dir(into).map_err(storage)?;
        }
        let _one_at_a_time = lock(&self.commit_lock);
        Checkpoint::new(&*self.db)
            .and_then(|checkpoint| checkpoint.create_checkpoint(into))
            .map_err(storage)?;
        if !self.read_only {
            return Ok(self.last_commit_number());
        }
        self.with_its_log(into).inspect_err(|_| {
            // Not left to read as a whole copy: the checkpoint has already been given its name.
            let _ = std::fs::remove_dir_all(into);
        })
    }

    /// The rest of a copy of a store opened for reading only: its write-ahead log. RocksDB writes what is only in
    /// the log to a table before a checkpoint, which a store opened for reading only cannot, and it leaves the log
    /// out of such a checkpoint without saying so (found 2026-12-22): a store whose program was killed would be
    /// copied without its last commits. The log is copied beside the tables, and replayed when the copy is opened.
    /// The number answered is the one the copy itself holds. Nothing keeps another program from writing to a store
    /// this one opened for reading only, so a copy that holds less than was read here is refused.
    fn with_its_log(&self, into: &Path) -> Result<CommitNumber, StoreError> {
        for file in std::fs::read_dir(self.db.path()).map_err(storage)? {
            let file = file.map_err(storage)?;
            if file.path().extension().is_some_and(|e| e == "log") {
                let copy = into.join(file.file_name());
                std::fs::copy(file.path(), &copy).map_err(storage)?;
                std::fs::File::open(&copy)
                    .and_then(|f| f.sync_all())
                    .map_err(storage)?;
            }
        }
        let copy = DB::open_for_read_only(&Options::default(), into, false).map_err(storage)?;
        let commit = copy
            .get(COMMIT_KEY)
            .map_err(storage)?
            .ok_or_else(|| storage("the copy has no commit number"))?;
        let held = CommitNumber::from_u64(decode_number(&commit, "commit number")?);
        if held < self.last_commit_number() {
            return Err(storage(
                "another program wrote to the store while it was being copied, and the copy lacks commits this one \
                 had read",
            ));
        }
        Ok(held)
    }

    /// Push every key space to table files and compact it, so a test reads through compacted files.
    #[cfg(test)]
    fn flush_and_compact(&self) {
        for name in std::iter::once(RESERVED).chain(self.column_families.iter().map(String::as_str))
        {
            let cf = handle(&self.db, name).expect("an opened column family");
            self.db.flush_cf(cf).expect("flush");
            self.db.compact_range_cf(cf, None::<&[u8]>, None::<&[u8]>);
        }
    }
}

fn handle<'d>(db: &'d DB, column_family: &str) -> Result<&'d ColumnFamily, StoreError> {
    db.cf_handle(column_family)
        .ok_or_else(|| StoreError::Storage {
            message: format!("the store has no column family `{column_family}`"),
        })
}

// ---------------------------------------------------------------------------------------------------------------
// Views and scans
// ---------------------------------------------------------------------------------------------------------------

type Snapshot<'db> = SnapshotWithThreadMode<'db, DB>;

// The crate ties a snapshot's lifetime to the database it came from. A view that can go to any thread and be
// held as long as wanted keeps the two together in one owned value.
//
// The view keeps the database and its snapshot together in one owned value through `self_cell`, a small, widely
// used crate whose own `unsafe` code keeps an owner and a value borrowing from it together: the workspace forbids
// unsafe code, and none is written here (detailed design 1, section 3, "Take a view"). The test the design asks for
// (a view outlives every handle the caller had) is in `tests/check_interface.rs`.
self_cell::self_cell!(
    struct SnapshotCell {
        owner: Arc<DB>,
        #[covariant]
        dependent: Snapshot,
    }
);

pub(crate) struct RocksView {
    // Declared first, so the snapshot is let go before anything else the view holds.
    snapshot: SnapshotCell,
    commit: CommitNumber,
    spaces: Arc<Spaces>,
    column_families: Arc<[String]>,
    counters: Arc<Counters>,
    _ticket: ViewTicket,
}

impl RocksView {
    pub(crate) fn commit_number(&self) -> CommitNumber {
        self.commit
    }

    fn handle(&self, space: usize) -> Result<&ColumnFamily, StoreError> {
        handle(self.snapshot.borrow_owner(), &self.column_families[space])
    }

    pub(crate) fn get(&self, key_space: &str, key: &[u8]) -> Result<Option<Vec<u8>>, StoreError> {
        let cf = self.handle(self.spaces.index(key_space)?)?;
        let value = self
            .snapshot
            .borrow_dependent()
            .get_pinned_cf_opt(cf, key, ReadOptions::default())
            .map_err(storage)?
            .map(|pinned| pinned.to_vec());
        self.counters.copied(u64::from(value.is_some()));
        Ok(value)
    }

    /// Many keys in one call: RocksDB's batched multi-get, through the view's snapshot (choice C7).
    pub(crate) fn get_many<K: AsRef<[u8]>>(
        &self,
        key_space: &str,
        keys: &[K],
    ) -> Result<Vec<Option<Vec<u8>>>, StoreError> {
        let cf = self.handle(self.spaces.index(key_space)?)?;
        let mut options = ReadOptions::default();
        options.set_snapshot(self.snapshot.borrow_dependent());
        let answers =
            self.snapshot
                .borrow_owner()
                .batched_multi_get_cf_opt(cf, keys.iter(), false, &options);
        let mut values = Vec::with_capacity(keys.len());
        for answer in answers {
            values.push(answer.map_err(storage)?.map(|pinned| pinned.to_vec()));
        }
        self.counters
            .copied(values.iter().filter(|value| value.is_some()).count() as u64);
        Ok(values)
    }

    /// Keys only: the iterator's values are never touched, so none is copied out.
    pub(crate) fn count(&self, key_space: &str, prefix: &[u8]) -> Result<u64, StoreError> {
        let space = self.spaces.index(key_space)?;
        let options = read_options(
            &self.spaces.list()[space],
            &KeyRange::prefix(prefix),
            Direction::Forwards,
        );
        let mut keys = self
            .snapshot
            .borrow_dependent()
            .raw_iterator_cf_opt(self.handle(space)?, options);
        keys.seek_to_first();
        let mut count = 0;
        while keys.valid() {
            count += 1;
            keys.next();
        }
        keys.status().map_err(storage)?;
        self.counters.passed(count);
        Ok(count)
    }
}

/// The read options of a scan: bounded by the range, read through RocksDB's prefix filter when the key space is
/// read by a fixed prefix that the scan's prefix covers and the scan goes forwards; in total order otherwise.
fn read_options(space: &KeySpace, range: &KeyRange, direction: Direction) -> ReadOptions {
    let (low, past) = range.bounds();
    let mut options = ReadOptions::default();
    let by_prefix = matches!(
        (space.read_by(), range, direction),
        (ReadBy::FixedPrefix(length), KeyRange::Prefix(prefix), Direction::Forwards) if prefix.len() >= length
    );
    if by_prefix {
        options.set_prefix_same_as_start(true);
    } else {
        options.set_total_order_seek(true);
    }
    options.set_iterate_lower_bound(low);
    if let Some(past) = past {
        options.set_iterate_upper_bound(past);
    }
    options
}

type RawIterator<'view> = DBRawIteratorWithThreadMode<'view, DB>;

// A scan holds its view and one RocksDB iterator reading through the view's snapshot, pulled as the user asks.
self_cell::self_cell!(
    struct IteratorCell {
        owner: Arc<RocksView>,
        #[covariant]
        dependent: RawIterator,
    }
);

pub(crate) struct RocksCursor {
    iterator: IteratorCell,
    direction: Direction,
    with_values: bool,
    done: bool,
}

impl RocksCursor {
    pub(crate) fn new(
        view: Arc<RocksView>,
        key_space: &str,
        range: &KeyRange,
        direction: Direction,
        with_values: bool,
    ) -> Result<Self, StoreError> {
        let space = view.spaces.index(key_space)?;
        let options = read_options(&view.spaces.list()[space], range, direction);
        let iterator = IteratorCell::try_new::<StoreError>(view, |view| {
            let mut iterator = view
                .snapshot
                .borrow_dependent()
                .raw_iterator_cf_opt(view.handle(space)?, options);
            match direction {
                Direction::Forwards => iterator.seek_to_first(),
                Direction::Backwards => iterator.seek_to_last(),
            }
            Ok(iterator)
        })?;
        Ok(RocksCursor {
            iterator,
            direction,
            with_values,
            done: false,
        })
    }

    pub(crate) fn next_entry(&mut self) -> Option<Result<Entry, StoreError>> {
        if self.done {
            return None;
        }
        let (direction, with_values) = (self.direction, self.with_values);
        let found = self.iterator.with_dependent_mut(|_, iterator| {
            let Some(key) = iterator.key().map(<[u8]>::to_vec) else {
                // Not valid: the end of the range, or a failure.
                return iterator.status().err().map(|e| Err(storage(e)));
            };
            let value = if with_values {
                iterator.value().map(<[u8]>::to_vec)
            } else {
                None
            };
            match direction {
                Direction::Forwards => iterator.next(),
                Direction::Backwards => iterator.prev(),
            }
            Some(Ok((key, value)))
        });
        match &found {
            Some(Ok((_, value))) => {
                let counters = &self.iterator.borrow_owner().counters;
                counters.passed(1);
                if value.is_some() {
                    counters.copied(1);
                }
            }
            None | Some(Err(_)) => self.done = true,
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Backend, Place, Store};

    fn rocks(store: &Store) -> &RocksStore {
        match &store.backend {
            Backend::Rocks(rocks) => rocks,
            Backend::Memory(_) => panic!("a RocksDB store"),
        }
    }

    fn key(prefix: &str, i: usize) -> Vec<u8> {
        format!("{prefix}{i:05}").into_bytes()
    }

    /// Choice C4: one range delete is kept only if a view held across it still reads the old values, under the
    /// RocksDB version used. Run through table files and a compaction, which is where a range tombstone and an
    /// older snapshot meet, for each way a key space is read.
    #[test]
    fn a_view_held_across_a_range_delete_still_reads_the_old_values() {
        for read_by in [ReadBy::KeyOrder, ReadBy::FixedPrefix(4), ReadBy::WholeKey] {
            let folder = tempfile::tempdir().expect("a temporary folder");
            let spaces = [KeySpace::new("s", read_by)];
            let store = Store::open(
                &Place::Folder(folder.path().join("store")),
                &spaces,
                OpenMode::MakeNew,
            )
            .expect("a new store");
            let mut first = Batch::new();
            for i in 0..1000 {
                first.put("s", key("aaaa", i), format!("old {i}"));
                first.put("s", key("bbbb", i), format!("keep {i}"));
            }
            store.commit(first).expect("the first commit");
            rocks(&store).flush_and_compact();

            let before = store.view().expect("a view");
            let mut delete = Batch::new();
            delete.delete_prefix("s", "aaaa");
            store.commit(delete).expect("the range delete");
            rocks(&store).flush_and_compact();
            let mut again = Batch::new();
            again.put("s", key("aaaa", 7), "new 7");
            store.commit(again).expect("a put after it");
            rocks(&store).flush_and_compact();

            assert_eq!(before.count("s", b"aaaa").unwrap(), 1000, "{read_by:?}");
            assert_eq!(
                before.get("s", &key("aaaa", 7)).unwrap(),
                Some(b"old 7".to_vec()),
                "{read_by:?}"
            );
            assert_eq!(
                before.get("s", &key("aaaa", 999)).unwrap(),
                Some(b"old 999".to_vec()),
                "{read_by:?}"
            );
            let many = before
                .get_many("s", &[key("aaaa", 0), key("aaaa", 500)])
                .unwrap();
            assert_eq!(
                many,
                vec![Some(b"old 0".to_vec()), Some(b"old 500".to_vec())],
                "{read_by:?}"
            );
            for direction in [Direction::Forwards, Direction::Backwards] {
                let pairs: Vec<_> = before
                    .scan("s", KeyRange::prefix("aaaa"), direction)
                    .unwrap()
                    .collect::<Result<_, _>>()
                    .unwrap();
                assert_eq!(pairs.len(), 1000, "{read_by:?} {direction:?}");
                assert!(
                    pairs.iter().all(|(_, value)| value.starts_with(b"old ")),
                    "{read_by:?} {direction:?}"
                );
            }

            let after = store.view().expect("a view");
            assert_eq!(after.count("s", b"aaaa").unwrap(), 1, "{read_by:?}");
            assert_eq!(
                after.get("s", &key("aaaa", 7)).unwrap(),
                Some(b"new 7".to_vec()),
                "{read_by:?}"
            );
            assert_eq!(
                after.get("s", &key("aaaa", 8)).unwrap(),
                None,
                "{read_by:?}"
            );
            assert_eq!(after.count("s", b"bbbb").unwrap(), 1000, "{read_by:?}");
        }
    }

    /// A store made by a later format is refused before anything else is read: here its commit number cannot be
    /// read at all, and the refusal still names the format. It lacks no key space, and is left byte for byte as it was:
    /// until 2026-12-22 only a folder that lacked one was read before it was opened for writing, which changes files.
    #[test]
    fn a_store_made_by_a_later_format_is_refused_before_anything_is_read() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let place = folder.path().join("store");
        let spaces = [KeySpace::new("s", ReadBy::KeyOrder)];
        Store::open(&Place::Folder(place.clone()), &spaces, OpenMode::MakeNew)
            .expect("a new store")
            .close()
            .expect("closed");
        {
            let families = DB::list_cf(&Options::default(), &place).expect("its column families");
            let db = DB::open_cf(&Options::default(), &place, families).expect("opened by hand");
            db.put(FORMAT_KEY, (FORMAT_NUMBER + 1).to_be_bytes())
                .expect("a later format");
            db.put(COMMIT_KEY, b"bad")
                .expect("an unreadable commit number");
        }
        let before = files(&place);
        for mode in [OpenMode::OpenExisting, OpenMode::ReadOnly] {
            let refused =
                Store::open(&Place::Folder(place.clone()), &spaces, mode).expect_err("refused");
            assert_eq!(
                refused,
                StoreError::FormatTooNew {
                    found: FORMAT_NUMBER + 1,
                    known: FORMAT_NUMBER
                },
                "{mode:?}"
            );
            assert!(files(&place) == before, "{mode:?} changed a file of it");
        }
    }

    /// A folder RocksDB made but this program did not (it has no format number) is not a store to open.
    #[test]
    fn a_rocksdb_folder_with_no_format_number_is_not_a_store() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let place = folder.path().join("other");
        {
            let mut options = Options::default();
            options.create_if_missing(true);
            DB::open(&options, &place).expect("a plain RocksDB");
        }
        let refused =
            Store::open(&Place::Folder(place), &[], OpenMode::OpenExisting).expect_err("refused");
        assert!(
            matches!(
                refused,
                StoreError::PlaceMismatch {
                    found: Found::NotAStore,
                    ..
                }
            ),
            "{refused:?}"
        );
    }

    /// Every file of a folder, with its bytes.
    fn files(folder: &Path) -> std::collections::BTreeMap<std::path::PathBuf, Vec<u8>> {
        std::fs::read_dir(folder)
            .expect("the folder")
            .map(|entry| entry.expect("an entry").path())
            .map(|path| {
                let bytes = std::fs::read(&path).expect("a file");
                (path, bytes)
            })
            .collect()
    }

    /// Another program's RocksDB, with column families of its own as reflow2's store has, is refused and left byte
    /// for byte as it was, so the program that made it opens it again. Opening adds the key spaces a store lacks, and
    /// until 2026-12-22 it added them before it read the format number: refused, the folder held eight column
    /// families its own program does not know, and RocksDB opens a folder only when every one is named.
    #[test]
    fn another_programs_store_is_refused_and_left_byte_for_byte_as_it_was() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let place = folder.path().join("theirs");
        let theirs = ["default", "nodes", "edges"];
        {
            let mut options = Options::default();
            options.create_if_missing(true);
            options.create_missing_column_families(true);
            let db = DB::open_cf(&options, &place, theirs).expect("their store");
            db.put_cf(db.cf_handle("nodes").expect("theirs"), b"k", b"v")
                .expect("their record");
        }
        let before = files(&place);
        let spaces = [KeySpace::new("s", ReadBy::KeyOrder)];
        let refused = Store::open(
            &Place::Folder(place.clone()),
            &spaces,
            OpenMode::OpenExisting,
        )
        .expect_err("refused");
        assert!(
            matches!(
                refused,
                StoreError::PlaceMismatch {
                    found: Found::NotAStore,
                    ..
                }
            ),
            "{refused:?}"
        );
        assert!(files(&place) == before, "a file of theirs changed");
        let db =
            DB::open_cf(&Options::default(), &place, theirs).expect("their program opens it again");
        assert_eq!(
            db.get_cf(db.cf_handle("nodes").expect("theirs"), b"k")
                .expect("read"),
            Some(b"v".to_vec())
        );
    }

    /// A store of a later format, which lacks a key space this version names, is refused and gains none; one of this
    /// format gains it, as before.
    #[test]
    fn a_key_space_is_added_only_to_a_store_this_version_knows() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let place = folder.path().join("store");
        let first = [KeySpace::new("s", ReadBy::KeyOrder)];
        let both = [
            KeySpace::new("s", ReadBy::KeyOrder),
            KeySpace::new("t", ReadBy::KeyOrder),
        ];
        let open =
            |spaces: &[KeySpace], mode| Store::open(&Place::Folder(place.clone()), spaces, mode);
        open(&first, OpenMode::MakeNew)
            .expect("a new store")
            .close()
            .expect("closed");
        let format = |number: u64| {
            let families = DB::list_cf(&Options::default(), &place).expect("its column families");
            let db = DB::open_cf(&Options::default(), &place, families).expect("opened by hand");
            db.put(FORMAT_KEY, number.to_be_bytes()).expect("a format");
        };
        format(FORMAT_NUMBER + 1);
        let before = files(&place);
        let refused = open(&both, OpenMode::OpenExisting).expect_err("refused");
        assert_eq!(
            refused,
            StoreError::FormatTooNew {
                found: FORMAT_NUMBER + 1,
                known: FORMAT_NUMBER
            }
        );
        assert!(files(&place) == before, "a file of the later store changed");
        format(FORMAT_NUMBER);
        open(&both, OpenMode::OpenExisting)
            .expect("a store of this format gains the key space")
            .close()
            .expect("closed");
        assert_eq!(
            DB::list_cf(&Options::default(), &place)
                .expect("its column families")
                .len(),
            3
        );
    }
}
