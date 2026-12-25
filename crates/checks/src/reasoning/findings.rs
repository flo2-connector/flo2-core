//! The two findings a whole design's reasoning gives beside those of [`super::not_as_stated`]: a conclusion whose own
//! status says more than its steps support, and the confirming and citing that is owed. Each is one finding that names
//! every case, and none is made of a record no step concludes.
//!
//! It asks and never judges: no status is changed. The three are values. The checks that run
//! ([`crate::gaps`]) do not hold them yet.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_conclusions_that_do_not_follow`, `detect_unconfirmed_reasoning`) and
//! `inference.rs` (`claimed_holds`, `conclusions_that_do_not_follow`), with their words, but where they call the program by
//! its name: that is flo2-core here. What differs is what a claim reads. A finding's id is made of the ids it names, so
//! they are cut and ordered as there, and an acknowledgement written for reflow2's finding answers this one.

use std::collections::BTreeSet;

use graph::Properties;
use schema::names::record;

use super::links::Reasoning;
use super::reading::{Read, StepReading};
use super::rules::{DEPTH, Truth};
use super::says::text;
use super::truth::Evaluation;
use crate::check::ChecksError;
use crate::finding::{Finding, Scope};
use crate::names::FindingName;

const OWES: &str = "A line of reasoning is recorded, and parts of it rest on nobody's word yet. Each step is confirmed by a \
     person or a checker (add_inference with `confirmed_by` and `confirmed_how` — the owner's word, never an agent's); \
     each premise it rests on cites its source (an Artifact that DOCUMENTS it) or, for a definition or axiom, is marked \
     taken as given (`taken_as_given`). A result cited from elsewhere is checked against its source by registering that \
     source with a checksum and drawing DOCUMENTS from it; until then it reads `cited_unverified` and what rests on it \
     reads conditional. A claim reads `proven` only when every step under one holding line is confirmed. \
     reasoning_report reads each one.";

/// The status by which a record of this type says that it holds, when it does.
fn claimed_holds<'a>(record_type: &str, properties: &'a Properties) -> Option<&'a str> {
    let status = text(properties, "status")?;
    matches!(
        (record_type, status),
        (record::REQUIREMENT, "met")
            | (record::VERIFICATION, "passing")
            | (record::DECISION, "accepted")
            | (record::CAPABILITY, "verified")
    )
    .then_some(status)
}

/// A conclusion whose status says it holds while no step that concludes it does, as the finding says it.
#[derive(Debug)]
pub(super) struct Unfollowed {
    id: String,
    steps: Vec<String>,
    /// Whether it is worked out to fail, or a step of it is; else it is only unknown.
    fails: bool,
    named: String,
    evidence: String,
}

/// One step: its rule, what it yields, and each premise that does not hold.
fn step_said(s: &StepReading) -> String {
    let n = s.premises.len();
    let rule = match (s.rule.as_str(), s.k) {
        ("k_of_n", Some(k)) => format!("{k} of {n}"),
        (rule, _) => format!("{rule} of {n}"),
    };
    let rule_name = s.rule_name.as_ref().map(|n| format!(", {n}"));
    let note = s.note.as_ref().map(|n| format!(" — {n}"));
    let against: Vec<String> = s
        .premises
        .iter()
        .filter(|p| p.truth != Truth::Holds)
        .map(|p| format!("{} {} ({})", p.id, p.truth.as_str(), p.why))
        .collect();
    let against = match against.is_empty() {
        true => String::new(),
        false => format!(": {}", against.join("; ")),
    };
    format!(
        "{} ({rule}{}) {}{}{against}",
        s.inference,
        rule_name.unwrap_or_default(),
        s.verdict.as_str(),
        note.unwrap_or_default(),
    )
}

