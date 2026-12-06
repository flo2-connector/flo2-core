//! `views`: The results worked out from the records and kept current from each batch's list of changes.
//!
//! See `docs/modules.md` and `docs/detailed-design/04-views.md` for what this module does and may use.
//!
//! Build 1 of 8 carries one result, the one its path reads: **the withdrawn set**, the records an accepted
//! decision has withdrawn, which `get_node` reports as `discontinued`. Its definition is handed in by `kinds` as
//! data (choice V1). The counts, the design network, the centrality and a record's neighbours come with the builds
//! that read them.

mod discontinued;
mod state;

use std::sync::Arc;

use graph::{ConsumerId, Design, GraphError, View};

pub use discontinued::Withdrawn;
use state::ViewsState;

/// The kind-specific definitions `kinds` hands in once, when a design is put together (choice V1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Definitions {
    /// What withdraws a record.
    pub withdrawn: Withdrawn,
}

/// The failures of an ask (detailed design 4, section 5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewsError {
    /// Reading the view failed while a result was built.
    Read(String),
}

impl std::fmt::Display for ViewsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ViewsError::Read(why) => write!(f, "a result could not be built from the view: {why}"),
        }
    }
}

impl std::error::Error for ViewsError {}

impl From<GraphError> for ViewsError {
    fn from(e: GraphError) -> Self {
        ViewsError::Read(e.to_string())
    }
}

/// The consumer registered with an open design, holding the definitions it was handed.
#[derive(Debug)]
pub struct Views {
    definitions: Definitions,
    id: ConsumerId,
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
        Ok(Self { definitions, id })
    }

    /// Whether an accepted decision has withdrawn the record `id`, as of `view`'s commit.
    pub fn is_withdrawn(&self, view: &View, id: &str) -> Result<bool, ViewsError> {
        Ok(self
            .state(view)
            .withdrawn(view, &self.definitions.withdrawn)?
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
