//! `detect_gaps`' report (detailed design 7, section 3, "`detect_gaps` with a region"): the findings of the whole
//! design, or of one part of it, and the findings a `parks` ruling can clear.
//!
//! A region is the seed's contained records (and, for a Project, the lines of reasoning it holds), and what a change
//! to them reaches to the depth asked, by `propagate_from`'s walk without its ranking (choice C2). Every check runs,
//! and the findings that touch the region are kept, with what was left out counted beside them.
//!
//! Drawn from reflow2 0.105.0's `scope.rs` (`DEFAULT_SCOPE_DEPTH`, `SCOPE_IS_BARELY_NARROWER_AT`, `Scoped`,
//! `scope_region`, `reasoning_held_by`, `containment_closure`, `detect_gaps_in_scope`,
//! `detect_gaps_in_scope_within`, `require_scope`) and `heal.rs` (`PARKING_READERS`, `parks_route`).

use schema::names;
use std::collections::BTreeSet;

use graph::Reader;
use serde::Serialize;

use crate::ChecksError;
use crate::finding::{Finding, Scope};
use crate::gaps::stands::Stands;
use crate::reports::propagate::reached;
use crate::size::{NARROW_THE_SCOPE, ReplyBudget, Row, cut_to_size};

/// The depth a region reaches unless asked.
pub const DEFAULT_SCOPE_DEPTH: usize = 2;

/// Over this share of the findings that could be in any region, a region's answer says it is barely narrower than
/// the whole design's.
pub(crate) const SCOPE_IS_BARELY_NARROWER_AT: f64 = 0.5;

/// The finding names a `parks` ruling clears, in reflow2's order: the ten gap checks that read one, and the defect
/// check `orphan_node`, which comes with the defect checks.
pub const PARKING_READERS: [&str; 11] = [
    "decision_overtaken_by_promotion",
    "defect_overtaken_by_change",
    "fix_without_recorded_cause",
    "open_breach",
    "orphan_node",
    "prohibition_in_prose",
    "settled_decision_named_open",
    "unallocated_component",
    "unlinked_intent",
    "unreviewed_ideas",
    "unsatisfied_requirement",
];

/// The one sentence that tells a reader how to say a state is deliberate, and which findings the ruling quiets.
///
/// reflow2's sentence also says a parked record "is then counted in `swept.parked`", a field of `detect_defects`'
/// reply, a tool flo2-core does not keep, so that clause is left out (interface 10, rule 7). The clause on
/// `closure_report`'s traceability leg was held until that tool was served, and is back (build 5 step 9; the
/// owner's word of 2026-12-13).
pub fn parks_route() -> &'static str {
    static ROUTE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    ROUTE.get_or_init(|| {
        format!(
            "IF THIS STATE IS DELIBERATE, THE DESIGN CAN SAY SO instead of leaving it to be inferred: \
             `governed_by(<this node>, <an ACCEPTED Decision that says why>, ruling: \"parks\")` records it as \
             parked, and it is then no longer listed as open. A proposed Decision cannot park anything — a musing \
             must not suppress a finding. The same ruling is read by exactly these findings: {} — and by \
             closure_report's traceability leg, which counts a parked requirement as parked, never as a hole.",
            PARKING_READERS.join(", ")
        )
    })
}

/// Whether findings of this name can be cleared by a `parks` ruling.
pub fn parks(gap_source: &str) -> bool {
    PARKING_READERS.contains(&gap_source)
}

/// Whether `seed` names a record of this design, under any type.
pub fn holds(view: &dyn Reader, seed: &str) -> Result<bool, ChecksError> {
    Ok(!matches!(view.record_by_id(seed)?, graph::ById::Absent))
}

/// The region of `seed` at `depth`: its contained records, the lines of reasoning a Project holds, and what a change
/// to them reaches (reflow2's `scope_region`).
pub fn region(
    view: &dyn Reader,
    seed: &str,
    depth: usize,
) -> Result<BTreeSet<String>, ChecksError> {
    let mut owned = containment_closure(view, seed)?;
    if view.record(names::record::PROJECT, seed)?.is_some() {
        owned.extend(reasoning_held_by(view, seed)?);
    }
    let seeds: Vec<String> = owned.iter().cloned().collect();
    let radius = reached(view, &seeds, depth)?;
    owned.extend(radius);
    Ok(owned)
}

/// The records `seed` contains, itself and down every CONTAINS link (reflow2's `containment_closure`).
fn containment_closure(view: &dyn Reader, seed: &str) -> Result<BTreeSet<String>, ChecksError> {
    let mut owned = BTreeSet::from([seed.to_string()]);
    let mut queue = vec![seed.to_string()];
    while let Some(id) = queue.pop() {
        for link in view.links_out(&id, Some(names::link::CONTAINS))? {
            let to = link?.to;
            if owned.insert(to.clone()) {
                queue.push(to);
            }
        }
    }
    Ok(owned)
}

