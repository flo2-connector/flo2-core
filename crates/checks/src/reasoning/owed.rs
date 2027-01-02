//! What the reasoning of a whole design still owes, worked out: [`Reasoning::debt`].
//!
//! It is asked of a whole design each time somebody asks where the design stands, so each part of it is one pass: every
//! step is read once ([`super::ground_up`]), each claim's truth once, and what lies far beneath a claim is found by a pass
//! from the ground up and never by a walk from the claim. What is left of walks is said where each is made: from a step
//! that discharges an assumption, from both ends of a stated independence, from a step that generalizes, and from a claim
//! with a line that may be confirmed beside one that is not.
//!
//! A premise is counted as `reasoning_report` lists it, and a claim as its own record reads: what is worked out here in
//! a quicker way is held to those two by `tests/one_answer.rs`.
//!
//! Drawn from reflow2 0.105.0's `reasoning.rs` (`reasoning_debt_computed`), with its order. What differs is what an accepted
//! decision has withdrawn, and a requirement marked `dropped`: it is in no list and no count, as a step, a premise, a
//! claim or a check. A bridge is counted apart, and is no premise that cites no source (2027-01-02). A design whose every step was withdrawn owes nothing and has no debt to say.

use std::collections::{BTreeMap, BTreeSet};

use schema::names::{link, record};

use super::debt::{Lists, ReasoningDebt};
use super::findings::Unfollowed;
use super::ground_up::{Among, Steps};
use super::links::Reasoning;
use super::proof::ProofStatus;
use super::reading::Read;
use super::rules::{DEPTH, ReadsAs, Truth};
use super::rulings::Ruled;
use super::says::{self, text};
use super::statement::INCONSISTENT;
use super::truth::Evaluation;
use crate::check::ChecksError;

/// What was read of the claims that steps conclude, each list in order of id.
#[derive(Debug, Default)]
pub(super) struct Conclusions {
    /// Those that are shown, and not proven.
    shown: Vec<String>,
    /// Those whose status says more than their steps do.
    pub(super) unfollowed: Vec<Unfollowed>,
}

