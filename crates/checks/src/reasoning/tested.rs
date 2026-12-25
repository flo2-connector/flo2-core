//! What a statistical test reads: supported at its level, not rejected, or unknown, with the assumptions it rests on, what
//! it spends of the level a family of tests shares, and each criterion that changed after its data came.
//!
//! Drawn from reflow2 0.105.0's `hypothesis.rs` (`TestReading`, `AssumptionReading`, `AlphaSpent`,
//! `WHAT_A_TEST_READING_MEANS`, `test_reading`, `test_assumptions`, `criterion_nodes`), with its words, but where they
//! call the program by its name: that is flo2-core here. What differs is the second named difference of this unit: a
//! budget an accepted decision has withdrawn is spent by nothing, and a criterion it has withdrawn is none.

use std::collections::BTreeSet;

use graph::{Record, Value};
use schema::names::{link, record};

use super::links::Reasoning;
use super::rules::Truth;
use super::says::text;
use crate::check::ChecksError;
use crate::gaps::hypothesis::{CriterionChange, HypothesisTest, criteria_changes, locked_criteria};

/// What the reading means, carried with it.
const WHAT_IT_MEANS: &str = "A hypothesis test is read from the block of its kept flo2-calc record, never re-computed. \
     `supported` means the test rejected H0 at α: evidence for H1 at that level, never proof. `not_rejected` means it did \
     not: the data do not reject H0, which never shows H0 true. Its assumptions are records an objection can attack. \
     `criteria_changed` lists what differs from the lock taken when its data were first attached; flo2-core cannot see a \
     change made outside the design.";

/// One assumption of a test.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct AssumptionReading {
    pub id: String,
    /// Its name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    pub truth: Truth,
    pub why: String,
}

/// What a test spends of the budget its record names for its level.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct AlphaSpent {
    pub constraint_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contribution: Option<f64>,
    /// `kept`: the link is there, and a read draws none.
    pub edge: &'static str,
}

/// A test, read.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct TestReading {
    /// `supported`, `not_rejected` or `unknown`.
    pub reads: &'static str,
    pub why: String,
    pub test: HypothesisTest,
    /// In order of id.
    pub assumptions: Vec<AssumptionReading>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alpha_spent: Option<AlphaSpent>,
    pub criteria_changed: Vec<CriterionChange>,
    /// The criteria linked after the lock was taken, of which it holds no value from the time of the data.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub criteria_unlocked: Vec<String>,
    pub what_this_means: &'static str,
}

impl Reasoning<'_> {
    /// What the statistical test the check holds reads; none for a check that holds none, or one that cannot be read, and
    /// for a record of any other type.
    pub(super) fn test_reading(&self, of: &Record) -> Result<Option<TestReading>, ChecksError> {
        if of.record_type != record::VERIFICATION {
            return Ok(None);
        }
        let Some(Ok(test)) = HypothesisTest::of(&of.properties) else {
            return Ok(None);
        };
        let read = self.truth(&of.id)?;
        let reads = match read.truth {
            Truth::Holds => "supported",
            _ if !test.reject_h0 && read.why.starts_with("not rejected") => "not_rejected",
            _ => "unknown",
        };
        Ok(Some(TestReading {
            reads,
            why: read.why,
            assumptions: self.assumptions_of(&of.id)?,
            alpha_spent: self.spent_by(&of.id, &test)?,
            criteria_changed: criteria_changes(self.view, &of.id, &of.properties)?,
            criteria_unlocked: self.not_locked(of, &test)?,
            test,
            what_this_means: WHAT_IT_MEANS,
        }))
    }

    fn assumptions_of(&self, test: &str) -> Result<Vec<AssumptionReading>, ChecksError> {
        let mut out = Vec::new();
        for l in self.out_of(test, link::DEPENDS_ON)? {
            let held = self.held(&l.to)?;
            let read = self.truth(&l.to)?;
            out.push(AssumptionReading {
                text: held.and_then(|r| text(&r.properties, "name").map(str::to_string)),
                truth: read.truth,
                why: read.why,
                id: l.to,
            });
        }
        out.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(out)
    }

    /// What the test spends of the budget its record names, when a link says that budget constrains it.
    fn spent_by(&self, id: &str, test: &HypothesisTest) -> Result<Option<AlphaSpent>, ChecksError> {
        let Some(budget) = test.alpha_node.as_deref() else {
            return Ok(None);
        };
        let limits = self.into(id, link::CONSTRAINS)?;
        let Some(l) = limits.into_iter().find(|l| l.from == budget) else {
            return Ok(None);
        };
        Ok((!self.is_withdrawn(budget)?).then(|| AlphaSpent {
            constraint_id: budget.to_string(),
            contribution: l.properties.get("contribution").and_then(Value::as_f64),
            edge: "kept",
        }))
    }

    /// The criteria the test has now that its lock does not hold: the record its level comes from, what it verifies, and
    /// the decisions that govern it. None when it holds no lock.
    fn not_locked(&self, of: &Record, test: &HypothesisTest) -> Result<Vec<String>, ChecksError> {
        let Some(locked) = locked_criteria(&of.properties) else {
            return Ok(Vec::new());
        };
        let mut criteria: BTreeSet<String> = test.alpha_node.iter().cloned().collect();
        let verifies = self.out_of(&of.id, link::VERIFIES)?;
        criteria.extend(verifies.into_iter().map(|l| l.to));
        criteria.retain(|id| !locked.contains(id));
        let mut not_locked = BTreeSet::new();
        for id in criteria {
            if self.held(&id)?.is_some() && !self.is_withdrawn(&id)? {
                not_locked.insert(id);
            }
        }
        for l in self.out_of(&of.id, link::GOVERNED_BY)? {
            if !locked.contains(&l.to)
                && self.type_of(&l.to)?.as_deref() == Some(record::DECISION)
                && !self.is_withdrawn(&l.to)?
            {
                not_locked.insert(l.to);
            }
        }
        Ok(not_locked.into_iter().collect())
    }
}
