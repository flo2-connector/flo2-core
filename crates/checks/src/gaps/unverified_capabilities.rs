//! A capability nothing proves works: no passing check verifies it. Asked only once checks exist; a withdrawn
//! capability, or one still planned with nothing built for it, is left alone. Where a component it is allocated to
//! has a passing check, the capability is verified one hop away: those are gathered into one gentler finding per
//! component instead.
//!
//! A check or a file an accepted decision has withdrawn proves and builds nothing (the owner's word of 2026-12-23).
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_unverified_capabilities`) and `verify.rs`
//! (`has_passing_verification`), with their words and severities.

use schema::names;
use std::collections::BTreeMap;

use super::common::{into, name_of, text};
use super::stands::{Stands, that_stands};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::not_there;
use crate::shared::{SharedResult, live_records};

/// The unverified-capabilities check.
#[derive(Debug)]
pub(crate) struct UnverifiedCapabilities;

impl Check for UnverifiedCapabilities {
    fn name(&self) -> &'static str {
        "unverified_capabilities"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[
            FindingName::UnverifiedCapability,
            FindingName::ComponentGranularityVerification,
        ]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[SharedResult::Population]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let pop = reading.shared.population(view, views)?;
        if pop.verifications == 0 {
            return Ok(Ran::DidNotLook(not_there::NO_VERIFICATION));
        }
        let stands = Stands::of(view, Some(views));
        let mut found = Vec::new();
        let mut riding: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for cap in live_records(view, views, names::record::CAPABILITY)? {
            let mut withdrawn = Vec::new();
            if stands.is_checked_but_for(&cap.id, &mut withdrawn)? {
                continue;
            }
            let not_started = text(&cap.properties, "status") == Some("planned");
            if not_started
                && stands
                    .far_ends(&cap.id, names::link::REALIZES)?
                    .stand
                    .is_empty()
            {
                continue;
            }
            let mut carrier = None;
            for part in stands.near_ends(&cap.id, names::link::ALLOCATED_TO)?.stand {
                if stands.is_checked(&part)? {
                    carrier = Some(part);
                    break;
                }
            }
            if let Some(component) = carrier {
                riding.entry(component).or_default().push(cap.id.clone());
                continue;
            }
            let name = name_of(&cap);
            let attached = into(view, &cap.id, names::link::VERIFIES)?.len();
            let evidence = if attached == 0 {
                format!(
                    "Capability '{}' has 0 incoming VERIFIES; project has {} verification(s).",
                    cap.id, pop.verifications
                )
            } else {
                format!(
                    "Capability '{}' has {attached} incoming VERIFIES, none of them passing{}; a check that has \
                     not passed is not proof.{}",
                    cap.id,
                    that_stands(withdrawn.len()),
                    stands.failed_since(&cap.id)?
                )
            };
            found.push(Finding::new(
                FindingName::UnverifiedCapability,
                Scope::Capability,
                0.55,
                format!("Nothing verifies “{name}”"),
                format!("“{name}” has no verification proving it works — how will you confirm it?"),
                vec![cap.id.clone()],
                2,
                evidence,
            ));
        }
        for (component, mut caps) in riding {
            caps.sort();
            let count = caps.len();
            let cmp_name = view
                .record(names::record::COMPONENT, &component)?
                .map_or_else(|| component.clone(), |c| name_of(&c));
            let listed = caps.join(", ");
            let mut affected = vec![component.clone()];
            affected.extend(caps);
            found.push(Finding::new(
                FindingName::ComponentGranularityVerification,
                Scope::Component,
                0.35,
                format!(
                    "{count} capability(ies) verified only at component granularity via “{cmp_name}”"
                ),
                format!(
                    "“{cmp_name}”'s passing check is the only verification these capabilities have: {listed}. \
                     That is a real check, one hop away — deepen with per-capability verifications where the \
                     behaviour deserves its own proof, or accept component granularity here once."
                ),
                affected,
                2,
                format!(
                    "Component '{component}' has a passing VERIFIES; {count} capability(ies) allocated to it have \
                     0 VERIFIES edges of their own."
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
