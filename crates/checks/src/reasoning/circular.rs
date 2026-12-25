//! Whether a step only restates what it concludes: a premise of it is recorded equivalent to its conclusion, through
//! any chain of such records, or is the same formula. It is a flag beside the verdict and never in its place.
//!
//! Drawn from reflow2 0.105.0's `equivalence.rs` (`equivalence_class`, `circularity_of`, `circular_steps`,
//! `same_formula_as`), with its words. Nothing differs.

use std::collections::{BTreeSet, HashMap};

use schema::names::link;

use super::links::{Premise, Reasoning};
use super::says::trimmed;
use crate::check::ChecksError;

/// A step that only restates its conclusion, and the premise it does it by.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct Circular {
    pub(super) step: String,
    pub(super) conclusion: String,
    pub(super) premise: String,
    pub(super) why: String,
}

impl Reasoning<'_> {
    /// The statements recorded equivalent to this one, either way round, each with the biconditional its link names.
    pub(super) fn equivalent_to(
        &self,
        id: &str,
    ) -> Result<Vec<(String, Option<String>)>, ChecksError> {
        let by = |l: &graph::Link| trimmed(&l.properties, "by").map(str::to_string);
        let from_here = self.out_of(id, link::EQUIVALENT_TO)?;
        let to_here = self.into(id, link::EQUIVALENT_TO)?;
        let from_here = from_here.into_iter().map(|l| (l.to.clone(), by(&l)));
        let to_here = to_here.into_iter().map(|l| (l.from.clone(), by(&l)));
        Ok(from_here.chain(to_here).collect())
    }

    /// Every statement equivalent to this one through any chain, itself among them.
    fn equivalents(&self, id: &str) -> Result<BTreeSet<String>, ChecksError> {
        let mut seen = BTreeSet::from([id.to_string()]);
        let mut to_read = vec![id.to_string()];
        while let Some(x) = to_read.pop() {
            for (other, _) in self.equivalent_to(&x)? {
                if seen.insert(other.clone()) {
                    to_read.push(other);
                }
            }
        }
        Ok(seen)
    }

    /// The formula the record says it is the same as.
    fn formula_of(&self, id: &str) -> Result<Option<String>, ChecksError> {
        Ok(self
            .held(id)?
            .and_then(|r| trimmed(&r.properties, "same_formula_as").map(str::to_string)))
    }

    /// Why the step only restates its conclusion; none when it does not.
    pub(super) fn circularity_of(&self, step: &str) -> Result<Option<String>, ChecksError> {
        Ok(self.circular(step)?.map(|c| c.why))
    }

    /// The step, when it only restates its conclusion, with the premise it does it by.
    pub(crate) fn circular(&self, step: &str) -> Result<Option<Circular>, ChecksError> {
        let Some(conclusion) = self.conclusion(step)? else {
            return Ok(None);
        };
        let premises = self.premises(step)?;
        if premises.is_empty() {
            return Ok(None);
        }
        let class = self.equivalents(&conclusion)?;
        self.restated(step, &conclusion, &premises, |p| class.contains(p))
    }

    /// Every step that stands and only restates its conclusion, in order of id. The links that record an equivalence are
    /// read once, whatever the number of statements they join.
    pub(super) fn circular_steps(&self) -> Result<Vec<Circular>, ChecksError> {
        let steps = self.steps()?;
        let mut circular = Vec::new();
        if steps.all.is_empty() {
            return Ok(circular);
        }
        let mut classes = Classes::default();
        for l in self.view.links_of_type(link::EQUIVALENT_TO)? {
            let l = l?;
            classes.join(&l.from, &l.to);
        }
        for step in &steps.all {
            self.goes_on()?;
            let Some(conclusion) = step.concludes.first() else {
                continue;
            };
            let its_class = classes.of(conclusion);
            let is_equivalent = |p: &str| its_class.is_some() && classes.of(p) == its_class;
            circular.extend(self.restated(&step.id, conclusion, &step.premises, is_equivalent)?);
        }
        Ok(circular)
    }

    /// The first premise that is the conclusion over again, by what is recorded equivalent and then by its formula.
    fn restated(
        &self,
        step: &str,
        conclusion: &str,
        premises: &[Premise],
        is_equivalent: impl Fn(&str) -> bool,
    ) -> Result<Option<Circular>, ChecksError> {
        let found = |premise: &str, why: String| {
            Ok(Some(Circular {
                step: step.to_string(),
                conclusion: conclusion.to_string(),
                premise: premise.to_string(),
                why,
            }))
        };
        let mut others = premises.iter().filter(|p| p.id != conclusion);
        if let Some(Premise { id: p, .. }) = others.find(|p| is_equivalent(&p.id)) {
            let direct = self.equivalent_to(conclusion)?;
            let by = direct.into_iter().find(|(other, _)| other == p);
            let how = match by.and_then(|(_, by)| by) {
                Some(b) => format!("is proven equivalent to it by {b}"),
                None => "is recorded equivalent to it".to_string(),
            };
            let why = format!(
                "circular: its premise {p} {how}, so the step only restates the gap it would close — it shows \
                 {conclusion} no more than {p} is shown"
            );
            return found(p, why);
        }
        let concluded = self.formula_of(conclusion)?;
        for Premise { id: p, .. } in premises {
            let formula = self.formula_of(p)?;
            if concluded.as_deref() == Some(p.as_str())
                || formula.as_deref() == Some(conclusion)
                || (concluded.is_some() && concluded == formula)
            {
                let why = format!(
                    "circular: its premise {p} is the same formula as its conclusion {conclusion} (same_formula_as), \
                     so the step only restates it"
                );
                return found(p, why);
            }
        }
        Ok(None)
    }
}

/// The statements recorded equivalent through any chain, by a number for each class.
#[derive(Default)]
struct Classes {
    numbers: HashMap<String, usize>,
    /// The number a class was joined into, or its own.
    joined_into: Vec<usize>,
    /// How many statements the class of each number holds, of those that were joined into no other.
    size: Vec<usize>,
}

impl Classes {
    fn number(&mut self, id: &str) -> usize {
        if let Some(n) = self.numbers.get(id) {
            return self.root(*n);
        }
        let n = self.joined_into.len();
        self.numbers.insert(id.to_string(), n);
        self.joined_into.push(n);
        self.size.push(1);
        n
    }

    fn root(&self, mut n: usize) -> usize {
        while self.joined_into[n] != n {
            n = self.joined_into[n];
        }
        n
    }

    /// The smaller class goes into the larger, so that no way to its number is long.
    fn join(&mut self, one: &str, other: &str) {
        let (one, other) = (self.number(one), self.number(other));
        if one == other {
            return;
        }
        let (small, large) = match self.size[one] < self.size[other] {
            true => (one, other),
            false => (other, one),
        };
        self.joined_into[small] = large;
        self.size[large] += self.size[small];
    }

    fn of(&self, id: &str) -> Option<usize> {
        self.numbers.get(id).map(|n| self.root(*n))
    }
}
