//! Two records said to contradict each other, with nothing settling it. Left alone: a link marked as supporting or
//! conceding rather than opposing; either end withdrawn (`rejected` or `superseded`); both ends ideas not yet settled;
//! an accepted decision governing both (it resolves it); a `contested` decision governing both (it is held open on
//! purpose). A record said to contradict itself is named on its own, as a link that means nothing.
//!
//! Where either end is in a line of reasoning (a step concludes it, it is a premise of one, or it is a statement), the
//! contradiction is an attack in that reasoning, and one that is the reasoning at work is left alone: one that refutes,
//! one that was answered or conceded, and one that stands with its reason given (`evidence`).
//!
//! Drawn from reflow2 0.105.0's `heal.rs` (`all_defects`, its contradiction rule) and `inference.rs` (`attack_standing`,
//! `is_a_standing_refutation`), with its words.

use super::common::{common_governor, is_parked_idea, links_from_held, record_in, status};
use super::{Category, Defect, DefectCheck, Severity};
use crate::check::{ChecksError, Reading};
use crate::gaps::common::text;
use crate::gaps::stands::Stands;
use crate::reasoning::Reasoning;
use schema::names;

/// The contradiction check.
#[derive(Debug)]
pub(crate) struct Contradiction;

impl DefectCheck for Contradiction {
    fn name(&self) -> &'static str {
        "contradiction"
    }

    fn category(&self) -> Category {
        Category::Contradiction
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Vec<Defect>, ChecksError> {
        let view = reading.view;
        let index = reading.shared.index(view)?;
        let stands = Stands::of(view, Some(reading.views));
        let withdrawn = |id: &str| -> Result<bool, ChecksError> {
            Ok(record_in(view, index, id)?
                .is_some_and(|n| matches!(status(&n), Some("rejected" | "superseded")))
                || stands.not_wanted(id)?.is_some())
        };
        let mut found = Vec::new();
        let mut reasoning = None;
        for e in links_from_held(view, index, names::link::CONTRADICTS)? {
            if e.from == e.to {
                found.push(Defect::new(
                    Category::Contradiction,
                    Severity::Warning,
                    format!(
                        "'{}' is recorded as contradicting itself: CONTRADICTS cannot hold \
                         from a node to itself, so the edge means nothing and nothing rests on \
                         it. It was written before the store refused one; remove it with \
                         delete_edge (CONTRADICTS, from and to '{}').",
                        e.from, e.from
                    ),
                    None,
                    None,
                    vec![e.from.clone(), e.to.clone()],
                ));
                continue;
            }
            if matches!(
                text(&e.properties, "alignment"),
                Some("supporting" | "conceding")
            ) {
                continue;
            }
            if withdrawn(&e.from)? || withdrawn(&e.to)? {
                continue;
            }
            if is_parked_idea(view, index, &e.from)? && is_parked_idea(view, index, &e.to)? {
                continue;
            }
            if common_governor(stands, index, &e.from, &e.to, "accepted")?.is_some()
                || common_governor(stands, index, &e.from, &e.to, "contested")?.is_some()
            {
                continue;
            }
            let states_its_reason =
                text(&e.properties, "evidence").is_some_and(|s| !s.trim().is_empty());
            let reasoning = match &reasoning {
                Some(reasoning) => reasoning,
                None => reasoning.insert(Reasoning::of_the_design(view, Some(reading.views))?),
            };
            if reasoning.is_no_defect(&e.from, &e.to, states_its_reason)? {
                continue;
            }
            found.push(Defect::new(
                Category::Contradiction,
                Severity::Warning,
                format!("'{}' and '{}' contradict each other", e.from, e.to),
                Some("generate_decision"),
                None,
                vec![e.from.clone(), e.to.clone()],
            ));
        }
        Ok(found)
    }
}
