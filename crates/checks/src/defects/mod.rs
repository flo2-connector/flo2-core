//! The defect checks (detailed design 7; interface 6, section 8): what reflow2 0.105.0 calls structural defects,
//! one unit for each kind, each giving defects with reflow2's fields (decided 2026-12-02). No kept tool lists them
//! alone (`detect_defects` is not one of the 74): `loop_status` counts the open ones and says which touch new ground,
//! and `graph_report` counts them.
//!
//! Drawn from reflow2 0.105.0's `heal.rs`: `HealCategory`, `HealSeverity`, `HealIssue`, `HubMembership`, `issue_id`,
//! `annotate_hubs`, `all_defects` (the order, and the sort at its end), `open_defects` and `defect_acknowledgement`;
//! and `narrowing.rs` (`RefusedItem`, `StoredRefusal`, `RefusedBy`). The parts that read how a line of reasoning
//! stands are not carried (decided 2026-12-03): a contradiction reflow2 reads as a standing refutation or an attack
//! that does not stand, and a single point of a line of reasoning. Neither are the counts of what the sweep passed
//! over, which only `detect_defects` reports (interface 10, rule 7). Brought over in two parts (decided 2026-12-13):
//! the record checks, then the four that read the design's networks. [`ALL`] lists all eleven in reflow2's order.

pub(crate) mod circular_dependency;
pub(crate) mod contradiction;
pub(crate) mod dangling_reference;
pub(crate) mod dead_end;
pub(crate) mod duplicate;
pub(crate) mod orphan_node;
pub(crate) mod refused_by_schema;
pub(crate) mod single_point_of_failure;
pub(crate) mod unresolved_setup;
pub(crate) mod unthreaded_cluster;
pub(crate) mod untriaged_report;

mod common;
mod structure;

use std::collections::{BTreeMap, BTreeSet};

use graph::{Reader, fnv1a};
use serde::Serialize;
use views::Kept;

use crate::check::{ChecksError, Reading};
use crate::not_computed::NotComputed;
use crate::run::{Until, acknowledgement};
use crate::shared::Shared;

/// What kind of defect: reflow2's `HealCategory`, with the words its replies carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    /// A record linked to nothing it should be.
    OrphanNode,
    /// Two records said to contradict each other, with nothing resolving it.
    Contradiction,
    /// Two records a person said cover the same ground.
    Duplicate,
    /// A record that anticipates another, and nothing followed through.
    UnresolvedSetup,
    /// Records that no traceability link joins to the main body.
    UnthreadedCluster,
    /// A part whose loss splits the design into more pieces.
    SinglePointOfFailure,
    /// A component linked to nothing.
    DeadEnd,
    /// Parts that depend on each other in a loop.
    CircularDependency,
    /// A record or link naming a record the design does not hold.
    DanglingReference,
    /// A field report no finding was drawn from.
    UntriagedReport,
    /// A stored record or link the schema now refuses.
    RefusedBySchema,
}

impl Category {
    /// The word a reply carries.
    pub fn as_str(self) -> &'static str {
        match self {
            Category::OrphanNode => "orphan_node",
            Category::Contradiction => "contradiction",
            Category::Duplicate => "duplicate",
            Category::UnresolvedSetup => "unresolved_setup",
            Category::UnthreadedCluster => "unthreaded_cluster",
            Category::SinglePointOfFailure => "single_point_of_failure",
            Category::DeadEnd => "dead_end",
            Category::CircularDependency => "circular_dependency",
            Category::DanglingReference => "dangling_reference",
            Category::UntriagedReport => "untriaged_report",
            Category::RefusedBySchema => "refused_by_schema",
        }
    }
}

/// How serious: reflow2's `HealSeverity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    /// Must fix.
    Critical,
    /// Should fix.
    Warning,
    /// Nice to fix.
    Info,
}

/// A record named by more than one defect of the same kind, and by how many: so correlated defects do not read as
/// independent ones (reflow2's `HubMembership`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hub {
    /// The record.
    pub node_id: String,
    /// How many defects of this kind name it, two or more.
    pub in_findings: usize,
}

/// Which stored item the schema refuses (reflow2's `RefusedItem`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "item", rename_all = "snake_case")]
pub enum RefusedItem {
    /// A record.
    Node {
        /// Its type.
        node_type: String,
        /// Its id.
        node_id: String,
    },
    /// A link.
    Edge {
        /// Its type, as stored.
        edge_type: String,
        /// The type of the record it leaves.
        from_type: String,
        /// The record it leaves.
        from_id: String,
        /// The type of the record it enters.
        to_type: String,
        /// The record it enters.
        to_id: String,
    },
}

/// One rule that refuses a stored item, in a word a reader can act on (reflow2's `RefusedBy`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RefusedBy {
    /// `endpoint_pair`, `edge_type`, `node_type` or `property`.
    pub rule: &'static str,
    /// The property, for a `property` refusal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub property: Option<String>,
    /// The refusal in the words a write is refused with.
    pub refusal: String,
}

