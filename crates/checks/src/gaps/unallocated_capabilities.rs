//! A capability no part provides: allocated to no component and in no flow. Asked only once components or flows
//! exist.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_unallocated_capabilities`), with its words and severity.
//!
//! What "no part provides it" means is [`provided_by_no_part`], and whether the check asks at all is
//! [`asks_on`], each said here once. The check asks them over the whole design; the reading after a write asks them
//! of the few functions the write made or took a part from (`reports/functions.rs`), so the finding and the field a
//! write's reply holds read them the same way. The id of the finding for one function is [`finding_for`], for the
//! same reason: an acknowledgement is found by it.

use schema::names;

use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope, finding_id};
use crate::names::FindingName;
use crate::not_there;
use crate::shared::{SharedResult, live_records};

use super::common::name_of;
use super::stands::{Stands, that_stands};

/// The record types whose presence makes the check ask: a design that holds a component or a flow.
pub(crate) const PARTS: [&str; 2] = [names::record::COMPONENT, names::record::FLOW];

/// The link types that say a part provides a function: allocated to a component, or a step of a flow.
pub(crate) const PROVIDED_BY: [&str; 2] = [names::link::ALLOCATED_TO, names::link::PART_OF_FLOW];

/// Whether no part provides a function: no ALLOCATED_TO link and no PART_OF_FLOW link runs out of it to a part that
/// stands. At most two narrow asks, each stopped at the first such part, and of a part only whether an accepted
/// decision has withdrawn it: a withdrawn part provides nothing (the owner's word of 2026-12-23), where reflow2's
/// check reads the links and nothing of what they end at.
///
/// When none does, the parts that did and were withdrawn are in `withdrawn`.
pub(crate) fn provided_by_no_part(
    stands: Stands<'_>,
    capability_id: &str,
    withdrawn: &mut Vec<String>,
) -> Result<bool, ChecksError> {
    let mut gone = Vec::new();
    for link_type in PROVIDED_BY {
        for link in stands.view().links_out(capability_id, Some(link_type))? {
            let part = link?.to;
            if !stands.is_withdrawn(&part)? {
                return Ok(false);
            }
            gone.push(part);
        }
    }
    withdrawn.append(&mut gone);
    Ok(true)
}

/// Whether the check asks on a design that holds `components` components and `flows` flows: once either is held.
pub(crate) fn asks_on(components: u64, flows: u64) -> bool {
    components > 0 || flows > 0
}

/// Whether the design holds a component or a flow that stands, which is [`asks_on`] read without a count: of each of
/// the two types the records are read up to the first that no accepted decision has withdrawn, which is the first
/// under its type wherever that one stands.
pub(crate) fn holds_a_part(stands: Stands<'_>) -> Result<bool, ChecksError> {
    for record_type in PARTS {
        for part in stands.view().records_of_type(record_type)? {
            if !stands.is_withdrawn(&part?.id)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// The id of the finding this check raises for one function. The finding is about that function alone, so its id is
/// made from the one id, by the function that makes every finding's id.
pub(crate) fn finding_for(capability_id: &str) -> String {
    finding_id(
        FindingName::UnallocatedCapability,
        &[capability_id.to_string()],
    )
}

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
        if !asks_on(pop.components, pop.flows) {
            return Ok(Ran::DidNotLook(not_there::NO_COMPONENT_OR_FLOW));
        }
        let stands = Stands::of(view, Some(views));
        let mut found = Vec::new();
        for cap in live_records(view, views, names::record::CAPABILITY)? {
            let mut withdrawn = Vec::new();
            if !provided_by_no_part(stands, &cap.id, &mut withdrawn)? {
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
                    "Capability '{}' has 0 outgoing ALLOCATED_TO and 0 PART_OF_FLOW{}; project has {} component(s) and {} flow(s).",
                    cap.id,
                    that_stands(withdrawn.len()),
                    pop.components,
                    pop.flows
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
