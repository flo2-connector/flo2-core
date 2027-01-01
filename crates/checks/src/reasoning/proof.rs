//! How far a claim that steps conclude is shown: proven, shown, conditional, supported, contested, claimed, withdrawn,
//! superseded or unproven, with the steps counted beneath it.
//!
//! It is proven when every step of some one line that holds was confirmed by a person or a checker. One that holds
//! only under an assumption, an unverified citation or a bridge is conditional, and one that holds through evidence is
//! supported, however its steps are confirmed. A claim no line holds is contested when only a dispute holds one up,
//! claimed when a named party claims it and nothing refutes it, and else unproven.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`ProofStatus`, `ProofReading`, `PROOF_COUNTS_MEAN`, `proof_reading`,
//! `proof_reading_counted`, `supported_given_line`, `superseded_reason`, `claimed_said`) and `inference_ruling.rs`
//! (`held_said`), with their words. What differs is what a line is ([`Reasoning::a_line_is_confirmed`]): it takes one
//! step for each statement on it, so a statement that two steps conclude is on a confirmed line by the one that is
//! confirmed. In reflow2 a line is a step that concludes the claim with every step beneath it, so a second proof of a
//! lemma that nobody confirmed keeps everything above the lemma from reading proven. The owner's word of 2027-01-01.

use std::collections::BTreeSet;

use super::beneath::StepsBeneath;
use super::lines::{Condition, joined, lines_said};
use super::links::Reasoning;
use super::reading::Read;
use super::rules::{DEPTH, Truth};
use super::says;
use super::truth::Evaluation;
use crate::check::ChecksError;

/// What the counts mean, carried with them.
const COUNTS_MEAN: &str = "total_steps is the distinct steps under this claim's holding lines, each counted once however \
     many lines share it; confirmed_steps and unconfirmed_steps split those. The status is judged line by line: proven \
     when every step of one holding line, shared ones included, is confirmed.";

/// How far a claim is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ProofStatus {
    /// Every step of some one line that holds is confirmed.
    Proven,
    /// A line holds, and each has a step nobody confirmed.
    Shown,
    /// It holds only under an assumption, an unverified citation or a bridge.
    Conditional,
    /// It holds only through evidence, or through evidence given what is held on purpose.
    Supported,
    /// Something neither established nor answered stands against it, or against every line that would hold.
    Contested,
    /// No line holds, and a named party claims it.
    Claimed,
    /// It held a status for a period that ended.
    Withdrawn,
    /// Another claim takes its place, or the design it was copied from withdrew it.
    Superseded,
    /// No line holds, or something that holds refutes it.
    Unproven,
}

impl ProofStatus {
    /// The status as a reply spells it.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            ProofStatus::Proven => "proven",
            ProofStatus::Shown => "shown",
            ProofStatus::Conditional => "conditional",
            ProofStatus::Supported => "supported",
            ProofStatus::Contested => "contested",
            ProofStatus::Claimed => "claimed",
            ProofStatus::Withdrawn => "withdrawn",
            ProofStatus::Superseded => "superseded",
            ProofStatus::Unproven => "unproven",
        }
    }
}

/// How far a claim is shown, why, and the steps beneath it.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct ProofReading {
    pub status: ProofStatus,
    pub why: String,
    /// The steps on the lines that hold, each once.
    pub total_steps: usize,
    /// Those of them a person or a checker confirmed.
    pub confirmed_steps: usize,
    pub unconfirmed_steps: usize,
    pub counts: &'static str,
    /// The principles and models held on purpose that the evidence supports it under.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub given: Vec<String>,
}

/// A status, why, and what is held on purpose beneath it.
type Judged = (ProofStatus, String, Vec<String>);