/// A stored item the schema refuses, every rule that refuses it, and what it may have meant (reflow2's
/// `StoredRefusal`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StoredRefusal {
    /// The item.
    #[serde(flatten)]
    pub item: RefusedItem,
    /// Every rule that refuses it.
    pub refused_by: Vec<RefusedBy>,
    /// The replacement the import names for a link, a proposal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replacement: Option<String>,
    /// The link types the schema models for the pair, when the pair or the type is refused.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub modelled_fits: Vec<String>,
}

/// One defect, with reflow2's field names and the same rules for leaving a field out (reflow2's `HealIssue`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Defect {
    /// `heal:` and 16 hex digits ([`defect_id`]).
    pub id: String,
    /// What kind.
    pub category: Category,
    /// How serious.
    pub severity: Severity,
    /// What was found, in reflow2's words.
    pub message: String,
    /// The repair, when an honest mechanical one exists.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_fix_type: Option<&'static str>,
    /// Why no mechanical repair exists, when none does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repair_is_a_judgement: Option<String>,
    /// The records it is about.
    pub affected_ids: Vec<String>,
    /// The records it names that other defects of its kind name too.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hubs: Vec<Hub>,
    /// For `refused_by_schema` alone: the item and what refuses it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refusal: Option<StoredRefusal>,
}

impl Defect {
    /// A defect about `affected`, its id from its kind and those records.
    pub fn new(
        category: Category,
        severity: Severity,
        message: String,
        suggested_fix_type: Option<&'static str>,
        repair_is_a_judgement: Option<String>,
        affected_ids: Vec<String>,
    ) -> Self {
        Defect {
            id: defect_id(category, &affected_ids),
            category,
            severity,
            message,
            suggested_fix_type,
            repair_is_a_judgement,
            affected_ids,
            hubs: Vec::new(),
            refusal: None,
        }
    }
}

/// A defect's id: `heal:` and the FNV-1a hash of its kind and its sorted records (reflow2's `issue_id`).
pub(crate) fn defect_id(category: Category, affected: &[String]) -> String {
    let mut ids = affected.to_vec();
    ids.sort();
    format!(
        "heal:{:016x}",
        fnv1a(&format!("{}|{}", category.as_str(), ids.join(",")))
    )
}

/// A defect check: a unit that reads a view and gives the defects of its kind.
pub trait DefectCheck: std::fmt::Debug + Sync {
    /// Its name, as a report names it when it did not run.
    fn name(&self) -> &'static str;
    /// The kind of defect it gives.
    fn category(&self) -> Category;
    /// Run it.
    fn run(&self, reading: &Reading<'_>) -> Result<Vec<Defect>, ChecksError>;
}

/// Every defect check, in the order reflow2's `all_defects` runs them.
pub static ALL: &[&dyn DefectCheck] = &[
    &dangling_reference::DanglingReference,
    &refused_by_schema::RefusedBySchema,
    &untriaged_report::UntriagedReport,
    &orphan_node::OrphanNode,
    &contradiction::Contradiction,
    &duplicate::Duplicate,
    &unresolved_setup::UnresolvedSetup,
    &unthreaded_cluster::UnthreadedCluster,
    &single_point_of_failure::SinglePointOfFailure,
    &circular_dependency::CircularDependency,
    &dead_end::DeadEnd,
];

/// What a run of defect checks found, and what it did not compute.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FoundDefects {
    /// Every defect, acknowledged or not, sorted by id, each with the records it shares with others of its kind.
    pub defects: Vec<Defect>,
    /// The checks that did not run, or did not finish.
    pub not_computed: Vec<NotComputed>,
}

/// Run `checks` in order on `view`, as [`crate::run_checks`] runs the gap checks: before each, whether the call was
/// stopped or its time used; a check that stops or fails is named in what was not computed and the rest go on; a
/// storage failure fails the run. Then the shared records marked and the defects sorted by id, as reflow2 ends its
/// sweep.
///
/// Asked for every defect check, the set kept with the view is answered when there is one, and a run that finished
/// is kept, as the gap checks' is (interface 6, section 8).
pub fn run_defects(
    view: &dyn Reader,
    views: &dyn Kept,
    checks: &[&dyn DefectCheck],
    until: Until,
    call: &str,
) -> Result<FoundDefects, ChecksError> {
    let every_check = std::ptr::eq(checks, ALL);
    if every_check && let Some(kept) = views::kept::<FoundDefects>(views, KEPT) {
        return Ok(FoundDefects::clone(&kept));
    }
    if every_check {
        view.hold_links();
    }
    let found = run_now(view, views, checks, until, call)?;
    if every_check && found.not_computed.is_empty() {
        views::keep(views, KEPT, std::sync::Arc::new(found.clone()));
    }
    Ok(found)
}

/// The name the defects of every defect check are kept under with their view.
const KEPT: &str = "checks: the defects of every defect check";

