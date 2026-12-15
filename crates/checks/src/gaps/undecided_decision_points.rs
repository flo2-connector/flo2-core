//! A decision point held open: a proposed decision with two or more alternatives GOVERNED_BY it. One finding for
//! each.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_undecided_decision_points`) and `alternatives.rs`
//! (`alternatives_for`), with its severity and most of its words. reflow2's say to compare the alternatives with
//! `analyze_alternatives` and settle with `collapse_decision`; flo2-core keeps neither, so the words say how the
//! tools it keeps settle it: the decision accepted, and the chosen alternative OBSOLETES each other one, as
//! `collapse_decision` records it (the owner's word of 2026-12-13; interface 10, rule 7 and section 8).

use super::common::{alternatives_for, name_of, text};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use schema::names;

/// The undecided-decision-points check.
#[derive(Debug)]
pub(crate) struct UndecidedDecisionPoints;

impl Check for UndecidedDecisionPoints {
    fn name(&self) -> &'static str {
        "undecided_decision_points"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::UndecidedDecisionPoint]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let mut found = Vec::new();
        for dec in live_records(view, views, names::record::DECISION)? {
            if text(&dec.properties, "status") != Some("proposed") {
                continue;
            }
            let alts = alternatives_for(view, &dec.id)?;
            if alts.len() < 2 {
                continue;
            }
            let name = name_of(&dec);
            let mut affected = vec![dec.id.clone()];
            affected.extend(alts.iter().cloned());
            found.push(Finding::new(
                FindingName::UndecidedDecisionPoint,
                Scope::Capability,
                0.6,
                format!("Decision “{name}” has {} alternatives, undecided", alts.len()),
                format!(
                    "“{name}” is a proposed decision point with {} alternatives held open — which do you choose? \
                     Compare them, then settle it: set_decision_status to accepted, and draw OBSOLETES from the \
                     chosen alternative to each other one with review_relations.",
                    alts.len()
                ),
                affected,
                3,
                format!(
                    "Decision '{}' is proposed with {} alternative(s) GOVERNED_BY it.",
                    dec.id,
                    alts.len()
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
