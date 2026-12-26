//! `closure_report`: does the design close, against a threshold its owner declared? Five legs, each read twice: for
//! the build (the top of the report) and for the design (`design`, beside it), against the same criterion.
//!
//! 1. Traceability: every live requirement traced. Build: delivered, by the delivery line's own reading. Design:
//!    satisfied by a capability allocated to a part with a check planned. A parked requirement is counted as parked.
//! 2. Budgets: every Constraint with a limit inside it, with its declared margin. The build also needs every
//!    numbered contribution measured.
//! 3. Seams: every coupling between parts declared on both sides.
//! 4. Decisions: nothing scheduled for a planned increment is governed by a decision still proposed.
//! 5. Provenance: no number without a source.
//!
//! A leg says what it swept, and one with nothing to run on has no share and does not close a criterion that counts
//! it. The threshold is declared, never defaulted: with none, the legs are shown and no verdict is given. It is a
//! report, never a gate.
//!
//! Drawn from reflow2 0.105.0's `closure.rs` (`closure_report`, `closure_reading`, the five `leg_*`,
//! `design_trace_gap_within`, `leg`), with its words. A requirement a step of reasoning concludes is delivered by
//! the step's rule, as every report here reads it.

use schema::names;
use std::collections::BTreeSet;

use graph::{Reader, Record, Value};
use serde::Serialize;
use views::Kept;

use crate::ChecksError;
use crate::gaps::budget::{self, Verdict};
use crate::gaps::common::{into, is_parked, out_of, text};
use crate::gaps::deliveries::Deliveries;
use crate::gaps::delivery::{Standing, Waiting};
use crate::gaps::quantity_provenance::sweep;
use crate::gaps::stands::{NotWanted, Stands, that_stands_of};
use crate::gaps::undeclared_seams::seam_sets;
use crate::reads::stands_elsewhere_for;
use crate::shared::live_records;

/// The five legs, in the order the report walks them (reflow2's `CLOSURE_LEGS`).
pub const CLOSURE_LEGS: [&str; 5] = [
    "traceability",
    "budgets",
    "seams",
    "decisions",
    "provenance",
];

/// How deep a decomposition is followed.
const DEPTH: usize = 64;

/// Which phase a reading is for (reflow2's `ClosurePhase`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ClosurePhase {
    /// Traced to a capability allocated to a part with a check planned; budgets close on estimates.
    Design,
    /// Delivered by built capabilities whose checks pass; budgets close on measured numbers.
    Build,
}

impl ClosurePhase {
    fn label(self) -> &'static str {
        match self {
            ClosurePhase::Design => "DESIGN phase",
            ClosurePhase::Build => "BUILD phase",
        }
    }
}

/// What the owner declared closure to mean (reflow2's `ClosureCriterion`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ClosureCriterion {
    /// Which legs count, in the owner's order.
    pub legs: Vec<String>,
    /// The share of each counted leg that must close, 0 to 100.
    pub threshold: f64,
}

/// The first thing that keeps the design from closing (reflow2's `ClosureHole`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ClosureHole {
    /// The leg.
    pub leg: String,
    /// The record or pair, where there is one.
    pub id: Option<String>,
    /// Why.
    pub why: String,
}

/// One leg's reading (reflow2's `ClosureLeg`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ClosureLeg {
    /// The leg.
    pub leg: String,
    /// The phase it was read for.
    pub phase: ClosurePhase,
    /// Whether the declared criterion counts it.
    pub counted: bool,
    /// How many it swept.
    pub swept: usize,
    /// How many an accepted ruling parks: out of `swept`, never a hole.
    pub parked: usize,
    /// How many of those swept close.
    pub closed: usize,
    /// `closed` of `swept` as a percentage; none when nothing was swept.
    pub share: Option<f64>,
    /// What was swept, in words.
    pub swept_note: String,
    /// The first that does not close, in order of id.
    pub worst: Option<ClosureHole>,
    /// Whether it meets the threshold; none when nothing was swept or no criterion is declared.
    pub closes: Option<bool>,
}

/// The verdict (reflow2's `ClosureVerdict`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ClosureVerdict {
    /// Every counted leg meets the threshold.
    Closes,
    /// A counted leg does not.
    DoesNotClose,
    /// The project declares no criterion.
    NoClosureCriterionStated,
}

