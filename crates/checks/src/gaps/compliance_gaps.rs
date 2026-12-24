//! A mandatory environment rule nothing answers: no element says it complies with it, and none is flagged against
//! it. And a violation flagged and never triaged: a VIOLATES_RULE link still `proposed`.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_compliance_gaps`), with its words and severities, except where
//! they point to a tool: reflow2's `complies_with` and `violates_rule` are run here as `draw_edges` items, and its
//! `set_violation_status` is not kept, so a violation is triaged by drawing its link again with `create_edge`, the
//! owner's word of 2026-12-12 (interface 10, rule 7 and section 8).

use graph::Value;
use schema::names;

use super::common::{into, name_of, text};
use super::stands::Stands;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};

/// The compliance check.
#[derive(Debug)]
pub(crate) struct ComplianceGaps;

impl Check for ComplianceGaps {
    fn name(&self) -> &'static str {
        "compliance_gaps"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::UncheckedCompliance, FindingName::OpenViolation]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let stands = Stands::of(view, Some(views));
        let mut found = Vec::new();
        for rule in live_records(view, views, names::record::ENVIRONMENT_RULE)? {
            let mandatory = rule
                .properties
                .get("mandatory")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            // What a withdrawn record complied with or violated says nothing of the design as it is.
            let mut withdrawn = 0;
            let mut violations = Vec::new();
            for l in into(view, &rule.id, names::link::VIOLATES_RULE)? {
                if stands.not_wanted(&l.from)?.is_some() {
                    withdrawn += 1;
                } else {
                    violations.push(l);
                }
            }
            let mut answered = !violations.is_empty();
            for l in into(view, &rule.id, names::link::COMPLIES_WITH)? {
                if stands.not_wanted(&l.from)?.is_some() {
                    withdrawn += 1;
                } else {
                    answered = true;
                }
            }
            let name = name_of(&rule);
            let authority = text(&rule.properties, "authority").unwrap_or("an unnamed authority");
            if mandatory && !answered {
                found.push(Finding::new(
                    FindingName::UncheckedCompliance,
                    Scope::Project,
                    0.6,
                    format!("Nothing in the design says whether it meets \u{201c}{name}\u{201d}"),
                    format!(
                        "\u{201c}{name}\u{201d} is a MANDATORY rule imposed by {authority}, and no design element \
                         has claimed compliance with it or been flagged against it. A design that has not said \
                         whether it meets a code has not met it. Say which element complies (a `draw_edges` item \
                         `complies_with`, carrying the evidence when it was demonstrated), or flag what does not (a \
                         `draw_edges` item `violates_rule`)."
                    ),
                    vec![rule.id.clone()],
                    2,
                    format!(
                        "EnvironmentRule '{}' is mandatory and has 0 incoming COMPLIES_WITH and 0 incoming \
                         VIOLATES_RULE{}.",
                        rule.id,
                        match withdrawn {
                            0 => String::new(),
                            n => format!(" from a record that stands ({n} from one withdrawn or dropped)"),
                        }
                    ),
                ));
            }
            for v in violations {
                if text(&v.properties, "status").unwrap_or("proposed") != "proposed" {
                    continue;
                }
                let severity = text(&v.properties, "severity").unwrap_or("high");
                found.push(Finding::new(
                    FindingName::OpenViolation,
                    Scope::Project,
                    match severity {
                        "critical" => 0.9,
                        "high" => 0.75,
                        "medium" => 0.5,
                        _ => 0.35,
                    },
                    format!(
                        "\u{201c}{}\u{201d} is flagged against \u{201c}{name}\u{201d} and nobody has triaged it",
                        v.from
                    ),
                    format!(
                        "A violation of \u{201c}{name}\u{201d} ({authority}) was flagged at {severity} severity and \
                         still reads `proposed` \u{2014} neither a granted variance nor a defect somebody owns. \
                         Triage it by drawing the link again with create_edge, its `status` set and its other \
                         properties sent again: `confirmed` records a waiver, which is KEPT and documented rather \
                         than deleted, and `rejected` says it must be fixed."
                    ),
                    vec![rule.id.clone(), v.from.clone()],
                    2,
                    format!(
                        "VIOLATES_RULE from '{}' to '{}' reads status=proposed.",
                        v.from, rule.id
                    ),
                ));
            }
        }
        Ok(Ran::Findings(found))
    }
}
