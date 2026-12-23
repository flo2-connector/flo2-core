//! Helpers shared by the checks of `graph`'s interfaces.
//!
//! Every design in memory is opened on `store`'s stand-in (`store::stand_in::StandInStore`, with no failure asked
//! for), so `graph`'s checks run with nothing real below it (`crates/host/tests/tested_alone.rs` reads that from
//! these files; since 2026-12-23). What only the real store does with a design is in `the_real_store.rs`. A check of
//! interface 3 or 5 runs on both store backends: it is written once as `fn the_check(backend: Backend)`, and
//! `on_both_backends!(the_check)` makes the tests `the_check::in_memory`, on the stand-in, and, with `graph`'s
//! `rocksdb` feature, `the_check::on_rocksdb`, on the real store.
#![allow(dead_code, unused_imports, unused_macros)]

use std::ops::Deref;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use graph::{
    Batch, ChangeList, Design, GraphError, Identity, Link, Properties, Record, Stream, WriterFacts,
    key_spaces, props,
};
use store::OpenStore as _;
use store::stand_in::StandInStore;
#[cfg(feature = "rocksdb")]
use store::{OpenMode, Place};

/// The clock every test design reads: one microsecond more a call, from a fixed time.
fn set_test_clock(design: &Design, tick: &Arc<AtomicU64>) {
    let tick = Arc::clone(tick);
    design.set_clock(Arc::new(move || {
        let n = tick.fetch_add(1, Ordering::Relaxed);
        graph::format_stamp_time(1_796_515_200, n as u32)
    }));
}

/// A new design of this id and name on a stand-in store, and the handle that says what fails: cloned, it is the
/// same store, so the design can be opened on it again.
pub fn design_named(id: &str, name: &str) -> (Design, StandInStore) {
    let store = StandInStore::new(&key_spaces()).expect("a stand-in store");
    let new = Some(Identity::new(id, name));
    let design = Design::from_store(schema::the_schema(), store.clone(), new)
        .expect("a design on the stand-in store");
    (design, store)
}

/// A new design in memory, its clock counting up one microsecond a call from a fixed time, and its store.
pub fn design_and_store() -> (Design, StandInStore) {
    let (design, store) = design_named("0123456789abcdef", "test-design");
    set_test_clock(&design, &Arc::new(AtomicU64::new(0)));
    (design, store)
}

/// The design of [`design_and_store`], for a check that asks nothing of the store.
pub fn design() -> Design {
    design_and_store().0
}

/// Which store a check runs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    /// The in-memory store, inside `store`'s stand-in.
    Memory,
    /// RocksDB, in a folder of its own under cargo's place for integration tests' files.
    #[cfg(feature = "rocksdb")]
    RocksDb,
}

/// A design made for one check on one backend. It reads as the [`Design`] it holds; a RocksDB design's folder is
/// removed when it is let go.
pub struct TestDesign {
    design: Option<Design>,
    kept: Kept,
    tick: Arc<AtomicU64>,
}

/// Where a test design's store is kept while the design is closed.
enum Kept {
    /// In the stand-in store.
    Memory(StandInStore),
    /// In this folder, on RocksDB.
    #[cfg(feature = "rocksdb")]
    Folder(PathBuf),
}

impl Deref for TestDesign {
    type Target = Design;

    fn deref(&self) -> &Design {
        self.design.as_ref().expect("the design is held")
    }
}

impl Drop for TestDesign {
    fn drop(&mut self) {
        drop(self.design.take());
        #[cfg(feature = "rocksdb")]
        if let Kept::Folder(folder) = &self.kept {
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}

/// A folder no other test of this run uses, not there yet.
#[cfg(feature = "rocksdb")]
fn new_folder() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "graph-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    if folder.exists() {
        std::fs::remove_dir_all(&folder).expect("an old folder removed");
    }
    folder
}

impl Backend {
    /// A new design on this backend, named `test-design`, with the test clock.
    pub fn design(self) -> TestDesign {
        let (design, kept) = match self {
            Backend::Memory => {
                let (design, store) = design_named("0123456789abcdef", "test-design");
                (design, Kept::Memory(store))
            }
            #[cfg(feature = "rocksdb")]
            Backend::RocksDb => {
                let folder = new_folder();
                let design = Design::open(
                    schema::the_schema(),
                    &Place::Folder(folder.clone()),
                    OpenMode::MakeNew,
                    Some(Identity::new("0123456789abcdef", "test-design")),
                )
                .expect("a new design");
                (design, Kept::Folder(folder))
            }
        };
        let tick = Arc::new(AtomicU64::new(0));
        set_test_clock(&design, &tick);
        TestDesign {
            design: Some(design),
            kept,
            tick,
        }
    }
}

