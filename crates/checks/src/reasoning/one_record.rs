//! All that one record says of the line of reasoning it takes part in, in one ask: what a reply that reads a record puts
//! beside its properties, without knowing the parts.
//!
//! A part that does not apply to the record is absent, and is no value. A record that takes no part in any reasoning
//! costs the question whether a step concludes it, and a requirement the decisions that govern it.
//!
//! Drawn from reflow2 0.105.0's server (`tools/query.rs`, `decorate`), with its names, its order and its sentence on
//! foundations that hold beneath a claim no line shows. What is worked out twice there, the proof of a statement and the
//! statement of a failed route, is worked out once.

use graph::Record;
use schema::names::record;

use super::failed_route::FailedRouteReading;
use super::foundations::FoundationsReading;
use super::links::Reasoning;
use super::proof::{ProofReading, ProofStatus};
use super::reading::{CheckConditions, StepReading};
use super::reason_to_exist::ReasonToExist;
use super::says;
use super::statement::StatementReading;
use super::tested::TestReading;
use super::words::ours;
use crate::check::ChecksError;

/// What is said when every foundation of a claim holds and no line to it does.
const FOUNDATIONS_AND_PROOF: &str = concat!(
    "Every foundation holds, and no derivation does: both are true. What fails is between \
     them — a STEP: its rule over its premises, a premise it concludes on the way, an objection to the step or to a claim \
     on the way, or a gate (a case split not declared exhaustive, a generalization, the step's rule node). \
     ",
    ours!(reads_each_step)
);

/// All that a record says of its part in a line of reasoning.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub(crate) struct RecordReading {
    /// A check that a claim of a line of reasoning constrains.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_conditions: Option<CheckConditions>,
    /// A check that holds a statistical test.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_reading: Option<TestReading>,
    /// A requirement that a decision governs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason_to_exist: Option<ReasonToExist>,
    /// A record that says its kind of statement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement_reading: Option<StatementReading>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed_route: Option<FailedRouteReading>,
    /// A step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inference_reading: Option<Box<StepReading>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foundations_and_proof: Option<&'static str>,
    /// A record that a step concludes, and so is the next.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foundations: Option<FoundationsReading>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proof_status: Option<ProofReading>,
}

impl Reasoning<'_> {
    /// All that the record says of its part in a line of reasoning, as the design stands.
    pub(crate) fn record_reading(&self, of: &Record) -> Result<RecordReading, ChecksError> {
        let id = of.id.as_str();
        let mut out = RecordReading {
            reason_to_exist: self.reason_to_exist(of)?,
            ..RecordReading::default()
        };
        match of.record_type.as_str() {
            record::VERIFICATION => {
                out.check_conditions = self.check_conditions(id)?;
                out.test_reading = self.test_reading(of)?;
            }
            record::INFERENCE => out.inference_reading = self.step(id)?.map(Box::new),
            _ => {}
        }
        let is_concluded = !self.concluding(id)?.is_empty();
        let is_a_statement = says::kind(&of.properties).is_some();
        if !is_concluded && !is_a_statement {
            return Ok(out);
        }
        let read = self.truth(id)?;
        out.foundations = self.foundations(id, &read)?;
        out.proof_status = self.proof(id, &read)?;
        if is_a_statement {
            out.statement_reading = self.statement(id, &read, out.proof_status.as_ref())?;
            out.failed_route = self.failed_route_read(of, out.statement_reading.as_ref())?;
        }
        let foundations_hold = out.foundations.as_ref().is_some_and(|f| f.all_hold());
        let is_not_shown = out
            .proof_status
            .as_ref()
            .is_some_and(|p| matches!(p.status, ProofStatus::Unproven | ProofStatus::Contested));
        out.foundations_and_proof =
            (foundations_hold && is_not_shown).then_some(FOUNDATIONS_AND_PROOF);
        Ok(out)
    }
}
