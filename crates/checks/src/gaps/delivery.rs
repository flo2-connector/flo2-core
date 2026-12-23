//! Whether a requirement is delivered, said once ([`standing`]) for every report and check that says it: a realized
//! capability that a passing check covers is said to cover all of it, or it was split into requirements that are all
//! delivered.
//!
//! Since 2026-12-23, on the owner's word, a part is never read as the whole (interface 10, section 8; detailed design
//! 7, "What a link covers"). A SATISFIES link says how much of the requirement it covers in its `coverage`. One that
//! says `partial` or `planned` delivers nothing alone, wherever delivery is read; reflow2 0.105.0 reads it so in one
//! report and not in the others. One that says nothing is read as not said, where reflow2 reads it as all of it. Several
//! functions that are each a part deliver the requirement when a person has said that together they are all of it: the
//! answer is an accepted acknowledgement under the id [`together_id`] makes. What a check did not show is in its
//! `does_not_show`, and [`rests_on`] says which of those a delivered requirement rests on.
//!
//! Drawn from reflow2 0.105.0's `report.rs` (`requirement_is_delivered`, `requirement_delivered_by_within`,
//! `requirement_directly_delivered_by`), `graph.rs` (`decomposed_children`) and `detect.rs`
//! (`capability_is_realized`, `realized_via_component`). A requirement a step of reasoning concludes is counted
//! through its satisfying and decomposing links only, as every other one is: reflow2 reads the step's rule instead,
//! which needs the evaluator (detailed design 7, choice C1, a named difference).

use std::collections::BTreeSet;
use std::sync::LazyLock;

use super::common::{checked_somewhere, into, out_of, passing_checks, text};
use crate::check::ChecksError;
use crate::run::acknowledgement;
use graph::Reader;
use kinds::verification::DOES_NOT_SHOW;
use schema::names;
use views::{Kept, Withdrawn};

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

/// How a requirement stands, by what its links say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Standing {
    /// Delivered, by these: the functions said to cover all of it, or the requirements it was split into; in order of
    /// id.
    Delivered(Vec<String>),
    /// Not delivered, and it would be if what does not say how much it covers were all of it.
    NotSaid(Waiting),
    /// Not delivered: what is built and checked for it covers a part of it.
    InPart(Waiting),
    /// Not delivered.
    Not,
}

/// What a requirement that is not said to be covered waits on: its own functions, or the requirements it was split into.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Waiting {
    /// The functions whose link says nothing, or says a part, in order of id: the question is about these together.
    /// Empty when it waits on its pieces alone.
    pub functions: Vec<String>,
    /// The pieces that are not said to be covered, or are covered in part, in order of id.
    pub pieces: Vec<String>,
}

/// What the SATISFIES links into a requirement say of how much each covers, each list in order of id.
#[derive(Debug, Default)]
pub(crate) struct Said {
    /// `full`.
    pub all: Vec<String>,
    /// `partial`.
    pub part: Vec<String>,
    /// Nothing.
    pub nothing: Vec<String>,
}

/// What withdraws a record, `kinds`' definition, made once.
static WITHDRAWN: LazyLock<Withdrawn> =
    LazyLock::new(|| kinds::common::definitions::view_definitions().withdrawn);

/// What the links into the requirement say; a link that says `planned` is a promise and is in no list. A function an
/// accepted decision has withdrawn is left out of the two lists the question is made of, in every reading, so the
/// question and its answer are about the same functions wherever they are read. One said to cover all of it is left out
/// only when `kept` is given: `graph_report` leaves it out and no other reading does, as reflow2's have it.
pub(crate) fn said_by_its_links(
    view: &dyn Reader,
    kept: Option<&dyn Kept>,
    id: &str,
) -> Result<Said, ChecksError> {
    let withdrawn = |function: &str| -> Result<bool, ChecksError> {
        Ok(match kept {
            Some(kept) => kept.is_withdrawn(function)?,
            None => WITHDRAWN.is_withdrawn_in(view, function)?,
        })
    };
    let mut said = Said::default();
    for l in into(view, id, names::link::SATISFIES)? {
        match text(&l.properties, "coverage") {
            Some("full") => {
                if kept.is_none() || !withdrawn(&l.from)? {
                    said.all.push(l.from);
                }
            }
            Some("planned") => {}
            partial => {
                if !withdrawn(&l.from)? {
                    match partial {
                        Some("partial") => said.part.push(l.from),
                        _ => said.nothing.push(l.from),
                    }
                }
            }
        }
    }
    for list in [&mut said.all, &mut said.part, &mut said.nothing] {
        list.sort();
        list.dedup();
    }
    Ok(said)
}

/// Whether the function is built and a passing check covers it.
pub(crate) fn built_and_checked(view: &dyn Reader, function: &str) -> Result<bool, ChecksError> {
    Ok(checked_somewhere(view, function)? && capability_is_realized(view, function)?)
}

/// The id under which "together they are all of it" is recorded for a requirement and the functions that each cover a
/// part of it, or do not say: an acknowledgement written under it says so (`acknowledge_gaps`). It is made of the ids, so
/// another function drawn to the requirement, or one taken off, makes another id, and the question is open again.
pub(crate) fn together_id(requirement: &str, functions: &[String]) -> String {
    let functions: BTreeSet<&str> = functions.iter().map(String::as_str).collect();
    let functions: Vec<&str> = functions.into_iter().collect();
    format!(
        "gap:{:016x}",
        graph::fnv1a(&format!(
            "together_all_of_it|{requirement}|{}",
            functions.join(",")
        ))
    )
}

/// How the requirement stands.
pub(crate) fn standing(view: &dyn Reader, id: &str) -> Result<Standing, ChecksError> {
    standing_within(view, None, id, SPLIT_DEPTH)
}

