//! What the replies say of a line of reasoning: all that one record says of its part in it, what the argument for a link
//! reads, what a change does to it, and which claims a write turned refuted.
//!
//! Each is worked out by the evaluator ([`crate::reasoning`]) and is handed on whole: a value here is put in a reply as it
//! serializes, under reflow2 0.105.0's names, and whoever puts it there need not know its parts. A record, a link or a
//! change that takes no part in any reasoning gives an empty value.
//!
//! Drawn from reflow2 0.105.0's server: `tools/query.rs` (`decorate`), `node_edges.rs` (`argument`), `propagate.rs` (what
//! `propagate_from` serves of the reasoning) and `service.rs` (`bulk_result_refuting`).

use graph::{Change, Link, Reader, Record};
use serde::Serialize;
use views::Kept;

use crate::check::ChecksError;
use crate::reasoning::Reasoning;
use crate::reasoning::StepReading;
use crate::reasoning::argued::LinkArgument;
use crate::reasoning::change::ChangeReading;
use crate::reasoning::debt::ReasoningDebt;
use crate::reasoning::one_record::RecordReading;
use crate::reasoning::refuted::NowRefuted;

/// The reasoning of a design as one read asks it, a record or a link at a time.
pub struct Readings<'a>(Reasoning<'a>);

impl std::fmt::Debug for Readings<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Readings")
    }
}

/// Whether the record carries both its owner's intent and its delivery, so that a step may say which one it rests on.
pub fn says_both_intent_and_delivery(record: &Record) -> bool {
    crate::reasoning::intent::says_what_is_wanted(record)
}

/// What a step reads: its verdict, each of its premises and what it holds under.
#[derive(Debug, Clone, Serialize)]
#[serde(transparent)]
pub struct OfAStep(StepReading);

/// All that one record says of its part in a line of reasoning: an object with a field for each part that applies.
#[derive(Debug, Clone, Serialize)]
#[serde(transparent)]
pub struct OfARecord(RecordReading);

/// What the claim that argues for a link reads.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct OfALink(LinkArgument);

/// What a change does to the lines of reasoning: an object with a field for each part there is any of.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct OfAChange(ChangeReading);

/// What the reasoning of a whole design still owes.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct OfTheDesign(ReasoningDebt);

impl OfAChange {
    /// The steps it breaks and what they conclude, however deep the line of reasoning goes.
    pub fn steps_and_conclusions(&self) -> impl Iterator<Item = &str> {
        self.0
            .inferences
            .iter()
            .flat_map(|i| std::iter::once(i.inference.as_str()).chain(i.conclusion.as_deref()))
    }
}

impl OfTheDesign {
    /// What `loop_status` says of it in `next`; nothing when nothing is owed.
    pub(crate) fn next(&self) -> Vec<String> {
        self.0.next()
    }
}

impl<'a> Readings<'a> {
    /// The reasoning of `view`; a batch hands in nothing kept.
    pub fn of(view: &'a dyn Reader, kept: Option<&'a dyn Kept>) -> Result<Self, ChecksError> {
        Ok(Self(Reasoning::of_the_design(view, kept)?))
    }

    /// All that the record says of its part in a line of reasoning, as the design stands.
    pub fn of_a_record(&self, record: &Record) -> Result<OfARecord, ChecksError> {
        Ok(OfARecord(self.0.record_reading(record)?))
    }

    /// What the step reads as the design stands, the same that [`Self::of_a_record`] says of it; none when no step holds
    /// the id.
    pub fn of_a_step(&self, id: &str) -> Result<Option<OfAStep>, ChecksError> {
        Ok(self.0.step(id)?.map(OfAStep))
    }

    /// What the claim reads as the design stands, in a sentence.
    pub fn of_a_claim(&self, id: &str) -> Result<String, ChecksError> {
        Ok(self.0.truth(id)?.why)
    }

    /// What the claim the link names in `argued_by` reads; none for a link that names none.
    pub fn of_a_link(&self, link: &Link) -> Result<Option<OfALink>, ChecksError> {
        Ok(self.0.argument_for(link)?.map(OfALink))
    }

    /// What it does to the reasoning when these records no longer hold.
    pub(crate) fn of_a_change(&self, seeds: &[&str]) -> Result<OfAChange, ChecksError> {
        Ok(OfAChange(self.0.change(seeds)?))
    }

    /// What the reasoning of the whole design still owes; none where no step stands.
    pub(crate) fn of_the_design(&self) -> Result<Option<OfTheDesign>, ChecksError> {
        Ok(self.0.debt()?.cloned().map(OfTheDesign))
    }
}

/// A claim or a step that a write turned refuted, defeated or conceded.
#[derive(Debug, Clone, Serialize)]
#[serde(transparent)]
pub struct TurnedRefuted(NowRefuted);

/// What the changes a batch made turned refuted, defeated or conceded, in order of id: `before` is the view it writes
/// over, `after` the batch, and `changes` what it changed. In a design that holds no contradiction nothing is read but that.
pub fn turned_refuted(
    before: &dyn Reader,
    after: &dyn Reader,
    changes: &[Change],
) -> Result<Vec<TurnedRefuted>, ChecksError> {
    let turned = crate::reasoning::refuted::turned_refuted(before, after, changes)?;
    Ok(turned.into_iter().map(TurnedRefuted).collect())
}