impl Reasoning<'_> {
    /// What the reasoning still owes, worked out once for a commit. None for a design with no step that stands: nothing
    /// is said where there is no reasoning.
    pub(crate) fn debt(&self) -> Result<Option<&ReasoningDebt>, ChecksError> {
        if let Some(debt) = self.known.whole.debt.get() {
            return Ok(debt.as_ref());
        }
        let debt = self.work_out_the_debt()?;
        Ok(self.known.whole.debt.get_or_init(|| debt).as_ref())
    }

    fn work_out_the_debt(&self) -> Result<Option<ReasoningDebt>, ChecksError> {
        let steps = self.steps()?;
        if steps.all.is_empty() {
            return Ok(None);
        }
        let stated = self.not_as_stated()?;
        let ids = |of: &dyn Fn(&super::ground_up::Step) -> bool| -> Vec<String> {
            let named = steps.all.iter().filter(|s| of(s));
            named.map(|s| s.id.clone()).collect()
        };
        let not_borne_out: BTreeSet<&String> =
            stated.independence.iter().map(|i| &i.step).collect();
        let mut lists = Lists {
            steps: steps.all.len(),
            unconfirmed: ids(&|s| !s.confirmed),
            cases: ids(&|s| s.leaves_its_cases_open),
            shown: self.conclusions()?.shown.clone(),
            undischarged: stated.undischarged.iter().map(|a| a.id.clone()).collect(),
            held_on_purpose: stated.held_on_purpose.clone(),
            generalizations: stated.generalizations.iter().map(|g| g.0.clone()).collect(),
            independence: not_borne_out.into_iter().cloned().collect(),
            inconsistent: self.inconsistent(steps)?,
            chainless: self.accepted_with_no_chain_that_holds(steps)?,
            stale: self.stale_checks()?,
            ..Lists::default()
        };
        self.read_foundations(steps, &mut lists)?;
        let (on_withdrawn, premises_withdrawn) = self.resting_on_what_its_source_withdrew(steps)?;
        let mut reasons = self.requirements_with_no_reason()?;
        reasons.extend(on_withdrawn);
        lists.reasons_lost = reasons.into_iter().collect();
        lists.premises_withdrawn = premises_withdrawn.into_iter().collect();
        for (decision, result) in self.rulings()? {
            self.goes_on()?;
            if let Ruled::InForce(ruling) = Evaluation::new(self).ruled(decision, result, DEPTH)? {
                lists.rulings.push(*ruling);
            }
        }
        Ok(Some(lists.into()))
    }

    /// The premises no step concludes: held on their owner's word or awaiting it, where a step reads them as intent; else
    /// a bridge, taken as given, cited, or uncited.
    fn read_foundations(&self, steps: &Steps, lists: &mut Lists) -> Result<(), ChecksError> {
        // Whether any step that reads it as intent finds it accepted.
        let mut as_intent: BTreeMap<&str, bool> = BTreeMap::new();
        let mut as_itself: BTreeSet<&str> = BTreeSet::new();
        for step in &steps.all {
            self.goes_on()?;
            let conclusion = step.concludes.first().map(String::as_str);
            for p in step.premises.iter().filter(|p| !p.assumed) {
                if !steps.concluding(&p.id).is_empty() || self.counts_nowhere(&p.id)? {
                    continue;
                }
                let reads_as = self.reads_as(&p.id, p.reads_as.as_deref(), conclusion)?;
                if reads_as == Some(ReadsAs::Intent) {
                    let (read, _) = self.premise_reads(p, conclusion)?;
                    *as_intent.entry(&p.id).or_default() |= read.truth == Truth::Holds;
                } else {
                    as_itself.insert(&p.id);
                }
            }
        }
        for id in as_itself.iter().chain(as_intent.keys()) {
            if self
                .held(id)?
                .is_some_and(|r| says::is_a_bridge(&r.properties))
            {
                lists.bridges.insert(id.to_string());
            }
        }
        for (id, held) in as_intent {
            let list = if held {
                &mut lists.held_on_word
            } else {
                &mut lists.awaiting_word
            };
            list.push(id.to_string());
        }
        for id in as_itself {
            let Some(held) = self.held(id)? else {
                continue;
            };
            if held.record_type == record::ARTIFACT || lists.bridges.contains(id) {
                continue;
            }
            let properties = &held.properties;
            if says::is_cited_result(properties) || says::is_evidence(properties) {
                lists.stated_foundations += 1;
                if self.pinned_sources(id)?.is_empty() {
                    lists.unverified.push(id.to_string());
                }
            } else if says::is_taken_as_given(properties) {
                lists.stated_foundations += 1;
            } else if !self.cites_a_source(id)? {
                lists.uncited.push(id.to_string());
            }
        }
        Ok(())
    }

    /// What each claim that a step concludes comes to, as far as the debt and the finding on its status ask: one evaluation
    /// for each claim, read once for a commit. Past the bound a claim is worked out over all of its levels, and what was
    /// read on the way is known to that evaluation alone, so everything asked of the claim is asked of it.
    pub(super) fn conclusions(&self) -> Result<&Conclusions, ChecksError> {
        if let Some(conclusions) = self.known.whole.conclusions.get() {
            return Ok(conclusions);
        }
        let steps = self.steps()?;
        let unconfirmed = (0..steps.all.len()).filter(|s| {
            let step = &steps.all[*s];
            !step.confirmed
                || step
                    .premises
                    .iter()
                    .any(|p| self.is_unproven_elsewhere(&p.id))
        });
        let over_unconfirmed = steps.and_above(unconfirmed);
        let confirmed_down = steps.confirmed_down(|premise| self.is_unproven_elsewhere(premise));
        let mut found = Conclusions::default();
        for claim in &steps.conclusions {
            self.goes_on()?;
            let mut evaluation = Evaluation::new(self);
            let read = evaluation.truth(claim, DEPTH)?;
            let passes = (&over_unconfirmed, &confirmed_down);
            if self.is_shown(claim, &read, &mut evaluation, steps, passes)? {
                found.shown.push(claim.clone());
            }
            let unfollowed = self.unfollowed(claim, read, &mut evaluation)?;
            found.unfollowed.extend(unfollowed);
        }
        Ok(self.known.whole.conclusions.get_or_init(|| found))
    }

    /// Whether the claim reads `shown` ([`super::proof`]): it holds outright, and no line of it is confirmed all the way
    /// down. Two passes over all of the steps settle nearly every claim: one of its steps holds outright and rests on
    /// nothing unconfirmed, and it is proven, or none that holds is confirmed all the way down, and it is shown. What is
    /// left has a confirmed line beside an unconfirmed one, and its own record is asked.
    fn is_shown(
        &self,
        claim: &str,
        read: &Read,
        evaluation: &mut Evaluation<'_, '_>,
        steps: &Steps,
        (over_unconfirmed, confirmed_down): (&Among, &Among),
    ) -> Result<bool, ChecksError> {
        if read.truth != Truth::Holds || !read.lightest().is_outright() {
            return Ok(false);
        }
        let by_its_own_record = || -> Result<bool, ChecksError> {
            let proof = self.proof(claim, read)?;
            Ok(proof.is_some_and(|p| p.status == ProofStatus::Shown))
        };
        // A step on its own line is no step beneath itself, which the walk knows and the passes do not.
        if self.get(record::INFERENCE, claim)?.is_some() {
            return by_its_own_record();
        }
        let (mut a_line_holds, mut one_may_be_confirmed) = (false, false);
        for place in steps.concluding(claim) {
            let step = &steps.all[*place].id;
            let reading = evaluation.step(step, DEPTH)?;
            if reading.verdict == Truth::Holds {
                let rests_on_none = !over_unconfirmed.has(*place);
                if rests_on_none && reading.holds_as.is_none() {
                    return Ok(false);
                }
                a_line_holds = true;
                one_may_be_confirmed |= rests_on_none || confirmed_down.has(*place);
            }
        }
        if one_may_be_confirmed {
            return by_its_own_record();
        }
        Ok(a_line_holds)
    }

    /// The contradictions derived under no open assumption.
    fn inconsistent(&self, steps: &Steps) -> Result<Vec<String>, ChecksError> {
        let mut found = Vec::new();
        for claim in &steps.conclusions {
            let is_falsum = self
                .held(claim)?
                .is_some_and(|r| says::is_falsum(&r.properties));
            if is_falsum
                && !self.counts_nowhere(claim)?
                && self.contradiction_reads(claim)? == INCONSISTENT
            {
                found.push(claim.clone());
            }
        }
        Ok(found)
    }

    /// The accepted decisions some step concludes and no line of the steps holds.
    fn accepted_with_no_chain_that_holds(&self, steps: &Steps) -> Result<Vec<String>, ChecksError> {
        let mut found = Vec::new();
        for claim in steps.concluded() {
            let Some(decision) = self.get(record::DECISION, claim)? else {
                continue;
            };
            if text(&decision.properties, "status") == Some("accepted")
                && !self.is_withdrawn(claim)?
                && self.chain(claim)?.is_some_and(|c| c.truth != Truth::Holds)
            {
                found.push(claim.clone());
            }
        }
        found.sort();
        Ok(found)
    }

    /// The checks that were run against something that no longer holds outright.
    fn stale_checks(&self) -> Result<Vec<String>, ChecksError> {
        let mut constrained = BTreeSet::new();
        for l in self.view.links_of_type(link::CONSTRAINS)? {
            constrained.insert(l?.to);
        }
        let mut stale = Vec::new();
        for id in constrained {
            self.goes_on()?;
            if self.check_conditions(&id)?.is_some_and(|c| c.stale) && !self.is_withdrawn(&id)? {
                stale.push(id);
            }
        }
        Ok(stale)
    }

    /// The claims that rest on a record the design it was copied from withdrew, and those records. A claim its owner let go
    /// has no reason to lose. Two passes: up from those records to the claims, and down from the claims to the records.
    fn resting_on_what_its_source_withdrew(
        &self,
        steps: &Steps,
    ) -> Result<(BTreeSet<String>, BTreeSet<String>), ChecksError> {
        let mut mirrors = self.withdrawn_at_their_source()?.clone();
        if mirrors.is_empty() {
            return Ok(Default::default());
        }
        let on_them = steps.and_above(mirrors.iter().flat_map(|m| steps.taking_up(m)).copied());
        let mut claims = BTreeSet::new();
        for claim in &steps.conclusions {
            let rests_on_one = steps.concluding(claim).iter().any(|s| on_them.has(*s));
            if rests_on_one && !self.counts_nowhere(claim)? && !self.is_let_go(claim)? {
                claims.insert(claim.clone());
            }
        }
        let beneath = steps.and_beneath(claims.iter().flat_map(|c| steps.concluding(c)).copied());
        mirrors.retain(|m| steps.taking_up(m).iter().any(|s| beneath.has(*s)));
        Ok((claims, mirrors))
    }

    /// Whether the claim itself was withdrawn by the design it was copied from, or its owner let it go.
    fn is_let_go(&self, claim: &str) -> Result<bool, ChecksError> {
        Ok(self.held(claim)?.is_some_and(|r| {
            says::withdrawn_at_surface(&r.properties).is_some()
                || matches!(
                    text(&r.properties, "status"),
                    Some("dropped" | "superseded" | "rejected")
                )
        }))
    }
}