impl Reasoning<'_> {
    /// The conclusion `id`, which reads `read` in this evaluation, when its own status says it holds and no step that
    /// concludes it does. Its steps are read in the evaluation that read the claim, where what they rest on is known.
    pub(super) fn unfollowed(
        &self,
        id: &str,
        read: Read,
        evaluation: &mut Evaluation<'_, '_>,
    ) -> Result<Option<Unfollowed>, ChecksError> {
        let Some(held) = self.held(id)? else {
            return Ok(None);
        };
        let (of, properties) = (held.record_type.as_str(), &held.properties);
        let Some(claimed) = claimed_holds(of, properties) else {
            return Ok(None);
        };
        if self.is_withdrawn(id)? {
            return Ok(None);
        }
        // An accepted decision holds on its owner's word: what is asked of it is whether its steps hold beside that.
        let supported = if read.truth == Truth::Holds && of == record::DECISION {
            evaluation.concluded(id, of, DEPTH)?.unwrap_or(read)
        } else {
            read
        };
        // One that holds only under something is a result inside an argument, and supports no status.
        let line = supported.lightest();
        if supported.truth == Truth::Holds && line.assumes.is_empty() && line.unverified.is_empty()
        {
            return Ok(None);
        }
        let (mut steps, mut said, mut a_step_fails) = (Vec::new(), Vec::new(), false);
        for step in self.concluding(id)? {
            let step = evaluation.step(&step, DEPTH)?;
            a_step_fails |= step.verdict == Truth::Fails;
            said.push(step_said(&step));
            steps.push(step.inference);
        }
        let refuted = supported.truth == Truth::Fails;
        let and = if refuted {
            "an objection that holds refutes it"
        } else if a_step_fails {
            "its steps fail, so it is unsupported"
        } else {
            "its steps cannot show it (a premise is unknown)"
        };
        let name = text(properties, "name").unwrap_or(id);
        Ok(Some(Unfollowed {
            id: id.to_string(),
            steps,
            fails: refuted || a_step_fails,
            named: format!("“{name}” claims `{claimed}` and {and}"),
            evidence: format!(
                "{of} '{id}' status={claimed}, concluded by {}",
                said.join(" | ")
            ),
        }))
    }

    /// The finding that some conclusions claim more than their steps support (reflow2's `conclusion_does_not_follow`).
    pub(crate) fn conclusion_does_not_follow(&self) -> Result<Option<Finding>, ChecksError> {
        let cases = &self.conclusions()?.unfollowed;
        if cases.is_empty() {
            return Ok(None);
        }
        let mut affected = BTreeSet::new();
        for case in cases {
            affected.insert(case.id.clone());
            affected.extend(case.steps.iter().cloned());
        }
        let some_fail = cases.iter().any(|c| c.fails);
        let named: Vec<&str> = cases.iter().map(|c| c.named.as_str()).collect();
        let evidence: Vec<&str> = cases.iter().map(|c| c.evidence.as_str()).collect();
        let n = cases.len();
        Ok(Some(Finding::new(
            FindingName::ConclusionDoesNotFollow,
            Scope::Project,
            // Low: it asks. Higher where a step is worked out to fail than where a premise is only unknown.
            if some_fail { 0.4 } else { 0.3 },
            format!("{n} conclusion(s) claim more than the steps that conclude them support"),
            format!(
                "{}. Each status says more than its stated support: either a premise needs work, the step is wrong, or \
                 the status is ahead of what is known. flo2-core leaves every status as it is and asks which.",
                named.join("; ")
            ),
            affected.into_iter().collect(),
            2,
            format!(
                "{n} node(s) whose status claims they hold, where no drawn Inference concluding them holds (ANY of them \
                 would do): {}.",
                evidence.join(" || ")
            ),
        )))
    }

    /// The finding that steps are unconfirmed and premises uncited (reflow2's `unconfirmed_reasoning`): one, low, since
    /// only their owner can settle it, about the first of each that the debt names.
    pub(crate) fn unconfirmed_reasoning(&self) -> Result<Option<Finding>, ChecksError> {
        let Some(debt) = self.debt()?.filter(|d| d.confirmation_owed()) else {
            return Ok(None);
        };
        let affected: BTreeSet<String> = [
            &debt.unconfirmed_step_ids,
            &debt.uncited_premise_ids,
            &debt.shown_not_proven_ids,
            &debt.unverified_citation_ids,
        ]
        .into_iter()
        .flatten()
        .cloned()
        .collect();
        Ok(Some(Finding::new(
            FindingName::UnconfirmedReasoning,
            Scope::Project,
            0.2,
            format!(
                "The reasoning owes: {} unconfirmed step(s), {} uncited premise(s), {} claim(s) shown but not proven, {} \
                 unverified citation(s)",
                debt.unconfirmed_steps,
                debt.uncited_premises,
                debt.shown_not_proven,
                debt.unverified_citations
            ),
            OWES,
            affected.into_iter().collect(),
            2,
            format!(
                "{} of {} step(s) unconfirmed ({}); {} uncited premise(s) ({}); {} claim(s) shown but not proven ({}); \
                 {} unverified citation(s) ({}); {} premise(s) taken as given. Lists name at most {} id(s) each.",
                debt.unconfirmed_steps,
                debt.steps,
                debt.unconfirmed_step_ids.join(", "),
                debt.uncited_premises,
                debt.uncited_premise_ids.join(", "),
                debt.shown_not_proven,
                debt.shown_not_proven_ids.join(", "),
                debt.unverified_citations,
                debt.unverified_citation_ids.join(", "),
                debt.stated_foundations,
                debt.list_cap
            ),
        )))
    }
}
