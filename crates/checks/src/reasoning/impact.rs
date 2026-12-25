//! What a change does to one step it reaches, and what the claim that step concludes is left with.
//!
//! The step's own words are of its rule: `weakened` when it still holds, `unsupported` when it held and holds no more,
//! `broken` when it fails, `unknown` when it did not hold before either. The claim's are its own, across every step
//! that concludes it. A claim the walk counted lost is read on what it is left with, over every other loss, and so is a
//! step that was lost; only a seed reads as lost.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`InferenceImpact`, `PartReading`, `reads_as`, and the rows of
//! `inference_walk_full`), with its fields, when each is left out, and its answers. What a claim is left with is worked
//! out once for all the steps that conclude it, and which routes to it the change leaves alone from what rests on
//! something lost, walked once, where reflow2 does both again for each row.

use std::collections::{BTreeMap, BTreeSet};

use schema::names::link;

use super::claimants::Unclaimed;
use super::lines::LineConditions;
use super::reading::{PremiseReading, Read};
use super::rules::Truth;
use super::says;
use super::walk::Walk;
use crate::check::ChecksError;

/// What a change does to one step (reflow2's `InferenceImpact`).
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct StepImpact {
    pub inference: String,
    /// `weakened`, `unsupported`, `broken` or `unknown`: the step's word, and never the claim's.
    pub impact: &'static str,
    pub rule: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub k: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_name: Option<String>,
    pub conclusion: Option<String>,
    /// How many steps from a seed: one when a seed is its premise, and one more for each claim that fell on the way.
    pub distance: usize,
    /// Its verdict as the design stands, and with what is lost counted.
    pub before: Truth,
    pub after: Truth,
    pub lost_premises: Vec<String>,
    /// Those of them that are bridges.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub bridges_lost: Vec<String>,
    #[serde(flatten)]
    pub claim: ClaimLeft,
    /// The refuted suppositions the step rests on after the change.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rests_on_refuted_suppositions: Vec<String>,
    /// Which part still stands, of a conclusion made of its premises.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<PartReading>,
    pub premises: Vec<PremiseReading>,
}

/// What the claim a step concludes is left with.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct ClaimLeft {
    pub conclusion_after: Truth,
    /// `still_supported`, `accepted_without_a_holding_chain`, `contested`, `claimed`, `open`, `unsupported` or
    /// `refuted`.
    pub conclusion_reads: &'static str,
    /// Who still claims it, when nothing holds it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub claimed_by: Vec<String>,
    /// The steps that still hold it.
    pub still_supported_by: Vec<String>,
    /// What it read before: `holds`, `conditional`, `contested`, `claimed`, `unsupported` or `refuted`.
    pub conclusion_was: &'static str,
    /// Every line it still holds on.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub still_holds_under: Vec<LineConditions>,
    /// The other steps that conclude it and that the change does not touch, whatever each reads.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub untouched_routes: Vec<String>,
}

/// One part of a conclusion made of its premises.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct PartReading {
    pub id: String,
    /// `stands`, `unsupported` or `refuted`.
    pub reads: &'static str,
}

/// How a claim reads, in one word.
fn word_for(read: &Read) -> &'static str {
    match read.truth {
        Truth::Holds if read.lightest().is_conditional() => "conditional",
        Truth::Holds => "holds",
        Truth::Fails => "refuted",
        Truth::Unknown if !read.contested_by.is_empty() => "contested",
        Truth::Unknown => "unsupported",
    }
}

/// What the rows of one walk share.
#[derive(Default)]
struct AcrossRows {
    claims: BTreeMap<String, ClaimLeft>,
    unclaimed: Unclaimed,
    /// The steps that rest on something lost, at any depth.
    touched: Option<BTreeSet<String>>,
}

impl Walk<'_, '_> {
    /// What the change does to each step it reached, the nearest first.
    pub(super) fn impacts(&mut self, seeds: &[&str]) -> Result<Vec<StepImpact>, ChecksError> {
        let mut shared = AcrossRows::default();
        let mut impacts = Vec::new();
        for (step, distance) in self.reached.clone() {
            self.of.goes_on()?;
            impacts.push(self.impact(step, distance, seeds, &mut shared)?);
        }
        // They came in order of id, which stays the order among those equally far.
        impacts.sort_by_key(|i| i.distance);
        Ok(impacts)
    }

