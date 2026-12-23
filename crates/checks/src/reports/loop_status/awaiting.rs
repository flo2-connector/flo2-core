//! Built work whose record still awaits an owner's word: proposed requirements already delivered, and open ideas
//! whose promotion landed, each with what delivers it and the call that closes it. Listed, never attributed to a
//! person, and nothing here moves a status.
//!
//! Drawn from reflow2 0.105.0's `awaiting.rs` (`AwaitingKind`, `AwaitingWord`, `awaiting_word`), with its words. What
//! delivers a requirement is read through its satisfying and decomposing links only, as every other reading of
//! delivery here is (detailed design 7, choice C1).

use graph::{Reader, Record};
use schema::names;
use serde::Serialize;
use views::Kept;

use crate::ChecksError;
use crate::gaps::common::{record_by_id, text};
use crate::gaps::decision_overtaken_by_promotion::ideas_whose_promotion_landed;
use crate::gaps::delivery::Deliveries;
use crate::shared::live_records;

/// Which kind of item awaits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AwaitingKind {
    /// A proposed requirement already delivered.
    DeliveredRequirement,
    /// An open idea whose promotion landed.
    PromotedIdea,
}

/// One item awaiting an owner's word.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AwaitingWord {
    /// Which kind.
    pub kind: AwaitingKind,
    /// The record.
    pub node_id: String,
    /// Its type.
    pub node_type: &'static str,
    /// Its name.
    pub name: String,
    /// Its status.
    pub status: String,
    /// What delivers it, or what it became.
    pub evidence_ids: Vec<String>,
    /// That, in a clause.
    pub evidence: String,
    /// The call that closes it.
    pub closed_by: &'static str,
}

const REQUIREMENT_CLOSED_BY: &str = "set_requirement_status, on the owner's word";

const IDEA_CLOSED_BY: &str = "set_decision_status, on the owner's word";

fn name_of(n: &Record) -> String {
    text(&n.properties, "name").unwrap_or_default().to_string()
}

/// The requirements first, then the ideas, each in order of id.
pub fn awaiting_word(
    view: &dyn Reader,
    views: &dyn Kept,
) -> Result<Vec<AwaitingWord>, ChecksError> {
    let deliveries = Deliveries::of(view, Some(views));
    let mut requirements = Vec::new();
    for req in live_records(view, views, names::record::REQUIREMENT)? {
        let status = text(&req.properties, "status").unwrap_or("proposed");
        if status != "proposed" || req.properties.contains_key("statement_kind") {
            continue;
        }
        let Some(by) = deliveries.delivered_by(&req.id)? else {
            continue;
        };
        let mut through_children = true;
        for id in &by {
            if record_by_id(view, id)?.map(|r| r.record_type).as_deref()
                != Some(names::record::REQUIREMENT)
            {
                through_children = false;
                break;
            }
        }
        let mut evidence = if through_children {
            format!(
                "delivered through its parts, each delivered: {}",
                by.join(", ")
            )
        } else {
            format!(
                "delivered: satisfied by {}, realized with a passing check",
                by.join(", ")
            )
        };
        // What those checks did not show, beside the word it is asked for (flo2-core's own; interface 10, section 11).
        for less in deliveries.rests_on(&by)? {
            evidence.push_str(&format!(
                "; {} did not show: {}",
                less.verification, less.does_not_show
            ));
        }
        requirements.push(AwaitingWord {
            kind: AwaitingKind::DeliveredRequirement,
            node_id: req.id.clone(),
            node_type: names::record::REQUIREMENT,
            name: name_of(&req),
            status: status.to_string(),
            evidence_ids: by,
            evidence,
            closed_by: REQUIREMENT_CLOSED_BY,
        });
    }
    requirements.sort_by(|a, b| a.node_id.cmp(&b.node_id));
    let (_, landed) = ideas_whose_promotion_landed(view, views)?;
    let mut ideas: Vec<AwaitingWord> = landed
        .into_iter()
        .map(|(dec, became)| {
            let ids: Vec<String> = became.into_iter().map(|(id, _)| id).collect();
            AwaitingWord {
                kind: AwaitingKind::PromotedIdea,
                node_id: dec.id.clone(),
                node_type: names::record::DECISION,
                name: name_of(&dec),
                status: "proposed".to_string(),
                evidence: format!(
                    "promoted, and it landed: it EVOLVES_INTO {}, accepted, built, \
                     delivered or recorded",
                    ids.join(", ")
                ),
                evidence_ids: ids,
                closed_by: IDEA_CLOSED_BY,
            }
        })
        .collect();
    ideas.sort_by(|a, b| a.node_id.cmp(&b.node_id));
    requirements.extend(ideas);
    Ok(requirements)
}
