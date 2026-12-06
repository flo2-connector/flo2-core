//! The state `graph` attaches to a view: one slot per result, each empty or holding the result as of that view's
//! commit (detailed design 4, `state.rs` and `forward.rs`). A slot is built the first time it is asked for on a
//! view; two callers asking at once both wait for the one build (choice V4). A build that fails fills nothing.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};

use graph::{Changes, View};

use crate::{Definitions, ViewsError, Withdrawn};

/// One slot per kept result.
#[derive(Debug, Default)]
pub(crate) struct ViewsState {
    withdrawn: Mutex<Option<Arc<BTreeSet<String>>>>,
}

impl ViewsState {
    /// The withdrawn set as of `view`'s commit, built on the first ask.
    pub(crate) fn withdrawn(
        &self,
        view: &View,
        def: &Withdrawn,
    ) -> Result<Arc<BTreeSet<String>>, ViewsError> {
        let mut slot = self
            .withdrawn
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(set) = slot.as_ref() {
            return Ok(Arc::clone(set));
        }
        let built = Arc::new(def.build(view)?);
        *slot = Some(Arc::clone(&built));
        Ok(built)
    }

    /// This state moved forward by one commit: each held slot moved, or emptied when everything may have changed.
    pub(crate) fn moved_forward(
        &self,
        changes: &Changes,
        after: &View,
        defs: &Definitions,
    ) -> Result<ViewsState, ViewsError> {
        let held = self
            .withdrawn
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let withdrawn = match (held, changes) {
            (None, _) | (_, Changes::EverythingMayHaveChanged { .. }) => None,
            (Some(set), Changes::List(list)) => {
                Some(Arc::new(defs.withdrawn.forward(&set, list, after)?))
            }
        };
        Ok(ViewsState {
            withdrawn: Mutex::new(withdrawn),
        })
    }
}
