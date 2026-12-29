//! What an agent needs to know about the repository: conventions the project follows that no step delivers, and,
//! once five files of a program are registered, a design that does not know where the agent's instructions live. A line
//! of reasoning and a project mirrored from another design are not asked the second.
//!
//! **Files of a program** are those of type `code`, `test` or `config` (flo2-core's own since 2026-12-29). The finding is
//! about a repository that agents work in, and only such files say there is one: reflow2 counts five files of any type,
//! so a ring with its models and drawings, or a story with its chapters, was asked where its repository's instructions
//! are.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_repo_know_how`), with its words and severities, except where
//! they point to what flo2-core does otherwise (interface 10, rule 7 and section 8): a rule is delivered with
//! `get_skill` and with `describe_schema` asked about one tool, not in the tool list, its `steps` are set with
//! `create_node`; and `documents` is run here as a `draw_edges` item. `ci-gate` was left out of the skills named from
//! the owner's word of 2026-12-12 until build-gate, served also as `ci-gate`, was served (build 6 step 9), and is
//! named again. The sentence on what `reconcile_artifacts` notices was left out until that tool was served
//! (build 5 step 10) and is reflow2's again.

use super::common::{into, text};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use graph::Value;
use schema::names;

/// The types of the files that say a design is about a program, by `Artifact.artifact_type`.
const OF_A_PROGRAM: [&str; 3] = ["code", "test", "config"];

/// The type a file that states none has, by the schema.
const UNSTATED_TYPE: &str = "code";

/// How many files of a program are registered before the design is asked where the agent's instructions live.
const ASKED_FROM: usize = 5;

/// The repository know-how check.
#[derive(Debug)]
pub(crate) struct RepoKnowHow;

impl Check for RepoKnowHow {
    fn name(&self) -> &'static str {
        "repo_know_how"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[
            FindingName::ConventionDeliveredNowhere,
            FindingName::AgentInstructionsUnregistered,
        ]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[SharedResult::Population]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let mut found = Vec::new();
        let mut undelivered: Vec<String> = Vec::new();
        let mut conventions = 0usize;
        for r in live_records(view, views, names::record::DESIGN_RULE)? {
            if text(&r.properties, "category") != Some("convention") {
                continue;
            }
            conventions += 1;
            let delivered = matches!(
                r.properties.get("steps"),
                Some(Value::List(items)) if items.iter().any(|v| v.as_str().is_some_and(|s| !s.trim().is_empty()))
            );
            if !delivered {
                undelivered.push(r.id.clone());
            }
        }
        undelivered.sort();
        if !undelivered.is_empty() {
            let sample: Vec<String> = undelivered.iter().take(4).cloned().collect();
            found.push(Finding::new(
                FindingName::ConventionDeliveredNowhere,
                Scope::Project,
                0.35,
                format!(
                    "{} of {} convention(s) the project follows are delivered at no step",
                    undelivered.len(),
                    conventions
                ),
                format!(
                    "A convention is a rule the project follows at particular moments — how imports resolve, how \
                     tests run, what a commit must carry. get_skill, and describe_schema asked about one tool, carry \
                     a rule ONLY where its `steps` name the served skill or tool it bears on; a convention with no \
                     steps is findable and reaches nobody at the moment it matters. Set `steps` on each (create_node \
                     with type `DesignRule` and the same id, which keeps what it does not name) naming the skills — \
                     adopt, link-artifacts, root-cause, ci-gate — or the tools it concerns. A convention that bears on no \
                     served step at all (a shell command, a CI job) is honestly delivered nowhere: acknowledge_gaps \
                     it with that reason. First few: {}.",
                    sample.join(", ")
                ),
                undelivered,
                1,
                format!(
                    "{conventions} live DesignRule(s) of category `convention`; {} carry no `steps`.",
                    sample.len().max(1)
                ),
            ));
        }

        let files = live_records(view, views, names::record::ARTIFACT)?;
        let artifacts = files.len();
        let of_a_program = files
            .iter()
            .filter(|f| {
                let file_type = text(&f.properties, "artifact_type").unwrap_or(UNSTATED_TYPE);
                OF_A_PROGRAM.contains(&file_type)
            })
            .count();
        if of_a_program < ASKED_FROM || reading.shared.population(view, views)?.reasoning_only {
            return Ok(Ran::Findings(found));
        }
        let mut projects: Vec<String> = live_records(view, views, names::record::PROJECT)?
            .into_iter()
            .filter(|p| text(&p.properties, "mirror_of").is_none())
            .map(|p| p.id)
            .collect();
        projects.sort();
        if projects.is_empty() {
            return Ok(Ran::Findings(found));
        }
        for pid in &projects {
            for l in into(view, pid, names::link::DOCUMENTS)? {
                if text(&l.properties, "doc_kind") == Some("agent_instructions")
                    && !views.is_withdrawn(&l.from)?
                {
                    return Ok(Ran::Findings(found));
                }
            }
        }
        found.push(Finding::new(
            FindingName::AgentInstructionsUnregistered,
            Scope::Project,
            0.3,
            "The design does not know where the agent's instructions live",
            "Every agent that works this repository reads an instruction file before it knows flo2-core exists — \
             AGENTS.md, CLAUDE.md, a project-local skill — and that file is the thin adapter holding what flo2-core \
             cannot: how to navigate the repo, how imports resolve, how tests run. Register it: add_artifact \
             (artifact_type `document`) and a `draw_edges` item `documents` to the Project with doc_kind \
             `agent_instructions`. From then on the design can say the adapter exists and reconcile_artifacts \
             notices when it drifts. If this design genuinely has no instruction file, say so once with \
             acknowledge_gaps.",
            projects,
            1,
            format!(
                "{artifacts} artifact(s) registered; 0 DOCUMENTS edge(s) to a Project carry doc_kind \
                 `agent_instructions`."
            ),
        ));
        Ok(Ran::Findings(found))
    }
}
