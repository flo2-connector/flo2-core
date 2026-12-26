//! A decomposition that does not hold together: a part off this design's ladder of levels, a part that skips a
//! level or sits below its child, one floating with nothing above or below it, one in two boxes, and one at the
//! root of the spine below its top level. One finding for each.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_hierarchy_gaps`) and `hierarchy.rs` (`hierarchy_issues`,
//! `component_levels`, `PROJECT_PARENT_CURE`), with its words and severities. reflow2's cure names `contains`, which
//! flo2-core runs only as a `draw_edges` item, so the cure says so (interface 10, rule 7 and section 8). The ladder
//! is read by `kinds`' own reading of it (reflow2's `decomposition_ladder`).

use schema::names;
use std::collections::{BTreeMap, BTreeSet};

use super::common::{into, out_of, text};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope, finding_id};
use crate::names::FindingName;
use crate::reads::ladder;
use crate::shared::{SharedResult, live_records};
use kinds::typed_links::spine::DEFAULT_RUNGS;

/// The hierarchy check.
#[derive(Debug)]
pub(crate) struct HierarchyGaps;

/// What a part at the top of what contains it, or floating, is told to do.
const PROJECT_PARENT_CURE: &str = "if it is a top-level part, contain it under the Project with a `draw_edges` item \
     `contains` — a Project parent satisfies this rule, and makes the part a sibling of the other top-level parts \
     rather than a part of any of them (the honest place for something that exists beside this system and is not \
     inside it)";

/// One thing wrong with the spine.
struct Issue {
    name: FindingName,
    components: Vec<String>,
    relation: Option<&'static str>,
    message: String,
}

/// The six kinds, in the order reflow2 sorts them (by name), with severity and title.
fn severity_and_title(name: FindingName) -> (f64, &'static str) {
    match name {
        FindingName::MissingIntermediateLevel => (0.7, "Missing intermediate level"),
        FindingName::LevelMismatch => (0.6, "Decomposition level mismatch"),
        FindingName::OrphanLevel => (0.45, "Floating decomposition level"),
        FindingName::MultipleParents => (0.65, "One box, two parents"),
        FindingName::LevelSpineDisagreement => {
            (0.5, "Declared level disagrees with spine position")
        }
        _ => (0.55, "Level is not on this design's ladder"),
    }
}

