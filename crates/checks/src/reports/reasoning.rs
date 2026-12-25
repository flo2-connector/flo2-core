//! What the replies say of a line of reasoning: all that one record says of its part in it, what the argument for a link
//! reads, what a change does to it, and which claims a write turned refuted.
//!
//! Each is worked out by the evaluator ([`crate::reasoning`]) and is handed on whole: a value here is put in a reply as it
//! serializes, under reflow2 0.105.0's names, and whoever puts it there need not know its parts. A record, a link or a
//! change that takes no part in any reasoning gives an empty value.
//!
//! Drawn from reflow2 0.105.0's server: `tools/query.rs` (`decorate`), `node_edges.rs` (`argument`), `propagate.rs` (what
//! `propagate_from` serves of the reasoning) and `service.rs` (`bulk_result_refuting`).

use std::collections::BTreeSet;

use graph::{ById, Link, Reader, Record};
use schema::names;
use serde::Serialize;
use views::Kept;

use crate::check::ChecksError;
use crate::reasoning::Reasoning;
use crate::reasoning::StepReading;
use crate::reasoning::argued::LinkArgument;
use crate::reasoning::change::ChangeReading;
use crate::reasoning::debt::ReasoningDebt;
use crate::reasoning::one_record::RecordReading;
use crate::reasoning::refuted::{NowRefuted, RefutationWatch};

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

/// A contradiction a write draws, as much of it as says what it could turn refuted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attack {
    /// The record it points at.
    pub to: String,
    /// The link's `alignment`: `supporting` and `conceding` ones object to nothing.
    pub alignment: Option<String>,
}

/// What a write could turn refuted, and how each of it read before the write.
#[derive(Debug, Clone, Default)]
pub struct Watched(RefutationWatch);

/// A claim or a step that a write turned refuted, defeated or conceded.
#[derive(Debug, Clone, Serialize)]
#[serde(transparent)]
pub struct TurnedRefuted(NowRefuted);

impl Watched {
    /// How what these attacks could turn refuted reads in `batch`, before the write: what each points at, or, for one that
    /// concedes, what the objection it grants attacks; and what `by`, the record written, attacks already. With none of
    /// them nothing is read but the contradictions out of `by`.
    pub fn by_attacks(
        batch: &dyn Reader,
        by: Option<&str>,
        attacks: &[Attack],
    ) -> Result<Self, ChecksError> {
        let by = match by {
            Some(id) if contradicts(batch, id)? => Some(id),
            _ => None,
        };
        if by.is_none() && attacks.is_empty() {
            return Ok(Self::default());
        }
        let reasoning = Reasoning::of_the_design(batch, None)?;
        let mut ids = match by {
            Some(id) => reasoning.attack_targets_of(id)?,
            None => BTreeSet::new(),
        };
        for attack in attacks {
            match attack.alignment.as_deref() {
                Some("supporting") => {}
                Some("conceding") => {
                    ids.extend(reasoning.attack_targets_of_objection(&attack.to)?);
                }
                _ => drop(ids.insert(attack.to.clone())),
            }
        }
        Ok(Self(reasoning.watch_refutations(ids)?))
    }

    /// How what a batch of links that object to nothing could turn refuted reads in `batch`, before it: the records it
    /// names, and what each of them attacks. Only a record something contradicts can read refuted, so where nothing named
    /// contradicts or is contradicted, nothing more is read.
    pub fn by_links(batch: &dyn Reader, named: &BTreeSet<String>) -> Result<Self, ChecksError> {
        let mut attacking = Vec::new();
        let mut ids = BTreeSet::new();
        for id in named {
            // An argument may be any text; one that no single record holds is no record of the batch's.
            let is_attacked = batch
                .links_in(id, Some(names::link::CONTRADICTS))?
                .next()
                .transpose()?
                .is_some();
            let attacks = contradicts(batch, id)?;
            if (!is_attacked && !attacks) || !matches!(batch.record_by_id(id)?, ById::One(_)) {
                continue;
            }
            if is_attacked {
                ids.insert(id.clone());
            }
            if attacks {
                attacking.push(id);
            }
        }
        if ids.is_empty() && attacking.is_empty() {
            return Ok(Self::default());
        }
        let reasoning = Reasoning::of_the_design(batch, None)?;
        for id in attacking {
            ids.extend(reasoning.attack_targets_of(id)?);
        }
        Ok(Self(reasoning.watch_refutations(ids)?))
    }

    /// Those of them that read refuted, defeated or conceded in `batch` after the write, and did not before it, in order of
    /// id.
    pub fn turned(&self, batch: &dyn Reader) -> Result<Vec<TurnedRefuted>, ChecksError> {
        if self.0.is_empty() {
            return Ok(Vec::new());
        }
        let turned = Reasoning::of_the_design(batch, None)?.refuted_since(&self.0)?;
        Ok(turned.into_iter().map(TurnedRefuted).collect())
    }
}

/// Whether the record contradicts anything.
fn contradicts(batch: &dyn Reader, id: &str) -> Result<bool, ChecksError> {
    Ok(batch
        .links_out(id, Some(names::link::CONTRADICTS))?
        .next()
        .transpose()?
        .is_some())
}
