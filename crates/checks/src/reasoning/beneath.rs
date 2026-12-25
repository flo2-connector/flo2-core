//! Walks to the ground beneath a claim, for the readings that every claim of a design may be asked for: the grounds it
//! rests on, the steps on its lines, the parties who claim something beneath it, whether one step rests on another.
//!
//! Each record met is given a number, and what is read off the links for it is kept under that number, so that a walk
//! reads the design only where none has been before it. Reading every claim of a chain costs reads that grow with the
//! chain; what is left of each walk is a pass over numbers. Every walk keeps a list of its own and calls itself nowhere.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`foundations_walk`, `proof_chain_walk`, `claimants_of`,
//! `steps_under`), and in its order where the order tells: which step first reaches a ground is the
//! step that ground is read by. What differs is the second named difference of this unit: a withdrawn step is on no way
//! down, and a withdrawn statement carries no party's claim.

use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use schema::names::record;

use super::links::Reasoning;
use super::says;
use crate::check::ChecksError;

/// The number of a record met on a walk.
type Number = usize;

/// What the walks have read, by number.
#[derive(Debug, Default)]
pub(super) struct Beneath {
    numbers: HashMap<Rc<str>, Number>,
    records: Vec<Met>,
}

/// One record met, and what was read of it so far.
#[derive(Debug)]
struct Met {
    id: Rc<str>,
    /// The steps that conclude it, in order of id.
    concluding: Option<Rc<[Number]>>,
    /// The premises of a step, in order of id, and whether each is assumed.
    premises: Option<Rc<[(Number, bool)]>>,
    says: Option<Said>,
}

/// What the record itself says.
#[derive(Debug, Clone)]
struct Said {
    /// Whether it is a step, and then whether a person or a checker confirmed it.
    step: Option<bool>,
    /// The party who claims it.
    party: Option<Rc<str>>,
}

/// A premise no step concludes, and the first step that takes it up.
pub(super) type Ground = (Rc<str>, Rc<str>);

/// The records one walk has been to.
#[derive(Default)]
struct Seen(Vec<bool>);

impl Seen {
    /// Whether this is the first time.
    fn first(&mut self, n: Number) -> bool {
        if self.0.len() <= n {
            self.0.resize(n + 1, false);
        }
        !std::mem::replace(&mut self.0[n], true)
    }
}

/// The steps on the lines of a claim that hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct StepsBeneath {
    /// Every step on one of them, each once.
    pub(super) steps: usize,
    /// Those of them that a person or a checker confirmed.
    pub(super) confirmed: usize,
    /// Whether every step of some one line is confirmed.
    pub(super) a_line_is_confirmed: bool,
}

impl Beneath {
    fn number(&mut self, id: &str) -> Number {
        if let Some(n) = self.numbers.get(id) {
            return *n;
        }
        let id: Rc<str> = id.into();
        let n = self.records.len();
        self.numbers.insert(Rc::clone(&id), n);
        self.records.push(Met {
            id,
            concluding: None,
            premises: None,
            says: None,
        });
        n
    }

    fn id(&self, n: Number) -> Rc<str> {
        Rc::clone(&self.records[n].id)
    }

    fn concluding(&mut self, of: &Reasoning<'_>, n: Number) -> Result<Rc<[Number]>, ChecksError> {
        if let Some(steps) = &self.records[n].concluding {
            return Ok(Rc::clone(steps));
        }
        of.goes_on()?;
        let steps = of.concluding(&self.id(n))?;
        let steps: Rc<[Number]> = steps.iter().map(|s| self.number(s)).collect();
        self.records[n].concluding = Some(Rc::clone(&steps));
        Ok(steps)
    }

    fn premises(
        &mut self,
        of: &Reasoning<'_>,
        n: Number,
    ) -> Result<Rc<[(Number, bool)]>, ChecksError> {
        if let Some(premises) = &self.records[n].premises {
            return Ok(Rc::clone(premises));
        }
        of.goes_on()?;
        let premises = of.premises(&self.id(n))?;
        let premises: Rc<[(Number, bool)]> = premises
            .iter()
            .map(|p| (self.number(&p.id), p.assumed))
            .collect();
        self.records[n].premises = Some(Rc::clone(&premises));
        Ok(premises)
    }

    fn says(&mut self, of: &Reasoning<'_>, n: Number) -> Result<Said, ChecksError> {
        if let Some(said) = &self.records[n].says {
            return Ok(said.clone());
        }
        of.goes_on()?;
        let id = self.id(n);
        let step = of.get(record::INFERENCE, &id)?;
        let held = of.held(&id)?;
        let said = Said {
            step: step.map(|s| says::is_confirmed(&s.properties)),
            party: held.and_then(|r| says::claimed_by(&r.properties).map(Rc::from)),
        };
        self.records[n].says = Some(said.clone());
        Ok(said)
    }
}

