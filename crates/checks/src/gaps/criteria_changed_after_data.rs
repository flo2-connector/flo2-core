//! A statistical test judged against criteria that moved after its data: its alpha, its test or its hypothesis, in
//! its own record or in a record its lock names, no longer what it was when the data were first attached.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_criteria_changed_after_data`, `criteria_gap_affected`), with
//! its words and severity. What moved is read as reflow2's `hypothesis.rs` reads it ([`super::hypothesis`]).

use schema::names;
use std::collections::BTreeSet;

use super::common::name_of;
use super::hypothesis::{CriterionChange, criteria_changes};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope, finding_id};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};

/// The id of the finding a test with these moved criteria raises (reflow2's `criteria_gap_id`). It is keyed on the
/// check and each moved criterion with its field: a different set is a different finding, so an acknowledgement does
/// not carry over.
pub(crate) fn finding_id_of(check: &str, changes: &[CriterionChange]) -> String {
    let key: BTreeSet<String> = std::iter::once(check.to_string())
        .chain(
            changes
                .iter()
                .map(|c| format!("{}#{}", c.criterion, c.field)),
        )
        .collect();
    let key: Vec<String> = key.into_iter().collect();
    finding_id(FindingName::CriteriaChangedAfterData, &key)
}

/// The criteria-changed-after-the-data check.
#[derive(Debug)]
pub(crate) struct CriteriaChangedAfterData;

impl Check for CriteriaChangedAfterData {
    fn name(&self) -> &'static str {
        "criteria_changed_after_data"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::CriteriaChangedAfterData]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let mut found = Vec::new();
        for ver in live_records(view, views, names::record::VERIFICATION)? {
            if !ver.properties.contains_key("criteria_at_data") {
                continue;
            }
            let changes = criteria_changes(view, &ver.id, &ver.properties)?;
            if changes.is_empty() {
                continue;
            }
            let name = name_of(&ver);
            let affected: Vec<String> = std::iter::once(ver.id.clone())
                .chain(changes.iter().map(|c| c.criterion.clone()))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            let named: Vec<String> = changes
                .iter()
                .map(|c| {
                    format!(
                        "{} `{}`: {} → {}",
                        c.criterion,
                        c.field,
                        c.at_data.as_deref().unwrap_or("(nothing)"),
                        c.now.as_deref().unwrap_or("(nothing)")
                    )
                })
                .collect();
            let mut finding = Finding::new(
                FindingName::CriteriaChangedAfterData,
                Scope::Capability,
                0.6,
                format!(
                    "“{name}”: {} of its criteria changed after its data",
                    changes.len()
                ),
                format!(
                    "The statistical test “{name}” was judged against criteria fixed before its data. {} Changing \
                     α, the test or the hypothesis after the data is how a result is made to pass (p-hacking) or a \
                     hypothesis is written to fit it (HARKing). It can be legitimate: if it was, acknowledge this \
                     with the reason; if not, restore the criterion and read the test against it.",
                    changes
                        .iter()
                        .map(|c| c.says.clone())
                        .collect::<Vec<_>>()
                        .join(" ")
                ),
                affected,
                2,
                format!(
                    "Verification '{}' carries the criteria lock taken when its data were first attached \
                     (criteria_at_data); now: {}.",
                    ver.id,
                    named.join("; ")
                ),
            );
            finding.id = finding_id_of(&ver.id, &changes);
            found.push(finding);
        }
        Ok(Ran::Findings(found))
    }
}
