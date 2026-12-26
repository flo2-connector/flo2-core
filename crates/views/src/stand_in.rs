//! A stand-in for the kept results, for tests: it answers [`Kept`] over any reader, with no open design and
//! nothing registered. A module that reads the kept results through `&dyn Kept` is tested alone against it. It is
//! built only with the `stand-in` feature, which a module turns on for its tests. [`StandInResults`], at its end, is
//! the stand-in for a module that holds a [`Results`] and asks about whichever view it reads.
//!
//! What it works out as `views` does, by `views`' own code:
//!
//! - **the design network**, from the reader and the definition it was given, built on the first ask and held;
//! - **the centrality measure** over that network, built on the first ask and held, and ended as "stopped" when
//!   the reader says it is stopped between two sources;
//! - **a count**, counted from the reader on the first ask for a type and held, unless it was given the answer;
//! - **the withdrawn set**, when it was given what withdraws a record ([`StandInKept::with_withdrawn_by`]): built
//!   from the reader on the first ask and held;
//! - **the ids chained to a record**, when it was given the table of chains ([`StandInKept::with_chains`]): built
//!   from the reader on the first ask for that record and held;
//! - **a result its user keeps** under a name: the first kept wins, and both callers are answered with it.
//!
//! A build that fails or is stopped holds nothing, and fails the ask naming the result, as `views` does.
//!
//! What it only stores, and what it does not do:
//!
//! - **Given no definition of what withdraws a record, the withdrawn set is the ids it was told**, and nothing
//!   else. It then reads no decision, so a design whose accepted decisions withdraw records reads here as
//!   withdrawing none of them until it is told which, or given the definition. Given both, both hold: a record is
//!   withdrawn when it was told so or when the set worked out holds it.
//! - **A count it was given is answered as given**, whatever the reader holds.
//! - **Given no network definition, it has no network.** The asks for the network and for the centrality measure
//!   then fail as "not built", with a storage failure that says no definition was given.
//! - **Given no table of chains, no id is chained to a record.** The ask then fails as "not built", with a storage
//!   failure that says no table was given.
//! - **Nothing is moved forward.** It is over one reader as of one commit: no list of changes reaches it, and what
//!   it holds or keeps is never dropped.
//! - **It counts no build** ([`Views::builds`](crate::Views::builds) is asked of `Views` only).

use std::any::Any;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use graph::{CommitView, GraphError, Reader};

use crate::centrality::Centrality;
use crate::chains::{ChainedTo, Chains};
use crate::counts::{Count, Counts};
use crate::network::{Network, NetworkDefinition};
use crate::state::lock;
use crate::{Definitions, Derived, Kept, Neighbour, Results, ViewsError, Withdrawn, neighbours};

/// The kept results of whatever design `reader` reads, answering [`Kept`]. The module's own documentation says what
/// it works out as `views` does and what it only stores.
#[derive(Debug)]
pub struct StandInKept<'a> {
    reader: &'a dyn Reader,
    /// What the design network is built from; `None`, and there is no network.
    definition: Option<NetworkDefinition>,
    /// The ids it was told are withdrawn.
    withdrawn: BTreeSet<String>,
    /// What withdraws a record; `None`, and only the ids it was told are withdrawn.
    withdrawn_by: Option<Withdrawn>,
    /// The withdrawn set worked out from the reader, once built.
    worked_out: Mutex<Option<Arc<BTreeSet<String>>>>,
    counts: Mutex<Counts>,
    network: Mutex<Option<Arc<Network>>>,
    centrality: Mutex<Option<Arc<Centrality>>>,
    /// The table of chains; `None`, and no id is chained to a record.
    chains: Option<Chains>,
    /// The ids chained to each record asked about so far.
    chained: Mutex<BTreeMap<String, ChainedTo>>,
    kept: Mutex<BTreeMap<&'static str, Arc<dyn Any + Send + Sync>>>,
}