impl TestDesign {
    /// Close the design and open it again from where it is kept, as the next run of the program would: a RocksDB
    /// store is closed and opened again from its folder; the stand-in, which cannot outlive its program, is kept by
    /// the test and the design opened on it again. Answers the design and what its opening read at the store: the
    /// values it copied out and the keys a scan or a count passed over. Every other handle on the design (a view, a
    /// clone) must be let go first, and on RocksDB it is an error when one is not.
    pub fn reopen(mut self) -> (TestDesign, u64) {
        let design = self.design.take().expect("the design is held");
        let (reopened, read) = match &self.kept {
            Kept::Memory(store) => {
                drop(design);
                let before = read_at_the_store(store.stats());
                let reopened = Design::from_store(schema::the_schema(), store.clone(), None)
                    .expect("opened again");
                let read = read_at_the_store(reopened.store_stats()) - before;
                (reopened, read)
            }
            #[cfg(feature = "rocksdb")]
            Kept::Folder(folder) => {
                let store = design
                    .into_store()
                    .unwrap_or_else(|_| panic!("another handle still holds the design"));
                store.close().expect("closed");
                let reopened = Design::open(
                    schema::the_schema(),
                    &Place::Folder(folder.clone()),
                    OpenMode::OpenExisting,
                    None,
                )
                .expect("opened again");
                let read = read_at_the_store(reopened.store_stats());
                (reopened, read)
            }
        };
        set_test_clock(&reopened, &self.tick);
        self.design = Some(reopened);
        (self, read)
    }
}

/// Make each named check a module of two tests: `in_memory`, and `on_rocksdb` when `graph`'s `rocksdb` feature is
/// on. Each check is a function taking the [`Backend`].
macro_rules! on_both_backends {
    ($($check:ident),* $(,)?) => {
        $(
            mod $check {
                #[test]
                fn in_memory() {
                    super::$check(crate::common::Backend::Memory)
                }

                #[cfg(feature = "rocksdb")]
                #[test]
                fn on_rocksdb() {
                    super::$check(crate::common::Backend::RocksDb)
                }
            }
        )*
    };
}
pub(crate) use on_both_backends;

/// An ordinary batch, for nobody named.
pub fn batch(design: &Design) -> Batch {
    design
        .batch(Duration::from_secs(5), WriterFacts::nobody("a test"))
        .expect("a batch")
}

/// An ordinary batch for one contributor, said by the caller.
pub fn batch_for(design: &Design, who: &str) -> Batch {
    design
        .batch(
            Duration::from_secs(5),
            WriterFacts {
                writes_for: Some(who.to_string()),
                established: graph::Established::CallerSaid,
                acting_agent: None,
            },
        )
        .expect("a batch")
}

/// A requirement's properties.
pub fn req(name: &str) -> Properties {
    props! {"name" => name, "statement" => format!("{name} holds.")}
}

/// A capability's properties.
pub fn cap(name: &str) -> Properties {
    props! {"name" => name, "description" => format!("{name} is done.")}
}

/// Every item of a stream.
pub fn all<T>(stream: Result<Stream<'_, T>, GraphError>) -> Vec<T> {
    stream
        .expect("a stream")
        .collect::<Result<Vec<T>, GraphError>>()
        .expect("every item")
}

/// The ids of records.
pub fn ids(records: &[Record]) -> Vec<String> {
    records.iter().map(|r| r.id.clone()).collect()
}

/// Links as `TYPE from -> to`.
pub fn shown(links: &[Link]) -> Vec<String> {
    links
        .iter()
        .map(|l| format!("{} {} -> {}", l.link_type, l.from, l.to))
        .collect()
}

/// A list's entries, one line each.
pub fn entries(list: &ChangeList) -> Vec<String> {
    list.entries.iter().map(|e| format!("{e:?}")).collect()
}

/// What a step read, counted at the store: the values it copied out and the keys a scan or a count passed over.
pub fn read_at_the_store(stats: store::StoreStats) -> u64 {
    stats.values_copied_out + stats.keys_passed_over
}
