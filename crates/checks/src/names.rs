//! The names of what a check finds: reflow2 0.105.0's `GapSource`, each with the text its replies carry and
//! whether a finding of it counts a whole population (`is_aggregate`).
//!
//! Generated from reflow2 0.105.0's `detect.rs` (`GapSource::as_str` and `GapSource::is_aggregate`), in the order
//! `as_str` lists them. The three about lines of reasoning that need the evaluator are kept as names, so a finding
//! of one read from an import, or acknowledged in reflow2, still has its name; no check here raises them
//! (interface 6, section 8).

use serde::{Deserialize, Serialize};

/// What a finding is about: the `gap_source` of reflow2's replies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingName {
    /// `unverified_published_contract`.
    UnverifiedPublishedContract,
    /// `incomplete_published_contract`.
    IncompletePublishedContract,
    /// `no_published_boundary`.
    NoPublishedBoundary,
    /// `design_without_intent`.
    DesignWithoutIntent,
    /// `concept_without_design`.
    ConceptWithoutDesign,
    /// `design_without_build`.
    DesignWithoutBuild,
    /// `build_without_verification`.
    BuildWithoutVerification,
    /// `no_deploy_operate`.
    NoDeployOperate,
    /// `unsatisfied_requirement`.
    UnsatisfiedRequirement,
    /// `unmotivated_capability`.
    UnmotivatedCapability,
    /// `possible_duplicate`.
    PossibleDuplicate,
    /// `unallocated_capability`.
    UnallocatedCapability,
    /// `quality_target_unstated`.
    QualityTargetUnstated,
    /// `unallocated_component`.
    UnallocatedComponent,
    /// `unrealized_capability`.
    UnrealizedCapability,
    /// `failing_verification`.
    FailingVerification,
    /// `blocked_verification`.
    BlockedVerification,
    /// `criteria_changed_after_data`.
    CriteriaChangedAfterData,
    /// `unresolved_drift`.
    UnresolvedDrift,
    /// `unreleased_component`.
    UnreleasedComponent,
    /// `status_contradiction`.
    StatusContradiction,
    /// `understated_status`.
    UnderstatedStatus,
    /// `unverified_capability`.
    UnverifiedCapability,
    /// `unverified_enforced_rule`.
    UnverifiedEnforcedRule,
    /// `unstated_rule_enforcement`.
    UnstatedRuleEnforcement,
    /// `unchecked_compliance`.
    UncheckedCompliance,
    /// `open_violation`.
    OpenViolation,
    /// `build_without_governance`.
    BuildWithoutGovernance,
    /// `component_granularity_verification`.
    ComponentGranularityVerification,
    /// `unverified_artifact`.
    UnverifiedArtifact,
    /// `unprovided_interface`.
    UnprovidedInterface,
    /// `unconsumed_interface`.
    UnconsumedInterface,
    /// `undeclared_seam`.
    UndeclaredSeam,
    /// `unexpected_coupling`.
    UnexpectedCoupling,
    /// `declining_dimension`.
    DecliningDimension,
    /// `missing_intermediate_level`.
    MissingIntermediateLevel,
    /// `level_mismatch`.
    LevelMismatch,
    /// `orphan_level`.
    OrphanLevel,
    /// `multiple_parents`.
    MultipleParents,
    /// `level_spine_disagreement`.
    LevelSpineDisagreement,
    /// `unknown_level`.
    UnknownLevel,
    /// `undecided_decision_point`.
    UndecidedDecisionPoint,
    /// `unreviewed_ideas`.
    UnreviewedIdeas,
    /// `unlinked_intent`.
    UnlinkedIntent,
    /// `unvalidated_capability`.
    UnvalidatedCapability,
    /// `kpp_unbound`.
    KppUnbound,
    /// `kpp_breached`.
    KppBreached,
    /// `kpp_contradicted`.
    KppContradicted,
    /// `release_without_epoch`.
    ReleaseWithoutEpoch,
    /// `release_without_manifest`.
    ReleaseWithoutManifest,
    /// `decomposition_coverage`.
    DecompositionCoverage,
    /// `conclusion_does_not_follow`.
    ConclusionDoesNotFollow,
    /// `unconfirmed_reasoning`.
    UnconfirmedReasoning,
    /// `reasoning_not_as_stated`.
    ReasoningNotAsStated,
    /// `change_axis_unstated`.
    ChangeAxisUnstated,
    /// `internal_only_delivery`.
    InternalOnlyDelivery,
    /// `fix_without_recorded_cause`.
    FixWithoutRecordedCause,
    /// `defect_overtaken_by_change`.
    DefectOvertakenByChange,
    /// `open_breach`.
    OpenBreach,
    /// `decision_overtaken_by_promotion`.
    DecisionOvertakenByPromotion,
    /// `settled_decision_named_open`.
    SettledDecisionNamedOpen,
    /// `prohibition_in_prose`.
    ProhibitionInProse,
    /// `artifact_standard_undeclared`.
    ArtifactStandardUndeclared,
    /// `artifact_not_under_declared_standard`.
    ArtifactNotUnderDeclaredStandard,
    /// `unit_system_undeclared`.
    UnitSystemUndeclared,
    /// `quantity_without_unit`.
    QuantityWithoutUnit,
    /// `unit_outside_declared_system`.
    UnitOutsideDeclaredSystem,
    /// `quantity_without_source`.
    QuantityWithoutSource,
    /// `quantity_check_without_executable_form`.
    QuantityCheckWithoutExecutableForm,
    /// `published_surface_carries_no_intent`.
    PublishedSurfaceCarriesNoIntent,
    /// `closure_criterion_undeclared`.
    ClosureCriterionUndeclared,
    /// `encoding_undecided`.
    EncodingUndecided,
    /// `convention_delivered_nowhere`.
    ConventionDeliveredNowhere,
    /// `agent_instructions_unregistered`.
    AgentInstructionsUnregistered,
}

