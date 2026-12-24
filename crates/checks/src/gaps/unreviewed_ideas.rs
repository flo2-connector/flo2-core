//! Open ideas connected to nothing: proposed decisions with no review relation and no note that their relations
//! were reviewed. One finding for the whole design.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_unreviewed_ideas`) and `relate.rs` (`unreviewed_ideas`), with
//! its words and severity.

use super::common::{alternatives_for, has_review_relation, is_parked, text};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use schema::names;

/// The unreviewed-ideas check.
#[derive(Debug)]
pub(crate) struct UnreviewedIdeas;

/// The proposed decisions nobody has related or noted, by id: those that stand, which the finding's total counts too
/// (reflow2's `unreviewed_ideas`, whose `scan_nodes` reads the withdrawn ones as well).
fn unreviewed(
    view: &dyn graph::Reader,
    views: &dyn views::Kept,
) -> Result<Vec<String>, ChecksError> {
    let mut out = Vec::new();
    for dec in live_records(view, views, names::record::DECISION)? {
        if text(&dec.properties, "status") != Some("proposed") {
            continue;
        }
        if dec.properties.contains_key("no_relation_note") {
            continue;
        }
        if alternatives_for(view, &dec.id)?.len() >= 2 {
            continue;
        }
        if is_parked(view, &dec.id)? {
            continue;
        }
        if has_review_relation(view, &dec.id)? {
            continue;
        }
        out.push(dec.id);
    }
    out.sort();
    Ok(out)
}

impl Check for UnreviewedIdeas {
    fn name(&self) -> &'static str {
        "unreviewed_ideas"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::UnreviewedIdeas]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let unreviewed = unreviewed(view, views)?;
        if unreviewed.is_empty() {
            return Ok(Ran::Findings(Vec::new()));
        }
        let proposed = live_records(view, views, names::record::DECISION)?
            .iter()
            .filter(|d| text(&d.properties, "status") == Some("proposed"))
            .count();
        let n = unreviewed.len();
        Ok(Ran::Findings(vec![Finding::new(
            FindingName::UnreviewedIdeas,
            Scope::Project,
            0.3,
            format!("{n} of {proposed} open idea(s) connect to nothing"),
            format!(
                "{n} proposed decision(s) carry no relation to any other node and no note saying the relations were \
                 reviewed — so a search that lands on one returns it alone, and the reasoning it belongs to is not \
                 reachable from it. Relate the ones that are genuinely related with review_relations, and use the \
                 same call to record a note where nothing is honestly related. Do NOT draw an edge to clear this \
                 finding: a false neighbour is worse than a missing one, because anything that searches by \
                 neighbourhood repeats it."
            ),
            unreviewed,
            2,
            format!(
                "{n} of {proposed} proposed Decision(s) have no inference-layer relation in either direction and no \
                 `no_relation_note`; decision points with 2+ registered alternatives and parked nodes are excluded."
            ),
        )]))
    }
}
