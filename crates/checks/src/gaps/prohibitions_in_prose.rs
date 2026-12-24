//! Prohibitions written only in prose: requirements, capabilities, components, interfaces and accepted decisions
//! whose own text says "must never" or the like, with no Constraint binding them. One finding for the whole design.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_prohibitions_in_prose`, `PROHIBITION_PHRASES`), with its
//! severity and most of its words. reflow2's use `constrains`, which flo2-core runs only as a `draw_edges` item, as
//! a verb and as a tool to call, so the words say what it does and how it is drawn (interface 10, rule 7 and
//! section 8).

use schema::names;
use std::collections::BTreeMap;

use super::common::{is_parked, text};
use super::stands::Stands;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};

/// The prohibitions-in-prose check.
#[derive(Debug)]
pub(crate) struct ProhibitionsInProse;

/// The phrases read as a standing prohibition.
const PROHIBITION_PHRASES: [&str; 6] = [
    "must never",
    "must not ever",
    "is not allowed to",
    "are not allowed to",
    "never allowed",
    "is forbidden",
];

/// The record types read, in reflow2's order.
const SCANNED: [&str; 5] = [
    names::record::REQUIREMENT,
    names::record::CAPABILITY,
    names::record::COMPONENT,
    names::record::INTERFACE,
    names::record::DECISION,
];

/// The properties whose text is read.
const FIELDS: [&str; 4] = ["name", "statement", "description", "decision"];

impl Check for ProhibitionsInProse {
    fn name(&self) -> &'static str {
        "prohibitions_in_prose"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::ProhibitionInProse]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let stands = Stands::of(view, Some(views));
        let mut population = 0usize;
        let mut hits: Vec<(String, String, &'static str)> = Vec::new();
        for ty in SCANNED {
            for n in live_records(view, views, ty)? {
                if ty == names::record::DECISION
                    && text(&n.properties, "status") != Some("accepted")
                {
                    continue;
                }
                population += 1;
                let joined: String = FIELDS
                    .iter()
                    .filter_map(|k| text(&n.properties, k))
                    .collect::<Vec<_>>()
                    .join(" ")
                    .to_lowercase();
                let Some(phrase) = PROHIBITION_PHRASES
                    .iter()
                    .copied()
                    .find(|p| joined.contains(p))
                else {
                    continue;
                };
                if is_parked(view, &n.id)? {
                    continue;
                }
                let bound_by = stands.far_ends(&n.id, names::link::CONSTRAINS)?;
                if !bound_by.stand.is_empty() {
                    continue;
                }
                hits.push((n.id.clone(), ty.to_string(), phrase));
            }
        }
        if hits.is_empty() {
            return Ok(Ran::Findings(Vec::new()));
        }
        hits.sort();
        let n = hits.len();
        let affected: Vec<String> = hits.iter().map(|(id, _, _)| id.clone()).collect();
        let mut by_type: BTreeMap<&str, usize> = BTreeMap::new();
        for (_, ty, _) in &hits {
            *by_type.entry(ty.as_str()).or_insert(0) += 1;
        }
        let by_type_line = by_type
            .iter()
            .map(|(t, c)| format!("{t} {c}"))
            .collect::<Vec<_>>()
            .join(", ");
        let listed: Vec<String> = hits
            .iter()
            .map(|(id, _, phrase)| format!("{id} (\"{phrase}\")"))
            .collect();
        Ok(Ran::Findings(vec![Finding::new(
            FindingName::ProhibitionInProse,
            Scope::Project,
            0.35,
            format!(
                "{n} prohibition(s) live in prose where no check can read them ({by_type_line})"
            ),
            format!(
                "{n} of {population} design node(s) say \"must never\", \"is not allowed to\" or the like in their \
                 own text, and no Constraint binds them. capture-intent's routing table sends a prohibition with no \
                 number in it to a Constraint, NOT a Requirement — a Constraint can CONSTRAIN what it binds and be \
                 read by the checks; a sentence inside a requirement's prose cannot. For each: if the sentence \
                 IS a standing prohibition, `add_constraint` with it as the `statement` and join it to what it \
                 binds with a `draw_edges` item `constrains` — leave the prose as it is, the Constraint is the queryable home, not a \
                 replacement, and nothing about the node's status moves. If the phrase is incidental (a quoted \
                 rule, an aside), acknowledge this once; it is one finding about the practice. Do not file a \
                 Constraint to clear the count: a false constraint binds nothing and reads as law."
            ),
            affected,
            1,
            format!(
                "{n} live node(s) of type Requirement/Capability/Component/Interface/accepted Decision carry one of \
                 {:?} in name, statement, description or decision text and have no incoming CONSTRAINS; \
                 {population} such node(s) were scanned. Proposed Decisions (brainstormed ideas), DesignRules (a \
                 \"we never\" there is home), Constraints, records (ChangeEvent, TemporalFact, Verification), the \
                 rationale field, and parked nodes are excluded. \"shall not\" is deliberately not matched: it is \
                 the requirement idiom, not house law. Matched: {}.",
                PROHIBITION_PHRASES,
                listed.join("; ")
            ),
        )]))
    }
}
