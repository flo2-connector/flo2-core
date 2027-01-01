//! A capability nothing asked for: it satisfies no requirement that is still wanted. Asked only once requirements
//! exist; a withdrawn capability, or one under an open deferral, is left alone. One inferred from a running system
//! ranks higher than one written down: it is a feature in production that no stated need justifies.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_unmotivated_capabilities`), with its words and severities.
//!
//! What "no requirement behind it" means is [`satisfies_nothing`], said here once. The check asks it of every
//! function in a run; the reading after a write asks it of the few functions the write changed something of
//! (`reports/functions.rs`), so the finding and the line a write's reply holds read that the same way. The id of
//! the finding for one function is [`finding_for`], for the same reason: an acknowledgement is found by it.

use schema::names;

use super::common::{deferred_subjects, name_of, text};
use super::stands::{Stands, that_stands_of};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope, finding_id};
use crate::names::FindingName;
use crate::not_there;
use crate::shared::{SharedResult, live_records};

/// Whether no requirement is behind a function: no SATISFIES link runs out of it to one that is wanted. A requirement
/// that was withdrawn or dropped asks for nothing (the owner's word of 2026-12-23), where reflow2's check reads the link
/// and nothing of what it ends at. It stops at the first that is wanted.
pub(crate) fn satisfies_nothing(
    stands: Stands<'_>,
    capability_id: &str,
) -> Result<bool, ChecksError> {
    for l in stands
        .view()
        .links_out(capability_id, Some(names::link::SATISFIES))?
    {
        if stands.not_wanted(&l?.to)?.is_none() {
            return Ok(false);
        }
    }
    Ok(true)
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
            return Ok(Ran::DidNotLook(not_there::NO_REQUIREMENT));
        }
        let stands = Stands::of(view, Some(views));
        let deferred = deferred_subjects(stands)?;
        let mut found = Vec::new();
        for cap in live_records(view, views, names::record::CAPABILITY)? {
            if views.is_withdrawn(&cap.id)? || deferred.contains(&cap.id) {
                continue;
            }
            if !satisfies_nothing(stands, &cap.id)? {
                continue;
            }
            let unwanted = stands.near_ends(&cap.id, names::link::SATISFIES)?;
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
                    "Capability '{}' (provenance={}) has 0 outgoing SATISFIES{}; project has {} requirement(s).",
                    cap.id,
                    if inferred { "inferred" } else { "authored" },
                    that_stands_of(&unwanted),
                    pop.requirements
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
