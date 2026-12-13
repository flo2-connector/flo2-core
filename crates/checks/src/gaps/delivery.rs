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
use graph::View;

/// How deep a split is followed before the answer is no (reflow2's bound of 64).
const DEPTH: usize = 64;

/// The requirements this one was split into, by id (reflow2's `decomposed_children`).
pub(super) fn decomposed_children(view: &View, id: &str) -> Result<Vec<String>, ChecksError> {
    let mut kids: Vec<String> = into(view, id, "DECOMPOSES")?
        .into_iter()
        .map(|l| l.from)
        .collect();
    kids.sort();
    Ok(kids)
}

/// Whether the capability is built: a file realizes it, or a component it is allocated to (reflow2's
/// `capability_is_realized`).
fn capability_is_realized(view: &View, cap: &str) -> Result<bool, ChecksError> {
    if !into(view, cap, "REALIZES")?.is_empty() {
        return Ok(true);
    }
    for a in out_of(view, cap, "ALLOCATED_TO")? {
        if !into(view, &a.to, "REALIZES")?.is_empty() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether the requirement is delivered (reflow2's `requirement_is_delivered`).
pub(crate) fn requirement_is_delivered(view: &View, id: &str) -> Result<bool, ChecksError> {
    delivered_within(view, id, DEPTH)
}

/// reflow2's `requirement_delivered_by_within`, as a yes or no.
fn delivered_within(view: &View, id: &str, depth: usize) -> Result<bool, ChecksError> {
    if depth == 0 {
        return Ok(false);
    }
    for l in into(view, id, "SATISFIES")? {
        if checked_somewhere(view, &l.from)? && capability_is_realized(view, &l.from)? {
            return Ok(true);
        }
    }
    let children = decomposed_children(view, id)?;
    if children.is_empty() {
        return Ok(false);
    }
    for child in &children {
        if !delivered_within(view, child, depth - 1)? {
            return Ok(false);
        }
    }
    Ok(true)
}
