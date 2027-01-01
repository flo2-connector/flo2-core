//! What may go wrong, and what did (interface 10, section 11, "A risk"; detailed design 7): for the reply of the write that says
//! a risk happened, and for `loop_status`.
//!
//! A risk is a record of its own, from the schema's second version. RISKS runs from it to each record it threatens, and MITIGATES
//! to it from what answers it. An open one is asked about while nobody owns it, nothing answers it or it names nothing it
//! threatens, and once more for each increment that something it threatens is scheduled for. One that asks nothing is named all the
//! same while it is open, so that it is not forgotten for being well looked after. One that happened names what it threatened, until a person has said of each whether it still stands. How likely a risk is and how bad are a person's to say,
//! and nothing here weighs them beyond the order the open ones are named in.
//!
//! flo2-core's own (the owner's word, 2026-12-31), from the systems-engineering template's rule on risks.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Change, Reader, Record};
use schema::names::{link, record};
use serde::Serialize;
use views::Kept;

use super::beliefs::{Reached, Rested};
use crate::check::ChecksError;
use crate::finding::{risk_is_taken_id, stands_without_it_id};
use crate::gaps::common::{name_of, record_by_id, text};
use crate::gaps::stands::Stands;
use crate::run::{Until, acknowledgement};
use crate::shared::live_records;

/// What the risks of a design ask of a person.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Risks {
    /// How many are open.
    pub open: usize,
    /// The open ones something is to be asked of: the worse and likelier first.
    pub to_ask: Vec<ToAsk>,
    /// The open ones with nothing to ask of them, in the same order: they may happen still.
    pub watched: Vec<Watched>,
    /// Those that happened and whose threatened records nobody has answered for, in order of id.
    pub happened: Vec<Happened>,
}

/// One thing an open risk leaves to be asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Lack {
    /// Nobody owns it.
    Owner,
    /// Nothing answers it.
    Answer,
    /// It names nothing that it threatens.
    WhatItThreatens,
}

impl Lack {
    /// Each of them.
    pub const ALL: [Self; 3] = [Self::Owner, Self::Answer, Self::WhatItThreatens];

    /// Its name, as it is written in a reply.
    pub fn name(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Answer => "answer",
            Self::WhatItThreatens => "what_it_threatens",
        }
    }
}

/// An open risk with something to ask of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ToAsk {
    pub risk: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub likelihood: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consequence: Option<String>,
    /// What it lacks, each with the id a person's answer is given under that it needs none.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub lacks: BTreeMap<Lack, String>,
    /// What it threatens in the current increment, where that was not answered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub in_this_increment: Option<InThisIncrement>,
}

/// An open risk with nothing to ask of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Watched {
    pub risk: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub likelihood: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consequence: Option<String>,
    /// Who watches it, as it says itself or by the first record it is owned by. None where a person said it needs nobody.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
}

/// What a risk threatens of the current increment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InThisIncrement {
    pub threatens: Vec<String>,
    /// The increment, which an answer names beside the risk.
    pub increment: String,
    pub answer_under: String,
}

/// A risk that happened, and what it threatened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Happened {
    pub risk: String,
    pub name: String,
    /// The day it happened, where it says one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub happened_at: Option<String>,
    /// How many records it threatened, directly or through another.
    pub threatened: usize,
    /// How many of them directly.
    pub directly: usize,
    /// Whether there may be more than were counted.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub or_more: bool,
    /// The first of them, the nearest first.
    pub first: Vec<Rested>,
}

/// What a person's answer of a risk was about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnsweredOfARisk {
    /// That a risk needs no more said or done of this.
    NeedsNo(String, Lack),
    /// That a risk is taken into an increment as it stands.
    TakenInto(String, String),
}

