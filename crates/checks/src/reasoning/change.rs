//! What a change to some records does to the lines of reasoning that rest on them, as one plain value: the steps it
//! reaches, the reasons to exist and the arguments it costs, the objections it brings back, the checks it leaves stale,
//! the rulings it takes the force of, and what is recorded as equivalent to something it touches.
//!
//! It answers "what if these no longer held", the question asked before the edit. Each part is left out when there is
//! none of it, so a change that touches no reasoning answers an empty object.
//!
//! Drawn from reflow2 0.105.0's `propagate.rs` (the part of `propagate_from` that asks the evaluator, and those fields
//! of `BlastRadius`), `inference.rs` (`InferenceWalk`, `StaleCheck`), `inference_ruling.rs` (`rulings_lost`) and
//! `equivalence.rs` (`equivalents_of`), with their fields and their words. What differs: what counts nowhere is not
//! listed.

use std::collections::{BTreeMap, BTreeSet};

use graph::ById;
use schema::names::{link, record};

use super::impact::StepImpact;
use super::links::Reasoning;
use super::reading::ConditionReading;
use super::reason_lost::{ArgumentLost, ReasonToExistLost};
use super::rules::Truth;
use super::rulings::Ruled;
use super::walk::{ObjectionReturning, Walk};
use crate::check::ChecksError;

/// What a change does to the reasoning, under the names `propagate_from` serves its parts by in reflow2.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub(crate) struct ChangeReading {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub inferences: Vec<StepImpact>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub reasons_to_exist_lost: Vec<ReasonToExistLost>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub arguments_lost: Vec<ArgumentLost>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub objections_returning: Vec<ObjectionReturning>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub checks_gone_stale: Vec<StaleCheck>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rulings_lost: Vec<RulingLost>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub equivalents_reached: Vec<EquivalentReached>,
}

/// A check the change leaves stale, with each condition it was run against that no longer holds outright.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub(crate) struct StaleCheck {
    pub check: String,
    pub conditions: Vec<ConditionReading>,
}

/// An owner's ruling the change takes the force of: its result only contests again.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub(crate) struct RulingLost {
    pub ruling: String,
    pub result: String,
    /// What the ruling refuted.
    pub against: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hypotheses: Vec<String>,
    /// What of it the change takes away: the ruling itself, its result, or something it holds under.
    pub taken: Vec<String>,
    pub why: String,
}

/// A statement recorded as equivalent to one the change touches.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub(crate) struct EquivalentReached {
    pub from: String,
    pub to: String,
    /// The statement that shows it, when the link names one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// `asserted`, `holds`, `conditional`, `unsupported` or `refuted`.
    pub reads: &'static str,
    pub why: String,
}

impl Reasoning<'_> {
    /// What it does to the reasoning when these no longer hold. A seed the design does not hold changes nothing.
    pub(crate) fn change(&self, seeds: &[&str]) -> Result<ChangeReading, ChecksError> {
        let mut walk = Walk::from(self, seeds)?;
        let mut reading = ChangeReading {
            inferences: walk.impacts(seeds)?,
            ..ChangeReading::default()
        };
        reading.checks_gone_stale = self.checks_gone_stale(&walk, &reading.inferences)?;
        reading.rulings_lost = self.rulings_lost(&walk)?;
        reading.objections_returning = walk.returning;
        let lost = self.left_unsupported(seeds, &reading.inferences)?;
        reading.reasons_to_exist_lost = self.reasons_to_exist_lost(&lost)?;
        reading.arguments_lost = self.arguments_lost(&lost)?;
        reading.equivalents_reached = self.equivalents_reached(seeds, &reading.inferences)?;
        Ok(reading)
    }

    fn checks_gone_stale(
        &self,
        walk: &Walk<'_, '_>,
        impacts: &[StepImpact],
    ) -> Result<Vec<StaleCheck>, ChecksError> {
        let concluded = impacts.iter().filter_map(|i| i.conclusion.as_ref());
        let touched: BTreeSet<&String> = walk.after.lost().iter().chain(concluded).collect();
        let mut checks = BTreeSet::new();
        for id in touched {
            for l in self.out_of(id, link::CONSTRAINS)? {
                if self.get(record::VERIFICATION, &l.to)?.is_some() && !self.is_withdrawn(&l.to)? {
                    checks.insert(l.to);
                }
            }
        }
        let mut stale = Vec::new();
        for check in checks {
            if !walk.before.stale_conditions(&check)?.is_empty() {
                continue;
            }
            let conditions = walk.after.stale_conditions(&check)?;
            if !conditions.is_empty() {
                stale.push(StaleCheck { check, conditions });
            }
        }
        Ok(stale)
    }

    fn rulings_lost(&self, walk: &Walk<'_, '_>) -> Result<Vec<RulingLost>, ChecksError> {
        let mut out = Vec::new();
        for (decision, result) in self.rulings()? {
            let Ruled::InForce(was) = walk.before.ruled(decision, result)? else {
                continue;
            };
            let Ruled::NotInForce(why) = walk.after.ruled(decision, result)? else {
                continue;
            };
            let holds_under = [decision, result].into_iter().chain(&was.given);
            out.push(RulingLost {
                ruling: decision.clone(),
                result: result.clone(),
                taken: holds_under
                    .filter(|id| walk.after.loses(id))
                    .cloned()
                    .collect(),
                against: was.against,
                hypotheses: was.hypotheses,
                why,
            });
        }
        Ok(out)
    }

    fn equivalents_reached(
        &self,
        seeds: &[&str],
        impacts: &[StepImpact],
    ) -> Result<Vec<EquivalentReached>, ChecksError> {
        let mut touched = BTreeSet::new();
        for seed in seeds {
            if !matches!(self.view.record_by_id(seed)?, ById::Absent) {
                touched.insert(seed.to_string());
            }
        }
        for impact in impacts {
            let reads = impact.claim.conclusion_reads;
            if !matches!(
                reads,
                "still_supported" | "accepted_without_a_holding_chain"
            ) {
                touched.extend(impact.conclusion.clone());
            }
        }
        let mut reached = Vec::new();
        for from in touched {
            // The first link to each counts, one from here before one to here.
            let mut to = BTreeMap::new();
            for (other, by) in self.equivalent_to(&from)? {
                if other != from && !self.counts_nowhere(&other)? {
                    to.entry(other).or_insert(by);
                }
            }
            for (to, by) in to {
                let reads = self.equivalence_reads(by.as_deref())?;
                reached.push(EquivalentReached {
                    why: format!(
                        "{to} is proven equivalent to {from} ({reads}): whatever refutes or establishes {from} settles \
                         {to} too; its own reading does not move until then"
                    ),
                    from: from.clone(),
                    to,
                    by,
                    reads,
                });
            }
        }
        Ok(reached)
    }

    /// How an equivalence stands by the statement that shows it.
    pub(super) fn equivalence_reads(&self, by: Option<&str>) -> Result<&'static str, ChecksError> {
        let Some(by) = by else {
            return Ok("asserted");
        };
        let read = self.truth(by)?;
        Ok(match read.truth {
            Truth::Holds if read.lightest().is_conditional() => "conditional",
            Truth::Holds => "holds",
            Truth::Fails => "refuted",
            Truth::Unknown => "unsupported",
        })
    }
}
