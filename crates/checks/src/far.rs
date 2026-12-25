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
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/far.rs`, in its words. There the readings are in a place of the
//! thread's own for the length of the call; here they are beside what the call reads through.

use std::any::Any;
use std::collections::{BTreeMap, HashMap};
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
    kept: Mutex<ResultsOfTheCall>,
}

/// Results of one call, by the commit they are of and the name they are kept under.
type ResultsOfTheCall = HashMap<(CommitNumber, &'static str), Arc<dyn Any + Send + Sync>>;

impl FarReadings {
    /// The readings, each with the id of its reference.
    pub fn of(readings: impl IntoIterator<Item = (String, FarReading)>) -> Self {
        Self {
            by_reference: Arc::new(readings.into_iter().collect()),
            kept: Mutex::default(),
        }
    }

    /// These readings, to be put beside what the call reads through.
    pub fn beside(self) -> Beside {
        Beside::of(self)
    }

    /// The reading of the reference, when the call has one.
    pub(crate) fn get(&self, reference: &str) -> Option<&FarReading> {
        self.by_reference.get(reference)
    }
}

/// The same readings, to be put beside a view of another design: what is worked out from them is kept by the commit and its
/// name, so each design is handed its own, with nothing kept yet.
pub fn beside_another_design(beside: &Beside) -> Option<Beside> {
    let readings: &FarReadings = beside.get()?;
    let the_same = FarReadings {
        by_reference: Arc::clone(&readings.by_reference),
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
            && (contradicts(view, id)? || takes_part_in_reasoning(view, id)?)
        {
            found.push(reference);
        }
    }
    Ok(views::keep(kept, REFERENCES, Arc::new(found)))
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
