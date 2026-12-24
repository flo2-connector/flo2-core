//! Which decisions to settle next (detailed design 7, section 2): `what_next`'s four bands.
//!
//! - **marked**: the open decisions a person has said they will settle, by an author link with the role `approver`.
//!   Their word, never reordered by a score.
//! - **ranked**: the other open decisions with a score above zero, highest first. The score is coarse on purpose:
//!   one for each record it governs, two more for each of those scheduled into an increment, two for each accepted
//!   decision or settled requirement it contradicts.
//! - **unexplored**: one open decision drawn from those scoring zero, chosen by the count of accepted decisions, so
//!   the pick moves each time a decision is settled.
//! - **shaping**: the accepted decisions governing the most of the live design, which need nothing from anybody.
//!
//! A review record (an id starting `decision:ack:`) is left out of every part. So is a decision an accepted decision
//! has withdrawn: it is in no band and counts toward nothing, including the count that picks the unexplored decision
//! (choice C6, a named difference, and the owner's choice of 2026-12-13). What a decision governs or contradicts and
//! nobody wants any more, a requirement, a function, a file or a check that was withdrawn and a requirement that was
//! dropped, gives it no score, and in `shaping` is counted as retired (the owner's word of 2026-12-23).
//!
//! Drawn from reflow2 0.105.0's `report.rs` (`what_next`, `WhatNext`, `RankedDecision`, `ShapingDecision`,
//! `AssignedDecision`, `NO_AGENT_KNOWN`) and `graph.rs` (`edge_has_role`, `role_via`), with its words.

use schema::names;
use std::collections::{BTreeSet, HashSet};

use graph::{Link, Reader};
use kinds::common::owners_word::{authored_roles, role_via};
use serde::Serialize;
use views::Kept;

use crate::ChecksError;
use crate::gaps::common::{into, out_of, record_by_id, text};
use crate::gaps::stands::Stands;

/// How many of each band `what_next` gives unless asked.
pub const DEFAULT_LIMIT: usize = 4;

/// What a read says when no agent was recorded for an act.
pub(crate) const NO_AGENT_KNOWN: &str = "no agent known";

/// An open decision a person said they will settle.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AssignedDecision {
    /// The decision.
    pub decision_id: String,
    /// Its name.
    pub name: String,
    /// The contributor the approver link points at.
    pub approver_id: String,
    /// The agents the approver was named through; empty when none was known.
    pub acted_through: Vec<String>,
    /// [`NO_AGENT_KNOWN`] when `acted_through` is empty, so an empty list is never read as nobody acting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acted_through_note: Option<&'static str>,
}

impl AssignedDecision {
    /// From the decision and its approver link (reflow2's `from_approver_edge`).
    pub(crate) fn from_approver_link(decision_id: &str, name: &str, link: &Link) -> Self {
        let acted_through = role_via(&link.properties, "approver");
        let acted_through_note = acted_through.is_empty().then_some(NO_AGENT_KNOWN);
        Self {
            decision_id: decision_id.to_string(),
            name: name.to_string(),
            approver_id: link.to.clone(),
            acted_through,
            acted_through_note,
        }
    }
}

/// Whether an author link carries `role` (reflow2's `edge_has_role`).
pub(crate) fn link_has_role(link: &Link, role: &str) -> bool {
    authored_roles(&link.properties).iter().any(|r| r == role)
}

/// The first author link of `decision_id` that names an approver, as reflow2 finds it.
pub(crate) fn approver_link(
    view: &dyn Reader,
    decision_id: &str,
) -> Result<Option<Link>, ChecksError> {
    Ok(out_of(view, decision_id, names::link::AUTHORED_BY)?
        .into_iter()
        .find(|l| link_has_role(l, "approver")))
}

/// An open decision with its score.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RankedDecision {
    /// The decision.
    pub decision_id: String,
    /// Its name.
    pub name: String,
    /// The score.
    pub score: u32,
    /// What the score came from, in the order it was added; empty for the unexplored pick.
    pub because: Vec<String>,
}

