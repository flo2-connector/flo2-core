//! A split nobody checked: a requirement decomposed into children, with nothing on record saying the children
//! cover it. One finding for each parent, more severe when it already reports delivered through them.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_decomposition_coverage`), with its words and severities.
//! Whether the parent is delivered is read through its satisfying and decomposing links only (`delivery`;
//! detailed design 7, choice C1, a named difference).

use super::common::name_of;
use super::delivery::Deliveries;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use schema::names;

/// The decomposition-coverage check.
#[derive(Debug)]
pub(crate) struct DecompositionCoverage;

impl Check for DecompositionCoverage {
    fn name(&self) -> &'static str {
        "decomposition_coverage"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::DecompositionCoverage]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let deliveries = Deliveries::of(view, Some(views));
        let mut found = Vec::new();
        for parent in live_records(view, views, names::record::REQUIREMENT)? {
            // A piece that was withdrawn or dropped is not needed for the whole, so what the ones that stand leave
            // out is asked again: the finding's id is made of them.
            let pieces = deliveries.pieces(&parent.id)?;
            let children = pieces.stand;
            if children.is_empty() {
                continue;
            }
            let mut affected = vec![parent.id.clone()];
            affected.extend(children.iter().cloned());
            affected.sort();
            let n = children.len();
            let label = name_of(&parent);
            let delivered = deliveries.is_delivered(&parent.id)?;
            found.push(Finding::new(
                FindingName::DecompositionCoverage,
                Scope::Capability,
                if delivered { 0.70 } else { 0.50 },
                format!(
                    "'{label}' was split into {n} — nothing has checked that they cover it{}",
                    if delivered {
                        ", and it already reports delivered"
                    } else {
                        ""
                    }
                ),
                format!(
                    "'{label}' was split into {n} child requirement(s), and delivery rolls UP: it counts as delivered \
                     exactly when all {n} are.{} What did '{label}' hold that none of its children hold? Write the \
                     answer into the design — a child carrying what fell out — or acknowledge_gaps with the reason \
                     it was left out on purpose. A narrowing you intended and a drop nobody noticed look identical \
                     until one of them is written down.",
                    if delivered {
                        format!(
                            " It already reports DELIVERED on the strength of those {n}, so anything that fell \
                             between them is being counted as done."
                        )
                    } else {
                        String::new()
                    }
                ),
                affected,
                3,
                format!(
                    "Requirement carrying incoming DECOMPOSES edge(s), with no coverage answer on record: {} <- {}. \
                     Rolled-up delivery: {}.{}{}",
                    parent.id,
                    children.join(", "),
                    if delivered {
                        "delivered"
                    } else {
                        "not yet delivered"
                    },
                    if pieces.withdrawn.is_empty() {
                        String::new()
                    } else {
                        format!(
                            " An accepted decision withdrew the rest of the split, which the whole no longer needs: {}.",
                            pieces.withdrawn.join(", ")
                        )
                    },
                    if pieces.dropped.is_empty() {
                        String::new()
                    } else {
                        format!(
                            " Of the split, what was marked `dropped` is no longer needed for the whole: {}.",
                            pieces.dropped.join(", ")
                        )
                    }
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
