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
use crate::network::{KeptNetwork, Network, NetworkDefinition};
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

/// One kept result: what is held, and the lock of the one caller that builds it. What is held is locked only to read it
/// or to put it there, so a commit, which reads every slot, never waits for a build (build 8, step 10: with one lock
/// for both, every write to a design waited for the measure a `propagate_from` was working out, up to 4 seconds).
#[derive(Debug, Default)]
struct Slot<T> {
    held: Mutex<T>,
    building: Mutex<()>,
}

impl<T: Clone> Slot<T> {
    fn of(held: T) -> Self {
        Self {
            held: Mutex::new(held),
            building: Mutex::default(),
        }
    }

    /// What is held now.
    fn now(&self) -> T {
        lock(&self.held).clone()
    }

    /// What `held` finds in the slot, or else `build`, put there by `put`. The first caller builds and the others wait
    /// for it (choice V4); a build that fails puts nothing there, and the next builds again.
    fn or_built<A>(
        &self,
        held: impl Fn(&T) -> Option<A>,
        build: impl FnOnce() -> Result<A, ViewsError>,
        put: impl FnOnce(&mut T, &A),
    ) -> Result<A, ViewsError> {
        if let Some(answer) = held(&lock(&self.held)) {
            return Ok(answer);
        }
        let _the_one_that_builds = lock(&self.building);
        if let Some(answer) = held(&lock(&self.held)) {
            return Ok(answer);
        }
        let built = build()?;
        put(&mut lock(&self.held), &built);
        Ok(built)
    }
}

