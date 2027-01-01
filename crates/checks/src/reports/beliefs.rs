//! What rested on a belief that stopped being true (interface 10, section 11, "A belief that stops being true"; detailed
//! design 7): for the reply of the write that ends it, and for `loop_status` while something still rests on it.
//!
//! A belief is something held true of the world that nobody on the design controls: the supplier stays in business, the rule
//! stays as it is. It is kept as a dated finding whose `fact_type` is [`BELIEF`], and what rests on it DEPENDS_ON it. It has
//! ended when it holds the day it stopped being true (`valid_to`), when something invalidates it, or when an accepted decision
//! withdrew it. A person says so: nothing here looks at the world.
//!
//! flo2-core's own (the owner's word, 2026-12-31), on a need of reflow2's design that it never built.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Change, Reader, Record};
use schema::names::{link, record};
use serde::Serialize;
use views::Kept;

use crate::check::ChecksError;
use crate::finding::{is_an_acknowledgement, stands_without_it_id};
use crate::gaps::common::{into, name_of, out_of, record_by_id, text};
use crate::gaps::fix_sweep::finding_is_closed;
use crate::gaps::stands::Stands;
use crate::run::{Until, acknowledgement};

/// The `fact_type` of a belief.
pub const BELIEF: &str = "belief";

/// The most records named for one belief a write ends.
const NAMED: usize = 25;

/// The most records looked at for one belief: past it the count reads "at least".
const LOOKED_AT: usize = 500;

/// The records that tell what happened.
const HISTORY: [&str; 3] = [record::CHANGE_EVENT, record::SNAPSHOT, record::DRIFT_EVENT];

/// A belief that is true no longer, and what rested on it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ended {
    pub belief: String,
    pub name: String,
    /// The day it stopped being true, where it says one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// How many records rested on it, directly or through another.
    pub rested_on_it: usize,
    /// How many of them did so directly.
    pub directly: usize,
    /// Whether there may be more than were counted.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub or_more: bool,
    /// The first of them, the nearest first.
    pub first: Vec<Rested>,
}

/// One record that rested on it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Rested {
    pub node_id: String,
    pub node_type: String,
    pub name: String,
    /// The record it rests on the belief through; none when it does so directly.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub through: Option<String>,
    /// For one that rests on it directly, the id a person's answer is given under that it stands without the belief.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer_under: Option<String>,
}

/// The beliefs a write ended that something rested on, in order of id, each with everything that did.
pub fn ended_by_the_write(
    before: &dyn Reader,
    after: &dyn Reader,
    changes: &[Change],
) -> Result<Vec<Ended>, ChecksError> {
    let (was, is) = (Stands::of(before, None), Stands::of(after, None));
    let mut found = Vec::new();
    for id in touched(after, changes)? {
        let Some(belief) = belief(after, &id)? else {
            continue;
        };
        if !has_ended(is, &belief)? {
            continue;
        }
        if let Some(earlier) = self::belief(before, &id)?
            && has_ended(was, &earlier)?
        {
            continue;
        }
        let ended = everything_on(is, &belief)?;
        found.extend((ended.rested_on_it > 0).then_some(ended));
    }
    Ok(found)
}

/// The beliefs of the design that are true no longer and that something still rests on directly, in order of id: without what a
/// person said stands without the belief. Stopped when `until` is past, since a part of the answer would read as the whole.
pub fn still_rested_on(
    view: &dyn Reader,
    kept: &dyn Kept,
    until: Until,
) -> Result<Vec<Ended>, ChecksError> {
    let stands = Stands::of(view, Some(kept));
    let mut found = Vec::new();
    for fact in view.records_of_type(record::TEMPORAL_FACT)? {
        if until.is_past() {
            return Err(ChecksError::Stopped);
        }
        let fact = fact?;
        if !is_a_belief(&fact) || !has_ended(stands, &fact)? {
            continue;
        }
        let mut first = Vec::new();
        for row in directly_on(stands, &fact.id, &BTreeSet::new())? {
            let answer_under = stands_without_it_id(&row.node_id, &fact.id);
            if acknowledgement(view, &answer_under)?.is_none() {
                first.push(Rested {
                    answer_under: Some(answer_under),
                    ..row
                });
            }
        }
        if !first.is_empty() {
            found.push(Ended {
                since: since(&fact),
                name: name_of(&fact),
                belief: fact.id,
                rested_on_it: first.len(),
                directly: first.len(),
                or_more: false,
                first,
            });
        }
    }
    found.sort_by(|a, b| a.belief.cmp(&b.belief));
    Ok(found)
}

/// Which record an answer given under `answer_under` says stands without which belief, among the records it names.
pub fn answered<'a>(answer_under: &str, named: &'a [String]) -> Option<(&'a str, &'a str)> {
    let mut pairs = named
        .iter()
        .flat_map(|one| named.iter().map(move |belief| (one, belief)));
    pairs
        .find(|(one, belief)| stands_without_it_id(one, belief) == answer_under)
        .map(|(one, belief)| (one.as_str(), belief.as_str()))
}

