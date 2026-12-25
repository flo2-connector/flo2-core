//! What the evaluator asks of the rest of the design: whether a record is still wanted, what delivers a requirement,
//! whether a function is built and checked, how a budget reads, whether a finding was acknowledged. Asked through one
//! trait, so that a test hands in a table.
//!
//! In reflow2 0.105.0 these are methods of its one graph type (`is_discontinued`, `requirement_directly_delivered_by`,
//! `requirement_delivered_by_within`, `capability_verification` with `capability_is_realized`, `budget_report`,
//! `gap_acknowledgement`). What differs is the first named difference of this unit: a requirement read by delivery is
//! read by flo2-core's own rule ([`crate::gaps::delivery`]), so that a part is never read as the whole.

use graph::{Reader, Record};
use views::Kept;

use crate::check::ChecksError;
use crate::gaps::budget::{self, Verdict};
use crate::gaps::delivery::{AsksSteps, Deliveries, Standing};
use crate::run::acknowledgement;

/// What is known of a design outside its reasoning.
pub(crate) trait Outside {
    /// Whether an accepted decision has withdrawn the record.
    fn is_withdrawn(&self, id: &str) -> Result<bool, ChecksError>;

    /// The functions that deliver the requirement by themselves, in order of id.
    fn delivered_by_its_functions(&self, requirement: &str) -> Result<Vec<String>, ChecksError>;

    /// How the requirement stands, `steps` asked about the steps that conclude it and about its pieces.
    fn standing(
        &self,
        requirement: &str,
        steps: &mut dyn AsksSteps,
    ) -> Result<Standing, ChecksError>;

    /// The requirements this one was split into that are wanted, in order of id.
    fn pieces(&self, requirement: &str) -> Result<Vec<String>, ChecksError>;

    /// Whether the function is built and a passing check covers it.
    fn is_built_and_checked(&self, function: &str) -> Result<bool, ChecksError>;

    /// How the budget of the constraint reads.
    fn budget(&self, constraint: &Record) -> Result<Verdict, ChecksError>;

    /// Whether an accepted decision acknowledges the finding.
    fn is_acknowledged(&self, finding: &str) -> Result<bool, ChecksError>;
}

/// The answers of the design itself, by the readings every report asks.
pub(crate) struct TheDesign<'a> {
    view: &'a dyn Reader,
    deliveries: Deliveries<'a>,
}

impl<'a> TheDesign<'a> {
    pub(crate) fn of(view: &'a dyn Reader, kept: Option<&'a dyn Kept>) -> Self {
        Self {
            view,
            deliveries: Deliveries::of(view, kept),
        }
    }
}

impl Outside for TheDesign<'_> {
    fn is_withdrawn(&self, id: &str) -> Result<bool, ChecksError> {
        self.deliveries.stands().is_withdrawn(id)
    }

    fn delivered_by_its_functions(&self, requirement: &str) -> Result<Vec<String>, ChecksError> {
        self.deliveries.delivered_by_its_functions(requirement)
    }

    fn standing(
        &self,
        requirement: &str,
        steps: &mut dyn AsksSteps,
    ) -> Result<Standing, ChecksError> {
        self.deliveries.standing_with(requirement, steps)
    }

    fn pieces(&self, requirement: &str) -> Result<Vec<String>, ChecksError> {
        Ok(self.deliveries.pieces(requirement)?.stand)
    }

    fn is_built_and_checked(&self, function: &str) -> Result<bool, ChecksError> {
        self.deliveries.built_and_checked(function)
    }

    fn budget(&self, constraint: &Record) -> Result<Verdict, ChecksError> {
        Ok(budget::report(self.deliveries.stands(), constraint)?.verdict)
    }

    fn is_acknowledged(&self, finding: &str) -> Result<bool, ChecksError> {
        Ok(acknowledgement(self.view, finding)?.is_some())
    }
}
