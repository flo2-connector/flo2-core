//! What a write turned refuted, said on its reply under `now_refuted` (interface 10; detailed design 11): each claim or
//! step that reads refuted, defeated or conceded after the write and did not before it, with what holds against it and, for
//! a claim, how to keep the two as an open dispute instead.
//!
//! Drawn from reflow2 0.105.0's `crates/reflow2-mcp/src/service.rs` (`watch_attacks`, `with_now_refuted`,
//! `bulk_result_refuting`) and, for `draw_edges`, `tools/query.rs`. Seven of the tools that ask it are reflow2's:
//! `add_requirement`, `add_constraint`, `add_decision`, `review_relations`, `create_edge`, `create_edges` and `draw_edges`;
//! `add_inference` is the eighth (the owner's word of 2026-12-25), and asks it as `draw_edges` does.
//!
//! Both readings are of the write's own batch, one before the write and one after it, so they are of one design and nobody
//! else's write is between them. Only a contradiction refutes, so a write in which none is met is read no further
//! ([`checks::reports::reasoning::Watched`]).

use std::collections::BTreeSet;

use checks::reports::reasoning::{Attack, Watched};
use graph::{Batch, Properties, Reader};
use kinds::typed_links::review::ReviewLink;
use schema::names;
use serde_json::{Map, Value, json};

use crate::answer::Answer;

/// The field of the reply.
const FIELD: &str = "now_refuted";

/// What a write of the record `by`, or of these contradictions, could turn refuted, as it reads before the write.
pub(crate) fn watch(batch: &Batch, by: Option<&str>, drawn: &[Attack]) -> Result<Watched, Answer> {
    Watched::by_attacks(batch, by, drawn).map_err(|e| Answer::Failure(e.to_string()))
}

/// The contradiction a link of any type draws; none when it is of another type.
pub(crate) fn drawn(link_type: &str, to: &str, properties: &Properties) -> Option<Attack> {
    (link_type == names::link::CONTRADICTS).then(|| Attack {
        to: to.to_string(),
        alignment: properties
            .get("alignment")
            .and_then(graph::Value::as_str)
            .map(str::to_string),
    })
}

/// The contradictions among the relations a review draws from `id`, or to it.
pub(crate) fn reviewed(id: &str, links: Option<&Vec<ReviewLink>>) -> Vec<Attack> {
    let links = links.into_iter().flatten();
    links
        .filter(|l| l.relation == names::link::CONTRADICTS)
        .map(|l| Attack {
            to: match l.incoming {
                Some(true) => id.to_string(),
                _ => l.other_id.clone(),
            },
            alignment: l.alignment.clone(),
        })
        .collect()
}

/// What a batch of typed links could turn refuted, or a step written with its links: every record the arguments name, and
/// what each of them objects to, since a link can make an objection hold.
pub(crate) fn watch_links<'a>(
    batch: &Batch,
    arguments: impl Iterator<Item = &'a Map<String, Value>>,
) -> Result<Watched, Answer> {
    let mut named = BTreeSet::new();
    for value in arguments.flat_map(Map::values) {
        match value {
            Value::String(id) => drop(named.insert(id.clone())),
            Value::Array(items) => {
                named.extend(items.iter().filter_map(Value::as_str).map(str::to_string));
            }
            _ => {}
        }
    }
    Watched::by_links(batch, &named).map_err(|e| Answer::Failure(e.to_string()))
}

/// Put on the reply what the write turned refuted, when it turned anything.
pub(crate) fn put(
    reader: &dyn Reader,
    watched: &Watched,
    reply: &mut Map<String, Value>,
) -> Result<(), Answer> {
    let turned = watched
        .turned(reader)
        .map_err(|e| Answer::Failure(e.to_string()))?;
    if !turned.is_empty() {
        reply.insert(FIELD.into(), json!(turned));
    }
    Ok(())
}
