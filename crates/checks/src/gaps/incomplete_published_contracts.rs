//! Published contracts that do not say what two systems must agree on: an interface designated published with
//! agreement axes unset. One finding for each.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_incomplete_published_contracts`), with its severity and most of
//! its words. reflow2's say to fill the axes in with `set_interface_spec`; flo2-core keeps it (since 2026-12-14) and
//! does not serve it yet, so until it does they are set with `create_node` (interface 10, rule 7 and section 8).

use super::common::{name_of, text};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use graph::Value;
use schema::names;

/// The incomplete-published-contracts check.
#[derive(Debug)]
pub(crate) struct IncompletePublishedContracts;

/// The units axis, read as a list.
const UNITS_AXIS: (&str, &str) = ("units", "the unit of each quantity it carries, or `none`");

/// The agreement axes read as text, in reflow2's order.
const AXES: &[(&str, &str)] = &[
    ("medium", "the technology it runs over"),
    ("paradigm", "synchronous or event-driven"),
    ("payload_format", "how the payload is serialized"),
    (
        "payload_schema",
        "which fields are mandatory, and their types",
    ),
    ("endpoint", "where a request goes"),
    ("operations", "what actions are permitted"),
    ("auth", "how identity is verified"),
    ("transport_security", "how data is protected in transit"),
    ("error_model", "the failure vocabulary a consumer parses"),
];

impl Check for IncompletePublishedContracts {
    fn name(&self) -> &'static str {
        "incomplete_published_contracts"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::IncompletePublishedContract]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let mut found = Vec::new();
        for n in live_records(reading.view, reading.views, names::record::INTERFACE)? {
            if !matches!(
                text(&n.properties, "designation"),
                Some("published" | "both")
            ) {
                continue;
            }
            let mut missing: Vec<&(&str, &str)> = AXES
                .iter()
                .filter(|(field, _)| {
                    matches!(text(&n.properties, field), None | Some("" | "unspecified"))
                })
                .collect();
            let units_stated =
                matches!(n.properties.get("units"), Some(Value::List(items)) if !items.is_empty());
            if !units_stated {
                missing.push(&UNITS_AXIS);
            }
            if missing.is_empty() {
                continue;
            }
            let name = name_of(&n);
            let listed = missing
                .iter()
                .map(|(f, gloss)| format!("`{f}` ({gloss})"))
                .collect::<Vec<_>>()
                .join(", ");
            found.push(Finding::new(
                FindingName::IncompletePublishedContract,
                Scope::Project,
                0.45,
                format!(
                    "The published contract “{name}” does not say {} of the things two systems must agree on",
                    missing.len()
                ),
                format!(
                    "“{name}” is designated published, so another system may be built against it — but it does not \
                     record {listed}. Two designs cannot be checked for INCOMPATIBILITY at a seam unless the seam is \
                     described in comparable terms, so an unrecorded axis is one nothing can compare. Fill in what \
                     applies with create_node (type `Interface`, its id, and each axis). If an axis is genuinely \
                     meaningless here — a library has no endpoint, a one-way feed has no error model a consumer \
                     parses — say so once and this will not be asked again."
                ),
                vec![n.id.clone()],
                2,
                format!(
                    "Interface '{}' has {} of {} agreement axes unset: {}. NOTE THE LIMIT: \
                     `req:interface-spec-complete` names SIX characteristics and the schema has fields for five — \
                     there is nowhere to record performance and constraints (rate limits, concurrency, timeouts), so \
                     filling every axis above still leaves the sixth unsaid.",
                    n.id,
                    missing.len(),
                    AXES.len(),
                    missing.iter().map(|(f, _)| *f).collect::<Vec<_>>().join(", ")
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
