//! The state `graph` attaches to a view: one slot per result, each empty or holding the result as of that view's
//! commit (detailed design 4, `state.rs`). A slot is built the first time it is asked for on a view; two callers
//! asking at once both wait for the one build (choice V4). A build that fails fills nothing.
//!
//! Building a slot and moving the slots forward only read, so each takes the read asks of `graph`
//! (`&dyn Reader`) and no view: the view the state is attached to is named by `Views`, which attaches it, and by
//! the consumer `graph` calls at each commit. A test builds and moves a state against a stand-in reader, with a
//! read made to fail or the reader stopped.

use std::any::Any;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use graph::{Changes, GraphError, Reader};

use crate::centrality::Centrality;
use crate::chains::ChainedTo;
use crate::counts::{Count, Counts};
use crate::network::{Network, NetworkDefinition};
use crate::{Chains, Definitions, Views, ViewsError, Withdrawn};

/// The results `views` keeps (choice V6), by name: what a failure names, and what a build counter counts. A
/// record's neighbours is an ask that keeps no state (choice V2), so it is not one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Derived {
    /// Records of one type, and links of one type.
    Counts,
    /// The records an accepted decision withdraws.
    Withdrawn,
    /// The design network (choice V3).
    Network,
    /// The centrality measure over the design network (choice V5).
    Centrality,
    /// The ids chained to a record, by the table of chains `kinds` hands in.
    ChainedTo,
}

impl Derived {
    /// The result's name, as a failure gives it.
    pub fn name(self) -> &'static str {
        match self {
            Derived::Counts => "the counts",
            Derived::Withdrawn => "the withdrawn set",
            Derived::Network => "the design network",
            Derived::Centrality => "the centrality measure",
            Derived::ChainedTo => "the ids chained to a record",
        }
    }
}

impl fmt::Display for Derived {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// One build counter per result, across every view of an open design (detailed design 4, section 7: reflow2's
/// `betweenness_builds` and the rest, kept for tests). A count built for one more type is one more build of the
/// counts, and the ids chained to one more record are one more build of those.
#[derive(Debug, Default)]
pub(crate) struct Builds([AtomicU64; 5]);

impl Builds {
    fn counted(&self, result: Derived) {
        self.0[result as usize].fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn get(&self, result: Derived) -> u64 {
        self.0[result as usize].load(Ordering::Relaxed)
    }
}

impl Views {
    /// How many times `result` has been built from a view since the design was put together, for tests: a result
    /// read from a slot, or moved forward at a commit, is not built.
    pub fn builds(&self, result: Derived) -> u64 {
        self.builds.get(result)
    }
}

/// Take a slot's lock. A build that panicked left the slot as it was, so a poisoned lock is still sound to use.
pub(crate) fn lock<T>(slot: &Mutex<T>) -> MutexGuard<'_, T> {
    slot.lock().unwrap_or_else(PoisonError::into_inner)
}

/// One slot per kept result.
#[derive(Debug, Default)]
pub(crate) struct ViewsState {
    counts: Mutex<Counts>,
    withdrawn: Mutex<Option<Arc<BTreeSet<String>>>>,
    network: Mutex<Option<Arc<Network>>>,
    centrality: Mutex<Option<Arc<Centrality>>>,
    /// The ids chained to each record asked about so far, by the record's id.
    chained: Mutex<BTreeMap<String, ChainedTo>>,
    /// What a user of `views` keeps with this view, by the name it keeps it under (interface 14, section 2). Never
    /// moved forward: the state of the next commit starts with none.
    kept: Mutex<BTreeMap<&'static str, Arc<dyn Any + Send + Sync>>>,
}

impl ViewsState {
    /// What is kept under `name`, when it is a `T`.
    pub(crate) fn kept<T: Any + Send + Sync>(&self, name: &'static str) -> Option<Arc<T>> {
        let kept = lock(&self.kept).get(name).cloned()?;
        kept.downcast::<T>().ok()
    }

