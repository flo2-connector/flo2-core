// From reflow2 0.105.0 crates/reflow2-core/src/nodes.rs: the type names as constants (choice S5); the property builder is not carried.
//! The names of the record types and link types, as constants (choice S5).
//!
//! A name the code uses is written once, here, and `tests/own_choices.rs` fails
//! if one of them is not a type the schema files declare, or if a declared
//! type has no constant. A name that drifts from the files then fails a test,
//! not a write at run time.

/// Record type names, as the schema files declare them.
pub mod record {
    // core.yaml
    pub const PROJECT: &str = "Project";
    pub const REQUIREMENT: &str = "Requirement";
    pub const CONSTRAINT: &str = "Constraint";
    pub const DESIGN_RULE: &str = "DesignRule";
    pub const QUESTION: &str = "Question";
    pub const CONTRIBUTOR: &str = "Contributor";

    // functional.yaml
    pub const CAPABILITY: &str = "Capability";
    pub const FLOW: &str = "Flow";
    pub const ACTOR: &str = "Actor";

    // structure.yaml
    pub const COMPONENT: &str = "Component";
    pub const INTERFACE: &str = "Interface";
    pub const DECISION: &str = "Decision";

    // build.yaml
    pub const ARTIFACT: &str = "Artifact";
    pub const FRAGMENT: &str = "Fragment";

    // verify.yaml
    pub const VERIFICATION: &str = "Verification";
    pub const DRIFT_EVENT: &str = "DriftEvent";

    // operate.yaml
    pub const RELEASE: &str = "Release";
    pub const ENVIRONMENT: &str = "Environment";
    pub const RESOURCE: &str = "Resource";

    // environment.yaml
    pub const ENVIRONMENT_RULE: &str = "EnvironmentRule";

    // temporal.yaml
    pub const DESIGN_EPOCH: &str = "DesignEpoch";
    pub const TEMPORAL_FACT: &str = "TemporalFact";
    pub const SNAPSHOT: &str = "Snapshot";
    pub const CHANGE_EVENT: &str = "ChangeEvent";

    // inference.yaml
    pub const INFERENCE: &str = "Inference";

    // dimensions.yaml
    pub const DIMENSION_ASSESSMENT: &str = "DimensionAssessment";
    pub const DIMENSION_OBSERVATION: &str = "DimensionObservation";

    // readiness.yaml
    pub const READINESS_ASSESSMENT: &str = "ReadinessAssessment";

    // risk.yaml, from the schema's second version
    pub const RISK: &str = "Risk";

    /// Every constant above, in the order of the schema files.
    pub const ALL: &[&str] = &[
        PROJECT,
        REQUIREMENT,
        CONSTRAINT,
        DESIGN_RULE,
        QUESTION,
        CONTRIBUTOR,
        CAPABILITY,
        FLOW,
        ACTOR,
        COMPONENT,
        INTERFACE,
        DECISION,
        ARTIFACT,
        FRAGMENT,
        VERIFICATION,
        DRIFT_EVENT,
        RELEASE,
        ENVIRONMENT,
        RESOURCE,
        ENVIRONMENT_RULE,
        DESIGN_EPOCH,
        TEMPORAL_FACT,
        SNAPSHOT,
        CHANGE_EVENT,
        INFERENCE,
        DIMENSION_ASSESSMENT,
        DIMENSION_OBSERVATION,
        READINESS_ASSESSMENT,
        RISK,
    ];
}

/// Link type names, as the schema files declare them.
pub mod link {
    // core.yaml
    pub const ASKS_ABOUT: &str = "ASKS_ABOUT";
    pub const ANSWERS: &str = "ANSWERS";
    pub const CONTAINS: &str = "CONTAINS";
    pub const DECOMPOSES: &str = "DECOMPOSES";
    pub const CLAIMS: &str = "CLAIMS";
    pub const SATISFIES: &str = "SATISFIES";
    pub const AUTHORED_BY: &str = "AUTHORED_BY";
    pub const ACTS_FOR: &str = "ACTS_FOR";
    pub const OWNED_BY: &str = "OWNED_BY";
    pub const CONSTRAINS: &str = "CONSTRAINS";
    pub const COMPLEMENTS: &str = "COMPLEMENTS";

    // functional.yaml
    pub const DEPENDS_ON: &str = "DEPENDS_ON";
    pub const PART_OF_FLOW: &str = "PART_OF_FLOW";
    pub const PUTS_TOGETHER: &str = "PUTS_TOGETHER";
    pub const CLOSES: &str = "CLOSES";
    pub const INTERACTS_WITH: &str = "INTERACTS_WITH";

    // structure.yaml
    pub const ALLOCATED_TO: &str = "ALLOCATED_TO";
    pub const GOVERNED_BY: &str = "GOVERNED_BY";
    pub const PROVIDES: &str = "PROVIDES";
    pub const CONSUMES: &str = "CONSUMES";

    // build.yaml
    pub const REALIZES: &str = "REALIZES";
    pub const SPECIFIES: &str = "SPECIFIES";
    pub const DOCUMENTS: &str = "DOCUMENTS";
    pub const PRODUCES: &str = "PRODUCES";
    pub const ANNOTATES: &str = "ANNOTATES";
    pub const YIELDED: &str = "YIELDED";
    pub const SUPERSEDES: &str = "SUPERSEDES";
    pub const SUPPLEMENTS: &str = "SUPPLEMENTS";