/// One phase's reading (reflow2's `ClosureReading`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ClosureReading {
    /// The phase.
    pub phase: ClosurePhase,
    /// The five legs.
    pub legs: Vec<ClosureLeg>,
    /// The verdict.
    pub verdict: ClosureVerdict,
    /// The first counted leg, in declared order, that does not close.
    pub first_hole: Option<ClosureHole>,
    /// The verdict in words.
    pub note: String,
}

/// The report (reflow2's `ClosureReport`): the build reading at the top, the design reading beside it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ClosureReport {
    /// The project whose criterion is read, or the first.
    pub project_id: Option<String>,
    /// Always `build`.
    pub phase: ClosurePhase,
    /// The declared criterion.
    pub criterion: Option<ClosureCriterion>,
    /// The build reading's legs.
    pub legs: Vec<ClosureLeg>,
    /// The build reading's verdict.
    pub verdict: ClosureVerdict,
    /// The build reading's first hole.
    pub first_hole: Option<ClosureHole>,
    /// The build reading's verdict in words.
    pub note: String,
    /// The design reading, never a substitute for the build verdict.
    pub design: ClosureReading,
}

/// Whether `id` is a review record.
fn is_review(id: &str) -> bool {
    id.starts_with("decision:ack:")
}

/// The report (reflow2's `closure_report`).
pub fn closure_report(view: &dyn Reader, views: &dyn Kept) -> Result<ClosureReport, ChecksError> {
    // Two readings of every requirement, function and budget, each at its links.
    view.hold_links();
    let mut projects = live_records(view, views, names::record::PROJECT)?;
    projects.sort_by(|a, b| a.id.cmp(&b.id));
    let mut project_id = projects.first().map(|p| p.id.clone());
    let mut criterion: Option<ClosureCriterion> = None;
    for p in &projects {
        let legs: Vec<String> = match p.properties.get("closure_legs") {
            Some(Value::List(items)) => items
                .iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect(),
            _ => Vec::new(),
        };
        let threshold = p
            .properties
            .get("closure_threshold")
            .and_then(Value::as_f64);
        if let (false, Some(threshold)) = (legs.is_empty(), threshold) {
            project_id = Some(p.id.clone());
            criterion = Some(ClosureCriterion { legs, threshold });
            break;
        }
    }
    let build = reading(view, views, ClosurePhase::Build, criterion.as_ref())?;
    let design = reading(view, views, ClosurePhase::Design, criterion.as_ref())?;
    Ok(ClosureReport {
        project_id,
        phase: ClosurePhase::Build,
        criterion,
        legs: build.legs,
        verdict: build.verdict,
        first_hole: build.first_hole,
        note: build.note,
        design,
    })
}