/// An accepted decision that much of the live design hangs from.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ShapingDecision {
    /// The decision.
    pub decision_id: String,
    /// Its name.
    pub name: String,
    /// The live records it governs: the score.
    pub governs_live: usize,
    /// The records it governs that are retired: requirements dropped or deferred, decisions superseded or rejected, and
    /// whatever but a decision an accepted decision has withdrawn.
    pub governs_retired: usize,
    /// The types of the live records it governs, in order of name.
    pub shapes: Vec<String>,
}

/// `what_next`'s answer, its fields in reflow2's order.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WhatNext {
    /// Decisions a person said they will settle.
    pub marked: Vec<AssignedDecision>,
    /// The highest-scoring open decisions nobody marked.
    pub ranked: Vec<RankedDecision>,
    /// One decision from those scoring zero, or `None` when there are none.
    pub unexplored: Option<RankedDecision>,
    /// Every open decision.
    pub open_total: usize,
    /// How many open decisions this answer does not show.
    pub not_shown: usize,
    /// How many open decisions score zero.
    pub unranked_pool: usize,
    /// What picked the unexplored decision: the count of accepted decisions.
    pub rotation: usize,
    /// The bands, said in words.
    pub note: String,
    /// The accepted decisions that shape the most of the live design.
    pub shaping: Vec<ShapingDecision>,
}

/// Whether `id` is a review record.
fn is_review(id: &str) -> bool {
    id.starts_with("decision:ack:")
}

