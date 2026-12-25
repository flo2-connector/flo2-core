//! Why a requirement exists: the decisions that govern it, each with how far it is supported, read apart from whether the
//! requirement is delivered.
//!
//! A ruling that parks a record says that its unattached state is meant, and nothing of why it exists, so it is not read
//! here.
//!
//! Drawn from reflow2 0.105.0's `reason_to_exist.rs` (`ReasonToExist`, `GoverningDecision`, `EvidenceRead`,
//! `REASON_TO_EXIST_NOTE`, `reason_to_exist`, `governing_decision`) and, for which requirements of a design have lost
//! theirs, `reasoning.rs` (`reasoning_debt_computed`), with their words. Nothing differs but what a claim reads. A decision
//! that an accepted one has withdrawn is listed, as there: what rested on it has lost its reason.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use graph::Record;
use schema::names::{link, record};

use super::links::Reasoning;
use super::rules::Truth;
use super::says::text;
use crate::check::ChecksError;

/// What the reading means, carried with it.
const NOTE: &str = "WHY THIS REQUIREMENT EXISTS, read apart from whether it is delivered: the Decision(s) it is \
     GOVERNED_BY, each with its support (the owner's acceptance, and beside it the verdict of the chain that concludes \
     the Decision, when one does). A requirement is never the conclusion of its Decision's chain; its delivery is read on \
     its own. A `derived` requirement exists because of these Decisions, whether it is a technical necessity one forced or \
     the owner's words chosen through one: when a Decision loses its support or is re-opened, the requirement may lose \
     its reason to exist. An `original` or `decomposed` one is its owner's word or its parent's piece, and these Decisions \
     shape it.";

/// What the steps that conclude a decision yield, beside its owner's word.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct ChainVerdict {
    pub verdict: Truth,
    pub why: String,
}

/// One record the chain of a decision rests on.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct EvidenceRead {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub truth: Truth,
    /// The confidence it records, as it records it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<serde_json::Value>,
}

/// One decision that governs a requirement.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct GoverningDecision {
    pub decision: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Its status, as its owner set it.
    pub acceptance: String,
    /// Absent when no step concludes it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<ChainVerdict>,
    /// `accepted_and_its_chain_holds`, `accepted`, `accepted_without_a_holding_chain`, `contested`, `not_settled`,
    /// `refuted` or `withdrawn`.
    pub support: &'static str,
    pub why: String,
    /// What its chain rests on in the end.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub chain_rests_on: Vec<EvidenceRead>,
}

/// A requirement's reason to exist.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct ReasonToExist {
    /// `original` when it does not say.
    pub lineage: String,
    /// By the weakest support among its decisions: `stands`, `stands_on_acceptance_alone`, `not_settled` or `lost`.
    pub reads: &'static str,
    /// In order of id.
    pub governed_by: Vec<GoverningDecision>,
    pub note: &'static str,
}

/// How weak the support of a requirement is whose decision holds and whose chain does not.
const ON_ACCEPTANCE_ALONE: u8 = 1;

/// How weak it is when the decision holds no more.
const LOST: u8 = 3;

/// How far one decision is supported, before what its chain rests on is read.
struct Supported {
    acceptance: String,
    chain: Option<ChainVerdict>,
    support: &'static str,
    why: String,
}

/// How a requirement reads by one support, and how weak that is.
fn reads_by(support: &str) -> (u8, &'static str) {
    match support {
        "accepted_and_its_chain_holds" | "accepted" => (0, "stands"),
        "accepted_without_a_holding_chain" => (ON_ACCEPTANCE_ALONE, "stands_on_acceptance_alone"),
        "contested" | "not_settled" => (2, "not_settled"),
        _ => (LOST, "lost"),
    }
}

