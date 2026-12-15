//! What DONE means: a design with live requirements whose project states no closure criterion. One finding for the
//! whole design; a line of reasoning is not asked.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_closure_criterion`), with its words and severity. The sentence
//! on what `closure_report` reads until a criterion is stated was left out until `closure_report` was served, and
//! is back (build 5 step 9; interface 10, rule 7; the owner's word of 2026-12-12).

use graph::Value;
use schema::names;

use super::common::text;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};

/// The closure-criterion check.
#[derive(Debug)]
pub(crate) struct ClosureCriterion;

impl Check for ClosureCriterion {
    fn name(&self) -> &'static str {
        "closure_criterion"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::ClosureCriterionUndeclared]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[SharedResult::Population]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        if reading.shared.population(view, views)?.reasoning_only {
            return Ok(Ran::Findings(Vec::new()));
        }
        let live_reqs = live_records(view, views, names::record::REQUIREMENT)?
            .into_iter()
            .filter(|r| text(&r.properties, "status") != Some("dropped"))
            .count();
        if live_reqs == 0 {
            return Ok(Ran::Findings(Vec::new()));
        }
        let mut projects = live_records(view, views, names::record::PROJECT)?;
        projects.sort_by(|a, b| a.id.cmp(&b.id));
        if projects.is_empty() {
            return Ok(Ran::Findings(Vec::new()));
        }
        let declared = projects.iter().any(|p| {
            matches!(p.properties.get("closure_legs"), Some(Value::List(items)) if !items.is_empty())
                && p.properties
                    .get("closure_threshold")
                    .and_then(Value::as_f64)
                    .is_some()
        });
        if declared {
            return Ok(Ran::Findings(Vec::new()));
        }
        let affected: Vec<String> = projects.iter().map(|p| p.id.clone()).collect();
        Ok(Ran::Findings(vec![Finding::new(
            FindingName::ClosureCriterionUndeclared,
            Scope::Project,
            0.4,
            format!(
                "This design carries {live_reqs} live requirement(s) and has not said what DONE means"
            ),
            "Ask the owner what closure means for this design and record it with set_closure_criterion: which \
             legs count — traceability (every live requirement traced to a built, passing capability), budgets \
             (every limit met with its declared margin), seams (every coupling specified on both sides), \
             decisions (no scheduled work governed by an open decision), provenance (no number without a \
             source) — and the share of each that must close. 100 is a legal answer and so is 'traceability and \
             budgets only'. Until then closure_report reads 'no closure criterion stated' and offers no verdict; it \
             never closes on silence and never supplies a default. Closure is a report, not a gate.",
            affected,
            1,
            format!(
                "{live_reqs} live requirement(s); {} Project(s), none carrying closure_legs and closure_threshold.",
                projects.len()
            ),
        )]))
    }
}
