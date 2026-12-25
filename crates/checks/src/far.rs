//! A premise that stands for a record of another design, read in that design and handed in for one call.
//!
//! This module holds one design and opens no other. Whoever can reach the others asks a design which references its
//! reasoning rests on ([`references`]), asks each of those designs what the record reads there ([`read_for_another`]), and
//! puts the readings beside the view or the batch the call reads through ([`FarReadings::beside`]). The evaluator finds
//! them there; with none beside it, such a premise is unknown and says that no other design was reached.
//!
//! A design read for another is read as it stands by itself, with no readings beside it: a premise of its own in a third
//! design, or back in the first, is unknown there. So a circle between two designs ends after one reading of each.
//!
//! What was read of another design is not kept past the call. Results are kept with a view for every later call of the same
//! commit, and one that rests on a far reading is true of this call alone: another caller may read other designs, and the
//! other design may change with no commit here. Such results are kept beside the readings instead ([`kept`], [`keep`]) and
//! go when the call does.
//!
//! A write may be the first to rest a claim on a reference. Its reply is to say what the next call reads, so whoever
//! reaches the others reads the references a write names too, and says which those are ([`FarReadings::naming`]). Such a
//! reading counts once the design as the write leaves it rests on the reference; until then the reference reads as the
//! next call would read it, to which nothing is handed for it (the owner's word of 2026-12-25; reflow2 reads only what the
//! design rested on before the call).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/far.rs`, in its words. There the readings are in a place of the
//! thread's own for the length of the call; here they are beside what the call reads through.

use std::any::Any;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex, PoisonError};

use graph::{Beside, CommitNumber, GraphError, Reader};
use schema::names::link;
use views::Kept;

use crate::check::ChecksError;
use crate::reasoning::Reasoning;
use crate::reasoning::rules::Truth;
use crate::shared::takes_part_in_reasoning;

/// How the record a reference stands for was read on this call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FarState {
    /// The other design was read and holds the record.
    Read,
    /// The other design was read and no longer holds it.
    Stale,
    /// The other design could not be read on this call.
    Unreachable,
}

/// What the record a reference stands for reads in its own design.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FarReading {
    pub(crate) design: String,
    pub(crate) record: String,
    pub(crate) state: FarState,
    /// Its truth there; unknown unless it was read.
    pub(crate) truth: Truth,
    /// The other design's own reason, or why it was not read.
    pub(crate) why: String,
    /// How far it is shown there, when a step concludes it there.
    pub(crate) proof_status: Option<&'static str>,
    /// What it holds only under there: its open assumptions and unverified citations, each `<design>:<id>`, sorted.
    pub(crate) holds_only_if: Vec<String>,
}

impl FarReading {
    /// A record that could not be read, and why.
    pub fn unreachable(design: &str, record: &str, why: String) -> Self {
        Self {
            design: design.to_string(),
            record: record.to_string(),
            state: FarState::Unreachable,
            truth: Truth::Unknown,
            why,
            proof_status: None,
            holds_only_if: Vec::new(),
        }
    }

    /// Whether a step that rests on it may still be proven: it is no more proven here than it is there.
    pub(crate) fn leaves_unproven(&self) -> bool {
        self.proof_status.is_some_and(|status| status != "proven")
    }
}

/// The readings of one call, each by the id of its reference here, and what was worked out from them.
#[derive(Debug, Default)]
pub struct FarReadings {
    by_reference: Arc<BTreeMap<String, FarReading>>,
    /// Those of them that the call names and the design did not rest on before it.
    named: Arc<BTreeSet<String>>,
    kept: Mutex<ResultsOfTheCall>,
}

