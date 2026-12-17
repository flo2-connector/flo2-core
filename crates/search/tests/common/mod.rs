//! Helpers shared by `search`'s checks. Each check runs on both store backends: it is written once as
//! `fn the_check(backend: Backend)`, and `on_both_backends!(the_check)` makes the tests `the_check::in_memory` and,
//! with `search`'s `rocksdb` feature, `the_check::on_rocksdb`. Every fixture is made by hand here: no real design's
//! content is used.
#![allow(dead_code, unused_imports, unused_macros)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use graph::{Batch, Design, Expect, Identity, OpenMode, Place, Properties, Value, WriterFacts};
use search::{Definitions, IndexPlace, Search};

/// The indexing threads that still run in this program (choice T4). Tantivy names each `thrd-tantivy-index<n>`, which
/// Linux keeps as its first 15 bytes, `thrd-tantivy-in`; the threads are read from `/proc/self/task`.
///
/// A thread already joined is not counted. Linux wakes the thread joining it before it takes the finished thread off
/// that list, so for a few milliseconds the list still holds it, marked as exiting (`PF_EXITING` in its flags, set
/// before the joiner is woken). Counting such a thread made `one_writer.rs` fail now and then on a busy machine: 161
/// of 1,000 tries saw one after `wait_confirmed`, every one exiting, with the writer's lock already free (root cause
/// 2026-12-10, `thread_count.rs`).
#[cfg(target_os = "linux")]
pub fn indexing_threads() -> usize {
    /// `PF_EXITING`, in the flags a task's `stat` gives as its ninth field.
    const PF_EXITING: u64 = 0x4;
    std::fs::read_dir("/proc/self/task")
        .unwrap()
        .filter_map(|task| {
            let path = task.ok()?.path();
            let name = std::fs::read_to_string(path.join("comm")).ok()?;
            if name.trim_end() != "thrd-tantivy-in" {
                return None;
            }
            // A thread that left the list between the two reads is not counted either.
            let stat = std::fs::read_to_string(path.join("stat")).ok()?;
            // The name, field 2, is in brackets and may hold spaces: the fields after it start with the state, field 3.
            let flags: u64 = stat
                .rsplit_once(") ")
                .and_then(|(_, rest)| rest.split(' ').nth(6))
                .and_then(|f| f.parse().ok())
                .unwrap_or_else(|| {
                    panic!("a task's stat gives its flags as its ninth field: {stat:?}")
                });
            (flags & PF_EXITING == 0).then_some(())
        })
        .count()
}

/// The id every check's design is made with.
pub const DESIGN_ID: &str = "0123456789abcdef";

/// Which store a check runs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    /// The in-memory store, its index in a folder of its own, so the index outlives the design it was attached to.
    Memory,
    /// RocksDB, in a folder of its own, with its index beside it.
    #[cfg(feature = "rocksdb")]
    RocksDb,
}

/// A design and its index, attached and sealed.
pub struct Open {
    pub design: Design,
    pub search: Search,
}

/// A design taken apart without waiting for its index: what is left to open it again. The in-memory store is
/// handed back whole; a RocksDB store is closed, and opened again from its folder.
pub struct Closed {
    store: Option<Design>,
}

impl Closed {
    /// A RocksDB design left on disk by an earlier life, or by another process.
    pub fn left_on_disk() -> Closed {
        Closed { store: None }
    }
}

/// One check's folder, removed when it is let go, and where its store and its index are kept.
pub struct Fixture {
    pub backend: Backend,
    pub folder: PathBuf,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// The definitions `tools` hands in, with the record types a check writes; and the link types a hit's linked
/// records are read along, as `tools` hands them (reflow2's review relations and DECOMPOSES), at most 8.
/// `views` registered with `design`, as `tools` registers it before the index is attached: hand-made definitions
/// (`search` may not use `kinds`), the counts being the result `search` reads.
pub fn views_of(design: &Design) -> views::Views {
    views::Views::register(
        design,
        views::Definitions {
            withdrawn: views::Withdrawn {
                by_type: "Decision".into(),
                property: "status".into(),
                value: "accepted".into(),
                link_type: "OBSOLETES".into(),
            },
            network: views::NetworkDefinition {
                member_types: vec!["Requirement".into(), "Capability".into(), "Decision".into()],
                coupling_types: vec!["SATISFIES".into(), "DEPENDS_ON".into()],
                review_prefix: "decision:ack:".into(),
            },
            chains: views::Chains::default(),
        },
    )
    .expect("views registered")
}

pub fn definitions() -> Definitions {
    Definitions {
        linked_types: [
            "CONTRADICTS",
            "EVOLVES_INTO",
            "DEPENDS_ON",
            "CAUSES",
            "TRIGGERS",
            "BLOCKS",
            "DUPLICATES",
            "ANTICIPATES",
            "OBSOLETES",
            "RISKS",
            "MITIGATES",
            "MASKS",
            "VIOLATES",
            "DECOMPOSES",
        ]
        .iter()
        .map(|t| (*t).to_string())
        .collect(),
        linked_at_most: 8,
        record_types: ["Requirement", "Decision", "Snapshot"]
            .iter()
            .map(|t| (*t).to_string())
            .collect(),
    }
}

impl Fixture {
    /// A new folder for one check on one backend.
    pub fn new(backend: Backend, name: &str) -> Fixture {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "search-{name}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        if folder.exists() {
            std::fs::remove_dir_all(&folder).expect("an old folder removed");
        }
        std::fs::create_dir_all(&folder).expect("a folder made");
        Fixture { backend, folder }
    }