impl<'a> StandInKept<'a> {
    /// The kept results over `reader`: no record withdrawn, no network definition, no count given, nothing kept.
    pub fn over(reader: &'a dyn Reader) -> Self {
        StandInKept {
            reader,
            definition: None,
            withdrawn: BTreeSet::new(),
            withdrawn_by: None,
            worked_out: Mutex::default(),
            counts: Mutex::default(),
            network: Mutex::default(),
            centrality: Mutex::default(),
            chains: None,
            chained: Mutex::default(),
            kept: Mutex::default(),
        }
    }

    /// These results with `definition` as what the design network is built from, and the centrality measure over
    /// it.
    pub fn with_network(mut self, definition: NetworkDefinition) -> Self {
        self.definition = Some(definition);
        self
    }

    /// These results with each of `ids` withdrawn as well: beside the ids told before, and beside the set worked out
    /// when [`StandInKept::with_withdrawn_by`] was given too.
    pub fn with_withdrawn(mut self, ids: &[&str]) -> Self {
        self.withdrawn.extend(ids.iter().map(|id| id.to_string()));
        self
    }

    /// These results with `definition` as what withdraws a record: the withdrawn set is then worked out from the
    /// reader as `views` works it out, on the first ask, and held. A build that fails or is stopped holds nothing
    /// and fails the ask, naming the withdrawn set. Neither this nor [`StandInKept::with_withdrawn`] wins over the
    /// other: given both, a record is withdrawn when it was told so or when the set worked out holds it, and the
    /// set is still built on the first ask, whichever record is asked about.
    pub fn with_withdrawn_by(mut self, definition: Withdrawn) -> Self {
        self.withdrawn_by = Some(definition);
        self
    }

    /// These results with `definition` as the table of chains: the ids chained to a record are then worked out from
    /// the reader as `views` works them out, on the first ask for that record, and held. A build that fails or is
    /// stopped holds nothing and fails the ask, naming the result.
    pub fn with_chains(mut self, definition: Chains) -> Self {
        self.chains = Some(definition);
        self
    }

    /// These results with `n` as the answer to the count `which`, in place of counting it from the reader.
    pub fn with_count(self, which: Count<'_>, n: u64) -> Self {
        lock(&self.counts).hold(which, n);
        self
    }

    /// The design network, built from the reader on the first ask.
    fn built_network(&self) -> Result<Arc<Network>, ViewsError> {
        let not_built = |failure| ViewsError::NotBuilt {
            result: Derived::Network,
            failure,
        };
        let Some(definition) = &self.definition else {
            return Err(not_built(GraphError::Storage(
                "the stand-in was given no network definition".to_string(),
            )));
        };
        let mut slot = lock(&self.network);
        if let Some(network) = slot.as_ref() {
            return Ok(Arc::clone(network));
        }
        let built = Arc::new(Network::build(self.reader, definition).map_err(not_built)?);
        *slot = Some(Arc::clone(&built));
        Ok(built)
    }
}

