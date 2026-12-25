//! Which claims a read of a line of reasoning goes through, and in what order: breadth first from the claim asked about, or
//! from the top of every line the design holds.
//!
//! Nothing is judged here. The order is read off the links, in order of id at each level, so that the claims come as a proof
//! does: a claim, then what it rests on and what stands against it, and on down.
//!
//! Drawn from reflow2 0.105.0's `reasoning.rs` (`reasoning_roots`, `reasoning_claims`, `reasoning_reach`,
//! `reasoning_neighbours`, `claim_an_objection_reaches`, `support_closure`, and the walk of `reasoning_report_walking`).
//! What differs is the second named difference of this unit: what an accepted decision has withdrawn, and a requirement
//! marked `dropped`, is no line of its own, and a withdrawn step, objection or decision leads nowhere. A claim that rests on
//! such a record still comes to it, since that is why it does not hold.

use std::collections::{BTreeSet, VecDeque};

use schema::names::{link, record};

use super::links::Reasoning;
use super::objections::supports;
use super::routes::FAILED_ROUTE;
use super::says::{self, text};
use super::words::ours;
use crate::check::ChecksError;

/// What the reading means and what it does not, carried with every one.
pub(crate) const WHAT_THIS_MEANS: &str = concat!(
    "This read-back shows the STRUCTURE of the reasoning: which claims a recorded step supports and whether the step's \
     rule holds over its premises; what the reasoning rests on without showing it; which objections stand, which are \
     answered and which refute; which disputes the owner keeps open on purpose; and which claims and premises cite a \
     source. STRUCTURE IS NOT TRUTH: a claim with every step, source and reply recorded can still be wrong. ",
    ours!(never_checks_that_a_premise_is_true),
    " a premise is true, that a source says what it is cited for, or that a warrant is good; a reader challenges those. A \
     source counts as cited only when the design names it (an Artifact that DOCUMENTS the claim, with where to open it), \
     never when a model recalls it. 'Contested, by design' is the owner's choice to keep both sides, not unfinished work. \
     Nothing here is legal, medical or other professional advice."
);

/// What is said of a design that holds no reasoning.
pub(crate) const NOTHING_TO_READ: &str = "This design records no inference step, no statement (`statement_kind`), no objection and no contested \
     decision, so there is no line of reasoning to read back. A claim's support is recorded with add_inference \
     (its premises, its rule and its warrant); an objection is a CONTRADICTS from the objection to the claim, and \
     a reply a CONTRADICTS from the reply to the objection; a dispute kept open on purpose is a Decision set to \
     `contested` that governs both sides. Pass `claim` to read one node and what stands against it.";

/// What a read goes through.
#[derive(Debug)]
pub(crate) struct Walked {
    pub roots: Vec<String>,
    /// The claims read, in the order the walk came to them.
    pub order: Vec<String>,
    /// Those it came to and did not read, since it had read as many as it may.
    pub not_walked: Vec<String>,
}

