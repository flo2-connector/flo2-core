//! A single point of failure: a part whose loss splits the network of the design's parts into more groups of two
//! or more than it has. Measured on that network alone, so intent neither joins parts nor counts as one; a file is a
//! member but never named, its part is. A contract every part reads or links against (an Interface whose medium is
//! `library` or `data`), and a part that provides only such contracts, are left alone: a second copy of a library
//! survives nothing.
//!
//! Drawn from reflow2 0.105.0's `heal.rs` (`detect_structural_defects`, its single-point rule) and `structure.rs`
//! (`operational_network`, `is_foundation_medium`, `interface_is_foundation`, `couples_only_as_a_library`,
//! `is_single_point_of_failure_in`), with its words.
//!
//! After them come the points of failure of the design's reasoning: a record that every line of a claim rests on, though
//! the claim seems to have several ([`crate::reasoning`]).

use graph::Reader;
use kinds::common::definitions::{OPERATING_TYPES, part_network_definition};
use schema::names;
use views::Network;

use super::structure::{cut_records, groups_of_two_or_more};
use super::{Category, Defect, DefectCheck, Severity};
use crate::check::{ChecksError, Reading};
use crate::gaps::common::text;
use crate::gaps::stands::Stands;
use crate::reasoning::Reasoning;

/// The single-point-of-failure check.
#[derive(Debug)]
pub(crate) struct SinglePointOfFailure;

impl DefectCheck for SinglePointOfFailure {
    fn name(&self) -> &'static str {
        "single_point_of_failure"
    }

    fn category(&self) -> Category {
        Category::SinglePointOfFailure
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Vec<Defect>, ChecksError> {
        let view = reading.view;
        // Worked out on each run and not kept (the owner's choice of 2026-12-13).
        let parts = Network::build(view, &part_network_definition())?;
        // A part, a contract or a file that an accepted decision withdrew joins nothing, and is no other way round (the
        // owner's word of 2026-12-23).
        let stands = Stands::of(view, Some(reading.views));
        let mut gone = Vec::with_capacity(parts.len());
        for id in parts.ids() {
            gone.push(stands.is_withdrawn(id)?);
        }
        let baseline = groups_of_two_or_more(&parts, &gone, None);
        let mut found = Vec::new();
        for cut in cut_records(&parts, &gone) {
            let record_type = parts.record_type(cut);
            if !OPERATING_TYPES.contains(&record_type) {
                continue;
            }
            let id = parts.id(cut);
            if record_type == names::record::INTERFACE && is_a_foundation(view, id)? {
                continue;
            }
            if couples_only_as_a_library(stands, id)? {
                continue;
            }
            if groups_of_two_or_more(&parts, &gone, Some(cut)) > baseline {
                found.push(Defect::new(
                    Category::SinglePointOfFailure,
                    Severity::Warning,
                    format!(
                        "every path between subsystems routes through '{id}' — a single point of failure"
                    ),
                    Some("add_redundancy"),
                    None,
                    vec![id.to_string()],
                ));
            }
        }
        found.extend(Reasoning::of_the_design(view, Some(reading.views))?.single_points()?);
        Ok(found)
    }
}

/// Whether a medium is one read or linked against rather than called at run time (reflow2's
/// `is_foundation_medium`).
pub(super) fn is_a_foundation_medium(medium: &str) -> bool {
    medium == "library" || medium == "data"
}

/// Whether the id names an Interface whose medium is `library` or `data`.
pub(super) fn is_a_foundation(view: &dyn Reader, id: &str) -> Result<bool, ChecksError> {
    Ok(view
        .record(names::record::INTERFACE, id)?
        .is_some_and(|i| text(&i.properties, "medium").is_some_and(is_a_foundation_medium)))
}

/// Whether the record provides contracts that stand, and each of them is a foundation.
fn couples_only_as_a_library(stands: Stands<'_>, id: &str) -> Result<bool, ChecksError> {
    let provided = stands.near_ends(id, names::link::PROVIDES)?.stand;
    if provided.is_empty() {
        return Ok(false);
    }
    for contract in provided {
        if !is_a_foundation(stands.view(), &contract)? {
            return Ok(false);
        }
    }
    Ok(true)
}
