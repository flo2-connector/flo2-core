//! A stand-in for the kept results, for tests: it answers [`Kept`] over any reader, with no open design and
//! nothing registered. A module that reads the kept results through `&dyn Kept` is tested alone against it. It is
//! built only with the `stand-in` feature, which a module turns on for its tests.
//!
//! What it works out as `views` does, by `views`' own code:
//!
//! - **the design network**, from the reader and the definition it was given, built on the first ask and held;
//! - **the centrality measure** over that network, built on the first ask and held, and ended as "stopped" when
//!   the reader says it is stopped between two sources;
//! - **a count**, counted from the reader on the first ask for a type and held, unless it was given the answer;
//! - **the withdrawn set**, when it was given what withdraws a record ([`StandInKept::with_withdrawn_by`]): built
//!   from the reader on the first ask and held;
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
//! - **Nothing is moved forward.** It is over one reader as of one commit: no list of changes reaches it, and what
//!   it holds or keeps is never dropped.
//! - **It counts no build** ([`Views::builds`](crate::Views::builds) is asked of `Views` only).

use std::any::Any;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use graph::{GraphError, Reader};

use crate::centrality::Centrality;
use crate::counts::{Count, Counts};
use crate::network::{Network, NetworkDefinition};
use crate::state::lock;
use crate::{Derived, Kept, ViewsError, Withdrawn};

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
        slot.build(self.reader, which)
            .map_err(|failure| ViewsError::NotBuilt {
                result: Derived::Counts,
                failure,
            })
    }

    fn network(&self) -> Result<Arc<Network>, ViewsError> {
        self.built_network()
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

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use graph::stand_in::StandInReader;
    use graph::{Design, Expect, ReadCounter, ReadKind, StopSignal, WriterFacts, props};

    use crate::{Definitions, Views, keep, kept};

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
        }
    }

    fn empty() -> Design {
        Design::in_memory(schema::the_schema(), "0123456789abcdef", "test").unwrap()
    }

    /// Write a star into `design`: one capability that satisfies three requirements, and a fourth requirement
    /// nothing satisfies.
    fn fill(design: &Design) {
        let mut batch = design
            .batch(Duration::from_secs(1), WriterFacts::nobody("test"))
            .unwrap();
        for id in ["req:a", "req:b", "req:c", "req:lone"] {
            let properties = props! {"name" => id, "statement" => "It works."};
            batch
                .put_record("Requirement", id, properties, Expect::New)
                .unwrap();
        }
        let properties = props! {"name" => "Hub", "description" => "Does it."};
        batch
            .put_record("Capability", "cap:hub", properties, Expect::New)
            .unwrap();
        for to in ["req:a", "req:b", "req:c"] {
            batch
                .put_link(
                    "SATISFIES",
                    "Capability",
                    "cap:hub",
                    "Requirement",
                    to,
                    props! {},
                )
                .unwrap();
        }
        batch.commit().unwrap();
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
        let real = views.of(&view);
        let stand_in = StandInKept::over(&view).with_network(network_definition());
        assert_eq!(stand_in.network().unwrap(), real.network().unwrap());
        assert_eq!(stand_in.centrality().unwrap(), real.centrality().unwrap());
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
        let none_given = StandInKept::over(&view);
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
        let mut batch = design
            .batch(Duration::from_secs(1), WriterFacts::nobody("test"))
            .unwrap();
        for (id, status) in [("dec:drop", "accepted"), ("dec:maybe", "proposed")] {
            let properties = props! {
                "name" => id, "status" => status, "rationale" => "r", "question" => "q", "decision" => "d"
            };
            batch
                .put_record("Decision", id, properties, Expect::New)
                .unwrap();
        }
        for (from, to) in [("dec:drop", "req:a"), ("dec:maybe", "req:b")] {
            batch
                .put_link("OBSOLETES", "Decision", from, "Requirement", to, props! {})
                .unwrap();
        }
        batch.commit().unwrap();

        let view = design.view();
        let real = views.of(&view);
        let stand_in = StandInKept::over(&view).with_withdrawn_by(definitions().withdrawn);
        for id in ["req:a", "req:b", "req:c", "nobody"] {
            assert_eq!(stand_in.is_withdrawn(id), real.is_withdrawn(id), "{id}");
        }
        assert_eq!(stand_in.is_withdrawn("req:a"), Ok(true));
    }
}
