//! The guards on a link of a line of reasoning, and the note a record taking part in one carries when read (the
//! reasoning rules, sections 4.1, 4.2 and 5; detailed design 6, section 2, the unit "typed links and their review").
//!
//! flo2-core stores a line of reasoning and does not evaluate it (decided on 2026-12-03). What it keeps is small:
//! a link that would make a line circular, give a step a second conclusion, or let a failed route support, conclude
//! or object to anything is refused before it is put, whatever tool or import writes it (choice X2); a step's name
//! that its premises generated is rewritten when one is deleted; and a record that takes part in a line says, when
//! read in full, that the line is stored and not evaluated.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/inference.rs` (`refuse_an_unsound_step_link`,
//! `support_path`, `conclusion_of`, `premises_of`, `refresh_generated_step_name`, `takes_part_in_reasoning`,
//! `is_in_a_line_of_reasoning`, `EQUIVALENCES`), `crates/reflow2-core/src/failed_route.rs`
//! (`refuse_a_failed_route_link`, `is_a_failed_route`, `failed_route_refusal`) and `crates/reflow2-core/src/graph.rs`
//! (where the guards run: every link put, and a premise's delete), in reflow2's words, with two departures for
//! interface 10's rule 7 (a reply names no tool flo2-core does not keep): a second conclusion's refusal does not
//! name `add_inference`, and a failed route's does not name `reasoning_report`.
//!
//! The note has no reflow2 words (reflow2 evaluates the line instead); it is the import report's sentence
//! (`exchange`, `ReasoningSteps`), as the owner decided the two say the same.

use schema::names;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use graph::{
    Batch, Expect, Fields, GraphError, LinkPut, Reader, Record, Value, WriterFacts, Written,
};

/// The step's record type.
pub const STEP: &str = names::record::INFERENCE;
/// A premise, or an assumption, of a step: premise → step.
pub const PREMISE_OF: &str = names::link::PREMISE_OF;
/// A step's one conclusion: step → conclusion.
pub const CONCLUDES: &str = names::link::CONCLUDES;
/// An objection, or a supporting or conceding word, between two records.
pub const CONTRADICTS: &str = names::link::CONTRADICTS;
/// The statement kind of a route recorded as tried and failing.
pub(crate) const FAILED_ROUTE: &str = "failed_route";

/// The read note's field.
pub(crate) const NOTE_FIELD: &str = "reasoning_note";

/// What a record taking part in a line of reasoning says when read in full.
pub const NOTE: &str = "This record takes part in a line of reasoning. flo2-core stores a line of reasoning and \
                        does not evaluate it: no reply works out whether a record in it reads as supported or \
                        refuted.";

/// reflow2's way to keep a closed chain of equivalences without a circle.
const EQUIVALENCES: &str = "A closed chain of equivalences (A ⇒ B ⇒ C ⇒ A) is still a valid proof: record each \
                            implication as a statement of its own (A ⇒ B, B ⇒ C, C ⇒ A) and make it a premise \
                            beside its antecedent, so each step is modus ponens and the support stays acyclic.";

fn refused(link_type: &str, message: String) -> GraphError {
    GraphError::refused(format!(
        "Validation error on edge {link_type}.endpoints: {message}"
    ))
}

fn already_stored(reader: &dyn Reader, put: &LinkPut<'_>) -> Result<bool, GraphError> {
    Ok(reader
        .link(&put.link.link_type, &put.link.from, &put.link.to)?
        .is_some())
}

fn text<'a>(record: &'a Record, key: &str) -> Option<&'a str> {
    match record.properties.get(key) {
        Some(Value::String(s)) => Some(s),
        _ => None,
    }
}

/// The one record a step concludes, the least id when a stored design holds more (reflow2's `conclusion_of`).
fn conclusion_of(reader: &dyn Reader, step: &str) -> Result<Option<String>, GraphError> {
    let mut least: Option<String> = None;
    for link in reader.links_out(step, Some(CONCLUDES))? {
        let to = link?.to;
        if least.as_ref().is_none_or(|l| to < *l) {
            least = Some(to);
        }
    }
    Ok(least)
}

/// A path from `start` to `goal` along stored premise and conclusion links, in their direction, when there is one.
fn support_path(
    reader: &dyn Reader,
    start: &str,
    goal: &str,
) -> Result<Option<Vec<String>>, GraphError> {
    let mut parent: BTreeMap<String, String> = BTreeMap::new();
    let mut seen: BTreeSet<String> = BTreeSet::from([start.to_string()]);
    let mut queue = VecDeque::from([start.to_string()]);
    while let Some(x) = queue.pop_front() {
        if x == goal {
            let mut path = vec![x.clone()];
            let mut at = x;
            while let Some(p) = parent.get(&at) {
                path.push(p.clone());
                at = p.clone();
            }
            path.reverse();
            return Ok(Some(path));
        }
        let mut next = Vec::new();
        for link_type in [PREMISE_OF, CONCLUDES] {
            for link in reader.links_out(&x, Some(link_type))? {
                next.push(link?.to);
            }
        }
        for n in next {
            if seen.insert(n.clone()) {
                parent.insert(n.clone(), x.clone());
                queue.push_back(n);
            }
        }
    }
    Ok(None)
}