impl FindingName {
    /// Every name, in reflow2's order (74).
    pub const ALL: [FindingName; 74] = [
        FindingName::UnverifiedPublishedContract,
        FindingName::IncompletePublishedContract,
        FindingName::NoPublishedBoundary,
        FindingName::DesignWithoutIntent,
        FindingName::ConceptWithoutDesign,
        FindingName::DesignWithoutBuild,
        FindingName::BuildWithoutVerification,
        FindingName::NoDeployOperate,
        FindingName::UnsatisfiedRequirement,
        FindingName::UnmotivatedCapability,
        FindingName::PossibleDuplicate,
        FindingName::UnallocatedCapability,
        FindingName::QualityTargetUnstated,
        FindingName::UnallocatedComponent,
        FindingName::UnrealizedCapability,
        FindingName::FailingVerification,
        FindingName::BlockedVerification,
        FindingName::CriteriaChangedAfterData,
        FindingName::UnresolvedDrift,
        FindingName::UnreleasedComponent,
        FindingName::StatusContradiction,
        FindingName::UnderstatedStatus,
        FindingName::UnverifiedCapability,
        FindingName::UnverifiedEnforcedRule,
        FindingName::UnstatedRuleEnforcement,
        FindingName::UncheckedCompliance,
        FindingName::OpenViolation,
        FindingName::BuildWithoutGovernance,
        FindingName::ComponentGranularityVerification,
        FindingName::UnverifiedArtifact,
        FindingName::UnprovidedInterface,
        FindingName::UnconsumedInterface,
        FindingName::UndeclaredSeam,
        FindingName::UnexpectedCoupling,
        FindingName::DecliningDimension,
        FindingName::MissingIntermediateLevel,
        FindingName::LevelMismatch,
        FindingName::OrphanLevel,
        FindingName::MultipleParents,
        FindingName::LevelSpineDisagreement,
        FindingName::UnknownLevel,
        FindingName::UndecidedDecisionPoint,
        FindingName::UnreviewedIdeas,
        FindingName::UnlinkedIntent,
        FindingName::UnvalidatedCapability,
        FindingName::KppUnbound,
        FindingName::KppBreached,
        FindingName::KppContradicted,
        FindingName::ReleaseWithoutEpoch,
        FindingName::ReleaseWithoutManifest,
        FindingName::DecompositionCoverage,
        FindingName::ConclusionDoesNotFollow,
        FindingName::UnconfirmedReasoning,
        FindingName::ReasoningNotAsStated,
        FindingName::ChangeAxisUnstated,
        FindingName::InternalOnlyDelivery,
        FindingName::FixWithoutRecordedCause,
        FindingName::DefectOvertakenByChange,
        FindingName::OpenBreach,
        FindingName::DecisionOvertakenByPromotion,
        FindingName::SettledDecisionNamedOpen,
        FindingName::ProhibitionInProse,
        FindingName::ArtifactStandardUndeclared,
        FindingName::ArtifactNotUnderDeclaredStandard,
        FindingName::UnitSystemUndeclared,
        FindingName::QuantityWithoutUnit,
        FindingName::UnitOutsideDeclaredSystem,
        FindingName::QuantityWithoutSource,
        FindingName::QuantityCheckWithoutExecutableForm,
        FindingName::PublishedSurfaceCarriesNoIntent,
        FindingName::ClosureCriterionUndeclared,
        FindingName::EncodingUndecided,
        FindingName::ConventionDeliveredNowhere,
        FindingName::AgentInstructionsUnregistered,
    ];

