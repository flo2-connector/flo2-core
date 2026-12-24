//! A divergence recorded and never answered: a drift record that is not resolved.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_unresolved_drift`), with its words and severity, except where
//! they point to a tool: reflow2's `deploy_to` is run here as a `draw_edges` item, and its `reconcile_deployment` is
//! not kept, so the advice to run that one again is left out (interface 10, rule 7 and section 8). The advice to
//! run `reconcile_verification` again was left out the same way until build 5 step 13 served it, and is reflow2's
//! again.

use graph::Value;
use schema::names;

use super::common::{out_of, text};
use super::stands::{Apart, Stands};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};

/// The unresolved-drift check.
#[derive(Debug)]
pub(crate) struct UnresolvedDrift;

/// Whether a divergence asks nobody anything any more: an accepted decision withdrew it, or it is of records and none
/// of them stands (the owner's word of 2026-12-23).
pub(crate) fn is_of_nothing_wanted(stands: Stands<'_>, drift: &str) -> Result<bool, ChecksError> {
    let of = stands.near_ends(drift, names::link::DEPENDS_ON)?;
    Ok((of.stand.is_empty() && of != Apart::default()) || stands.is_withdrawn(drift)?)
}

impl Check for UnresolvedDrift {
    fn name(&self) -> &'static str {
        "unresolved_drift"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::UnresolvedDrift]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let stands = Stands::of(view, Some(views));
        let mut found = Vec::new();
        for ev in live_records(view, views, names::record::DRIFT_EVENT)? {
            if ev
                .properties
                .get("resolved")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                continue;
            }
            if is_of_nothing_wanted(stands, &ev.id)? {
                continue;
            }
            let mut affected = vec![ev.id.clone()];
            for l in out_of(view, &ev.id, names::link::DEPENDS_ON)? {
                affected.push(l.to);
            }
            affected.sort();
            let summary =
                text(&ev.properties, "summary").unwrap_or("reality diverged from the design");
            let drift_type = text(&ev.properties, "drift_type").unwrap_or("");
            let advice = if drift_type.starts_with("deployment_") {
                "the fielded state and the declaration disagree and nobody has said which is right. Fix the \
                 declaration (a `draw_edges` item `deploy_to` with the true status) or fix the deployment."
            } else if drift_type == "status_mismatch" {
                "the recorded outcome and the real run disagree. Set the status to what the run actually reported \
                 (set_verification_status), or fix the thing under test, then reconcile_verification again."
            } else {
                "the code moved and nobody has said what it means. Accept the new baseline with a disposition \
                 (design_holds or design_updated), or fix the build back."
            };
            found.push(Finding::new(
                FindingName::UnresolvedDrift,
                Scope::Capability,
                0.75,
                "A recorded divergence is waiting for its answer",
                format!("{summary} — {advice}"),
                affected,
                2,
                format!(
                    "DriftEvent '{}' has resolved=false; the divergence was observed and written down, and the \
                     second question is unanswered.",
                    ev.id
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
