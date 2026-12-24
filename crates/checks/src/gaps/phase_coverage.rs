//! "You've done X but not Y": six findings about the whole design, raised from how many records of each kind it
//! holds.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_phase_coverage`), with its words and severities.

use schema::names;

use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::SharedResult;

/// The phase-coverage check.
#[derive(Debug)]
pub(crate) struct PhaseCoverage;

impl Check for PhaseCoverage {
    fn name(&self) -> &'static str {
        "phase_coverage"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[
            FindingName::DesignWithoutIntent,
            FindingName::ConceptWithoutDesign,
            FindingName::DesignWithoutBuild,
            FindingName::BuildWithoutVerification,
            FindingName::BuildWithoutGovernance,
            FindingName::NoDeployOperate,
        ]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[SharedResult::Population]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let pop = reading.shared.population(reading.view, reading.views)?;
        // What there is none of may be there and withdrawn: the evidence says so, and "0" is never read as "none was
        // ever recorded".
        let but_for = |types: &[&'static str]| -> Result<String, ChecksError> {
            let not_wanted = reading.shared.not_wanted(reading.view, reading.views)?;
            let of = types.iter().filter_map(|t| not_wanted.get(t));
            Ok(match of.sum::<u64>() {
                0 => String::new(),
                n if types.contains(&names::record::REQUIREMENT) => {
                    format!(" that stand ({n} withdrawn or marked dropped)")
                }
                n => format!(" that stand ({n} that an accepted decision withdrew)"),
            })
        };
        let mut found = Vec::new();
        let mut push = |name, severity, depth, title: &str, description: &str, evidence: String| {
            found.push(Finding::new(
                name,
                Scope::Phase,
                severity,
                title,
                description,
                Vec::new(),
                depth,
                evidence,
            ));
        };

        if pop.capabilities + pop.components > 0 && pop.requirements == 0 {
            push(
                FindingName::DesignWithoutIntent,
                0.72,
                3,
                "Structure recorded, but no stated intent",
                "The graph knows what this system has and does, but not one requirement says \
                 what it is for or what must be true of it. Record intent from sources outside \
                 the implementation — what people asked for, READMEs, tests, issues, configs — \
                 so the structure has something to be checked against.",
                format!(
                    "{} capability(ies) + {} component(s) exist; 0 Requirements{}.",
                    pop.capabilities,
                    pop.components,
                    but_for(&[names::record::REQUIREMENT])?
                ),
            );
        }
        if pop.requirements + pop.capabilities > 0
            && pop.components == 0
            && pop.flows == 0
            && !pop.reasoning_only
        {
            push(
                FindingName::ConceptWithoutDesign,
                0.70,
                3,
                "Concept defined, but no structure yet",
                "You've defined what it does, but nothing about how it's structured into buildable parts.",
                format!(
                    "{} requirement(s) + {} capability(ies) exist; 0 Components{}, 0 Flows{}.",
                    pop.requirements,
                    pop.capabilities,
                    but_for(&[names::record::COMPONENT])?,
                    but_for(&[names::record::FLOW])?
                ),
            );
        }
        if pop.components > 0 && pop.artifacts == 0 {
            push(
                FindingName::DesignWithoutBuild,
                0.60,
                3,
                "Design laid out, but nothing built yet",
                "Your design is laid out, but nothing actually gets built to realize it.",
                format!(
                    "{} Component(s) exist; 0 Artifacts{}.",
                    pop.components,
                    but_for(&[names::record::ARTIFACT])?
                ),
            );
        }
        if pop.artifacts + pop.capabilities > 0 && pop.verifications == 0 && !pop.reasoning_only {
            push(
                FindingName::BuildWithoutVerification,
                0.65,
                2,
                "Nothing confirms it works",
                "There's a design/build, but no way to confirm any of it actually works.",
                format!(
                    "{} artifact(s) + {} capability(ies) exist; 0 Verifications{}.",
                    pop.artifacts,
                    pop.capabilities,
                    but_for(&[names::record::VERIFICATION])?
                ),
            );
        }
        if pop.artifacts > 0 && pop.design_rules == 0 && !pop.reasoning_only {
            push(
                FindingName::BuildWithoutGovernance,
                0.45,
                3,
                "Nothing records the conventions this build follows",
                "Real files exist, so this build already follows conventions — a branching \
                 rule, a review step, a house style — but the design records none of them. \
                 Which ones has it adopted, and should breaking any of them stop the build?",
                format!(
                    "{} artifact(s) exist; 0 DesignRules{}. Note `enforced` defaults to TRUE, so a \
                     rule recorded without a word about enforcement is claiming to be \
                     gate-blocking.",
                    pop.artifacts,
                    but_for(&[names::record::DESIGN_RULE])?
                ),
            );
        }
        if pop.components + pop.artifacts > 0 && pop.operate == 0 && !pop.reasoning_only {
            push(
                FindingName::NoDeployOperate,
                0.50,
                4,
                "No plan to deploy and operate it",
                "You have a concept and design — but nothing about how to deploy and operate it.",
                format!(
                    "{} component(s) + {} artifact(s) exist; 0 Release/Environment/Resource{}.",
                    pop.components,
                    pop.artifacts,
                    but_for(&[
                        names::record::RELEASE,
                        names::record::ENVIRONMENT,
                        names::record::RESOURCE
                    ])?
                ),
            );
        }
        Ok(Ran::Findings(found))
    }
}
