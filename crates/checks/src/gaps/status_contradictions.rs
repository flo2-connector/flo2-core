//! A status that claims more than the design shows: a capability that says verified with no passing check on it or
//! on a component it is allocated to, and a requirement that says met with nothing satisfying it. One that a step
//! of reasoning concludes is left alone.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_status_contradictions`) and `verify.rs`
//! (`capability_verification`), with their words and severities.

use super::common::{has_passing_verification, into, is_concluded, name_of, out_of, text};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};

/// The status-contradictions check.
#[derive(Debug)]
pub struct StatusContradictions;

/// Whether a passing check verifies the capability, or a component it is allocated to (reflow2's
/// `capability_verification` reading other than `Unchecked`).
fn checked_somewhere(view: &graph::View, cap: &str) -> Result<bool, ChecksError> {
    if has_passing_verification(view, cap)? {
        return Ok(true);
    }
    for l in out_of(view, cap, "ALLOCATED_TO")? {
        if has_passing_verification(view, &l.to)? {
            return Ok(true);
        }
    }
    Ok(false)
}

impl Check for StatusContradictions {
    fn name(&self) -> &'static str {
        "status_contradictions"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::StatusContradiction]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let mut found = Vec::new();
        for cap in live_records(view, views, "Capability")? {
            if text(&cap.properties, "status") != Some("verified")
                || checked_somewhere(view, &cap.id)?
                || is_concluded(view, &cap.id)?
            {
                continue;
            }
            let name = name_of(&cap);
            found.push(Finding::new(
                FindingName::StatusContradiction,
                Scope::Capability,
                0.70,
                format!("“{name}” claims verified, and nothing proves it"),
                format!(
                    "“{name}” has status `verified`, but no passing check verifies it — either run and record the check, or the status is overstating what is known."
                ),
                vec![cap.id.clone()],
                2,
                format!(
                    "Capability '{}' has status=verified and no incoming VERIFIES from a Verification with status=passing.",
                    cap.id
                ),
            ));
        }
        for req in live_records(view, views, "Requirement")? {
            if text(&req.properties, "status") != Some("met")
                || !into(view, &req.id, "SATISFIES")?.is_empty()
                || is_concluded(view, &req.id)?
            {
                continue;
            }
            let name = name_of(&req);
            found.push(Finding::new(
                FindingName::StatusContradiction,
                Scope::Project,
                0.70,
                format!("“{name}” claims met, and nothing satisfies it"),
                format!(
                    "“{name}” has status `met`, but no capability satisfies it — and `met` silences the unsatisfied-requirement check, so nothing else can catch this. Link what meets it, or the status is a claim with nothing behind it."
                ),
                vec![req.id.clone()],
                2,
                format!(
                    "Requirement '{}' has status=met and 0 incoming SATISFIES; `met` suppresses unsatisfied_requirement by design, so this is the only detector that can see it.",
                    req.id
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
