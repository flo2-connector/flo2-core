//! What standard the design's drawings and models must be in: a project that has not said, and, once it has, each
//! drawing or model that does not say whether it is in it. A line of reasoning with no drawing or model is not
//! asked. A project mirrored from another design is left to that design.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_artifact_standard`), with its words and severities, except where
//! they point to a tool: a standard is recorded here with `create_node` and type `EnvironmentRule`, and reflow2's
//! `complies_with` and `violates_rule` are run as `draw_edges` items (interface 10, rule 7 and section 8).

use schema::names;
use std::collections::{BTreeMap, BTreeSet};

use graph::Record;

use super::common::{name_of, out_of, text};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope, finding_id};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};

/// The artifact-standard check.
#[derive(Debug)]
pub(crate) struct ArtifactStandard;

impl Check for ArtifactStandard {
    fn name(&self) -> &'static str {
        "artifact_standard"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[
            FindingName::ArtifactStandardUndeclared,
            FindingName::ArtifactNotUnderDeclaredStandard,
        ]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[SharedResult::Population]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let reasoning_only = reading.shared.population(view, views)?.reasoning_only;
        let standards: BTreeMap<String, Record> =
            live_records(view, views, names::record::ENVIRONMENT_RULE)?
                .into_iter()
                .filter(|r| text(&r.properties, "rule_type") == Some("standard"))
                .map(|r| (r.id.clone(), r))
                .collect();
        let mut domain_artifacts: Vec<Record> = live_records(view, views, names::record::ARTIFACT)?
            .into_iter()
            .filter(|a| {
                matches!(
                    text(&a.properties, "artifact_type"),
                    Some("drawing" | "model")
                )
            })
            .collect();
        domain_artifacts.sort_by(|a, b| a.id.cmp(&b.id));

        let mut found = Vec::new();
        for project in live_records(view, views, names::record::PROJECT)? {
            if project.properties.contains_key("mirror_of") {
                continue;
            }
            let declared: Vec<&Record> = out_of(view, &project.id, names::link::COMPLIES_WITH)?
                .iter()
                .filter_map(|l| standards.get(&l.to))
                .collect();
            let pname = name_of(&project);
            let domain = text(&project.properties, "domain")
                .map(|d| format!(" ({d})"))
                .unwrap_or_default();

            if declared.is_empty() {
                let at_stake = domain_artifacts.len();
                if reasoning_only && at_stake == 0 {
                    continue;
                }
                let key = if at_stake == 0 {
                    vec![project.id.clone()]
                } else {
                    vec![project.id.clone(), "with-domain-artifacts".to_string()]
                };
                let title = if at_stake == 0 {
                    format!(
                        "\u{201c}{pname}\u{201d}{domain} has not said what standard its design artifacts must be in"
                    )
                } else {
                    format!(
                        "\u{201c}{pname}\u{201d}{domain} holds {at_stake} drawing/model artifact(s) and has not said \
                         what standard they must be in"
                    )
                };
                let description = format!(
                    "{}Ask what recognized standard the domain exchanges and checks its design artifacts in \
                     \u{2014} IFC for a building model, STEP for a machined part, Gerber for a board, SysML for a \
                     systems model \u{2014} who issues it, and what tool checks a file against it. Record it with \
                     create_node with type `EnvironmentRule` (rule_type `standard`, with `authority`, `reference` \
                     and `checker`) and say the Project complies with it (a `draw_edges` item `complies_with`). \
                     \u{1f6d1} \u{201c}THERE IS NO RECOGNIZED STANDARD FOR THIS\u{201d} IS A REAL ANSWER: record it \
                     by acknowledging this finding with that reason. Silence is the one thing that must not stand \
                     in for it \u{2014} a design that never said is one where whatever the agent produces is, by \
                     default, the standard.",
                    if at_stake == 0 {
                        "Nothing in the design says what form its drawings, models or part files must take, and \
                         the answer decides the pipeline before anyone draws. "
                    } else {
                        "Drawings or models already exist in this design and nothing says what standard they were \
                         meant to be in, so nothing can say whether they are in it. "
                    }
                );
                let mut finding = Finding::new(
                    FindingName::ArtifactStandardUndeclared,
                    Scope::Project,
                    if at_stake == 0 { 0.35 } else { 0.65 },
                    title,
                    description,
                    vec![project.id.clone()],
                    2,
                    format!(
                        "Project '{}' has 0 outgoing COMPLIES_WITH to an EnvironmentRule with rule_type=standard \
                         ({} such rule(s) exist in the design); {} live Artifact(s) of type drawing/model.",
                        project.id,
                        standards.len(),
                        at_stake
                    ),
                );
                // Its id names the project, and whether drawings or models are at stake: not the records it is about.
                finding.id = finding_id(FindingName::ArtifactStandardUndeclared, &key);
                found.push(finding);
                continue;
            }

            let declared_ids: BTreeSet<&str> = declared.iter().map(|r| r.id.as_str()).collect();
            let mut unsaid: Vec<String> = Vec::new();
            for a in &domain_artifacts {
                let mut answered = false;
                for l in out_of(view, &a.id, names::link::COMPLIES_WITH)?
                    .into_iter()
                    .chain(out_of(view, &a.id, names::link::VIOLATES_RULE)?)
                {
                    answered |= declared_ids.contains(l.to.as_str());
                }
                if !answered {
                    unsaid.push(a.id.clone());
                }
            }
            if unsaid.is_empty() {
                continue;
            }
            let standard_names = declared
                .iter()
                .map(|r| name_of(r))
                .collect::<Vec<_>>()
                .join(", ");
            let mut affected = vec![project.id.clone()];
            affected.extend(unsaid.iter().cloned());
            found.push(Finding::new(
                FindingName::ArtifactNotUnderDeclaredStandard,
                Scope::Project,
                0.55,
                format!(
                    "{} drawing/model artifact(s) do not say whether they are in \u{201c}{standard_names}\u{201d}",
                    unsaid.len()
                ),
                format!(
                    "\u{201c}{pname}\u{201d} declared that its design artifacts follow \
                     \u{201c}{standard_names}\u{201d}, and these do not say whether they do: {}. For each, either a \
                     `draw_edges` item `complies_with` to the standard \u{2014} `verified: true` with the checker's \
                     output as `evidence` only when the checker actually ran \u{2014} or a `draw_edges` item \
                     `violates_rule` saying what format it is in instead and why. flo2-core judges by what is \
                     declared and opens no file; a drawing nobody has run the checker on is a claim, not a check.",
                    unsaid.join(", ")
                ),
                affected,
                2,
                format!(
                    "{} live drawing/model Artifact(s) with no COMPLIES_WITH or VIOLATES_RULE to any of the {} \
                     declared standard rule(s) ({}).",
                    unsaid.len(),
                    declared.len(),
                    declared_ids.iter().copied().collect::<Vec<_>>().join(", ")
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
