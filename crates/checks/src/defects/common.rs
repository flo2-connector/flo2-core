//! What several defect checks read: a record's status, whether a decision is a parked idea, and the decision two
//! records are both governed by.
//!
//! Drawn from reflow2 0.105.0's `heal.rs` (`is_parked_idea`, `resolving_decision`, `common_governor`).

use schema::names;
use std::collections::BTreeMap;

use graph::{Link, Reader, Record};

use crate::check::ChecksError;
use crate::gaps::common::{out_of, text};

/// The record an id names, under its type in the index.
pub(super) fn record_in(
    view: &dyn Reader,
    index: &BTreeMap<String, String>,
    id: &str,
) -> Result<Option<Record>, ChecksError> {
    match index.get(id) {
        Some(t) => Ok(view.record(t, id)?),
        None => Ok(None),
    }
}

/// The record's `status`, when it has one.
pub(super) fn status(record: &Record) -> Option<&str> {
    text(&record.properties, "status")
}

/// Whether the id names a decision that is an idea not yet settled: `proposed`, and not a choice somebody faced
/// (reflow2's `is_parked_idea`).
pub(super) fn is_parked_idea(
    view: &dyn Reader,
    index: &BTreeMap<String, String>,
    id: &str,
) -> Result<bool, ChecksError> {
    if index.get(id).map(String::as_str) != Some(names::record::DECISION) {
        return Ok(false);
    }
    Ok(view.record(names::record::DECISION, id)?.is_some_and(|d| {
        status(&d) == Some("proposed") && text(&d.properties, "kind") != Some("choice")
    }))
}

/// A decision of this status that both records are governed by, if one is (reflow2's `common_governor`).
pub(super) fn common_governor(
    view: &dyn Reader,
    index: &BTreeMap<String, String>,
    a: &str,
    b: &str,
    wanted: &str,
) -> Result<Option<String>, ChecksError> {
    let governors = |id: &str| -> Result<Vec<String>, ChecksError> {
        let mut out = Vec::new();
        for l in out_of(view, id, names::link::GOVERNED_BY)? {
            if index.get(&l.to).map(String::as_str) != Some(names::record::DECISION) {
                continue;
            }
            if view
                .record(names::record::DECISION, &l.to)?
                .is_some_and(|d| status(&d) == Some(wanted))
            {
                out.push(l.to);
            }
        }
        Ok(out)
    };
    let of_b = governors(b)?;
    Ok(governors(a)?.into_iter().find(|d| of_b.contains(d)))
}

/// The links of a type out of records the design holds (reflow2's `all_edges_of_type`, which walks the index).
pub(super) fn links_from_held(
    view: &dyn Reader,
    index: &BTreeMap<String, String>,
    link_type: &str,
) -> Result<Vec<Link>, ChecksError> {
    let mut out = Vec::new();
    for l in view.links_of_type(link_type)? {
        let l = l?;
        if index.contains_key(&l.from) {
            out.push(l);
        }
    }
    Ok(out)
}
