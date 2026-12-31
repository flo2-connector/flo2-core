//! A status that claims more than the design shows: a capability that says verified with no passing check on it or
//! on a component it is allocated to, and a requirement that says met with nothing satisfying it. One that a step
//! of reasoning concludes is left alone.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_status_contradictions`) and `verify.rs`
//! (`capability_verification`), with their words and severities.

use super::common::{is_concluded, name_of, text};
use super::stands::{Stands, that_stands};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use schema::names;

/// The status-contradictions check.
#[derive(Debug)]
pub(crate) struct StatusContradictions;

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
        let stands = Stands::of(view, Some(views));
        let mut found = Vec::new();
        for cap in live_records(view, views, names::record::CAPABILITY)? {
            let (mut withdrawn, mut parts) = (Vec::new(), Vec::new());
            if text(&cap.properties, "status") != Some("verified")
                || stands.is_checked_somewhere_but_for(&cap.id, &mut withdrawn, &mut parts)?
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
                    "Capability '{}' has status=verified and no incoming VERIFIES from a Verification with status=passing{}.{}",
                    cap.id,
                    that_stands(withdrawn.len() + parts.len()),
                    stands.failed_since(&cap.id)?
                ),
            ));
        }
        for req in live_records(view, views, names::record::REQUIREMENT)? {
            if text(&req.properties, "status") != Some("met") || is_concluded(view, &req.id)? {
                continue;
            }
            // A function an accepted decision withdrew satisfies nothing (the owner's word of 2026-12-23).
            let functions = stands.far_ends(&req.id, names::link::SATISFIES)?;
            if !functions.stand.is_empty() {
                continue;
            }
            let withdrawn = functions.withdrawn.len();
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
                    "Requirement '{}' has status=met and 0 incoming SATISFIES{}; `met` suppresses unsatisfied_requirement by design, so this is the only detector that can see it.",
                    req.id,
                    if withdrawn > 0 {
                        format!(
                            " that stands ({withdrawn} from what an accepted decision withdrew)"
                        )
                    } else {
                        String::new()
                    }
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