/// One phase's reading against the declared criterion, or none (reflow2's `closure_reading`).
fn reading(
    view: &dyn Reader,
    views: &dyn Kept,
    phase: ClosurePhase,
    criterion: Option<&ClosureCriterion>,
) -> Result<ClosureReading, ChecksError> {
    let counted = |leg: &str| criterion.is_some_and(|c| c.legs.iter().any(|l| l == leg));
    let threshold = criterion.map(|c| c.threshold);
    let mut legs = vec![
        traceability(view, views, phase)?,
        budgets(view, views, phase)?,
        seams(view, views, phase)?,
        decisions(view, views, phase)?,
        provenance(view, views, phase)?,
    ];
    for leg in &mut legs {
        leg.counted = counted(&leg.leg);
        leg.closes = match (threshold, leg.share) {
            (Some(t), Some(share)) if leg.counted => Some(share + 1e-9 >= t),
            _ => None,
        };
    }
    let label = phase.label();
    let about = match phase {
        ClosurePhase::Build => {
            "requirements delivered by built capabilities whose checks pass, and budgets closing on measured numbers"
        }
        ClosurePhase::Design => {
            "requirements traced to capabilities allocated to a part with a check planned, and budgets closing on \
             estimates that carry their basis"
        }
    };
    let disclaimer = match phase {
        ClosurePhase::Build => {
            "This is the design's own chain — intent, budgets, seams, decisions and sources as recorded — and \
             says nothing about whether the built thing does what its users need."
        }
        ClosurePhase::Design => {
            "This reading says nothing about whether anything is built or works: that is the top-level BUILD \
             reading, which this never replaces."
        }
    };
    let (verdict, first_hole, note) = match criterion {
        None => (
            ClosureVerdict::NoClosureCriterionStated,
            None,
            format!(
                "{label} — No closure criterion stated: the project has not declared which legs count or what \
                 share of each must close (set_closure_criterion). The legs are computed and shown; no verdict is \
                 offered in place of the owner's word, and no default stands in for it."
            ),
        ),
        Some(c) => {
            let mut hole: Option<ClosureHole> = None;
            for name in &c.legs {
                let Some(leg) = legs.iter().find(|l| &l.leg == name) else {
                    continue;
                };
                match leg.closes {
                    Some(true) => {}
                    Some(false) => {
                        hole = Some(leg.worst.clone().unwrap_or(ClosureHole {
                            leg: leg.leg.clone(),
                            id: None,
                            why: format!(
                                "{:.0}% of {} closes; the criterion asks {:.0}%",
                                leg.share.unwrap_or(0.0),
                                leg.swept_note,
                                c.threshold
                            ),
                        }));
                        break;
                    }
                    None => {
                        hole = Some(ClosureHole {
                            leg: leg.leg.clone(),
                            id: None,
                            why: format!(
                                "nothing to run on — {}; a leg the criterion counts cannot read as closed with \
                                 nothing swept",
                                leg.swept_note
                            ),
                        });
                        break;
                    }
                }
            }
            match hole {
                None => (
                    ClosureVerdict::Closes,
                    None,
                    format!(
                        "{label} — Closes: every counted leg ({}) meets {:.0}%, read as {about}. {disclaimer}",
                        c.legs.join(", "),
                        c.threshold
                    ),
                ),
                Some(h) => (
                    ClosureVerdict::DoesNotClose,
                    Some(h.clone()),
                    format!(
                        "{label} — Does not close: the first hole is on {} — {}. A report, not a gate: a release \
                         may still be cut, and the release report will say the design did not close. {disclaimer}",
                        h.leg, h.why
                    ),
                ),
            }
        }
    };
    Ok(ClosureReading {
        phase,
        legs,
        verdict,
        first_hole,
        note,
    })
}

/// The traceability leg (reflow2's `leg_traceability`).
fn traceability(
    view: &dyn Reader,
    views: &dyn Kept,
    phase: ClosurePhase,
) -> Result<ClosureLeg, ChecksError> {
    let mut reqs = live_records(view, views, names::record::REQUIREMENT)?;
    reqs.sort_by(|a, b| a.id.cmp(&b.id));
    let deliveries = Deliveries::of(view, Some(views));
    let (mut swept, mut closed, mut parked) = (0usize, 0usize, 0usize);
    let mut worst: Option<ClosureHole> = None;
    for r in &reqs {
        if is_parked(view, &r.id)? {
            parked += 1;
            continue;
        }
        swept += 1;
        let gap: Option<String> = if text(&r.properties, "provenance") == Some("inferred") {
            Some(format!(
                "'{}' was inferred from what implements it, so its thread proves nothing",
                r.id
            ))
        } else {
            match phase {
                ClosurePhase::Build => why_not_delivered(&deliveries, &r.id)?,
                ClosurePhase::Design => design_trace_gap(view, views, &r.id, DEPTH)?
                    .map(|why| format!("'{}' is not traced for the design: {why}", r.id)),
            }
        };
        match gap {
            None => closed += 1,
            Some(why) => {
                if worst.is_none() {
                    worst = Some(ClosureHole {
                        leg: "traceability".into(),
                        id: Some(r.id.clone()),
                        why,
                    });
                }
            }
        }
    }
    let note = if parked > 0 {
        format!(
            "requirements: {swept} live, {parked} parked (a `parks` ruling says so; counted as parked, never as a \
             hole)"
        )
    } else {
        format!("requirements: {swept} live")
    };
    let mut l = leg(phase, "traceability", swept, closed, note, worst);
    l.parked = parked;
    Ok(l)
}

