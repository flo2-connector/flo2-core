//! Every step of a design that stands, read once for a commit, and the passes over them that answer a question for every
//! claim at once: which steps rest on some of them, and what some of them rest on. Each pass goes through every step once,
//! whatever the length of the chains, where a walk from each claim would go through the steps beneath it again.
//!
//! What a step rests on is what the walks of [`super::beneath`] follow: its premises, those it assumes among them, and the
//! steps that conclude each. A step an accepted decision has withdrawn is not here.

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use schema::names::record;

use super::links::{Premise, Reasoning};
use super::says::{self, trimmed};
use crate::check::ChecksError;

/// One step that stands.
#[derive(Debug)]
pub(super) struct Step {
    pub(super) id: String,
    /// What it concludes, in order of id: the first is its conclusion, and a step has one but for an import.
    pub(super) concludes: Vec<String>,
    pub(super) premises: Vec<Premise>,
    /// Whether a person or a checker confirmed it.
    pub(super) confirmed: bool,
    /// Whether it generalizes over a variable.
    pub(super) generalizes: bool,
    /// Whether it states that its line is independent of another.
    pub(super) states_independence: bool,
    /// Whether it splits on cases and names nothing that declares them all the cases.
    pub(super) leaves_its_cases_open: bool,
}

/// A step's place among them.
pub(super) type Place = usize;

/// Every step that stands, in order of id, and how they lie on each other.
#[derive(Debug, Default)]
pub(super) struct Steps {
    pub(super) all: Vec<Step>,
    /// What the steps conclude, one for each step, in order of id.
    pub(super) conclusions: BTreeSet<String>,
    concluding: HashMap<String, Vec<Place>>,
    taking_up: HashMap<String, Vec<Place>>,
}

/// Some of the steps.
#[derive(Debug)]
pub(super) struct Among(Vec<bool>);

impl Among {
    pub(super) fn has(&self, step: Place) -> bool {
        self.0[step]
    }
}

impl Steps {
    fn of(all: Vec<Step>) -> Self {
        let mut steps = Self::default();
        for (place, step) in all.iter().enumerate() {
            steps.conclusions.extend(step.concludes.first().cloned());
            for claim in &step.concludes {
                let concluding = steps.concluding.entry(claim.clone()).or_default();
                concluding.push(place);
            }
            for premise in &step.premises {
                let taking_up = steps.taking_up.entry(premise.id.clone()).or_default();
                taking_up.push(place);
            }
        }
        steps.all = all;
        steps
    }

    /// The steps that conclude the record.
    pub(super) fn concluding(&self, id: &str) -> &[Place] {
        self.concluding.get(id).map_or(&[], Vec::as_slice)
    }

    /// The steps that take the record up, as a hypothesis or not.
    pub(super) fn taking_up(&self, id: &str) -> &[Place] {
        self.taking_up.get(id).map_or(&[], Vec::as_slice)
    }

    /// Every record some step concludes.
    pub(super) fn concluded(&self) -> impl Iterator<Item = &String> {
        self.concluding.keys()
    }

    /// Every record some step takes up.
    pub(super) fn premises(&self) -> impl Iterator<Item = &String> {
        self.taking_up.keys()
    }

    /// These steps and every step that rests on one of them.
    pub(super) fn and_above(&self, from: impl IntoIterator<Item = Place>) -> Among {
        self.pass(from, |step| {
            let claims = self.all[step].concludes.iter();
            claims.flat_map(|c| self.taking_up(c)).copied().collect()
        })
    }

