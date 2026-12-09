//! `kinds`: Everything particular to one kind of record or link, one unit per kind.
//!
//! See `docs/modules.md` and `docs/detailed-design/` for what this module does and may use.

use common::fields::NotUnset;
use graph::GraphError;

pub mod artifact;
pub mod capability;
pub mod change_event;
pub mod common;
pub mod constraint;
pub mod decision;
pub mod epoch;
pub mod requirement;
#[cfg(test)]
pub(crate) mod testing;
pub mod typed_links;

pub use common::definitions::{search_definitions, settle_definitions, view_definitions};

/// Why a unit did not write: a refusal in the tool's own words. Nothing was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// The call is understood and is not done (shown as "bad arguments").
    Refusal(String),
    /// Something below failed.
    Failure(String),
}

impl From<GraphError> for Refused {
    fn from(e: GraphError) -> Self {
        match e {
            GraphError::Storage(_) | GraphError::RuleFailed { .. } | GraphError::Stopped => {
                Refused::Failure(e.to_string())
            }
            // A record named by its type that is not there, in reflow2's words (`dyno_err` on `NodeNotFound`).
            GraphError::DoesNotExist {
                record_type: Some(record_type),
                id,
            } => Refused::Refusal(common::fields::not_found(&record_type, &id)),
            other => Refused::Refusal(other.to_string()),
        }
    }
}

impl From<NotUnset> for Refused {
    fn from(e: NotUnset) -> Self {
        match e {
            NotUnset::Refusal(words) => Refused::Refusal(words),
            NotUnset::Graph(e) => e.into(),
        }
    }
}

/// A check's answer: refused in its words, or a failure below.
pub(crate) fn checked(answer: Result<Result<(), String>, GraphError>) -> Result<(), Refused> {
    answer?.map_err(Refused::Refusal)
}
