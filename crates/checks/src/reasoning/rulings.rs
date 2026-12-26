//! The owner's ruling on a result: what makes a result refute what it goes against, instead of contesting it.
//!
//! A result, a piece of evidence or a statistical test, only contests on its own. A decision that concedes it, that is
//! accepted, that an approver signed and that holds, is a ruling in force while nothing it holds under is taken away.
//! What the result goes against then reads refuted by the ruling, and so does each hypothesis discharged into it or
//! taken up beneath it. The ruling names what is held on purpose beneath it: the refutation holds only as far as that.
//!
//! Drawn from reflow2 0.105.0's `inference_ruling.rs` (`is_result`, `approvers_of`, `rulings_on`, `ruling_roots`,
//! `held_beneath`, `hypotheses_of`, `ruling_state`, `ruling_of_result`, `ruling_on_hypothesis`), with its words. What
//! differs is the second named difference of this unit: a decision or a result an accepted decision has withdrawn
//! rules on nothing. What a change takes the force of is in [`super::change`].

use std::collections::{BTreeSet, VecDeque};
use std::rc::Rc;

use kinds::verification::hypothesis_test::HypothesisTest;
use schema::names::{link, record};

use super::links::{Reasoning, WALK_CAP};
use super::objections::{concedes, is_an_attack};
use super::reading::RulingReading;
use super::rules::Truth;
use super::says::{self, text};
use super::truth::Evaluation;
use crate::check::ChecksError;

/// Whether a ruling is in force, and why not.
pub(super) enum Ruled {
    InForce(Box<RulingReading>),
    NotInForce(String),
}

/// What a ruling rests on, read off the links: walks to the ground, made once for a ruling.
pub(super) struct Grounds {
    signed_by: Vec<String>,
    /// What the result goes against.
    against: Vec<String>,
    /// What is held on purpose beneath that and beneath the ruling's own steps.
    given: Vec<String>,
    /// The hypotheses of the same.
    hypotheses: Vec<String>,
}

impl Evaluation<'_, '_> {
    /// The ruling on the result that is in force, the first in order of id; else why the first is not; none when no
    /// decision concedes it.
    pub(super) fn ruling_on(
        &mut self,
        result: &str,
        depth: usize,
        said: bool,
    ) -> Result<Option<Ruled>, ChecksError> {
        let mut first_not = None;
        for decision in self.of.rulings_on(result)? {
            match self.ruled_said(&decision, result, depth, said)? {
                in_force @ Ruled::InForce(_) => return Ok(Some(in_force)),
                not => first_not = first_not.or(Some(not)),
            }
        }
        Ok(first_not)
    }

    /// Whether the decision's ruling on the result is in force.
    pub(super) fn ruled(
        &mut self,
        decision: &str,
        result: &str,
        depth: usize,
    ) -> Result<Ruled, ChecksError> {
        self.ruled_said(decision, result, depth, true)
    }

    /// The same, with why the decision does not hold only when that is `said`.
    fn ruled_said(
        &mut self,
        decision: &str,
        result: &str,
        depth: usize,
        said: bool,
    ) -> Result<Ruled, ChecksError> {
        // By its status, not by its reading: a decision a chain concludes reads as the chain whatever its status, and
        // a ruling is its owner's word.
        if let Some(why) = self.of.not_accepted(decision)? {
            return Ok(Ruled::NotInForce(why));
        }
        let read = self.asked(decision, depth.saturating_sub(1), said)?;
        if read.truth != Truth::Holds {
            return Ok(Ruled::NotInForce(format!(
                "{decision} would rule on it and is not in force ({}), so the result only contests",
                read.why
            )));
        }
        self.of.in_force(decision, result, self.lost)
    }

    /// The ruling in force that refutes the hypothesis: one whose result goes against a claim it was discharged into
    /// or derived under, or whose own step rests on one.
    pub(super) fn ruling_on_hypothesis(
        &mut self,
        id: &str,
        depth: usize,
    ) -> Result<Option<Box<RulingReading>>, ChecksError> {
        for (decision, result) in self.of.rulings_bearing_on(id)? {
            if let Ruled::InForce(ruling) = self.ruled_said(&decision, &result, depth, false)?
                && ruling.hypotheses.iter().any(|h| h == id)
            {
                return Ok(Some(ruling));
            }
        }
        Ok(None)
    }
}

