//! The gap checks (detailed design 7, choice C1): reflow2 0.105.0's 51 detecting functions, one unit each. [`ALL`] lists
//! them in reflow2's order. The three about lines of reasoning came last, with the evaluator (2026-12-24).

pub(crate) mod artifact_standard;
pub(crate) mod blocked_verifications;
pub(crate) mod budget;
pub(crate) mod change_axis_unstated;
pub(crate) mod closure_criterion;
pub(crate) mod common;
pub(crate) mod compliance_gaps;
pub(crate) mod criteria_changed_after_data;
pub(crate) mod decimal;
pub(crate) mod decision_overtaken_by_promotion;
pub(crate) mod declining_dimensions;
pub(crate) mod decomposition_coverage;
pub(crate) mod defect_overtaken_by_change;
pub(crate) mod deliveries;
pub(crate) mod delivery;
pub(crate) mod encoding_undecided;
pub(crate) mod failing_verifications;
pub(crate) mod fix_sweep;
pub(crate) mod fix_without_recorded_cause;
pub(crate) mod hierarchy_gaps;
pub(crate) mod hypothesis;
pub(crate) mod incomplete_published_contracts;
pub(crate) mod interface_pairing;
pub(crate) mod internal_only_delivery;
pub(crate) mod kpp_violations;
pub(crate) mod lines_of_reasoning;
pub(crate) mod open_breaches;
pub(crate) mod phase_coverage;
pub(crate) mod planned;
pub(crate) mod possible_duplicates;
pub(crate) mod prohibitions_in_prose;
pub(crate) mod published_surface_carries_no_intent;
pub(crate) mod quality_target_unstated;
pub(crate) mod quantity_provenance;
pub(crate) mod releases_without_epoch;
pub(crate) mod releases_without_manifest;
pub(crate) mod repo_know_how;
pub(crate) mod settled_decision_named_open;
pub(crate) mod stands;
pub(crate) mod status_contradictions;
pub(crate) mod suspected_duplicate_edges;
pub(crate) mod unallocated_capabilities;
pub(crate) mod unallocated_components;
pub(crate) mod undecided_decision_points;
pub(crate) mod undeclared_seams;
pub(crate) mod understated_statuses;
pub(crate) mod unit_sweep;
pub(crate) mod unlinked_intent;
pub(crate) mod unmotivated_capabilities;
pub(crate) mod unrealized_capabilities;
pub(crate) mod unreleased_components;
pub(crate) mod unresolved_drift;
pub(crate) mod unreviewed_ideas;
pub(crate) mod unsatisfied_requirements;
pub(crate) mod unvalidated_capabilities;
pub(crate) mod unverified_capabilities;
pub(crate) mod unverified_enforced_rules;
pub(crate) mod unverified_published_contracts;

use crate::check::Check;

/// The gap checks, in the order reflow2's `all_gaps` runs them.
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
    &undeclared_seams::UndeclaredSeams,
    &declining_dimensions::DecliningDimensions,
    &hierarchy_gaps::HierarchyGaps,
    &undecided_decision_points::UndecidedDecisionPoints,
    &unreviewed_ideas::UnreviewedIdeas,
    &unlinked_intent::UnlinkedIntent,
    &unvalidated_capabilities::UnvalidatedCapabilities,
    &kpp_violations::KppViolations,
    &decomposition_coverage::DecompositionCoverage,
    &lines_of_reasoning::ConclusionsThatDoNotFollow,
    &lines_of_reasoning::UnconfirmedReasoning,
    &lines_of_reasoning::ReasoningNotAsStated,
    &change_axis_unstated::ChangeAxisUnstated,
    &fix_without_recorded_cause::FixWithoutRecordedCause,
    &defect_overtaken_by_change::DefectOvertakenByChange,
    &open_breaches::OpenBreaches,
    &decision_overtaken_by_promotion::DecisionOvertakenByPromotion,
    &settled_decision_named_open::SettledDecisionNamedOpen,
    &prohibitions_in_prose::ProhibitionsInProse,
    &internal_only_delivery::InternalOnlyDelivery,
    &unverified_published_contracts::UnverifiedPublishedContracts,
    &incomplete_published_contracts::IncompletePublishedContracts,
];