fn is_a_belief(fact: &Record) -> bool {
    text(&fact.properties, "fact_type").map(str::trim) == Some(BELIEF)
}

fn belief(view: &dyn Reader, id: &str) -> Result<Option<Record>, ChecksError> {
    Ok(view.record(record::TEMPORAL_FACT, id)?.filter(is_a_belief))
}

fn has_ended(stands: Stands<'_>, belief: &Record) -> Result<bool, ChecksError> {
    Ok(finding_is_closed(stands, belief)? || stands.is_withdrawn(&belief.id)?)
}

fn since(belief: &Record) -> Option<String> {
    text(&belief.properties, "valid_to")
        .filter(|day| !day.trim().is_empty())
        .map(str::to_string)
}

/// The findings a write may have ended: one it made or whose day or type it changed, one it invalidated or withdrew, and those
/// that a decision whose status it moved withdraws.
fn touched(after: &dyn Reader, changes: &[Change]) -> Result<BTreeSet<String>, ChecksError> {
    let mut ids = BTreeSet::new();
    for change in changes {
        match change {
            Change::RecordCreated { record_type, id } if record_type == record::TEMPORAL_FACT => {
                ids.insert(id.clone());
            }
            Change::RecordChanged {
                record_type,
                id,
                properties,
            } => {
                let moved = |name: &str| properties.iter().any(|p| p == name);
                if record_type == record::TEMPORAL_FACT && (moved("valid_to") || moved("fact_type"))
                {
                    ids.insert(id.clone());
                }
                if record_type == record::DECISION && moved("status") {
                    ids.extend(
                        out_of(after, id, link::OBSOLETES)?
                            .into_iter()
                            .map(|l| l.to),
                    );
                }
            }
            Change::LinkCreated { link_type, to, .. }
                if link_type == link::INVALIDATES || link_type == link::OBSOLETES =>
            {
                ids.insert(to.clone());
            }
            _ => {}
        }
    }
    Ok(ids)
}

fn everything_on(stands: Stands<'_>, belief: &Record) -> Result<Ended, ChecksError> {
    let nearest = directly_on(stands, &belief.id, &BTreeSet::from([belief.id.clone()]))?;
    let reached = Reached::from(stands, &belief.id, nearest)?;
    Ok(Ended {
        belief: belief.id.clone(),
        name: name_of(belief),
        since: since(belief),
        rested_on_it: reached.all,
        directly: reached.directly,
        or_more: reached.or_more,
        first: reached.first,
    })
}

/// What is reached from the records a thing touches directly: those, what depends on them, is governed by them or satisfies them,
/// and so on, each once and by the shortest way. For a belief that ended and, in `risks`, for a risk that happened.
pub(super) struct Reached {
    /// How many, at least.
    pub all: usize,
    pub directly: usize,
    /// Whether there may be more than were counted.
    pub or_more: bool,
    /// The first of them, the nearest first.
    pub first: Vec<Rested>,
}

impl Reached {
    pub(super) fn from(
        stands: Stands<'_>,
        start: &str,
        mut nearest: Vec<Rested>,
    ) -> Result<Self, ChecksError> {
        let mut seen = BTreeSet::from([start.to_string()]);
        let directly = nearest.len();
        let mut all = Vec::new();
        while !nearest.is_empty() && all.len() < LOOKED_AT {
            seen.extend(nearest.iter().map(|row| row.node_id.clone()));
            let mut next: BTreeMap<String, Rested> = BTreeMap::new();
            for row in &nearest {
                for further in directly_on(stands, &row.node_id, &seen)? {
                    next.entry(further.node_id.clone()).or_insert(Rested {
                        through: Some(row.node_id.clone()),
                        ..further
                    });
                }
            }
            all.extend(nearest);
            nearest = next.into_values().collect();
        }
        Ok(Self {
            all: all.len(),
            directly,
            or_more: !nearest.is_empty(),
            first: all.into_iter().take(NAMED).collect(),
        })
    }
}

/// What stands and rests on a record one link away, in order of id: without what is in `seen`, what a person said of a finding,
/// and the records that tell what happened, which rest on nothing.
fn directly_on(
    stands: Stands<'_>,
    id: &str,
    seen: &BTreeSet<String>,
) -> Result<Vec<Rested>, ChecksError> {
    let mut found = BTreeMap::new();
    for link_type in [link::DEPENDS_ON, link::GOVERNED_BY, link::SATISFIES] {
        for l in into(stands.view(), id, link_type)? {
            if seen.contains(&l.from)
                || is_an_acknowledgement(&l.from)
                || stands.not_wanted(&l.from)?.is_some()
            {
                continue;
            }
            let Some(one) = record_by_id(stands.view(), &l.from)? else {
                continue;
            };
            if !HISTORY.contains(&one.record_type.as_str()) {
                let row = Rested {
                    name: name_of(&one),
                    node_type: one.record_type,
                    node_id: l.from.clone(),
                    through: None,
                    answer_under: None,
                };
                found.insert(l.from, row);
            }
        }
    }
    Ok(found.into_values().collect())
}