/// One slot per kept result.
#[derive(Debug, Default)]
pub(crate) struct ViewsState {
    counts: Slot<Counts>,
    withdrawn: Slot<Option<Arc<BTreeSet<String>>>>,
    network: Slot<Option<KeptNetwork>>,
    /// Shared with the state of the next commit when that keeps the network, so that a measure being worked out as the
    /// commit is made serves both.
    centrality: Arc<Slot<Option<Arc<Centrality>>>>,
    /// The ids chained to each record asked about so far, by the record's id.
    chained: Slot<BTreeMap<String, ChainedTo>>,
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
        self.withdrawn.or_built(
            Option::clone,
            || {
                let built = def.build(view).map_err(|failure| ViewsError::NotBuilt {
                    result: Derived::Withdrawn,
                    failure,
                })?;
                builds.counted(Derived::Withdrawn);
                Ok(Arc::new(built))
            },
            |slot, built| *slot = Some(Arc::clone(built)),
        )
    }

    /// One count as of `view`'s commit, counted on the first ask for its type.
    pub(crate) fn count(
        &self,
        view: &dyn Reader,
        which: Count<'_>,
        builds: &Builds,
    ) -> Result<u64, ViewsError> {
        self.counts.or_built(
            |counts| counts.held(which),
            || {
                let n = Counts::counted(view, which).map_err(|failure| ViewsError::NotBuilt {
                    result: Derived::Counts,
                    failure,
                })?;
                builds.counted(Derived::Counts);
                Ok(n)
            },
            |counts, n| counts.hold(which, *n),
        )
    }

    /// The design network as of `view`'s commit, built on the first ask.
    pub(crate) fn network(
        &self,
        view: &dyn Reader,
        def: &NetworkDefinition,
        builds: &Builds,
    ) -> Result<Arc<Network>, ViewsError> {
        let kept = self.network.or_built(
            Option::clone,
            || {
                let built =
                    KeptNetwork::build(view, def).map_err(|failure| ViewsError::NotBuilt {
                        result: Derived::Network,
                        failure,
                    })?;
                builds.counted(Derived::Network);
                Ok(built)
            },
            |slot, built| *slot = Some(built.clone()),
        )?;
        Ok(kept.network)
    }

    /// The centrality measure as of `view`'s commit, built from the design network on the first ask. The
    /// one that builds the measure asks for the network, never the other way round.
    pub(crate) fn centrality(
        &self,
        view: &dyn Reader,
        def: &NetworkDefinition,
        builds: &Builds,
    ) -> Result<Arc<Centrality>, ViewsError> {
        self.centrality.or_built(
            Option::clone,
            || {
                let network = self.network(view, def, builds)?;
                let Some(measure) = Centrality::over(network, &|| view.is_stopped()) else {
                    return Err(ViewsError::NotBuilt {
                        result: Derived::Centrality,
                        failure: GraphError::Stopped,
                    });
                };
                builds.counted(Derived::Centrality);
                Ok(Arc::new(measure))
            },
            |slot, built| *slot = Some(Arc::clone(built)),
        )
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
        self.chained.or_built(
            |chained| chained.get(end).cloned(),
            || {
                let built = def
                    .build(view, end)
                    .map_err(|failure| ViewsError::NotBuilt {
                        result: Derived::ChainedTo,
                        failure,
                    })?;
                builds.counted(Derived::ChainedTo);
                Ok(built)
            },
            |chained, built| {
                chained.insert(end.to_string(), built.clone());
            },
        )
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
            self.counts
                .now()
                .forward(list)
                .map_err(|failure| ViewsError::NotMovedForward {
                    result: Derived::Counts,
                    failure,
                })?;

        let held = self.withdrawn.now();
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

        // The network is kept or dropped whole, and the centrality with it (choices V3 and V5): kept when the list
        // leaves the network as it was, which the kept network tells from the list with no read. The measure is
        // worked out over the network and nothing else, so it stands exactly while the network it was worked out
        // over is the one kept, and one being worked out now stands with it when it is done.
        let network = self
            .network
            .now()
            .and_then(|kept| kept.forward(&defs.network, list));
        let centrality = match &network {
            Some(_) => Arc::clone(&self.centrality),
            None => Arc::default(),
        };

        // The ids chained to each record held are changed in place by the entries that change them; a list that
        // changes none of them reads nothing and copies nothing.
        let held = self.chained.now();
        let chained =
            defs.chains
                .forward(&held, list, after)
                .map_err(|e| ViewsError::NotMovedForward {
                    result: Derived::ChainedTo,
                    failure: e.to_string(),
                })?;

        Ok(ViewsState {
            counts: Slot::of(counts),
            withdrawn: Slot::of(withdrawn),
            network: Slot::of(network),
            centrality,
            chained: Slot::of(chained),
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

    /// A commit made while the measure is being worked out does not wait for it, and when the commit leaves the network
    /// as it was, the one measure serves both states: nobody works it out a second time.
    #[test]
    fn a_commit_does_not_wait_for_a_measure_being_worked_out_and_shares_it_while_the_network_is_kept()
     {
        use std::sync::mpsc::channel;
        use std::time::Duration;
        const LIMIT: Duration = Duration::from_secs(30);

        let defs = definitions();
        let (state, builds) = (ViewsState::default(), Builds::default());
        let reader = design("accepted");
        let network = state.network(&reader, &defs.network, &builds).unwrap();
        let (begun, begins) = channel();
        let (go, goes) = channel::<()>();
        let (moved, moves) = channel();
        std::thread::scope(|scope| {
            let (building, over) = (&state, &network);
            scope.spawn(move || {
                let measure = building.centrality.or_built(
                    Option::clone,
                    || {
                        begun.send(()).unwrap();
                        goes.recv_timeout(LIMIT).unwrap();
                        Ok(Arc::new(
                            Centrality::over(Arc::clone(over), &|| false).unwrap(),
                        ))
                    },
                    |slot, built| *slot = Some(Arc::clone(built)),
                );
                measure.unwrap();
            });
            begins.recv_timeout(LIMIT).unwrap();
            scope.spawn(|| {
                // A record of a type the network does not hold, and then one it does.
                for record_type in ["Decision", "Requirement"] {
                    let made = list(vec![Change::RecordCreated {
                        record_type: record_type.into(),
                        id: "new".into(),
                    }]);
                    moved
                        .send(state.moved_forward(&made, &reader, &defs).unwrap())
                        .unwrap();
                }
            });
            let while_it_is_built = moves.recv_timeout(LIMIT);
            let after_a_new_record = moves.recv_timeout(LIMIT);
            // Let the build end whatever came, so that a failure here is said and not waited on.
            go.send(()).unwrap();
            let same_network = while_it_is_built.expect("the commit does not wait");
            assert!(Arc::ptr_eq(&same_network.centrality, &state.centrality));
            let measure = same_network.centrality(&reader, &defs.network, &builds);
            assert!(Arc::ptr_eq(measure.unwrap().network(), &network));
            assert_eq!(builds.get(Derived::Centrality), 0, "not built again");
            let other_network = after_a_new_record.expect("nor does the next");
            assert!(other_network.network.now().is_none());
            assert!(other_network.centrality.now().is_none());
        });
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

    // The names of a made-up design for the sequences below: two types whose records the network holds, one it
    // leaves out, two link types that couple and one that does not.
    const PART: &str = "Part";
    const PIECE: &str = "Piece";
    const NOTE: &str = "Note";
    const JOINS: &str = "JOINS";
    const HOLDS: &str = "HOLDS";
    const CITES: &str = "CITES";
    const REVIEW: &str = "review:";

    fn parts_definitions() -> Definitions {
        Definitions {
            network: NetworkDefinition {
                member_types: vec![PART.into(), PIECE.into()],
                coupling_types: vec![JOINS.into(), HOLDS.into()],
                review_prefix: REVIEW.into(),
            },
            ..definitions()
        }
    }

    /// A made-up design, kept as the test changes it: every record by its type and id, so that one id may be held
    /// by records of two types, and every link by its type and its two ids. A stand-in reader is made from it for
    /// each commit.
    #[derive(Debug, Clone, Default)]
    struct Parts {
        records: BTreeSet<(&'static str, String)>,
        links: BTreeSet<(&'static str, String, String)>,
    }

    impl Parts {
        fn reader(&self) -> StandInReader {
            let mut reader = StandInReader::new();
            for (record_type, id) in &self.records {
                reader = reader.with_record(record_type, id, props! {"name" => id.as_str()});
            }
            for (link_type, from, to) in &self.links {
                reader = reader.with_link(link_type, from, to, props! {});
            }
            reader
        }

        /// Whether `id` is a record of the network, in the test's own words.
        fn is_member(&self, id: &str) -> bool {
            !id.starts_with(REVIEW)
                && [PART, PIECE]
                    .iter()
                    .any(|t| self.records.contains(&(*t, id.to_string())))
        }

        /// How many links of a coupling type join each two records of the network, in the test's own words.
        fn joined(&self) -> BTreeMap<(String, String), u32> {
            let mut joined = BTreeMap::new();
            for (link_type, from, to) in &self.links {
                if [JOINS, HOLDS].contains(link_type)
                    && from != to
                    && self.is_member(from)
                    && self.is_member(to)
                {
                    let pair = (from.min(to).clone(), from.max(to).clone());
                    *joined.entry(pair).or_default() += 1;
                }
            }
            joined
        }
    }

    /// Numbers that look random and are the same on every run: a generator of 64 bits (xorshift), from a seed.
    struct Numbers(u64);

    impl Numbers {
        fn below(&mut self, n: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            usize::try_from(self.0 % n as u64).unwrap()
        }
    }

    /// An id of a generated design: most often one a record of the network may hold, now and then a review
    /// record's, a note's, or one no record holds.
    fn any_id(numbers: &mut Numbers) -> String {
        match numbers.below(14) {
            0 => format!("{REVIEW}{}", numbers.below(2)),
            1 => format!("note:{}", numbers.below(2)),
            2 => format!("nobody:{}", numbers.below(2)),
            _ => format!("rec:{}", numbers.below(7)),
        }
    }

    /// A link of the made-up design: its type and its two ids.
    type PartsLink = (&'static str, String, String);

    /// Make `link` in `model` and name it in `entries`, unless it is there or this list changed it already; whether
    /// it was made.
    fn make_link(
        model: &mut Parts,
        entries: &mut Vec<Change>,
        held: &mut Held,
        changed: &mut BTreeSet<PartsLink>,
        link: PartsLink,
    ) -> bool {
        if model.links.contains(&link) || !changed.insert(link.clone()) {
            return false;
        }
        held.coupling_link |= link.0 != CITES;
        held.to_itself |= link.0 != CITES && link.1 == link.2;
        entries.push(Change::LinkCreated {
            link_type: link.0.into(),
            from: link.1.clone(),
            to: link.2.clone(),
        });
        model.links.insert(link);
        true
    }

    /// What one generated list held, for the counts the test holds at its end.
    #[derive(Debug, Default)]
    struct Held {
        coupling_link: bool,
        other_way: bool,
        second_type: bool,
        to_itself: bool,
        swapped: bool,
    }

    /// One list of changes, made to `model` as it is written: a few changes of every kind the network reads and
    /// every kind it does not. A record or a link is changed at most once in a list, as a commit's list has it.
    fn a_parts_list(numbers: &mut Numbers, model: &mut Parts, commit: u64) -> (ChangeList, Held) {
        let mut entries = Vec::new();
        let mut held = Held::default();
        let mut links_changed: BTreeSet<PartsLink> = BTreeSet::new();
        let mut records_changed: BTreeSet<(&'static str, String)> = BTreeSet::new();
        for _ in 0..1 + numbers.below(3) {
            match numbers.below(24) {
                // A link made: of any type, between any two ids, a record to itself among them.
                0..=5 => {
                    let link_type = [JOINS, JOINS, HOLDS, CITES][numbers.below(4)];
                    let link = (link_type, any_id(numbers), any_id(numbers));
                    make_link(model, &mut entries, &mut held, &mut links_changed, link);
                }
                // A link deleted.
                6..=9 => {
                    if !model.links.is_empty() {
                        let at = numbers.below(model.links.len());
                        let link = model.links.iter().nth(at).cloned().expect("a link");
                        if links_changed.insert(link.clone()) {
                            model.links.remove(&link);
                            held.coupling_link |= link.0 != CITES;
                            entries.push(Change::LinkDeleted {
                                link_type: link.0.into(),
                                from: link.1,
                                to: link.2,
                            });
                        }
                    }
                }
                // Beside a coupling link that is there: the same two records joined the other way, or by the
                // other type.
                10..=14 => {
                    let coupling: Vec<_> = model
                        .links
                        .iter()
                        .filter(|(t, _, _)| *t != CITES)
                        .cloned()
                        .collect();
                    if !coupling.is_empty() {
                        let (link_type, from, to) = coupling[numbers.below(coupling.len())].clone();
                        let other = if link_type == JOINS { HOLDS } else { JOINS };
                        if numbers.below(2) == 0 {
                            let link = ([link_type, other][numbers.below(2)], to, from);
                            let made =
                                make_link(model, &mut entries, &mut held, &mut links_changed, link);
                            held.other_way |= made;
                        } else {
                            let link = (other, from, to);
                            let made =
                                make_link(model, &mut entries, &mut held, &mut links_changed, link);
                            held.second_type |= made;
                        }
                    }
                }
                // The one coupling link taken away and another put between the same two records, in one list.
                15 | 16 => {
                    let coupling: Vec<_> = model
                        .links
                        .iter()
                        .filter(|(t, _, _)| *t != CITES)
                        .cloned()
                        .collect();
                    if !coupling.is_empty() {
                        let link = coupling[numbers.below(coupling.len())].clone();
                        let other = if link.0 == JOINS { HOLDS } else { JOINS };
                        let put = (other, link.2.clone(), link.1.clone());
                        if !links_changed.contains(&link)
                            && make_link(model, &mut entries, &mut held, &mut links_changed, put)
                        {
                            links_changed.insert(link.clone());
                            model.links.remove(&link);
                            entries.push(Change::LinkDeleted {
                                link_type: link.0.into(),
                                from: link.1,
                                to: link.2,
                            });
                            held.swapped = true;
                        }
                    }
                }
                // A link and a record whose properties changed.
                17 | 18 => {
                    if let Some(link) = model.links.iter().next() {
                        entries.push(Change::LinkChanged {
                            link_type: link.0.into(),
                            from: link.1.clone(),
                            to: link.2.clone(),
                        });
                    }
                    entries.push(Change::RecordChanged {
                        record_type: PART.into(),
                        id: any_id(numbers),
                        properties: vec!["name".into()],
                    });
                }
                // A record made or deleted: a note, a review record, or a record of either member type, under an
                // id a record of another type may hold already.
                _ => {
                    let record_type = [NOTE, NOTE, PART, PART, PIECE][numbers.below(5)];
                    let id = match numbers.below(4) {
                        0 => format!("{REVIEW}{}", numbers.below(2)),
                        _ => format!("rec:{}", numbers.below(7)),
                    };
                    let record = (record_type, id);
                    if !records_changed.insert(record.clone()) {
                        continue;
                    }
                    let (record_type, id) = (record.0.to_string(), record.1.clone());
                    if model.records.remove(&record) {
                        entries.push(Change::RecordDeleted { record_type, id });
                    } else {
                        model.records.insert(record);
                        entries.push(Change::RecordCreated { record_type, id });
                    }
                }
            }
        }
        let list = ChangeList {
            before: CommitNumber::new(commit - 1),
            after: CommitNumber::new(commit),
            entries,
        };
        (list, held)
    }

    /// The rule interface 5 asks of every result moved forward, for the network and the measure, which are kept
    /// or dropped: after any sequence of lists, a network kept is the one that was held, nothing of it copied, and
    /// equals the one built fresh from the design after, with its counts; the counts are the ones the test works
    /// out in its own words; and the measure kept with it equals one worked out fresh, bit for bit. The network is
    /// kept exactly when the list makes or deletes no record of it and leaves every two records neighbours or not
    /// as they were, and nothing is read to tell.
    #[test]
    fn after_any_sequence_of_lists_a_network_kept_and_its_measure_equal_the_ones_built_fresh() {
        let defs = parts_definitions();
        let builds = Builds::default();
        let (mut kept, mut dropped, mut in_doubt, mut counted) = (0u64, 0u64, 0u64, 0u64);
        let (mut kept_over_a_link, mut other_way, mut second_type, mut to_itself, mut swapped) =
            (0, 0, 0, 0, 0);
        let (mut two_types, mut highest, mut scores) = (0, 0.0f64, 0);
        for seed in 1..=40u64 {
            let mut numbers = Numbers(0x2026_1217_00a0_0000 + seed);
            let mut model = Parts::default();
            for i in 0..5 {
                model.records.insert((PART, format!("rec:{i}")));
            }
            model.records.insert((NOTE, "note:0".into()));
            model.records.insert((PART, format!("{REVIEW}0")));
            for i in 0..4 {
                model
                    .links
                    .insert((JOINS, format!("rec:{i}"), format!("rec:{}", i + 1)));
            }
            let mut state = ViewsState::default();
            for commit in 2..=120u64 {
                // Both are asked for before every list, as a call asks: one not held is built.
                let before = model.reader();
                let network = state.network(&before, &defs.network, &builds).unwrap();
                let measure = state.centrality(&before, &defs.network, &builds).unwrap();
                let counts_before = state.network.now().expect("held");
                two_types += usize::from(
                    model
                        .records
                        .iter()
                        .any(|(t, id)| *t == PIECE && model.records.contains(&(PART, id.clone()))),
                );

                let (list, held) = a_parts_list(&mut numbers, &mut model, commit);
                let after = model.reader();
                let moved = state
                    .moved_forward(&Changes::List(list.clone()), &after, &defs)
                    .unwrap();
                assert_eq!(after.counter().total(), 0, "seed {seed}, commit {commit}");

                let fresh = KeptNetwork::build(&after, &defs.network).unwrap();
                let record_of_it = list.entries.iter().any(|entry| match entry {
                    Change::RecordCreated { record_type, id }
                    | Change::RecordDeleted { record_type, id } => {
                        [PART, PIECE].contains(&record_type.as_str()) && !id.starts_with(REVIEW)
                    }
                    _ => false,
                });
                let same = *fresh.network == *network;
                let now = moved.network.now();
                let measure_now = moved.centrality.now();
                let Some(now) = now else {
                    assert!(
                        record_of_it || !same,
                        "seed {seed}, commit {commit}: dropped by a list that left it as it was: {list:?}"
                    );
                    assert!(measure_now.is_none(), "the measure is dropped with it");
                    dropped += 1;
                    in_doubt += u64::from(same);
                    state = moved;
                    continue;
                };
                assert!(
                    !record_of_it && same,
                    "seed {seed}, commit {commit}: kept over a list that changed it: {list:?}"
                );
                assert!(
                    Arc::ptr_eq(&now.network, &network),
                    "nothing of it is copied"
                );
                assert_eq!(now, fresh, "seed {seed}, commit {commit}: {list:?}");
                // The counts, against the test's own.
                let own = model.joined();
                for (i, j) in now.network.links() {
                    let pair = (now.network.id(i).to_string(), now.network.id(j).to_string());
                    assert_eq!(
                        own.get(&pair).copied(),
                        Some(now.joined((i, j))),
                        "seed {seed}, commit {commit}: {pair:?}"
                    );
                }
                assert_eq!(own.len(), now.network.link_count());
                // The measure: the one held, and bit for bit the one worked out fresh.
                let measure_now = measure_now.expect("the measure is kept with it");
                assert!(Arc::ptr_eq(&measure_now, &measure));
                let anew = Centrality::over(Arc::clone(&fresh.network), &|| false).unwrap();
                assert_eq!(
                    measure_now
                        .scores()
                        .iter()
                        .map(|s| s.to_bits())
                        .collect::<Vec<_>>(),
                    anew.scores()
                        .iter()
                        .map(|s| s.to_bits())
                        .collect::<Vec<_>>(),
                    "seed {seed}, commit {commit}"
                );
                scores += anew.scores().len();
                highest = anew.scores().iter().copied().fold(highest, f64::max);
                kept += 1;
                counted += u64::from(now != counts_before);
                kept_over_a_link += usize::from(held.coupling_link);
                other_way += usize::from(held.other_way);
                second_type += usize::from(held.second_type);
                to_itself += usize::from(held.to_itself);
                swapped += usize::from(held.swapped);
                state = moved;
            }
            // Asked for once more, so that a network dropped by the last list is built again as every other is.
            let last = model.reader();
            state.centrality(&last, &defs.network, &builds).unwrap();
        }
        println!(
            "  lists: {}; the network kept: {kept}, dropped: {dropped}, of them dropped in doubt with the network \
             the same: {in_doubt}; kept with a count changed: {counted}",
            kept + dropped
        );
        println!(
            "  kept over a list with a coupling link made or deleted: {kept_over_a_link}, with one made the other \
             way: {other_way}, of a second type: {second_type}, from a record to itself: {to_itself}"
        );
        println!(
            "  kept with one link taken away and another put: {swapped}; lists on a design with one id under two \
             member types: {two_types}"
        );
        println!(
            "  scores compared bit for bit: {scores}, the highest {highest:.3}; builds of the network: {}, of the \
             measure: {}",
            builds.get(Derived::Network),
            builds.get(Derived::Centrality)
        );
        assert_eq!(kept + dropped, 40 * 119);
        assert_eq!(builds.get(Derived::Network), dropped + 40);
        assert_eq!(builds.get(Derived::Centrality), dropped + 40);
        // Both paths ran, each often; and a network was kept over lists of each kind that leaves it as it was.
        assert!(kept > 3_000, "{kept}");
        assert!(dropped > 1_000, "{dropped}");
        assert!(in_doubt > 100, "{in_doubt}");
        assert!(counted > 400, "{counted}");
        assert!(kept_over_a_link > 2_000, "{kept_over_a_link}");
        assert!(
            other_way > 400 && second_type > 400,
            "{other_way}, {second_type}"
        );
        assert!(to_itself > 150 && swapped > 300, "{to_itself}, {swapped}");
        assert!(two_types > 2_000, "{two_types}");
        assert!(scores > 10_000 && highest > 0.5, "{scores}, {highest}");
    }
}
