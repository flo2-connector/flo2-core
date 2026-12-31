//! The shared results of one run (interface 6, rule 8; detailed design 7, section 3): what several checks need and
//! none should work out twice, each worked out on first ask and kept for the rest of the run. Counts come from
//! `views`, which keeps them current; the rest is worked out here from the view.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`Population`, `population`, `is_a_reasoning_design`,
//! `every_live_requirement_takes_part`, `is_a_statement`, `names_a_line_of_reasoning`) and `inference.rs`
//! (`takes_part_in_reasoning`, `inferences_concluding`): one-link reads, carried with the checks that ask them.

pub(crate) mod stated_numbers;

use schema::names;
use std::collections::BTreeMap;
use std::sync::OnceLock;

use graph::{Properties, Reader, Record};
use views::{Count, Kept};

use crate::check::ChecksError;
use crate::gaps::stands::{Stands, is_dropped};

/// The shared results a check may ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SharedResult {
    /// How many records of each kind the checks compare against.
    Population,
    /// Whether the design is a line of reasoning (a proof, an argument) with nothing to build.
    ReasoningOnly,
}

/// How many records of each kind the checks compare against: reflow2's `Population`. A record that is withdrawn, and a
/// requirement that is dropped, is not counted (the owner's word of 2026-12-23); reflow2's `count_nodes` counts every
/// record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Population {
    /// Requirements.
    pub requirements: u64,
    /// Capabilities.
    pub capabilities: u64,
    /// Components.
    pub components: u64,
    /// Interfaces.
    pub interfaces: u64,
    /// Flows.
    pub flows: u64,
    /// Files.
    pub artifacts: u64,
    /// Checks.
    pub verifications: u64,
    /// Releases, environments and resources together: what says how it is run.
    pub operate: u64,
    /// The conventions adopted.
    pub design_rules: u64,
    /// Whether the design is a line of reasoning with nothing to build.
    pub reasoning_only: bool,
}

/// The shared results of one run, each worked out at most once.
#[derive(Debug, Default)]
pub struct Shared {
    population: OnceLock<Population>,
    reasoning_only: OnceLock<bool>,
    not_wanted: OnceLock<BTreeMap<&'static str, u64>>,
    index: OnceLock<BTreeMap<String, String>>,
}

impl Shared {
    /// A run's results, none worked out yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// How many records of each kind there are.
    pub fn population(
        &self,
        view: &dyn Reader,
        views: &dyn Kept,
    ) -> Result<Population, ChecksError> {
        if let Some(p) = self.population.get() {
            return Ok(*p);
        }
        let reasoning_only = self.reasoning_only(view, views)?;
        let not_wanted = self.not_wanted(view, views)?;
        let count = |t: &'static str| how_many(views, not_wanted, t);
        let p = Population {
            requirements: count(names::record::REQUIREMENT)?,
            capabilities: count(names::record::CAPABILITY)?,
            components: count(names::record::COMPONENT)?,
            interfaces: count(names::record::INTERFACE)?,
            flows: count(names::record::FLOW)?,
            artifacts: count(names::record::ARTIFACT)?,
            verifications: count(names::record::VERIFICATION)?,
            operate: count(names::record::RELEASE)?
                + count(names::record::ENVIRONMENT)?
                + count(names::record::RESOURCE)?,
            design_rules: count(names::record::DESIGN_RULE)?,
            reasoning_only,
        };
        Ok(*self.population.get_or_init(|| p))
    }

    /// How many records of each of the types a design is compared by are wanted by nobody, counted once a run.
    pub(crate) fn not_wanted(
        &self,
        view: &dyn Reader,
        views: &dyn Kept,
    ) -> Result<&BTreeMap<&'static str, u64>, ChecksError> {
        if let Some(n) = self.not_wanted.get() {
            return Ok(n);
        }
        let n = Stands::of(view, Some(views)).how_many_not_wanted(&[
            names::record::REQUIREMENT,
            names::record::CAPABILITY,
            names::record::ARTIFACT,
            names::record::VERIFICATION,
            names::record::COMPONENT,
            names::record::INTERFACE,
            names::record::FLOW,
            names::record::RELEASE,
            names::record::ENVIRONMENT,
            names::record::RESOURCE,
            names::record::DESIGN_RULE,
            names::record::INFERENCE,
        ])?;
        Ok(self.not_wanted.get_or_init(|| n))
    }

    /// The type of every record, by id (reflow2's `node_type_index`): one pass over every record of every type the
    /// schema names. An id held by records of several types is under the first in the order of their names, as
    /// [`crate::gaps`]' `record_by_id` reads it.
    pub fn index(&self, view: &dyn Reader) -> Result<&BTreeMap<String, String>, ChecksError> {
        if let Some(i) = self.index.get() {
            return Ok(i);
        }
        let mut index = BTreeMap::new();
        for record_type in schema::the_schema().record_types() {
            for record in view.records_of_type(record_type)? {
                index
                    .entry(record?.id)
                    .or_insert_with(|| record_type.to_string());
            }
        }
        Ok(self.index.get_or_init(|| index))
    }

    /// Whether the design is a line of reasoning, a proof or an argument, with nothing to build: it holds a step of
    /// reasoning and no capability, component or flow, and either every live requirement takes part in the
    /// reasoning, or a live project's domain names a line of reasoning.
    pub(crate) fn reasoning_only(
        &self,
        view: &dyn Reader,
        views: &dyn Kept,
    ) -> Result<bool, ChecksError> {
        if let Some(r) = self.reasoning_only.get() {
            return Ok(*r);
        }
        let r = is_a_reasoning_design(view, views, self.not_wanted(view, views)?)?;
        Ok(*self.reasoning_only.get_or_init(|| r))
    }
}

