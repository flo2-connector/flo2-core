//! Which settled choices bad news now stands behind, for `choices_in_doubt`: every failed run, check recorded
//! failing, unresolved drift and open defect finding, walked up the design to the accepted decisions that govern
//! what it reaches, each listed with the evidence and the path that led there.
//!
//! Drawn from reflow2 0.105.0's `doubt.rs` (`DoubtEvidence`, `BadNews`, `DecisionInDoubt`, `DoubtReport`,
//! `decisions_in_doubt`, `walk_up`, `held_up_under`), with its words and its field names, and reading what it
//! reads, but for what is withdrawn or dropped (the owner's word of 2026-12-23): a withdrawn check is no news and holds
//! nothing up, a drift or a finding about a record nobody wants any more is no news, nothing is walked through such a
//! record, and a withdrawn decision is in no doubt. reflow2 reads every one of them.
//!
//! What it does not do, as in reflow2: there is no threshold and no ranking (every such decision comes back, in id
//! order, and how much evidence stands behind one is shown and never sorted on); nothing is re-opened, which is the
//! owner's act; `held_up` is counted on every read and never stored; and the structural defects are not traced.

use std::collections::{BTreeMap, BTreeSet};

use schema::names;
use serde::Serialize;

use graph::{Properties, Reader};

use crate::ChecksError;
use crate::gaps::common::{into, out_of};
use crate::gaps::fix_sweep::finding_is_closed;
use crate::gaps::stands::Stands;
use views::Kept;

/// How one piece of bad news reaches the decision it is listed under (reflow2's `DoubtEvidence`). What the news
/// says is held once, in the report's `evidence`, by its id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DoubtEvidence {
    /// The record carrying the news.
    pub evidence_id: String,
    /// The walk from the evidence to the governed record, evidence first.
    pub via: Vec<String>,
}

/// One piece of bad news, stated once (reflow2's `BadNews`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BadNews {
    /// `failed_run`, `recorded_failing`, `drift` or `defect_finding`.
    pub kind: &'static str,
    /// Its name or summary.
    pub says: String,
}

/// A settled decision with bad news behind it (reflow2's `DecisionInDoubt`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DecisionInDoubt {
    /// The decision.
    pub decision_id: String,
    /// Its name, or its id when it has none.
    pub name: String,
    /// The bad news that reaches it, in the order found, each once.
    pub evidence: Vec<DoubtEvidence>,
    /// The checks under this decision that a real run compared and found passing. Counted on read.
    pub held_up: usize,
}

/// The report (reflow2's `DoubtReport`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DoubtReport {
    /// In decision-id order, and not by how much evidence.
    pub decisions: Vec<DecisionInDoubt>,
    /// Every piece of bad news that reached a decision, stated once.
    pub evidence: BTreeMap<String, BadNews>,
    /// How many pieces of each kind of bad news were found at all.
    pub evidence_found: BTreeMap<&'static str, usize>,
    /// The bad news that reached no accepted decision: news about a part of the design nobody has recorded a
    /// choice for.
    pub evidence_reaching_no_decision: Vec<String>,
    /// Which empty an empty answer is, or how to read a full one.
    pub note: String,
}

/// A text property, when it is text and not empty (reflow2's `prop`).
fn prop<'a>(properties: &'a Properties, key: &str) -> Option<&'a str> {
    properties
        .get(key)
        .and_then(graph::Value::as_str)
        .filter(|s| !s.is_empty())
}

/// How far up a piece of news is walked: two hops reach check → capability → requirement, and file →
/// capability → requirement, which is where the choices that shaped a thing are recorded.
const HOPS: usize = 2;

/// The links a piece of bad news climbs, from the thing that broke toward the intent it serves, in the order
/// they are tried.
const UPWARD: [&str; 5] = [
    names::link::VERIFIES,
    names::link::REALIZES,
    names::link::SATISFIES,
    names::link::ALLOCATED_TO,
    names::link::DEPENDS_ON,
];

/// Every record reachable from `start` along the upward links within the hops, each with the path that reached
/// it, `start` first (reflow2's `walk_up`). A record that is withdrawn or dropped is not reached, and nothing is reached
/// through it.
fn walk_up(stands: Stands<'_>, start: &str) -> Result<Vec<(String, Vec<String>)>, ChecksError> {
    let view = stands.view();
    let mut out = vec![(start.to_string(), vec![start.to_string()])];
    let mut seen: BTreeSet<String> = BTreeSet::from([start.to_string()]);
    let mut frontier = out.clone();
    for _ in 0..HOPS {
        let mut next = Vec::new();
        for (at, path) in &frontier {
            for link_type in UPWARD {
                for l in out_of(view, at, link_type)? {
                    if seen.insert(l.to.clone()) && stands.not_wanted(&l.to)?.is_none() {
                        let mut p = path.clone();
                        p.push(l.to.clone());
                        out.push((l.to.clone(), p.clone()));
                        next.push((l.to, p));
                    }
                }
            }
        }
        frontier = next;
    }
    Ok(out)
}

/// The checks under a decision that a real run compared and found passing: the checks that verify a record it
/// governs, and a governed check itself (reflow2's `held_up_under`).
fn held_up_under(
    view: &dyn Reader,
    views: &dyn Kept,
    decision_id: &str,
) -> Result<usize, ChecksError> {
    let stands = Stands::of(view, Some(views));
    let mut checks: BTreeSet<String> = BTreeSet::new();
    for g in into(view, decision_id, names::link::GOVERNED_BY)? {
        if stands.not_wanted(&g.from)?.is_some() {
            continue;
        }
        if view.record(names::record::VERIFICATION, &g.from)?.is_some() {
            checks.insert(g.from.clone());
        }
        for v in into(view, &g.from, names::link::VERIFIES)? {
            checks.insert(v.from);
        }
    }
    let mut n = 0;
    for c in checks {
        if let Some(v) = view.record(names::record::VERIFICATION, &c)?
            && prop(&v.properties, "last_reconciled_outcome") == Some("passed")
            && !stands.is_withdrawn(&c)?
        {
            n += 1;
        }
    }
    Ok(n)
}

