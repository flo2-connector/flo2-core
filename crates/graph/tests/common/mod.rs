//! Helpers shared by the checks of `graph`'s interfaces.
//!
//! `design()` makes a design in memory (`store`'s `Place::Memory`). A check of interface 3 or 5 runs on both store
//! backends: it is written once as `fn the_check(backend: Backend)`, and `on_both_backends!(the_check)` makes the
//! tests `the_check::in_memory` and, with `graph`'s `rocksdb` feature, `the_check::on_rocksdb`.
#![allow(dead_code, unused_imports, unused_macros)]

use std::ops::Deref;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use graph::{
    Batch, ChangeList, Design, GraphError, Identity, Link, Properties, Record, Stream, WriterFacts,
    props,
};
use store::{OpenMode, Place};

/// The clock every test design reads: one microsecond more a call, from a fixed time.
fn set_test_clock(design: &Design, tick: &Arc<AtomicU64>) {
    let tick = Arc::clone(tick);
    design.set_clock(Arc::new(move || {
        let n = tick.fetch_add(1, Ordering::Relaxed);
        graph::format_stamp_time(1_796_515_200, n as u32)
    }));
}

/// A new in-memory design, its clock counting up one microsecond a call from a fixed time.
pub fn design() -> Design {
    let design = Design::in_memory(schema::the_schema(), "0123456789abcdef", "test-design")
        .expect("a new design");
    set_test_clock(&design, &Arc::new(AtomicU64::new(0)));
    design
}

/// Which store a check runs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    /// The in-memory store.
    Memory,
    /// RocksDB, in a folder of its own under cargo's place for integration tests' files.
    #[cfg(feature = "rocksdb")]
    RocksDb,
}

/// A design made for one check on one backend. It reads as the [`Design`] it holds; a RocksDB design's folder is
/// removed when it is let go.
pub struct TestDesign {
    design: Option<Design>,
    folder: Option<PathBuf>,
    tick: Arc<AtomicU64>,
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
        if let Some(folder) = &self.folder {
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
        let (place, folder) = match self {
            Backend::Memory => (Place::Memory, None),
            #[cfg(feature = "rocksdb")]
            Backend::RocksDb => {
                let folder = new_folder();
                (Place::Folder(folder.clone()), Some(folder))
            }
        };
        let design = Design::open(
            schema::the_schema(),
            &place,
            OpenMode::MakeNew,
            Some(Identity::new("0123456789abcdef", "test-design")),
        )
        .expect("a new design");
        let tick = Arc::new(AtomicU64::new(0));
        set_test_clock(&design, &tick);
        TestDesign {
            design: Some(design),
            folder,
            tick,
        }
    }
}

impl TestDesign {
    /// Close the design and open it again from where it is kept, as the next run of the program would: a RocksDB
    /// store is closed and opened again from its folder; an in-memory store, which cannot outlive its program, is
    /// handed back and the design opened on it again. Answers the design and what its opening read at the store:
    /// the values it copied out and the keys a scan or a count passed over. Every other handle on the design (a view, a clone) must be let go first.
    pub fn reopen(mut self) -> (TestDesign, u64) {
        let design = self.design.take().expect("the design is held");
        let store = design
            .into_store()
            .unwrap_or_else(|_| panic!("another handle still holds the design"));
        let (reopened, read) = match &self.folder {
            None => {
                let before = read_at_the_store(store.stats());
                let reopened =
                    Design::from_store(schema::the_schema(), store, None).expect("opened again");
                let read = read_at_the_store(reopened.store_stats()) - before;
                (reopened, read)
            }
            Some(folder) => {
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
        let again = TestDesign {
            design: Some(reopened),
            folder: self.folder.take(),
            tick: Arc::clone(&self.tick),
        };
        (again, read)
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
