//! What a link's argument reads: the claim the link names in `argued_by`, and whether that claim rests on the very link it
//! argues for.
//!
//! Drawn from reflow2 0.105.0's `reason_to_exist.rs` (`EdgeArgument`, `edge_argument`, `circular_along`) and `reasoning.rs`
//! (`ClaimTruth`), with their words. What differs is the first named difference of this unit: a requirement holds along a
//! link as this program's rule of delivery reads the link. Where several functions are together all of a requirement, each
//! of their links is needed, and an argument that rests on the requirement rests on every one of them: reflow2 takes any
//! second function for another ground.

use graph::Link;
use schema::names::{link, record};

use super::links::Reasoning;
use super::proof::ProofStatus;
use super::reading::Read;
use super::rules::{DEPTH, Truth};
use super::says::{self, text, trimmed};
use super::truth::Evaluation;
use crate::check::ChecksError;
use crate::gaps::delivery::Standing;

/// What a claim reads for a reader: one that holds only under something is never said to hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ClaimTruth {
    /// It holds, resting on nothing open.
    Holds,
    /// It holds only under an open assumption, an unverified citation or a bridge.
    Conditional,
    /// It holds only through evidence.
    Supported,
    Fails,
    Unknown,
}

impl ClaimTruth {
    pub(crate) fn of(read: &Read) -> Self {
        let line = read.lightest();
        match read.truth {
            Truth::Holds if line.is_conditional() => ClaimTruth::Conditional,
            Truth::Holds if !line.evidential.is_empty() => ClaimTruth::Supported,
            Truth::Holds => ClaimTruth::Holds,
            Truth::Fails => ClaimTruth::Fails,
            Truth::Unknown => ClaimTruth::Unknown,
        }
    }
}

/// The claim a link names in `argued_by`, read.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub(crate) struct LinkArgument {
    pub claim: String,
    /// Its type; none when no single record holds the id.
    pub claim_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub truth: ClaimTruth,
    /// For a claim a step concludes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proof_status: Option<ProofStatus>,
    /// `argued`, `argued_conditionally`, `argued_from_evidence`, `unsupported`, `refuted`, `circular` or `missing`.
    pub reads: &'static str,
    pub why: String,
    /// How the claim rests on the link it argues for, when it does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub circular: Option<String>,
}

impl Reasoning<'_> {
    /// What the argument for the link reads; none for a link that names no claim.
    pub(crate) fn argument_for(&self, of: &Link) -> Result<Option<LinkArgument>, ChecksError> {
        let Some(claim) = trimmed(&of.properties, "argued_by") else {
            return Ok(None);
        };
        let Some(record) = self.held(claim)? else {
            return Ok(Some(LinkArgument {
                claim: claim.to_string(),
                claim_type: None,
                name: None,
                truth: ClaimTruth::Unknown,
                proof_status: None,
                reads: "missing",
                why: "no single node of this design holds the id the edge names, so the edge has no argument to read"
                    .to_string(),
                circular: None,
            }));
        };
        let read = self.truth(claim)?;
        let truth = ClaimTruth::of(&read);
        let circular = match read.truth {
            Truth::Holds => self.circular_along(of, claim)?,
            _ => None,
        };
        let reads = match truth {
            _ if circular.is_some() => "circular",
            ClaimTruth::Holds => "argued",
            ClaimTruth::Conditional => "argued_conditionally",
            ClaimTruth::Supported => "argued_from_evidence",
            ClaimTruth::Fails => "refuted",
            ClaimTruth::Unknown => "unsupported",
        };
        Ok(Some(LinkArgument {
            claim: claim.to_string(),
            claim_type: Some(record.record_type.clone()),
            name: text(&record.properties, "name").map(str::to_string),
            truth,
            proof_status: self.proof(claim, &read)?.map(|p| p.status),
            reads,
            why: read.why,
            circular,
        }))
    }

    /// Why the claim, which holds, rests on the link it argues for: beneath it lies the requirement the link delivers, and
    /// that holds on no other ground. Only a SATISFIES delivers anything.
    fn circular_along(&self, along: &Link, claim: &str) -> Result<Option<String>, ChecksError> {
        let (from, to) = (along.from.as_str(), along.to.as_str());
        if along.link_type != link::SATISFIES || !self.beneath(claim)?.contains(to) {
            return Ok(None);
        }
        let Some(target) = self.get(record::REQUIREMENT, to)? else {
            return Ok(None);
        };
        // One said to cover all of it delivers it alone, and a second such is another ground. Those that are together all
        // of it deliver it only as long as each does.
        let by = self.delivered_by(to)?;
        let covers_all = text(&along.properties, "coverage") == Some("full");
        let needed = by.iter().any(|f| f == from) && (by.len() == 1 || !covers_all);
        if !needed
            || self.truth(to)?.truth != Truth::Holds
            || says::is_taken_as_given(&target.properties)
            || text(&target.properties, "status") == Some("met")
            || self.is_delivered_by_a_step(to)?
            || self.is_delivered_by_its_pieces(to)?
        {
            return Ok(None);
        }
        let how = if by.len() == 1 {
            "delivers it"
        } else {
            "delivers a part of it that is needed"
        };
        Ok(Some(format!(
            "{claim} rests on {to}, and {to} holds only because {from} {how} along this SATISFIES: the argument for the \
             edge assumes the edge. Argue from what delivery itself rests on (the capability realized and its check \
             passing), not from the requirement's delivery"
        )))
    }

    /// Whether a step that concludes the requirement holds outright.
    pub(super) fn is_delivered_by_a_step(&self, id: &str) -> Result<bool, ChecksError> {
        let mut evaluation = Evaluation::new(self);
        for step in self.concluding(id)? {
            if evaluation.step(&step, DEPTH)?.holds_outright() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether the requirement was split and every piece that is wanted is delivered.
    pub(super) fn is_delivered_by_its_pieces(&self, id: &str) -> Result<bool, ChecksError> {
        let pieces = self.outside.pieces(id)?;
        for piece in &pieces {
            if !matches!(self.standing(piece)?, Standing::Delivered(_)) {
                return Ok(false);
            }
        }
        Ok(!pieces.is_empty())
    }
}