/// The steps of reasoning, their premises and conclusions, and what attacks any of them, that no other Project
/// contains: the reasoning a Project holds (reflow2's `reasoning_held_by`).
fn reasoning_held_by(view: &dyn Reader, project: &str) -> Result<BTreeSet<String>, ChecksError> {
    let mut elsewhere: BTreeSet<String> = BTreeSet::new();
    for p in view.records_of_type(names::record::PROJECT)? {
        let p = p?;
        // A Project that was withdrawn holds no reasoning of its own any more.
        if p.id != project && !Stands::of(view, None).is_withdrawn(&p.id)? {
            elsewhere.extend(containment_closure(view, &p.id)?);
        }
    }
    let mut held: BTreeSet<String> = BTreeSet::new();
    for step in view.records_of_type(names::record::INFERENCE)? {
        let step = step?;
        for link in view.links_in(&step.id, Some(names::link::PREMISE_OF))? {
            held.insert(link?.from);
        }
        let mut conclusion: Option<String> = None;
        for link in view.links_out(&step.id, Some(names::link::CONCLUDES))? {
            let to = link?.to;
            if conclusion.as_ref().is_none_or(|c| to < *c) {
                conclusion = Some(to);
            }
        }
        held.extend(conclusion);
        held.insert(step.id);
    }
    let mut attacks = Vec::new();
    for id in &held {
        for link in view.links_in(id, Some(names::link::CONTRADICTS))? {
            attacks.push(link?.from);
        }
    }
    held.extend(attacks);
    Ok(held
        .into_iter()
        .filter(|id| !elsewhere.contains(id))
        .collect())
}

/// One part of the design's findings, with what was left out counted (reflow2's `Scoped`).
#[derive(Debug, Clone, Serialize)]
pub struct Scoped {
    /// The seed asked for.
    pub scope: String,
    /// The depth asked for.
    pub depth: usize,
    /// How many records the region holds.
    pub region_size: usize,
    /// Said when the region is the seed alone and nothing was found, which is vacuous rather than clean.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Every open finding of the design.
    pub total: usize,
    /// How many touch the region.
    pub in_scope: usize,
    /// How many are about records, and touch none in the region.
    pub out_of_scope: usize,
    /// How many are about no record, and so in no region.
    pub unanchored: usize,
    /// Of those in the region, how many are about the whole design.
    pub project_level: usize,
    /// The share of the findings that could be in any region that are in this one.
    pub share_of_anchored: f64,
    /// Said when that share is over half.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub narrowing_note: Option<String>,
    /// What the reply left out to fit.
    pub budget: ReplyBudget,
    /// The findings in the region, in as much detail as fits.
    pub items: Vec<Row>,
}

/// The open findings `open`, in order, narrowed to the region `region` of `seed` at `depth` and cut to
/// `budget_chars` (reflow2's `detect_gaps_in_scope_within`).
pub fn in_scope(
    open: Vec<Finding>,
    seed: &str,
    depth: usize,
    region: &BTreeSet<String>,
    budget_chars: usize,
) -> Scoped {
    let total = open.len();
    let unanchored = open.iter().filter(|f| f.affected_ids.is_empty()).count();
    let items: Vec<Finding> = open
        .into_iter()
        .filter(|f| f.affected_ids.iter().any(|id| region.contains(id)))
        .collect();
    let project_level = items.iter().filter(|f| f.scope == Scope::Project).count();
    let in_scope = items.len();
    let out_of_scope = total.saturating_sub(unanchored).saturating_sub(in_scope);
    let anchored = in_scope + out_of_scope;
    let share_of_anchored = if anchored == 0 {
        0.0
    } else {
        in_scope as f64 / anchored as f64
    };
    let region_size = region.len();
    let note = (region_size == 1 && in_scope == 0).then(|| {
        format!(
            "`{seed}` has no edges, so this region is the seed alone and `in_scope: 0` is VACUOUS rather than clean — \
             nothing could have been found here. Bookkeeping nodes (DesignEpoch, Fragment, Snapshot) are islands in \
             the propagation walk; scope a Component, Capability or Project to ask a question that can have an \
             answer."
        )
    });
    let narrowing_note = (anchored > 0 && share_of_anchored > SCOPE_IS_BARELY_NARROWER_AT).then(|| {
        let pct = (share_of_anchored * 100.0).round() as u64;
        let threshold = (SCOPE_IS_BARELY_NARROWER_AT * 100.0).round() as u64;
        format!(
            "THIS ANSWER IS BARELY NARROWER THAN THE UNSCOPED ONE: {in_scope} of the {anchored} findings that could \
             have been in any scope are in this one ({pct}%, over the {threshold}% at which this is reported). A \
             region at depth {depth} that holds most of the design is not \"your part\" — every other seed will \
             return a similar number, so the figure cannot be read as a fact about THIS part. Try a smaller `depth`, \
             or read the unscoped answer and stop treating this as a narrowing."
        )
    });
    let list = cut_to_size(items, budget_chars, NARROW_THE_SCOPE);
    Scoped {
        scope: seed.to_string(),
        depth,
        region_size,
        note,
        total,
        in_scope,
        out_of_scope,
        unanchored,
        project_level,
        share_of_anchored,
        narrowing_note,
        budget: list.budget,
        items: list.items,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parking_sentence_names_every_reader_and_closure_reports_leg() {
        let s = parks_route();
        for name in PARKING_READERS {
            assert!(s.contains(name), "{name}");
        }
        assert!(s.contains("closure_report's traceability leg"));
        assert!(!s.contains("swept.parked"));
        assert!(parks("unsatisfied_requirement"));
        assert!(!parks("unrealized_capability"));
    }
}
