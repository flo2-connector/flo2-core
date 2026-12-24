//! Key performance parameters checked rather than remembered: a Constraint of category `kpp` that binds nothing,
//! one whose budget has crossed its threshold, and one whose bound parts accepted decisions shape. One finding for
//! each.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_kpp_violations`), with its words and severities; the budget is
//! read as reflow2's `budget_report` reads it (`budget`). reflow2's evidence for a breach names `budget_report`,
//! which flo2-core does not keep, so it says "the budget of" the parameter instead (interface 10, rule 7 and
//! section 8).

use super::budget::{self, Verdict};
use super::common::{name_of, out_of, text};
use super::stands::{Stands, that_stands_of};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use schema::names;

/// The key-performance-parameter check.
#[derive(Debug)]
pub(crate) struct KppViolations;

impl Check for KppViolations {
    fn name(&self) -> &'static str {
        "kpp_violations"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[
            FindingName::KppUnbound,
            FindingName::KppBreached,
            FindingName::KppContradicted,
        ]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let stands = Stands::of(view, Some(views));
        let mut found = Vec::new();
        for c in live_records(view, views, names::record::CONSTRAINT)? {
            if text(&c.properties, "category") != Some("kpp") {
                continue;
            }
            let name = name_of(&c);
            let ends = stands.near_ends(&c.id, names::link::CONSTRAINS)?;
            let that_stands = that_stands_of(&ends);
            let bound = ends.stand;
            if bound.is_empty() {
                found.push(Finding::new(
                    FindingName::KppUnbound,
                    Scope::Capability,
                    0.9,
                    format!("Key performance parameter “{name}” binds nothing"),
                    format!(
                        "“{name}” is a key performance parameter — if it is missed the effort fails — but it \
                         constrains no part of the design, so nothing can ever violate it. What must meet it?"
                    ),
                    vec![c.id.clone()],
                    2,
                    format!(
                        "Constraint '{}' has category=kpp and 0 outgoing CONSTRAINS{that_stands}.",
                        c.id
                    ),
                ));
                continue;
            }
            let report = budget::report(stands, &c)?;
            if report.verdict == Verdict::Exceeded {
                let mut affected = vec![c.id.clone()];
                affected.extend(bound.iter().cloned());
                affected.sort();
                let limit = report
                    .limit
                    .map(|l| l.to_string())
                    .unwrap_or_else(|| "?".into());
                let judged = report.judged_total.unwrap_or(report.total);
                found.push(Finding::new(
                    FindingName::KppBreached,
                    Scope::Project,
                    0.95,
                    format!("Key performance parameter “{name}” is breached"),
                    format!(
                        "“{name}” is a threshold the effort fails without, and the design has crossed it: the stated \
                         contributions come to {} (judged on the {}) against a {} of {}. This is not a gap to weigh \
                         against others — either the design changes or the parameter was wrong.",
                        judged, report.judged_on, report.direction, limit
                    ),
                    affected,
                    2,
                    format!(
                        "The budget of '{}' reads Exceeded: {} {} vs limit {} ({}), over {} contributor(s).",
                        c.id,
                        report.judged_on,
                        judged,
                        limit,
                        report.direction,
                        report.contributors.len()
                    ),
                ));
            }
            let mut reaching: Vec<String> = Vec::new();
            for target in &bound {
                for l in out_of(view, target, names::link::GOVERNED_BY)? {
                    if reaching.contains(&l.to) {
                        continue;
                    }
                    if stands.decision_reading(&l.to, "accepted")?.is_some() {
                        reaching.push(l.to);
                    }
                }
            }
            if !reaching.is_empty() {
                reaching.sort();
                let mut affected = vec![c.id.clone()];
                affected.extend(reaching.iter().cloned());
                found.push(Finding::new(
                    FindingName::KppContradicted,
                    Scope::Capability,
                    0.85,
                    format!("{} accepted decision(s) govern what “{name}” binds", reaching.len()),
                    format!(
                        "“{name}” must hold no matter what else is decided, and {} accepted decision(s) shape the \
                         very parts it binds. Confirm each still leaves it intact — this is a prompt to check, not a \
                         claim that it is broken.",
                        reaching.len()
                    ),
                    affected,
                    2,
                    format!(
                        "KPP '{}' CONSTRAINS {} node(s) governed by accepted decision(s): {}.",
                        c.id,
                        bound.len(),
                        reaching.join(", ")
                    ),
                ));
            }
        }
        Ok(Ran::Findings(found))
    }
}
