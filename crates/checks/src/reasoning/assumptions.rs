//! The assumptions some steps take up, each with where it is assumed, what discharges it, and how it is held.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`AssumptionReading`, `assumptions`) and `reasoning.rs` (`AssumptionRead`),
//! with their words. What differs is the second named difference of this unit: a withdrawn step assumes and discharges
//! nothing, and a record that counts nowhere is not listed. And only the assumptions asked about are read, where reflow2
//! reads those of the whole design and keeps the ones the walk came to.

use std::collections::BTreeSet;

use super::links::Reasoning;
use super::says::text;
use crate::check::ChecksError;

/// One assumption.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct Assumption {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub assumed_in: Vec<String>,
    /// The steps that discharge it and rest on one that takes it up.
    pub discharged_by: Vec<String>,
    /// `supposition`, `principle` or `model`, when a step that takes it up says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held_as: Option<&'static str>,
    /// All of it in a sentence.
    pub reads: String,
}

impl Reasoning<'_> {
    /// What these steps take up as an assumption, in order of id.
    pub(crate) fn assumed_in<'s>(
        &self,
        steps: impl IntoIterator<Item = &'s String>,
    ) -> Result<Vec<Assumption>, ChecksError> {
        let mut assumed = BTreeSet::new();
        for step in steps {
            let premises = self.premises(step)?.into_iter();
            assumed.extend(premises.filter(|p| p.assumed).map(|p| p.id));
        }
        let mut out = Vec::with_capacity(assumed.len());
        for id in assumed {
            self.goes_on()?;
            if !self.counts_nowhere(&id)? {
                out.push(self.assumption(id)?);
            }
        }
        Ok(out)
    }

    fn assumption(&self, id: String) -> Result<Assumption, ChecksError> {
        let assumed_in = self.assuming(&id)?;
        let mut discharged_by = Vec::new();
        for step in self.discharging(&id)? {
            if self.rests_on_a_step_of(&step, &assumed_in)? {
                discharged_by.push(step);
            }
        }
        let held_as = self.held_on_purpose_as(&id)?;
        let reads = match held_as {
            _ if !discharged_by.is_empty() => {
                format!("assumed, discharged by {}", discharged_by.join(", "))
            }
            Some(how @ ("principle" | "model")) => format!(
                "assumed, held on purpose as a {how}: never discharged by design, so what rests on it reads conditional \
                 on it (assumed in {})",
                assumed_in.join(", ")
            ),
            _ => format!(
                "assumed, never discharged: what rests on it holds only under it (assumed in {})",
                assumed_in.join(", ")
            ),
        };
        let held = self.held(&id)?;
        Ok(Assumption {
            name: held.and_then(|r| text(&r.properties, "name").map(str::to_string)),
            id,
            assumed_in,
            discharged_by,
            held_as,
            reads,
        })
    }

    /// Whether some step that stands rests on the record as an ordinary premise.
    pub(crate) fn is_relied_on(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(!self.resting_on(id)?.is_empty())
    }
}