/// Why the requirement is not delivered, or nothing when it is: reflow2's words where nothing built and checked satisfies
/// it, and flo2-core's own where something does and its link says a part, or nothing, or it was withdrawn (interface 10,
/// section 8).
fn why_not_delivered(deliveries: &Deliveries<'_>, id: &str) -> Result<Option<String>, ChecksError> {
    let by = |waiting: &Waiting| match waiting.functions.is_empty() {
        true => format!("its piece(s) {}", waiting.pieces.join(", ")),
        false => waiting.functions.join(", "),
    };
    Ok(match deliveries.standing(id)? {
        // One that is wanted by nobody is not swept.
        Standing::Delivered(_) | Standing::NotWanted(_) => None,
        Standing::NotSaid(waiting) => Some(format!(
            "'{id}' is not said to be covered: nothing says whether {} is all of it",
            by(&waiting)
        )),
        Standing::InPart(waiting) => Some(format!(
            "'{id}' is covered in part: what is built and checked is said to cover a part of it ({})",
            by(&waiting)
        )),
        Standing::Not => {
            let gone = deliveries.gone_from(id)?;
            let mut why = Vec::new();
            let withdrawn = gone.withdrawn();
            if !withdrawn.is_empty() {
                why.push(format!(
                    "an accepted decision withdrew {}",
                    withdrawn.join(", ")
                ));
            }
            if !gone.dropped_pieces.is_empty() {
                why.push(format!(
                    "it was split into what was marked `dropped` ({})",
                    gone.dropped_pieces.join(", ")
                ));
            }
            Some(format!(
                "'{id}' has no capability that is built and currently checked{}{}",
                if why.is_empty() { "" } else { ": " },
                why.join(", and ")
            ))
        }
    })
}

/// Why a requirement is not traced for the design phase, or nothing when it is: a capability satisfies it that is
/// not withdrawn, is allocated to a part and has a check planned, on it or on the requirement, that is not withdrawn
/// either. A requirement split into others is traced when every one of them that stands is. One another design holds is
/// traced there (reflow2's `design_trace_gap_within`).
fn design_trace_gap(
    view: &dyn Reader,
    views: &dyn Kept,
    requirement_id: &str,
    depth: usize,
) -> Result<Option<String>, ChecksError> {
    if depth == 0 {
        return Ok(Some("its decomposition is too deep to follow".into()));
    }
    if stands_elsewhere_for(view, requirement_id)?.is_some() {
        return Ok(None);
    }
    let stands = Stands::of(view, Some(views));
    let planned = |id: &str| -> Result<bool, ChecksError> {
        Ok(!stands.far_ends(id, names::link::VERIFIES)?.stand.is_empty())
    };
    let requirement_checked = planned(requirement_id)?;
    let mut first_miss: Option<String> = None;
    let functions = stands.far_ends(requirement_id, names::link::SATISFIES)?;
    for cap in &functions.stand {
        let parts = stands.near_ends(cap, names::link::ALLOCATED_TO)?;
        let allocated = !parts.stand.is_empty();
        let but_for = that_stands_of(&parts);
        let checked = requirement_checked || planned(cap)?;
        let miss = match (allocated, checked) {
            (true, true) => return Ok(None),
            (false, false) => format!(
                "'{cap}' satisfies it but is not allocated to any part{but_for} and has no check planned"
            ),
            (false, true) => format!(
                "'{cap}' satisfies it and has a check planned, but is not allocated to any part{but_for}"
            ),
            (true, false) => {
                format!("'{cap}' satisfies it and is allocated, but has no check planned")
            }
        };
        if first_miss.is_none() {
            first_miss = Some(miss);
        }
    }
    let children = stands.pieces(requirement_id)?.stand;
    if !children.is_empty() {
        for child in &children {
            if let Some(why) = design_trace_gap(view, views, child, depth - 1)? {
                return Ok(Some(
                    first_miss.unwrap_or(format!("its part '{child}' is not traced: {why}")),
                ));
            }
        }
        return Ok(None);
    }
    Ok(Some(first_miss.unwrap_or_else(|| {
        "no capability satisfies it, so nothing is allocated and no check is planned".into()
    })))
}