/// Rank the open decisions into the four bands, `limit` of each (reflow2's `what_next`).
pub fn what_next(
    view: &dyn Reader,
    views: &dyn Kept,
    limit: usize,
) -> Result<WhatNext, ChecksError> {
    let stands = Stands::of(view, Some(views));
    let mut open: Vec<(String, String)> = Vec::new();
    let mut accepted: HashSet<String> = HashSet::new();
    let mut accepted_named: Vec<(String, String)> = Vec::new();
    for record in view.records_of_type(names::record::DECISION)? {
        let dec = record?;
        if is_review(&dec.id) || views.is_withdrawn(&dec.id)? {
            continue;
        }
        let name = text(&dec.properties, "name")
            .unwrap_or_default()
            .to_string();
        match text(&dec.properties, "status").unwrap_or_default() {
            "proposed" => open.push((dec.id.clone(), name)),
            "accepted" => {
                accepted.insert(dec.id.clone());
                accepted_named.push((dec.id.clone(), name));
            }
            _ => {}
        }
    }
    accepted_named.sort();
    let mut settled_intent: HashSet<String> = HashSet::new();
    for record in view.records_of_type(names::record::REQUIREMENT)? {
        let req = record?;
        if matches!(text(&req.properties, "status"), Some("accepted" | "met"))
            && !stands.is_withdrawn(&req.id)?
        {
            settled_intent.insert(req.id.clone());
        }
    }
    open.sort();
    let open_total = open.len();
    let mut marked = Vec::new();
    let mut scored: Vec<RankedDecision> = Vec::new();
    for (id, name) in &open {
        if let Some(link) = approver_link(view, id)? {
            marked.push(AssignedDecision::from_approver_link(id, name, &link));
            continue;
        }
        let mut governs = 0u32;
        let mut blocks_scheduled = 0u32;
        for l in into(view, id, names::link::GOVERNED_BY)? {
            if is_review(&l.from) || stands.not_wanted(&l.from)?.is_some() {
                continue;
            }
            governs += 1;
            let moments = stands.near_ends(&l.from, names::link::SCHEDULED_FOR)?;
            if !moments.stand.is_empty() {
                blocks_scheduled += 1;
            }
        }
        let mut contradicts = 0u32;
        let mut contradicts_intent = 0u32;
        for l in out_of(view, id, names::link::CONTRADICTS)?
            .into_iter()
            .chain(into(view, id, names::link::CONTRADICTS)?)
        {
            if matches!(
                text(&l.properties, "alignment"),
                Some("supporting" | "conceding")
            ) {
                continue;
            }
            let other = if l.from == *id { &l.to } else { &l.from };
            if accepted.contains(other) {
                contradicts += 1;
            } else if settled_intent.contains(other) {
                contradicts_intent += 1;
            }
        }
        let score = governs + 2 * blocks_scheduled + 2 * contradicts + 2 * contradicts_intent;
        let mut because = Vec::new();
        if governs > 0 {
            because.push(format!("{governs} node(s) are governed by it"));
        }
        if blocks_scheduled > 0 {
            because.push(format!(
                "{blocks_scheduled} of them are scheduled into an increment"
            ));
        }
        if contradicts > 0 {
            because.push(format!(
                "contradicts {contradicts} accepted decision(s) — the design is inconsistent until this is settled"
            ));
        }
        if contradicts_intent > 0 {
            because.push(format!(
                "contradicts {contradicts_intent} settled requirement(s) — either the requirement is wrong or this \
                 is out of scope"
            ));
        }
        scored.push(RankedDecision {
            decision_id: id.clone(),
            name: name.clone(),
            score,
            because,
        });
    }
    scored.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.decision_id.cmp(&b.decision_id))
    });
    let pool: Vec<RankedDecision> = scored.iter().filter(|d| d.score == 0).cloned().collect();
    let unranked_pool = pool.len();
    let ranked: Vec<RankedDecision> = scored
        .into_iter()
        .filter(|d| d.score > 0)
        .take(limit)
        .collect();
    let rotation = accepted.len();
    let unexplored = if unranked_pool == 0 {
        None
    } else {
        Some(pool[rotation % unranked_pool].clone())
    };
    let mut shaping: Vec<ShapingDecision> = Vec::new();
    for (id, name) in &accepted_named {
        let mut live = 0usize;
        let mut retired = 0usize;
        let mut shapes: BTreeSet<String> = BTreeSet::new();
        for l in into(view, id, names::link::GOVERNED_BY)? {
            if is_review(&l.from) {
                continue;
            }
            let Some(source) = record_by_id(view, &l.from)? else {
                continue;
            };
            // A withdrawn decision counts toward nothing (choice C6). What else nobody wants is retired.
            let not_wanted = stands.not_wanted(&source.id)?;
            if source.record_type == names::record::DECISION && not_wanted.is_some() {
                continue;
            }
            let status = text(&source.properties, "status").unwrap_or_default();
            let dead = not_wanted.is_some()
                || match source.record_type.as_str() {
                    names::record::REQUIREMENT => status == "deferred",
                    names::record::DECISION => matches!(status, "superseded" | "rejected"),
                    _ => false,
                };
            if dead {
                retired += 1;
            } else {
                live += 1;
                shapes.insert(source.record_type.clone());
            }
        }
        if live == 0 {
            continue;
        }
        shaping.push(ShapingDecision {
            decision_id: id.clone(),
            name: name.clone(),
            governs_live: live,
            governs_retired: retired,
            shapes: shapes.into_iter().collect(),
        });
    }
    shaping.sort_by(|a, b| {
        b.governs_live
            .cmp(&a.governs_live)
            .then_with(|| a.decision_id.cmp(&b.decision_id))
    });
    shaping.truncate(limit);
    let shown = marked.len() + ranked.len() + usize::from(unexplored.is_some());
    Ok(WhatNext {
        shaping,
        not_shown: open_total.saturating_sub(shown),
        open_total,
        unranked_pool,
        rotation,
        note: format!(
            "`marked` is your own word and is never reordered by the score. `ranked` covers only decisions you have \
             NOT marked, because ranking your own marks back at you says nothing. `unexplored` is a DELIBERATE \
             sample of the {unranked_pool} open decision(s) that score zero — it is not the least important one, \
             and a decision scoring zero means nothing in the graph points at it yet, never that it does not \
             matter. The score is a rough guide, not a claim."
        ),
        marked,
        ranked,
        unexplored,
    })
}