/// reflow2's `hierarchy_issues`, sorted by kind and then by the parts named. A part or a Project that an accepted
/// decision withdrew is at no level, holds nothing and is in nothing (the owner's word of 2026-12-23).
fn issues(view: &dyn graph::Reader, views: &dyn views::Kept) -> Result<Vec<Issue>, ChecksError> {
    let mut levels: BTreeMap<String, String> = BTreeMap::new();
    for c in live_records(view, views, names::record::COMPONENT)? {
        let lvl = text(&c.properties, "level")
            .unwrap_or(DEFAULT_RUNGS[0])
            .to_string();
        levels.insert(c.id, lvl);
    }
    let rungs = ladder(view, views)?;
    let rank = |level: &str| rungs.iter().position(|r| r == level);
    let mut issues = Vec::new();
    let mut ranked: BTreeMap<&str, usize> = BTreeMap::new();
    for (id, lvl) in &levels {
        match rank(lvl) {
            Some(r) => {
                ranked.insert(id.as_str(), r);
            }
            None => issues.push(Issue {
                name: FindingName::UnknownLevel,
                components: vec![id.clone()],
                relation: None,
                message: format!(
                    "'{}' declares level '{}', which is not a rung on this design's ladder ({}). Add it to \
                     Project.decomposition_levels, or correct the component.",
                    id,
                    lvl,
                    rungs.join(" ▸ ")
                ),
            }),
        }
    }
    for (id, lvl) in &levels {
        let Some(&lvl_rank) = ranked.get(id.as_str()) else {
            continue;
        };
        for e in out_of(view, id, names::link::CONTAINS)? {
            let Some(&child_rank) = ranked.get(e.to.as_str()) else {
                continue;
            };
            let child = &levels[&e.to];
            let diff = lvl_rank as i64 - child_rank as i64;
            if diff >= 2 {
                issues.push(Issue {
                    name: FindingName::MissingIntermediateLevel,
                    components: vec![e.from.clone(), e.to.clone()],
                    relation: Some("contains"),
                    message: format!(
                        "'{}' ({}) directly contains '{}' ({}) — {} intermediate level(s) skipped",
                        e.from,
                        lvl,
                        e.to,
                        child,
                        diff - 1
                    ),
                });
            } else if diff <= 0 {
                issues.push(Issue {
                    name: FindingName::LevelMismatch,
                    components: vec![e.from.clone(), e.to.clone()],
                    relation: Some("contains"),
                    message: format!(
                        "'{}' ({}) contains '{}' ({}) but a parent must be above its child",
                        e.from, lvl, e.to, child
                    ),
                });
            }
        }
        for e in out_of(view, id, names::link::DEPENDS_ON)? {
            let Some(&other_rank) = ranked.get(e.to.as_str()) else {
                continue;
            };
            let other = &levels[&e.to];
            if (lvl_rank as i64 - other_rank as i64).abs() >= 2 {
                issues.push(Issue {
                    name: FindingName::MissingIntermediateLevel,
                    components: vec![e.from.clone(), e.to.clone()],
                    relation: Some("depends_on"),
                    message: format!(
                        "'{}' ({}) depends directly on '{}' ({}) across ≥2 levels — a missing intermediate",
                        e.from, lvl, e.to, other
                    ),
                });
            }
        }
    }
    let mut projects: BTreeSet<String> = BTreeSet::new();
    for p in live_records(view, views, names::record::PROJECT)? {
        projects.insert(p.id);
    }
    for (id, lvl) in &levels {
        let Some(&lvl_rank) = ranked.get(id.as_str()) else {
            continue;
        };
        if lvl_rank == 0 {
            continue;
        }
        let has_higher_parent = into(view, id, names::link::CONTAINS)?.iter().any(|e| {
            projects.contains(&e.from) || ranked.get(e.from.as_str()).is_some_and(|&p| p > lvl_rank)
        });
        let has_lower_child = out_of(view, id, names::link::CONTAINS)?
            .iter()
            .any(|e| ranked.get(e.to.as_str()).is_some_and(|&c| c < lvl_rank));
        if !has_higher_parent && !has_lower_child {
            issues.push(Issue {
                name: FindingName::OrphanLevel,
                components: vec![id.clone()],
                relation: None,
                message: format!(
                    "'{}' ({}) is not contained by anything above it and contains nothing below it — \
                     {PROJECT_PARENT_CURE}",
                    id, lvl
                ),
            });
        }
    }
    for id in levels.keys() {
        let parents: Vec<String> = into(view, id, names::link::CONTAINS)?
            .iter()
            .filter(|e| projects.contains(&e.from) || levels.contains_key(&e.from))
            .map(|e| e.from.clone())
            .collect();
        if parents.len() > 1 {
            let mut named = parents.clone();
            named.sort();
            issues.push(Issue {
                name: FindingName::MultipleParents,
                components: vec![id.clone()],
                relation: Some("contains"),
                message: format!(
                    "'{}' is contained by {} parents ({}) — the spine is a tree, so \"which box is this in?\" has \
                     no single answer and every walk that assumes one picks whichever it reached first",
                    id,
                    named.len(),
                    named.join(", ")
                ),
            });
        }
    }
    if let Some(top_rank) = ranked.values().copied().max() {
        let top = rungs[top_rank].clone();
        for (id, lvl) in &levels {
            let Some(&lvl_rank) = ranked.get(id.as_str()) else {
                continue;
            };
            if lvl_rank >= top_rank {
                continue;
            }
            let has_parent = into(view, id, names::link::CONTAINS)?
                .iter()
                .any(|e| projects.contains(&e.from) || levels.contains_key(&e.from));
            if !has_parent {
                issues.push(Issue {
                    name: FindingName::LevelSpineDisagreement,
                    components: vec![id.clone()],
                    relation: None,
                    message: format!(
                        "'{}' declares level '{}' but sits at the ROOT of the spine — nothing contains it, while \
                         '{}' exists above it. Asking for the top tier by declared level and by spine position give \
                         different answers, and this node is why — {PROJECT_PARENT_CURE}",
                        id, lvl, top
                    ),
                });
            }
        }
    }
    issues.sort_by(|a, b| {
        a.name
            .as_str()
            .cmp(b.name.as_str())
            .then(a.components.cmp(&b.components))
    });
    Ok(issues)
}

impl Check for HierarchyGaps {
    fn name(&self) -> &'static str {
        "hierarchy_gaps"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[
            FindingName::MissingIntermediateLevel,
            FindingName::LevelMismatch,
            FindingName::OrphanLevel,
            FindingName::MultipleParents,
            FindingName::LevelSpineDisagreement,
            FindingName::UnknownLevel,
        ]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let mut found = Vec::new();
        for issue in issues(reading.view, reading.views)? {
            let (severity, title) = severity_and_title(issue.name);
            let mut key = issue.components.clone();
            if let Some(rel) = issue.relation {
                key.push(format!("via:{rel}"));
            }
            let mut finding = Finding::new(
                issue.name,
                Scope::Component,
                severity,
                title.to_string(),
                issue.message.clone(),
                issue.components,
                2,
                issue.message,
            );
            finding.id = finding_id(issue.name, &key);
            found.push(finding);
        }
        Ok(Ran::Findings(found))
    }
}
