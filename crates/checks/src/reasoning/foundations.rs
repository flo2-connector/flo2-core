//! What a claim rests on in the end: the premises beneath it that no step concludes.
//!
//! They say what the claim follows from, never that they are right. What a step takes up for the sake of argument is no
//! foundation: it is listed apart, as what the claim holds under, or it is discharged on the way.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`Foundation`, `FoundationsReading`, `foundations_of`,
//! `foundations_reading`, `FOUNDATIONS_CAP`, `FOUNDATIONS_HONEST_LIMIT`), with its words. Nothing differs but the second
//! named difference of this unit: a withdrawn step leads to no foundation. Those past the cap are counted and not read,
//! where reflow2 reads each and then leaves it out.

use super::lines::LineConditions;
use super::links::Reasoning;
use super::reading::Read;
use super::rules::Truth;
use crate::check::ChecksError;

/// How many foundations a reading lists.
const FOUNDATIONS_CAP: usize = 100;

/// What the list does and does not say, carried with it.
const HONEST_LIMIT: &str = "These foundations show what this conclusion follows from — the terminal premises (axioms) \
     its inference chain ultimately rests on. They never say the axioms are right: in an abstract design they are chosen \
     principles or values, and they may be contested by design.";

/// One foundation of a claim.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct Foundation {
    pub id: String,
    /// Its type; none when no single record holds the id.
    pub node_type: Option<String>,
    /// What it reads for the step that takes it up.
    pub truth: Truth,
    pub why: String,
    /// `intent`, or `delivery` when its link says so; absent when it is read as itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reads_as: Option<&'static str>,
}

/// The foundations of a claim, and what it holds under.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct FoundationsReading {
    /// In order of id, at most [`FOUNDATIONS_CAP`] of them.
    pub foundations: Vec<Foundation>,
    /// How many there are.
    pub total: usize,
    /// Whether there are more than are listed.
    pub capped: bool,
    pub honest_limit: &'static str,
    /// The assumptions beneath it that no step on the way discharges, on its lightest line.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub assumes: Vec<String>,
    /// Every line it holds on, when there is more than one.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub holds_under_any_of: Vec<LineConditions>,
}

impl FoundationsReading {
    /// Whether it has foundations and each one listed holds.
    pub(super) fn all_hold(&self) -> bool {
        !self.foundations.is_empty() && self.foundations.iter().all(|f| f.truth == Truth::Holds)
    }
}

impl Reasoning<'_> {
    /// The first `most` foundations of the record in order of id, each read as the step that first takes it up reads
    /// it, and how many there are.
    pub(super) fn foundations_of(
        &self,
        id: &str,
        most: usize,
    ) -> Result<(Vec<Foundation>, usize), ChecksError> {
        let mut grounds = self.grounds_beneath(id)?;
        let total = grounds.len();
        if total > most {
            grounds.select_nth_unstable(most);
            grounds.truncate(most);
        }
        grounds.sort_unstable();
        let mut foundations = Vec::with_capacity(grounds.len());
        for (ground, step) in grounds {
            let Some((read, reads_as)) = self.premise_in_step(&step, &ground)? else {
                // The walk came to it as a premise of that step.
                return Err(ChecksError::Failed {
                    check: "foundations",
                    why: format!("{ground} is no premise of {step}, through which it was reached"),
                });
            };
            foundations.push(Foundation {
                node_type: self.type_of(&ground)?,
                id: ground.to_string(),
                truth: read.truth,
                why: read.why,
                reads_as,
            });
        }
        Ok((foundations, total))
    }

    /// The ids of everything the record rests on in the end, in order.
    pub(crate) fn grounds_of(&self, id: &str) -> Result<Vec<String>, ChecksError> {
        let grounds = self.grounds_beneath(id)?.into_iter();
        let mut ids: Vec<String> = grounds.map(|(ground, _)| ground.to_string()).collect();
        ids.sort();
        Ok(ids)
    }

    /// The foundations of a claim that reads `read`; none when no step concludes it.
    pub(super) fn foundations(
        &self,
        id: &str,
        read: &Read,
    ) -> Result<Option<FoundationsReading>, ChecksError> {
        if self.concluding(id)?.is_empty() {
            return Ok(None);
        }
        let (foundations, total) = self.foundations_of(id, FOUNDATIONS_CAP)?;
        Ok(Some(FoundationsReading {
            capped: total > foundations.len(),
            foundations,
            total,
            honest_limit: HONEST_LIMIT,
            assumes: read.lightest().assumes.iter().cloned().collect(),
            holds_under_any_of: read.served_lines(),
        }))
    }
}
