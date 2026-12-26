//! The design's pins of other designs, as a walk reads them: the part of each that says where a change goes on. A pin
//! is `kinds`' (`kinds::common::pin`, reflow2 0.105.0's `declared_dependencies`), which writes it and says what one holds.

use graph::{GraphError, Reader};
pub(crate) use kinds::common::pin::Pin;

pub(crate) use crate::reads::pins;

/// The pins that name another design by its id: the members a walk can go on into.
pub(crate) fn members(view: &dyn Reader) -> Result<Vec<Pin>, GraphError> {
    Ok(pins(view)?
        .into_iter()
        .filter(|p| p.graph_id.as_deref().is_some_and(|g| !g.trim().is_empty()))
        .collect())
}
