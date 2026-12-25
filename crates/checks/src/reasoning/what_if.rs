//! The design as it reads with some records counted as no longer holding, asked claim by claim and step by step while
//! more of them are lost.
//!
//! Dropping an assumption is read where it is carried: a claim that holds only on lines that rest on it holds no more,
//! and one that has another line holds on that. Inside a step that discharges it nothing changes, which is why this is
//! asked of a claim or a step that was reached, and never of a premise.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`walk_read`, `without_dropped`, `step_without_dropped`), with its
//! answers. The texts reflow2 makes there reach no reply of its own, and are not made here.

use std::collections::BTreeSet;
use std::sync::Arc;

use super::lines::Condition;
use super::links::Reasoning;
use super::memo::{Tables, Tracker};
use super::reading::{ConditionReading, Read, StepReading};
use super::rules::{DEPTH, Truth};
use super::rulings::Ruled;
use super::says;
use super::truth::Evaluation;
use crate::check::ChecksError;

/// The design with these records counted as lost.
pub(super) struct WhatIf<'r, 'a> {
    of: &'r Reasoning<'a>,
    lost: BTreeSet<String>,
    /// What it has read with just these lost. The evaluator does not keep them: a change asks for as many sets of lost
    /// records as it reaches claims, and each only once.
    tables: Arc<Tables>,
}

/// What a claim is left with.
pub(super) struct Left {
    pub(super) truth: Truth,
    /// The lines it still holds on, when it holds.
    pub(super) lines: Vec<Condition>,
    /// Whether only a dispute keeps it from holding.
    pub(super) contested: bool,
}

impl<'r, 'a> WhatIf<'r, 'a> {
    pub(super) fn losing(of: &'r Reasoning<'a>, lost: BTreeSet<String>) -> Self {
        let tables = if lost.is_empty() {
            Arc::clone(&of.known.tables)
        } else {
            Arc::default()
        };
        Self { of, lost, tables }
    }

    pub(super) fn lost(&self) -> &BTreeSet<String> {
        &self.lost
    }

    pub(super) fn loses(&self, id: &str) -> bool {
        self.lost.contains(id)
    }

    /// Count these as lost too.
    pub(super) fn lose(&mut self, more: impl IntoIterator<Item = String>) {
        let before = self.lost.len();
        self.lost.extend(more);
        if self.lost.len() > before {
            self.tables = Arc::default();
        }
    }

    /// Ask it with everything lost but this one.
    pub(super) fn but_for<T>(
        &mut self,
        id: &str,
        ask: impl FnOnce(&Self) -> Result<T, ChecksError>,
    ) -> Result<T, ChecksError> {
        let kept = self.lost.take(id);
        let with_it = if self.lost.is_empty() {
            Arc::clone(&self.of.known.tables)
        } else {
            Arc::default()
        };
        let without_it = std::mem::replace(&mut self.tables, with_it);
        let answer = ask(self);
        self.tables = without_it;
        self.lost.extend(kept);
        answer
    }

    /// One question, on a stack of its own.
    fn evaluation(&self) -> Evaluation<'_, 'a> {
        Evaluation {
            of: self.of,
            lost: &self.lost,
            track: Tracker::new(Arc::clone(&self.tables)),
        }
    }

    pub(super) fn truth(&self, id: &str) -> Result<Truth, ChecksError> {
        Ok(self.evaluation().truth(id, DEPTH)?.truth)
    }

    /// What the claim reads. A contradiction reads by its derivation: its own truth is false before a change and after
    /// it, and what a reductio rests on is that it follows.
    pub(super) fn claim(&self, id: &str) -> Result<Read, ChecksError> {
        let held = self.of.held(id)?;
        if held.is_some_and(|r| says::is_falsum(&r.properties)) {
            self.evaluation().derivation(id, DEPTH)
        } else {
            self.evaluation().truth(id, DEPTH)
        }
    }

    pub(super) fn step(&self, id: &str) -> Result<Box<StepReading>, ChecksError> {
        self.evaluation().step(id, DEPTH)
    }

    /// The conditions of the check that no longer hold outright.
    pub(super) fn stale_conditions(
        &self,
        check: &str,
    ) -> Result<Vec<ConditionReading>, ChecksError> {
        let mut conditions = self.evaluation().conditions(check, DEPTH)?;
        conditions.retain(|c| c.reads != "holds");
        Ok(conditions)
    }

    /// Whether the decision's ruling on the result is in force.
    pub(super) fn ruled(&self, decision: &str, result: &str) -> Result<Ruled, ChecksError> {
        self.evaluation().ruled(decision, result, DEPTH)
    }

    /// Of the lines something holds on, those that rest on nothing lost.
    fn lines_left(&self, lines: Vec<Condition>) -> Vec<Condition> {
        let mut lines = lines;
        lines.retain(|line| line.assumes.is_disjoint(&self.lost));
        lines
    }

    /// What this reading leaves of a claim once the lines that rest on a dropped assumption go.
    pub(super) fn left_of(&self, read: Read) -> Left {
        let mut truth = read.truth;
        let mut lines = Vec::new();
        if truth == Truth::Holds {
            lines = self.lines_left(read.lines);
            if lines.is_empty() {
                truth = Truth::Unknown;
            }
        }
        Left {
            truth,
            lines,
            contested: !read.contested_by.is_empty(),
        }
    }

    /// The step's verdict once the lines that rest on a dropped assumption go.
    pub(super) fn verdict_left(&self, step: &StepReading) -> Truth {
        let holds_on_another = || {
            let mut lines = step.lines.iter();
            lines.any(|line| line.assumes.is_disjoint(&self.lost))
        };
        if step.verdict == Truth::Holds && !holds_on_another() {
            Truth::Unknown
        } else {
            step.verdict
        }
    }
}
