//! Where the design's numbers came from. Every constraint's numeric limit and every numbered contribution to one is
//! swept: those that name no source, and the checks on a limit with no file that is the check. Asked only once a
//! numeric limit exists.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_quantity_provenance`) and `closure.rs`
//! (`quantity_provenance_sweep`), with their words and severities, except where they point to a tool: reflow2's
//! `constrains` is run here as a `draw_edges` item (interface 10, rule 7 and section 8).

use schema::names;
use std::collections::BTreeSet;

use graph::Value;

use super::common::{out_of, text};
use super::stands::Stands;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};

/// The quantity-provenance check.
#[derive(Debug)]
pub(crate) struct QuantityProvenance;

/// What the sweep read (reflow2's `QuantityProvenanceSweep`).
#[derive(Default)]
pub(crate) struct Sweep {
    /// Constraints carrying a numeric `limit`.
    pub limits: usize,
    /// Every stated number: the limits and the numbered contributions (`closure_report` reads it).
    pub quantities: usize,
    /// (affected id, what) for each number with no source, in sweep order.
    pub unsourced: Vec<(String, String)>,
    /// (check, constraint) for each check on a limit that no file IMPLEMENTS, once per check.
    pub checks_without_form: Vec<(String, String)>,
}

/// What is said of a number whose source is a record of the design that nobody wants any more.
const WITHDRAWN: &str = "an accepted decision withdrew its source";

/// The number `what`, when nothing says where it came from: no source is stated, or the one stated is the id of a
/// record that was withdrawn, which stands behind no number (the owner's word of 2026-12-23).
fn unsourced(
    stands: Stands<'_>,
    properties: &graph::Properties,
    key: &str,
    what: String,
) -> Result<Option<String>, ChecksError> {
    let source = text(properties, key).map(str::trim).unwrap_or_default();
    if source.is_empty() {
        return Ok(Some(what));
    }
    Ok(stands
        .is_withdrawn(source)?
        .then(|| format!("{what} ({WITHDRAWN} '{source}')")))
}

/// The one sweep behind the two findings and `closure_report`'s provenance leg (reflow2's
/// `quantity_provenance_sweep`).
pub(crate) fn sweep(
    view: &dyn graph::Reader,
    views: &dyn views::Kept,
) -> Result<Sweep, ChecksError> {
    let mut s = Sweep::default();
    let stands = Stands::of(view, Some(views));
    let mut checks_seen = BTreeSet::new();
    for c in live_records(view, views, names::record::CONSTRAINT)? {
        if c.properties.get("limit").and_then(Value::as_f64).is_none() {
            continue;
        }
        s.limits += 1;
        s.quantities += 1;
        let limit = format!("the limit of '{}'", c.id);
        if let Some(what) = unsourced(stands, &c.properties, "limit_source", limit)? {
            s.unsourced.push((c.id.clone(), what));
        }
        for l in out_of(view, &c.id, names::link::CONSTRAINS)? {
            if l.properties
                .get("contribution")
                .and_then(Value::as_f64)
                .is_none()
                || stands.not_wanted(&l.to)?.is_some()
            {
                continue;
            }
            s.quantities += 1;
            let contribution = format!("the contribution of '{}' to '{}'", l.to, c.id);
            if let Some(what) = unsourced(stands, &l.properties, "source", contribution)? {
                s.unsourced.push((l.to.clone(), what));
            }
        }
        // A withdrawn check judges nothing, and a withdrawn file is no form of one.
        for check in stands.far_ends(&c.id, names::link::VERIFIES)?.stand {
            if !checks_seen.insert(check.clone()) {
                continue;
            }
            let forms = stands.far_ends(&check, names::link::IMPLEMENTS)?;
            if forms.stand.is_empty() {
                s.checks_without_form.push((check, c.id.clone()));
            }
        }
    }
    Ok(s)
}

impl Check for QuantityProvenance {
    fn name(&self) -> &'static str {
        "quantity_provenance"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[
            FindingName::QuantityWithoutSource,
            FindingName::QuantityCheckWithoutExecutableForm,
        ]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let s = sweep(reading.view, reading.views)?;
        if s.limits == 0 {
            return Ok(Ran::Findings(Vec::new()));
        }
        let mut found = Vec::new();
        if !s.unsourced.is_empty() {
            let ids: BTreeSet<&str> = s.unsourced.iter().map(|(id, _)| id.as_str()).collect();
            let affected: Vec<String> = ids.into_iter().map(str::to_string).collect();
            found.push(Finding::new(
                FindingName::QuantityWithoutSource,
                Scope::Project,
                0.5,
                format!("{} quantity(ies) carry a number nobody has sourced", s.unsourced.len()),
                format!(
                    "A number with no source cannot be told from a made-up one. Say who or what each came from: \
                     add_constraint with `limit_basis` (measured / computed / asserted) and `limit_source`; a \
                     `draw_edges` item `constrains` with `source` beside the contribution. A tool that measured \
                     it, a check that computed it, or the person — or the agent — who asserted it are all real \
                     answers, and `asserted` by name is allowed: a proposal reads as a proposal. What is not \
                     allowed to pass unremarked is a number nobody owns. Unsourced: {}.",
                    s.unsourced
                        .iter()
                        .map(|(_, what)| what.clone())
                        .collect::<Vec<_>>()
                        .join("; ")
                ),
                affected,
                2,
                format!(
                    "{} numeric limit(s) swept with their contributions; {} number(s) name no source \
                     (Constraint.limit_source / CONSTRAINS.source absent{}).",
                    s.limits,
                    s.unsourced.len(),
                    match s.unsourced.iter().any(|(_, what)| what.contains(WITHDRAWN)) {
                        true => ", or naming a record that an accepted decision withdrew",
                        false => "",
                    }
                ),
            ));
        }
        if !s.checks_without_form.is_empty() {
            let mut affected: Vec<String> = s
                .checks_without_form
                .iter()
                .map(|(v, _)| v.clone())
                .collect();
            affected.sort();
            affected.dedup();
            found.push(Finding::new(
                FindingName::QuantityCheckWithoutExecutableForm,
                Scope::Project,
                0.45,
                format!(
                    "{} check(s) on a numeric limit have no form a tool can re-run",
                    affected.len()
                ),
                format!(
                    "A check that judges a number and exists only as a status is a claim: nothing can re-run it, \
                     so nothing can say whether the number still holds. Name the file that IS the check — a test, \
                     a script, the tool call that measures it — with link_artifact and an IMPLEMENTS edge to the \
                     Verification. Checks without a form: {}.",
                    s.checks_without_form
                        .iter()
                        .map(|(v, c)| format!("'{v}' on '{c}'"))
                        .collect::<Vec<_>>()
                        .join("; ")
                ),
                affected,
                2,
                format!(
                    "{} Verification(s) VERIFY a Constraint with a limit and have 0 incoming IMPLEMENTS.",
                    s.checks_without_form.len()
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
