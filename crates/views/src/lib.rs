//! `views`: The results worked out from the records and kept current from each batch's list of changes.
//!
//! See `docs/modules.md` and `docs/detailed-design/04-views.md` for what this module does and may use.
//!
//! Build 1 of 8 carries one result, the one its path reads: **the withdrawn set**, the records an accepted
//! decision has withdrawn, which `get_node` reports as `discontinued`. Its definition is handed in by `kinds` as
//! data (choice V1). Build 3 of 8 adds **the counts** (records of one type, links of one type), **the design
//! network** (choice V3), whose definition `kinds` hands in the same way, and **the centrality measure** over it
//! (choice V5): `counts.rs`, `network.rs` and `centrality.rs`; and a record's **neighbours**, an ask with no state
//! (choice V2): `neighbours.rs`.

mod centrality;
mod counts;
mod discontinued;
mod neighbours;
mod network;
mod state;

use std::any::Any;
use std::sync::Arc;

use graph::{ConsumerId, Design, GraphError, View};

pub use centrality::Centrality;
pub use counts::Count;
pub use discontinued::Withdrawn;
pub use neighbours::{Direction, Neighbour, neighbours};
pub use network::{Network, NetworkDefinition};
pub use state::Derived;
use state::{Builds, ViewsState};

/// The kind-specific definitions `kinds` hands in once, when a design is put together (choice V1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Definitions {
    /// What withdraws a record.
    pub withdrawn: Withdrawn,
    /// Which records and links make up the design network.
    pub network: NetworkDefinition,
}

/// The failures of an ask (detailed design 4, section 5). An ask for a result `views` does not keep cannot be
/// written: each result is asked for by its own function.
#[derive(Debug, Clone, PartialEq)]
pub enum ViewsError {
    /// Reading the view failed, in an ask that keeps no result (a record's neighbours): the failure, unchanged, so
    /// that "stopped" still reads as stopped.
    Read(GraphError),
    /// A result could not be built from the view: which, and the failure met (storage failed, stopped). Its slot
    /// stays empty, and the next ask builds it again.
    NotBuilt {
        result: Derived,
        failure: GraphError,
    },
    /// A held result could not be moved forward at a commit: which, and why. The state is dropped and the commit
    /// stands (interface 5, rule 2).
    NotMovedForward { result: Derived, failure: String },
}

impl std::fmt::Display for ViewsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ViewsError::Read(failure) => write!(f, "reading the view failed: {failure}"),
            ViewsError::NotBuilt { result, failure } => {
                write!(f, "{result} could not be built from the view: {failure}")
            }
            ViewsError::NotMovedForward { result, failure } => {
                write!(f, "{result} could not be moved forward: {failure}")
            }
        }
    }
}

impl std::error::Error for ViewsError {}

impl From<GraphError> for ViewsError {
    fn from(e: GraphError) -> Self {
        ViewsError::Read(e)
    }
}

/// The consumer registered with an open design, holding the definitions it was handed. Cloned, it is the same
/// consumer: every copy reads the same results and counts the same builds (`search` holds one, for the counts its
/// empty-search check reads: detailed design 5, choice T7).
#[derive(Debug, Clone)]
pub struct Views {
    definitions: Definitions,
    id: ConsumerId,
    builds: Arc<Builds>,
}

/// The consumer as `graph` holds it: moves each held result forward at every commit.
#[derive(Debug)]
struct Consumer {
    definitions: Definitions,
}

impl Views {
    /// Register with `design` as its in-step consumer (interface 5, section 3). Before the design is sealed.
    pub fn register(design: &Design, definitions: Definitions) -> Result<Self, GraphError> {
        let consumer = Arc::new(Consumer {
            definitions: definitions.clone(),
        });
        let id = design.register_in_step(consumer)?;
        Ok(Self {
            definitions,
            id,
            builds: Arc::new(Builds::default()),
        })
    }

    /// What a user of `views` kept with `view` under `name` (interface 14, section 2), when it kept a `T` there:
    /// a result it worked out from this view and would otherwise work out again on every ask. Every copy of the
    /// view sees it, and so does every later view of the same commit. It is not moved forward: after any commit
    /// nothing is kept, and the user works its result out again from the new view.
    pub fn kept<T: Any + Send + Sync>(&self, view: &View, name: &'static str) -> Option<Arc<T>> {
        self.state(view).kept(name)
    }

    /// Keep `result` with `view` under `name`, for [`Views::kept`]. When two callers worked the result out at the
    /// same time, the first to keep it wins; both are answered with the one kept.
    pub fn keep<T: Any + Send + Sync>(
        &self,
        view: &View,
        name: &'static str,
        result: Arc<T>,
    ) -> Arc<T> {
        self.state(view).keep(name, result)
    }

    /// Whether an accepted decision has withdrawn the record `id`, as of `view`'s commit.
    pub fn is_withdrawn(&self, view: &View, id: &str) -> Result<bool, ViewsError> {
        Ok(self
            .state(view)
            .withdrawn(view, &self.definitions.withdrawn, &self.builds)?
            .contains(id))
    }

    /// The state attached to `view`: the one there, or a new one with every slot empty.
    fn state(&self, view: &View) -> Arc<ViewsState> {
        let attached = match graph::Reader::derived(view, self.id) {
            Some(state) => state,
            None => view.attach_derived(self.id, Arc::new(ViewsState::default())),
        };
        attached
            .downcast::<ViewsState>()
            .unwrap_or_else(|_| Arc::new(ViewsState::default()))
    }
}

impl graph::InStepConsumer for Consumer {
    fn name(&self) -> &str {
        "views"
    }

    fn move_forward(
        &self,
        changes: &graph::Changes,
        _before: &View,
        after: &View,
        state: &graph::DerivedState,
    ) -> Result<graph::DerivedState, String> {
        let Some(before) = state.downcast_ref::<ViewsState>() else {
            return Err("the state attached is not views' own".into());
        };
        let moved = before
            .moved_forward(changes, after, &self.definitions)
            .map_err(|e| e.to_string())?;
        Ok(Arc::new(moved))
    }
}