impl Reasoning<'_> {
    /// How far the claim, which reads `read`, is shown. None when no step concludes it, and for a contradiction, which is
    /// no claim to prove.
    pub(super) fn proof(&self, id: &str, read: &Read) -> Result<Option<ProofReading>, ChecksError> {
        let steps = self.concluding(id)?;
        let is_falsum = self
            .held(id)?
            .is_some_and(|r| says::is_falsum(&r.properties));
        if steps.is_empty() || is_falsum {
            return Ok(None);
        }
        let mut evaluation = Evaluation::new(self);
        let mut holding = Vec::new();
        for step in steps {
            if evaluation.step(&step, DEPTH)?.verdict == Truth::Holds {
                holding.push(step);
            }
        }
        let beneath = self.steps_on_lines(id, &holding)?;
        let unconfirmed = beneath.steps - beneath.confirmed;
        let by_its_steps = match self.not_outright(read, !holding.is_empty())? {
            Some(judged) => judged,
            None if self.a_line_is_confirmed(&beneath)? => (
                ProofStatus::Proven,
                "every step in at least one holding derivation is confirmed".to_string(),
                Vec::new(),
            ),
            None if !holding.is_empty() => (
                ProofStatus::Shown,
                format!("at least one derivation holds, but {unconfirmed} step(s) are unconfirmed"),
                Vec::new(),
            ),
            None => (
                ProofStatus::Unproven,
                "no derivation holds".to_string(),
                Vec::new(),
            ),
        };
        let (status, why, given) = self.with_its_history(id, read, by_its_steps)?;
        Ok(Some(ProofReading {
            status,
            why,
            total_steps: beneath.steps,
            confirmed_steps: beneath.confirmed,
            unconfirmed_steps: unconfirmed,
            counts: COUNTS_MEAN,
            given,
        }))
    }

    /// Whether every step of some one line of a claim that holds outright is confirmed. A line takes one step for each
    /// statement on it, so one of the steps that conclude the claim must be confirmed all the way down
    /// ([`Reasoning::steps_on_lines`]). Where a step beneath is not confirmed, that step must also hold outright with
    /// the unconfirmed ones counted as lost: else a confirmed line that holds only under a bridge, beside an
    /// unconfirmed one that holds outright, would read as a proof.
    fn a_line_is_confirmed(&self, beneath: &StepsBeneath) -> Result<bool, ChecksError> {
        if beneath.not_confirmed.is_empty() {
            return Ok(!beneath.confirmed_down.is_empty());
        }
        let mut confirmed_alone = Evaluation::losing(self, &beneath.not_confirmed);
        for step in &beneath.confirmed_down {
            let reading = confirmed_alone.step(step, DEPTH)?;
            if reading.verdict == Truth::Holds && reading.holds_as.is_none() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// What keeps a claim from being proven or shown, whatever its steps are confirmed by; none when nothing does, or no
    /// line holds and nothing disputes one.
    fn not_outright(&self, read: &Read, a_line_holds: bool) -> Result<Option<Judged>, ChecksError> {
        let judged = |status, why: String| Ok(Some((status, why, Vec::new())));
        match read.truth {
            Truth::Fails => judged(ProofStatus::Unproven, read.why.clone()),
            Truth::Unknown if a_line_holds || !read.contested_by.is_empty() => {
                judged(ProofStatus::Contested, read.why.clone())
            }
            Truth::Holds if a_line_holds => self.held_back(read),
            _ => Ok(None),
        }
    }

    /// What a claim that holds on a line holds under, when not outright.
    fn held_back(&self, read: &Read) -> Result<Option<Judged>, ChecksError> {
        if let Some(line) = self.supported_given(read)? {
            let given: Vec<String> = line.assumes.iter().cloned().collect();
            let why = format!(
                "supported by the evidence {}, given what is held on purpose: {} — evidence under a model, never \
                 proven, and only as far as each of them holds",
                self.evidence_said(&line.evidential)?,
                self.held_said(&given)?
            );
            return Ok(Some((ProofStatus::Supported, why, given)));
        }
        let line = read.lightest();
        let (status, why) = if !line.assumes.is_empty() && read.lines.len() > 1 {
            (
                ProofStatus::Conditional,
                format!(
                    "it holds on {} lines, each only under an assumption no step on the way to it discharges — {} — so \
                     it is a result inside an argument on every line, not a proof of it",
                    read.lines.len(),
                    lines_said(&read.lines)
                ),
            )
        } else if !line.assumes.is_empty() {
            (
                ProofStatus::Conditional,
                format!(
                    "it holds only under the assumption(s) {}, which no step on the way to it discharges: a result \
                     inside an argument, not a proof of it",
                    joined(&line.assumes)
                ),
            )
        } else if !line.unverified.is_empty() {
            (
                ProofStatus::Conditional,
                format!(
                    "it holds only if the unverified citation(s) or undocumented report(s) {} say what they are recalled \
                     to say: no pinned source documents them",
                    joined(&line.unverified)
                ),
            )
        } else if !line.bridges.is_empty() {
            (
                ProofStatus::Conditional,
                format!(
                    "it holds only as far as the bridge(s) {} model what they are taken to model: a formal result \
                     carried into another field's claim through them",
                    joined(&line.bridges)
                ),
            )
        } else if !line.evidential.is_empty() {
            (
                ProofStatus::Supported,
                format!(
                    "it holds only through the evidence {}, so it is supported, never shown or proven",
                    self.evidence_said(&line.evidential)?
                ),
            )
        } else {
            return Ok(None);
        };
        Ok(Some((status, why, Vec::new())))
    }

    /// The status with what became of the claim said first: another took its place, it was withdrawn after a period, or
    /// a named party claims it and nobody has shown it.
    fn with_its_history(
        &self,
        id: &str,
        read: &Read,
        by_its_steps: Judged,
    ) -> Result<Judged, ChecksError> {
        if let Some(why) = self.superseded(id)? {
            return Ok((ProofStatus::Superseded, why, by_its_steps.2));
        }
        let status = by_its_steps.0;
        if matches!(status, ProofStatus::Unproven | ProofStatus::Contested)
            && let Some(withdrawn) = self.withdrawn_reading(id)?
        {
            return Ok((ProofStatus::Withdrawn, withdrawn.why, by_its_steps.2));
        }
        if status == ProofStatus::Unproven && read.truth != Truth::Fails {
            let parties = self.claimants_of(id, &BTreeSet::new())?;
            if !parties.is_empty() {
                return Ok((ProofStatus::Claimed, claimed_said(&parties), by_its_steps.2));
            }
        }
        Ok(by_its_steps)
    }

    /// The lightest line that rests on evidence and otherwise only on what is held on purpose, for a claim that would
    /// else be conditional.
    pub(super) fn supported_given<'r>(
        &self,
        read: &'r Read,
    ) -> Result<Option<&'r Condition>, ChecksError> {
        if !read.lightest().is_conditional() {
            return Ok(None);
        }
        for line in &read.lines {
            if self.is_supported_given(line)? {
                return Ok(Some(line));
            }
        }
        Ok(None)
    }

    /// Each premise held on purpose, with how it is held.
    pub(super) fn held_said(&self, ids: &[String]) -> Result<String, ChecksError> {
        let mut said = Vec::new();
        for id in ids {
            said.push(match self.held_on_purpose_as(id)? {
                Some(how @ ("principle" | "model")) => format!("{id} (held as a {how})"),
                _ => id.clone(),
            });
        }
        Ok(said.join(", "))
    }

    /// Why the record is superseded: another claim takes its place, or the design it was copied from withdrew it.
    pub(super) fn superseded(&self, id: &str) -> Result<Option<String>, ChecksError> {
        if let Some(by) = self.replaced_by(id)? {
            return Ok(Some(format!(
                "superseded: {by} takes its place, so it feeds no chain and is not published"
            )));
        }
        match self.held(id)? {
            Some(record) => self.withdrawn_at_its_source(id, &record.properties),
            None => Ok(None),
        }
    }
}

/// A claim nobody has shown, in the words of who claims it.
pub(super) fn claimed_said(parties: &BTreeSet<String>) -> String {
    let parties: Vec<&str> = parties.iter().map(String::as_str).collect();
    format!(
        "claimed by {}, unverified: no line of this design establishes it, and nothing refutes it",
        parties.join(" and ")
    )
}