    /// Keep `result` under `name` unless something is kept there already; answers what is kept there now, when it
    /// is a `T`, and `result` itself when what was kept first is of another type.
    pub(crate) fn keep<T: Any + Send + Sync>(&self, name: &'static str, result: Arc<T>) -> Arc<T> {
        let mut kept = lock(&self.kept);
        let there = kept
            .entry(name)
            .or_insert_with(|| Arc::clone(&result) as Arc<dyn Any + Send + Sync>);
        Arc::clone(there).downcast::<T>().unwrap_or(result)
    }

    /// What is kept under `name`, whatever its type.
    pub(crate) fn kept_any(&self, name: &'static str) -> Option<Arc<dyn Any + Send + Sync>> {
        lock(&self.kept).get(name).cloned()
    }

    /// Keep `result` under `name` unless something is kept there already; answers what is kept there now, whatever
    /// its type.
    pub(crate) fn keep_any(
        &self,
        name: &'static str,
        result: Arc<dyn Any + Send + Sync>,
    ) -> Arc<dyn Any + Send + Sync> {
        Arc::clone(lock(&self.kept).entry(name).or_insert(result))
    }

    /// The withdrawn set as of `view`'s commit, built on the first ask.
    pub(crate) fn withdrawn(
        &self,
        view: &dyn Reader,
        def: &Withdrawn,
        builds: &Builds,
    ) -> Result<Arc<BTreeSet<String>>, ViewsError> {
        let mut slot = lock(&self.withdrawn);
        if let Some(set) = slot.as_ref() {
            return Ok(Arc::clone(set));
        }
        let built = Arc::new(def.build(view).map_err(|failure| ViewsError::NotBuilt {
            result: Derived::Withdrawn,
            failure,
        })?);
        builds.counted(Derived::Withdrawn);
        *slot = Some(Arc::clone(&built));
        Ok(built)
    }

    /// One count as of `view`'s commit, counted on the first ask for its type.
    pub(crate) fn count(
        &self,
        view: &dyn Reader,
        which: Count<'_>,
        builds: &Builds,
    ) -> Result<u64, ViewsError> {
        let mut slot = lock(&self.counts);
        if let Some(n) = slot.held(which) {
            return Ok(n);
        }
        let n = slot
            .build(view, which)
            .map_err(|failure| ViewsError::NotBuilt {
                result: Derived::Counts,
                failure,
            })?;
        builds.counted(Derived::Counts);
        Ok(n)
    }

    /// The design network as of `view`'s commit, built on the first ask.
    pub(crate) fn network(
        &self,
        view: &dyn Reader,
        def: &NetworkDefinition,
        builds: &Builds,
    ) -> Result<Arc<Network>, ViewsError> {
        let mut slot = lock(&self.network);
        if let Some(network) = slot.as_ref() {
            return Ok(Arc::clone(network));
        }
        let built =
            Arc::new(
                Network::build(view, def).map_err(|failure| ViewsError::NotBuilt {
                    result: Derived::Network,
                    failure,
                })?,
            );
        builds.counted(Derived::Network);
        *slot = Some(Arc::clone(&built));
        Ok(built)
    }

    /// The centrality measure as of `view`'s commit, built from the design network on the first ask. The
    /// measure's slot is held while the network is asked for, never the other way round.
    pub(crate) fn centrality(
        &self,
        view: &dyn Reader,
        def: &NetworkDefinition,
        builds: &Builds,
    ) -> Result<Arc<Centrality>, ViewsError> {
        let mut slot = lock(&self.centrality);
        if let Some(measure) = slot.as_ref() {
            return Ok(Arc::clone(measure));
        }
        let network = self.network(view, def, builds)?;
        let Some(measure) = Centrality::over(network, &|| view.is_stopped()) else {
            return Err(ViewsError::NotBuilt {
                result: Derived::Centrality,
                failure: GraphError::Stopped,
            });
        };
        let built = Arc::new(measure);
        builds.counted(Derived::Centrality);
        *slot = Some(Arc::clone(&built));
        Ok(built)
    }