/// Results of one call, by the commit they are of and the name they are kept under.
type ResultsOfTheCall = HashMap<(CommitNumber, &'static str), Arc<dyn Any + Send + Sync>>;

impl FarReadings {
    /// The readings, each with the id of its reference.
    pub fn of(readings: impl IntoIterator<Item = (String, FarReading)>) -> Self {
        Self {
            by_reference: Arc::new(readings.into_iter().collect()),
            named: Arc::default(),
            kept: Mutex::default(),
        }
    }

    /// The same, of which these are of references the call names and the design's reasoning did not rest on before it.
    pub fn naming(self, named: BTreeSet<String>) -> Self {
        Self {
            named: Arc::new(named),
            ..self
        }
    }

    /// These readings, to be put beside what the call reads through.
    pub fn beside(self) -> Beside {
        Beside::of(self)
    }

    /// The reading of a reference that is a premise of a step, when the call has one: the design's reasoning rests on it.
    pub(crate) fn of_a_premise(&self, reference: &str) -> Option<&FarReading> {
        self.by_reference.get(reference)
    }

    /// Whether there are any but of references the call names that nothing rests on in the design `view` is of.
    fn any(&self, view: &dyn Reader) -> Result<bool, ChecksError> {
        if self.named.is_empty() || self.by_reference.len() > self.named.len() {
            return Ok(true);
        }
        for named in self.named.iter() {
            if reasoning_rests_on(view, named)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// What a call was handed for one reference.
#[derive(Debug)]
pub(crate) enum Handed<'a> {
    /// The reading of it.
    Read(&'a FarReading),
    /// Readings of others, and none of it.
    NotRead,
    /// Nothing at all.
    Nothing,
}

/// What the call was handed for the reference, by the design as `view` reads it.
pub(crate) fn handed_for<'a>(
    view: &'a dyn Reader,
    reference: &str,
) -> Result<Handed<'a>, ChecksError> {
    let Some(readings) = handed(view) else {
        return Ok(Handed::Nothing);
    };
    if let Some(reading) = readings.by_reference.get(reference)
        && (!readings.named.contains(reference) || reasoning_rests_on(view, reference)?)
    {
        return Ok(Handed::Read(reading));
    }
    Ok(match readings.any(view)? {
        true => Handed::NotRead,
        false => Handed::Nothing,
    })
}

/// The same readings, to be put beside a view of another design: what is worked out from them is kept by the commit and its
/// name, so each design is handed its own, with nothing kept yet.
pub fn beside_another_design(beside: &Beside) -> Option<Beside> {
    let readings: &FarReadings = beside.get()?;
    let the_same = FarReadings {
        by_reference: Arc::clone(&readings.by_reference),
        named: Arc::clone(&readings.named),
        kept: Mutex::default(),
    };
    Some(the_same.beside())
}

/// The readings beside this reader, when the call was handed any.
pub(crate) fn handed(view: &dyn Reader) -> Option<&FarReadings> {
    view.beside()?.get()
}

/// What was kept under `name` of a result that rests on the reasoning: with the view, or with the call's readings when it
/// has any.
pub(crate) fn kept<T: Any + Send + Sync>(
    view: &dyn Reader,
    with_the_view: &dyn Kept,
    name: &'static str,
) -> Option<Arc<T>> {
    let Some(call) = handed(view) else {
        return views::kept(with_the_view, name);
    };
    let kept = call.kept.lock().unwrap_or_else(PoisonError::into_inner);
    let result = kept.get(&(view.commit_number(), name))?;
    Arc::clone(result).downcast().ok()
}

/// Keep `result` for [`kept`]; the first kept wins, and is answered.
pub(crate) fn keep<T: Any + Send + Sync>(
    view: &dyn Reader,
    with_the_view: &dyn Kept,
    name: &'static str,
    result: Arc<T>,
) -> Arc<T> {
    let Some(call) = handed(view) else {
        return views::keep(with_the_view, name, result);
    };
    let mut kept = call.kept.lock().unwrap_or_else(PoisonError::into_inner);
    let first = kept
        .entry((view.commit_number(), name))
        .or_insert_with(|| Arc::clone(&result) as Arc<dyn Any + Send + Sync>);
    Arc::clone(first).downcast().unwrap_or(result)
}

/// A reference that a line of reasoning rests on: its id here, and the design and the record it stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    /// Its id here.
    pub id: String,
    /// The other design's id.
    pub design: String,
    /// The record's id there.
    pub record: String,
}

/// The name the references a design reasons from are kept under with its view. They are read off this design alone.
const REFERENCES: &str = "checks: the references its reasoning rests on";

/// Every reference to a record of another design that takes part in this design's reasoning, in order of id: a premise of a
/// step, what a step concludes, or either end of a contradiction (reflow2's `reasoning_references`). Read once for a
/// commit; a design that keeps no reference costs one ask by an index. `every_reference` answers what `kinds` says of the
/// references a design keeps, in order of id.
pub fn references(
    view: &dyn Reader,
    kept: &dyn Kept,
    every_reference: fn(&dyn Reader) -> Result<Vec<Reference>, GraphError>,
) -> Result<Arc<Vec<Reference>>, ChecksError> {
    if let Some(found) = views::kept(kept, REFERENCES) {
        return Ok(found);
    }
    let mut found = Vec::new();
    for reference in every_reference(view)? {
        let id = &reference.id;
        if !reference.design.is_empty()
            && !reference.record.is_empty()
            && reasoning_rests_on(view, id)?
        {
            found.push(reference);
        }
    }
    Ok(views::keep(kept, REFERENCES, Arc::new(found)))
}

/// Whether the design's reasoning rests on the reference, so that every call has it read.
fn reasoning_rests_on(view: &dyn Reader, reference: &str) -> Result<bool, ChecksError> {
    Ok(contradicts(view, reference)? || takes_part_in_reasoning(view, reference)?)
}

/// Whether the record is either end of a contradiction.
fn contradicts(view: &dyn Reader, id: &str) -> Result<bool, ChecksError> {
    let into = view.links_in(id, Some(link::CONTRADICTS))?.next();
    if into.transpose()?.is_some() {
        return Ok(true);
    }
    let out = view.links_out(id, Some(link::CONTRADICTS))?.next();
    Ok(out.transpose()?.is_some())
}

/// What each of `records` reads in `design`, whose view this is, for a reference to it in another design, in the order
/// asked (reflow2's `read_for_another_design`). A record the design does not hold is stale.
pub fn read_for_another(
    view: &dyn Reader,
    kept: &dyn Kept,
    design: &str,
    records: &[String],
) -> Result<Vec<FarReading>, ChecksError> {
    let reasoning = Reasoning::of_the_design(view, Some(kept))?;
    let read = records
        .iter()
        .map(|id| reasoning.read_for_another(design, id));
    read.collect()
}
