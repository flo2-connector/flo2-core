//! A requirement nothing delivers: no live capability satisfies it. Asked only once capabilities exist to satisfy
//! one; a requirement dropped or met, parked by an accepted ruling, concluded by a step of reasoning, or that is
//! itself a statement of a line of reasoning, is left alone. A deferred one is still asked, about whether it is still
//! deferred.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_unsatisfied_requirements`), with its words and severities.

use graph::Reader;
use schema::names;

use super::common::{is_concluded, is_parked, name_of, priority_bump, text};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, is_a_statement, live_records};

/// The unsatisfied-requirements check.
#[derive(Debug)]
pub(crate) struct UnsatisfiedRequirements;

impl Check for UnsatisfiedRequirements {
    fn name(&self) -> &'static str {
        "unsatisfied_requirements"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::UnsatisfiedRequirement]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[SharedResult::Population]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let pop = reading.shared.population(view, views)?;
        if pop.capabilities == 0 {
            return Ok(Ran::Findings(Vec::new()));
        }
        let mut found = Vec::new();
        for req in live_records(view, views, names::record::REQUIREMENT)? {
            let status = text(&req.properties, "status").unwrap_or("proposed");
            if status == "dropped" || status == "met" {
                continue;
            }
            if is_parked(view, &req.id)?
                || is_concluded(view, &req.id)?
                || is_a_statement(&req.properties)
            {
                continue;
            }
            let mut live_satisfiers = 0usize;
            for l in view.links_in(&req.id, Some(names::link::SATISFIES))? {
                if !views.is_withdrawn(view, &l?.from)? {
                    live_satisfiers += 1;
                }
            }
            if live_satisfiers > 0 {
                continue;
            }
            let name = name_of(&req);
            let priority = text(&req.properties, "priority").unwrap_or("medium");
            let (severity, title, description) = if status == "deferred" {
                (
                    (0.25 + priority_bump(priority) / 2.0).min(1.0),
                    format!("Requirement “{name}” is parked — is it still?"),
                    format!(
                        "The requirement “{name}” is DEFERRED and nothing delivers it. \
                         That is consistent rather than contradictory — the parking is why \
                         nothing satisfies it. The open question is whether the parking still \
                         holds: is it still deferred, or is it time to schedule it?"
                    ),
                )
            } else {
                (
                    (0.5 + priority_bump(priority)).min(1.0),
                    format!("Nothing satisfies requirement “{name}”"),
                    format!(
                        "The requirement “{name}” has no capability delivering it — is it covered, deferred, or dropped?"
                    ),
                )
            };
            found.push(Finding::new(
                FindingName::UnsatisfiedRequirement,
                Scope::Project,
                severity,
                title,
                description,
                vec![req.id.clone()],
                if priority == "critical" { 3 } else { 2 },
                format!(
                    "Requirement '{}' (status={status}, priority={priority}) has 0 incoming \
                     SATISFIES; project has {} capability(ies).",
                    req.id, pop.capabilities
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
