//! The state `graph` attaches to a view: one slot per result, each empty or holding the result as of that view's
//! commit (detailed design 4, `state.rs` and `forward.rs`). A slot is built the first time it is asked for on a
//! view; two callers asking at once both wait for the one build (choice V4). A build that fails fills nothing.

use std::any::Any;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use graph::{Changes, GraphError, View};

use crate::centrality::Centrality;
use crate::counts::{Count, Counts};
use crate::network::{Network, NetworkDefinition};
use crate::{Definitions, Views, ViewsError, Withdrawn};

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
}

impl Derived {
    /// The result's name, as a failure gives it.
    pub fn name(self) -> &'static str {
        match self {
            Derived::Counts => "the counts",
            Derived::Withdrawn => "the withdrawn set",
            Derived::Network => "the design network",
            Derived::Centrality => "the centrality measure",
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
/// counts.
#[derive(Debug, Default)]
pub(crate) struct Builds([AtomicU64; 4]);

impl Builds {
    fn counted(&self, result: Derived) {
        self.0[result as usize].fetch_add(1, Ordering::Relaxed);
    }

    fn get(&self, result: Derived) -> u64 {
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
        view: &View,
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
        view: &View,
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
        view: &View,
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
        view: &View,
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
        after: &View,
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

        Ok(ViewsState {
            counts: Mutex::new(counts),
            withdrawn: Mutex::new(withdrawn),
            network: Mutex::new(network),
            centrality: Mutex::new(centrality),
            // A kept result is worked out from one view and is not known to hold for the next.
            kept: Mutex::default(),
        })
    }
}
