//! What a write turned refuted: how the records it could reach read before it, and which of them read refuted, defeated or
//! conceded since.
//!
//! The two questions are asked of the same batch, before the write and after it, each through a [`Reasoning`] of its own
//! with no results kept: what one has read is not true of the batch the write has changed.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`RefutationWatch`, `NowRefuted`, `attack_targets_of`,
//! `attack_targets_of_objection`, `watch_refutations`, `refuted_since`, `refutation_state`), with its words. Nothing
//! differs but what a claim reads.

use std::collections::{BTreeMap, BTreeSet};

use schema::names::{link, record};

use super::links::Reasoning;
use super::objections::{concedes, is_an_attack};
use super::reading::ObjectionReading;
use super::rules::{DEPTH, Truth};
use super::truth::Evaluation;
use crate::check::ChecksError;

/// How the records a write could turn refuted read before it.
#[derive(Debug, Clone, Default)]
pub(crate) struct RefutationWatch {
    before: BTreeMap<String, Option<&'static str>>,
}

impl RefutationWatch {
    pub(crate) fn is_empty(&self) -> bool {
        self.before.is_empty()
    }
}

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
struct Refuted {
    reads: &'static str,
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

impl Reasoning<'_> {
    /// The records the record's own objections and concessions reach: what a write that touches it could turn refuted.
    pub(crate) fn attack_targets_of(&self, id: &str) -> Result<BTreeSet<String>, ChecksError> {
        let mut targets = BTreeSet::new();
        for l in self.out_of(id, link::CONTRADICTS)? {
            if concedes(&l) {
                targets.extend(self.attack_targets_of_objection(&l.to)?);
            } else if is_an_attack(&l) {
                targets.insert(l.to);
            }
        }
        Ok(targets)
    }

    /// The records the objection attacks: what a concession of it could turn refuted.
    pub(crate) fn attack_targets_of_objection(
        &self,
        objection: &str,
    ) -> Result<BTreeSet<String>, ChecksError> {
        let links = self.out_of(objection, link::CONTRADICTS)?;
        let attacks = links.into_iter().filter(is_an_attack);
        Ok(attacks.map(|l| l.to).collect())
    }

    /// How each of these records reads now, before a write.
    pub(crate) fn watch_refutations(
        &self,
        ids: impl IntoIterator<Item = String>,
    ) -> Result<RefutationWatch, ChecksError> {
        let mut before = BTreeMap::new();
        for id in ids.into_iter().collect::<BTreeSet<_>>() {
            let reads = self.refutation_of(&id)?.map(|r| r.reads);
            before.insert(id, reads);
        }
        Ok(RefutationWatch { before })
    }

    /// Each watched record that reads refuted, defeated or conceded and did not before, in order of id.
    pub(crate) fn refuted_since(
        &self,
        watch: &RefutationWatch,
    ) -> Result<Vec<NowRefuted>, ChecksError> {
        let mut now = Vec::new();
        for (id, before) in &watch.before {
            let Some(refuted) = self.refutation_of(id)? else {
                continue;
            };
            if *before == Some(refuted.reads) {
                continue;
            }
            // A ruling is its owner's settling, and is undone by withdrawing it: no advice to draw it as a dispute.
            let is_a_dispute = !refuted.by_rulings && self.get(record::INFERENCE, id)?.is_none();
            now.push(NowRefuted {
                keep_as_dispute: is_a_dispute.then(|| {
                    format!(
                        "If {id} and {} are rival positions in an open dispute rather than a refutation, draw a \
                         CONTRADICTS back from {id} to {} as well: both then read contested and neither refuted. Or keep \
                         both under a Decision the owner sets `contested`.",
                        refuted.by.join(", "),
                        refuted.by.join(" and to ")
                    )
                }),
                id: id.clone(),
                reads: refuted.reads,
                by: refuted.by,
                why: refuted.why,
            });
        }
        Ok(now)
    }

    /// How the record reads when objections that hold are why it fails; none when it does not, or fails for another reason.
    fn refutation_of(&self, id: &str) -> Result<Option<Refuted>, ChecksError> {
        // Nothing objects to it, so nothing refutes it, and what it rests on is not read.
        if self.into(id, link::CONTRADICTS)?.is_empty() {
            return Ok(None);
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
            return Ok(None);
        }
        let mut holding = objections.iter().filter(|o| o.counts_as_holding());
        let conceded = !refuted.by_rulings && holding.all(|o| o.standing == "conceded");
        Ok(Some(Refuted {
            reads: if conceded { "conceded" } else { "refuted" },
            ..refuted
        }))
    }
}
