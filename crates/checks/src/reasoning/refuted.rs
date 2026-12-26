//! What a write turned refuted: which records read refuted, defeated or conceded after it that did not before it.
//!
//! The write is read whole, whatever drew it: from each record and link it changed, forward to everything whose reading
//! rests on one ([`super::reach`]). Each of those that something contradicts is read after the write, and the ones refuted
//! are read before it too, each through a [`Reasoning`] of its own with no results kept: what one has read is not true of
//! the other. Where the design holds no contradiction nothing more is read, since nothing else refutes.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`NowRefuted`, `refuted_since`, `refutation_state`), with its words. What
//! differs, on the owner's word of 2026-12-25: reflow2 asks it in seven of its writes and of what the write itself objects
//! to alone (`RefutationWatch`, `attack_targets_of`); here any write is asked, and of all that rests on what it changed, a
//! hypothesis that a ruling refutes among it.

use std::collections::BTreeSet;

use graph::{Change, Reader};
use schema::names::{link, record};

use super::links::Reasoning;
use super::reach::Said;
use super::reading::ObjectionReading;
use super::rules::{DEPTH, Truth};
use super::truth::Evaluation;
use crate::check::ChecksError;

/// A record a write turned refuted, defeated or conceded.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub(crate) struct NowRefuted {
    pub id: String,
    /// `refuted`, a claim; `defeated`, a step; or `conceded`, either, when a reply grants it.
    pub reads: &'static str,
    /// The objections that hold against it.
    pub by: Vec<String>,
    pub why: String,
    /// For a claim, how to keep it and what objects to it as an open dispute.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_as_dispute: Option<String>,
}

/// How a record reads that objections hold against.
pub(super) struct Refuted {
    pub(super) reads: &'static str,
    by: Vec<String>,
    why: String,
    /// Whether that is by its owner's rulings alone.
    by_rulings: bool,
}

impl Refuted {
    /// The record reads so by those of the objections that hold.
    fn by(reads: &'static str, why: String, objections: &[ObjectionReading]) -> Self {
        let holding = || objections.iter().filter(|o| o.counts_as_holding());
        Self {
            reads,
            by: holding().map(|o| o.id.clone()).collect(),
            why,
            by_rulings: holding().all(|o| o.ruling.is_some()),
        }
    }
}

/// What the changes between two readers of one design turned refuted, defeated or conceded, in order of id.
pub(crate) fn turned_refuted(
    before: &dyn Reader,
    after: &dyn Reader,
    changes: &[Change],
) -> Result<Vec<NowRefuted>, ChecksError> {
    let holds_a_contradiction = || -> Result<bool, ChecksError> {
        let first = after.links_of_type(link::CONTRADICTS)?.next();
        Ok(first.transpose()?.is_some())
    };
    if changes.is_empty() || !holds_a_contradiction()? {
        return Ok(Vec::new());
    }
    let (changed, said) = what_changed(before, changes)?;
    let now = Reasoning::of_the_design(after, None)?;
    let mut refuted = Vec::new();
    for id in now.reached_from(changed, &said)? {
        if let Some(how) = now.refutation_of(&id)? {
            refuted.push((id, how));
        }
    }
    if refuted.is_empty() {
        return Ok(Vec::new());
    }
    let was = Reasoning::of_the_design(before, None)?;
    let mut turned = Vec::new();
    for (id, how) in refuted {
        if was.refutation_of(&id)?.map(|was| was.reads) != Some(how.reads) {
            turned.push(now.as_turned(id, how)?);
        }
    }
    Ok(turned)
}

/// Every record that changed or whose links did, and what those that were there said before it that others are read by.
fn what_changed(
    before: &dyn Reader,
    changes: &[Change],
) -> Result<(BTreeSet<String>, Vec<Said>), ChecksError> {
    let (mut changed, mut said) = (BTreeSet::new(), Vec::new());
    for change in changes {
        match change {
            Change::RecordCreated { id, .. } => drop(changed.insert(id.clone())),
            Change::RecordChanged {
                record_type, id, ..
            }
            | Change::RecordDeleted { record_type, id } => {
                if Said::is_of(record_type)
                    && let Some(was) = before.record(record_type, id)?
                {
                    said.push(Said::of(record_type, &was.properties));
                }
                changed.insert(id.clone());
            }
            Change::LinkCreated { from, to, .. }
            | Change::LinkChanged { from, to, .. }
            | Change::LinkDeleted { from, to, .. } => {
                changed.extend([from.clone(), to.clone()]);
            }
        }
    }
    Ok((changed, said))
}

impl Reasoning<'_> {
    /// The record as a reply names it, `refuted` being how it reads.
    fn as_turned(&self, id: String, refuted: Refuted) -> Result<NowRefuted, ChecksError> {
        // A ruling is its owner's settling, and is undone by withdrawing it: no advice to draw it as a dispute.
        let is_a_dispute = !refuted.by_rulings && self.get(record::INFERENCE, &id)?.is_none();
        Ok(NowRefuted {
            keep_as_dispute: is_a_dispute.then(|| {
                format!(
                    "If {id} and {} are rival positions in an open dispute rather than a refutation, draw a \
                     CONTRADICTS back from {id} to {} as well: both then read contested and neither refuted. Or keep \
                     both under a Decision the owner sets `contested`.",
                    refuted.by.join(", "),
                    refuted.by.join(" and to ")
                )
            }),
            id,
            reads: refuted.reads,
            by: refuted.by,
            why: refuted.why,
        })
    }

    /// How the record reads when objections that hold are why it fails; none when it does not, or fails for another reason.
    pub(super) fn refutation_of(&self, id: &str) -> Result<Option<Refuted>, ChecksError> {
        // Nothing objects to it, so nothing but a ruling refutes it, and what it rests on is not read.
        if self.into(id, link::CONTRADICTS)?.is_empty() {
            return self.refuted_by_a_ruling(id);
        }
        if self.get(record::INFERENCE, id)?.is_some() {
            let step = Evaluation::new(self).step(id, DEPTH)?;
            return Ok(match step.objected {
                Some(reads @ ("defeated" | "conceded")) => Some(Refuted::by(
                    reads,
                    step.note.unwrap_or_default(),
                    &step.objections,
                )),
                _ => None,
            });
        }
        let read = self.truth(id)?;
        if read.truth != Truth::Fails {
            return Ok(None);
        }
        let objections = self.objections_to(id)?;
        let refuted = Refuted::by("refuted", read.why, &objections);
        if refuted.by.is_empty() {
            return self.refuted_by_a_ruling(id);
        }
        let mut holding = objections.iter().filter(|o| o.counts_as_holding());
        let conceded = !refuted.by_rulings && holding.all(|o| o.standing == "conceded");
        Ok(Some(Refuted {
            reads: if conceded { "conceded" } else { "refuted" },
            ..refuted
        }))
    }

    /// How a hypothesis reads that its owner's ruling on a result refutes, the result going against what was derived
    /// under it and not against it.
    fn refuted_by_a_ruling(&self, id: &str) -> Result<Option<Refuted>, ChecksError> {
        if !self.is_a_hypothesis(id)? {
            return Ok(None);
        }
        let Some(ruling) = Evaluation::new(self).ruling_on_hypothesis(id, DEPTH)? else {
            return Ok(None);
        };
        let read = self.truth(id)?;
        Ok((read.truth == Truth::Fails).then(|| Refuted {
            reads: "refuted",
            by: vec![ruling.result.clone()],
            why: read.why,
            by_rulings: true,
        }))
    }
}