impl Kept for StandInKept<'_> {
    fn is_withdrawn(&self, id: &str) -> Result<bool, ViewsError> {
        let Some(definition) = &self.withdrawn_by else {
            return Ok(self.withdrawn.contains(id));
        };
        let mut slot = lock(&self.worked_out);
        let set = match slot.as_ref() {
            Some(set) => Arc::clone(set),
            None => {
                let built =
                    definition
                        .build(self.reader)
                        .map_err(|failure| ViewsError::NotBuilt {
                            result: Derived::Withdrawn,
                            failure,
                        })?;
                Arc::clone(slot.insert(Arc::new(built)))
            }
        };
        Ok(self.withdrawn.contains(id) || set.contains(id))
    }

    fn count(&self, which: Count<'_>) -> Result<u64, ViewsError> {
        let mut slot = lock(&self.counts);
        if let Some(n) = slot.held(which) {
            return Ok(n);
        }
        let n = Counts::counted(self.reader, which).map_err(|failure| ViewsError::NotBuilt {
            result: Derived::Counts,
            failure,
        })?;
        slot.hold(which, n);
        Ok(n)
    }

    fn network(&self) -> Result<Arc<Network>, ViewsError> {
        self.built_network()
    }

    fn network_by(&self, definition: &NetworkDefinition) -> Result<Network, ViewsError> {
        Ok(Network::build(self.reader, definition)?)
    }

    fn centrality(&self) -> Result<Arc<Centrality>, ViewsError> {
        let not_built = |failure| ViewsError::NotBuilt {
            result: Derived::Centrality,
            failure,
        };
        // The measure's slot is held while the network is asked for, never the other way round.
        let mut slot = lock(&self.centrality);
        if let Some(measure) = slot.as_ref() {
            return Ok(Arc::clone(measure));
        }
        // The network is built on the way to the measure: a failure there is this ask's failure.
        let network = self.built_network().map_err(|e| match e {
            ViewsError::NotBuilt { failure, .. } => not_built(failure),
            other => other,
        })?;
        let Some(measure) = Centrality::over(network, &|| self.reader.is_stopped()) else {
            return Err(not_built(GraphError::Stopped));
        };
        let built = Arc::new(measure);
        *slot = Some(Arc::clone(&built));
        Ok(built)
    }

    fn chained_to(&self, end: &str) -> Result<ChainedTo, ViewsError> {
        let not_built = |failure| ViewsError::NotBuilt {
            result: Derived::ChainedTo,
            failure,
        };
        let Some(definition) = &self.chains else {
            return Err(not_built(GraphError::Storage(
                "the stand-in was given no table of chains".to_string(),
            )));
        };
        let mut slot = lock(&self.chained);
        if let Some(held) = slot.get(end) {
            return Ok(held.clone());
        }
        let built = definition.build(self.reader, end).map_err(not_built)?;
        slot.insert(end.to_string(), built.clone());
        Ok(built)
    }

    fn kept_any(&self, name: &'static str) -> Option<Arc<dyn Any + Send + Sync>> {
        lock(&self.kept).get(name).cloned()
    }

    fn keep_any(
        &self,
        name: &'static str,
        result: Arc<dyn Any + Send + Sync>,
    ) -> Arc<dyn Any + Send + Sync> {
        Arc::clone(lock(&self.kept).entry(name).or_insert(result))
    }
}

/// The derived results of whatever view is asked about, answering [`Results`]: the kept results of a view are a
/// [`StandInKept`] made over it at each ask, so nothing is attached to the view or held from one ask to the next, and
/// a record's neighbours are read by `views`' own function. A count it was given is answered as given, of every view; and
/// given the definitions of `kinds`, the withdrawn set, the network and the chains are worked out of every view.
#[derive(Debug, Clone, Default)]
pub struct StandInResults {
    records: BTreeMap<String, u64>,
    definitions: Option<Definitions>,
}

impl StandInResults {
    /// Results with no count given.
    pub fn new() -> Self {
        StandInResults::default()
    }

    /// These results with `n` as the number of records of `record_type`, whatever a view holds.
    pub fn with_records(mut self, record_type: &str, n: u64) -> Self {
        self.records.insert(record_type.to_string(), n);
        self
    }

    /// These results worked out by `definitions`, as `Views` registered with them works them out.
    pub fn with_definitions(mut self, definitions: Definitions) -> Self {
        self.definitions = Some(definitions);
        self
    }
}

impl Results for StandInResults {
    fn kept_of<'a>(&'a self, view: &'a dyn CommitView) -> Box<dyn Kept + 'a> {
        let mut kept = StandInKept::over(view);
        if let Some(definitions) = self.definitions.clone() {
            kept = kept
                .with_withdrawn_by(definitions.withdrawn)
                .with_network(definitions.network)
                .with_chains(definitions.chains);
        }
        for (record_type, n) in &self.records {
            kept = kept.with_count(Count::Records(record_type), *n);
        }
        Box::new(kept)
    }

    fn neighbours(
        &self,
        reader: &dyn Reader,
        id: &str,
        link_types: Option<&[String]>,
    ) -> Result<Vec<Neighbour>, ViewsError> {
        neighbours(reader, id, link_types)
    }
}

