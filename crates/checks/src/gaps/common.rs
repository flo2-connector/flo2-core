//! What several gap checks read, each a few links, carried with the checks that ask them.
//!
//! Drawn from reflow2 0.105.0: `detect.rs` (`node_name`, `priority_bump`, `ordered_pair`, `component_label`),
//! `heal.rs` (`is_parked`, `parking_ruling_effect`, `all_edges_of_type`), `inference.rs` (`is_concluded`),
//! `verify.rs` (`has_passing_verification`, `capability_verification`), `frontier.rs` (`open_deferrals`, `deferred_subjects`),
//! `equivalence.rs` (`equivalent_pairs`), `alternatives.rs` (`alternatives_for`) and `relate.rs`
//! (`has_review_relation`).

use schema::names;
use std::collections::BTreeSet;

use graph::{ById, Link, Properties, Reader, Record, Value};

use crate::check::ChecksError;

/// A text property, when it is text.
pub fn text<'a>(properties: &'a Properties, key: &str) -> Option<&'a str> {
    properties.get(key).and_then(Value::as_str)
}

/// A record's name, or its id when it has none (reflow2's `node_name`).
pub fn name_of(record: &Record) -> String {
    text(&record.properties, "name")
        .unwrap_or(&record.id)
        .to_string()
}

/// A component's name, or its id when there is no such component or it has no name (reflow2's
/// `component_label`).
pub fn component_label(view: &dyn Reader, id: &str) -> String {
    match view.record(names::record::COMPONENT, id) {
        Ok(Some(c)) => name_of(&c),
        _ => id.to_string(),
    }
}

/// The record an id names, under the first of its types in the order of their names, as reflow2's index finds it.
pub fn record_by_id(view: &dyn Reader, id: &str) -> Result<Option<Record>, ChecksError> {
    Ok(match view.record_by_id(id)? {
        ById::Absent => None,
        ById::One(record) => Some(record),
        ById::Several(types) => match types.first() {
            Some(t) => view.record(t, id)?,
            None => None,
        },
    })
}

/// What a requirement's priority adds to a finding's severity (reflow2's `priority_bump`).
pub fn priority_bump(priority: &str) -> f64 {
    match priority {
        "critical" => 0.40,
        "high" => 0.25,
        "medium" => 0.10,
        _ => 0.0,
    }
}

/// Two ids in order, so `(a, b)` and `(b, a)` are one pair (reflow2's `ordered_pair`).
pub fn ordered_pair(a: &str, b: &str) -> (String, String) {
    if a <= b {
        (a.to_string(), b.to_string())
    } else {
        (b.to_string(), a.to_string())
    }
}

/// The links of one type out of a record.
pub fn out_of(view: &dyn Reader, id: &str, link_type: &str) -> Result<Vec<Link>, ChecksError> {
    Ok(view
        .links_out(id, Some(link_type))?
        .collect::<Result<_, _>>()?)
}

/// The links of one type into a record.
pub fn into(view: &dyn Reader, id: &str, link_type: &str) -> Result<Vec<Link>, ChecksError> {
    Ok(view
        .links_in(id, Some(link_type))?
        .collect::<Result<_, _>>()?)
}

/// Every link of a type whose first end is a record the design holds (reflow2's `all_edges_of_type`, which reads
/// the links out of every record it indexes).
pub fn links_of_type(view: &dyn Reader, link_type: &str) -> Result<Vec<Link>, ChecksError> {
    let mut out = Vec::new();
    for l in view.links_of_type(link_type)? {
        let l = l?;
        if !matches!(view.record_by_id(&l.from)?, ById::Absent) {
            out.push(l);
        }
    }
    Ok(out)
}

