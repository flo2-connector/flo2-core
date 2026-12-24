//! A field report never triaged: a file governed by a design rule of the `methodology` category, with no CAUSES link
//! out of it, so nothing records that reading it produced a finding. Reported, never blocking (`Info`): the rule it
//! checks is advisory. Parking does not quiet it.
//!
//! Drawn from reflow2 0.105.0's `heal.rs` (`all_defects`, its untriaged-report rule, and
//! `governed_by_a_methodology_rule`), with its words.

use schema::names;

use super::{Category, Defect, DefectCheck, Severity};
use crate::check::{ChecksError, Reading};
use crate::gaps::common::{out_of, text};
use crate::gaps::stands::Stands;

/// The untriaged-report check.
#[derive(Debug)]
pub(crate) struct UntriagedReport;

const REPAIR: &str = "Nothing mechanical can fix this and inventing an edge would be worse than \
                     the gap: a CAUSES edge to a finding nobody took would assert that the \
                     report was triaged. Two outcomes are both possible and only a reader of \
                     the document can tell them apart — it was never triaged (run the triage, \
                     and draw the edge as part of it), or it WAS triaged and the back-edge was \
                     never drawn (find the findings that came from it and link them, which is \
                     the commoner case here: measured 2026-09-09, one edge across seventeen \
                     reports).";

impl DefectCheck for UntriagedReport {
    fn name(&self) -> &'static str {
        "untriaged_report"
    }

    fn category(&self) -> Category {
        Category::UntriagedReport
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Vec<Defect>, ChecksError> {
        let view = reading.view;
        let index = reading.shared.index(view)?;
        let mut found = Vec::new();
        for art in view.records_of_type(names::record::ARTIFACT)? {
            let art = art?;
            let node_id = &art.id;
            if index.get(node_id).map(String::as_str) != Some(names::record::ARTIFACT) {
                continue;
            }
            let stands = Stands::of(view, Some(reading.views));
            if !governed_by_a_methodology_rule(stands, node_id)? || stands.is_withdrawn(node_id)? {
                continue;
            }
            if !out_of(view, node_id, names::link::CAUSES)?.is_empty() {
                continue;
            }
            found.push(Defect::new(
                Category::UntriagedReport,
                Severity::Info,
                format!(
                    "Artifact '{node_id}' is governed by a methodology rule and has no CAUSES \
                     edge, so nothing in the design records that reading it produced a finding. \
                     A registered report and a triaged one look identical without that edge. \
                     REPORTED, NEVER BLOCKING: the rule this checks is advisory."
                ),
                None,
                Some(REPAIR.to_string()),
                vec![node_id.clone()],
            ));
        }
        Ok(found)
    }
}

/// Whether the record is governed by a design rule that stands and whose category is `methodology`.
fn governed_by_a_methodology_rule(stands: Stands<'_>, id: &str) -> Result<bool, ChecksError> {
    for rule in stands.near_ends(id, names::link::GOVERNED_BY)?.stand {
        if let Some(rule) = stands.view().record(names::record::DESIGN_RULE, &rule)?
            && text(&rule.properties, "category") == Some("methodology")
        {
            return Ok(true);
        }
    }
    Ok(false)
}
