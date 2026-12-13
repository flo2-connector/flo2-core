//! The verdict of a budget: whether the contributions a Constraint's CONSTRAINS links state cross its limit,
//! judged by the sum, the heaviest dependency path or the worst single part, as the Constraint's `composition`
//! says. The key performance parameter check and the open breaches check read it.
//!
//! Drawn from reflow2 0.105.0's `budget.rs` (`budget_report` and `worst_path`): the parts of the report those two
//! checks read, worked out as reflow2 works them out. The notes the report explains itself with are not carried;
//! no check says them (the owner's word of 2026-12-13).

use std::collections::BTreeMap;

use super::common::{into, out_of, text};
use crate::check::ChecksError;
use graph::{Value, View};

/// How a budget reads (reflow2's `BudgetVerdict`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Verdict {
    Within,
    Exceeded,
    Incomplete,
    Ungated,
}

/// One record a budget's Constraint CONSTRAINS, with what the link says it contributes.
#[derive(Debug, Clone)]
pub(super) struct Contributor {
    pub node_id: String,
    pub contribution: Option<f64>,
    pub unit: Option<String>,
    pub basis: Option<String>,
    pub measured_at: Option<String>,
}

/// What the two checks read of reflow2's `BudgetReport`.
#[derive(Debug, Clone)]
pub(super) struct Report {
    pub limit: Option<f64>,
    pub direction: String,
    /// By node id.
    pub contributors: Vec<Contributor>,
    pub total: f64,
    /// The basis of each stated contribution (`estimated` when none is said), counted.
    pub basis_coverage: BTreeMap<String, usize>,
    pub verdict: Verdict,
    pub judged_on: &'static str,
    pub judged_total: Option<f64>,
    /// The worst part, when the budget is judged on each part.
    pub judged_part: Option<String>,
}

/// A text property of a link or record, owned.
fn owned(properties: &graph::Properties, key: &str) -> Option<String> {
    text(properties, key).map(str::to_string)
}

/// The budget of the Constraint `c` (reflow2's `budget_report`).
pub(super) fn report(view: &View, c: &graph::Record) -> Result<Report, ChecksError> {
    let limit = c.properties.get("limit").and_then(Value::as_f64);
    let direction = owned(&c.properties, "direction").unwrap_or_else(|| "maximum".to_string());
    let mut contributors = Vec::new();
    for l in out_of(view, &c.id, "CONSTRAINS")? {
        contributors.push(Contributor {
            node_id: l.to.clone(),
            contribution: l.properties.get("contribution").and_then(Value::as_f64),
            unit: owned(&l.properties, "unit"),
            basis: owned(&l.properties, "basis"),
            measured_at: owned(&l.properties, "measured_at"),
        });
    }
    contributors.sort_by(|a, b| a.node_id.cmp(&b.node_id));
    let unit = owned(&c.properties, "unit");
    let unit_mismatched: Vec<String> = contributors
        .iter()
        .filter(|p| p.contribution.is_some())
        .filter(|p| matches!((&unit, &p.unit), (Some(cu), Some(u)) if cu != u))
        .map(|p| p.node_id.clone())
        .collect();
    let comparable: Vec<Contributor> = contributors
        .iter()
        .filter(|p| !unit_mismatched.contains(&p.node_id))
        .cloned()
        .collect();
    let total: f64 = comparable.iter().filter_map(|p| p.contribution).sum();
    let unstated = contributors.iter().any(|p| p.contribution.is_none());
    let mut basis_coverage: BTreeMap<String, usize> = BTreeMap::new();
    for p in contributors.iter().filter(|p| p.contribution.is_some()) {
        *basis_coverage
            .entry(p.basis.clone().unwrap_or_else(|| "estimated".to_string()))
            .or_insert(0) += 1;
    }
    let (worst_path, worst_path_total) = worst_path(view, &comparable, &direction)?;
    let mut worst_part: Option<(String, f64)> = None;
    for p in &comparable {
        let Some(v) = p.contribution else { continue };
        let worse = match &worst_part {
            None => true,
            Some((_, w)) if direction == "minimum" => v < *w,
            Some((_, w)) => v > *w,
        };
        if worse {
            worst_part = Some((p.node_id.clone(), v));
        }
    }
    let composition = owned(&c.properties, "composition");
    let (judged_on, judged_total) = match composition.as_deref() {
        Some("each") => ("each", worst_part.as_ref().map(|(_, v)| *v)),
        Some("path") if direction == "minimum" => ("path", None),
        Some("path") if worst_path.is_empty() => ("path", None),
        Some("path") => ("path", Some(worst_path_total)),
        _ => ("sum", Some(total)),
    };
    let open = unstated || !unit_mismatched.is_empty();
    let none_stated = !comparable.iter().any(|p| p.contribution.is_some());
    let verdict = match (limit, judged_total) {
        (None, _) => Verdict::Ungated,
        (Some(_), _) if direction == "setpoint" => Verdict::Ungated,
        (Some(_), None) => Verdict::Incomplete,
        (Some(l), Some(judged)) if direction == "minimum" && judged_on == "each" => {
            if judged < l {
                Verdict::Exceeded
            } else if open {
                Verdict::Incomplete
            } else {
                Verdict::Within
            }
        }
        (Some(l), Some(judged)) if direction == "minimum" => {
            if judged >= l {
                Verdict::Within
            } else if open || none_stated {
                Verdict::Incomplete
            } else {
                Verdict::Exceeded
            }
        }
        (Some(l), Some(judged)) => {
            if judged > l {
                Verdict::Exceeded
            } else if open {
                Verdict::Incomplete
            } else {
                Verdict::Within
            }
        }
    };
    Ok(Report {
        limit,
        direction,
        contributors,
        total,
        basis_coverage,
        verdict,
        judged_on,
        judged_total,
        judged_part: if judged_on == "each" {
            worst_part.map(|(id, _)| id)
        } else {
            None
        },
    })
}

