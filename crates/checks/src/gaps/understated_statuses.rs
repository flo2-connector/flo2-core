//! A status that claims less than the design shows: a capability still `planned` with a built file or a passing
//! check of its own; components still `planned` that the design shows built, one finding for them all; and a
//! release still `planned` that is deployed.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_understated_statuses`, `direct_build_evidence`), with its words
//! and severities; how built a component reads is `kinds`' (reflow2's `arrival.rs`), as `get_node` serves it. The
//! pointer to `add_component` was said otherwise until that tool was served, and is reflow2's again since build 5
//! step 16 (interface 10, rule 7 and section 8).

use graph::{Reader, Record};
use kinds::artifact::{BuildState, is_built_status};
use schema::names;

use super::common::{name_of, text};
use super::stands::Stands;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::reads::component_build;
use crate::shared::{SharedResult, live_records};

/// The understated-statuses check.
#[derive(Debug)]
pub(crate) struct UnderstatedStatuses;

/// Whether a status still says not started: `planned`, or none.
pub(super) fn still_planned(n: &Record) -> bool {
    matches!(text(&n.properties, "status"), None | Some("planned"))
}

/// Ids, or `none`.
fn listed(ids: &[String]) -> String {
    if ids.is_empty() {
        "none".to_string()
    } else {
        ids.join(", ")
    }
}

/// The built files that realize a record and the passing checks that verify it, directly, neither withdrawn
/// (reflow2's `direct_build_evidence`).
fn direct_build_evidence(
    reading: &Reading<'_>,
    id: &str,
) -> Result<(Vec<String>, Vec<String>), ChecksError> {
    let (view, views): (&dyn Reader, _) = (reading.view, reading.views);
    let stands = Stands::of(view, Some(views));
    let mut built_by = Vec::new();
    for file in stands.far_ends(id, names::link::REALIZES)?.stand {
        if view
            .record(names::record::ARTIFACT, &file)?
            .is_some_and(|a| is_built_status(text(&a.properties, "status")))
        {
            built_by.push(file);
        }
    }
    let passing = stands.passing_checks(id, &mut Vec::new())?;
    let mut checked_by: Vec<String> = passing.into_iter().map(|check| check.id).collect();
    built_by.sort();
    built_by.dedup();
    checked_by.sort();
    checked_by.dedup();
    Ok((built_by, checked_by))
}

/// A component still `planned` that the design shows built.
struct Understated {
    id: String,
    name: String,
    hosted: Vec<String>,
    built_by: Vec<String>,
    checked_by: Vec<String>,
}