    /// Where the store is kept.
    pub fn store_place(&self) -> Place {
        match self.backend {
            Backend::Memory => Place::Memory,
            #[cfg(feature = "rocksdb")]
            Backend::RocksDb => Place::Folder(self.folder.join("graph")),
        }
    }

    /// Where the index is kept: beside a RocksDB store, as `tools` places it; in a folder of the check's for the
    /// in-memory store.
    pub fn index_place(&self) -> IndexPlace {
        match self.backend {
            Backend::Memory => IndexPlace::Folder(self.folder.join("graph.search")),
            #[cfg(feature = "rocksdb")]
            Backend::RocksDb => IndexPlace::beside(&self.store_place()),
        }
    }

    /// The index's directory.
    pub fn index_folder(&self) -> PathBuf {
        match self.index_place() {
            IndexPlace::Folder(folder) => folder,
            IndexPlace::Memory => unreachable!("every check's index is kept in a folder"),
        }
    }

    /// A new design, with its index attached, as `tools` puts one together.
    pub fn make(&self) -> Open {
        let design = Design::open(
            schema::the_schema(),
            &self.store_place(),
            OpenMode::MakeNew,
            Some(Identity::new(DESIGN_ID, "test-design")),
        )
        .expect("a new design");
        self.attach(design)
    }

    /// The store made again, with the same id and nothing written, its index left where it was.
    pub fn make_again(&self) -> Open {
        if let Place::Folder(store) = self.store_place() {
            std::fs::remove_dir_all(store).expect("the store removed");
        }
        self.make()
    }

    fn attach(&self, design: Design) -> Open {
        let search = Search::attach(
            &design,
            definitions(),
            &self.index_place(),
            views_of(&design),
        )
        .expect("the index attached");
        design.seal();
        Open { design, search }
    }

    /// Take the design apart without waiting for the index to take anything in, as a program stopped between
    /// the store's commit and the index commit leaves it.
    pub fn stop(&self, open: Open) -> Closed {
        let Open { design, search } = open;
        search.let_go();
        drop(search);
        match self.backend {
            Backend::Memory => Closed {
                store: Some(design),
            },
            #[cfg(feature = "rocksdb")]
            Backend::RocksDb => {
                drop(design);
                Closed { store: None }
            }
        }
    }

    /// Take the design apart the way `tools` does: once the index has confirmed the last commit.
    pub fn close(&self, open: Open) -> Closed {
        open.search.wait_confirmed().expect("the index confirmed");
        self.stop(open)
    }

    /// Open the design again, with the index attached again from its folder.
    pub fn reopen(&self, closed: Closed) -> Open {
        let design = match closed.store {
            Some(design) => {
                let store = design
                    .into_store()
                    .unwrap_or_else(|_| panic!("another handle still holds the design"));
                Design::from_store(schema::the_schema(), store, None)
                    .expect("the design opened again")
            }
            None => Design::open(
                schema::the_schema(),
                &self.store_place(),
                OpenMode::OpenExisting,
                None,
            )
            .expect("the design opened again"),
        };
        self.attach(design)
    }
}

/// Make each named check a module of two tests: `in_memory`, and `on_rocksdb` when `search`'s `rocksdb` feature is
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

/// Text properties.
pub fn props(pairs: &[(&str, &str)]) -> Properties {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_string(), Value::String((*v).to_string())))
        .collect()
}

/// A requirement's properties: its name and its statement.
pub fn req(name: &str, statement: &str) -> Properties {
    props(&[("name", name), ("statement", statement)])
}

/// An ordinary batch, for nobody named.
pub fn batch(design: &Design) -> Batch {
    design
        .batch(Duration::from_secs(5), WriterFacts::nobody("a test"))
        .expect("a batch")
}

/// Write one requirement in a batch of its own.
pub fn write_req(design: &Design, id: &str, name: &str, statement: &str) {
    let mut b = batch(design);
    b.put_record("Requirement", id, req(name, statement), Expect::Either)
        .expect("the record put");
    b.commit().expect("the batch committed");
}

/// The ids a search answers, in order.
pub fn ids(result: &search::SearchResult) -> Vec<String> {
    result.hits.iter().map(|h| h.id.clone()).collect()
}

/// Every value read out of the store and every key passed over, since it was opened (the checks counted at the
/// store).
pub fn read_at_the_store(design: &Design) -> u64 {
    let stats = design.store_stats();
    stats.values_copied_out + stats.keys_passed_over
}

/// Longer than any machine takes over one step of a check, however busy it is. It tells a wait that never ends from
/// a slow one, and decides nothing else: no check passes or fails on how long a step took.
pub const LONG: Duration = Duration::from_secs(300);

/// Wait until `reached` says so, looking every 10 ms; a wait longer than `LONG` fails the check, naming `what`.
pub fn wait_until(what: &str, reached: impl Fn() -> bool) {
    let deadline = Instant::now() + LONG;
    while !reached() {
        assert!(Instant::now() < deadline, "never came: {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Opens the index's gate again when let go, so a check that fails with the gate closed ends, and does not hang on
/// whoever is stopped at it.
pub struct OpenGate<'a>(pub &'a Search);

impl Drop for OpenGate<'_> {
    fn drop(&mut self) {
        self.0.gate(false);
    }
}