    /// The ids chained to the record `end` as of `view`'s commit, built on the first ask for that record. A second
    /// caller asking while one is built waits for it, whichever record it asks about.
    pub(crate) fn chained_to(
        &self,
        view: &dyn Reader,
        def: &Chains,
        end: &str,
        builds: &Builds,
    ) -> Result<ChainedTo, ViewsError> {
        let mut slot = lock(&self.chained);
        if let Some(held) = slot.get(end) {
            return Ok(held.clone());
        }
        let built = def
            .build(view, end)
            .map_err(|failure| ViewsError::NotBuilt {
                result: Derived::ChainedTo,
                failure,
            })?;
        builds.counted(Derived::ChainedTo);
        slot.insert(end.to_string(), built.clone());
        Ok(built)
    }

    /// This state moved forward by one commit: each held slot moved or kept, or every slot emptied when everything
    /// may have changed (section 3). A slot that cannot be moved forward fails the whole state, naming it; `graph`
    /// then drops the state, every slot is built again on its next ask, and the commit stands (interface 5,
    /// rule 2).
    // An in-step consumer answers `graph` with a state or a failure, not both (interface 5, section 5), so one slot
    // cannot be emptied and reported while the others are kept: the failure is reported, naming the result, and
    // every slot is emptied (detailed design 4, section 3, as the owner settled it on 2026-12-07).
    pub(crate) fn moved_forward(
        &self,
        changes: &Changes,
        after: &dyn Reader,
        defs: &Definitions,
    ) -> Result<ViewsState, ViewsError> {
        let Changes::List(list) = changes else {
            return Ok(ViewsState::default());
        };

        let counts =
            lock(&self.counts)
                .forward(list)
                .map_err(|failure| ViewsError::NotMovedForward {
                    result: Derived::Counts,
                    failure,
                })?;

        let held = lock(&self.withdrawn).clone();
        let withdrawn = match held {
            None => None,
            Some(set) => Some(Arc::new(
                defs.withdrawn.forward(&set, list, after).map_err(|e| {
                    ViewsError::NotMovedForward {
                        result: Derived::Withdrawn,
                        failure: e.to_string(),
                    }
                })?,
            )),
        };

        // The network is kept or dropped whole, and the centrality with it (choices V3 and V5).
        let kept = !defs.network.touched_by(list);
        let network = lock(&self.network).clone().filter(|_| kept);
        let centrality = lock(&self.centrality).clone().filter(|_| kept);

        // The ids chained to each record held are changed in place by the entries that change them; a list that
        // changes none of them reads nothing and copies nothing.
        let held = lock(&self.chained).clone();
        let chained =
            defs.chains
                .forward(&held, list, after)
                .map_err(|e| ViewsError::NotMovedForward {
                    result: Derived::ChainedTo,
                    failure: e.to_string(),
                })?;

        Ok(ViewsState {
            counts: Mutex::new(counts),
            withdrawn: Mutex::new(withdrawn),
            network: Mutex::new(network),
            centrality: Mutex::new(centrality),
            chained: Mutex::new(chained),
            // A kept result is worked out from one view and is not known to hold for the next.
            kept: Mutex::default(),
        })
    }
}

#[cfg(test)]
mod tests {
    use graph::stand_in::StandInReader;
    use graph::{Change, ChangeList, CommitNumber, ReadKind, props};

    use super::*;

    fn definitions() -> Definitions {
        Definitions {
            withdrawn: Withdrawn {
                by_type: "Decision".into(),
                property: "status".into(),
                value: "accepted".into(),
                link_type: "OBSOLETES".into(),
            },
            network: NetworkDefinition {
                member_types: vec!["Capability".into(), "Requirement".into()],
                coupling_types: vec!["SATISFIES".into()],
                review_prefix: "decision:ack:".into(),
            },
            chains: Chains::default(),
        }
    }

    /// A made-up design held by a stand-in reader: one capability that satisfies three requirements, and one
    /// decision, of the status given, that names the third requirement as withdrawn.
    fn design(decision_status: &str) -> StandInReader {
        let mut design = StandInReader::new()
            .with_record("Capability", "cap:hub", props! {"name" => "Hub"})
            .with_record(
                "Decision",
                "dec:drop",
                props! {"name" => "Drop it", "status" => decision_status},
            )
            .with_link("OBSOLETES", "dec:drop", "req:c", props! {});
        for id in ["req:a", "req:b", "req:c"] {
            design = design
                .with_record("Requirement", id, props! {"name" => id})
                .with_link("SATISFIES", "cap:hub", id, props! {});
        }
        design
    }