    /// The steps that are confirmed all the way down: a step is when it is confirmed and every premise of it is, and a
    /// premise is when no step concludes it, or one that is does. One that is `unproven_elsewhere` never is. It is the
    /// rule of [`Reasoning::steps_on_lines`], for every step in one pass from the ground up, so a circle of steps that
    /// rests on nothing else is not.
    pub(super) fn confirmed_down(&self, unproven_elsewhere: impl Fn(&str) -> bool) -> Among {
        let mut found = vec![false; self.all.len()];
        // How many premises of each step are not yet known to be confirmed all the way down.
        let mut waiting: Vec<usize> = vec![0; self.all.len()];
        for taking_up in self.taking_up.values() {
            for step in taking_up.iter().collect::<BTreeSet<_>>() {
                waiting[*step] += 1;
            }
        }
        let with_none = waiting.iter().enumerate().filter(|(_, n)| **n == 0);
        let mut to_raise: Vec<Place> = with_none.map(|(step, _)| step).collect();
        let on_the_ground = self.premises().filter(|p| self.concluding(p).is_empty());
        let mut reached: Vec<&String> = on_the_ground.collect();
        let mut premises = HashSet::new();
        loop {
            while let Some(premise) = reached.pop() {
                if unproven_elsewhere(premise) || !premises.insert(premise.as_str()) {
                    continue;
                }
                for step in self.taking_up(premise).iter().collect::<BTreeSet<_>>() {
                    waiting[*step] -= 1;
                    if waiting[*step] == 0 {
                        to_raise.push(*step);
                    }
                }
            }
            let Some(step) = to_raise.pop() else {
                return Among(found);
            };
            if self.all[step].confirmed && !std::mem::replace(&mut found[step], true) {
                reached.extend(&self.all[step].concludes);
            }
        }
    }

    /// These steps and every step one of them rests on.
    pub(super) fn and_beneath(&self, from: impl IntoIterator<Item = Place>) -> Among {
        self.pass(from, |step| {
            let premises = self.all[step].premises.iter();
            let steps = premises.flat_map(|p| self.concluding(&p.id));
            steps.copied().collect()
        })
    }

    /// The records these steps rest on, each once, nearest first.
    pub(super) fn records_beneath(&self, from: &[Place]) -> Vec<&str> {
        let (mut found, mut seen) = (Vec::new(), HashSet::new());
        let mut been_to = vec![false; self.all.len()];
        let mut to_read: VecDeque<Place> = from.iter().copied().collect();
        while let Some(step) = to_read.pop_front() {
            if std::mem::replace(&mut been_to[step], true) {
                continue;
            }
            for premise in &self.all[step].premises {
                if seen.insert(premise.id.as_str()) {
                    found.push(premise.id.as_str());
                    to_read.extend(self.concluding(&premise.id));
                }
            }
        }
        found
    }

    fn pass(
        &self,
        from: impl IntoIterator<Item = Place>,
        next: impl Fn(Place) -> Vec<Place>,
    ) -> Among {
        let mut found = vec![false; self.all.len()];
        let mut to_read: Vec<Place> = from.into_iter().collect();
        while let Some(step) = to_read.pop() {
            if !std::mem::replace(&mut found[step], true) {
                to_read.extend(next(step));
            }
        }
        Among(found)
    }
}

impl Reasoning<'_> {
    /// Every step that stands. None is asked for of a design that holds no step.
    pub(super) fn steps(&self) -> Result<&Steps, ChecksError> {
        if let Some(steps) = self.known.whole.steps.get() {
            return Ok(steps);
        }
        let steps = Steps::of(self.read_steps()?);
        Ok(self.known.whole.steps.get_or_init(|| steps))
    }

    fn read_steps(&self) -> Result<Vec<Step>, ChecksError> {
        let mut all = Vec::new();
        if !self.has_steps {
            return Ok(all);
        }
        for step in self.view.records_of_type(record::INFERENCE)? {
            let step = step?;
            self.goes_on()?;
            if self.is_withdrawn(&step.id)? {
                continue;
            }
            let says = &step.properties;
            let states = |key: &str| !says::list(says, key).is_empty();
            all.push(Step {
                concludes: self.concluded_by(&step.id)?,
                premises: self.premises(&step.id)?,
                confirmed: says::is_confirmed(says),
                generalizes: states("generalizes_over"),
                states_independence: states("independent_of"),
                leaves_its_cases_open: states("cases")
                    && trimmed(says, "cases_exhaustive").is_none(),
                id: step.id,
            });
        }
        all.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(all)
    }
}
