//! The verdict of a budget: whether the contributions a Constraint's CONSTRAINS links state cross its limit,
//! judged by the sum, the heaviest dependency path or the worst single part, as the Constraint's `composition`
//! says. The key performance parameter check and the open breaches check read it.
//!
//! Drawn from reflow2 0.105.0's `budget.rs` (`budget_report` and `worst_path`): the parts of the report those two
//! checks and `closure_report` read, worked out as reflow2 works them out. Of the notes the report explains itself
//! with, only the one `closure_report` says is carried: why a budget with no total to judge has none
//! (`cannot_be_judged`), in reflow2's words, its `depends_on` named as the `draw_edges` item it is here (interface 10,
//! rule 7). The others are not carried; no check says them (the owner's word of 2026-12-13).
//!
//! The numbers are added and compared exactly, as the decimals they were written as ([`super::decimal`]), where reflow2
//! adds them in binary and reads 0.1 and 0.2 as over a limit of 0.3 (the owner's word of 2026-12-31).

use schema::names;
use std::collections::BTreeMap;

use super::common::{into, out_of, text};
use super::decimal::Exact;
use super::stands::Stands;
use crate::check::ChecksError;
use graph::Value;

/// How a budget reads (reflow2's `BudgetVerdict`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Verdict {
    Within,
    Exceeded,
    Incomplete,
    Ungated,
}

/// One record a budget's Constraint CONSTRAINS, with what the link says it contributes.
#[derive(Debug, Clone)]
pub(crate) struct Contributor {
    pub node_id: String,
    pub contribution: Option<f64>,
    pub unit: Option<String>,
    pub basis: Option<String>,
    pub measured_at: Option<String>,
    pub source: Option<String>,
}

/// What the two checks read of reflow2's `BudgetReport`.
#[derive(Debug, Clone)]
pub(crate) struct Report {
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
    /// How far the judged total is inside the limit, exactly; below zero when it is crossed.
    left: Option<Exact>,
    /// The worst part, when the budget is judged on each part.
    pub judged_part: Option<String>,
    /// The contributors that state no contribution, by id.
    pub unstated: Vec<String>,
    /// The contributors whose unit is not the budget's, by id.
    pub unit_mismatched: Vec<String>,
    /// Why there is no total to judge, when there is none (reflow2's `composition_note` in those three cases).
    pub cannot_be_judged: Option<String>,
}

impl Report {
    /// How much of the limit is left, below zero when it is crossed.
    pub(crate) fn left(&self) -> Option<f64> {
        self.left.map(Exact::nearest)
    }

    /// Whether at least `margin` of the limit is left; none when nothing is judged against a limit.
    pub(crate) fn keeps(&self, margin: f64) -> Option<bool> {
        Some(self.left? >= Exact::of(margin)?)
    }
}

/// A text property of a link or record, owned.
fn owned(properties: &graph::Properties, key: &str) -> Option<String> {
    text(properties, key).map(str::to_string)
}

/// A number a link or record states.
fn number(properties: &graph::Properties, key: &str) -> Option<f64> {
    properties
        .get(key)
        .and_then(Value::as_f64)
        .filter(|n| n.is_finite())
}

