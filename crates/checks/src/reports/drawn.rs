//! What is drawn of a design for a person who has only a page of it (interface 10, section 11, "`graph_report`: the argument
//! `page`"; detailed design 7): its parts, which part is told in a design of its own, what was decided, what is required and
//! which rules hold. flo2-core's own, on the owner's word of 2026-12-28.
//!
//! Everything read is this design's own, and only what stands: nothing an accepted decision has withdrawn, no requirement
//! marked `dropped`, and of the decisions and the requirements only those a person accepted. Which of it is put on a page is
//! not decided here.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Reader, Record};
use schema::names;
use views::Kept;

use crate::ChecksError;
use crate::gaps::common::{into, name_of, out_of, text};
use crate::reads::pins;
use crate::shared::live_records;

/// A part of the design.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Part {
    /// Its id.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// What it is for, in the design's words.
    pub purpose: String,
    /// The part it is in; none for one that is in no other. Followed upward it always comes to an end.
    pub within: Option<String>,
    /// The designs it is told in: those whose pin it holds.
    pub told_in: Vec<String>,
}

/// Something the design says, in its own words.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Said {
    /// Its id.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// Its words.
    pub words: String,
    /// The day a person accepted it, as `YYYY-MM-DD`, where that is recorded.
    pub accepted_on: Option<String>,
}

/// What is drawn of one design.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Drawn {
    /// What the design calls itself, in its project's words.
    pub name: Option<String>,
    /// What the design is about, in its project's words.
    pub about: Option<String>,
    /// Its parts, by name.
    pub parts: Vec<Part>,
    /// The decisions in force, the latest first.
    pub decided: Vec<Said>,
    /// The requirements a person accepted, by name.
    pub required: Vec<Said>,
    /// The rules and constraints that hold, by name.
    pub ruled: Vec<Said>,
}

/// What is drawn of the design.
pub fn drawn(view: &dyn Reader, kept: &dyn Kept) -> Result<Drawn, ChecksError> {
    let projects = live_records(view, kept, names::record::PROJECT)?;
    let about_of = |project: &Record| {
        ["description", "objective"]
            .into_iter()
            .find_map(|key| filled(project, key))
    };
    // The project that says what the design is about, where it holds more than one.
    let project = projects.iter().find(|project| about_of(project).is_some());
    let project = project.or(projects.first());
    let mut decided = accepted(view, kept, names::record::DECISION, "decision")?;
    // The latest first, and one whose day is not known after those whose day is.
    decided.sort_by(|a, b| (&b.accepted_on, &a.name, &a.id).cmp(&(&a.accepted_on, &b.name, &b.id)));
    let mut required = accepted(view, kept, names::record::REQUIREMENT, "statement")?;
    required.sort_by(by_name);
    let mut ruled = Vec::new();
    for record_type in [
        names::record::DESIGN_RULE,
        names::record::ENVIRONMENT_RULE,
        names::record::CONSTRAINT,
    ] {
        for record in live_records(view, kept, record_type)? {
            ruled.push(said(&record, "statement", None));
        }
    }
    ruled.sort_by(by_name);
    Ok(Drawn {
        name: project.and_then(|project| filled(project, "name")),
        about: project.and_then(about_of),
        parts: parts(view, kept)?,
        decided,
        required,
        ruled,
    })
}

fn by_name(a: &Said, b: &Said) -> std::cmp::Ordering {
    (&a.name, &a.id).cmp(&(&b.name, &b.id))
}

fn filled(record: &Record, key: &str) -> Option<String> {
    text(&record.properties, key)
        .map(str::trim)
        .filter(|words| !words.is_empty())
        .map(str::to_string)
}

fn said(record: &Record, words: &str, accepted_on: Option<String>) -> Said {
    Said {
        id: record.id.clone(),
        name: name_of(record),
        words: filled(record, words).unwrap_or_default(),
        accepted_on,
    }
}

/// The standing records of a type a person accepted. A decision that was settled says what was chosen, where that was
/// written down, since what it says besides may still be worded as the question.
fn accepted(
    view: &dyn Reader,
    kept: &dyn Kept,
    record_type: &str,
    words: &str,
) -> Result<Vec<Said>, ChecksError> {
    let mut all = Vec::new();
    for record in live_records(view, kept, record_type)? {
        if !matches!(text(&record.properties, "status"), Some("accepted" | "met")) {
            continue;
        }
        let words = match filled(&record, "chose") {
            Some(_) => "chose",
            None => words,
        };
        let on = accepted_on(view, &record.id)?;
        all.push(said(&record, words, on));
    }
    Ok(all)
}

/// The latest day somebody approved the record.
fn accepted_on(view: &dyn Reader, id: &str) -> Result<Option<String>, ChecksError> {
    let signed = out_of(view, id, names::link::AUTHORED_BY)?;
    let days = signed
        .iter()
        .filter_map(|link| text(&link.properties, "approved_at"));
    Ok(days.filter_map(|at| at.get(..10)).max().map(str::to_string))
}

/// The standing parts, each with the part it is in and the designs whose pins it holds.
fn parts(view: &dyn Reader, kept: &dyn Kept) -> Result<Vec<Part>, ChecksError> {
    let records = live_records(view, kept, names::record::COMPONENT)?;
    let ids: BTreeSet<&str> = records.iter().map(|r| r.id.as_str()).collect();
    // The part each is in: the first by id, where several hold it.
    let mut within: BTreeMap<String, String> = BTreeMap::new();
    for id in &ids {
        let holders = into(view, id, names::link::CONTAINS)?;
        let holder = holders
            .into_iter()
            .map(|link| link.from)
            .filter(|from| from != id && ids.contains(from.as_str()))
            .min();
        if let Some(holder) = holder
            && !is_under(&within, &holder, id)
        {
            within.insert((*id).to_string(), holder);
        }
    }
    let mut told_in: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for pin in pins(view)? {
        let Some(design) = pin.graph_id.as_deref().map(str::trim) else {
            continue;
        };
        if design.is_empty() {
            continue;
        }
        for link in into(view, &pin.id, names::link::CONTAINS)? {
            let designs = told_in.entry(link.from).or_default();
            if !designs.iter().any(|d| d == design) {
                designs.push(design.into());
            }
        }
    }
    let mut parts: Vec<Part> = records
        .iter()
        .map(|record| Part {
            id: record.id.clone(),
            name: name_of(record),
            purpose: filled(record, "purpose").unwrap_or_default(),
            within: within.remove(&record.id),
            told_in: told_in.remove(&record.id).unwrap_or_default(),
        })
        .collect();
    parts.sort_by(|a, b| (&a.name, &a.id).cmp(&(&b.name, &b.id)));
    Ok(parts)
}

/// Whether `id` is `over` or in it, as far as is known: putting `over` in `id` would then make a circle.
fn is_under(within: &BTreeMap<String, String>, id: &str, over: &str) -> bool {
    let mut at = Some(id);
    while let Some(here) = at {
        if here == over {
            return true;
        }
        at = within.get(here).map(String::as_str);
    }
    false
}
