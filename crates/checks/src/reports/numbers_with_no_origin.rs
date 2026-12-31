//! The decisions that state a number and do not say where it came from (interface 10, section 11,
//! "`numbers_with_no_origin`"; detailed design 7), for `loop_status` and for the reply of a write.
//!
//! A number of a decision has an origin when a record the decision is joined to gives it: a quantity that holds it, a
//! calculation kept with the decision, a finding, a check, a source, a requirement or a person's answer that says it. Or
//! when a person said that it needs none, or where it is from: an acknowledgement under [`needs_no_origin_id`], one for
//! each number, kept and not asked again.
//!
//! It is named and never refused, on the owner's word of 2026-12-31. An idea that nobody has settled is not asked: its
//! numbers decide nothing yet. Neither is what a person said of a finding. Which numbers are looked at is told by
//! [`stated_numbers`](crate::shared::stated_numbers). reflow2 0.105.0 has none of this.

use std::collections::BTreeSet;

use graph::{Change, Reader, Record, Value};
use schema::names::{link, record};
use serde::Serialize;
use views::Kept;

use crate::check::ChecksError;
use crate::finding::{is_an_acknowledgement, needs_no_origin_id};
use crate::gaps::common::{name_of, text};
use crate::gaps::stands::Stands;
use crate::run::{Until, acknowledgement};
use crate::shared::stated_numbers::{Stated, stated};

/// Where a decision says what it rests on.
const FIELDS: [&str; 3] = ["name", "decision", "rationale"];

/// The records that can give a number to a decision joined to them. Another decision is none of them, since its number
/// would need an origin too; nor is the record of a change, which says a decision's words again.
const GIVES: [&str; 8] = [
    record::CONSTRAINT,
    record::ARTIFACT,
    record::TEMPORAL_FACT,
    record::VERIFICATION,
    record::RESOURCE,
    record::FRAGMENT,
    record::REQUIREMENT,
    record::QUESTION,
];

/// A decision, and the numbers it states with no origin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NoOrigin {
    pub decision: String,
    pub name: String,
    pub numbers: Vec<NumberAsked>,
}

/// One such number.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NumberAsked {
    /// With its unit, in the unit's one spelling.
    pub number: String,
    /// The id a person's answer is given under.
    pub answer_under: String,
}

/// Every such decision of the design, in order of id. Stopped when `until` is past, since a part of the answer would read
/// as the whole.
pub fn of_the_design(
    view: &dyn Reader,
    kept: &dyn Kept,
    until: Until,
) -> Result<Vec<NoOrigin>, ChecksError> {
    let stands = Stands::of(view, Some(kept));
    let mut found = Vec::new();
    for decision in view.records_of_type(record::DECISION)? {
        if until.is_past() {
            return Err(ChecksError::Stopped);
        }
        found.extend(read(stands, &decision?)?);
    }
    found.sort_by(|a, b| a.decision.cmp(&b.decision));
    Ok(found)
}

/// Those among the decisions a write made or changed, or whose links it changed.
pub fn of_the_write(after: &dyn Reader, changes: &[Change]) -> Result<Vec<NoOrigin>, ChecksError> {
    let mut ids: BTreeSet<&str> = BTreeSet::new();
    for change in changes {
        match change {
            Change::RecordCreated {
                record_type, id, ..
            }
            | Change::RecordChanged {
                record_type, id, ..
            } if record_type == record::DECISION => {
                ids.insert(id);
            }
            Change::LinkCreated { from, to, .. }
            | Change::LinkChanged { from, to, .. }
            | Change::LinkDeleted { from, to, .. } => {
                ids.extend([from.as_str(), to.as_str()]);
            }
            _ => {}
        }
    }
    let stands = Stands::of(after, None);
    let mut found = Vec::new();
    for id in ids {
        if let Some(decision) = after.record(record::DECISION, id)? {
            found.extend(read(stands, &decision)?);
        }
    }
    Ok(found)
}

/// Whether a decision's numbers decide something: it is accepted, or put forward as a choice.
fn decides(decision: &Record) -> bool {
    let is = |field: &str, value: &str| text(&decision.properties, field) == Some(value);
    !is_an_acknowledgement(&decision.id)
        && (is("status", "accepted") || (is("status", "proposed") && !is("kind", "exploratory")))
}

/// The numbers a decision states, each once.
fn stated_by(decision: &Record) -> Vec<Stated> {
    let mut found: Vec<Stated> = Vec::new();
    for field in FIELDS {
        for number in stated(text(&decision.properties, field).unwrap_or_default(), true) {
            if found.iter().all(|f| f.said != number.said) {
                found.push(number);
            }
        }
    }
    found
}

/// Which number of which decision an answer given under `answer_under` is about, among the records it names; none when it is
/// about no such number.
pub fn answered(
    view: &dyn Reader,
    answer_under: &str,
    named: &[String],
) -> Result<Option<(String, String)>, ChecksError> {
    for id in named {
        let Some(decision) = view.record(record::DECISION, id)? else {
            continue;
        };
        let mut numbers = stated_by(&decision).into_iter();
        if let Some(number) = numbers.find(|n| needs_no_origin_id(id, &n.said) == answer_under) {
            return Ok(Some((id.clone(), number.said)));
        }
    }
    Ok(None)
}

fn read(stands: Stands<'_>, decision: &Record) -> Result<Option<NoOrigin>, ChecksError> {
    if !decides(decision) {
        return Ok(None);
    }
    let mut asked = stated_by(decision);
    if asked.is_empty() || stands.is_withdrawn(&decision.id)? {
        return Ok(None);
    }
    for given in given_to(stands.view(), &decision.id)? {
        asked.retain(|number| !number.is_from(&given));
    }
    let mut numbers = Vec::new();
    for number in asked {
        let answer_under = needs_no_origin_id(&decision.id, &number.said);
        if acknowledgement(stands.view(), &answer_under)?.is_none() {
            numbers.push(NumberAsked {
                number: number.said,
                answer_under,
            });
        }
    }
    Ok((!numbers.is_empty()).then(|| NoOrigin {
        decision: decision.id.clone(),
        name: name_of(decision),
        numbers,
    }))
}

/// Every number with a unit that a record joined to the decision gives.
fn given_to(view: &dyn Reader, id: &str) -> Result<Vec<Stated>, ChecksError> {
    let mut others = BTreeSet::new();
    for l in view.links_out(id, None)? {
        let l = l?;
        if l.link_type != link::AUTHORED_BY {
            others.insert(l.to);
        }
    }
    for l in view.links_in(id, None)? {
        others.insert(l?.from);
    }
    let mut given = Vec::new();
    for other in others {
        for record_type in GIVES {
            let Some(source) = view.record(record_type, &other)? else {
                continue;
            };
            for value in source.properties.values() {
                if let Value::String(words) = value {
                    given.extend(stated(words, false));
                }
            }
            if let (Some(limit), Some(unit)) = (
                source.properties.get("limit").and_then(Value::as_f64),
                text(&source.properties, "unit"),
            ) {
                // The second is how a sum of money is written.
                given.extend(stated(&format!("{limit} {unit}, {unit}{limit}"), false));
            }
            break;
        }
    }
    Ok(given)
}
