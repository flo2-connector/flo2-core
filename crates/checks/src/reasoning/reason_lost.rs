//! What a change costs the structure that reasoning justifies: the requirements a decision left without support
//! governs, each losing its reason to exist, and the links whose argument is left without support.
//!
//! A requirement's reason to exist is the decisions that govern it. A link that parks a record says only that the
//! record's state is deliberate, and gives no reason for it. Whether a requirement is delivered is another question,
//! which nothing here touches.
//!
//! Drawn from reflow2 0.105.0's `reason_to_exist.rs` (`governed_requirements`, `reasons_and_arguments_lost`), with its
//! fields and its words. What differs: a withdrawn decision governs nothing, and a requirement or a link's end that is
//! withdrawn, or marked `dropped`, is not listed.

use std::collections::BTreeMap;

use schema::names::{link, record};

use super::impact::StepImpact;
use super::links::Reasoning;
use super::says::text;
use crate::check::ChecksError;
use crate::gaps::stands::is_dropped;

/// How a seed reads: nothing was worked out of it.
const COUNTED_LOST: &str = "counted_lost";

/// A decision the change leaves without support, and what it governs.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub(crate) struct ReasonToExistLost {
    pub decision: String,
    /// `counted_lost` for a seed, else what the claim is left with.
    pub decision_reads: &'static str,
    pub requirements: Vec<GovernedRequirement>,
    pub why: String,
}

/// A requirement a decision governs.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub(crate) struct GovernedRequirement {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `original` when it does not say.
    pub lineage: String,
}

/// A link whose argument the change leaves without support.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub(crate) struct ArgumentLost {
    pub edge_type: String,
    pub from_id: String,
    pub to_id: String,
    /// The claim that argues for it.
    pub claim: String,
    pub claim_reads: &'static str,
}

/// Every record the change leaves without support, with how it reads.
pub(super) type Unsupported = BTreeMap<String, &'static str>;

impl Reasoning<'_> {
    /// Whether the record is wanted by nobody: withdrawn, or a requirement marked dropped, which reads as one.
    pub(super) fn counts_nowhere(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(self.is_withdrawn(id)?
            || self
                .held(id)?
                .is_some_and(|r| r.record_type == record::REQUIREMENT && is_dropped(&r.properties)))
    }

    /// The seeds the design holds, and each claim whose row does not read `still_supported`.
    pub(super) fn left_unsupported(
        &self,
        seeds: &[&str],
        impacts: &[StepImpact],
    ) -> Result<Unsupported, ChecksError> {
        let mut lost = Unsupported::new();
        for seed in seeds {
            if self.held(seed)?.is_some() {
                lost.insert(seed.to_string(), COUNTED_LOST);
            }
        }
        for impact in impacts {
            let reads = impact.claim.conclusion_reads;
            if let Some(claim) = &impact.conclusion
                && reads != "still_supported"
            {
                lost.entry(claim.clone()).or_insert(reads);
            }
        }
        Ok(lost)
    }

    fn governed_requirements(
        &self,
        decision: &str,
    ) -> Result<Vec<GovernedRequirement>, ChecksError> {
        let mut governed = BTreeMap::new();
        for l in self.into(decision, link::GOVERNED_BY)? {
            if text(&l.properties, "ruling") == Some("parks") || self.counts_nowhere(&l.from)? {
                continue;
            }
            if let Some(r) = self.get(record::REQUIREMENT, &l.from)? {
                let said = |key: &str| text(&r.properties, key).map(str::to_string);
                let requirement = GovernedRequirement {
                    id: l.from.clone(),
                    name: said("name"),
                    lineage: said("lineage").unwrap_or_else(|| "original".to_string()),
                };
                governed.insert(l.from, requirement);
            }
        }
        Ok(governed.into_values().collect())
    }

    pub(super) fn reasons_to_exist_lost(
        &self,
        lost: &Unsupported,
    ) -> Result<Vec<ReasonToExistLost>, ChecksError> {
        let mut reasons = Vec::new();
        for (id, reads) in lost {
            if self.get(record::DECISION, id)?.is_none() || self.is_withdrawn(id)? {
                continue;
            }
            let requirements = self.governed_requirements(id)?;
            if requirements.is_empty() {
                continue;
            }
            let why = match *reads {
                COUNTED_LOST => format!(
                    "{id} is a seed of this walk: if it no longer held, or were re-opened, every requirement it \
                     governs would lose its reason to exist"
                ),
                "accepted_without_a_holding_chain" => format!(
                    "{id} stands on its owner's acceptance alone once the change is counted: no line of the chain \
                     that argued for it holds, so what it governs loses the reasoning behind its existence"
                ),
                other => format!(
                    "{id} reads {other} once the change is counted, so what it governs loses its reason to exist"
                ),
            };
            reasons.push(ReasonToExistLost {
                decision: id.clone(),
                decision_reads: reads,
                requirements,
                why,
            });
        }
        Ok(reasons)
    }

    pub(super) fn arguments_lost(
        &self,
        lost: &Unsupported,
    ) -> Result<Vec<ArgumentLost>, ChecksError> {
        let mut arguments = Vec::new();
        for (claim, reads) in lost {
            for l in self.links_argued_by(claim)? {
                arguments.push(ArgumentLost {
                    edge_type: l.link_type.clone(),
                    from_id: l.from.clone(),
                    to_id: l.to.clone(),
                    claim: claim.clone(),
                    claim_reads: reads,
                });
            }
        }
        Ok(arguments)
    }
}
