//! What a session's changes may have made false (detailed design 7, section 2): `unclaimed_findings`' report.
//!
//! From the records the named changes CHANGED, the open findings that describe them and that nothing has claimed:
//! each one is a candidate for its author to close with `invalidates`, never a verdict. A finding describes a record
//! when its `subject_id` names it, when the record HAS_TEMPORAL_FACT it, or when the finding is ABOUT_ENTITY the
//! record. A finding is open while it has no `valid_to`, and claimed once anything INVALIDATES it.
//!
//! Drawn from reflow2 0.105.0's `verify.rs` (`unclaimed_findings_near`, `UnclaimedFindings`, `UnclaimedFinding`).

use schema::names;
use std::collections::{BTreeMap, BTreeSet};

use graph::{Reader, Record};
use serde::Serialize;

use crate::ChecksError;
use crate::gaps::common::{into, out_of, text};
use crate::gaps::stands::Stands;

/// One open finding a changed record reached.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UnclaimedFinding {
    /// The finding.
    pub finding_id: String,
    /// Its name, when it has one.
    pub name: Option<String>,
    /// When it was observed, when that was said.
    pub valid_from: Option<String>,
    /// The changed records that reached it, in order of id.
    pub reached_via: Vec<String>,
}

/// The candidates, and what was read to find them.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UnclaimedFindings {
    /// The open, unclaimed findings, in order of id.
    pub candidates: Vec<UnclaimedFinding>,
    /// How many changed records were read.
    pub subjects_examined: usize,
    /// The ids given that name no recorded change, in the order given.
    pub unknown_events: Vec<String>,
    /// Recorded changes that name nothing they CHANGED: no record was read for them.
    pub changed_nothing_named: Vec<String>,
}

/// The open, unclaimed findings near the changes `change_event_ids` (reflow2's `unclaimed_findings_near`).
pub fn unclaimed_findings_near(
    view: &dyn Reader,
    change_event_ids: &[&str],
) -> Result<UnclaimedFindings, ChecksError> {
    let stands = Stands::of(view, None);
    let mut unknown_events = Vec::new();
    let mut changed_nothing_named = Vec::new();
    let mut subjects: BTreeSet<String> = BTreeSet::new();
    for id in change_event_ids {
        if view.record(names::record::CHANGE_EVENT, id)?.is_none() {
            unknown_events.push((*id).to_string());
            continue;
        }
        let changed = out_of(view, id, names::link::CHANGED)?;
        if changed.is_empty() {
            changed_nothing_named.push((*id).to_string());
        }
        subjects.extend(changed.into_iter().map(|l| l.to));
    }
    let mut by_subject: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut open_facts: BTreeMap<String, Record> = BTreeMap::new();
    if !subjects.is_empty() {
        for record in view.records_of_type(names::record::TEMPORAL_FACT)? {
            let n = record?;
            if text(&n.properties, "valid_to").is_some_and(|v| !v.is_empty()) {
                continue;
            }
            if let Some(sid) = text(&n.properties, "subject_id") {
                by_subject
                    .entry(sid.to_string())
                    .or_default()
                    .push(n.id.clone());
            }
            open_facts.insert(n.id.clone(), n);
        }
    }
    let mut candidates: BTreeMap<String, UnclaimedFinding> = BTreeMap::new();
    for subject in &subjects {
        let mut reached: BTreeSet<String> = BTreeSet::new();
        for id in by_subject.get(subject).into_iter().flatten() {
            reached.insert(id.clone());
        }
        for l in out_of(view, subject, names::link::HAS_TEMPORAL_FACT)? {
            reached.insert(l.to);
        }
        for l in into(view, subject, names::link::ABOUT_ENTITY)? {
            reached.insert(l.from);
        }
        for fact_id in reached {
            let Some(n) = open_facts.get(&fact_id) else {
                continue;
            };
            // One that was withdrawn is no finding, and a claim that was withdrawn is none (the owner's word of
            // 2026-12-23).
            let claimed = stands.far_ends(&fact_id, names::link::INVALIDATES)?;
            if !claimed.stand.is_empty() || stands.is_withdrawn(&fact_id)? {
                continue;
            }
            let entry = candidates
                .entry(fact_id.clone())
                .or_insert_with(|| UnclaimedFinding {
                    finding_id: fact_id.clone(),
                    name: text(&n.properties, "name").map(str::to_string),
                    valid_from: text(&n.properties, "valid_from").map(str::to_string),
                    reached_via: Vec::new(),
                });
            entry.reached_via.push(subject.clone());
        }
    }
    for c in candidates.values_mut() {
        c.reached_via.sort();
        c.reached_via.dedup();
    }
    Ok(UnclaimedFindings {
        candidates: candidates.into_values().collect(),
        subjects_examined: subjects.len(),
        unknown_events,
        changed_nothing_named,
    })
}
