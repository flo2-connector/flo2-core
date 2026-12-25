//! What a result cited from elsewhere and a piece of evidence read, by the files that document them.
//!
//! A cited result holds as cited. One that no pinned source documents is carried by all that rests on it as an
//! unverified citation. Evidence holds as evidence: what rests on it is supported, never proven, and an undocumented
//! report is an unverified citation too.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`citation_read`, `evidence_read`, `tests_said`, `pinned_sources`,
//! `is_unsourced_given`, `CITED_UNVERIFIED_WHY`, `EVIDENCE_UNVERIFIED_TAIL`) and `reasoning.rs` (`cited_sources`), with
//! their words. What differs: a file an accepted decision has withdrawn documents nothing, as it is no check's record.

use std::collections::BTreeSet;

use graph::{Record, Value};
use kinds::verification::hypothesis_test::{EVIDENCE_NOT_PROOF, HypothesisTest};
use schema::names::{link, record};

use super::lines::Condition;
use super::links::Reasoning;
use super::reading::Read;
use super::rules::Truth;
use super::says;
use crate::check::ChecksError;

/// What a cited result reads with no pinned source.
pub(super) const CITED_UNVERIFIED: &str = "cited, unverified: a result from elsewhere that no pinned source documents \
     (recalled, or named only in its `source` text), so what rests on it holds only if it says what it is recalled to \
     say. Register the source that was read as an Artifact with its checksum, and draw DOCUMENTS from it";

/// What a piece of evidence reads with none, after `evidence` and its grade.
const EVIDENCE_UNVERIFIED: &str = ", unverified: no pinned source documents it, so it is named only in its `source` \
     text. What rests on it holds only if the report says what it is recalled to say — conditional on it, as on a \
     recalled citation — until its source is documented; then it is supported, never proven. Register the report that \
     was read as an Artifact with its checksum, and draw DOCUMENTS from it";

impl Reasoning<'_> {
    /// The files that check what the record says, in order of id: for a check, its records that carry a checksum; for
    /// any other, the files that document it and that somebody read, pinned and not weakly graded.
    pub(super) fn pinned_sources(&self, id: &str) -> Result<Vec<String>, ChecksError> {
        if let Some(check) = self.get(record::VERIFICATION, id)? {
            let records = self.records_of(&check)?;
            return Ok(records
                .into_iter()
                .filter(|r| r.pinned)
                .map(|r| r.id)
                .collect());
        }
        let mut pinned = Vec::new();
        for l in self.into(id, link::DOCUMENTS)? {
            if let Some(file) = self.get(record::ARTIFACT, &l.from)?
                && says::is_a_pinned_source(&file.properties)
                && !self.is_withdrawn(&l.from)?
            {
                pinned.push(l.from);
            }
        }
        pinned.sort();
        Ok(pinned)
    }

    /// Whether the record cites a source somebody read, pinned or not; for a check, whether it names a record.
    pub(super) fn cites_a_source(&self, id: &str) -> Result<bool, ChecksError> {
        if let Some(check) = self.get(record::VERIFICATION, id)? {
            return Ok(!self.records_of(&check)?.is_empty());
        }
        for l in self.into(id, link::DOCUMENTS)? {
            if let Some(file) = self.get(record::ARTIFACT, &l.from)?
                && !says::is_not_read(&file.properties)
                && !self.is_withdrawn(&l.from)?
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// What a cited result reads.
    pub(super) fn as_cited(&self, id: &str) -> Result<Read, ChecksError> {
        let pinned = self.pinned_sources(id)?;
        if pinned.is_empty() {
            let line = Condition {
                unverified: BTreeSet::from([id.to_string()]),
                ..Condition::default()
            };
            return Ok(Read::one(Truth::Holds, CITED_UNVERIFIED, line));
        }
        Ok(Read::plain(
            Truth::Holds,
            format!(
                "cited, not proved here: a result from elsewhere, checked against its pinned source(s) {}",
                pinned.join(", ")
            ),
        ))
    }

    /// What a piece of evidence reads.
    pub(super) fn as_evidence(&self, of: &Record) -> Result<Read, ChecksError> {
        let pinned = self.pinned_sources(&of.id)?;
        let itself = BTreeSet::from([of.id.clone()]);
        let grade = graded(&of.properties);
        let (why, unverified) = if pinned.is_empty() {
            (
                format!("evidence{grade}{EVIDENCE_UNVERIFIED}"),
                itself.clone(),
            )
        } else {
            let why = format!(
                "cited as evidence{grade}: the report its pinned source(s) {} document; what rests on it is \
                 supported by evidence, never proven",
                pinned.join(", ")
            );
            (why, BTreeSet::new())
        };
        let line = Condition {
            unverified,
            evidential: itself,
            ..Condition::default()
        };
        Ok(Read::one(Truth::Holds, why, line))
    }

    /// Each piece of evidence, a report or a statistical test, as its own reading names it.
    pub(super) fn evidence_said(&self, ids: &BTreeSet<String>) -> Result<String, ChecksError> {
        let mut said = Vec::new();
        for id in ids {
            let held = self.held(id)?;
            said.push(match held {
                Some(r) if says::is_evidence(&r.properties) => {
                    let cited = if self.pinned_sources(id)?.is_empty() {
                        "unverified"
                    } else {
                        "cited as evidence"
                    };
                    format!("{id}, evidence{}, {cited}", graded(&r.properties))
                }
                _ => {
                    let check = self.get(record::VERIFICATION, id)?;
                    match check.and_then(|c| HypothesisTest::of(&c.properties)) {
                        Some(Ok(test)) => format!("{id}, {}", test.supported()),
                        _ => format!("{id}, {EVIDENCE_NOT_PROOF}"),
                    }
                }
            });
        }
        Ok(said.join("; "))
    }

    /// Whether the record is an objection whose only force is the design's own word: taken as given, with no pinned
    /// source. It contests what it attacks and never refutes it.
    pub(super) fn is_unsourced_objection(&self, id: &str) -> Result<bool, ChecksError> {
        let Some(r) = self.held(id)? else {
            return Ok(false);
        };
        Ok(says::kind(&r.properties) == Some("objection")
            && r.properties.get("taken_as_given").and_then(Value::as_bool) == Some(true)
            && self.pinned_sources(id)?.is_empty())
    }
}

/// The grade in brackets, when there is one.
fn graded(properties: &graph::Properties) -> String {
    says::grade(properties)
        .map(|g| format!(" ({g})"))
        .unwrap_or_default()
}
