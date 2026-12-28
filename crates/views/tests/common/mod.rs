//! Helpers shared by `views`' checks. Each check is written once as `fn the_check(backend: Backend)`, and
//! `on_both_backends!(the_check)` makes the tests `the_check::in_memory`, on the stand-in design `graph` ships
//! (`graph::stand_in::StandInDesign`), so with nothing real below `views` (`crates/host/tests/tested_alone.rs` reads
//! that from these files; since 2026-12-23), and, with `views`' `rocksdb` feature, `the_check::on_rocksdb`, on
//! `graph`'s open design over RocksDB. What holds the stand-in to the real design in memory is `the_real_design.rs`.
//!
//! A check writes through [`batch`], whose asks are named as a batch's of `graph` are. On the stand-in a write is
//! refused here, in the test's own words, where `graph` would refuse it: a record to be made that is there, a change
//! to one that is not, a link with an end that is missing.
#![allow(dead_code, unused_imports, unused_macros)]

use std::collections::{BTreeMap, BTreeSet, VecDeque};
#[cfg(feature = "rocksdb")]
use std::path::PathBuf;
use std::sync::Arc;
#[cfg(feature = "rocksdb")]
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(feature = "rocksdb")]
use std::time::Duration;

use graph::stand_in::{StandInDesign, StandInReader};
#[cfg(feature = "rocksdb")]
use graph::{Batch, Design, Identity, Mark, OpenMode, Place, WriterFacts};
use graph::{
    Change, ChangeList, CommitView, ConsumerFailure, ConsumerId, GraphError, InStepConsumer, Link,
    Properties, ReadCounter, ReadKind, Reader, StopSignal, TellsInStep, Value,
};
use views::{Chains, Definitions, Derived, NetworkDefinition, Views, Withdrawn};

/// Which design a check runs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    /// `graph`'s stand-in design, held in memory.
    Memory,
    /// `graph`'s open design on RocksDB, in a folder of its own under cargo's place for integration tests' files.
    #[cfg(feature = "rocksdb")]
    RocksDb,
}

/// A design made for one check on one backend. A RocksDB design's folder is removed when it is let go.
pub struct TestDesign {
    held: Held,
}

enum Held {
    StandIn(StandInDesign),
    #[cfg(feature = "rocksdb")]
    Real(OnDisk),
}

/// `graph`'s open design on RocksDB, in a folder removed when it is let go.
#[cfg(feature = "rocksdb")]
pub struct OnDisk {
    design: Option<Design>,
    folder: PathBuf,
}

#[cfg(feature = "rocksdb")]
impl OnDisk {
    pub fn new() -> OnDisk {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "views-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        if folder.exists() {
            std::fs::remove_dir_all(&folder).expect("an old folder removed");
        }
        let design = Design::open(
            graph::settings(schema::the_schema()),
            &Place::Folder(folder.clone()),
            OpenMode::MakeNew,
            Some(Identity::new("0123456789abcdef", "test-design")),
        )
        .expect("a new design");
        OnDisk {
            design: Some(design),
            folder,
        }
    }

    pub fn design(&self) -> &Design {
        self.design.as_ref().expect("the design is held")
    }
}

