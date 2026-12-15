//! A capability no part provides: allocated to no component and in no flow. Asked only once components or flows
//! exist.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_unallocated_capabilities`), with its words and severity.

use super::common::{name_of, out_of};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use schema::names;

/// The unallocated-capabilities check.
#[derive(Debug)]
pub(crate) struct UnallocatedCapabilities;

impl Check for UnallocatedCapabilities {
    fn name(&self) -> &'static str {
        "unallocated_capabilities"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::UnallocatedCapability]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[SharedResult::Population]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let pop = reading.shared.population(view, views)?;
        if pop.components == 0 && pop.flows == 0 {
            return Ok(Ran::Findings(Vec::new()));
        }
        let mut found = Vec::new();
        for cap in live_records(view, views, names::record::CAPABILITY)? {
            if !out_of(view, &cap.id, names::link::ALLOCATED_TO)?.is_empty()
                || !out_of(view, &cap.id, names::link::PART_OF_FLOW)?.is_empty()
            {
                continue;
            }
            let name = name_of(&cap);
            found.push(Finding::new(
                FindingName::UnallocatedCapability,
                Scope::Capability,
                0.50,
                format!("Capability “{name}” isn't assigned to any part"),
                format!(
                    "“{name}” isn't allocated to a component that will provide it — which part owns it?"
                ),
                vec![cap.id.clone()],
                2,
                format!(
                    "Capability '{}' has 0 outgoing ALLOCATED_TO and 0 PART_OF_FLOW; project has {} component(s) and {} flow(s).",
                    cap.id, pop.components, pop.flows
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
