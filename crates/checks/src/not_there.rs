//! Why a check did not look (interface 6, rule 3): what it needs that the design does not hold, in words a report
//! gives as they are, kept short since a report of a hub gives them once for each design. A check did not look when it
//! passes over records it would otherwise judge; one whose own subject is not in the design has looked, and there is none.
//! One sentence for one reason, so a report can name together the checks that share it.

/// The design is a line of reasoning: nothing in it is built or delivered.
pub(crate) const ONLY_REASONING: &str = "only a line of reasoning, with nothing to deliver";
/// No requirement.
pub(crate) const NO_REQUIREMENT: &str = "no Requirement that stands";
/// No capability.
pub(crate) const NO_CAPABILITY: &str = "no Capability that stands";
/// Neither.
pub(crate) const NO_INTENT: &str = "no Requirement and no Capability that stands";
/// No component.
pub(crate) const NO_COMPONENT: &str = "no Component that stands";
/// Neither a component nor a flow.
pub(crate) const NO_COMPONENT_OR_FLOW: &str = "no Component and no Flow that stands";
/// No artifact.
pub(crate) const NO_ARTIFACT: &str = "no Artifact that stands";
/// No verification.
pub(crate) const NO_VERIFICATION: &str = "no Verification that stands";
/// No release.
pub(crate) const NO_RELEASE: &str = "no Release that stands";
/// No release says what it holds.
pub(crate) const NO_MANIFEST: &str = "no Release says what it includes";
/// No epoch.
pub(crate) const NO_EPOCH: &str = "no DesignEpoch that stands";
/// Too little intent to ask whether it is linked.
pub(crate) const LITTLE_INTENT: &str = "fewer than six open Requirements and accepted Decisions";