    /// The name as reflow2's replies carry it.
    pub fn as_str(self) -> &'static str {
        match self {
            FindingName::UnverifiedPublishedContract => "unverified_published_contract",
            FindingName::IncompletePublishedContract => "incomplete_published_contract",
            FindingName::NoPublishedBoundary => "no_published_boundary",
            FindingName::DesignWithoutIntent => "design_without_intent",
            FindingName::ConceptWithoutDesign => "concept_without_design",
            FindingName::DesignWithoutBuild => "design_without_build",
            FindingName::BuildWithoutVerification => "build_without_verification",
            FindingName::NoDeployOperate => "no_deploy_operate",
            FindingName::UnsatisfiedRequirement => "unsatisfied_requirement",
            FindingName::UnmotivatedCapability => "unmotivated_capability",
            FindingName::PossibleDuplicate => "possible_duplicate",
            FindingName::UnallocatedCapability => "unallocated_capability",
            FindingName::QualityTargetUnstated => "quality_target_unstated",
            FindingName::UnallocatedComponent => "unallocated_component",
            FindingName::UnrealizedCapability => "unrealized_capability",
            FindingName::FailingVerification => "failing_verification",
            FindingName::BlockedVerification => "blocked_verification",
            FindingName::CriteriaChangedAfterData => "criteria_changed_after_data",
            FindingName::UnresolvedDrift => "unresolved_drift",
            FindingName::UnreleasedComponent => "unreleased_component",
            FindingName::StatusContradiction => "status_contradiction",
            FindingName::UnderstatedStatus => "understated_status",
            FindingName::UnverifiedCapability => "unverified_capability",
            FindingName::UnverifiedEnforcedRule => "unverified_enforced_rule",
            FindingName::UnstatedRuleEnforcement => "unstated_rule_enforcement",
            FindingName::UncheckedCompliance => "unchecked_compliance",
            FindingName::OpenViolation => "open_violation",
            FindingName::BuildWithoutGovernance => "build_without_governance",
            FindingName::ComponentGranularityVerification => "component_granularity_verification",
            FindingName::UnverifiedArtifact => "unverified_artifact",
            FindingName::UnprovidedInterface => "unprovided_interface",
            FindingName::UnconsumedInterface => "unconsumed_interface",
            FindingName::UndeclaredSeam => "undeclared_seam",
            FindingName::UnexpectedCoupling => "unexpected_coupling",
            FindingName::DecliningDimension => "declining_dimension",
            FindingName::MissingIntermediateLevel => "missing_intermediate_level",
            FindingName::LevelMismatch => "level_mismatch",
            FindingName::OrphanLevel => "orphan_level",
            FindingName::MultipleParents => "multiple_parents",
            FindingName::LevelSpineDisagreement => "level_spine_disagreement",
            FindingName::UnknownLevel => "unknown_level",
            FindingName::UndecidedDecisionPoint => "undecided_decision_point",
            FindingName::UnreviewedIdeas => "unreviewed_ideas",
            FindingName::UnlinkedIntent => "unlinked_intent",
            FindingName::UnvalidatedCapability => "unvalidated_capability",
            FindingName::KppUnbound => "kpp_unbound",
            FindingName::KppBreached => "kpp_breached",
            FindingName::KppContradicted => "kpp_contradicted",
            FindingName::ReleaseWithoutEpoch => "release_without_epoch",
            FindingName::ReleaseWithoutManifest => "release_without_manifest",
            FindingName::DecompositionCoverage => "decomposition_coverage",
            FindingName::ConclusionDoesNotFollow => "conclusion_does_not_follow",
            FindingName::UnconfirmedReasoning => "unconfirmed_reasoning",
            FindingName::ReasoningNotAsStated => "reasoning_not_as_stated",
            FindingName::ChangeAxisUnstated => "change_axis_unstated",
            FindingName::InternalOnlyDelivery => "internal_only_delivery",
            FindingName::FixWithoutRecordedCause => "fix_without_recorded_cause",
            FindingName::DefectOvertakenByChange => "defect_overtaken_by_change",
            FindingName::OpenBreach => "open_breach",
            FindingName::DecisionOvertakenByPromotion => "decision_overtaken_by_promotion",
            FindingName::SettledDecisionNamedOpen => "settled_decision_named_open",
            FindingName::ProhibitionInProse => "prohibition_in_prose",
            FindingName::ArtifactStandardUndeclared => "artifact_standard_undeclared",
            FindingName::ArtifactNotUnderDeclaredStandard => "artifact_not_under_declared_standard",
            FindingName::UnitSystemUndeclared => "unit_system_undeclared",
            FindingName::QuantityWithoutUnit => "quantity_without_unit",
            FindingName::UnitOutsideDeclaredSystem => "unit_outside_declared_system",
            FindingName::QuantityWithoutSource => "quantity_without_source",
            FindingName::QuantityCheckWithoutExecutableForm => {
                "quantity_check_without_executable_form"
            }
            FindingName::PublishedSurfaceCarriesNoIntent => "published_surface_carries_no_intent",
            FindingName::ClosureCriterionUndeclared => "closure_criterion_undeclared",
            FindingName::EncodingUndecided => "encoding_undecided",
            FindingName::ConventionDeliveredNowhere => "convention_delivered_nowhere",
            FindingName::AgentInstructionsUnregistered => "agent_instructions_unregistered",
        }
    }

    /// Whether a finding of this name counts a whole population, so its id is made from its name alone and
    /// stays the same as the population grows (interface 6, rule 4).
    pub(crate) fn is_aggregate(self) -> bool {
        matches!(
            self,
            FindingName::NoPublishedBoundary
                | FindingName::QualityTargetUnstated
                | FindingName::UnallocatedComponent
                | FindingName::UncheckedCompliance
                | FindingName::UndeclaredSeam
                | FindingName::UnreviewedIdeas
                | FindingName::UnlinkedIntent
                | FindingName::UnvalidatedCapability
                | FindingName::UnconfirmedReasoning
                | FindingName::ChangeAxisUnstated
                | FindingName::FixWithoutRecordedCause
                | FindingName::ProhibitionInProse
                | FindingName::UnitSystemUndeclared
                | FindingName::PublishedSurfaceCarriesNoIntent
                | FindingName::ClosureCriterionUndeclared
                | FindingName::EncodingUndecided
                | FindingName::ConventionDeliveredNowhere
                | FindingName::AgentInstructionsUnregistered
        )
    }

    /// The name a reply carries, read back.
    pub fn from_name(name: &str) -> Option<FindingName> {
        FindingName::ALL.into_iter().find(|n| n.as_str() == name)
    }
}