    fn list(entries: Vec<Change>) -> Changes {
        Changes::List(ChangeList {
            before: CommitNumber::new(1),
            after: CommitNumber::new(2),
            entries,
        })
    }

    fn not_built(result: Derived, failure: GraphError) -> ViewsError {
        ViewsError::NotBuilt { result, failure }
    }

    /// Every result a state keeps: the withdrawn set, four counts, the network and the measure.
    type Results = (
        Arc<BTreeSet<String>>,
        [u64; 4],
        Arc<Network>,
        Arc<Centrality>,
    );

    /// Ask a state for every result it keeps, through `reader`.
    fn all(state: &ViewsState, reader: &StandInReader, builds: &Builds) -> Results {
        let defs = definitions();
        let counts = [
            Count::Records("Requirement"),
            Count::Records("Decision"),
            Count::Links("SATISFIES"),
            Count::Links("OBSOLETES"),
        ]
        .map(|which| state.count(reader, which, builds).unwrap());
        (
            state.withdrawn(reader, &defs.withdrawn, builds).unwrap(),
            counts,
            state.network(reader, &defs.network, builds).unwrap(),
            state.centrality(reader, &defs.network, builds).unwrap(),
        )
    }

    #[test]
    fn each_result_is_built_once_from_a_stand_in_reader_and_held() {
        let reader = design("accepted");
        let (state, builds) = (ViewsState::default(), Builds::default());
        let (withdrawn, counts, network, measure) = all(&state, &reader, &builds);
        assert_eq!(withdrawn.iter().collect::<Vec<_>>(), ["req:c"]);
        assert_eq!(counts, [3, 1, 3, 1]);
        assert_eq!(network.ids(), ["cap:hub", "req:a", "req:b", "req:c"]);
        assert_eq!(network.link_count(), 3);
        // Every shortest path between two of the three requirements passes the capability.
        let hub = measure.of("cap:hub").unwrap();
        assert!((hub - 1.0).abs() < 1e-9, "{hub}");
        assert_eq!(measure.of("req:a"), Some(0.0));
        assert_eq!(
            [
                Derived::Counts,
                Derived::Withdrawn,
                Derived::Network,
                Derived::Centrality
            ]
            .map(|result| builds.get(result)),
            [4, 1, 1, 1]
        );

        // Asked again, every slot is read: no read of the design, no build, and the same results.
        let reads = reader.counter().total();
        let again = all(&state, &reader, &builds);
        assert!(Arc::ptr_eq(&withdrawn, &again.0));
        assert_eq!(counts, again.1);
        assert!(Arc::ptr_eq(&network, &again.2));
        assert!(Arc::ptr_eq(&measure, &again.3));
        assert_eq!(reader.counter().total(), reads);
        assert_eq!(builds.get(Derived::Counts), 4);
    }

    #[test]
    fn a_read_that_fails_fails_the_build_by_name_with_the_storage_failures_words_and_fills_nothing()
    {
        let words = "the disk failed under the design";
        let failing = design("accepted")
            .failing(ReadKind::RecordsOfType, None, words)
            .failing(ReadKind::CountRecords, None, words)
            .failing(ReadKind::LinksOfType, None, words);
        let defs = definitions();
        let (state, builds) = (ViewsState::default(), Builds::default());
        let storage = || GraphError::Storage(words.to_string());

        let withdrawn = state.withdrawn(&failing, &defs.withdrawn, &builds);
        assert_eq!(withdrawn, Err(not_built(Derived::Withdrawn, storage())));
        assert_eq!(
            withdrawn.unwrap_err().to_string(),
            format!("the withdrawn set could not be built from the view: {words}")
        );
        for which in [Count::Records("Requirement"), Count::Links("SATISFIES")] {
            let count = state.count(&failing, which, &builds);
            assert_eq!(count, Err(not_built(Derived::Counts, storage())));
            assert_eq!(
                count.unwrap_err().to_string(),
                format!("the counts could not be built from the view: {words}")
            );
        }
        let network = state.network(&failing, &defs.network, &builds);
        assert_eq!(network, Err(not_built(Derived::Network, storage())));
        assert_eq!(
            network.unwrap_err().to_string(),
            format!("the design network could not be built from the view: {words}")
        );
        // The measure is built from the network, so the network's failure is met on the way; `Views::centrality`
        // names the measure in its place.
        assert_eq!(
            state.centrality(&failing, &defs.network, &builds),
            Err(not_built(Derived::Network, storage()))
        );
        for result in [
            Derived::Counts,
            Derived::Withdrawn,
            Derived::Network,
            Derived::Centrality,
        ] {
            assert_eq!(builds.get(result), 0, "{result} was not built");
        }

        // No slot was filled by a failed build: asked through a reader that answers, each is built from it.
        let reader = design("accepted");
        let (withdrawn, counts, network, _) = all(&state, &reader, &builds);
        assert_eq!(withdrawn.len(), 1);
        assert_eq!(counts, [3, 1, 3, 1]);
        assert_eq!(network.len(), 4);
        assert_eq!(builds.get(Derived::Centrality), 1);
    }