#[cfg(test)]
mod tests {
    use graph::stand_in::{StandInDesign, StandInReader};
    use graph::{ReadCounter, ReadKind, StopSignal, props};

    use crate::{Views, keep, kept};

    use super::*;

    fn network_definition() -> NetworkDefinition {
        NetworkDefinition {
            member_types: vec!["Capability".into(), "Requirement".into()],
            coupling_types: vec!["SATISFIES".into()],
            review_prefix: "decision:ack:".into(),
        }
    }

    fn definitions() -> Definitions {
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

    /// The table of chains as `kinds` hands it in, in the test's own words.
    fn chains_definition() -> Chains {
        let step =
            |types: &[&str]| -> Vec<String> { types.iter().map(|t| t.to_string()).collect() };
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

    fn empty() -> StandInDesign {
        StandInDesign::new("0123456789abcdef", StandInReader::new())
    }

    /// Write a star into `design`: one capability that satisfies three requirements, and a fourth requirement
    /// nothing satisfies.
    fn fill(design: &StandInDesign) {
        design.commit(|mut d| {
            for id in ["req:a", "req:b", "req:c", "req:lone"] {
                let properties = props! {"name" => id, "statement" => "It works."};
                d = d.with_record("Requirement", id, properties);
            }
            for to in ["req:a", "req:b", "req:c"] {
                d = d.with_link("SATISFIES", "cap:hub", to, props! {});
            }
            let properties = props! {"name" => "Hub", "description" => "Does it."};
            d.with_record("Capability", "cap:hub", properties)
        });
    }

    #[test]
    fn the_network_and_the_centrality_are_worked_out_from_the_reader_once() {
        let design = empty();
        fill(&design);
        let counter = ReadCounter::new();
        let view = design.view().with_counter(counter.clone());
        let results = StandInKept::over(&view).with_network(network_definition());

        let network = results.network().unwrap();
        assert_eq!(
            network.ids(),
            ["cap:hub", "req:a", "req:b", "req:c", "req:lone"]
        );
        assert_eq!(network.link_count(), 3);
        assert_eq!(network.record_type(0), "Capability");

        let measure = results.centrality().unwrap();
        // Every shortest path between two of the three requirements passes the capability: three pairs of the six
        // that four other records make.
        let hub = measure.of("cap:hub").unwrap();
        assert!((hub - 0.5).abs() < 1e-9, "{hub}");
        assert_eq!(measure.of("req:a"), Some(0.0));
        assert_eq!(measure.of("req:lone"), Some(0.0));
        assert_eq!(measure.of("nobody"), None);

        // Built once and held: a second ask reads nothing more, and answers the same network and measure.
        let reads = counter.total();
        assert!(reads > 0);
        assert!(Arc::ptr_eq(&network, &results.network().unwrap()));
        assert!(Arc::ptr_eq(&measure, &results.centrality().unwrap()));
        assert_eq!(counter.total(), reads);
    }

    #[test]
    fn it_answers_what_views_answers_on_the_same_view() {
        let design = empty();
        let views = Views::register(&design, definitions()).unwrap();
        fill(&design);

        let view = design.view();
        let real = views.of(&*view);
        let stand_in = StandInKept::over(&*view).with_network(network_definition());
        assert_eq!(stand_in.network().unwrap(), real.network().unwrap());
        assert_eq!(stand_in.centrality().unwrap(), real.centrality().unwrap());
        // A network of another definition: the requirements alone, which no link joins.
        let requirements = NetworkDefinition {
            member_types: vec!["Requirement".to_string()],
            ..network_definition()
        };
        let network = real.network_by(&requirements).unwrap();
        assert_eq!(network.ids(), ["req:a", "req:b", "req:c", "req:lone"]);
        assert_eq!(network.link_count(), 0);
        assert_eq!(stand_in.network_by(&requirements).unwrap(), network);
        for which in [
            Count::Records("Requirement"),
            Count::Records("Decision"),
            Count::Links("SATISFIES"),
        ] {
            assert_eq!(stand_in.count(which).unwrap(), real.count(which).unwrap());
        }
        // Given no definition of what withdraws a record, the withdrawn set is not worked out: both say no here, and
        // only the stand-in can be told otherwise.
        assert_eq!(stand_in.is_withdrawn("req:a"), real.is_withdrawn("req:a"));
    }

    #[test]
    fn a_count_is_counted_once_from_the_reader_unless_it_was_given() {
        let design = empty();
        fill(&design);
        let counter = ReadCounter::new();
        let view = design.view().with_counter(counter.clone());
        let results = StandInKept::over(&view).with_count(Count::Records("Capability"), 40);
        assert_eq!(results.count(Count::Records("Requirement")).unwrap(), 4);
        assert_eq!(results.count(Count::Records("Requirement")).unwrap(), 4);
        assert_eq!(results.count(Count::Links("SATISFIES")).unwrap(), 3);
        assert_eq!(results.count(Count::Links("SATISFIES")).unwrap(), 3);
        assert_eq!(counter.get(ReadKind::CountRecords), 1);
        assert_eq!(counter.get(ReadKind::LinksOfType), 1);
        // The count it was given is answered as given, and the reader is not asked.
        assert_eq!(results.count(Count::Records("Capability")).unwrap(), 40);
        assert_eq!(counter.total(), 2);
    }

    #[test]
    fn the_withdrawn_set_is_what_it_was_told_and_a_kept_result_is_the_first_kept() {
        let design = empty();
        fill(&design);
        let counter = ReadCounter::new();
        let view = design.view().with_counter(counter.clone());
        let results = StandInKept::over(&view).with_withdrawn(&["req:a"]);
        assert!(results.is_withdrawn("req:a").unwrap());
        assert!(!results.is_withdrawn("req:b").unwrap());

        assert_eq!(kept::<u32>(&results, "a number"), None);
        assert_eq!(*keep(&results, "a number", Arc::new(7u32)), 7);
        assert_eq!(*keep(&results, "a number", Arc::new(8u32)), 7);
        assert_eq!(kept::<u32>(&results, "a number").as_deref(), Some(&7));
        // Asked for as another type, nothing is answered.
        assert_eq!(kept::<String>(&results, "a number"), None);
        assert_eq!(counter.total(), 0, "none of these asks reads the design");
    }

    #[test]
    fn a_result_that_cannot_be_built_fails_the_ask_by_name() {
        let design = empty();
        fill(&design);

        let view = design.view();
        let none_given = StandInKept::over(&*view);
        assert!(matches!(
            none_given.network(),
            Err(ViewsError::NotBuilt {
                result: Derived::Network,
                failure: GraphError::Storage(_)
            })
        ));
        assert!(matches!(
            none_given.centrality(),
            Err(ViewsError::NotBuilt {
                result: Derived::Centrality,
                failure: GraphError::Storage(_)
            })
        ));

        // A reader whose stop signal is raised ends every stream as "stopped": no result is built from it.
        let stop = StopSignal::new();
        let stopped = design.view().with_stop(stop.clone());
        let results = StandInKept::over(&stopped).with_network(network_definition());
        stop.raise();
        let not_built = |result| ViewsError::NotBuilt {
            result,
            failure: GraphError::Stopped,
        };
        assert_eq!(results.network(), Err(not_built(Derived::Network)));
        assert_eq!(results.centrality(), Err(not_built(Derived::Centrality)));
        assert_eq!(
            results.count(Count::Links("SATISFIES")),
            Err(not_built(Derived::Counts))
        );
    }

    #[test]
    fn given_what_withdraws_a_record_the_withdrawn_set_is_worked_out_from_the_reader_once() {
        let decisions = || {
            StandInReader::new()
                .with_record(
                    "Decision",
                    "dec:drop",
                    props! {"name" => "Drop it", "status" => "accepted"},
                )
                .with_record(
                    "Decision",
                    "dec:maybe",
                    props! {"name" => "Maybe", "status" => "proposed"},
                )
                .with_link("OBSOLETES", "dec:drop", "req:old", props! {})
                .with_link("OBSOLETES", "dec:maybe", "req:kept", props! {})
        };
        let reader = decisions();
        // Given no definition it reads no decision, and the accepted one withdraws nothing here.
        assert!(!StandInKept::over(&reader).is_withdrawn("req:old").unwrap());
        assert_eq!(reader.counter().total(), 0);

        let results = StandInKept::over(&reader)
            .with_withdrawn_by(definitions().withdrawn)
            .with_withdrawn(&["req:told"]);
        assert!(results.is_withdrawn("req:old").unwrap());
        // Built on the first ask, from the decisions and the links out of the accepted one, and held.
        assert_eq!(reader.counter().get(ReadKind::RecordsOfType), 1);
        assert_eq!(reader.counter().get(ReadKind::LinksOut), 1);
        assert!(!results.is_withdrawn("req:kept").unwrap());
        assert!(!results.is_withdrawn("nobody").unwrap());
        // Told and given the definition, both hold.
        assert!(results.is_withdrawn("req:told").unwrap());
        assert_eq!(reader.counter().total(), 2);

        // A build that fails holds nothing and fails the ask by name, whichever record is asked about.
        let words = "the disk failed under the decisions";
        let failing = decisions().failing(ReadKind::RecordsOfType, Some("Decision"), words);
        let results = StandInKept::over(&failing)
            .with_withdrawn_by(definitions().withdrawn)
            .with_withdrawn(&["req:told"]);
        let not_built = |failure| {
            Err(ViewsError::NotBuilt {
                result: Derived::Withdrawn,
                failure,
            })
        };
        let storage = not_built(GraphError::Storage(words.to_string()));
        assert_eq!(results.is_withdrawn("req:told"), storage);
        assert_eq!(results.is_withdrawn("req:old"), storage);
        assert_eq!(failing.counter().total(), 2, "asked again, built again");
        let stopped = decisions();
        stopped.stop();
        let results = StandInKept::over(&stopped).with_withdrawn_by(definitions().withdrawn);
        assert_eq!(
            results.is_withdrawn("req:old"),
            not_built(GraphError::Stopped)
        );
    }

    #[test]
    fn given_what_withdraws_a_record_it_answers_what_views_answers_on_the_same_view() {
        let design = empty();
        let views = Views::register(&design, definitions()).unwrap();
        fill(&design);
        design.commit(|mut d| {
            for (id, status) in [("dec:drop", "accepted"), ("dec:maybe", "proposed")] {
                d = d.with_record("Decision", id, props! {"name" => id, "status" => status});
            }
            d.with_link("OBSOLETES", "dec:drop", "req:a", props! {})
                .with_link("OBSOLETES", "dec:maybe", "req:b", props! {})
        });

        let view = design.view();
        let real = views.of(&*view);
        let stand_in = StandInKept::over(&*view).with_withdrawn_by(definitions().withdrawn);
        for id in ["req:a", "req:b", "req:c", "nobody"] {
            assert_eq!(stand_in.is_withdrawn(id), real.is_withdrawn(id), "{id}");
        }
        assert_eq!(stand_in.is_withdrawn("req:a"), Ok(true));
    }

    /// The ids chained to a record are worked out from the reader by `views`' own code, once for each record asked
    /// about: over a view of a design the stand-in answers the result `Views` holds for that view, the same in
    /// everything it holds and in what it says made it. `Views` built its result two commits earlier and changed it
    /// in place at each commit since; the stand-in builds its own fresh from the last view. So this is also the
    /// check that a result moved forward through commits equals one built fresh, the rule's name, its version
    /// and the commit it is current at among what is compared.
    #[test]
    fn given_the_table_of_chains_it_answers_what_views_answers_after_commits() {
        let design = empty();
        let views = Views::register(&design, definitions()).unwrap();
        fill(&design);
        design.commit(|d| {
            let open = props! {"name" => "The first increment", "status" => "planned"};
            d.with_record("DesignEpoch", "epoch:one", open).with_link(
                "SCHEDULED_FOR",
                "req:a",
                "epoch:one",
                props! {},
            )
        });
        let first = design.view();
        let held = views.chained_to(&*first, "epoch:one").unwrap();
        let ids =
            |result: &ChainedTo| -> BTreeSet<String> { result.ids().map(str::to_string).collect() };
        let set =
            |ids: &[&str]| -> BTreeSet<String> { ids.iter().map(|id| id.to_string()).collect() };
        // The requirement, and the capability that satisfies it.
        assert_eq!(ids(&held), set(&["epoch:one", "req:a", "cap:hub"]));
        assert_eq!(views.builds(Derived::ChainedTo), 1);

        // Two commits: a file that realizes the capability, and a second requirement scheduled; then the first
        // requirement taken out of the plan.
        design.commit(|d| {
            d.with_record("Artifact", "art:hub", props! {"name" => "hub.rs"})
                .with_link("REALIZES", "art:hub", "cap:hub", props! {})
                .with_link("SCHEDULED_FOR", "req:lone", "epoch:one", props! {})
        });
        let second = design.view();
        let after_one = views.chained_to(&*second, "epoch:one").unwrap();
        assert_eq!(
            ids(&after_one),
            set(&["epoch:one", "req:a", "cap:hub", "art:hub", "req:lone"])
        );
        design.commit(|d| {
            d.without_link("SCHEDULED_FOR", "req:a", "epoch:one")
                .with_link("SCHEDULED_FOR", "req:b", "epoch:one", props! {})
        });
        let last = design.view();
        let moved = views.chained_to(&*last, "epoch:one").unwrap();
        assert_eq!(
            views.builds(Derived::ChainedTo),
            1,
            "moved at each commit, never built again"
        );

        let counter = ReadCounter::new();
        let counted = last.with_counter(counter.clone());
        let results = StandInKept::over(&counted).with_chains(chains_definition());
        let fresh = results.chained_to("epoch:one").unwrap();
        assert_eq!(moved, fresh);
        assert_eq!(
            ids(&fresh),
            set(&["epoch:one", "req:b", "req:lone", "cap:hub", "art:hub"])
        );
        let made_by = fresh.made_by();
        assert_eq!(
            (made_by.rule, made_by.version, made_by.current_at),
            (
                "the ids that touch an open increment",
                1,
                last.commit_number()
            )
        );
        assert_eq!(moved.made_by(), made_by);
        // Two scheduled requirements, and one capability that satisfies one of them: 1 + 3 * 2 + 2 * 1 asks.
        let asked = counter.total();
        assert_eq!((asked, counter.get(ReadKind::LinksIn)), (9, 9));
        // Asked again it is held, for each record asked about; another record is built on its own first ask.
        assert_eq!(results.chained_to("epoch:one").unwrap(), fresh);
        assert_eq!(counter.total(), asked);
        assert_eq!(results.chained_to("epoch:none").unwrap().count(), 1);
        assert_eq!(counter.total(), asked + 1);
        // The views of the two commits before still answer as each was.
        assert_eq!(views.chained_to(&*first, "epoch:one").unwrap(), held);
        assert_eq!(views.chained_to(&*second, "epoch:one").unwrap(), after_one);
    }

    #[test]
    fn given_no_table_of_chains_or_a_stopped_reader_the_ask_fails_by_name() {
        let design = empty();
        fill(&design);
        let view = design.view();
        let none = StandInKept::over(&*view);
        let failed = none.chained_to("epoch:one").unwrap_err();
        assert_eq!(
            failed.to_string(),
            "the ids chained to a record could not be built from the view: the stand-in was given no table of \
             chains"
        );
        let stop = StopSignal::new();
        let stopped = view.with_stop(stop.clone());
        stop.raise();
        let results = StandInKept::over(&stopped).with_chains(chains_definition());
        assert_eq!(
            results.chained_to("epoch:one").unwrap_err(),
            ViewsError::NotBuilt {
                result: Derived::ChainedTo,
                failure: GraphError::Stopped,
            }
        );
    }
}