/// The budgets leg (reflow2's `leg_budgets`).
fn budgets(
    view: &dyn Reader,
    views: &dyn Kept,
    phase: ClosurePhase,
) -> Result<ClosureLeg, ChecksError> {
    let mut cons = live_records(view, views, names::record::CONSTRAINT)?;
    cons.sort_by(|a, b| a.id.cmp(&b.id));
    let (mut swept, mut closed, mut with_margin) = (0usize, 0usize, 0usize);
    let mut worst: Option<ClosureHole> = None;
    for c in &cons {
        if c.properties.get("limit").and_then(Value::as_f64).is_none() {
            continue;
        }
        if text(&c.properties, "direction") == Some("setpoint") {
            continue;
        }
        swept += 1;
        let margin = c.properties.get("margin").and_then(Value::as_f64);
        if margin.is_some() {
            with_margin += 1;
        }
        let (ok, why) = budget_closes(view, views, c, margin, phase)?;
        if ok {
            closed += 1;
        } else if worst.is_none() {
            worst = Some(ClosureHole {
                leg: "budgets".into(),
                id: Some(c.id.clone()),
                why,
            });
        }
    }
    let note = format!("budgets: {swept} modelled, {with_margin} with a declared margin");
    Ok(leg(phase, "budgets", swept, closed, note, worst))
}

/// Whether one budget closes for the phase, and why not.
fn budget_closes(
    view: &dyn Reader,
    views: &dyn Kept,
    c: &Record,
    margin: Option<f64>,
    phase: ClosurePhase,
) -> Result<(bool, String), ChecksError> {
    let r = budget::report(Stands::of(view, Some(views)), c)?;
    let (ok, why) = match r.verdict {
        Verdict::Within => {
            let judged = r.judged_total.unwrap_or(r.total);
            match (margin, r.limit) {
                (Some(m), Some(limit)) => {
                    let inside = if r.direction == "minimum" {
                        judged >= limit + m
                    } else {
                        judged <= limit - m
                    };
                    if inside {
                        (true, String::new())
                    } else {
                        (
                            false,
                            format!(
                                "'{}' is within its limit ({}) but not its declared margin ({}): {} {}",
                                c.id, limit, m, r.judged_on, judged
                            ),
                        )
                    }
                }
                _ => (true, String::new()),
            }
        }
        Verdict::Exceeded => (
            false,
            format!(
                "'{}' is exceeded: {} {} against limit {}",
                c.id,
                r.judged_on,
                r.judged_total.unwrap_or(r.total),
                r.limit.unwrap_or(f64::NAN)
            ),
        ),
        Verdict::Incomplete if r.judged_total.is_none() => (
            false,
            format!(
                "'{}' cannot be judged: {}",
                c.id,
                r.cannot_be_judged.as_deref().unwrap_or_default()
            ),
        ),
        Verdict::Incomplete => (
            false,
            format!(
                "'{}' cannot be summed: {} contribution(s) unstated, {} in another unit",
                c.id,
                r.unstated.len(),
                r.unit_mismatched.len()
            ),
        ),
        Verdict::Ungated => (true, String::new()),
    };
    if !ok || phase != ClosurePhase::Build {
        return Ok((ok, why));
    }
    let numbered: Vec<&budget::Contributor> = r
        .contributors
        .iter()
        .filter(|p| p.contribution.is_some())
        .collect();
    let unmeasured: Vec<&str> = numbered
        .iter()
        .filter(|p| p.basis.as_deref() != Some("measured"))
        .map(|p| p.node_id.as_str())
        .collect();
    if unmeasured.is_empty() {
        return Ok((true, why));
    }
    Ok((
        false,
        format!(
            "'{}' closes only on estimates at build: {} of {} numbered contribution(s) are not measured ({}); the \
             build phase needs measured numbers",
            c.id,
            unmeasured.len(),
            numbered.len(),
            unmeasured.join(", ")
        ),
    ))
}

/// The seams leg (reflow2's `leg_seams`).
fn seams(
    view: &dyn Reader,
    views: &dyn Kept,
    phase: ClosurePhase,
) -> Result<ClosureLeg, ChecksError> {
    let (couplings, declared) = seam_sets(Stands::of(view, Some(views)))?;
    let covered = couplings.intersection(&declared).count();
    let worst = couplings
        .difference(&declared)
        .next()
        .map(|(a, b)| ClosureHole {
            leg: "seams".into(),
            id: Some(format!("{a} <-> {b}")),
            why: format!("'{a}' and '{b}' are coupled and no contract between them is declared"),
        });
    let note = format!(
        "seams: {} coupling(s) between parts, {} contract pair(s) declared",
        couplings.len(),
        declared.len()
    );
    Ok(leg(phase, "seams", couplings.len(), covered, note, worst))
}