    #[test]
    fn a_stopped_reader_builds_no_result_and_the_centrality_ends_between_two_sources() {
        let defs = definitions();
        let (state, builds) = (ViewsState::default(), Builds::default());
        let stopped = design("accepted");
        stopped.stop();
        let ended = |result| not_built(result, GraphError::Stopped);
        assert_eq!(
            state
                .withdrawn(&stopped, &defs.withdrawn, &builds)
                .unwrap_err(),
            ended(Derived::Withdrawn)
        );
        assert_eq!(
            state
                .count(&stopped, Count::Links("SATISFIES"), &builds)
                .unwrap_err(),
            ended(Derived::Counts)
        );
        assert_eq!(
            state.network(&stopped, &defs.network, &builds).unwrap_err(),
            ended(Derived::Network)
        );
        // A count of records is one ask and no stream, and still answers, as a stopped view's does.
        assert_eq!(
            state.count(&stopped, Count::Records("Requirement"), &builds),
            Ok(3)
        );

        // The measure reads nothing while it is worked out: with the network held, a reader stopped before the
        // first source ends it, and no read is made.
        let reader = design("accepted");
        state.network(&reader, &defs.network, &builds).unwrap();
        let reads = reader.counter().total();
        reader.stop();
        assert_eq!(
            state
                .centrality(&reader, &defs.network, &builds)
                .unwrap_err(),
            ended(Derived::Centrality)
        );
        assert_eq!(reader.counter().total(), reads);
        assert_eq!(builds.get(Derived::Centrality), 0);

        // Stopped as the second ask is made, part-way through the network's build: nothing is held.
        let part_way = design("accepted").stopped_from_read(2);
        let fresh = ViewsState::default();
        assert_eq!(
            fresh
                .network(&part_way, &defs.network, &builds)
                .unwrap_err(),
            ended(Derived::Network)
        );
        assert_eq!(builds.get(Derived::Network), 1, "only the build above");
    }

