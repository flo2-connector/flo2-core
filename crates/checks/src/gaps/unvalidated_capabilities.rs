//! Built right, but the right thing? Capabilities that a passing check verifies against their spec, with no
//! passing check of kind `validation`. One finding for the whole design.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_unvalidated_capabilities`), with its words and severity.

use super::common::{into, name_of, text};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use graph::Reader;
use schema::names;

/// The unvalidated-capabilities check.
#[derive(Debug)]
pub(crate) struct UnvalidatedCapabilities;

impl Check for UnvalidatedCapabilities {
    fn name(&self) -> &'static str {
        "unvalidated_capabilities"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::UnvalidatedCapability]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let mut unvalidated: Vec<(String, String)> = Vec::new();
        for cap in live_records(view, views, names::record::CAPABILITY)? {
            let mut has_verification = false;
            let mut has_validation = false;
            for l in into(view, &cap.id, names::link::VERIFIES)? {
                let Some(ver) = view.record(names::record::VERIFICATION, &l.from)? else {
                    continue;
                };
                if text(&ver.properties, "status") != Some("passing") {
                    continue;
                }
                match text(&ver.properties, "kind") {
                    Some("validation") => has_validation = true,
                    _ => has_verification = true,
                }
            }
            if has_verification && !has_validation {
                unvalidated.push((cap.id.clone(), name_of(&cap)));
            }
        }
        if unvalidated.is_empty() {
            return Ok(Ran::Findings(Vec::new()));
        }
        let affected: Vec<String> = unvalidated.iter().map(|(id, _)| id.clone()).collect();
        let names: Vec<String> = unvalidated.iter().map(|(_, n)| n.clone()).collect();
        let n = unvalidated.len();
        Ok(Ran::Findings(vec![Finding::new(
            FindingName::UnvalidatedCapability,
            Scope::Project,
            0.35,
            format!(
                "{n} verified capabilit{} not validated",
                if n == 1 { "y" } else { "ies" }
            ),
            format!(
                "{n} capabilit{} proven against spec, but no validation check confirms {} meet the operational \
                 intent — built right, but the right thing? Add a Verification of kind=validation, or acknowledge \
                 that validation is tracked elsewhere.",
                if n == 1 { "y is" } else { "ies are" },
                if n == 1 { "it" } else { "they" }
            ),
            affected,
            2,
            format!(
                "Capabilities with a passing verification-kind VERIFIES and no passing validation-kind VERIFIES: {}.",
                names.join(", ")
            ),
        )]))
    }
}
