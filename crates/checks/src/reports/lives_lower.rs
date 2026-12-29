//! What this design holds that may belong wholly to one design below it (interface 10, section 11, "`loop_status`: the reply
//! field `stands_to_others`", and "Every write: the reply field `may_belong_lower`"; detailed design 7).
//!
//! In a hub a thing is written once, in the design it is about, and as low as it can be. Which design a thing is about is a
//! judgement, and this makes none: it names what a person should be asked about, and says which sign it goes by.
//!
//! - **Its name names one part's design and nothing in it names another.** A design is named by what its pin calls it, up to
//!   the first comma, bracket or colon, as whole words. It is a hint: of the 11 requirements it named in a real hub on
//!   2026-12-28, read by hand, about a third belonged lower.
//! - **All of it is delivered there.** Each function that satisfies a requirement is allocated, and every part they are
//!   allocated to is that design's: it holds the pin, or is inside a part that does.
//!
//! Left out is what is withdrawn or dropped, what is a statement of a line of reasoning, what is linked to a record of that
//! design already, and what a person said stays here, an acknowledgement under [`belongs_here_id`]. Only a design that names
//! others as its parts has any. reflow2 0.105.0 has none of this.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Change, Reader, Record};
use schema::names;
use views::Kept;

use crate::check::ChecksError;
use crate::finding::{belongs_here_id, is_an_acknowledgement};
use crate::gaps::common::{name_of, text};
use crate::gaps::stands::is_dropped;
use crate::reads::{pins, stands_elsewhere_for};
use crate::run::acknowledgement;
use crate::shared::live_records;

/// The types asked about where they are written, each with the property that holds its main text.
const ASKED: [(&str, &str); 3] = [
    (names::record::REQUIREMENT, "statement"),
    (names::record::DECISION, "decision"),
    (names::record::TEMPORAL_FACT, "statement"),
];

/// How many of the records one write made are looked at.
const LOOKED_AT: usize = 20;

/// Why a record may belong lower.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sign {
    /// Its name names that design alone, and nothing in it names another part's.
    NamesIt,
    /// Everything that satisfies it is allocated to the part that is that design.
    DeliveredThere,
}

/// A record that may belong wholly to one design below.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LivesLower {
    /// Its id.
    pub id: String,
    /// Its type.
    pub record_type: String,
    /// Its name.
    pub name: String,
    /// The design it may belong to.
    pub design: String,
    /// What that design's pin calls it.
    pub called: String,
    /// The sign it goes by.
    pub sign: Sign,
}

/// A design that is a part of this one.
struct Below {
    design: String,
    called: String,
    /// The words that name it, in lower case.
    words: Vec<String>,
    pin: String,
}

/// A text as its words, in lower case: what stands between them says nothing. A hyphen is of its word, so `core-gui`
/// does not name `core`; a dot is not, so the site `core.example` does.
fn words(text: &str) -> Vec<String> {
    let of_a_word = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    let split = text.split(|c: char| !of_a_word(c));
    split
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// The words a pin's name names its design by: up to the first comma, bracket or colon, without a leading article.
fn named_by(name: &str) -> Vec<String> {
    let first = name.split([',', '(', ':', ';']).next().unwrap_or_default();
    let mut words = words(first);
    if words.len() > 1 && words[0] == "the" {
        words.remove(0);
    }
    words
}

fn designs_below(view: &dyn Reader) -> Result<Vec<Below>, ChecksError> {
    let mut below: Vec<Below> = Vec::new();
    for pin in pins(view)? {
        let Some(design) = pin.graph_id.as_deref().map(str::trim) else {
            continue;
        };
        if design.is_empty() || !pin.is("part_of") {
            continue;
        }
        below.push(Below {
            design: design.into(),
            words: named_by(&pin.name),
            called: pin.name.clone(),
            pin: pin.id.clone(),
        });
    }
    Ok(below)
}

/// The designs of `below` a text names, each once.
fn named<'a>(below: &'a [Below], in_it: &str) -> BTreeMap<&'a str, &'a Below> {
    let said = words(in_it);
    let is_named = |b: &&Below| {
        !b.words.is_empty()
            && said
                .windows(b.words.len())
                .any(|at| at == b.words.as_slice())
    };
    let found = below.iter().filter(is_named);
    found.map(|b| (b.design.as_str(), b)).collect()
}

/// The one design a record's name names, when nothing else in it names another.
fn the_one_named<'a>(below: &'a [Below], record: &Record) -> Option<&'a Below> {
    let (_, main) = ASKED.iter().find(|(t, _)| *t == record.record_type)?;
    let name = text(&record.properties, "name").unwrap_or_default();
    let in_its_name = named(below, name);
    let says = text(&record.properties, main).unwrap_or_default();
    let (design, one) = in_its_name.iter().next()?;
    let alone = in_its_name.len() == 1 && named(below, says).keys().all(|d| d == design);
    alone.then_some(*one)
}

