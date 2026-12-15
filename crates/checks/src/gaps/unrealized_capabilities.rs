//! A capability nothing builds: no file realizes it, none realizes a component it is allocated to, and no
//! component it is allocated to says it is built. Asked only once files exist; a withdrawn capability is left alone.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_unrealized_capabilities`, `realized_via_component`,
//! `owner_claims_built`), with its words and severity.

use graph::Reader;
use schema::names;

use super::common::{into, name_of, out_of, text};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};

/// The unrealized-capabilities check.
#[derive(Debug)]
pub(crate) struct UnrealizedCapabilities;

impl Check for UnrealizedCapabilities {
    fn name(&self) -> &'static str {
        "unrealized_capabilities"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::UnrealizedCapability]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[SharedResult::Population]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let pop = reading.shared.population(view, views)?;
        if pop.artifacts == 0 {
            return Ok(Ran::Findings(Vec::new()));
        }
        let mut found = Vec::new();
        for cap in live_records(view, views, names::record::CAPABILITY)? {
            if views.is_withdrawn(view, &cap.id)? {
                continue;
            }
            if !into(view, &cap.id, names::link::REALIZES)?.is_empty()
                || built_through_a_component(view, &cap.id)?
            {
                continue;
            }
            let name = name_of(&cap);
            found.push(Finding::new(
                FindingName::UnrealizedCapability,
                Scope::Capability,
                0.45,
                format!("Nothing builds capability “{name}”"),
                format!("“{name}” has no artifact realizing it — what actually gets built for it?"),
                vec![cap.id.clone()],
                2,
                format!(
                    "Capability '{}' has 0 incoming REALIZES, and no artifact realizes any component it is allocated to; project has {} artifact(s).",
                    cap.id, pop.artifacts
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}

/// Whether a file realizes a component the capability is allocated to (reflow2's `realized_via_component`), or such
/// a component says it is built, `realized` or `verified` (`owner_claims_built`).
fn built_through_a_component(view: &graph::View, cap: &str) -> Result<bool, ChecksError> {
    let allocations = out_of(view, cap, names::link::ALLOCATED_TO)?;
    for a in &allocations {
        if !into(view, &a.to, names::link::REALIZES)?.is_empty() {
            return Ok(true);
        }
    }
    for a in &allocations {
        if let Some(c) = view.record(names::record::COMPONENT, &a.to)?
            && matches!(text(&c.properties, "status"), Some("realized" | "verified"))
        {
            return Ok(true);
        }
    }
    Ok(false)
}