impl Reasoning<'_> {
    /// The claims a read goes through from `claim`, or over the whole design when none is named, and at most `most` of them.
    /// None when no single record holds the claim's id.
    pub(crate) fn walked(
        &self,
        claim: Option<&str>,
        most: usize,
    ) -> Result<Option<Walked>, ChecksError> {
        let roots = match claim {
            Some(id) if self.type_of(id)?.is_none() => return Ok(None),
            Some(id) => vec![id.to_string()],
            None => self.roots()?,
        };
        let both_ways = claim.is_none();
        let mut order = Vec::new();
        let mut seen: BTreeSet<String> = roots.iter().cloned().collect();
        let mut to_read: VecDeque<String> = roots.iter().cloned().collect();
        while order.len() < most
            && let Some(id) = to_read.pop_front()
        {
            self.goes_on()?;
            for next in self.next_to(&id, both_ways)? {
                if seen.insert(next.clone()) {
                    to_read.push_back(next);
                }
            }
            order.push(id);
        }
        Ok(Some(Walked {
            roots,
            order,
            not_walked: to_read.into(),
        }))
    }

    /// Where a read of the whole design begins, in order of id: what a step concludes and no step takes up, and each decision
    /// held open; then every claim of the reasoning that none of those leads to.
    fn roots(&self) -> Result<Vec<String>, ChecksError> {
        let mut roots = BTreeSet::new();
        let steps = self.steps()?;
        for claim in &steps.conclusions {
            if steps.taking_up(claim).is_empty() && !self.counts_nowhere(claim)? {
                roots.insert(claim.clone());
            }
        }
        for decision in self.view.records_of_type(record::DECISION)? {
            let decision = decision?;
            if text(&decision.properties, "status") == Some("contested")
                && !self.is_withdrawn(&decision.id)?
            {
                roots.insert(decision.id);
            }
        }
        let mut reached = BTreeSet::new();
        for root in &roots {
            self.reach(root, &mut reached)?;
        }
        for claim in self.claims_of_the_reasoning()? {
            if !reached.contains(&claim) && !self.counts_nowhere(&claim)? {
                self.reach(&claim, &mut reached)?;
                roots.insert(claim);
            }
        }
        Ok(roots.into_iter().collect())
    }

    /// Every claim of the reasoning: what a step concludes, every statement, and both ends of every objection. What is
    /// objected to and objects to nothing comes first, then what else is objected to, then the rest, each in order of id, so
    /// that a refuted claim is read from the claim and not from what refutes it.
    fn claims_of_the_reasoning(&self) -> Result<Vec<String>, ChecksError> {
        let (mut attacked, mut attacking) = (BTreeSet::new(), BTreeSet::new());
        for l in self.view.links_of_type(link::CONTRADICTS)? {
            let l = l?;
            if !supports(&l) && !self.is_withdrawn(&l.from)? {
                attacked.extend(self.claim_attacked(&l.to)?);
                attacking.insert(l.from);
            }
        }
        let mut rest = attacking.clone();
        rest.extend(self.steps()?.conclusions.iter().cloned());
        let schema = schema::the_schema();
        for of in schema.record_types() {
            let says_a_kind = schema
                .record_type(of)
                .is_some_and(|t| t.properties.contains_key("statement_kind"));
            if !says_a_kind {
                continue;
            }
            for statement in self.view.records_of_type(of)? {
                let statement = statement?;
                self.goes_on()?;
                // A route that fails is no claim: what it was a route to is.
                let is_a_route = of == record::REQUIREMENT
                    && says::kind(&statement.properties) == Some(FAILED_ROUTE);
                if is_a_route {
                    if !self.counts_nowhere(&statement.id)? {
                        rest.extend(self.route_claim(&statement.properties)?);
                    }
                } else if statement.properties.contains_key("statement_kind") {
                    rest.insert(statement.id);
                }
            }
        }
        let (first, then): (Vec<String>, Vec<String>) = attacked
            .iter()
            .cloned()
            .partition(|id| !attacking.contains(id));
        let rest = rest.into_iter().filter(|id| !attacked.contains(id));
        Ok(first.into_iter().chain(then).chain(rest).collect())
    }

    /// Add to `reached` everything a read of the whole design comes to from here.
    fn reach(&self, from: &str, reached: &mut BTreeSet<String>) -> Result<(), ChecksError> {
        if !reached.insert(from.to_string()) {
            return Ok(());
        }
        let mut to_read = VecDeque::from([from.to_string()]);
        while let Some(id) = to_read.pop_front() {
            self.goes_on()?;
            for next in self.next_to(&id, true)? {
                if reached.insert(next.clone()) {
                    to_read.push_back(next);
                }
            }
        }
        Ok(())
    }

    /// What a read goes to from one claim, in order of id: what the steps that conclude it rest on, what attacks it or one of
    /// them, the disputes about either that are held open, and a requirement's reasons to exist. `both_ways`, from what
    /// attacks to the claim it attacks too.
    fn next_to(&self, id: &str, both_ways: bool) -> Result<BTreeSet<String>, ChecksError> {
        let mut next = BTreeSet::new();
        if self.is_withdrawn(id)? {
            return Ok(next);
        }
        next.extend(self.attackers_of(id)?);
        // A step taken up as a premise is a claim itself.
        if self.get(record::INFERENCE, id)?.is_some() {
            next.extend(self.premises(id)?.into_iter().map(|p| p.id));
        }
        next.extend(self.reasons_with_a_chain(id)?);
        for step in self.concluding(id)? {
            next.extend(self.premises(&step)?.into_iter().map(|p| p.id));
            next.extend(self.contested_governor(&step)?);
            next.extend(self.attackers_of(&step)?);
        }
        if both_ways {
            for l in self.out_of(id, link::CONTRADICTS)? {
                if !supports(&l) {
                    next.extend(self.claim_attacked(&l.to)?);
                }
            }
        }
        if self.is_held_open(id)? {
            next.extend(self.sides_of(id)?);
        }
        next.extend(self.contested_governor(id)?);
        next.remove(id);
        Ok(next)
    }

    /// What contradicts the record, and does not support it.
    fn attackers_of(&self, id: &str) -> Result<Vec<String>, ChecksError> {
        let mut by = Vec::new();
        for l in self.into(id, link::CONTRADICTS)? {
            if !supports(&l) && !self.is_withdrawn(&l.from)? {
                by.push(l.from);
            }
        }
        Ok(by)
    }

    /// The decisions that govern a requirement and that a step concludes: its reasons to exist, with the evidence beneath.
    fn reasons_with_a_chain(&self, id: &str) -> Result<Vec<String>, ChecksError> {
        let mut reasons = Vec::new();
        if self.get(record::REQUIREMENT, id)?.is_none() {
            return Ok(reasons);
        }
        for l in self.out_of(id, link::GOVERNED_BY)? {
            if text(&l.properties, "ruling") != Some("parks")
                && self.get(record::DECISION, &l.to)?.is_some()
                && !self.concluding(&l.to)?.is_empty()
            {
                reasons.push(l.to);
            }
        }
        Ok(reasons)
    }

    /// The record's name, when one record holds the id and has one.
    pub(crate) fn name_of(&self, id: &str) -> Result<Option<String>, ChecksError> {
        let held = self.held(id)?;
        Ok(held.and_then(|r| text(&r.properties, "name").map(str::to_string)))
    }

    /// The claim an attack on the record is read under: the record, or what it concludes when it is a step.
    fn claim_attacked(&self, id: &str) -> Result<Option<String>, ChecksError> {
        if self.get(record::INFERENCE, id)?.is_some() {
            return self.conclusion(id);
        }
        Ok(Some(id.to_string()))
    }

    /// Everything the claim's own support comes to, itself among it, and nothing of what stands against it.
    pub(crate) fn own_support(&self, claim: &str) -> Result<BTreeSet<String>, ChecksError> {
        let mut seen = BTreeSet::from([claim.to_string()]);
        let mut to_read = VecDeque::from([claim.to_string()]);
        while let Some(id) = to_read.pop_front() {
            self.goes_on()?;
            let mut next = self.reasons_with_a_chain(&id)?;
            let mut steps = self.concluding(&id)?;
            if self.get(record::INFERENCE, &id)?.is_some() && !self.is_withdrawn(&id)? {
                steps.push(id);
            }
            for step in steps {
                next.extend(self.premises(&step)?.into_iter().map(|p| p.id));
            }
            for id in next {
                if seen.insert(id.clone()) {
                    to_read.push_back(id);
                }
            }
        }
        Ok(seen)
    }
}