    #[test]
    fn a_state_moved_forward_against_a_stand_in_reader_equals_one_built_fresh_from_it() {
        let defs = definitions();
        let (state, builds) = (ViewsState::default(), Builds::default());
        let before = design("proposed");
        let (withdrawn, counts, network, measure) = all(&state, &before, &builds);
        assert!(withdrawn.is_empty());
        assert_eq!(counts, [3, 1, 3, 1]);

        // The decision is accepted and a second one is written: no member of the network is made or deleted.
        let after = design("accepted").with_record(
            "Decision",
            "dec:other",
            props! {"name" => "Another", "status" => "proposed"},
        );
        let changes = list(vec![
            Change::RecordChanged {
                record_type: "Decision".into(),
                id: "dec:drop".into(),
                properties: vec!["status".into()],
            },
            Change::RecordCreated {
                record_type: "Decision".into(),
                id: "dec:other".into(),
            },
        ]);
        let moved = state.moved_forward(&changes, &after, &defs).unwrap();
        // Moving forward read the links of the two decisions the list names, and what they name: no whole type.
        let counter = after.counter();
        assert_eq!(counter.get(ReadKind::RecordsOfType), 0);
        assert_eq!(counter.get(ReadKind::LinksOfType), 0);
        assert_eq!(counter.get(ReadKind::CountRecords), 0);
        let (reads, built) = (counter.total(), builds.get(Derived::Counts));
        let held = all(&moved, &after, &builds);
        assert_eq!(counter.total(), reads, "every slot was held, moved");
        assert_eq!(builds.get(Derived::Counts), built);
        assert_eq!(held.0.iter().collect::<Vec<_>>(), ["req:c"]);
        assert_eq!(held.1, [3, 2, 3, 1]);
        assert!(Arc::ptr_eq(&held.2, &network), "the network was kept");
        assert!(Arc::ptr_eq(&held.3, &measure), "and the measure with it");
        let fresh = all(&ViewsState::default(), &after, &builds);
        assert_eq!((&held.0, held.1, &held.2), (&fresh.0, fresh.1, &fresh.2));
        assert_eq!(held.3, fresh.3);
        // The state before is as it was: a view of the commit before still answers from it.
        assert!(all(&state, &before, &builds).0.is_empty());

        // A requirement is made: the network and the measure are dropped, and built again from the reader.
        let grown = design("accepted")
            .with_record(
                "Decision",
                "dec:other",
                props! {"name" => "Another", "status" => "proposed"},
            )
            .with_record("Requirement", "req:d", props! {"name" => "req:d"});
        let changes = list(vec![Change::RecordCreated {
            record_type: "Requirement".into(),
            id: "req:d".into(),
        }]);
        let moved = moved.moved_forward(&changes, &grown, &defs).unwrap();
        let built = builds.get(Derived::Network);
        let held = all(&moved, &grown, &builds);
        assert_eq!(builds.get(Derived::Network), built + 1);
        assert_eq!(held.1, [4, 2, 3, 1]);
        assert_eq!(
            held.2.ids(),
            ["cap:hub", "req:a", "req:b", "req:c", "req:d"]
        );
        let fresh = all(&ViewsState::default(), &grown, &builds);
        assert_eq!((&held.0, held.1, &held.2), (&fresh.0, fresh.1, &fresh.2));
        assert_eq!(held.3, fresh.3);

        // "Everything may have changed" empties every slot and reads nothing.
        let reads = grown.counter().total();
        let everything = Changes::EverythingMayHaveChanged {
            before: CommitNumber::new(2),
            after: CommitNumber::new(3),
        };
        let emptied = moved.moved_forward(&everything, &grown, &defs).unwrap();
        assert_eq!(grown.counter().total(), reads);
        let built = builds.get(Derived::Withdrawn);
        all(&emptied, &grown, &builds);
        assert_eq!(builds.get(Derived::Withdrawn), built + 1);
    }

    #[test]
    fn a_read_that_fails_or_is_stopped_while_moving_forward_fails_the_state_naming_the_result() {
        let defs = definitions();
        let (state, builds) = (ViewsState::default(), Builds::default());
        all(&state, &design("proposed"), &builds);
        let changes = list(vec![Change::RecordChanged {
            record_type: "Decision".into(),
            id: "dec:drop".into(),
            properties: vec!["status".into()],
        }]);

        let words = "the disk failed under the links";
        let failing = design("accepted").failing(ReadKind::LinksOut, Some("OBSOLETES"), words);
        let failed = state.moved_forward(&changes, &failing, &defs).unwrap_err();
        assert_eq!(
            failed,
            ViewsError::NotMovedForward {
                result: Derived::Withdrawn,
                failure: words.to_string(),
            }
        );
        assert_eq!(
            failed.to_string(),
            format!("the withdrawn set could not be moved forward: {words}")
        );

        let stopped = design("accepted");
        stopped.stop();
        let ended = state.moved_forward(&changes, &stopped, &defs).unwrap_err();
        assert_eq!(
            ended,
            ViewsError::NotMovedForward {
                result: Derived::Withdrawn,
                failure: GraphError::Stopped.to_string(),
            }
        );

        // A state none of whose slots is held has nothing to move, and reads nothing.
        let reads = failing.counter().total();
        let empty = ViewsState::default();
        assert!(empty.moved_forward(&changes, &failing, &defs).is_ok());
        assert_eq!(failing.counter().total(), reads);
    }
}
