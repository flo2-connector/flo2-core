//! The gap checks (detailed design 7, choice C1): 48 of reflow2 0.105.0's 51 detecting functions, one unit each, in
//! reflow2's order. The three about lines of reasoning need the evaluator and do not come over (decided 2026-12-03).
//! They are brought over in parts; [`ALL`] lists those here so far, in reflow2's order.

pub mod artifact_standard;
pub mod blocked_verifications;
pub mod closure_criterion;
mod common;
pub mod compliance_gaps;
pub mod criteria_changed_after_data;
pub mod encoding_undecided;
pub mod failing_verifications;
mod hypothesis;
pub mod interface_pairing;
pub mod phase_coverage;
pub mod possible_duplicates;
pub mod published_surface_carries_no_intent;
pub mod quality_target_unstated;
pub mod quantity_provenance;
pub mod releases_without_epoch;
pub mod releases_without_manifest;
pub mod repo_know_how;
pub mod status_contradictions;
pub mod suspected_duplicate_edges;
pub mod unallocated_capabilities;
pub mod unallocated_components;
pub mod understated_statuses;
pub mod unit_sweep;
pub mod unmotivated_capabilities;
pub mod unrealized_capabilities;
pub mod unreleased_components;
pub mod unresolved_drift;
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
    &quantity_provenance::QuantityProvenance,
    &closure_criterion::ClosureCriterion,
    &published_surface_carries_no_intent::PublishedSurfaceCarriesNoIntent,
    &encoding_undecided::EncodingUndecided,
    &repo_know_how::RepoKnowHow,
    &failing_verifications::FailingVerifications,
    &blocked_verifications::BlockedVerifications,
    &criteria_changed_after_data::CriteriaChangedAfterData,
    &unresolved_drift::UnresolvedDrift,
    &unreleased_components::UnreleasedComponents,
    &releases_without_epoch::ReleasesWithoutEpoch,
    &releases_without_manifest::ReleasesWithoutManifest,
    &status_contradictions::StatusContradictions,
    &understated_statuses::UnderstatedStatuses,
    &interface_pairing::InterfacePairing,
];