const NOTHING_FOUND: &str = "No bad news found: no check has a failed run or a recorded failure, no drift is \
     unresolved, and no defect finding is open. That is what the design HOLDS — if no run has ever been fed back, \
     it is also what an untested design looks like; loop_status's loop_closure says which.";

const HOW_TO_READ: &str = "Every settled decision with any bad news behind it, in id order — not ranked, and no \
     threshold (Anthony, 2026-09-22). Nothing here is re-opened: re-opening mints a superseding Decision, and that \
     is the owner's act. `held_up` counts checks under the decision a real run found passing, computed now and \
     never stored.";

/// The report over the whole design.
pub fn choices_in_doubt(view: &dyn Reader, views: &dyn Kept) -> Result<DoubtReport, ChecksError> {
    let stands = Stands::of(view, Some(views));
    let mut found: BTreeMap<&'static str, usize> = BTreeMap::new();
    // Each piece of news: its kind, its id, what it says, and the record it is walked up from.
    let mut news: Vec<(&'static str, String, String, String)> = Vec::new();

    for v in view.records_of_type(names::record::VERIFICATION)? {
        let v = v?;
        let says = prop(&v.properties, "name").unwrap_or(&v.id).to_string();
        if prop(&v.properties, "last_reconciled_outcome") == Some("failed") {
            news.push(("failed_run", v.id.clone(), says, v.id));
        } else if prop(&v.properties, "status") == Some("failing") {
            news.push(("recorded_failing", v.id.clone(), says, v.id));
        }
    }
    for d in view.records_of_type(names::record::DRIFT_EVENT)? {
        let d = d?;
        if d.properties.get("resolved").and_then(graph::Value::as_bool) == Some(true) {
            continue;
        }
        let says = prop(&d.properties, "summary")
            .or_else(|| prop(&d.properties, "name"))
            .unwrap_or(&d.id)
            .to_string();
        for l in out_of(view, &d.id, names::link::DEPENDS_ON)? {
            news.push(("drift", d.id.clone(), says.clone(), l.to));
        }
    }
    for f in view.records_of_type(names::record::TEMPORAL_FACT)? {
        let f = f?;
        if prop(&f.properties, "fact_type") != Some("defect") || finding_is_closed(stands, &f)? {
            continue;
        }
        let Some(subject) = prop(&f.properties, "subject_id") else {
            continue;
        };
        let says = prop(&f.properties, "name")
            .or_else(|| prop(&f.properties, "statement"))
            .unwrap_or(&f.id)
            .to_string();
        news.push(("defect_finding", f.id.clone(), says, subject.to_string()));
    }

    let mut by_decision: BTreeMap<String, (String, Vec<DoubtEvidence>)> = BTreeMap::new();
    let mut catalogue: BTreeMap<String, BadNews> = BTreeMap::new();
    // One piece of news can be walked up from several records (a drift on two files): it reached a decision if
    // any of them did.
    let mut unreached: BTreeSet<String> = BTreeSet::new();
    let mut reached: BTreeSet<String> = BTreeSet::new();
    let mut counted: BTreeSet<(&'static str, String)> = BTreeSet::new();
    for (kind, id, says, anchor) in news {
        // News that was itself withdrawn, or is about something nobody wants any more, stands behind no choice.
        if stands.is_withdrawn(&id)? || stands.not_wanted(&anchor)?.is_some() {
            continue;
        }
        if counted.insert((kind, id.clone())) {
            *found.entry(kind).or_default() += 1;
        }
        let mut reached_any = false;
        for (governed, path) in walk_up(stands, &anchor)? {
            for g in out_of(view, &governed, names::link::GOVERNED_BY)? {
                let Some(decision) = stands.decision_reading(&g.to, "accepted")? else {
                    continue;
                };
                reached_any = true;
                let mut via = vec![id.clone()];
                if anchor != id {
                    via.push(anchor.clone());
                }
                via.extend(path.iter().skip(1).cloned());
                let (_, list) = by_decision.entry(decision.id.clone()).or_insert_with(|| {
                    (
                        prop(&decision.properties, "name")
                            .unwrap_or(&decision.id)
                            .to_string(),
                        Vec::new(),
                    )
                });
                if !list.iter().any(|e| e.evidence_id == id) {
                    list.push(DoubtEvidence {
                        evidence_id: id.clone(),
                        via,
                    });
                }
                catalogue.entry(id.clone()).or_insert_with(|| BadNews {
                    kind,
                    says: says.clone(),
                });
            }
        }
        if reached_any {
            reached.insert(id);
        } else {
            unreached.insert(id);
        }
    }

    let mut decisions = Vec::new();
    for (decision_id, (name, evidence)) in by_decision {
        decisions.push(DecisionInDoubt {
            held_up: held_up_under(view, views, &decision_id)?,
            decision_id,
            name,
            evidence,
        });
    }

    let note = if found.is_empty() {
        NOTHING_FOUND
    } else {
        HOW_TO_READ
    };
    Ok(DoubtReport {
        decisions,
        evidence: catalogue,
        evidence_found: found,
        evidence_reaching_no_decision: unreached.difference(&reached).cloned().collect(),
        note: note.to_string(),
    })
}
