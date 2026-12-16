//! A check that was failing when it last ran: reality contradicting the design, as of that run.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_failing_verifications`), with its words and severity.

use super::common::{name_of, out_of, record_by_id, text};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use schema::names;

/// The failing-verifications check.
#[derive(Debug)]
pub(crate) struct FailingVerifications;

/// A check's own id with the ids of what it verifies, sorted, and what it verifies in words.
pub(super) fn checked(
    view: &dyn graph::Reader,
    id: &str,
) -> Result<(Vec<String>, String), ChecksError> {
    let mut affected = vec![id.to_string()];
    let mut names = Vec::new();
    for l in out_of(view, id, names::link::VERIFIES)? {
        if let Some(r) = record_by_id(view, &l.to)? {
            names.push(name_of(&r));
        }
        affected.push(l.to);
    }
    affected.sort();
    let what = if names.is_empty() {
        "what it checks".to_string()
    } else {
        names.sort();
        format!("“{}”", names.join("”, “"))
    };
    Ok((affected, what))
}

impl Check for FailingVerifications {
    fn name(&self) -> &'static str {
        "failing_verifications"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::FailingVerification]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let mut found = Vec::new();
        for ver in live_records(view, views, names::record::VERIFICATION)? {
            if text(&ver.properties, "status").unwrap_or("planned") != "failing" {
                continue;
            }
            let name = name_of(&ver);
            let (affected, what) = checked(view, &ver.id)?;
            let last_run = text(&ver.properties, "last_run_at").filter(|s| !s.is_empty());
            let when = match last_run {
                Some(t) => format!(" when it last ran, at {t}"),
                None => ", though it records no run — the status was set, not measured".to_string(),
            };
            let recency = match last_run {
                Some(t) => format!("last_run_at={t}"),
                None => "no last_run_at recorded".to_string(),
            };
            found.push(Finding::new(
                FindingName::FailingVerification,
                Scope::Capability,
                0.8,
                match last_run {
                    Some(t) => format!("“{name}” is failing (last run {t})"),
                    None => format!("“{name}” is failing (never run)"),
                },
                format!(
                    "The check “{name}” was failing{when}, so {what} did not work as designed then. Re-run it \
                     before treating that as current — a status is a measurement at an instant, not a standing \
                     property — then fix the build or fix the design."
                ),
                affected,
                2,
                format!(
                    "Verification '{}' has status=failing, {recency}. A failing check is reality contradicting the \
                     design rather than absence of a check — but only as of that run; if code has landed since, the \
                     gap may be stale rather than real.",
                    ver.id
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