/// The heaviest dependency path through the contributors of a maximum budget, and its total: DEPENDS_ON between
/// them, and one that CONSUMES an Interface another PROVIDES depending on that one. Nothing for a minimum or a
/// setpoint, for contributors joined by no path, or for a cycle (reflow2's `worst_path`).
fn worst_path(
    view: &View,
    contributors: &[Contributor],
    direction: &str,
) -> Result<(Vec<String>, f64), ChecksError> {
    if direction == "minimum" || direction == "setpoint" {
        return Ok((Vec::new(), 0.0));
    }
    let ids: Vec<&str> = contributors.iter().map(|p| p.node_id.as_str()).collect();
    let member = |id: &str| ids.contains(&id);
    let value: BTreeMap<&str, f64> = contributors
        .iter()
        .filter_map(|p| p.contribution.map(|v| (p.node_id.as_str(), v)))
        .collect();
    let mut arcs: Vec<(String, String)> = Vec::new();
    for id in &ids {
        for l in out_of(view, id, "DEPENDS_ON")? {
            if member(&l.to) && l.from != l.to {
                arcs.push((l.from, l.to));
            }
        }
        for c in out_of(view, id, "CONSUMES")? {
            for p in into(view, &c.to, "PROVIDES")? {
                if member(&p.from) && p.from != *id {
                    arcs.push(((*id).to_string(), p.from));
                }
            }
        }
    }
    arcs.sort();
    arcs.dedup();
    if arcs.is_empty() {
        return Ok((Vec::new(), 0.0));
    }
    let mut indeg: BTreeMap<&str, usize> = ids.iter().map(|i| (*i, 0)).collect();
    for (_, b) in &arcs {
        if let Some(d) = indeg.get_mut(b.as_str()) {
            *d += 1;
        }
    }
    let mut queue: Vec<&str> = indeg
        .iter()
        .filter(|(_, d)| **d == 0)
        .map(|(i, _)| *i)
        .collect();
    queue.sort();
    let mut order: Vec<&str> = Vec::new();
    while let Some(n) = queue.pop() {
        order.push(n);
        for (a, b) in &arcs {
            if a == n
                && let Some(d) = indeg.get_mut(b.as_str())
            {
                *d -= 1;
                if *d == 0 {
                    queue.push(b.as_str());
                    queue.sort();
                }
            }
        }
    }
    if order.len() < ids.len() {
        return Ok((Vec::new(), 0.0));
    }
    let mut best: BTreeMap<&str, (f64, Vec<String>)> = BTreeMap::new();
    for n in &order {
        let Some(v) = value.get(n) else { continue };
        let mut incoming_best: Option<(f64, Vec<String>)> = None;
        for (a, b) in &arcs {
            if b == n
                && let Some((s, p)) = best.get(a.as_str())
                && incoming_best.as_ref().is_none_or(|(bs, _)| s > bs)
            {
                incoming_best = Some((*s, p.clone()));
            }
        }
        let (base, mut path) = incoming_best.unwrap_or((0.0, Vec::new()));
        path.push((*n).to_string());
        best.insert(n, (base + v, path));
    }
    let (total, path) = best
        .into_values()
        .max_by(|(a, pa), (b, pb)| a.total_cmp(b).then(pb.cmp(pa)))
        .unwrap_or((0.0, Vec::new()));
    Ok((path, total))
}
