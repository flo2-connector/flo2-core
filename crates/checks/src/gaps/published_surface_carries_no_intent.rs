//! Published boundaries with no published requirement: what the design offers a consumer is structure, and nothing
//! about what any of it is FOR. One finding for the whole design.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_published_surface_carries_no_intent`), with its severity and
//! most of its words. reflow2's explain the finding through what its `export_surface` hands a consumer that mirrors
//! the design, with a measurement of such a mirror, and say to mark a requirement with `set_requirement_designation`;
//! flo2-core keeps neither tool, so those sentences are left out and a requirement is marked with `create_node` (the
//! owner's word of 2026-12-12; interface 10, rule 7 and section 8).

use super::common::text;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use schema::names;

/// The published-surface check.
#[derive(Debug)]
pub(crate) struct PublishedSurfaceCarriesNoIntent;

impl Check for PublishedSurfaceCarriesNoIntent {
    fn name(&self) -> &'static str {
        "published_surface_carries_no_intent"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::PublishedSurfaceCarriesNoIntent]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let published_boundaries: Vec<String> =
            live_records(view, views, names::record::INTERFACE)?
                .into_iter()
                .filter(|n| {
                    matches!(
                        text(&n.properties, "designation"),
                        Some("published" | "both")
                    )
                })
                .map(|n| n.id)
                .collect();
        if published_boundaries.is_empty() {
            return Ok(Ran::Findings(Vec::new()));
        }
        let requirements = live_records(view, views, names::record::REQUIREMENT)?;
        if requirements
            .iter()
            .any(|n| text(&n.properties, "designation") == Some("published"))
        {
            return Ok(Ran::Findings(Vec::new()));
        }
        let boundary_count = published_boundaries.len();
        Ok(Ran::Findings(vec![Finding::new(
            FindingName::PublishedSurfaceCarriesNoIntent,
            Scope::Project,
            0.45,
            format!(
                "{boundary_count} published boundary(ies) and not one published requirement — a consumer of this \
                 design gets contracts with no reasoning"
            ),
            format!(
                "This design publishes {boundary_count} boundary(ies) and 0 of its {} requirement(s), so what it \
                 offers a consumer is structure: what the parts are and what they expose, and nothing about what \
                 any of it is FOR. Mark the promises a consumer is entitled to rely on with `create_node` (type \
                 `Requirement`, its id, `designation: published`) — the behavioural commitments an ICD states in \
                 prose and no structural export can carry. ONE is enough to answer this; which ones is your \
                 judgement and nobody else's.",
                requirements.len()
            ),
            published_boundaries,
            1,
            format!(
                "{} live Requirement(s), 0 with `designation: published`, against {boundary_count} published or \
                 both-designated Interface(s).",
                requirements.len()
            ),
        )]))
    }
}
