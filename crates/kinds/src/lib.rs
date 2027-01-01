//! `kinds`: Everything particular to one kind of record or link, one unit per kind.
//!
//! See `docs/modules.md` and `docs/detailed-design/` for what this module does and may use.

use common::fields::NotUnset;
use graph::{GraphError, Reason, RunsRules};

pub mod artifact;
pub mod calculation;
pub mod capability;
pub mod change_event;
pub mod claims;
pub mod common;
pub mod component;
pub mod constraint;
pub mod decision;
pub mod epoch;
pub mod finding;
pub mod interface;
pub mod project_start;
pub mod question;
pub mod requirement;
pub mod root_cause;
mod schema_version;
pub mod status_moves;
#[cfg(test)]
pub(crate) mod testing;
pub mod typed_links;
pub mod undoing;
pub mod verification;

/// Register every unit's rules with `graph`, once, while a design is put together and before it is sealed (detailed
/// design 6, "Registering, once"; interface 4, rule 6). Units register in the module list's order; of today's
/// units the calculations, the schema's versions, the moves of a status and the typed links register any. The design is whatever takes and runs a
/// kind's rules: `graph`'s open design in the program, and in a test the stand-in `graph` ships. `made_under` is the version
/// of the schema its store was made under, and none reads as the newest.
pub fn register_rules(design: &dyn RunsRules, made_under: Option<u32>) -> Result<(), GraphError> {
    calculation::register(design)?;
    schema_version::register(design, made_under)?;
    status_moves::register(design)?;
    typed_links::register(design)
}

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
            other => match other.reason() {
                Some(Reason::DoesNotExist {
                    record_type: Some(record_type),
                    id,
                }) => Refused::Refusal(common::fields::not_found(record_type, id)),
                _ => Refused::Refusal(other.to_string()),
            },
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