    // verify.yaml
    pub const PERFORMED_IN: &str = "PERFORMED_IN";
    pub const VERIFIES: &str = "VERIFIES";
    pub const CALIBRATED_AGAINST: &str = "CALIBRATED_AGAINST";
    pub const IMPLEMENTS: &str = "IMPLEMENTS";
    pub const INVALIDATES: &str = "INVALIDATES";

    // operate.yaml
    pub const DEPLOYED_TO: &str = "DEPLOYED_TO";
    pub const INCLUDES: &str = "INCLUDES";
    pub const REQUIRES_RESOURCE: &str = "REQUIRES_RESOURCE";

    // environment.yaml
    pub const OPERATES_IN: &str = "OPERATES_IN";
    pub const IMPOSES: &str = "IMPOSES";
    pub const COMPLIES_WITH: &str = "COMPLIES_WITH";
    pub const VIOLATES_RULE: &str = "VIOLATES_RULE";

    // temporal.yaml
    pub const PRECEDES: &str = "PRECEDES";
    pub const CONTAINS_EPOCH: &str = "CONTAINS_EPOCH";
    pub const AT_EPOCH: &str = "AT_EPOCH";
    pub const SCHEDULED_FOR: &str = "SCHEDULED_FOR";
    pub const CHANGED: &str = "CHANGED";
    pub const HAS_SNAPSHOT: &str = "HAS_SNAPSHOT";
    pub const OCCURS_DURING: &str = "OCCURS_DURING";
    pub const HAS_TEMPORAL_FACT: &str = "HAS_TEMPORAL_FACT";
    pub const ABOUT_ENTITY: &str = "ABOUT_ENTITY";
    pub const VALID_FROM: &str = "VALID_FROM";
    pub const VALID_TO: &str = "VALID_TO";

    // inference.yaml
    pub const CONTRADICTS: &str = "CONTRADICTS";
    pub const OBSOLETES: &str = "OBSOLETES";
    pub const DUPLICATES: &str = "DUPLICATES";
    pub const EQUIVALENT_TO: &str = "EQUIVALENT_TO";
    pub const ANTICIPATES: &str = "ANTICIPATES";
    pub const TRIGGERS: &str = "TRIGGERS";
    pub const CAUSES: &str = "CAUSES";
    pub const BLOCKS: &str = "BLOCKS";
    pub const VIOLATES: &str = "VIOLATES";
    pub const RISKS: &str = "RISKS";
    pub const MITIGATES: &str = "MITIGATES";
    pub const EVOLVES_INTO: &str = "EVOLVES_INTO";
    pub const MASKS: &str = "MASKS";
    pub const PREMISE_OF: &str = "PREMISE_OF";
    pub const CONCLUDES: &str = "CONCLUDES";

    // dimensions.yaml
    pub const ASSESSED_ON: &str = "ASSESSED_ON";
    pub const HAS_OBSERVATION: &str = "HAS_OBSERVATION";
    pub const OBSERVED_IN: &str = "OBSERVED_IN";

    // readiness.yaml
    pub const HAS_READINESS: &str = "HAS_READINESS";
    pub const GATED_ON: &str = "GATED_ON";

    /// Every constant above, in the order of the schema files.
    pub const ALL: &[&str] = &[
        ASKS_ABOUT,
        ANSWERS,
        CONTAINS,
        DECOMPOSES,
        CLAIMS,
        SATISFIES,
        AUTHORED_BY,
        ACTS_FOR,
        OWNED_BY,
        CONSTRAINS,
        COMPLEMENTS,
        DEPENDS_ON,
        PART_OF_FLOW,
        PUTS_TOGETHER,
        CLOSES,
        INTERACTS_WITH,
        ALLOCATED_TO,
        GOVERNED_BY,
        PROVIDES,
        CONSUMES,
        REALIZES,
        SPECIFIES,
        DOCUMENTS,
        PRODUCES,
        ANNOTATES,
        YIELDED,
        SUPERSEDES,
        SUPPLEMENTS,
        PERFORMED_IN,
        VERIFIES,
        CALIBRATED_AGAINST,
        IMPLEMENTS,
        INVALIDATES,
        DEPLOYED_TO,
        INCLUDES,
        REQUIRES_RESOURCE,
        OPERATES_IN,
        IMPOSES,
        COMPLIES_WITH,
        VIOLATES_RULE,
        PRECEDES,
        CONTAINS_EPOCH,
        AT_EPOCH,
        SCHEDULED_FOR,
        CHANGED,
        HAS_SNAPSHOT,
        OCCURS_DURING,
        HAS_TEMPORAL_FACT,
        ABOUT_ENTITY,
        VALID_FROM,
        VALID_TO,
        CONTRADICTS,
        OBSOLETES,
        DUPLICATES,
        EQUIVALENT_TO,
        ANTICIPATES,
        TRIGGERS,
        CAUSES,
        BLOCKS,
        VIOLATES,
        RISKS,
        MITIGATES,
        EVOLVES_INTO,
        MASKS,
        PREMISE_OF,
        CONCLUDES,
        ASSESSED_ON,
        HAS_OBSERVATION,
        OBSERVED_IN,
        HAS_READINESS,
        GATED_ON,
    ];
}