#[cfg(feature = "rocksdb")]
impl Drop for OnDisk {
    fn drop(&mut self) {
        drop(self.design.take());
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

impl Backend {
    /// A new design on this backend.
    pub fn design(self) -> TestDesign {
        let held = match self {
            Backend::Memory => {
                Held::StandIn(StandInDesign::new("0123456789abcdef", StandInReader::new()))
            }
            #[cfg(feature = "rocksdb")]
            Backend::RocksDb => Held::Real(OnDisk::new()),
        };
        TestDesign { held }
    }
}

impl TellsInStep for TestDesign {
    fn register_in_step(
        &self,
        consumer: Arc<dyn InStepConsumer>,
    ) -> Result<ConsumerId, GraphError> {
        match &self.held {
            Held::StandIn(design) => design.register_in_step(consumer),
            #[cfg(feature = "rocksdb")]
            Held::Real(real) => real.design().register_in_step(consumer),
        }
    }
}

impl TestDesign {
    /// The view of the last commit.
    pub fn view(&self) -> Arc<dyn CommitView + Send + Sync> {
        match &self.held {
            Held::StandIn(design) => design.view(),
            #[cfg(feature = "rocksdb")]
            Held::Real(real) => Arc::new(real.design().view()),
        }
    }

    /// The view of the last commit, with `counter` put around it.
    pub fn counted(&self, counter: ReadCounter) -> Arc<dyn CommitView> {
        match &self.held {
            Held::StandIn(design) => Arc::new(design.view().with_counter(counter)),
            #[cfg(feature = "rocksdb")]
            Held::Real(real) => Arc::new(real.design().view().with_counter(counter)),
        }
    }

    /// The view of the last commit, with `stop` put around it.
    pub fn stopped_by(&self, stop: StopSignal) -> Arc<dyn CommitView> {
        match &self.held {
            Held::StandIn(design) => Arc::new(design.view().with_stop(stop)),
            #[cfg(feature = "rocksdb")]
            Held::Real(real) => Arc::new(real.design().view().with_stop(stop)),
        }
    }

    /// Have an ask of the kind `read` that names `type_name` fail as `graph` fails one for a type its schema does not
    /// know, in `words`. The real design does so of itself.
    pub fn does_not_know(&self, read: ReadKind, type_name: &str, words: &str) {
        match &self.held {
            Held::StandIn(design) => design.fail(read, Some(type_name), words),
            #[cfg(feature = "rocksdb")]
            Held::Real(_) => {}
        }
    }

    /// Close the design and open it again from where it is kept, as the next run of the program would. Every other
    /// handle on the design must be let go first.
    pub fn reopen(self) -> TestDesign {
        let held = match self.held {
            Held::StandIn(design) => Held::StandIn(design.reopened()),
            #[cfg(feature = "rocksdb")]
            Held::Real(mut real) => {
                let store = real
                    .design
                    .take()
                    .expect("the design is held")
                    .into_store()
                    .unwrap_or_else(|_| panic!("another handle still holds the design"));
                store.close().expect("closed");
                real.design = Some(
                    Design::open(
                        graph::settings(schema::the_schema()),
                        &Place::Folder(real.folder.clone()),
                        OpenMode::OpenExisting,
                        None,
                    )
                    .expect("opened again"),
                );
                Held::Real(real)
            }
        };
        TestDesign { held }
    }

    /// What has been read of the design since it was opened. On RocksDB it is counted at the store: the values it
    /// copied out and the keys a scan or a count passed over. On the stand-in it is the asks made of its views, but
    /// for the ask for a state kept with one, which reads nothing of the design.
    pub fn read(&self) -> u64 {
        match &self.held {
            Held::StandIn(design) => {
                let counter = design.counter();
                counter.total() - counter.get(ReadKind::Derived)
            }
            #[cfg(feature = "rocksdb")]
            Held::Real(real) => {
                let stats = real.design().store_stats();
                stats.values_copied_out + stats.keys_passed_over
            }
        }
    }
}

/// What a put of a record says about the record already there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expect {
    /// It must not exist yet.
    New,
    /// Either.
    Either,
}

/// What a commit answers, as `graph`'s receipt does.
pub struct Receipt {
    pub committed: bool,
    pub commit: graph::CommitNumber,
    pub changes: ChangeList,
    pub consumer_failures: Vec<ConsumerFailure>,
}

/// The writes of one commit, made one by one.
pub enum TestBatch {
    /// What the stand-in design is to hold, and the design.
    StandIn(StandInDesign, Box<StandInReader>),
    #[cfg(feature = "rocksdb")]
    Real(Box<Batch>),
}

/// A point in a batch to go back to.
pub enum TestMark {
    StandIn(Box<StandInReader>),
    #[cfg(feature = "rocksdb")]
    Real(Mark),
}

/// A batch on `design`, for nobody named.
pub fn batch(design: &TestDesign) -> TestBatch {
    match &design.held {
        Held::StandIn(design) => {
            let now = design.view().with_counter(ReadCounter::new());
            TestBatch::StandIn(design.clone(), Box::new(now))
        }
        #[cfg(feature = "rocksdb")]
        Held::Real(real) => TestBatch::Real(Box::new(
            real.design()
                .batch(Duration::from_secs(5), WriterFacts::nobody("a test"))
                .expect("a batch"),
        )),
    }
}

/// Change what the stand-in is to hold.
fn now_holds(now: &mut StandInReader, write: impl FnOnce(StandInReader) -> StandInReader) {
    *now = write(now.with_counter(ReadCounter::new()));
}

fn refused(what: String) -> GraphError {
    GraphError::RefusedByRule { message: what }
}

impl TestBatch {
    pub fn put_record(
        &mut self,
        record_type: &str,
        id: &str,
        properties: Properties,
        expect: Expect,
    ) -> Result<(), GraphError> {
        match self {
            TestBatch::StandIn(_, now) => {
                if expect == Expect::New && now.record(record_type, id)?.is_some() {
                    return Err(refused(format!("{record_type} {id} is there")));
                }
                now_holds(now, |d| d.with_record(record_type, id, properties));
                Ok(())
            }
            #[cfg(feature = "rocksdb")]
            TestBatch::Real(b) => {
                let expect = match expect {
                    Expect::New => graph::Expect::New,
                    Expect::Either => graph::Expect::Either,
                };
                b.put_record(record_type, id, properties, expect)
                    .map(|_| ())
            }
        }
    }