/// The budget of the Constraint `c` (reflow2's `budget_report`). A contributor that is withdrawn or dropped adds nothing
/// and is not in it (the owner's word of 2026-12-23).
pub(crate) fn report(stands: Stands<'_>, c: &graph::Record) -> Result<Report, ChecksError> {
    let view = stands.view();
    let limit = number(&c.properties, "limit");
    let direction = owned(&c.properties, "direction").unwrap_or_else(|| "maximum".to_string());
    let mut contributors = Vec::new();
    for l in out_of(view, &c.id, names::link::CONSTRAINS)? {
        if stands.not_wanted(&l.to)?.is_some() {
            continue;
        }
        contributors.push(Contributor {
            node_id: l.to.clone(),
            contribution: number(&l.properties, "contribution"),
            unit: owned(&l.properties, "unit"),
            basis: owned(&l.properties, "basis"),
            measured_at: owned(&l.properties, "measured_at"),
            source: owned(&l.properties, "source"),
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
    let total = comparable
        .iter()
        .filter_map(|p| p.contribution.and_then(Exact::of))
        .fold(Exact::ZERO, Exact::plus);
    let unstated: Vec<String> = contributors
        .iter()
        .filter(|p| p.contribution.is_none())
        .map(|p| p.node_id.clone())
        .collect();
    let mut basis_coverage: BTreeMap<String, usize> = BTreeMap::new();
    for p in contributors.iter().filter(|p| p.contribution.is_some()) {
        *basis_coverage
            .entry(p.basis.clone().unwrap_or_else(|| "estimated".to_string()))
            .or_insert(0) += 1;
    }
    let (worst_path, worst_path_total, path_note) = worst_path(stands, &comparable, &direction)?;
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
    let (judged_on, judged, cannot_be_judged) = match composition.as_deref() {
        Some("each") => match &worst_part {
            None => (
                "each",
                None,
                Some(
                    "composition: each — every part meets the limit on its own, and no part has a stated reading \
                     yet, so there is nothing to judge: the verdict is incomplete, never a breach nobody measured. \
                     State each part's reading on its CONSTRAINS edge (`contribution`)."
                        .to_string(),
                ),
            ),
            Some((_, v)) => ("each", Exact::of(*v), None),
        },
        Some("path") if direction == "minimum" => (
            "path",
            None,
            Some(
                "composition: path is declared, but a path total is defined for a MAXIMUM budget only (the \
                 heaviest dependency path) and this budget is a minimum, so no numeric verdict is honest. Declare \
                 `composition: sum`, or set `direction: maximum`."
                    .to_string(),
            ),
        ),
        Some("path") if worst_path.is_empty() => (
            "path",
            None,
            Some(format!(
                "composition: path is declared, but no path total can be computed: {path_note}. Draw DEPENDS_ON \
                 among the contributors (a `draw_edges` item `depends_on`) so their chain is known, or declare \
                 `composition: sum`. No numeric verdict is honest until then: reading unjoined parts as parallel \
                 branches would take the largest one alone and under-count a maximum."
            )),
        ),
        Some("path") => ("path", Some(worst_path_total), None),
        _ => ("sum", Some(total), None),
    };
    let open = !unstated.is_empty() || !unit_mismatched.is_empty();
    let none_stated = !comparable.iter().any(|p| p.contribution.is_some());
    let left = match (limit.and_then(Exact::of), judged) {
        (Some(limit), Some(judged)) if direction == "minimum" => Some(judged.less(limit)),
        (Some(limit), Some(judged)) => Some(limit.less(judged)),
        _ => None,
    };
    let crossed = left.is_some_and(|left| left < Exact::ZERO);
    let verdict = match (limit, judged) {
        (None, _) => Verdict::Ungated,
        (Some(_), _) if direction == "setpoint" => Verdict::Ungated,
        (Some(_), None) => Verdict::Incomplete,
        (Some(_), Some(_)) if direction == "minimum" && judged_on != "each" => {
            if !crossed {
                Verdict::Within
            } else if open || none_stated {
                Verdict::Incomplete
            } else {
                Verdict::Exceeded
            }
        }
        (Some(_), Some(_)) => {
            if crossed {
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
        total: total.nearest(),
        basis_coverage,
        verdict,
        judged_on,
        judged_total: judged.map(Exact::nearest),
        left,
        judged_part: if judged_on == "each" {
            worst_part.map(|(id, _)| id)
        } else {
            None
        },
        unstated,
        unit_mismatched,
        cannot_be_judged,
    })
}

/// The heaviest dependency path through the contributors of a maximum budget, and its total: DEPENDS_ON between
/// them, and one that CONSUMES an Interface another PROVIDES depending on that one. Nothing for a minimum or a
/// setpoint, for contributors joined by no path, or for a cycle, each with reflow2's words on why (reflow2's
/// `worst_path`). An Interface that was withdrawn joins nothing.
fn worst_path(
    stands: Stands<'_>,
    contributors: &[Contributor],
    direction: &str,
) -> Result<(Vec<String>, Exact, String), ChecksError> {
    if direction == "minimum" || direction == "setpoint" {
        return Ok((
            Vec::new(),
            Exact::ZERO,
            "path analysis applies to maximum budgets; a minimum budget gates the total only, and a setpoint is \
             no budget"
                .into(),
        ));
    }
    let view = stands.view();
    let ids: Vec<&str> = contributors.iter().map(|p| p.node_id.as_str()).collect();
    let member = |id: &str| ids.contains(&id);
    let value: BTreeMap<&str, Exact> = contributors
        .iter()
        .filter_map(|p| Some((p.node_id.as_str(), Exact::of(p.contribution?)?)))
        .collect();
    let mut arcs: Vec<(String, String)> = Vec::new();
    for id in &ids {
        for l in out_of(view, id, names::link::DEPENDS_ON)? {
            if member(&l.to) && l.from != l.to {
                arcs.push((l.from, l.to));
            }
        }
        for interface in stands.near_ends(id, names::link::CONSUMES)?.stand {
            for p in into(view, &interface, names::link::PROVIDES)? {
                if member(&p.from) && p.from != *id {
                    arcs.push(((*id).to_string(), p.from));
                }
            }
        }
    }
    arcs.sort();
    arcs.dedup();
    if arcs.is_empty() {
        return Ok((
            Vec::new(),
            Exact::ZERO,
            "contributors form no dependency path; the total is the only rollup".into(),
        ));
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
        let stuck: Vec<&str> = ids
            .iter()
            .filter(|i| !order.contains(*i))
            .copied()
            .collect();
        return Ok((
            Vec::new(),
            Exact::ZERO,
            format!(
                "contributors {} depend on each other in a cycle — a longest path is undefined there, so no path \
                 claim is made",
                stuck.join(", ")
            ),
        ));
    }
    let mut best: BTreeMap<&str, (Exact, Vec<String>)> = BTreeMap::new();
    for n in &order {
        let Some(v) = value.get(n) else { continue };
        let mut incoming_best: Option<(Exact, Vec<String>)> = None;
        for (a, b) in &arcs {
            if b == n
                && let Some((s, p)) = best.get(a.as_str())
                && incoming_best.as_ref().is_none_or(|(bs, _)| s > bs)
            {
                incoming_best = Some((*s, p.clone()));
            }
        }
        let (base, mut path) = incoming_best.unwrap_or((Exact::ZERO, Vec::new()));
        path.push((*n).to_string());
        best.insert(n, (base.plus(*v), path));
    }
    let (total, path) = best
        .into_values()
        .max_by(|(a, pa), (b, pb)| a.cmp(b).then(pb.cmp(pa)))
        .unwrap_or((Exact::ZERO, Vec::new()));
    let skipped = ids.iter().filter(|i| !value.contains_key(*i)).count();
    let note = if skipped > 0 {
        format!(
            "{skipped} contributor(s) state no contribution and cannot lie on a scored path — the worst path is \
             over the stated ones only"
        )
    } else {
        "worst dependency path by stated contribution".to_string()
    };
    Ok((path, total, note))
}
