//! The guards on a link of a line of reasoning (the reasoning rules, sections 4.1 and 4.2; detailed design 6, section 2,
//! the unit "typed links and their review").
//!
//! How a line of reasoning reads is worked out in `checks`. What is kept here is what a write must hold to: a link that
//! would make a line circular, give a step a second conclusion, or let a failed route support, conclude or object to
//! anything is refused before it is put, whatever tool or import writes it (choice X2); and a step's name that its
//! premises generated is rewritten when one is deleted. The step written whole in one call ([`super::step`]) asks the same
//! rules here, before it writes. The names of the rules a step may state and of the ways an assumption is held are here
//! too, for both and for `checks`, which reads them.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/inference.rs` (`refuse_an_unsound_step_link`,
//! `support_path`, `conclusion_of`, `premises_of`, `refresh_generated_step_name`,
//! `INFERENCE_RULES`, `HELD_AS`, `EQUIVALENCES`), `crates/reflow2-core/src/failed_route.rs`
//! (`refuse_a_failed_route_link`, `is_a_failed_route`, `failed_route_refusal`) and `crates/reflow2-core/src/graph.rs`
//! (where the guards run: every link put, and a premise's delete), in reflow2's words.

use schema::names;
use std::collections::{BTreeMap, VecDeque};

use graph::{
    Expect, Fields, GraphError, LinkPut, Reader, Record, Value, Writer, WriterFacts, Written,
};

/// The rules a step may state, as `Inference.rule` spells them.
pub const RULES: [&str; 4] = ["all", "any", "k_of_n", "immediate"];

/// How an assumed premise is held, when its step says so (PREMISE_OF `held_as`). A principle or a model is never
/// discharged by design: what rests on it reads conditional on it.
pub const HELD_AS: [&str; 3] = ["supposition", "principle", "model"];

/// The statement kind of a route recorded as tried and failing.
pub(crate) const FAILED_ROUTE: &str = "failed_route";

/// reflow2's way to keep a closed chain of equivalences without a circle.
pub(super) const EQUIVALENCES: &str = "A closed chain of equivalences (A ⇒ B ⇒ C ⇒ A) is still a valid proof: record each \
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
pub(super) fn conclusion_of(reader: &dyn Reader, step: &str) -> Result<Option<String>, GraphError> {
    let mut least: Option<String> = None;
    for link in reader.links_out(step, Some(names::link::CONCLUDES))? {
        let to = link?.to;
        if least.as_ref().is_none_or(|l| to < *l) {
            least = Some(to);
        }
    }
    Ok(least)
}

/// What a record supports along stored premise and conclusion links, in their direction, and by what way.
pub(super) struct Supported {
    start: String,
    /// Each record met, by the one it was met from.
    from: BTreeMap<String, String>,
}

impl Supported {
    /// Everything `start` supports, or as much of it as was met before `goal`.
    pub(super) fn by(
        reader: &dyn Reader,
        start: &str,
        goal: Option<&str>,
    ) -> Result<Self, GraphError> {
        let mut met = Self {
            start: start.to_string(),
            from: BTreeMap::new(),
        };
        let mut queue = VecDeque::from([start.to_string()]);
        while let Some(at) = queue.pop_front() {
            if goal == Some(at.as_str()) {
                break;
            }
            for link_type in [names::link::PREMISE_OF, names::link::CONCLUDES] {
                for link in reader.links_out(&at, Some(link_type))? {
                    let next = link?.to;
                    if next != met.start && !met.from.contains_key(&next) {
                        met.from.insert(next.clone(), at.clone());
                        queue.push_back(next);
                    }
                }
            }
        }
        Ok(met)
    }

    /// The way to `goal`, both ends named, when it is supported.
    pub(super) fn way_to(&self, goal: &str) -> Option<String> {
        let mut path = vec![goal];
        while let Some(before) = self.from.get(*path.last()?) {
            path.push(before);
        }
        path.reverse();
        (path[0] == self.start).then(|| path.join(" → "))
    }
}

