//! A capability nothing asked for: it satisfies no requirement. Asked only once requirements exist; a withdrawn
//! capability, or one under an open deferral, is left alone. One inferred from a running system ranks higher than
//! one written down: it is a feature in production that no stated need justifies.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_unmotivated_capabilities`), with its words and severities.

use graph::Reader;
use schema::names;

use super::common::{deferred_subjects, name_of, text};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};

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
            if views.is_withdrawn(view, &cap.id)? || deferred.contains(&cap.id) {
                continue;
            }
            if view
                .links_out(&cap.id, Some(names::link::SATISFIES))?
                .next()
                .transpose()?
                .is_some()
            {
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
