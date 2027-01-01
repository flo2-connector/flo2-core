//! `exchange`: Bringing a design in and writing one out, without losing anything.
//!
//! See `docs/modules.md` and `docs/detailed-design/08-exchange.md` for what this module does and may use. It provides
//! interface 11: reflow2 0.105.0's export file, written from one read view and read into one import batch, which
//! only this module opens, in [`import`] alone: the rest reads and writes through `graph`'s traits. It uses `graph` and
//! `schema`, and touches no file: the handlers in `tools` and the shell read and write the file (choice X3).

mod clean;
mod conversions;
mod document;
mod export;
mod import;
mod kept;
mod layout;
mod merge;

use std::fmt;

// Every name the module offers is offered here, once: the files below are private, so no name has a second
// path (interface 11, section 10).
pub use clean::HiddenCharacters;
pub use conversions::TwinRepairs;
pub use document::{
    ExportDocument, ExportedEdge, ExportedNode, READS_AND_WRITES_AS, Stamp, TakenAt, WrittenBy,
    WrittenFor,
};
pub use export::{
    Fingerprint, export, export_with_words_and_answers, fingerprint, name_last_writers,
};
pub use import::{
    ImportOptions, ImportReport, ReasoningSteps, SettleRule, SettleWhen, WouldWrite, import,
    import_asking, import_into_batch,
};
pub use kept::{Asks, EarlierContent, KeepEarlier, KeptRecord, LostRecord, PriorStatePreserved};
pub use layout::ItemLayout;
pub use merge::{Conflict, Merged, Side, merge};

/// Why an import or an export did not happen (detailed design 8, section 5). Each says it in reflow2's words.
#[derive(Debug, Clone, PartialEq)]
pub enum ExchangeError {
    /// The file was written by a later version and `accept_newer` was not given: the refusal, with both versions.
    LaterVersion(String),
    /// Records or links were refused: every fault, each naming its record or link. Nothing was written.
    Faults(Vec<String>),
    /// Storage failed, or the design was busy (interface 3), unchanged.
    Graph(graph::GraphError),
}

impl From<graph::GraphError> for ExchangeError {
    fn from(e: graph::GraphError) -> Self {
        ExchangeError::Graph(e)
    }
}

impl fmt::Display for ExchangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExchangeError::LaterVersion(message) => write!(
                f,
                "Validation error on GraphExport.stamp.reflow2_version: {message}"
            ),
            ExchangeError::Faults(faults) => write!(
                f,
                "Validation error on GraphExport.nodes/edges: {} item(s) in this document are invalid, and \
                 NOTHING was written — the import is all-or-nothing. Every one is listed so you can fix them \
                 in one edit rather than learning them one import at a time:\n  - {}",
                faults.len(),
                faults.join("\n  - ")
            ),
            ExchangeError::Graph(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for ExchangeError {}