    fn impact(
        &mut self,
        step: String,
        distance: usize,
        seeds: &[&str],
        shared: &mut AcrossRows,
    ) -> Result<StepImpact, ChecksError> {
        let before = self.before.step(&step)?.verdict;
        let (left, after) = if self.after.loses(&step) {
            let left = self.after.but_for(&step, |others| others.step(&step))?;
            (left, self.of.when_lost(&step)?.truth)
        } else {
            let left = self.after.step(&step)?;
            let after = self.after.verdict_left(&left);
            (left, after)
        };
        let claim = match &left.conclusion {
            Some(claim) => match shared.claims.get(claim) {
                Some(known) => known.clone(),
                None => {
                    let read = self.claim_left(claim, seeds, shared)?;
                    shared.claims.insert(claim.clone(), read.clone());
                    read
                }
            },
            None => ClaimLeft {
                conclusion_after: Truth::Unknown,
                conclusion_reads: "unsupported",
                claimed_by: Vec::new(),
                still_supported_by: Vec::new(),
                conclusion_was: "unsupported",
                still_holds_under: Vec::new(),
                untouched_routes: Vec::new(),
            },
        };
        let premises = left.premises.iter().map(|p| &p.id);
        let lost_premises: Vec<String> =
            premises.filter(|p| self.after.loses(p)).cloned().collect();
        let mut bridges_lost = Vec::new();
        for id in &lost_premises {
            let held = self.of.held(id)?;
            if held.is_some_and(|r| says::kind(&r.properties) == Some("bridge")) {
                bridges_lost.push(id.clone());
            }
        }
        let parts = match left.conclusion_form {
            Some(_) => left.premises.iter().map(PartReading::of).collect(),
            None => Vec::new(),
        };
        Ok(StepImpact {
            inference: step,
            impact: match (before, after) {
                (_, Truth::Holds) => "weakened",
                (_, Truth::Fails) => "broken",
                (Truth::Holds, Truth::Unknown) => "unsupported",
                (_, Truth::Unknown) => "unknown",
            },
            rule: left.rule,
            k: left.k,
            rule_name: left.rule_name,
            conclusion: left.conclusion,
            distance,
            before,
            after,
            lost_premises,
            bridges_lost,
            claim,
            rests_on_refuted_suppositions: left.rests_on_refuted_suppositions,
            parts,
            premises: left.premises,
        })
    }

    fn claim_left(
        &mut self,
        claim: &str,
        seeds: &[&str],
        shared: &mut AcrossRows,
    ) -> Result<ClaimLeft, ChecksError> {
        let mut was = word_for(&self.before.claim(claim)?);
        let nothing_lost = self.before.lost();
        if was == "unsupported"
            && !self
                .of
                .claimants(claim, nothing_lost, &mut shared.unclaimed)?
                .is_empty()
        {
            was = "claimed";
        }
        let read = if self.after.loses(claim) && !seeds.contains(&claim) {
            self.after.but_for(claim, |others| others.claim(claim))?
        } else {
            self.after.claim(claim)?
        };
        let left = self.after.left_of(read);
        let claimed_by = if left.truth == Truth::Unknown {
            self.of
                .claimants(claim, self.after.lost(), &mut shared.unclaimed)?
        } else {
            Vec::new()
        };
        let (still_supported_by, untouched_routes) =
            self.other_routes(claim, left.truth, shared)?;
        let reads = match left.truth {
            // An accepted decision stands on its owner's word whatever its chain does, and says that it does.
            Truth::Holds
                if still_supported_by.is_empty() && self.of.is_accepted_decision(claim)? =>
            {
                "accepted_without_a_holding_chain"
            }
            Truth::Holds => "still_supported",
            Truth::Fails => "refuted",
            Truth::Unknown if left.contested => "contested",
            Truth::Unknown if !claimed_by.is_empty() => "claimed",
            Truth::Unknown if was == "claimed" => "open",
            Truth::Unknown => "unsupported",
        };
        let still_holds_under = if reads == "still_supported" {
            left.lines.iter().map(LineConditions::of).collect()
        } else {
            Vec::new()
        };
        Ok(ClaimLeft {
            conclusion_after: left.truth,
            conclusion_reads: reads,
            claimed_by,
            still_supported_by,
            conclusion_was: was,
            still_holds_under,
            untouched_routes,
        })
    }

    /// Of the steps that conclude the claim, those that hold it still, and those the change does not touch.
    fn other_routes(
        &self,
        claim: &str,
        after: Truth,
        shared: &mut AcrossRows,
    ) -> Result<(Vec<String>, Vec<String>), ChecksError> {
        let (mut supporting, mut untouched) = (Vec::new(), Vec::new());
        for step in self.of.concluding(claim)? {
            if self.after.loses(&step) {
                continue;
            }
            if after == Truth::Holds {
                let read = self.after.step(&step)?;
                if self.after.verdict_left(&read) == Truth::Holds {
                    supporting.push(step.clone());
                }
            }
            if self.reached.contains_key(&step) {
                continue;
            }
            let touched = match &mut shared.touched {
                Some(touched) => touched,
                none => none.insert(self.resting_on_the_lost()?),
            };
            if !touched.contains(&step) {
                untouched.push(step);
            }
        }
        Ok((supporting, untouched))
    }

    /// Every step that rests on something lost at any depth, read off the links alone, assumed premises too.
    fn resting_on_the_lost(&self) -> Result<BTreeSet<String>, ChecksError> {
        let mut steps = BTreeSet::new();
        let mut seen = self.after.lost().clone();
        let mut to_read: Vec<String> = seen.iter().cloned().collect();
        while let Some(id) = to_read.pop() {
            self.of.goes_on()?;
            let mut taking_it_up = self.of.resting_on(&id)?;
            taking_it_up.extend(self.of.assuming(&id)?);
            for step in taking_it_up {
                if !steps.insert(step.clone()) {
                    continue;
                }
                for l in self.of.out_of(&step, link::CONCLUDES)? {
                    if seen.insert(l.to.clone()) {
                        to_read.push(l.to);
                    }
                }
            }
        }
        Ok(steps)
    }
}

impl PartReading {
    fn of(premise: &PremiseReading) -> Self {
        Self {
            id: premise.id.clone(),
            reads: match premise.truth {
                Truth::Holds => "stands",
                Truth::Fails => "refuted",
                Truth::Unknown => "unsupported",
            },
        }
    }
}
