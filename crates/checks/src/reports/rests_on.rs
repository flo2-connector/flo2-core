//! What rests directly on a decision that a write settles (interface 10, section 11, "What rests on a decision"; detailed
//! design 7): the built things it governs or that depend on it, how many of those are checked, and the decisions made on
//! it. It is what undoing the decision would reach first.
//!
//! A decision that replaces another settles what becomes of that one's work too, so what rested on the one it replaces is
//! counted with it. Only what can be counted is said: how likely the decision is to be wrong, and what undoing it would
//! cost, are the person's to say. What a person said of a finding is kept as a decision, and settles nothing.
//!
//! flo2-core's own, carried from two needs of reflow2's design that it never built.

use std::collections::BTreeSet;

use graph::{Change, Reader, Record};
use schema::names::{link, record};
use serde::Serialize;

use crate::check::ChecksError;
use crate::finding::is_an_acknowledgement;
use crate::gaps::common::{into, name_of, out_of, record_by_id, text};
use crate::gaps::stands::Stands;

/// With this many built things and decisions on it, the person is asked before a decision is settled (the owner's word,
/// 2026-12-31). With fewer the count is only said.
pub const ASKED_FROM: usize = 5;

/// How many of them are named; the counts are whole.
const NAMED: usize = 5;

/// A decision that a write settles, and what rests directly on it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RestsOn {
    pub decision: String,
    pub name: String,
    /// The things built that it governs, or that depend on it.
    pub built: usize,
    /// How many of those a passing check covers.
    pub checked: usize,
    /// The other decisions made on it.
    pub decisions: usize,
    /// The first of them, the decisions before the built things.
    pub first: Vec<Resting>,
    /// The accepted decisions it replaces, whose work is counted here.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub replaces: Vec<String>,
}

impl RestsOn {
    /// Whether so much rests on it that the person is asked first.
    pub fn is_much(&self) -> bool {
        self.built + self.decisions >= ASKED_FROM
    }
}

/// One thing that rests on it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Resting {
    pub node_id: String,
    pub node_type: String,
    pub name: String,
}

/// The decisions a write settles that something rests on, in order of id: each that reads accepted and did not before, and
/// each accepted one that newly replaces an accepted decision.
pub fn settled(
    before: &dyn Reader,
    after: &dyn Reader,
    changes: &[Change],
) -> Result<Vec<RestsOn>, ChecksError> {
    let stands = Stands::of(after, None);
    let mut found = Vec::new();
    for id in touched(changes) {
        if is_an_acknowledgement(id) {
            continue;
        }
        let Some(decision) = accepted(after, id)? else {
            continue;
        };
        if stands.is_withdrawn(id)? {
            continue;
        }
        let was_accepted = accepted(before, id)?.is_some();
        let mut replaces = Vec::new();
        for l in out_of(after, id, link::OBSOLETES)? {
            let replaced_already =
                was_accepted && before.link(link::OBSOLETES, id, &l.to)?.is_some();
            if !replaced_already && accepted(before, &l.to)?.is_some() {
                replaces.push(l.to);
            }
        }
        if was_accepted && replaces.is_empty() {
            continue;
        }
        replaces.sort();
        found.extend(read(stands, &decision, replaces)?);
    }
    Ok(found)
}

/// The decisions the write may have settled: one it made or whose status it changed, and one it drew a replacing link from.
fn touched(changes: &[Change]) -> BTreeSet<&str> {
    let mut ids = BTreeSet::new();
    for change in changes {
        match change {
            Change::RecordCreated {
                record_type, id, ..
            } if record_type == record::DECISION => {
                ids.insert(id.as_str());
            }
            Change::RecordChanged {
                record_type,
                id,
                properties,
            } if record_type == record::DECISION && properties.iter().any(|p| p == "status") => {
                ids.insert(id.as_str());
            }
            Change::LinkCreated {
                link_type, from, ..
            } if link_type == link::OBSOLETES => {
                ids.insert(from.as_str());
            }
            _ => {}
        }
    }
    ids
}

/// The decision, when it reads accepted.
fn accepted(view: &dyn Reader, id: &str) -> Result<Option<Record>, ChecksError> {
    let decision = view.record(record::DECISION, id)?;
    Ok(decision.filter(|d| text(&d.properties, "status") == Some("accepted")))
}

fn read(
    stands: Stands<'_>,
    decision: &Record,
    replaces: Vec<String>,
) -> Result<Option<RestsOn>, ChecksError> {
    let mut resting = BTreeSet::new();
    for id in std::iter::once(&decision.id).chain(&replaces) {
        for link_type in [link::GOVERNED_BY, link::DEPENDS_ON] {
            for l in into(stands.view(), id, link_type)? {
                resting.insert(l.from);
            }
        }
    }
    let (mut decisions, mut built, mut checked) = (Vec::new(), Vec::new(), 0);
    for id in resting {
        if id == decision.id || replaces.contains(&id) || stands.not_wanted(&id)?.is_some() {
            continue;
        }
        let Some(one) = record_by_id(stands.view(), &id)? else {
            continue;
        };
        let row = Resting {
            node_type: one.record_type.clone(),
            name: name_of(&one),
            node_id: id,
        };
        if one.record_type == record::DECISION {
            if !is_an_acknowledgement(&one.id) {
                decisions.push(row);
            }
        } else if is_built(stands, &one)? {
            checked += usize::from(is_checked(stands, &one)?);
            built.push(row);
        }
    }
    if decisions.is_empty() && built.is_empty() {
        return Ok(None);
    }
    Ok(Some(RestsOn {
        decision: decision.id.clone(),
        name: name_of(decision),
        built: built.len(),
        checked,
        decisions: decisions.len(),
        first: decisions.into_iter().chain(built).take(NAMED).collect(),
        replaces,
    }))
}

/// The functions that satisfy a requirement and stand.
fn functions_of(stands: Stands<'_>, requirement: &Record) -> Result<Vec<String>, ChecksError> {
    Ok(stands.far_ends(&requirement.id, link::SATISFIES)?.stand)
}

/// Whether something of it is built: a file is; a function as every report reads it; a requirement when a function that
/// satisfies it is; and anything else when a file that stands realizes it.
fn is_built(stands: Stands<'_>, one: &Record) -> Result<bool, ChecksError> {
    match one.record_type.as_str() {
        record::ARTIFACT => Ok(true),
        record::CAPABILITY => stands.is_built(&one.id),
        record::REQUIREMENT => {
            for function in functions_of(stands, one)? {
                if stands.is_built(&function)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        _ => Ok(!stands.far_ends(&one.id, link::REALIZES)?.stand.is_empty()),
    }
}

/// Whether a passing check covers it: a function also through its parts, a requirement also through its functions.
fn is_checked(stands: Stands<'_>, one: &Record) -> Result<bool, ChecksError> {
    match one.record_type.as_str() {
        record::CAPABILITY => stands.is_checked_somewhere(&one.id),
        record::REQUIREMENT => {
            for function in functions_of(stands, one)? {
                if stands.is_checked_somewhere(&function)? {
                    return Ok(true);
                }
            }
            stands.is_checked(&one.id)
        }
        _ => stands.is_checked(&one.id),
    }
}
