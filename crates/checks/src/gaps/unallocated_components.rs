//! Parts that hold no function: leaf components no capability is allocated to, one finding for them all. A
//! component that holds other components is allocated through them; one under an open deferral is left alone, and
//! one parked by an accepted ruling is counted apart. Asked only once components and capabilities both exist.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_unallocated_components`), with its words and severity, except
//! one sentence: reflow2's points to `propose_allocation` and `evaluate_allocation`, which flo2-core does not keep,
//! and is left out (interface 10, rule 7 and section 8).

use schema::names;

use super::common::{component_label, deferred_subjects, is_parked};
use super::stands::{Stands, that_stands};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::not_there;
use crate::shared::{SharedResult, live_records};

/// The unallocated-components check.
#[derive(Debug)]
pub(crate) struct UnallocatedComponents;

impl Check for UnallocatedComponents {
    fn name(&self) -> &'static str {
        "unallocated_components"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::UnallocatedComponent]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[SharedResult::Population]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let pop = reading.shared.population(view, views)?;
        if pop.components == 0 {
            return Ok(Ran::DidNotLook(not_there::NO_COMPONENT));
        }
        if pop.capabilities == 0 {
            return Ok(Ran::DidNotLook(not_there::NO_CAPABILITY));
        }
        let mut unallocated: Vec<String> = Vec::new();
        let mut leaves = 0usize;
        let stands = Stands::of(view, Some(views));
        let deferred = deferred_subjects(stands)?;
        let mut parked = 0usize;
        let mut any_allocation = false;
        let mut withdrawn = 0usize;
        for cmp in live_records(view, views, names::record::COMPONENT)? {
            let mut has_child_component = false;
            for child in stands.near_ends(&cmp.id, names::link::CONTAINS)?.stand {
                if view.record(names::record::COMPONENT, &child)?.is_some() {
                    has_child_component = true;
                    break;
                }
            }
            let functions = stands.far_ends(&cmp.id, names::link::ALLOCATED_TO)?;
            let allocated = !functions.stand.is_empty();
            if has_child_component {
                any_allocation |= allocated;
                continue;
            }
            leaves += 1;
            if allocated {
                any_allocation = true;
                continue;
            }
            if deferred.contains(&cmp.id) {
                continue;
            }
            if is_parked(view, &cmp.id)? {
                parked += 1;
                continue;
            }
            withdrawn += functions.withdrawn.len();
            unallocated.push(cmp.id.clone());
        }
        if unallocated.is_empty() {
            return Ok(Ran::found_none());
        }
        unallocated.sort();
        let n = unallocated.len();
        let never_started = !any_allocation;
        let sample = unallocated
            .iter()
            .take(5)
            .map(|id| component_label(view, id))
            .collect::<Vec<_>>()
            .join(", ");
        let and_more = if n > 5 {
            format!(", and {} more", n - 5)
        } else {
            String::new()
        };
        let title = if never_started {
            format!(
                "Nothing in this design is allocated to anything — the allocation step looks undone ({n} parts)"
            )
        } else {
            format!("{n} of {leaves} parts hold no function — “{sample}”{and_more}")
        };
        let description = format!(
            "{n} leaf component(s) have no capability allocated to them, so the design says \
             these parts exist but not what any of them is FOR. {}ASK WHAT THIS SYSTEM IS FOR \
             BEFORE ALLOCATING: the quality attribute it is built for decides which grouping \
             is right, and they disagree — performance wants least chatter across boundaries, \
             reliability wants no single part everything depends on and may deliberately put \
             the same function in two places, maintainability wants what changes together to \
             live together, security wants boundaries following trust rather than coupling. \
             Allocating without asking silently picks performance. Then allocate what the \
             answer implies, or acknowledge this once if these boxes are namespaces rather \
             than functional parts.",
            if never_started {
                "Nothing in this design is allocated at all, which usually means the step was \
                 deferred and never picked back up. "
            } else {
                ""
            }
        );
        let evidence = format!(
            "{n} of {leaves} leaf Component(s) carry 0 incoming ALLOCATED_TO{} ({} total \
             component(s), {} capability(ies)). Parents are excluded: a component holding \
             child components is allocated through them.{} Sample: {}.",
            that_stands(withdrawn),
            pop.components,
            pop.capabilities,
            if parked > 0 {
                format!(
                    " A further {parked} empty leaf/leaves are PARKED by an accepted ruling \
                     and are not counted above — reported here so a design whose empty parts \
                     were ruled deliberate cannot be mistaken for one that has none."
                )
            } else {
                String::new()
            },
            unallocated
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        );
        Ok(Ran::Findings(vec![Finding::new(
            FindingName::UnallocatedComponent,
            Scope::Component,
            0.45,
            title,
            description,
            unallocated,
            2,
            evidence,
        )]))
    }
}
