//! A check that could not run: no result, which says nothing about whether what it checks works.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_blocked_verifications`), with its words and severity.

use super::common::{name_of, text};
use super::failing_verifications::checked;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use schema::names;

/// The blocked-verifications check.
#[derive(Debug)]
pub(crate) struct BlockedVerifications;

impl Check for BlockedVerifications {
    fn name(&self) -> &'static str {
        "blocked_verifications"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::BlockedVerification]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let mut found = Vec::new();
        for ver in live_records(view, views, names::record::VERIFICATION)? {
            if text(&ver.properties, "status").unwrap_or("planned") != "blocked" {
                continue;
            }
            let name = name_of(&ver);
            let (affected, what) = checked(view, &ver.id)?;
            let last_run = text(&ver.properties, "last_run_at").filter(|s| !s.is_empty());
            let when = match last_run {
                Some(t) => format!(" when it was last tried, at {t}"),
                None => String::new(),
            };
            let has_findings =
                text(&ver.properties, "findings").is_some_and(|f| !f.trim().is_empty());
            let why = if has_findings {
                "Its recorded findings say what stopped it."
            } else {
                "Nothing recorded says what stopped it: set_verification_status with `findings` is where that goes."
            };
            found.push(Finding::new(
                FindingName::BlockedVerification,
                Scope::Capability,
                0.65,
                match last_run {
                    Some(t) => format!("“{name}” could not run (last tried {t})"),
                    None => format!("“{name}” could not run"),
                },
                format!(
                    "The check “{name}” could not run{when}, so it says nothing about whether {what} works: not that \
                     it works, and not that it fails. {why} Make it runnable and run it again, then record what the \
                     run found."
                ),
                affected,
                2,
                format!(
                    "Verification '{}' has status=blocked{}. A blocked check is the absence of a result, not a \
                     failing one: no claim about the checked part is made here.",
                    ver.id,
                    match last_run {
                        Some(t) => format!(", last_run_at={t}"),
                        None => ", no last_run_at recorded".to_string(),
                    }
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