/// Whether an accepted ruling declares the record's unattached or unsatisfied state deliberate: a GOVERNED_BY with
/// `ruling: parks` to an accepted decision (reflow2's `is_parked`).
pub fn is_parked(view: &dyn Reader, id: &str) -> Result<bool, ChecksError> {
    for l in out_of(view, id, names::link::GOVERNED_BY)? {
        if text(&l.properties, "ruling") != Some("parks") {
            continue;
        }
        if let Some(d) = view.record(names::record::DECISION, &l.to)?
            && text(&d.properties, "status") == Some("accepted")
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether a step of reasoning concludes the record (reflow2's `is_concluded`).
pub fn is_concluded(view: &dyn Reader, id: &str) -> Result<bool, ChecksError> {
    Ok(view
        .links_in(id, Some(names::link::CONCLUDES))?
        .next()
        .transpose()?
        .is_some())
}

/// Whether a passing check verifies the record (reflow2's `has_passing_verification`).
pub fn has_passing_verification(view: &dyn Reader, id: &str) -> Result<bool, ChecksError> {
    for l in into(view, id, names::link::VERIFIES)? {
        if let Some(v) = view.record(names::record::VERIFICATION, &l.from)?
            && text(&v.properties, "status") == Some("passing")
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Every check that verifies the record and passes, in the order of their links.
pub fn passing_checks(view: &dyn Reader, id: &str) -> Result<Vec<Record>, ChecksError> {
    let mut passing = Vec::new();
    for l in into(view, id, names::link::VERIFIES)? {
        if let Some(v) = view.record(names::record::VERIFICATION, &l.from)?
            && text(&v.properties, "status") == Some("passing")
        {
            passing.push(v);
        }
    }
    Ok(passing)
}

/// A text property trimmed, when it is text and not empty (`frontier.rs`'s `prop`).
fn trimmed<'a>(properties: &'a Properties, key: &str) -> Option<&'a str> {
    text(properties, key)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

/// One part whose intent was deliberately left for later (reflow2's `Deferral`).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Deferral {
    /// The marker.
    pub fact_id: String,
    /// The record it was recorded against.
    pub subject_id: String,
    /// Why it was deferred, in the words it was captured in.
    pub statement: String,
    /// When, when the capture said.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
}

/// Every open deferral, oldest first, then by id: each TemporalFact of `fact_type` `deferred_derivation` with no
/// `valid_to` and nothing INVALIDATING it, a withdrawn one included, as reflow2's scan reads them (reflow2's
/// `open_deferrals`).
pub fn open_deferrals(view: &dyn Reader) -> Result<Vec<Deferral>, ChecksError> {
    let mut out = Vec::new();
    for n in view.records_of_type(names::record::TEMPORAL_FACT)? {
        let n = n?;
        if !is_open_deferral(view, &n)? {
            continue;
        }
        let prop = |k: &str| trimmed(&n.properties, k).map(str::to_string);
        out.push(Deferral {
            fact_id: n.id.clone(),
            subject_id: prop("subject_id").unwrap_or_default(),
            statement: prop("statement")
                .or_else(|| prop("name"))
                .unwrap_or_default(),
            since: prop("valid_from"),
        });
    }
    out.sort_by(|a, b| a.since.cmp(&b.since).then(a.fact_id.cmp(&b.fact_id)));
    Ok(out)
}

/// Whether one TemporalFact is an open deferral marker: its `fact_type` reads `deferred_derivation`, it holds no
/// `valid_to`, and no INVALIDATES link ends at it. The link is asked only of a fact the two properties leave open.
/// What an open deferral is, said once: [`open_deferrals`] asks it of every fact, and [`under_open_deferral`] of
/// the facts that name one record.
pub fn is_open_deferral(view: &dyn Reader, fact: &Record) -> Result<bool, ChecksError> {
    if trimmed(&fact.properties, "fact_type") != Some("deferred_derivation")
        || trimmed(&fact.properties, "valid_to").is_some()
    {
        return Ok(false);
    }
    Ok(view
        .links_in(&fact.id, Some(names::link::INVALIDATES))?
        .next()
        .transpose()?
        .is_none())
}

/// The record a TemporalFact is about, read as a deferral's subject is read: its `subject_id` with the spaces
/// around it taken off. None when there is no such fact, or it names nothing. One record read.
pub fn subject_of(view: &dyn Reader, fact_id: &str) -> Result<Option<String>, ChecksError> {
    Ok(view
        .record(names::record::TEMPORAL_FACT, fact_id)?
        .and_then(|fact| trimmed(&fact.properties, "subject_id").map(str::to_string)))
}

/// Whether one record is under an open deferral, asked of that record alone: one ask of the index for the
/// TemporalFact records whose `subject_id` is its id, and [`is_open_deferral`] of each. It is what
/// [`deferred_subjects`] answers for the record wherever a marker's `subject_id` is stored with no space around the
/// id it names. A served write is refused unless the value is a record's id, so it stores one with spaces only
/// where a record's own id is written with them; an import keeps any value and reports one that names no record.
/// It reads no type through, so it can be asked after a write (interface 7, rule 10).
///
/// [`deferred_subjects`] holds each subject with the spaces around it taken off, and none that is empty. So an id
/// that has a space at either end, or is empty, is never in that set, and is answered here without a read.
pub fn under_open_deferral(view: &dyn Reader, id: &str) -> Result<bool, ChecksError> {
    if id.is_empty() || id.trim() != id {
        return Ok(false);
    }
    let named = Value::String(id.to_string());
    for fact in view.records_by_property(names::record::TEMPORAL_FACT, "subject_id", &named)? {
        if is_open_deferral(view, &fact?)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The records under an open deferral, which the checks about intent leave alone (reflow2's
/// `deferred_subjects`).
pub fn deferred_subjects(view: &dyn Reader) -> Result<BTreeSet<String>, ChecksError> {
    Ok(open_deferrals(view)?
        .into_iter()
        .map(|d| d.subject_id)
        .filter(|s| !s.is_empty())
        .collect())
}

/// The pairs of records recorded equivalent, each pair in order (reflow2's `equivalent_pairs`).
pub fn equivalent_pairs(view: &dyn Reader) -> Result<BTreeSet<(String, String)>, ChecksError> {
    Ok(links_of_type(view, names::link::EQUIVALENT_TO)?
        .iter()
        .map(|l| ordered_pair(&l.from, &l.to))
        .collect())
}

/// Whether a link of the type joins the record to anything, either way.
pub fn linked_either_way(
    view: &dyn Reader,
    id: &str,
    link_type: &str,
) -> Result<bool, ChecksError> {
    Ok(view
        .links_out(id, Some(link_type))?
        .next()
        .transpose()?
        .is_some()
        || view
            .links_in(id, Some(link_type))?
            .next()
            .transpose()?
            .is_some())
}

/// The alternatives a decision holds open: the Artifacts GOVERNED_BY it, by id (reflow2's `alternatives_for`).
pub fn alternatives_for(view: &dyn Reader, decision_id: &str) -> Result<Vec<String>, ChecksError> {
    let mut out = Vec::new();
    for l in into(view, decision_id, names::link::GOVERNED_BY)? {
        if view.record(names::record::ARTIFACT, &l.from)?.is_some() {
            out.push(l.from);
        }
    }
    out.sort();
    Ok(out)
}

/// Whether one of the review relations joins the record to anything, either way (reflow2's
/// `has_review_relation`).
pub fn has_review_relation(view: &dyn Reader, id: &str) -> Result<bool, ChecksError> {
    for r in kinds::common::definitions::REVIEW_RELATIONS {
        if linked_either_way(view, id, r)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether a passing check verifies the capability, or a component it is allocated to (reflow2's
/// `capability_verification` reading other than `Unchecked`).
pub fn checked_somewhere(view: &dyn graph::Reader, cap: &str) -> Result<bool, ChecksError> {
    if has_passing_verification(view, cap)? {
        return Ok(true);
    }
    for l in out_of(view, cap, names::link::ALLOCATED_TO)? {
        if has_passing_verification(view, &l.to)? {
            return Ok(true);
        }
    }
    Ok(false)
}