/// How the requirement stands, with its own functions that are withdrawn left out: `graph_report`'s reading, which
/// reads what it was split into as every other reading does, as reflow2's has it.
pub(crate) fn standing_but_for_withdrawn(
    view: &dyn Reader,
    kept: &dyn Kept,
    id: &str,
) -> Result<Standing, ChecksError> {
    standing_within(view, Some(kept), id, SPLIT_DEPTH)
}

/// reflow2's `requirement_delivered_by_within`, with what the links say.
fn standing_within(
    view: &dyn Reader,
    kept: Option<&dyn Kept>,
    id: &str,
    depth: usize,
) -> Result<Standing, ChecksError> {
    if depth == 0 {
        return Ok(Standing::Not);
    }
    let said = said_by_its_links(view, kept, id)?;
    let done = |functions: &[String]| -> Result<Vec<String>, ChecksError> {
        let mut done = Vec::new();
        for function in functions {
            if built_and_checked(view, function)? {
                done.push(function.clone());
            }
        }
        Ok(done)
    };
    let by = done(&said.all)?;
    if !by.is_empty() {
        return Ok(Standing::Delivered(by));
    }
    let (part, nothing) = (done(&said.part)?, done(&said.nothing)?);
    let mut parts: Vec<String> = said.part.iter().chain(&said.nothing).cloned().collect();
    parts.sort();
    parts.dedup();
    // Asked only when one of them is built and checked: until then the answer changes nothing.
    let any_done = !part.is_empty() || !nothing.is_empty();
    let together = any_done && acknowledgement(view, &together_id(id, &parts))?.is_some();
    if together && part.len() + nothing.len() == parts.len() {
        return Ok(Standing::Delivered(parts));
    }
    let children = decomposed_children(view, id)?;
    let (mut not_said, mut in_part, mut not) = (Vec::new(), Vec::new(), false);
    for child in &children {
        match standing_within(view, None, child, depth - 1)? {
            Standing::Delivered(_) => {}
            Standing::NotSaid(_) => not_said.push(child.clone()),
            Standing::InPart(_) => in_part.push(child.clone()),
            Standing::Not => {
                not = true;
                break;
            }
        }
    }
    if !children.is_empty() && !not && not_said.is_empty() && in_part.is_empty() {
        let mut children = children;
        children.dedup();
        return Ok(Standing::Delivered(children));
    }
    // What it was split into decides nothing while one piece is not delivered.
    let pieces_not_said = !not && !not_said.is_empty() && in_part.is_empty();
    let pieces_in_part = !not && !in_part.is_empty();
    if !together && !nothing.is_empty() {
        return Ok(Standing::NotSaid(Waiting {
            functions: parts,
            pieces: Vec::new(),
        }));
    }
    if pieces_not_said {
        return Ok(Standing::NotSaid(Waiting {
            functions: Vec::new(),
            pieces: not_said,
        }));
    }
    // A function said to cover all of it, and not built yet, is where the rest is to come from.
    if !together && !part.is_empty() && said.all.is_empty() {
        return Ok(Standing::InPart(Waiting {
            functions: parts,
            pieces: Vec::new(),
        }));
    }
    if pieces_in_part {
        in_part.extend(not_said);
        in_part.sort();
        return Ok(Standing::InPart(Waiting {
            functions: Vec::new(),
            pieces: in_part,
        }));
    }
    Ok(Standing::Not)
}

/// Whether the requirement is delivered (reflow2's `requirement_is_delivered`).
pub(crate) fn requirement_is_delivered(view: &dyn Reader, id: &str) -> Result<bool, ChecksError> {
    Ok(requirement_delivered_by(view, id)?.is_some())
}

/// What delivers the requirement, when it is delivered: the realized and checked capabilities said to cover all of it,
/// or, with none, the requirements it was split into, all delivered; each in order of id (reflow2's
/// `requirement_delivered_by`).
pub(crate) fn requirement_delivered_by(
    view: &dyn Reader,
    id: &str,
) -> Result<Option<Vec<String>>, ChecksError> {
    Ok(match standing(view, id)? {
        Standing::Delivered(by) => Some(by),
        _ => None,
    })
}

/// A passing check that says what it did not show.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct ShowsLess {
    /// The check.
    pub verification: String,
    /// What it did not show, in its own words.
    pub does_not_show: String,
}

/// The passing checks that make a delivered requirement read so, and say what they did not show: `by` is what
/// [`Standing::Delivered`] holds. A function rests on its own passing checks or, with none, on those of the parts it is
/// allocated to, which is what makes it read checked; a requirement it was split into rests on that one's.
pub(crate) fn rests_on(
    view: &dyn Reader,
    by: &[String],
) -> Result<BTreeSet<ShowsLess>, ChecksError> {
    let mut found = BTreeSet::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut to_read: Vec<String> = by.to_vec();
    while let Some(id) = to_read.pop() {
        if !seen.insert(id.clone()) {
            continue;
        }
        if view.record(names::record::REQUIREMENT, &id)?.is_some() {
            if let Standing::Delivered(by) = standing(view, &id)? {
                to_read.extend(by);
            }
            continue;
        }
        let mut checks = passing_checks(view, &id)?;
        if checks.is_empty() {
            for part in out_of(view, &id, names::link::ALLOCATED_TO)? {
                checks.extend(passing_checks(view, &part.to)?);
            }
        }
        for check in checks {
            if let Some(less) = text(&check.properties, DOES_NOT_SHOW).map(str::trim)
                && !less.is_empty()
            {
                found.insert(ShowsLess {
                    does_not_show: less.to_string(),
                    verification: check.id,
                });
            }
        }
    }
    Ok(found)
}
