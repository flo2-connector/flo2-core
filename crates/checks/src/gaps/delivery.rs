//! Whether a requirement is delivered: a realized capability that a passing check covers satisfies it, or it was
//! split into requirements that are all delivered. Decomposition coverage and decisions overtaken by a promotion
//! read it.
//!
//! Drawn from reflow2 0.105.0's `report.rs` (`requirement_is_delivered`, `requirement_delivered_by_within`,
//! `requirement_directly_delivered_by`), `graph.rs` (`decomposed_children`) and `detect.rs`
//! (`capability_is_realized`, `realized_via_component`). A requirement a step of reasoning concludes is counted
//! through its satisfying and decomposing links only, as every other one is: reflow2 reads the step's rule instead,
//! which needs the evaluator (detailed design 7, choice C1, a named difference).

use super::common::{checked_somewhere, into, out_of};
use crate::check::ChecksError;
use graph::Reader;
use schema::names;

/// How deep a split is followed before the answer is no (reflow2's bound of 64).
pub(crate) const SPLIT_DEPTH: usize = 64;

/// The requirements this one was split into, by id (reflow2's `decomposed_children`).
pub(crate) fn decomposed_children(view: &dyn Reader, id: &str) -> Result<Vec<String>, ChecksError> {
    let mut kids: Vec<String> = into(view, id, names::link::DECOMPOSES)?
        .into_iter()
        .map(|l| l.from)
        .collect();
    kids.sort();
    Ok(kids)
}

/// Whether the capability is built: a file realizes it, or a component it is allocated to (reflow2's
/// `capability_is_realized`).
pub(crate) fn capability_is_realized(view: &dyn Reader, cap: &str) -> Result<bool, ChecksError> {
    if !into(view, cap, names::link::REALIZES)?.is_empty() {
        return Ok(true);
    }
    for a in out_of(view, cap, names::link::ALLOCATED_TO)? {
        if !into(view, &a.to, names::link::REALIZES)?.is_empty() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether the requirement is delivered (reflow2's `requirement_is_delivered`).
pub(crate) fn requirement_is_delivered(view: &dyn Reader, id: &str) -> Result<bool, ChecksError> {
    Ok(requirement_delivered_by(view, id)?.is_some())
}

/// What delivers the requirement, when it is delivered: the realized and checked capabilities that satisfy it, or,
/// with none, the requirements it was split into, all delivered; each in order of id (reflow2's
/// `requirement_delivered_by`).
pub(crate) fn requirement_delivered_by(
    view: &dyn Reader,
    id: &str,
) -> Result<Option<Vec<String>>, ChecksError> {
    delivered_within(view, id, SPLIT_DEPTH)
}

/// reflow2's `requirement_delivered_by_within`.
fn delivered_within(
    view: &dyn Reader,
    id: &str,
    depth: usize,
) -> Result<Option<Vec<String>>, ChecksError> {
    if depth == 0 {
        return Ok(None);
    }
    let mut by = Vec::new();
    for l in into(view, id, names::link::SATISFIES)? {
        if checked_somewhere(view, &l.from)? && capability_is_realized(view, &l.from)? {
            by.push(l.from);
        }
    }
    if !by.is_empty() {
        by.sort();
        by.dedup();
        return Ok(Some(by));
    }
    let mut children = decomposed_children(view, id)?;
    if children.is_empty() {
        return Ok(None);
    }
    for child in &children {
        if delivered_within(view, child, depth - 1)?.is_none() {
            return Ok(None);
        }
    }
    children.dedup();
    Ok(Some(children))
}
