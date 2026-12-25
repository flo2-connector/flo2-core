//! The walk a change makes through a line of reasoning: which steps it reaches, which claims fall with it, and which
//! objections come back.
//!
//! It asks "what if these no longer held". A record lost is unsupported, never false. The walk goes on past a claim
//! that held and holds no more, counting it lost in turn, and past one that only a dispute held up and that is now left
//! with nothing; it stops at a claim that still stands. What is lost only grows, so a claim that stood a round ago is
//! read again until a round loses nothing. An objection whose reply is lost counts again, and what it attacks is
//! reached in turn. The walk has no bound on distance: whether a step holds is no distance.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`inference_walk_full`, its rounds), in its order, on which the distance
//! of a step and the reply an objection is credited to depend. What differs is the second named difference of this
//! unit: a withdrawn step is not reached, a withdrawn reply gave no answer that could be lost, and a withdrawn target is
//! not attacked again.

use std::collections::{BTreeMap, BTreeSet};

use schema::names::{link, record};

use super::links::Reasoning;
use super::objections::is_an_attack;
use super::rules::Truth;
use super::what_if::WhatIf;
use crate::check::ChecksError;

/// An objection the change brings back: the reply that answered it is lost.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub(crate) struct ObjectionReturning {
    pub objection: String,
    /// The reply the change takes away.
    pub answered_by: String,
    /// What it attacks again.
    pub against: Vec<String>,
    /// `refutes` when it holds again, `stands` when it contests again.
    pub now: &'static str,
    pub why: String,
    /// How far from a seed.
    pub distance: usize,
}

/// The walk under way, and in the end what it found.
pub(super) struct Walk<'r, 'a> {
    pub(super) of: &'r Reasoning<'a>,
    /// The design as it stands.
    pub(super) before: WhatIf<'r, 'a>,
    /// The design with everything lost so far.
    pub(super) after: WhatIf<'r, 'a>,
    /// Every step reached, with the distance it was first reached at.
    pub(super) reached: BTreeMap<String, usize>,
    pub(super) returning: Vec<ObjectionReturning>,
    /// The records whose steps are to be reached next, the last one first.
    frontier: Vec<(String, usize)>,
    /// The claims that hold only under an assumption that is dropped: reached, and not lost, since a step above that
    /// discharges the assumption is untouched.
    under_dropped: BTreeSet<String>,
    /// The lost records that attack something, each with its distance and what it attacks.
    replies: BTreeMap<String, (usize, Vec<String>)>,
    returned: BTreeSet<String>,
}

/// What one round found.
#[derive(Default)]
struct Round {
    /// The claims that hold only under something dropped.
    under_dropped: Vec<(String, usize)>,
    /// The claims that fell.
    fell: Vec<(String, usize)>,
    /// What an objection that came back attacks.
    attacked: Vec<(String, usize)>,
}

impl<'r, 'a> Walk<'r, 'a> {
    /// Walk from the seeds to the end.
    pub(super) fn from(of: &'r Reasoning<'a>, seeds: &[&str]) -> Result<Self, ChecksError> {
        let mut walk = Self {
            of,
            before: WhatIf::losing(of, BTreeSet::new()),
            after: WhatIf::losing(of, BTreeSet::new()),
            reached: BTreeMap::new(),
            returning: Vec::new(),
            frontier: seeds.iter().map(|s| (s.to_string(), 1)).collect(),
            under_dropped: BTreeSet::new(),
            replies: BTreeMap::new(),
            returned: BTreeSet::new(),
        };
        walk.lose(seeds.iter().map(|s| (s.to_string(), 0)).collect())?;
        loop {
            walk.reach()?;
            let mut round = Round::default();
            walk.read_again(&mut round)?;
            walk.come_back(&mut round)?;
            if round.under_dropped.is_empty() && round.fell.is_empty() && round.attacked.is_empty()
            {
                return Ok(walk);
            }
            walk.frontier.extend(round.under_dropped);
            walk.frontier.extend(round.fell.iter().cloned());
            walk.frontier.extend(round.attacked);
            walk.lose(round.fell)?;
        }
    }