    pub fn change_record(
        &mut self,
        record_type: &str,
        id: &str,
        properties: Properties,
    ) -> Result<(), GraphError> {
        match self {
            TestBatch::StandIn(_, now) => {
                let Some(mut record) = now.record(record_type, id)? else {
                    return Err(refused(format!("{record_type} {id} is not there")));
                };
                record.properties.extend(properties);
                now_holds(now, |d| d.with_record(record_type, id, record.properties));
                Ok(())
            }
            #[cfg(feature = "rocksdb")]
            TestBatch::Real(b) => b
                .change_record(record_type, id, properties, &[])
                .map(|_| ()),
        }
    }

    pub fn delete_record(&mut self, record_type: &str, id: &str) -> Result<bool, GraphError> {
        match self {
            TestBatch::StandIn(_, now) => {
                let there = now.record(record_type, id)?.is_some();
                now_holds(now, |d| d.without_record(record_type, id));
                Ok(there)
            }
            #[cfg(feature = "rocksdb")]
            TestBatch::Real(b) => b.delete_record(record_type, id),
        }
    }

    pub fn put_link(
        &mut self,
        link_type: &str,
        from_type: &str,
        from: &str,
        to_type: &str,
        to: &str,
        properties: Properties,
    ) -> Result<(), GraphError> {
        match self {
            TestBatch::StandIn(_, now) => {
                for (record_type, id) in [(from_type, from), (to_type, to)] {
                    if now.record(record_type, id)?.is_none() {
                        return Err(refused(format!("{record_type} {id} is not there")));
                    }
                }
                now_holds(now, |d| d.with_link(link_type, from, to, properties));
                Ok(())
            }
            #[cfg(feature = "rocksdb")]
            TestBatch::Real(b) => b
                .put_link(link_type, from_type, from, to_type, to, properties)
                .map(|_| ()),
        }
    }

    pub fn delete_link(&mut self, link_type: &str, from: &str, to: &str) -> Result<(), GraphError> {
        match self {
            TestBatch::StandIn(_, now) => {
                now_holds(now, |d| d.without_link(link_type, from, to));
                Ok(())
            }
            #[cfg(feature = "rocksdb")]
            TestBatch::Real(b) => b.delete_link(link_type, from, to).map(|_| ()),
        }
    }

    pub fn link(&self, link_type: &str, from: &str, to: &str) -> Result<Option<Link>, GraphError> {
        match self {
            TestBatch::StandIn(_, now) => now.link(link_type, from, to),
            #[cfg(feature = "rocksdb")]
            TestBatch::Real(b) => b.link(link_type, from, to),
        }
    }

    pub fn mark(&self) -> TestMark {
        match self {
            TestBatch::StandIn(_, now) => {
                TestMark::StandIn(Box::new(now.with_counter(ReadCounter::new())))
            }
            #[cfg(feature = "rocksdb")]
            TestBatch::Real(b) => TestMark::Real(b.mark()),
        }
    }

    pub fn go_back(&mut self, mark: TestMark) {
        match (self, mark) {
            (TestBatch::StandIn(_, now), TestMark::StandIn(then)) => *now = then,
            #[cfg(feature = "rocksdb")]
            (TestBatch::Real(b), TestMark::Real(mark)) => b.go_back(&mark),
            #[cfg(feature = "rocksdb")]
            _ => panic!("a mark of another batch"),
        }
    }

    /// Let the writes go; nothing is committed.
    pub fn discard(self) {}

    pub fn commit(self) -> Result<Receipt, GraphError> {
        let receipt = match self {
            TestBatch::StandIn(design, now) => design.commit(|_| *now),
            #[cfg(feature = "rocksdb")]
            TestBatch::Real(b) => b.commit()?,
        };
        Ok(Receipt {
            committed: receipt.committed,
            commit: receipt.commit,
            changes: receipt.changes,
            consumer_failures: receipt.consumer_failures,
        })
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
pub fn fresh_network(view: &dyn Reader) -> (Vec<String>, BTreeSet<(String, String)>) {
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
pub fn fresh_count(view: &dyn Reader, which: views::Count<'_>) -> u64 {
    match which {
        views::Count::Records(t) => view.count_records(Some(t)).expect("a count"),
        views::Count::Links(t) => view.links_of_type(t).expect("links").count() as u64,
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

/// The withdrawn set built fresh from a view, in the test's own words: every record an accepted decision obsoletes
/// (reflow2 0.105.0's `discontinued_ids`). The one path that reads every decision.
pub fn fresh_withdrawn(view: &dyn Reader) -> BTreeSet<String> {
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
    view: &dyn CommitView,
    universe: &[String],
) -> (BTreeSet<String>, bool) {
    let built = views.builds(Derived::Withdrawn);
    let set = universe
        .iter()
        .filter(|id| views.is_withdrawn(view, id).expect("an answer"))
        .cloned()
        .collect();
    (set, views.builds(Derived::Withdrawn) > built)
}