/// Before a premise or conclusion link is put (reflow2's `refuse_an_unsound_step_link`): no circle, and one
/// conclusion for a step. A link already stored is never refused.
pub(crate) fn check_step_link(batch: &Batch, put: &LinkPut<'_>) -> Result<(), GraphError> {
    let (link_type, from, to) = (
        put.link.link_type.as_str(),
        put.link.from.as_str(),
        put.link.to.as_str(),
    );
    if already_stored(batch, put)? {
        return Ok(());
    }
    if from == to {
        return Err(refused(
            link_type,
            format!(
                "'{from}' cannot support itself — that is circular reasoning, and a circle has no verdict. \
                 {EQUIVALENCES}"
            ),
        ));
    }
    if link_type == CONCLUDES
        && let Some(other) = conclusion_of(batch, from)?
    {
        return Err(refused(
            link_type,
            format!(
                "'{from}' already concludes '{other}'. One Inference concludes exactly one node; to support \
                 '{to}' too, record a second step"
            ),
        ));
    }
    if let Some(path) = support_path(batch, to, from)? {
        return Err(refused(
            link_type,
            format!(
                "this would be circular reasoning: '{to}' already supports '{from}' ({}), so '{from}' supporting \
                 '{to}' closes a circle with no ground, and its verdict could never be computed. {EQUIVALENCES}",
                path.join(" → ")
            ),
        ));
    }
    Ok(())
}

/// Whether `id` is a route recorded as tried and failing (reflow2's `is_a_failed_route`: a requirement whose
/// statement kind says so).
fn is_a_failed_route(reader: &dyn Reader, id: &str) -> Result<bool, GraphError> {
    Ok(reader
        .record(names::record::REQUIREMENT, id)?
        .is_some_and(|r| text(&r, "statement_kind") == Some(FAILED_ROUTE)))
}

/// Before a premise, conclusion or contradiction link is put (reflow2's `refuse_a_failed_route_link`): a failed
/// route supports, concludes and objects to nothing. A link already stored is never refused.
pub(crate) fn check_failed_route_link(batch: &Batch, put: &LinkPut<'_>) -> Result<(), GraphError> {
    let (link_type, from, to) = (
        put.link.link_type.as_str(),
        put.link.from.as_str(),
        put.link.to.as_str(),
    );
    let (route, as_what) = match link_type {
        PREMISE_OF => (from, "a premise or an assumption of a step"),
        CONCLUDES => (to, "the conclusion of a step"),
        CONTRADICTS => {
            let alignment = match put.link.properties.get("alignment") {
                Some(Value::String(a)) => a.as_str(),
                _ => "opposing",
            };
            if alignment == "supporting" {
                return Ok(());
            }
            (from, "an objection")
        }
        _ => return Ok(()),
    };
    if !is_a_failed_route(batch, route)? || already_stored(batch, put)? {
        return Ok(());
    }
    Err(refused(
        link_type,
        format!(
            "'{route}' is a failed route (statement_kind `failed_route`): a record of a route that was tried and \
             fails. It supports nothing and refutes nothing, so it is never {as_what}. What the route rested on \
             goes in its `route_rests_on`; the claim it tried to reach in its `route_to`. If what blocks the \
             route also tells against a claim, record that as an objection of its own"
        ),
    ))
}

/// After a premise link is deleted (reflow2's `refresh_generated_step_name`): a step's name its premises generated
/// ("all of 2 premise(s) support X") is rewritten with the count that stands now. A name the step was given is
/// left as it is.
pub(crate) fn refresh_step_name(
    batch: &mut Batch,
    written: &Written,
    _: &WriterFacts,
) -> Result<Fields, GraphError> {
    let Written::LinkDeleted { link } = written else {
        return Ok(Vec::new());
    };
    let step = link.to.as_str();
    let Some(record) = batch.record(STEP, step)? else {
        return Ok(Vec::new());
    };
    let Some(name) = text(&record, "name").map(str::to_string) else {
        return Ok(Vec::new());
    };
    let Some(conclusion) = conclusion_of(batch, step)? else {
        return Ok(Vec::new());
    };
    let head = match record.properties.get("k") {
        Some(Value::Int(k)) => format!("{k} of "),
        _ => format!("{} of ", text(&record, "rule").unwrap_or("all")),
    };
    let tail = format!(" premise(s) support {conclusion}");
    let generated = name
        .strip_prefix(&head)
        .and_then(|r| r.strip_suffix(&tail))
        .is_some_and(|count| count.parse::<usize>().is_ok());
    if !generated {
        return Ok(Vec::new());
    }
    let mut premises = 0usize;
    for l in batch.links_in(step, Some(PREMISE_OF))? {
        l?;
        premises += 1;
    }
    let now = format!("{head}{premises}{tail}");
    if now != name {
        let mut properties = record.properties.clone();
        properties.insert("name".to_string(), Value::String(now));
        batch.put_record(STEP, step, properties, Expect::Existing)?;
    }
    Ok(Vec::new())
}

/// Whether a record takes part in a line of reasoning: it is a step, a step concludes it, it is a premise of one,
/// or it is a statement (reflow2's `is_in_a_line_of_reasoning`, with the step itself counted). It reads the record's
/// own links and properties and scans nothing.
pub(crate) fn takes_part(reader: &dyn Reader, record: &Record) -> Result<bool, GraphError> {
    if record.record_type == STEP
        || record.properties.contains_key("statement_kind")
        || record.properties.contains_key("taken_as_given")
    {
        return Ok(true);
    }
    if reader
        .links_out(&record.id, Some(PREMISE_OF))?
        .next()
        .transpose()?
        .is_some()
    {
        return Ok(true);
    }
    // Only a step concludes anything (the schema pins the link's source).
    Ok(reader
        .links_in(&record.id, Some(CONCLUDES))?
        .next()
        .transpose()?
        .is_some())
}

/// When a record is read in full: the note, for a record taking part in a line of reasoning.
pub fn note(reader: &dyn Reader, record: &Record) -> Result<Fields, GraphError> {
    Ok(if takes_part(reader, record)? {
        vec![(NOTE_FIELD.to_string(), Value::String(NOTE.into()))]
    } else {
        Vec::new()
    })
}
