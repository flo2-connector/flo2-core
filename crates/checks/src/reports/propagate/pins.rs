//! The design's pins of other designs, as a walk reads them: the part of each that says where a change goes on. A pin
//! is read by `kinds` (`kinds::common::pin`, reflow2 0.105.0's `declared_dependencies`), which writes it too.

use graph::{GraphError, Reader};
pub use kinds::common::pin::{Pin, pins};

/// The pins that name another design by its id: the members a walk can go on into.
pub fn members<R: Reader + ?Sized>(reader: &R) -> Result<Vec<Pin>, GraphError> {
    Ok(pins(reader)?
        .into_iter()
        .filter(|p| p.graph_id.as_deref().is_some_and(|g| !g.trim().is_empty()))
        .collect())
}