impl Check for UnderstatedStatuses {
    fn name(&self) -> &'static str {
        "understated_statuses"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::UnderstatedStatus]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let stands = Stands::of(view, Some(views));
        let mut found = Vec::new();

        for cap in live_records(view, views, names::record::CAPABILITY)? {
            if !still_planned(&cap) {
                continue;
            }
            let (built_by, checked_by) = direct_build_evidence(reading, &cap.id)?;
            if built_by.is_empty() && checked_by.is_empty() {
                continue;
            }
            let name = name_of(&cap);
            let shown = match (built_by.is_empty(), checked_by.is_empty()) {
                (false, false) => format!(
                    "a realized file realizes it ({}) and a passing check verifies it ({})",
                    built_by.join(", "),
                    checked_by.join(", ")
                ),
                (false, true) => format!("a realized file realizes it ({})", built_by.join(", ")),
                _ => format!("a passing check verifies it ({})", checked_by.join(", ")),
            };
            let to = if checked_by.is_empty() {
                "realized"
            } else {
                "verified"
            };
            found.push(Finding::new(
                FindingName::UnderstatedStatus,
                Scope::Capability,
                0.40,
                format!("“{name}” is built but still says planned — move its status, or say why not"),
                format!(
                    "“{name}” reads `planned` — not started — while {shown}. The status claims less than the \
                     design shows, so whoever reads the node, and anything that trusts its status, takes built work \
                     for work not begun. Move it: `set_capability_status` → `{to}`. If `planned` is deliberate — the \
                     file is a stub, the check tests something else — say why not with `acknowledge_gaps`, and the \
                     reason stays on the record."
                ),
                vec![cap.id.clone()],
                2,
                format!(
                    "Capability '{}' has status=planned (or none). Incoming REALIZES from an Artifact whose own \
                     status is realized/verified: {}. Incoming VERIFIES from a Verification at passing: {}. An \
                     Artifact at planned or with no status is not counted, and neither is a file or check on a \
                     component it is allocated to — direct evidence only.",
                    cap.id,
                    listed(&built_by),
                    listed(&checked_by)
                ),
            ));
        }

        let components = live_records(view, views, names::record::COMPONENT)?;
        let total = components.len();
        let mut kept = 0usize;
        let mut reads_built = 0usize;
        let mut reads_partly = 0usize;
        let mut hits: Vec<Understated> = Vec::new();
        for cmp in &components {
            let build = component_build(view, views, &cmp.id)?;
            match build.state() {
                BuildState::Built => reads_built += 1,
                BuildState::PartlyBuilt => reads_partly += 1,
                BuildState::NotBuilt => {}
            }
            if !still_planned(cmp) {
                kept += 1;
                continue;
            }
            if !build.has_evidence() {
                continue;
            }
            hits.push(Understated {
                id: cmp.id.clone(),
                name: name_of(cmp),
                hosted: build.capabilities_built,
                built_by: build.files_built,
                checked_by: build.checks_passing,
            });
        }
        if !hits.is_empty() {
            hits.sort_by(|a, b| a.id.cmp(&b.id));
            let n = hits.len();
            let affected: Vec<String> = hits.iter().map(|h| h.id.clone()).collect();
            let mut ranked: Vec<&Understated> = hits.iter().collect();
            ranked.sort_by(|a, b| {
                b.hosted
                    .len()
                    .cmp(&a.hosted.len())
                    .then_with(|| a.id.cmp(&b.id))
            });
            const SHOWN: usize = 5;
            let top: Vec<String> = ranked
                .iter()
                .take(SHOWN)
                .map(|h| {
                    if h.hosted.is_empty() {
                        format!("“{}” ({}, built directly)", h.name, h.id)
                    } else {
                        format!(
                            "“{}” ({}, {} built capabilit{})",
                            h.name,
                            h.id,
                            h.hosted.len(),
                            if h.hosted.len() == 1 { "y" } else { "ies" }
                        )
                    }
                })
                .collect();
            let more = if n > SHOWN {
                format!(
                    ", and {} more — every one is in affected_ids and named in the evidence",
                    n - SHOWN
                )
            } else {
                String::new()
            };
            let posture = if kept == 0 {
                format!(
                    "No component in this design carries any status but `planned`, the schema's default, so this \
                     is most likely a field nobody has been moving rather than {n} separate choices."
                )
            } else {
                format!("{kept} of {total} component(s) do carry a status other than `planned`.")
            };
            const CAPS_NAMED: usize = 3;
            let named: Vec<String> = hits
                .iter()
                .map(|h| {
                    let mut parts = Vec::new();
                    if !h.hosted.is_empty() {
                        let shown: Vec<&str> = h
                            .hosted
                            .iter()
                            .take(CAPS_NAMED)
                            .map(String::as_str)
                            .collect();
                        let rest = h.hosted.len().saturating_sub(CAPS_NAMED);
                        parts.push(format!(
                            "{} built capability(ies): {}{}",
                            h.hosted.len(),
                            shown.join(", "),
                            if rest > 0 {
                                format!(" +{rest} more")
                            } else {
                                String::new()
                            }
                        ));
                    }
                    if !h.built_by.is_empty() {
                        parts.push(format!("realized by {}", h.built_by.join(", ")));
                    }
                    if !h.checked_by.is_empty() {
                        parts.push(format!("verified by {}", h.checked_by.join(", ")));
                    }
                    format!("{} ({})", h.id, parts.join("; "))
                })
                .collect();
            found.push(Finding::new(
                FindingName::UnderstatedStatus,
                Scope::Project,
                0.40,
                format!("{n} component(s) are built but still say planned — move their status, or say why not"),
                format!(
                    "{n} of {total} component(s) read `planned` — not started — while the design shows them built: \
                     a capability allocated to each is realized or verified, or a realized file or a passing check \
                     is attached to it directly. By that evidence {reads_built} of {total} read built and \
                     {reads_partly} partly built, whatever their status says: each one's `built_reading`, on \
                     get_node and scan_nodes, says which. Most built first: {}{more}. {posture} Move each one with \
                     `add_component` — its id and `status`: `in_progress` while some of its function is still \
                     unbuilt, `realized` once it all is. If `planned` is deliberate for one, say why not with \
                     `acknowledge_gaps`: this finding is keyed on the set, so an acknowledged set stays acknowledged \
                     and a component newly built behind a `planned` status asks again.",
                    top.join(", ")
                ),
                affected,
                1,
                format!(
                    "{n} of {total} live Component(s) have status=planned (or none) and at least one of: a live \
                     Capability at realized/verified ALLOCATED_TO it; an incoming REALIZES from an Artifact whose own \
                     status is realized/verified; an incoming VERIFIES from a Verification at passing. {kept} of \
                     {total} carry another status. Read from the evidence alone (DesignGraph::component_build, \
                     served as built_reading), {reads_built} of {total} are built and {reads_partly} partly built. At \
                     most {CAPS_NAMED} capabilities are named per component, with the count. Named: {}.",
                    named.join("; ")
                ),
            ));
        }

        for rel in live_records(view, views, names::record::RELEASE)? {
            if !still_planned(&rel) {
                continue;
            }
            let mut deployed_to: Vec<String> =
                super::common::out_of(view, &rel.id, names::link::DEPLOYED_TO)?
                    .into_iter()
                    .filter(|l| text(&l.properties, "status") != Some("planned"))
                    .map(|l| l.to)
                    .collect();
            // An environment that was withdrawn is one it is deployed to no more.
            let gone = stands
                .near_ends(&rel.id, names::link::DEPLOYED_TO)?
                .withdrawn;
            deployed_to.retain(|environment| !gone.contains(environment));
            if deployed_to.is_empty() {
                continue;
            }
            deployed_to.sort();
            deployed_to.dedup();
            let name = name_of(&rel);
            found.push(Finding::new(
                FindingName::UnderstatedStatus,
                Scope::Project,
                0.40,
                format!("“{name}” is deployed but still says planned — move its status, or say why not"),
                format!(
                    "“{name}” reads `planned` — not yet cut — while the design records it deployed to {}. The \
                     status claims less than the design shows, so whoever reads it takes a shipped release for one \
                     still to come. Move it with `add_release` — its id and `status: deployed` (or `built`). If the \
                     deployment is only intended, mark that DEPLOYED_TO edge `planned` instead; if `planned` is \
                     deliberate, say why not with `acknowledge_gaps`.",
                    deployed_to.join(", ")
                ),
                vec![rel.id.clone()],
                1,
                format!(
                    "Release '{}' has status=planned (or none) and DEPLOYED_TO edge(s), not marked planned, to: {}. \
                     A DEPLOYED_TO whose own status is planned is an intended deployment and is not counted.",
                    rel.id,
                    deployed_to.join(", ")
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