impl Reasoning<'_> {
    /// Whether the record is a result: a piece of evidence or a statistical test.
    pub(super) fn is_result(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(self.held(id)?.is_some_and(|r| {
            says::is_evidence(&r.properties)
                || (r.record_type == record::VERIFICATION && HypothesisTest::is_held(&r.properties))
        }))
    }

    /// The decisions that concede the result, in order of id.
    fn rulings_on(&self, result: &str) -> Result<BTreeSet<String>, ChecksError> {
        let mut decisions = BTreeSet::new();
        for l in self.into(result, link::CONTRADICTS)? {
            if concedes(&l)
                && self.get(record::DECISION, &l.from)?.is_some()
                && !self.is_withdrawn(&l.from)?
            {
                decisions.insert(l.from);
            }
        }
        Ok(decisions)
    }

    /// Why a decision rules on nothing for its status.
    fn not_accepted(&self, decision: &str) -> Result<Option<String>, ChecksError> {
        let held = self.get(record::DECISION, decision)?;
        let status = held.as_ref().and_then(|d| text(&d.properties, "status"));
        Ok((status != Some("accepted")).then(|| {
            format!(
                "{decision} would rule on it and is {}, not accepted, so the result only contests",
                status.unwrap_or("proposed")
            )
        }))
    }

    /// Who signed the decision: each contributor its links name as approver.
    fn approvers_of(&self, decision: &str) -> Result<Vec<String>, ChecksError> {
        let signed = self.out_of(decision, link::AUTHORED_BY)?;
        let by: BTreeSet<String> = signed
            .into_iter()
            .filter(|l| {
                says::list(&l.properties, "roles")
                    .iter()
                    .any(|r| r == "approver")
                    || text(&l.properties, "role") == Some("approver")
            })
            .map(|l| l.to)
            .collect();
        Ok(by.into_iter().collect())
    }

    fn grounds(&self, decision: &str, result: &str) -> Result<Rc<Grounds>, ChecksError> {
        let ruling = (decision.to_string(), result.to_string());
        if let Some(grounds) = self.grounds.borrow().get(&ruling) {
            return Ok(Rc::clone(grounds));
        }
        let grounds = Rc::new(self.read_grounds(decision, result)?);
        self.grounds
            .borrow_mut()
            .insert(ruling, Rc::clone(&grounds));
        Ok(grounds)
    }

    /// What the ruling rests on beneath the claims it goes against, and so refutes or is lost with.
    pub(super) fn ruled_beneath(
        &self,
        decision: &str,
        result: &str,
    ) -> Result<Vec<String>, ChecksError> {
        Ok(self.grounds(decision, result)?.hypotheses.clone())
    }

    fn read_grounds(&self, decision: &str, result: &str) -> Result<Grounds, ChecksError> {
        let attacks = self.out_of(result, link::CONTRADICTS)?;
        let against: BTreeSet<String> = attacks
            .into_iter()
            .filter(is_an_attack)
            .map(|l| l.to)
            .collect();
        let mut grounds = BTreeSet::new();
        for step in self.concluding(decision)? {
            let premises = self.premises(&step)?.into_iter().map(|p| p.id);
            grounds.extend(premises.filter(|p| p != result));
        }
        let against: Vec<String> = against.into_iter().collect();
        let roots: Vec<String> = against.iter().cloned().chain(grounds).collect();
        let mut given = BTreeSet::new();
        for (_, premise, assumed) in self.support(&roots)? {
            if assumed && !given.contains(&premise) && self.is_held_on_purpose(&premise)? {
                given.insert(premise);
            }
        }
        let mut hypotheses = BTreeSet::new();
        for root in &roots {
            self.hypotheses_of(root, &mut hypotheses)?;
        }
        Ok(Grounds {
            signed_by: self.approvers_of(decision)?,
            against,
            given: given.into_iter().collect(),
            hypotheses: hypotheses.into_iter().collect(),
        })
    }

    /// The ruling of a decision that is accepted and holds, while it is signed and nothing it holds under is lost.
    fn in_force(
        &self,
        decision: &str,
        result: &str,
        lost: &BTreeSet<String>,
    ) -> Result<Ruled, ChecksError> {
        let grounds = self.grounds(decision, result)?;
        let Grounds {
            signed_by,
            against,
            given,
            hypotheses,
        } = &*grounds;
        if signed_by.is_empty() {
            return Ok(Ruled::NotInForce(format!(
                "{decision} would rule on it, and no approver signed its acceptance: a ruling is the owner's signed \
                 word (set_decision_status with `approver`), so the result only contests"
            )));
        }
        let taken: Vec<&str> = std::iter::once(result)
            .chain(given.iter().map(String::as_str))
            .filter(|id| lost.contains(*id))
            .collect();
        if !taken.is_empty() {
            let under = if given.is_empty() {
                String::new()
            } else {
                format!(" given {}", given.join(", "))
            };
            return Ok(Ruled::NotInForce(format!(
                "{decision} ruled on it{under}, and the change takes away {}: the ruling is no longer in force",
                taken.join(", ")
            )));
        }
        let given_said = if given.is_empty() {
            "on the ruling alone: nothing beneath it is held on purpose as a model or a principle"
                .to_string()
        } else {
            format!(
                "conditional on what is held on purpose beneath it, {}: if one of them fails, so does the refutation",
                given.join(", ")
            )
        };
        let why = format!(
            "refuted by the owner's ruling {decision} (signed by {}) on the result {result}, {given_said}. A result \
             alone only contests; this is the owner's judgement that the miss lies here",
            signed_by.join(", ")
        );
        Ok(Ruled::InForce(Box::new(RulingReading {
            ruling: decision.to_string(),
            result: result.to_string(),
            signed_by: signed_by.clone(),
            against: against.clone(),
            hypotheses: hypotheses.clone(),
            given: given.clone(),
            why,
        })))
    }

    pub(super) fn is_a_hypothesis(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(self
            .held(id)?
            .is_some_and(|r| says::kind(&r.properties) == Some("hypothesis")))
    }

    fn discharged_by(&self, step: &str) -> Result<Vec<String>, ChecksError> {
        let step = self.get(record::INFERENCE, step)?;
        Ok(step
            .map(|s| says::list(&s.properties, "discharges"))
            .unwrap_or_default())
    }

    /// The hypotheses of the claim: those a step concluding it discharges, and those taken up beneath it that no step
    /// on the way discharges.
    fn hypotheses_of(&self, claim: &str, out: &mut BTreeSet<String>) -> Result<(), ChecksError> {
        for step in self.concluding(claim)? {
            for h in self.discharged_by(&step)? {
                if self.is_a_hypothesis(&h)? {
                    out.insert(h);
                }
            }
        }
        let support = self.support(&[claim.to_string()])?;
        let steps: BTreeSet<&str> = support.iter().map(|(step, ..)| step.as_str()).collect();
        let mut discharged = BTreeSet::new();
        for step in steps {
            discharged.extend(self.discharged_by(step)?);
        }
        for (_, premise, assumed) in &support {
            if *assumed && !discharged.contains(premise) && self.is_a_hypothesis(premise)? {
                out.insert(premise.clone());
            }
        }
        Ok(())
    }

    /// Every claim the hypothesis was derived under or discharged into: forward from the steps that take it up, to
    /// the step that discharges it.
    fn derived_under(&self, id: &str) -> Result<BTreeSet<String>, ChecksError> {
        let mut claims = BTreeSet::new();
        let mut to_read: VecDeque<String> = self.assuming(id)?.into();
        let mut seen: BTreeSet<String> = to_read.iter().cloned().collect();
        let mut read = 0;
        while let Some(step) = to_read.pop_front() {
            read += 1;
            if read > WALK_CAP {
                break;
            }
            let Some(claim) = self.conclusion(&step)? else {
                continue;
            };
            if !claims.insert(claim.clone()) || self.discharged_by(&step)?.iter().any(|h| h == id) {
                continue;
            }
            for next in self.resting_on(&claim)? {
                if seen.insert(next.clone()) {
                    to_read.push_back(next);
                }
            }
        }
        Ok(claims)
    }

    /// Each decision with a result it concedes that bears on the hypothesis: its result goes against one of the claims
    /// derived under it, or a step concluding the decision rests on one.
    pub(super) fn rulings_bearing_on(
        &self,
        id: &str,
    ) -> Result<BTreeSet<(String, String)>, ChecksError> {
        let mut rulings = BTreeSet::new();
        for claim in self.derived_under(id)? {
            for l in self.into(&claim, link::CONTRADICTS)? {
                if is_an_attack(&l) && self.is_result(&l.from)? && !self.is_withdrawn(&l.from)? {
                    for decision in self.rulings_on(&l.from)? {
                        rulings.insert((decision, l.from.clone()));
                    }
                }
            }
            for step in self.resting_on(&claim)? {
                let Some(decision) = self.conclusion(&step)? else {
                    continue;
                };
                if self.get(record::DECISION, &decision)?.is_none()
                    || self.is_withdrawn(&decision)?
                {
                    continue;
                }
                for l in self.out_of(&decision, link::CONTRADICTS)? {
                    if concedes(&l) && self.is_result(&l.to)? && !self.is_withdrawn(&l.to)? {
                        rulings.insert((decision.clone(), l.to));
                    }
                }
            }
        }
        Ok(rulings)
    }
}
