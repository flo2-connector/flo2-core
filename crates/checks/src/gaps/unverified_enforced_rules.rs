//! A rule whose breaking stops the build, with nothing that could catch it broken: an enforced design rule no
//! passing check verifies. A rule that does not say whether it is enforced is asked that instead.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_unverified_enforced_rules`), with its words and severities.

use graph::Value;
use schema::names;

use super::common::{into, name_of};
use super::stands::{Stands, that_stands};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};

/// The unverified-enforced-rules check.
#[derive(Debug)]
pub(crate) struct UnverifiedEnforcedRules;

impl Check for UnverifiedEnforcedRules {
    fn name(&self) -> &'static str {
        "unverified_enforced_rules"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[
            FindingName::UnverifiedEnforcedRule,
            FindingName::UnstatedRuleEnforcement,
        ]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[SharedResult::Population]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let pop = reading.shared.population(view, views)?;
        let stands = Stands::of(view, Some(views));
        let mut found = Vec::new();
        let mut unstated = Vec::new();
        for rule in live_records(view, views, names::record::DESIGN_RULE)? {
            let enforced = rule.properties.get("enforced").and_then(Value::as_bool);
            if enforced != Some(true) {
                if enforced.is_none() {
                    unstated.push(rule);
                }
                continue;
            }
            let mut withdrawn = Vec::new();
            if stands.is_checked_but_for(&rule.id, &mut withdrawn)? {
                continue;
            }
            let name = name_of(&rule);
            let attached = into(view, &rule.id, names::link::VERIFIES)?.len();
            let evidence = if attached == 0 {
                format!(
                    "DesignRule '{}' has enforced=true and 0 incoming VERIFIES; project has {} verification(s).",
                    rule.id, pop.verifications
                )
            } else {
                format!(
                    "DesignRule '{}' has enforced=true and {attached} incoming VERIFIES, none of them passing{}; a \
                     check that has not passed cannot detect anything.{}",
                    rule.id,
                    that_stands(withdrawn.len()),
                    stands.failed_since(&rule.id)?
                )
            };
            found.push(Finding::new(
                FindingName::UnverifiedEnforcedRule,
                Scope::Project,
                0.6,
                format!("Nothing detects a violation of “{name}”"),
                format!(
                    "The rule “{name}” is enforced — its violations are gate-blocking — but no passing \
                     verification could detect one. What checks it, or should it be advisory rather than enforced?"
                ),
                vec![rule.id.clone()],
                2,
                evidence,
            ));
        }
        for rule in unstated {
            let name = name_of(&rule);
            found.push(Finding::new(
                FindingName::UnstatedRuleEnforcement,
                Scope::Project,
                0.4,
                format!("“{name}” does not say whether breaking it stops the build"),
                format!(
                    "The rule “{name}” does not say whether its violations are gate-blocking. Absent is not read \
                     as either answer \u{2014} is breaking this rule something that should stop the build, or is it \
                     advice?"
                ),
                vec![rule.id.clone()],
                2,
                format!(
                    "DesignRule '{}' has no `enforced` property. It is neither billed for a detector nor treated as \
                     advisory until somebody says which.",
                    rule.id
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
