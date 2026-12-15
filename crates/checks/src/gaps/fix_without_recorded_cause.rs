//! Repairs joined to no cause: recorded defect fixes and test-failure fixes that nothing CAUSES, that CAUSE
//! nothing, and that INVALIDATE no finding; checksum acceptances wearing a fix label are named apart. One finding
//! for the whole design.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_fix_without_recorded_cause`), with its severity and most of its
//! words. reflow2's name "the `invalidates` tool", which flo2-core runs only as a `draw_edges` item, so the words
//! say so (interface 10, rule 7 and section 8).

use super::common::{into, is_parked, out_of, text};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use graph::Value;
use schema::names;

/// The fix-without-a-cause check.
#[derive(Debug)]
pub(crate) struct FixWithoutRecordedCause;

impl Check for FixWithoutRecordedCause {
    fn name(&self) -> &'static str {
        "fix_without_recorded_cause"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::FixWithoutRecordedCause]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let mut uncaused: Vec<String> = Vec::new();
        let mut mislabelled: Vec<String> = Vec::new();
        let mut total = 0usize;
        let mut parked = 0usize;
        for ev in live_records(view, views, names::record::CHANGE_EVENT)? {
            let change_type = text(&ev.properties, "change_type").unwrap_or("");
            if change_type != "defect_fix" && change_type != "test_failure_fix" {
                continue;
            }
            let is_acceptance = out_of(view, &ev.id, names::link::CHANGED)?.iter().any(|l| {
                l.properties
                    .get("accepted_baseline")
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
            });
            if !is_acceptance {
                total += 1;
            }
            if is_parked(view, &ev.id)? {
                parked += 1;
                continue;
            }
            let on_a_cause = !into(view, &ev.id, names::link::CAUSES)?.is_empty()
                || !out_of(view, &ev.id, names::link::CAUSES)?.is_empty();
            if on_a_cause {
                continue;
            }
            if !out_of(view, &ev.id, names::link::INVALIDATES)?.is_empty() {
                continue;
            }
            if is_acceptance {
                mislabelled.push(ev.id.clone());
            } else {
                uncaused.push(ev.id.clone());
            }
        }
        if uncaused.is_empty() && mislabelled.is_empty() {
            return Ok(Ran::Findings(Vec::new()));
        }
        uncaused.sort();
        mislabelled.sort();
        let n = uncaused.len();
        let a = mislabelled.len();
        let mislabel_title = if a > 0 {
            format!(", and {a} checksum acceptance(s) wear a fix label")
        } else {
            String::new()
        };
        let mislabel_note = if a > 0 {
            format!(
                " {a} of the affected ids are checksum ACCEPTANCES wearing a fix label — {} — minted while \
                 reconciling the design with the code, not repairs: relabel each with what the code movement was \
                 (`resync`, `refactor`, `documentation`) rather than invent a cause for it.",
                mislabelled.join(", ")
            )
        } else {
            String::new()
        };
        let mut affected = uncaused.clone();
        affected.extend(mislabelled.iter().cloned());
        let parked_note = if parked > 0 {
            format!(
                " A further {parked} fix(es) are PARKED by an accepted ruling and are not counted — the way to carry \
                 a backlog that predates the rule."
            )
        } else {
            String::new()
        };
        Ok(Ran::Findings(vec![Finding::new(
            FindingName::FixWithoutRecordedCause,
            Scope::Project,
            0.35,
            format!("{n} of {total} recorded fix(es) are joined to no cause{mislabel_title}"),
            format!(
                "The discipline stands: a repair records what it fixed, because the repair is recoverable from the \
                 diff and the cause is not, and a fix with no recorded cause is indistinguishable from a symptom \
                 fix. {n} change(s) recorded as a defect fix or a test-failure fix are joined to no cause: nothing \
                 CAUSES them, they CAUSE nothing, and they INVALIDATE no finding. TRIAGE, in this order. (1) A fix \
                 you or this session made: draw INVALIDATES from the fix to the finding it closed (a `draw_edges` \
                 item `invalidates`), or record the cause as a dated fact and draw CAUSES between them \
                 (`record_finding` with `caused_by`). (2) A checksum acceptance wearing a fix label — listed \
                 separately in the evidence — is a LABEL to correct, not a cause to invent: relabel it with what \
                 the code movement was (`resync`, `refactor`, `documentation`). (3) A backlog that predates the \
                 discipline is parked, forward-only: GOVERNED_BY with ruling=parks under ONE accepted Decision, \
                 after which it is counted rather than asked about. Nobody backfills a cause onto a historical fix; \
                 a cause reconstructed from a diff is the confident wrong answer the root-cause skill exists to \
                 stop. Acknowledging this finding records that the backlog was judged, not that the discipline was \
                 declined."
            ),
            affected,
            1,
            format!(
                "{n} of {total} recorded ChangeEvent(s) with change_type defect_fix or test_failure_fix sit on no \
                 CAUSES edge in either direction and carry no outgoing INVALIDATES.{parked_note}{mislabel_note} A \
                 CAUSES edge on an artifact the fix touched is deliberately not counted: it says something about \
                 that artifact's past, not about this repair."
            ),
        )]))
    }
}
