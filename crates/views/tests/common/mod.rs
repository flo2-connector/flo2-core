//! Helpers shared by `views`' checks. Each check runs on both store backends: it is written once as
//! `fn the_check(backend: Backend)`, and `on_both_backends!(the_check)` makes the tests `the_check::in_memory` and,
//! with `views`' `rocksdb` feature, `the_check::on_rocksdb`.
#![allow(dead_code, unused_imports, unused_macros)]

use std::collections::BTreeSet;
use std::ops::Deref;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use graph::{
    Batch, Design, GraphError, Identity, OpenMode, Place, Properties, ReadCounter, ReadKind,
    Reader, Value, View, WriterFacts,
};
use views::{Definitions, Views, Withdrawn};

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

impl Backend {
    /// A new design on this backend.
    pub fn design(self) -> TestDesign {
        let (place, folder) = match self {
            Backend::Memory => (Place::Memory, None),
            #[cfg(feature = "rocksdb")]
            Backend::RocksDb => {
                static NEXT: AtomicU64 = AtomicU64::new(0);
                let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
                    "views-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
                if folder.exists() {
                    std::fs::remove_dir_all(&folder).expect("an old folder removed");
                }
                (Place::Folder(folder.clone()), Some(folder))
            }
        };
        let design = Design::open(
            &place,
            OpenMode::MakeNew,
            Some(Identity::new("0123456789abcdef", "test-design")),
        )
        .expect("a new design");
        TestDesign {
            design: Some(design),
            folder,
        }
    }
}

/// Make each named check a module of two tests: `in_memory`, and `on_rocksdb` when `views`' `rocksdb` feature is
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

/// The withdrawn set's definition as the decision unit of `kinds` hands it in (detailed design 4, choice V1).
pub fn definitions() -> Definitions {
    Definitions {
        withdrawn: Withdrawn {
            by_type: "Decision".into(),
            property: "status".into(),
            value: "accepted".into(),
            link_type: "OBSOLETES".into(),
        },
    }
}

/// Text properties.
pub fn props(pairs: &[(&str, &str)]) -> Properties {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_string(), Value::String((*v).to_string())))
        .collect()
}

/// A requirement's properties.
pub fn req(name: &str) -> Properties {
    props(&[("name", name), ("statement", "It holds.")])
}

/// A decision's properties, at a status.
pub fn decision(status: &str) -> Properties {
    props(&[
        ("name", "Drop the old one"),
        ("decision", "It goes."),
        ("status", status),
    ])
}

/// An ordinary batch, for nobody named.
pub fn batch(design: &Design) -> Batch {
    design
        .batch(Duration::from_secs(5), WriterFacts::nobody("a test"))
        .expect("a batch")
}

/// The withdrawn set built fresh from a view, in the test's own words: every record an accepted decision obsoletes
/// (reflow2 0.105.0's `discontinued_ids`). The one path that reads every decision.
pub fn fresh_withdrawn(view: &View) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for decision in view.records_of_type("Decision").expect("decisions") {
        let decision = decision.expect("a decision");
        if decision.properties.get("status") == Some(&Value::String("accepted".into())) {
            for link in view
                .links_out(&decision.id, Some("OBSOLETES"))
                .expect("links")
            {
                set.insert(link.expect("a link").to);
            }
        }
    }
    set
}

/// The withdrawn set as `views` answers it on `view`, over every id in `universe`; and whether answering it built
/// the set on this ask (by reading every decision) rather than reading the one moved forward at the commit.
pub fn as_views_answers(
    views: &Views,
    view: &View,
    universe: &[String],
) -> (BTreeSet<String>, bool) {
    let counter = ReadCounter::new();
    let counted = view.with_counter(counter.clone());
    let set = universe
        .iter()
        .filter(|id| views.is_withdrawn(&counted, id).expect("an answer"))
        .cloned()
        .collect();
    (set, counter.get(ReadKind::RecordsOfType) > 0)
}
