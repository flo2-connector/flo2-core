//! Whether a step only restates what it concludes: a premise of it is recorded equivalent to its conclusion, through
//! any chain of such records, or is the same formula. It is a flag beside the verdict and never in its place.
//!
//! Drawn from reflow2 0.105.0's `equivalence.rs` (`equivalence_class`, `circularity_of`, `same_formula_as`), with its
//! words. Nothing differs.

use std::collections::BTreeSet;

use schema::names::link;

use super::links::Reasoning;
use super::says::trimmed;
use crate::check::ChecksError;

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
        let Some(conclusion) = self.conclusion(step)? else {
            return Ok(None);
        };
        let premises: Vec<String> = self.premises(step)?.into_iter().map(|p| p.id).collect();
        if premises.is_empty() {
            return Ok(None);
        }
        let mut class = self.equivalents(&conclusion)?;
        class.remove(&conclusion);
        if let Some(p) = premises.iter().find(|p| class.contains(*p)) {
            let direct = self.equivalent_to(&conclusion)?;
            let by = direct.into_iter().find(|(other, _)| other == p);
            let how = match by.and_then(|(_, by)| by) {
                Some(b) => format!("is proven equivalent to it by {b}"),
                None => "is recorded equivalent to it".to_string(),
            };
            return Ok(Some(format!(
                "circular: its premise {p} {how}, so the step only restates the gap it would close — it shows \
                 {conclusion} no more than {p} is shown"
            )));
        }
        let concluded = self.formula_of(&conclusion)?;
        for p in &premises {
            let formula = self.formula_of(p)?;
            if concluded.as_deref() == Some(p.as_str())
                || formula.as_deref() == Some(conclusion.as_str())
                || (concluded.is_some() && concluded == formula)
            {
                return Ok(Some(format!(
                    "circular: its premise {p} is the same formula as its conclusion {conclusion} (same_formula_as), \
                     so the step only restates it"
                )));
            }
        }
        Ok(None)
    }
}