/// Whether nobody has to be asked about it whatever it names.
fn is_settled(view: &dyn Reader, record: &Record, design: &str) -> Result<bool, ChecksError> {
    if is_an_acknowledgement(&record.id) || record.properties.contains_key("statement_kind") {
        return Ok(true);
    }
    for link in view.links_out(&record.id, None)? {
        if stands_elsewhere_for(view, &link?.to)?.is_some_and(|(of, _)| of == design) {
            return Ok(true);
        }
    }
    for link in view.links_in(&record.id, None)? {
        if stands_elsewhere_for(view, &link?.from)?.is_some_and(|(of, _)| of == design) {
            return Ok(true);
        }
    }
    Ok(acknowledgement(view, &belongs_here_id(&record.id))?.is_some())
}

fn row(record: &Record, below: &Below, sign: Sign) -> LivesLower {
    LivesLower {
        id: record.id.clone(),
        record_type: record.record_type.clone(),
        name: name_of(record),
        design: below.design.clone(),
        called: below.called.clone(),
        sign,
    }
}

/// Each part whose own design is one of `below`, with that design: the part that holds the pin, and every part inside it.
fn parts_of(
    view: &dyn Reader,
    below: &[Below],
) -> Result<BTreeMap<String, BTreeSet<String>>, ChecksError> {
    let is_a_part = |id: &str| -> Result<bool, ChecksError> {
        Ok(view.record(names::record::COMPONENT, id)?.is_some())
    };
    let mut of: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for one in below {
        let mut next = Vec::new();
        for link in view.links_in(&one.pin, Some(names::link::CONTAINS))? {
            next.push(link?.from);
        }
        while let Some(part) = next.pop() {
            if !is_a_part(&part)?
                || !of
                    .entry(part.clone())
                    .or_default()
                    .insert(one.design.clone())
            {
                continue;
            }
            for link in view.links_out(&part, Some(names::link::CONTAINS))? {
                next.push(link?.to);
            }
        }
    }
    Ok(of)
}

/// The one design all that satisfies the requirement `id` is allocated to.
fn delivered_in(
    view: &dyn Reader,
    parts: &BTreeMap<String, BTreeSet<String>>,
    id: &str,
) -> Result<Option<String>, ChecksError> {
    // No part here is any of the designs below, so nothing can be delivered in one.
    if parts.is_empty() {
        return Ok(None);
    }
    let mut only: Option<String> = None;
    for satisfies in view.links_in(id, Some(names::link::SATISFIES))? {
        let function = satisfies?.from;
        let mut allocated = false;
        for link in view.links_out(&function, Some(names::link::ALLOCATED_TO))? {
            allocated = true;
            let part = link?.to;
            let Some(design) = parts.get(&part).filter(|of| of.len() == 1) else {
                return Ok(None);
            };
            match (&only, design.first()) {
                (None, Some(design)) => only = Some(design.clone()),
                (Some(before), Some(design)) if before == design => {}
                _ => return Ok(None),
            }
        }
        if !allocated {
            return Ok(None);
        }
    }
    Ok(only)
}

/// The requirements of this design that may belong wholly to one design below, in order of id.
pub fn lives_lower(view: &dyn Reader, views: &dyn Kept) -> Result<Vec<LivesLower>, ChecksError> {
    let below = designs_below(view)?;
    if below.is_empty() {
        return Ok(Vec::new());
    }
    let parts = parts_of(view, &below)?;
    let mut lower = Vec::new();
    for record in live_records(view, views, names::record::REQUIREMENT)? {
        let there = match delivered_in(view, &parts, &record.id)? {
            Some(design) => below.iter().find(|b| b.design == design),
            None => None,
        };
        let found = there
            .map(|b| (b, Sign::DeliveredThere))
            .or_else(|| the_one_named(&below, &record).map(|b| (b, Sign::NamesIt)));
        if let Some((of, sign)) = found
            && !is_settled(view, &record, &of.design)?
        {
            lower.push(row(&record, of, sign));
        }
    }
    Ok(lower)
}

/// The requirements, decisions and findings a write made that may belong wholly to one design below, by their names: nothing
/// satisfies what was just made. `changes` is the entries of the write's list of changes, of which the first
/// [`LOOKED_AT`] such records are looked at, and `view` reads the design after the commit. A write that made none reads
/// nothing.
pub fn written_lower(
    view: &dyn Reader,
    changes: &[Change],
) -> Result<Vec<LivesLower>, ChecksError> {
    let made: Vec<(&str, &str)> = changes
        .iter()
        .filter_map(|change| match change {
            Change::RecordCreated { record_type, id }
                if ASKED.iter().any(|(t, _)| t == record_type) && !is_an_acknowledgement(id) =>
            {
                Some((record_type.as_str(), id.as_str()))
            }
            _ => None,
        })
        .take(LOOKED_AT)
        .collect();
    if made.is_empty() {
        return Ok(Vec::new());
    }
    let below = designs_below(view)?;
    let mut lower = Vec::new();
    for (record_type, id) in made {
        if below.is_empty() {
            break;
        }
        let Some(record) = view.record(record_type, id)? else {
            continue;
        };
        if is_dropped(&record.properties) {
            continue;
        }
        if let Some(of) = the_one_named(&below, &record)
            && !is_settled(view, &record, &of.design)?
        {
            lower.push(row(&record, of, Sign::NamesIt));
        }
    }
    Ok(lower)
}
