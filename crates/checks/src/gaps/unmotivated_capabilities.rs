//! A capability nothing asked for: it satisfies no requirement. Asked only once requirements exist; a withdrawn
//! capability, or one under an open deferral, is left alone. One inferred from a running system ranks higher than
//! one written down: it is a feature in production that no stated need justifies.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_unmotivated_capabilities`), with its words and severities.
//!
//! What "no requirement behind it" means is [`satisfies_nothing`], said here once. The check asks it of every
//! function in a run; the reading after a write asks it of the few functions the write changed something of
//! (`reports/functions.rs`), so the finding and the line a write's reply holds read that the same way. The id of
//! the finding for one function is [`finding_for`], for the same reason: an acknowledgement is found by it.

use graph::Reader;
use schema::names;

use super::common::{deferred_subjects, name_of, text};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope, finding_id};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};

/// Whether no requirement is behind a function: no SATISFIES link runs out of it. One narrow ask, stopped at the
/// first link. It reads the link and nothing of what the link ends at, as reflow2's check does.
pub(crate) fn satisfies_nothing(
    view: &dyn Reader,
    capability_id: &str,
) -> Result<bool, ChecksError> {
    Ok(view
        .links_out(capability_id, Some(names::link::SATISFIES))?
        .next()
        .transpose()?
        .is_none())
}

/// The id of the finding this check raises for one function. The finding is about that function alone, so its id is
/// made from the one id, by the function that makes every finding's id.
pub(crate) fn finding_for(capability_id: &str) -> String {
    finding_id(
        FindingName::UnmotivatedCapability,
        &[capability_id.to_string()],
    )
}

/// The unmotivated-capabilities check.
#[derive(Debug)]
pub(crate) struct UnmotivatedCapabilities;

impl Check for UnmotivatedCapabilities {
    fn name(&self) -> &'static str {
        "unmotivated_capabilities"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::UnmotivatedCapability]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[SharedResult::Population]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let pop = reading.shared.population(view, views)?;
        if pop.requirements == 0 {
            return Ok(Ran::Findings(Vec::new()));
        }
        let deferred = deferred_subjects(view)?;
        let mut found = Vec::new();
        for cap in live_records(view, views, names::record::CAPABILITY)? {
            if views.is_withdrawn(&cap.id)? || deferred.contains(&cap.id) {
                continue;
            }
            if !satisfies_nothing(view, &cap.id)? {
                continue;
            }
            let name = name_of(&cap);
            let inferred = text(&cap.properties, "provenance") == Some("inferred");
            found.push(Finding::new(
                FindingName::UnmotivatedCapability,
                Scope::Capability,
                if inferred { 0.70 } else { 0.55 },
                format!("Nothing asked for capability “{name}”"),
                if inferred {
                    format!(
                        "“{name}” is built and running, but no requirement justifies it — is there a need nobody wrote down, or is this dead code?"
                    )
                } else {
                    format!(
                        "“{name}” satisfies no requirement — what need does it serve, or should it go?"
                    )
                },
                vec![cap.id.clone()],
                2,
                format!(
                    "Capability '{}' (provenance={}) has 0 outgoing SATISFIES; project has {} requirement(s).",
                    cap.id,
                    if inferred { "inferred" } else { "authored" },
                    pop.requirements
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
