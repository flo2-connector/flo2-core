//! Intent connected to no other intent: requirements and accepted decisions with no review relation, no
//! DECOMPOSES, GOVERNED_BY or EQUIVALENT_TO, no part in a line of reasoning, and no note that their relations were
//! reviewed. One finding for the whole design, once it holds enough intent to ask.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_unlinked_intent`) and `relate.rs` (`unlinked_intent`,
//! `UNLINKED_INTENT_FLOOR`), with its severity and most of its words. reflow2's say to work them with the link-ideas
//! skill (`relation_candidates`, then `review_relations`); flo2-core keeps neither the skill nor
//! `relation_candidates`, so the words name `review_relations` alone (the owner's word of 2026-12-13; interface 10,
//! rule 7 and section 8).

use super::common::{alternatives_for, has_review_relation, is_parked, linked_either_way, text};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::not_there;
use crate::shared::{SharedResult, live_records, takes_part_in_reasoning};
use schema::names;

/// The unlinked-intent check.
#[derive(Debug)]
pub(crate) struct UnlinkedIntent;

/// Below this much live intent the finding is not raised (reflow2's `UNLINKED_INTENT_FLOOR`).
const UNLINKED_INTENT_FLOOR: usize = 6;

/// Whether the record is joined to other intent (`unlinked_intent`'s `linked_by`).
fn linked(view: &dyn graph::Reader, id: &str) -> Result<bool, ChecksError> {
    if has_review_relation(view, id)? {
        return Ok(true);
    }
    for t in [
        names::link::DECOMPOSES,
        names::link::GOVERNED_BY,
        names::link::EQUIVALENT_TO,
    ] {
        if linked_either_way(view, id, t)? {
            return Ok(true);
        }
    }
    takes_part_in_reasoning(view, id)
}

/// The requirements and accepted decisions joined to nothing, by id: those that stand, which the finding's
/// total counts too (reflow2's `unlinked_intent`, whose `scan_nodes` reads the withdrawn ones as well, so that its
/// list could be longer than its total).
fn unlinked(view: &dyn graph::Reader, views: &dyn views::Kept) -> Result<Vec<String>, ChecksError> {
    let mut out = Vec::new();
    for r in live_records(view, views, names::record::REQUIREMENT)? {
        if text(&r.properties, "status") == Some("met") {
            continue;
        }
        if r.properties.contains_key("no_relation_note") || is_parked(view, &r.id)? {
            continue;
        }
        // reflow2's `is_failed_route`.
        if text(&r.properties, "statement_kind") == Some("failed_route") {
            continue;
        }
        if !linked(view, &r.id)? {
            out.push(r.id);
        }
    }
    for d in live_records(view, views, names::record::DECISION)? {
        if text(&d.properties, "status") != Some("accepted") {
            continue;
        }
        if d.properties.contains_key("no_relation_note")
            || is_parked(view, &d.id)?
            || alternatives_for(view, &d.id)?.len() >= 2
        {
            continue;
        }
        if !linked(view, &d.id)? {
            out.push(d.id);
        }
    }
    out.sort();
    Ok(out)
}

impl Check for UnlinkedIntent {
    fn name(&self) -> &'static str {
        "unlinked_intent"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::UnlinkedIntent]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let mut total = live_records(view, views, names::record::REQUIREMENT)?
            .iter()
            .filter(|r| text(&r.properties, "status") != Some("met"))
            .count();
        total += live_records(view, views, names::record::DECISION)?
            .iter()
            .filter(|d| text(&d.properties, "status") == Some("accepted"))
            .count();
        if total < UNLINKED_INTENT_FLOOR {
            return Ok(Ran::DidNotLook(not_there::LITTLE_INTENT));
        }
        let unlinked = unlinked(view, views)?;
        if unlinked.is_empty() {
            return Ok(Ran::found_none());
        }
        let n = unlinked.len();
        Ok(Ran::Findings(vec![Finding::new(
            FindingName::UnlinkedIntent,
            Scope::Project,
            0.25,
            format!(
                "{n} of {total} requirement(s) and accepted decision(s) connect to no other intent"
            ),
            format!(
                "{n} requirement(s) and accepted decision(s) carry no relation to any other requirement or idea (no \
                 review relation, no DECOMPOSES, no GOVERNED_BY, no part in a line of reasoning) and no note saying \
                 their relations were reviewed. A search that lands on one returns it alone, and the larger aim it \
                 is a facet of does not come back with it. Work them a few at a time with review_relations, and \
                 record a note where nothing is honestly related. Do NOT draw an edge to clear this finding."
            ),
            unlinked,
            2,
            format!(
                "{n} of {total} live requirement(s) (not dropped or met) and accepted decision(s) have no review \
                 relation, DECOMPOSES or GOVERNED_BY in either direction, no PREMISE_OF or CONCLUDES, and no \
                 `no_relation_note`; parked nodes and decision points with 2+ alternatives are excluded. A \
                 capability satisfying a requirement does not count."
            ),
        )]))
    }
}