/// The decisions leg (reflow2's `leg_decisions`).
fn decisions(
    view: &dyn Reader,
    views: &dyn Kept,
    phase: ClosurePhase,
) -> Result<ClosureLeg, ChecksError> {
    let mut epochs = live_records(view, views, names::record::DESIGN_EPOCH)?;
    epochs.sort_by(|a, b| a.id.cmp(&b.id));
    let mut items: BTreeSet<String> = BTreeSet::new();
    // What was withdrawn or dropped is not to be decided about any more; it is said beside the count.
    let stands = Stands::of(view, Some(views));
    let mut withdrawn: BTreeSet<String> = BTreeSet::new();
    let mut dropped: BTreeSet<String> = BTreeSet::new();
    let mut planned = 0usize;
    for ep in &epochs {
        if text(&ep.properties, "status").unwrap_or("arrived") != "planned" {
            continue;
        }
        planned += 1;
        for l in into(view, &ep.id, names::link::SCHEDULED_FOR)? {
            match stands.not_wanted(&l.from)? {
                Some(NotWanted::Withdrawn) => withdrawn.insert(l.from),
                Some(NotWanted::Dropped) => dropped.insert(l.from),
                None => items.insert(l.from),
            };
        }
    }
    let mut closed = 0usize;
    let mut worst: Option<ClosureHole> = None;
    for item in &items {
        let mut govs: Vec<String> = out_of(view, item, names::link::GOVERNED_BY)?
            .into_iter()
            .map(|l| l.to)
            .filter(|id| !is_review(id))
            .collect();
        govs.sort();
        let mut open_governor: Option<String> = None;
        for d in govs {
            if stands.decision_reading(&d, "proposed")?.is_some() {
                open_governor = Some(d);
                break;
            }
        }
        match open_governor {
            None => closed += 1,
            Some(d) => {
                if worst.is_none() {
                    worst = Some(ClosureHole {
                        leg: "decisions".into(),
                        id: Some(d.clone()),
                        why: format!(
                            "'{item}' is scheduled and governed by '{d}', which is still proposed"
                        ),
                    });
                }
            }
        }
    }
    let mut note = format!(
        "decisions: {} item(s) scheduled into {} planned increment(s)",
        items.len(),
        planned
    );
    for (n, says) in [(withdrawn.len(), "withdrawn"), (dropped.len(), "dropped")] {
        if n > 0 {
            note.push_str(&format!(", and {n} {says}"));
        }
    }
    Ok(leg(phase, "decisions", items.len(), closed, note, worst))
}

/// The provenance leg (reflow2's `leg_provenance`).
fn provenance(
    view: &dyn Reader,
    views: &dyn Kept,
    phase: ClosurePhase,
) -> Result<ClosureLeg, ChecksError> {
    let s = sweep(view, views)?;
    let worst = s.unsourced.first().map(|(id, what)| ClosureHole {
        leg: "provenance".into(),
        id: Some(id.clone()),
        why: format!("{what} has no source"),
    });
    let closed = s.quantities.saturating_sub(s.unsourced.len());
    let note = format!(
        "quantities: {} stated ({} limit(s) and their numbered contributions)",
        s.quantities, s.limits
    );
    Ok(leg(phase, "provenance", s.quantities, closed, note, worst))
}

/// A leg with its share (reflow2's `leg`).
fn leg(
    phase: ClosurePhase,
    name: &str,
    swept: usize,
    closed: usize,
    swept_note: String,
    worst: Option<ClosureHole>,
) -> ClosureLeg {
    ClosureLeg {
        leg: name.to_string(),
        phase,
        counted: false,
        swept,
        parked: 0,
        closed,
        share: (swept > 0).then(|| closed as f64 * 100.0 / swept as f64),
        swept_note,
        worst,
        closes: None,
    }
}