    fn lose(&mut self, more: Vec<(String, usize)>) -> Result<(), ChecksError> {
        for (id, distance) in &more {
            let attacks = self.of.attacked_by(id)?;
            if !attacks.is_empty() && !self.of.is_withdrawn(id)? {
                self.replies.insert(id.clone(), (*distance, attacks));
            }
        }
        self.after.lose(more.into_iter().map(|(id, _)| id));
        Ok(())
    }

    /// Reach the steps that rest on what the frontier holds.
    fn reach(&mut self) -> Result<(), ChecksError> {
        while let Some((id, distance)) = self.frontier.pop() {
            self.of.goes_on()?;
            let mut steps = self.of.resting_on(&id)?;
            if self.after.loses(&id) {
                // A supposition that is dropped costs every step that takes it up, and a rule every step it is the rule
                // of.
                steps.extend(self.of.assuming(&id)?);
                steps.extend_from_slice(self.of.steps_ruled_by(&id)?);
            }
            // A step that is lost is reached itself: what it costs is what it concludes.
            if self.of.get(record::INFERENCE, &id)?.is_some() && !self.of.is_withdrawn(&id)? {
                steps.push(id);
            }
            for step in steps {
                self.reached.entry(step).or_insert(distance);
            }
        }
        Ok(())
    }

    /// Read what each step reached concludes, with everything lost so far.
    fn read_again(&mut self, round: &mut Round) -> Result<(), ChecksError> {
        let mut fallen = BTreeSet::new();
        for (step, distance) in &self.reached {
            let Some(claim) = self.of.conclusion(step)? else {
                continue;
            };
            if self.after.loses(&claim) || fallen.contains(&claim) {
                continue;
            }
            self.of.goes_on()?;
            let raw = self.after.claim(&claim)?;
            let held = raw.truth == Truth::Holds;
            let after = self.after.left_of(raw);
            let before = self.before.claim(&claim)?;
            if before.truth == Truth::Holds && held && after.truth != Truth::Holds {
                if self.under_dropped.insert(claim.clone()) {
                    round.under_dropped.push((claim, distance + 1));
                }
                continue;
            }
            let fell = before.truth == Truth::Holds && after.truth != Truth::Holds;
            let lost_its_dispute = before.truth == Truth::Unknown
                && !before.contested_by.is_empty()
                && after.truth == Truth::Unknown
                && !after.contested;
            if fell || lost_its_dispute {
                fallen.insert(claim.clone());
                round.fell.push((claim, distance + 1));
            }
        }
        Ok(())
    }

    /// The objections a lost reply had answered that count again.
    fn come_back(&mut self, round: &mut Round) -> Result<(), ChecksError> {
        for (reply, (at, objections)) in &self.replies {
            for objection in objections {
                if self.returned.contains(objection)
                    || self.before.truth(objection)? != Truth::Fails
                {
                    continue;
                }
                let now = self.after.truth(objection)?;
                if now == Truth::Fails {
                    continue;
                }
                self.returned.insert(objection.clone());
                let mut against = Vec::new();
                for target in self.of.attacked_by(objection)? {
                    if !self.of.is_withdrawn(&target)? {
                        against.push(target);
                    }
                }
                let distance = at + 1;
                let holds = now == Truth::Holds;
                let why = format!(
                    "{reply} answered it, and the change takes {reply} away: it {} again against {}",
                    if holds { "holds" } else { "stands" },
                    against.join(", ")
                );
                let reached = against.iter().map(|target| (target.clone(), distance));
                round.attacked.extend(reached);
                self.returning.push(ObjectionReturning {
                    objection: objection.clone(),
                    answered_by: reply.clone(),
                    against,
                    now: if holds { "refutes" } else { "stands" },
                    why,
                    distance,
                });
            }
        }
        Ok(())
    }
}

impl Reasoning<'_> {
    /// What the record attacks, in order of id.
    fn attacked_by(&self, id: &str) -> Result<Vec<String>, ChecksError> {
        let links = self.out_of(id, link::CONTRADICTS)?;
        let targets: BTreeSet<String> = links
            .into_iter()
            .filter(is_an_attack)
            .map(|l| l.to)
            .collect();
        Ok(targets.into_iter().collect())
    }

    /// An error once the call was stopped: a walk whose links are all read already is asked for it between its steps.
    pub(super) fn goes_on(&self) -> Result<(), ChecksError> {
        if self.view.is_stopped() {
            return Err(ChecksError::Stopped);
        }
        Ok(())
    }
}