/// Before a premise or conclusion link is put (reflow2's `refuse_an_unsound_step_link`): no circle, and one
/// conclusion for a step. A link already stored is never refused.
pub(crate) fn check_step_link(batch: &dyn Writer, put: &LinkPut<'_>) -> Result<(), GraphError> {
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
    if link_type == names::link::CONCLUDES
        && let Some(other) = conclusion_of(batch, from)?
    {
        return Err(refused(
            link_type,
            format!(
                "'{from}' already concludes '{other}'. One Inference concludes exactly one node; to support \
                 '{to}' too, record a second step (add_inference)"
            ),
        ));
    }
    if let Some(way) = Supported::by(batch, to, Some(from))?.way_to(from) {
        return Err(refused(
            link_type,
            format!(
                "this would be circular reasoning: '{to}' already supports '{from}' ({way}), so '{from}' supporting \
                 '{to}' closes a circle with no ground, and its verdict could never be computed. {EQUIVALENCES}"
            ),
        ));
    }
    Ok(())
}

/// Whether `id` is a route recorded as tried and failing (reflow2's `is_a_failed_route`: a requirement whose
/// statement kind says so).
pub(super) fn is_a_failed_route(reader: &dyn Reader, id: &str) -> Result<bool, GraphError> {
    Ok(reader
        .record(names::record::REQUIREMENT, id)?
        .is_some_and(|r| text(&r, "statement_kind") == Some(FAILED_ROUTE)))
}

/// Why a failed route is not taken as this (reflow2's `failed_route_refusal`).
pub(super) fn failed_route_refusal(route: &str, as_what: &str) -> String {
    format!(
        "'{route}' is a failed route (statement_kind `failed_route`): a record of a route that was tried and \
         fails. It supports nothing and refutes nothing, so it is never {as_what}. What the route rested on \
         goes in its `route_rests_on`; the claim it tried to reach in its `route_to`, where \
         reasoning_report reads it. If what blocks the route also tells against a claim, record that as an \
         objection of its own"
    )
}

/// Before a premise, conclusion or contradiction link is put (reflow2's `refuse_a_failed_route_link`): a failed
/// route supports, concludes and objects to nothing. A link already stored is never refused.
pub(crate) fn check_failed_route_link(
    batch: &dyn Writer,
    put: &LinkPut<'_>,
) -> Result<(), GraphError> {
    let (link_type, from, to) = (
        put.link.link_type.as_str(),
        put.link.from.as_str(),
        put.link.to.as_str(),
    );
    let (route, as_what) = match link_type {
        names::link::PREMISE_OF => (from, "a premise or an assumption of a step"),
        names::link::CONCLUDES => (to, "the conclusion of a step"),
        names::link::CONTRADICTS => {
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
    Err(refused(link_type, failed_route_refusal(route, as_what)))
}

/// After a premise link is deleted, the step's name follows ([`name_by_premises`]).
pub(crate) fn refresh_step_name(
    batch: &mut dyn Writer,
    written: &Written,
    _: &WriterFacts,
) -> Result<Fields, GraphError> {
    if let Written::LinkDeleted { link } = written {
        name_by_premises(batch, &link.to)?;
    }
    Ok(Vec::new())
}

/// The name a step is given from its rule, its premises and its conclusion.
pub(super) fn generated_name(
    rule: &str,
    k: Option<i64>,
    premises: usize,
    conclusion: &str,
) -> String {
    let head = k.map_or_else(|| rule.to_string(), |k| k.to_string());
    format!("{head} of {premises} premise(s) support {conclusion}")
}

/// A step's name its premises generated ("all of 2 premise(s) support X") is rewritten with the count that stands now
/// (reflow2's `refresh_generated_step_name`). A name the step was given is left as it is.
pub(super) fn name_by_premises(batch: &mut dyn Writer, step: &str) -> Result<(), GraphError> {
    let Some(record) = batch.record(names::record::INFERENCE, step)? else {
        return Ok(());
    };
    let (Some(name), Some(conclusion)) = (text(&record, "name"), conclusion_of(batch, step)?)
    else {
        return Ok(());
    };
    let rule = text(&record, "rule").unwrap_or("all");
    let k = record.properties.get("k").and_then(Value::as_i64);
    let named = |premises| generated_name(rule, k, premises, &conclusion);
    let said: Option<usize> = name
        .split_once(" of ")
        .and_then(|(_, rest)| rest.split_once(' '))
        .and_then(|(count, _)| count.parse().ok());
    if said.is_none_or(|premises| named(premises) != name) {
        return Ok(());
    }
    let mut premises = 0usize;
    for link in batch.links_in(step, Some(names::link::PREMISE_OF))? {
        link?;
        premises += 1;
    }
    let now = named(premises);
    if now != name {
        let mut properties = record.properties.clone();
        properties.insert("name".to_string(), Value::String(now));
        batch.put_record(names::record::INFERENCE, step, properties, Expect::Existing)?;
    }
    Ok(())
}
