//! Helpers shared by `views`' checks. Each check runs on both store backends: it is written once as
//! `fn the_check(backend: Backend)`, and `on_both_backends!(the_check)` makes the tests `the_check::in_memory` and,
//! with `views`' `rocksdb` feature, `the_check::on_rocksdb`.
#![allow(dead_code, unused_imports, unused_macros)]

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::ops::Deref;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use graph::{
    Batch, Design, GraphError, Identity, OpenMode, Place, Properties, ReadCounter, ReadKind,
    Reader, Value, View, WriterFacts,
};
use views::{Chains, Definitions, NetworkDefinition, Views, Withdrawn};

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
            schema::the_schema(),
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

impl TestDesign {
    /// Close the design and open it again from where it is kept, as the next run of the program would: a RocksDB
    /// store is closed and opened again from its folder; an in-memory store, which cannot outlive its program, is
    /// handed back and the design opened on it again. Every other handle on the design must be let go first.
    pub fn reopen(mut self) -> TestDesign {
        let design = self.design.take().expect("the design is held");
        let store = design
            .into_store()
            .unwrap_or_else(|_| panic!("another handle still holds the design"));
        let reopened = match &self.folder {
            None => Design::from_store(schema::the_schema(), store, None).expect("opened again"),
            Some(folder) => {
                store.close().expect("closed");
                Design::open(
                    schema::the_schema(),
                    &Place::Folder(folder.clone()),
                    OpenMode::OpenExisting,
                    None,
                )
                .expect("opened again")
            }
        };
        TestDesign {
            design: Some(reopened),
            folder: self.folder.take(),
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

/// The definitions as `kinds` hands them in (detailed design 4, choice V1): the withdrawn set's, as the decision
/// unit writes it, and the design network's, as the unit "typed links and their review" writes it.
pub fn definitions() -> Definitions {
    Definitions {
        withdrawn: Withdrawn {
            by_type: "Decision".into(),
            property: "status".into(),
            value: "accepted".into(),
            link_type: "OBSOLETES".into(),
        },
        network: network_definition(),
        chains: chains_definition(),
    }
}

/// The table of chains as `kinds` hands it in: what is scheduled for an increment, what satisfies that, and what
/// realizes or verifies either, followed to the DesignEpoch records and held while one reads `planned`.
pub fn chains_definition() -> Chains {
    let step = |types: &[&str]| -> Vec<String> { types.iter().map(|t| t.to_string()).collect() };
    Chains {
        rule: "the ids that touch an open increment",
        version: 1,
        end_type: "DesignEpoch".into(),
        property: "status".into(),
        value: "planned".into(),
        rows: vec![
            vec![step(&["SCHEDULED_FOR"])],
            vec![step(&["SATISFIES"]), step(&["SCHEDULED_FOR"])],
            vec![step(&["REALIZES", "VERIFIES"]), step(&["SCHEDULED_FOR"])],
            vec![
                step(&["REALIZES", "VERIFIES"]),
                step(&["SATISFIES"]),
                step(&["SCHEDULED_FOR"]),
            ],
        ],
    }
}

/// The record types reflow2 0.105.0 leaves out of the design network (`structure.rs`, `NON_DESIGN_TYPES`).
pub const LEFT_OUT: [&str; 9] = [
    "Project",
    "DesignEpoch",
    "TemporalFact",
    "Snapshot",
    "ChangeEvent",
    "DimensionAssessment",
    "DimensionObservation",
    "Fragment",
    "DriftEvent",
];

/// The 28 record types of the schema, sorted (interface 2, section 3).
pub const RECORD_TYPES: [&str; 28] = [
    "Actor",
    "Artifact",
    "Capability",
    "ChangeEvent",
    "Component",
    "Constraint",
    "Contributor",
    "Decision",
    "DesignEpoch",
    "DesignRule",
    "DimensionAssessment",
    "DimensionObservation",
    "DriftEvent",
    "Environment",
    "EnvironmentRule",
    "Flow",
    "Fragment",
    "Inference",
    "Interface",
    "Project",
    "Question",
    "ReadinessAssessment",
    "Release",
    "Requirement",
    "Resource",
    "Snapshot",
    "TemporalFact",
    "Verification",
];

/// The link types that couple records in reflow2 0.105.0's design network: the ones its `structural_rule` table
/// (`nodes.rs`) names, which a change's spread walks. CONTAINS is not one.
pub const COUPLING: [&str; 21] = [
    "SATISFIES",
    "DECOMPOSES",
    "CONSTRAINS",
    "ALLOCATED_TO",
    "REALIZES",
    "VERIFIES",
    "GOVERNED_BY",
    "PROVIDES",
    "CONSUMES",
    "DEPENDS_ON",
    "PART_OF_FLOW",
    "DEPLOYED_TO",
    "REQUIRES_RESOURCE",
    "INCLUDES",
    "SCHEDULED_FOR",
    "CALIBRATED_AGAINST",
    "GATED_ON",
    "PREMISE_OF",
    "CONCLUDES",
    "PUTS_TOGETHER",
    "CLOSES",
];

/// The design network's definition: every record type but the ones left out, the coupling links, and the review
/// records' prefix.
pub fn network_definition() -> NetworkDefinition {
    NetworkDefinition {
        member_types: RECORD_TYPES
            .iter()
            .filter(|t| !LEFT_OUT.contains(t))
            .map(|t| t.to_string())
            .collect(),
        coupling_types: COUPLING.iter().map(|t| t.to_string()).collect(),
        review_prefix: "decision:ack:".into(),
    }
}

/// The design network built fresh from a view, in the test's own words: the ids of every record of a member type
/// whose id is not a review record's, sorted; and each coupling link between two of them, as an unordered pair,
/// a link from a record to itself left out. The one path that reads every record and link.
pub fn fresh_network(view: &View) -> (Vec<String>, BTreeSet<(String, String)>) {
    let mut ids = BTreeSet::new();
    for t in RECORD_TYPES.iter().filter(|t| !LEFT_OUT.contains(t)) {
        for record in view.records_of_type(t).expect("records") {
            let id = record.expect("a record").id;
            if !id.starts_with("decision:ack:") {
                ids.insert(id);
            }
        }
    }
    let mut links = BTreeSet::new();
    for t in COUPLING {
        for link in view.links_of_type(t).expect("links") {
            let link = link.expect("a link");
            if link.from != link.to && ids.contains(&link.from) && ids.contains(&link.to) {
                let pair = if link.from < link.to {
                    (link.from, link.to)
                } else {
                    (link.to, link.from)
                };
                links.insert(pair);
            }
        }
    }
    (ids.into_iter().collect(), links)
}

/// The design network as `views` answers it, in the same shape as [`fresh_network`].
pub fn as_network(network: &views::Network) -> (Vec<String>, BTreeSet<(String, String)>) {
    let links = network
        .links()
        .map(|(i, j)| (network.id(i).to_string(), network.id(j).to_string()))
        .collect();
    (network.ids().to_vec(), links)
}

/// Betweenness centrality, normalized, of an undirected network, in the test's own words: the textbook form of
/// Brandes' algorithm, written apart from `views`' copy of reflow2's, so that each checks the other.
pub fn fresh_centrality(
    ids: &[String],
    links: &BTreeSet<(String, String)>,
) -> BTreeMap<String, f64> {
    let n = ids.len();
    let at: BTreeMap<&str, usize> = ids
        .iter()
        .enumerate()
        .map(|(i, id)| (id.as_str(), i))
        .collect();
    let mut next: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (a, b) in links {
        next[at[a.as_str()]].push(at[b.as_str()]);
        next[at[b.as_str()]].push(at[a.as_str()]);
    }
    let mut between = vec![0.0f64; n];
    for s in 0..n {
        let mut stack = Vec::new();
        let mut before: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut paths = vec![0.0f64; n];
        let mut dist: Vec<Option<usize>> = vec![None; n];
        paths[s] = 1.0;
        dist[s] = Some(0);
        let mut queue = VecDeque::from([s]);
        while let Some(v) = queue.pop_front() {
            stack.push(v);
            let d = dist[v].unwrap();
            for &w in &next[v] {
                if dist[w].is_none() {
                    dist[w] = Some(d + 1);
                    queue.push_back(w);
                }
                if dist[w] == Some(d + 1) {
                    paths[w] += paths[v];
                    before[w].push(v);
                }
            }
        }
        let mut owed = vec![0.0f64; n];
        while let Some(w) = stack.pop() {
            for &v in &before[w] {
                owed[v] += paths[v] / paths[w] * (1.0 + owed[w]);
            }
            if w != s {
                between[w] += owed[w];
            }
        }
    }
    let scale = if n > 2 {
        1.0 / ((n - 1) * (n - 2)) as f64
    } else {
        1.0
    };
    ids.iter()
        .cloned()
        .zip(between.into_iter().map(|b| b * scale))
        .collect()
}

/// A count built fresh from a view, in the test's own words: records by a count of keys, links one by one.
pub fn fresh_count(view: &View, which: views::Count<'_>) -> u64 {
    match which {
        views::Count::Records(t) => view.count_records(Some(t)).expect("a count"),
        views::Count::Links(t) => view.links_of_type(t).expect("links").count() as u64,
    }
}

/// What the store has read, counted at the store: the values it copied out and the keys a scan or a count passed
/// over (the shape `graph`'s own checks count with).
pub fn read_at_the_store(design: &Design) -> u64 {
    let stats = design.store_stats();
    stats.values_copied_out + stats.keys_passed_over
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