impl Reasoning<'_> {
    /// The grounds the record rests on through every step that concludes it, each with the first step that takes it up,
    /// in the order they are met: the premises no step concludes. What is taken up for the sake of argument is none.
    pub(super) fn grounds_beneath(&self, id: &str) -> Result<Vec<Ground>, ChecksError> {
        /// What is still to be read: a step, or a premise with the step that takes it up.
        enum Next {
            Step(Number),
            Premise(Number, Number),
        }
        let mut beneath = self.beneath_numbered.borrow_mut();
        let id = beneath.number(id);
        let mut seen = Seen::default();
        seen.first(id);
        let mut grounds = Vec::new();
        // The last in is read first, so what is put in runs backwards.
        let first = beneath.concluding(self, id)?;
        let mut to_read: Vec<Next> = first.iter().rev().map(|s| Next::Step(*s)).collect();
        while let Some(next) = to_read.pop() {
            match next {
                Next::Step(step) if seen.first(step) => {
                    let premises = beneath.premises(self, step)?;
                    let ordinary = premises.iter().rev().filter(|(_, assumed)| !assumed);
                    to_read.extend(ordinary.map(|(p, _)| Next::Premise(*p, step)));
                }
                Next::Premise(premise, step) if seen.first(premise) => {
                    let steps = beneath.concluding(self, premise)?;
                    if steps.is_empty() {
                        grounds.push((beneath.id(premise), beneath.id(step)));
                    }
                    to_read.extend(steps.iter().rev().map(|s| Next::Step(*s)));
                }
                _ => {}
            }
        }
        Ok(grounds)
    }

    /// The steps on the lines of the claim that these steps, which conclude it and hold, end. Whether a line is
    /// confirmed is judged for each by itself, a step it shares with another among its own; one that rests on a record of
    /// another design that is not proven there is not.
    pub(super) fn steps_on_lines(
        &self,
        claim: &str,
        holding: &[String],
    ) -> Result<StepsBeneath, ChecksError> {
        let mut beneath = self.beneath_numbered.borrow_mut();
        let claim = beneath.number(claim);
        let mut counted = Seen::default();
        let mut found = StepsBeneath {
            steps: 0,
            confirmed: 0,
            a_line_is_confirmed: false,
        };
        for step in holding {
            let (mut steps_seen, mut premises_seen) = (Seen::default(), Seen::default());
            steps_seen.first(claim);
            let mut all_confirmed = true;
            let mut to_read = vec![beneath.number(step)];
            while let Some(step) = to_read.pop() {
                if !steps_seen.first(step) {
                    continue;
                }
                if let Some(confirmed) = beneath.says(self, step)?.step {
                    if counted.first(step) {
                        found.steps += 1;
                        found.confirmed += usize::from(confirmed);
                    }
                    all_confirmed &= confirmed;
                }
                for (premise, _) in beneath.premises(self, step)?.iter() {
                    if premises_seen.first(*premise) {
                        all_confirmed &= !self.is_unproven_elsewhere(&beneath.id(*premise));
                        to_read.extend(beneath.concluding(self, *premise)?.iter());
                    }
                }
            }
            found.a_line_is_confirmed |= all_confirmed;
        }
        Ok(found)
    }

    /// The named parties who claim the record with these counted as lost: by its own word, or by a statement or a step it
    /// rests on, which is the claimant's argument. One carried only by what is lost claims it no more, and nor does the
    /// record's own party when its argument is lost and nothing of it is left. What is taken up for the sake of argument
    /// is supposed and not relied on, so a claim on it carries nothing, and what was withdrawn carries none either.
    pub(super) fn claimants_of(
        &self,
        id: &str,
        lost: &BTreeSet<String>,
    ) -> Result<BTreeSet<String>, ChecksError> {
        let mut beneath = self.beneath_numbered.borrow_mut();
        let claim = beneath.number(id);
        // On a line that nothing lost cuts, and on one that something lost does.
        let (mut live, mut cut_off) = (BTreeSet::new(), BTreeSet::new());
        let (mut seen, mut seen_cut_off) = (Seen::default(), Seen::default());
        let first = beneath.concluding(self, claim)?;
        let mut to_read: Vec<(Number, bool)> = first.iter().map(|s| (*s, false)).collect();
        while let Some((n, is_cut)) = to_read.pop() {
            let id = beneath.id(n);
            let is_cut = is_cut || lost.contains(&*id);
            let seen = if is_cut { &mut seen_cut_off } else { &mut seen };
            if !seen.first(n) || self.is_withdrawn(&id)? {
                continue;
            }
            let said = beneath.says(self, n)?;
            let parties = if is_cut { &mut cut_off } else { &mut live };
            parties.extend(said.party);
            if said.step.is_some() {
                let premises = beneath.premises(self, n)?;
                let relied_on = premises.iter().filter(|(_, assumed)| !assumed);
                to_read.extend(relied_on.map(|(p, _)| (*p, is_cut)));
            } else {
                let steps = beneath.concluding(self, n)?;
                to_read.extend(steps.iter().map(|s| (*s, is_cut)));
            }
        }
        if !lost.contains(id)
            && let Some(own) = beneath.says(self, claim)?.party
            && !cut_off.contains(&own)
        {
            live.insert(own);
        }
        Ok(live.iter().map(|p| p.to_string()).collect())
    }

    /// Whether the step is one of `others` or rests on one, through the premises it assumes too.
    pub(super) fn rests_on_a_step_of(
        &self,
        step: &str,
        others: &[String],
    ) -> Result<bool, ChecksError> {
        let mut beneath = self.beneath_numbered.borrow_mut();
        let others: BTreeSet<Number> = others.iter().map(|o| beneath.number(o)).collect();
        let (mut steps_seen, mut premises_seen) = (Seen::default(), Seen::default());
        let mut to_read = vec![beneath.number(step)];
        while let Some(step) = to_read.pop() {
            if others.contains(&step) {
                return Ok(true);
            }
            if !steps_seen.first(step) {
                continue;
            }
            for (premise, _) in beneath.premises(self, step)?.iter() {
                if !premises_seen.first(*premise) {
                    continue;
                }
                to_read.extend(beneath.concluding(self, *premise)?.iter());
                // A premise that is itself a step is a step beneath, unless it was withdrawn.
                if beneath.says(self, *premise)?.step.is_some()
                    && !self.is_withdrawn(&beneath.id(*premise))?
                {
                    to_read.push(*premise);
                }
            }
        }
        Ok(false)
    }
}
