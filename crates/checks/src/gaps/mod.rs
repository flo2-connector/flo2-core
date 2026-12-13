//! The gap checks (detailed design 7, choice C1): 48 of reflow2 0.105.0's 51 detecting functions, one unit each, in
//! reflow2's order. The three about lines of reasoning need the evaluator and do not come over (decided 2026-12-03).
//! They are brought over in parts; [`ALL`] lists those here so far, in reflow2's order.

pub mod artifact_standard;
mod common;
pub mod compliance_gaps;
pub mod phase_coverage;
pub mod possible_duplicates;
pub mod quality_target_unstated;
pub mod suspected_duplicate_edges;
pub mod unallocated_capabilities;
pub mod unallocated_components;
pub mod unit_sweep;
pub mod unmotivated_capabilities;
pub mod unrealized_capabilities;
pub mod unsatisfied_requirements;
pub mod unverified_capabilities;
pub mod unverified_enforced_rules;

use crate::check::Check;

/// The gap checks brought over so far, in the order reflow2's `all_gaps` runs them.
pub static ALL: &[&dyn Check] = &[
    &phase_coverage::PhaseCoverage,
    &unsatisfied_requirements::UnsatisfiedRequirements,
    &unmotivated_capabilities::UnmotivatedCapabilities,
    &possible_duplicates::PossibleDuplicates,
    &suspected_duplicate_edges::SuspectedDuplicateEdges,
    &unallocated_capabilities::UnallocatedCapabilities,
    &unallocated_components::UnallocatedComponents,
    &quality_target_unstated::QualityTargetUnstated,
    &unrealized_capabilities::UnrealizedCapabilities,
    &unverified_capabilities::UnverifiedCapabilities,
    &unverified_enforced_rules::UnverifiedEnforcedRules,
    &compliance_gaps::ComplianceGaps,
    &artifact_standard::ArtifactStandard,
    &unit_sweep::UnitSweep,
];
