//! Delivery through a step, as the reports ask it: what delivers a requirement and in which way,
//! and the functions and checks that a delivery comes down to.
//!
//! How a requirement stands is [`Reasoning::standing`]: its own functions first; then, when a step that stands concludes
//! it, the steps that hold outright and never its pieces; else its pieces. The reports ask it through
//! [`crate::gaps::deliveries::Deliveries`].
//!
//! Drawn from reflow2 0.105.0's `report.rs` (`requirement_delivered_by`, and of `delivery_coverage` what it asks of a step)
//! and `awaiting.rs` (`awaiting_word`, which says the way). What differs is the first named difference of this
//! unit. The ways are told apart here because reflow2's sentence for a requirement that awaits its owner's word calls
//! whatever is no piece a capability, "realized with a passing check", which a step is not.

use std::collections::BTreeSet;

use schema::names::record;

use super::links::Reasoning;
use super::rules::{DEPTH, Rule, Truth};
use super::truth::Evaluation;
use crate::check::ChecksError;
use crate::gaps::delivery::Standing;

/// The way a requirement is delivered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Through {
    /// Functions that cover all of it.
    Functions,
    /// Steps of reasoning that conclude it and hold outright.
    Steps,
    /// The requirements it was split into.
    Pieces,
}

/// What delivers a requirement, in order of id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Delivered {
    pub(crate) by: Vec<String>,
    pub(crate) through: Through,
}

/// What a delivery comes down to, through its steps and its pieces.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ComesDownTo {
    /// The functions built and checked.
    pub(crate) functions: BTreeSet<String>,
    /// The checks that are premises themselves.
    pub(crate) checks: BTreeSet<String>,
}

impl Reasoning<'_> {
    /// Whether a step that stands concludes the record: such a requirement counts among the satisfied, whatever satisfies
    /// it, and rolls up by its steps.
    pub(crate) fn is_concluded(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(!self.concluding(id)?.is_empty())
    }

    /// What delivers the requirement; none when it is not delivered.
    pub(crate) fn delivered(&self, requirement: &str) -> Result<Option<Delivered>, ChecksError> {
        let Standing::Delivered(by) = self.standing(requirement)? else {
            return Ok(None);
        };
        let through = self.through(requirement)?;
        Ok(Some(Delivered { by, through }))
    }

    /// The way a delivered requirement is.
    pub(crate) fn through(&self, requirement: &str) -> Result<Through, ChecksError> {
        Ok(if !self.delivered_by(requirement)?.is_empty() {
            Through::Functions
        } else if self.is_concluded(requirement)? {
            Through::Steps
        } else {
            Through::Pieces
        })
    }

    /// Whether the requirement would be delivered, were it wanted: asked of a piece that was withdrawn, to tell whether the
    /// whole reads delivered only because the piece is needed no more.
    pub(crate) fn is_delivered_if_wanted(&self, id: &str) -> Result<bool, ChecksError> {
        if !self.delivered_by(id)?.is_empty() {
            return Ok(true);
        }
        match self.is_concluded(id)? {
            true => self.is_delivered_by_a_step(id),
            false => self.is_delivered_by_its_pieces(id),
        }
    }

    /// The functions and the checks beneath a delivered requirement, through every step that holds and every piece: what is
    /// asked of the checks of a delivery (what they did not show) is asked of these. Nothing for one not delivered.
    pub(crate) fn comes_down_to(&self, requirement: &str) -> Result<ComesDownTo, ChecksError> {
        let mut found = ComesDownTo::default();
        let mut seen = BTreeSet::new();
        let mut to_read = Vec::new();
        if self.delivered(requirement)?.is_some() {
            to_read.push(requirement.to_string());
        }
        while let Some(id) = to_read.pop() {
            if !seen.insert(id.clone()) {
                continue;
            }
            self.goes_on()?;
            let of = self.type_of(&id)?;
            match of.as_deref() {
                Some(record::REQUIREMENT) => match self.delivered(&id)? {
                    Some(d) if d.through == Through::Functions => found.functions.extend(d.by),
                    Some(d) => to_read.extend(d.by),
                    // A statement holds and is not delivered: what shows it is beneath it all the same.
                    None => to_read.extend(self.holding_outright(&id)?),
                },
                Some(record::INFERENCE) => {
                    for premise in self.premises(&id)? {
                        if self.truth(&premise.id)?.truth == Truth::Holds {
                            to_read.push(premise.id);
                        }
                    }
                }
                Some(record::CAPABILITY) if self.outside.is_built_and_checked(&id)? => {
                    found.functions.insert(id);
                }
                Some(record::VERIFICATION) => {
                    found.checks.insert(id);
                }
                _ => to_read.extend(self.holding_outright(&id)?),
            }
        }
        Ok(found)
    }

    /// The step and how its premises stand by its rule, in a clause: what a report says of one that delivers a requirement.
    pub(crate) fn as_what_concludes(&self, step: &str) -> Result<String, ChecksError> {
        let read = Evaluation::new(self).step(step, DEPTH)?;
        let premises = read.holding + read.failing + read.unknown;
        let holding = read.holding;
        Ok(match Rule::read(&read.rule, read.k) {
            Ok(Rule::Any) => {
                format!("{step}, which needs one premise to hold: {holding} of {premises} do")
            }
            Ok(Rule::KOfN(k)) => {
                format!("{step}, which needs {k} premise(s) to hold: {holding} of {premises} do")
            }
            Ok(Rule::Immediate) if premises == 0 => {
                format!("{step}, grasped immediately, from no premise")
            }
            _ => format!("{step}, every premise of which holds"),
        })
    }

    /// The steps that conclude the record and hold on nothing open.
    fn holding_outright(&self, id: &str) -> Result<Vec<String>, ChecksError> {
        let mut holding = Vec::new();
        for step in self.concluding(id)? {
            if Evaluation::new(self).step(&step, DEPTH)?.holds_outright() {
                holding.push(step);
            }
        }
        Ok(holding)
    }
}