/// The live records of a type: those no accepted decision has withdrawn (reflow2's `scan_live_nodes`), but for the
/// requirements marked `dropped`, which read as withdrawn ones do (the owner's word of 2026-12-23).
pub(crate) fn live_records(
    view: &dyn Reader,
    views: &dyn Kept,
    record_type: &str,
) -> Result<Vec<Record>, ChecksError> {
    let mut live = Vec::new();
    let requirements = record_type == names::record::REQUIREMENT;
    for record in view.records_of_type(record_type)? {
        let record = record?;
        if requirements && is_dropped(&record.properties) {
            continue;
        }
        if !views.is_withdrawn(&record.id)? {
            live.push(record);
        }
    }
    Ok(live)
}

/// Whether a record takes part in a line of reasoning: a step concludes it, or it is a premise of a step.
pub fn takes_part_in_reasoning(view: &dyn Reader, id: &str) -> Result<bool, ChecksError> {
    if view
        .links_in(id, Some(names::link::CONCLUDES))?
        .next()
        .transpose()?
        .is_some()
    {
        return Ok(true);
    }
    Ok(view
        .links_out(id, Some(names::link::PREMISE_OF))?
        .next()
        .transpose()?
        .is_some())
}

/// [`takes_part_in_reasoning`], of the steps that no accepted decision has withdrawn.
pub(crate) fn takes_part_in_a_step_that_stands(
    stands: Stands<'_>,
    id: &str,
) -> Result<bool, ChecksError> {
    if !stands
        .far_ends(id, names::link::CONCLUDES)?
        .stand
        .is_empty()
    {
        return Ok(true);
    }
    let steps = stands.near_ends(id, names::link::PREMISE_OF)?;
    Ok(!steps.stand.is_empty())
}

/// Whether a record says of itself that it is a statement of a line of reasoning: a `statement_kind`, or
/// `taken_as_given`.
pub fn is_a_statement(properties: &Properties) -> bool {
    properties
        .get("statement_kind")
        .and_then(|v| v.as_str())
        .is_some_and(|k| !k.trim().is_empty())
        || properties.contains_key("taken_as_given")
}

/// Whether a project's `domain` names a line of reasoning, by whole word.
pub(crate) fn names_a_line_of_reasoning(domain: &str) -> bool {
    domain
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| {
            matches!(
                w,
                "argument" | "arguments" | "proof" | "proofs" | "reasoning"
            )
        })
}

/// How many records of the type are wanted, of what `not_wanted` counts.
fn how_many(
    views: &dyn Kept,
    not_wanted: &BTreeMap<&'static str, u64>,
    t: &'static str,
) -> Result<u64, ChecksError> {
    let not_wanted = not_wanted.get(t).copied().unwrap_or(0);
    Ok(views.count(Count::Records(t))?.saturating_sub(not_wanted))
}

/// What was withdrawn is no step of reasoning, and nothing to build.
fn is_a_reasoning_design(
    view: &dyn Reader,
    views: &dyn Kept,
    not_wanted: &BTreeMap<&'static str, u64>,
) -> Result<bool, ChecksError> {
    let how_many = |t: &'static str| how_many(views, not_wanted, t);
    if how_many(names::record::INFERENCE)? == 0
        || how_many(names::record::COMPONENT)? > 0
        || how_many(names::record::FLOW)? > 0
        || how_many(names::record::CAPABILITY)? > 0
    {
        return Ok(false);
    }
    if every_live_requirement_takes_part(view, views)? {
        return Ok(true);
    }
    for project in live_records(view, views, names::record::PROJECT)? {
        if project
            .properties
            .get("domain")
            .and_then(|v| v.as_str())
            .is_some_and(names_a_line_of_reasoning)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// There is at least one live requirement, and each is a statement, takes part in the reasoning, or is joined by a
/// contradiction to a record that does.
fn every_live_requirement_takes_part(
    view: &dyn Reader,
    views: &dyn Kept,
) -> Result<bool, ChecksError> {
    let stands = Stands::of(view, Some(views));
    let mut any = false;
    for r in live_records(view, views, names::record::REQUIREMENT)? {
        any = true;
        if is_a_statement(&r.properties) || takes_part_in_a_step_that_stands(stands, &r.id)? {
            continue;
        }
        let mut joined = false;
        let mut others = Vec::new();
        for l in view.links_in(&r.id, Some(names::link::CONTRADICTS))? {
            others.push(l?.from);
        }
        for l in view.links_out(&r.id, Some(names::link::CONTRADICTS))? {
            others.push(l?.to);
        }
        for other in others {
            if takes_part_in_a_step_that_stands(stands, &other)? {
                joined = true;
                break;
            }
        }
        if !joined {
            return Ok(false);
        }
    }
    Ok(any)
}