impl Reasoning<'_> {
    /// Why the requirement exists; none for one no decision governs, and for a record of any other type.
    pub(super) fn reason_to_exist(
        &self,
        of: &Record,
    ) -> Result<Option<ReasonToExist>, ChecksError> {
        if of.record_type != record::REQUIREMENT {
            return Ok(None);
        }
        let governing = self.out_of(&of.id, link::GOVERNED_BY)?;
        let mut decisions: Vec<String> = governing
            .into_iter()
            .filter(|l| text(&l.properties, "ruling") != Some("parks"))
            .map(|l| l.to)
            .collect();
        decisions.sort();
        decisions.dedup();
        let mut governed_by = Vec::new();
        for id in decisions {
            if let Some(decision) = self.get(record::DECISION, &id)? {
                governed_by.push(self.governing(&decision)?);
            }
        }
        let weakest = governed_by.iter().map(|d| reads_by(d.support)).max();
        let lineage = text(&of.properties, "lineage").unwrap_or("original");
        Ok(weakest.map(|(_, reads)| ReasonToExist {
            lineage: lineage.to_string(),
            reads,
            governed_by,
            note: NOTE,
        }))
    }

    fn governing(&self, decision: &Record) -> Result<GoverningDecision, ChecksError> {
        let id = decision.id.as_str();
        let Supported {
            acceptance,
            chain,
            support,
            why,
        } = self.supported(decision)?;
        let mut chain_rests_on = Vec::new();
        for ground in self.foundations_of(id, usize::MAX)?.0 {
            let held = self.held(&ground.id)?;
            let properties = held.as_ref().map(|r| &r.properties);
            chain_rests_on.push(EvidenceRead {
                name: properties.and_then(|p| text(p, "name").map(str::to_string)),
                confidence: properties
                    .and_then(|p| p.get("confidence"))
                    .and_then(|v| serde_json::to_value(v).ok()),
                id: ground.id,
                truth: ground.truth,
            });
        }
        Ok(GoverningDecision {
            decision: decision.id.clone(),
            name: text(&decision.properties, "name").map(str::to_string),
            acceptance,
            chain,
            support,
            why,
            chain_rests_on,
        })
    }

    /// How far the decision is supported: by its owner's word, and by the steps that conclude it.
    fn supported(&self, decision: &Record) -> Result<Supported, ChecksError> {
        let acceptance = text(&decision.properties, "status").unwrap_or("proposed");
        let chain = self.chain(&decision.id)?.map(|read| ChainVerdict {
            verdict: read.truth,
            why: read.why,
        });
        let (support, why) = self.support_of(&decision.id, acceptance, chain.as_ref())?;
        Ok(Supported {
            acceptance: acceptance.to_string(),
            chain,
            support,
            why,
        })
    }

    /// Every requirement whose reason to exist is lost, or stands on its decision's acceptance alone. Each decision is read
    /// once, whatever the number of requirements it governs, and only a requirement that may have lost its reason is.
    pub(super) fn requirements_with_no_reason(&self) -> Result<BTreeSet<String>, ChecksError> {
        let mut weighed: HashMap<String, Option<u8>> = HashMap::new();
        let mut weakest: BTreeMap<String, u8> = BTreeMap::new();
        for l in self.view.links_of_type(link::GOVERNED_BY)? {
            let l = l?;
            if text(&l.properties, "ruling") == Some("parks") {
                continue;
            }
            let weight = match weighed.get(&l.to) {
                Some(weight) => *weight,
                None => {
                    self.goes_on()?;
                    let decision = self.get(record::DECISION, &l.to)?;
                    let weight = match decision {
                        Some(decision) => Some(reads_by(self.supported(&decision)?.support).0),
                        None => None,
                    };
                    weighed.insert(l.to, weight);
                    weight
                }
            };
            if let Some(weight) = weight {
                let so_far = weakest.entry(l.from).or_default();
                *so_far = weight.max(*so_far);
            }
        }
        let mut lost = BTreeSet::new();
        for (id, weight) in weakest {
            if matches!(weight, ON_ACCEPTANCE_ALONE | LOST)
                && self.get(record::REQUIREMENT, &id)?.is_some()
                && !self.counts_nowhere(&id)?
            {
                lost.insert(id);
            }
        }
        Ok(lost)
    }

    /// How far the decision is supported, in a word, and why.
    fn support_of(
        &self,
        id: &str,
        acceptance: &str,
        chain: Option<&ChainVerdict>,
    ) -> Result<(&'static str, String), ChecksError> {
        if self.is_withdrawn(id)? {
            let why = "discontinued by an accepted decision";
            return Ok(("withdrawn", why.to_string()));
        }
        let read = self.truth(id)?;
        Ok(match (acceptance, read.truth) {
            ("rejected" | "superseded", _) => {
                ("withdrawn", format!("the decision is {acceptance}"))
            }
            ("accepted", Truth::Fails) => ("refuted", read.why),
            ("accepted", Truth::Unknown) | ("contested", _) => ("contested", read.why),
            ("accepted", Truth::Holds) => match chain {
                None => (
                    "accepted",
                    "accepted by its owner; no chain of steps concludes it".to_string(),
                ),
                Some(c) if c.verdict == Truth::Holds => (
                    "accepted_and_its_chain_holds",
                    format!("accepted by its owner, and its chain holds: {}", c.why),
                ),
                Some(c) => (
                    "accepted_without_a_holding_chain",
                    format!(
                        "accepted by its owner, and no line of its chain holds ({}): {}",
                        c.verdict.as_str(),
                        c.why
                    ),
                ),
            },
            (other, _) => (
                "not_settled",
                format!("the decision is {other}, not settled"),
            ),
        })
    }
}