fn run_now(
    view: &dyn Reader,
    views: &dyn Kept,
    checks: &[&dyn DefectCheck],
    until: Until,
    call: &str,
) -> Result<FoundDefects, ChecksError> {
    let shared = Shared::new();
    let reading = Reading {
        view,
        views,
        shared: &shared,
    };
    let mut found = FoundDefects::default();
    for check in checks {
        let why_stopped = || {
            if view.is_stopped() {
                "caller_gone"
            } else {
                "budget"
            }
        };
        if view.is_stopped() || until.is_past() {
            found
                .not_computed
                .push(entry(*check, call, why_stopped(), false));
            continue;
        }
        match check.run(&reading) {
            Ok(d) => found.defects.extend(d),
            Err(ChecksError::Stopped) => {
                found
                    .not_computed
                    .push(entry(*check, call, why_stopped(), true))
            }
            Err(ChecksError::Failed { why, .. }) => {
                let mut e = entry(*check, call, "failed", true);
                e.what = format!("{} ({why})", e.what);
                found.not_computed.push(e);
            }
            Err(e @ ChecksError::Storage(_)) => return Err(e),
        }
    }
    annotate_hubs(&mut found.defects);
    found.defects.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(found)
}

fn entry(check: &dyn DefectCheck, call: &str, why: &str, started: bool) -> NotComputed {
    NotComputed {
        section: "defects".to_string(),
        what: format!("the {} check", check.name()),
        fields: vec![check.category().as_str().to_string()],
        call: call.to_string(),
        why: why.to_string(),
        started,
        stopped_at: format!("defects:{}", check.name()),
    }
}

/// The defects no accepted acknowledgement covers, in their order (reflow2's `open_defects`): an acknowledgement is
/// the decision `decision:ack:` and the defect's id, read as a finding's is.
pub fn open(view: &dyn Reader, defects: Vec<Defect>) -> Result<Vec<Defect>, ChecksError> {
    let mut out = Vec::with_capacity(defects.len());
    for d in defects {
        if acknowledgement(view, &d.id)?.is_none() {
            out.push(d);
        }
    }
    Ok(out)
}

/// Mark on each defect the records it names that other defects of its kind name too, most shared first, then by id
/// (reflow2's `annotate_hubs`). A record named twice by one defect is still one defect for it.
fn annotate_hubs(defects: &mut [Defect]) {
    let mut counts: BTreeMap<(Category, &str), usize> = BTreeMap::new();
    for d in defects.iter() {
        let mut seen = BTreeSet::new();
        for id in &d.affected_ids {
            if seen.insert(id.as_str()) {
                *counts.entry((d.category, id.as_str())).or_default() += 1;
            }
        }
    }
    let hubs: Vec<Vec<Hub>> = defects
        .iter()
        .map(|d| {
            let mut found: Vec<Hub> = d
                .affected_ids
                .iter()
                .filter_map(|id| {
                    let n = *counts.get(&(d.category, id.as_str()))?;
                    (n >= 2).then(|| Hub {
                        node_id: id.clone(),
                        in_findings: n,
                    })
                })
                .collect();
            found.sort_by(|a, b| {
                b.in_findings
                    .cmp(&a.in_findings)
                    .then_with(|| a.node_id.cmp(&b.node_id))
            });
            found
        })
        .collect();
    for (d, h) in defects.iter_mut().zip(hubs) {
        d.hubs = h;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_defect_id_is_its_kind_and_its_sorted_records() {
        let a = defect_id(Category::Duplicate, &["b".into(), "a".into()]);
        let b = defect_id(Category::Duplicate, &["a".into(), "b".into()]);
        assert_eq!(a, b);
        assert_eq!(a, format!("heal:{:016x}", fnv1a("duplicate|a,b")));
        assert_ne!(
            a,
            defect_id(Category::Contradiction, &["a".into(), "b".into()])
        );
    }

    #[test]
    fn a_record_shared_by_two_defects_of_a_kind_is_marked_on_both_and_not_across_kinds() {
        let d = |c, ids: &[&str]| {
            Defect::new(
                c,
                Severity::Warning,
                String::new(),
                None,
                None,
                ids.iter().map(|s| s.to_string()).collect(),
            )
        };
        let mut all = vec![
            d(Category::Duplicate, &["a", "b"]),
            d(Category::Duplicate, &["a", "c"]),
            d(Category::Contradiction, &["a", "b"]),
        ];
        annotate_hubs(&mut all);
        assert_eq!(
            all[0].hubs,
            vec![Hub {
                node_id: "a".into(),
                in_findings: 2
            }]
        );
        assert_eq!(all[1].hubs.len(), 1);
        assert!(all[2].hubs.is_empty());
    }

    #[test]
    fn a_defect_leaves_out_what_it_does_not_have() {
        let d = Defect::new(
            Category::DeadEnd,
            Severity::Warning,
            "m".into(),
            None,
            Some("why".into()),
            vec!["x".into()],
        );
        let v = serde_json::to_value(&d).unwrap();
        assert_eq!(v["category"], "dead_end");
        assert_eq!(v["severity"], "warning");
        assert!(v.get("suggested_fix_type").is_none());
        assert!(v.get("hubs").is_none());
        assert!(v.get("refusal").is_none());
    }
}