/// The risks a write says happened, in order of id, each with everything it threatened.
pub fn happened_by_the_write(
    before: &dyn Reader,
    after: &dyn Reader,
    changes: &[Change],
) -> Result<Vec<Happened>, ChecksError> {
    let mut ids = BTreeSet::new();
    for change in changes {
        match change {
            Change::RecordCreated { record_type, id }
            | Change::RecordChanged {
                record_type, id, ..
            } if record_type == record::RISK => {
                ids.insert(id.as_str());
            }
            _ => {}
        }
    }
    let stands = Stands::of(after, None);
    let mut found = Vec::new();
    for id in ids {
        let happened = |view: &dyn Reader| -> Result<Option<Record>, ChecksError> {
            Ok(view.record(record::RISK, id)?.filter(has_happened))
        };
        let Some(risk) = happened(after)? else {
            continue;
        };
        if happened(before)?.is_none() && !stands.is_withdrawn(id)? {
            found.push(threatened_by(stands, &risk)?);
        }
    }
    Ok(found)
}

/// What the risks of the design ask of a person. `increment` is the current one, where there is one. Stopped when `until` is past,
/// since a part of the answer would read as the whole.
pub fn risks(
    view: &dyn Reader,
    kept: &dyn Kept,
    increment: Option<&str>,
    until: Until,
) -> Result<Risks, ChecksError> {
    let stands = Stands::of(view, Some(kept));
    let mut found = Risks::default();
    for risk in live_records(view, kept, record::RISK)? {
        if until.is_past() {
            return Err(ChecksError::Stopped);
        }
        if has_happened(&risk) {
            found.happened.extend(not_answered(stands, &risk)?);
        } else if text(&risk.properties, "status") != Some("retired") {
            found.open += 1;
            match to_ask(stands, &risk, increment)? {
                Some(one) => found.to_ask.push(one),
                None => found.watched.push(watched(stands, &risk)?),
            }
        }
    }
    found.happened.sort_by(|a, b| a.risk.cmp(&b.risk));
    found
        .to_ask
        .sort_by_cached_key(|r| weightier_first(&r.consequence, &r.likelihood, &r.risk));
    found
        .watched
        .sort_by_cached_key(|r| weightier_first(&r.consequence, &r.likelihood, &r.risk));
    Ok(found)
}

/// What an answer given under `answer_under` says of a risk, among the records it names.
pub fn answered_of_a_risk(answer_under: &str, named: &[String]) -> Option<AnsweredOfARisk> {
    for risk in named {
        for lack in Lack::ALL {
            if risk_is_taken_id(risk, lack.name()) == answer_under {
                return Some(AnsweredOfARisk::NeedsNo(risk.clone(), lack));
            }
        }
        for increment in named {
            if risk_is_taken_id(risk, increment) == answer_under {
                return Some(AnsweredOfARisk::TakenInto(risk.clone(), increment.clone()));
            }
        }
    }
    None
}

fn has_happened(risk: &Record) -> bool {
    text(&risk.properties, "status") == Some("happened")
}

/// What is said of how bad or how likely a risk is, the weightier first; one nobody has judged stands before a low one.
fn weight(said: Option<&str>) -> u8 {
    match said {
        Some("critical") => 0,
        Some("high") => 1,
        Some("medium") => 2,
        Some("low") => 4,
        _ => 3,
    }
}

/// Where an open risk stands among the others: the worse first, then the likelier, then by id.
fn weightier_first(
    consequence: &Option<String>,
    likelihood: &Option<String>,
    id: &str,
) -> (u8, u8, String) {
    (
        weight(consequence.as_deref()),
        weight(likelihood.as_deref()),
        id.to_string(),
    )
}

/// Who watches a risk: who it says itself, or else the first record it is owned by.
fn owner_of(stands: Stands<'_>, risk: &Record) -> Result<Option<String>, ChecksError> {
    let said = text(&risk.properties, "owner").filter(|who| !who.trim().is_empty());
    if let Some(who) = said {
        return Ok(Some(who.to_string()));
    }
    let joined = stands.near_ends(&risk.id, link::OWNED_BY)?.stand;
    Ok(joined.into_iter().next())
}

fn watched(stands: Stands<'_>, risk: &Record) -> Result<Watched, ChecksError> {
    let said = |name: &str| text(&risk.properties, name).map(str::to_string);
    Ok(Watched {
        risk: risk.id.clone(),
        name: name_of(risk),
        likelihood: said("likelihood"),
        consequence: said("consequence"),
        owner: owner_of(stands, risk)?,
    })
}

fn to_ask(
    stands: Stands<'_>,
    risk: &Record,
    increment: Option<&str>,
) -> Result<Option<ToAsk>, ChecksError> {
    let view = stands.view();
    let threatens = stands.near_ends(&risk.id, link::RISKS)?.stand;
    let owned = owner_of(stands, risk)?.is_some();
    let mut answered = false;
    for one in stands.far_ends(&risk.id, link::MITIGATES)?.stand {
        answered |= stands.not_wanted(&one)?.is_none();
    }
    let mut lacks = BTreeMap::new();
    for (lack, there) in [
        (Lack::Owner, owned),
        (Lack::Answer, answered),
        (Lack::WhatItThreatens, !threatens.is_empty()),
    ] {
        let answer_under = risk_is_taken_id(&risk.id, lack.name());
        if !there && acknowledgement(view, &answer_under)?.is_none() {
            lacks.insert(lack, answer_under);
        }
    }
    let mut in_this_increment = None;
    if let Some(increment) = increment {
        let mut now = Vec::new();
        for id in threatens {
            if view.link(link::SCHEDULED_FOR, &id, increment)?.is_some() {
                now.push(id);
            }
        }
        let answer_under = risk_is_taken_id(&risk.id, increment);
        if !now.is_empty() && acknowledgement(view, &answer_under)?.is_none() {
            in_this_increment = Some(InThisIncrement {
                threatens: now,
                increment: increment.to_string(),
                answer_under,
            });
        }
    }
    let said = |name: &str| text(&risk.properties, name).map(str::to_string);
    Ok(
        (!lacks.is_empty() || in_this_increment.is_some()).then(|| ToAsk {
            risk: risk.id.clone(),
            name: name_of(risk),
            likelihood: said("likelihood"),
            consequence: said("consequence"),
            lacks,
            in_this_increment,
        }),
    )
}

/// The records a risk threatens directly that stand, in order of id.
fn directly_threatened(stands: Stands<'_>, risk: &Record) -> Result<Vec<Rested>, ChecksError> {
    let mut rows = Vec::new();
    for id in stands.near_ends(&risk.id, link::RISKS)?.stand {
        let Some(one) = record_by_id(stands.view(), &id)? else {
            continue;
        };
        rows.push(Rested {
            name: name_of(&one),
            node_type: one.record_type,
            node_id: id,
            through: None,
            answer_under: None,
        });
    }
    Ok(rows)
}

fn threatened_by(stands: Stands<'_>, risk: &Record) -> Result<Happened, ChecksError> {
    let reached = Reached::from(stands, &risk.id, directly_threatened(stands, risk)?)?;
    Ok(Happened {
        risk: risk.id.clone(),
        name: name_of(risk),
        happened_at: happened_at(risk),
        threatened: reached.all,
        directly: reached.directly,
        or_more: reached.or_more,
        first: reached.first,
    })
}

/// What a risk that happened threatened directly and nobody has answered for.
fn not_answered(stands: Stands<'_>, risk: &Record) -> Result<Option<Happened>, ChecksError> {
    let mut first = Vec::new();
    for row in directly_threatened(stands, risk)? {
        let answer_under = stands_without_it_id(&row.node_id, &risk.id);
        if acknowledgement(stands.view(), &answer_under)?.is_none() {
            first.push(Rested {
                answer_under: Some(answer_under),
                ..row
            });
        }
    }
    Ok((!first.is_empty()).then(|| Happened {
        risk: risk.id.clone(),
        name: name_of(risk),
        happened_at: happened_at(risk),
        threatened: first.len(),
        directly: first.len(),
        or_more: false,
        first,
    }))
}

fn happened_at(risk: &Record) -> Option<String> {
    text(&risk.properties, "happened_at")
        .filter(|day| !day.trim().is_empty())
        .map(str::to_string)
}
