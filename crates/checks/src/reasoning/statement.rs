//! How a statement reads by the kind it says it is: a theorem stated or shown, a conjecture open, a hypothesis assumed or
//! discharged, an objection by how it stands against what it attacks, a contradiction false, a route that failed.
//!
//! A kind never lends a truth: what the statement reads is worked out first ([`super::truth`]), and this says it in the
//! word that fits its kind.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`StatementReading`, `statement_reading`, `attack_reading`, and of
//! `assumptions` what is said of one) and `failed_route.rs` (`failed_route_statement`), with their words. What differs is
//! the second named difference of this unit: a withdrawn step assumes and discharges nothing.

use std::collections::BTreeSet;

use schema::names::{link, record};

use super::lines::Condition;
use super::links::Reasoning;
use super::objections::{concedes, is_an_attack};
use super::proof::{ProofReading, claimed_said};
use super::reading::Read;
use super::rules::{DEPTH, Truth};
use super::says::{self, trimmed};
use super::truth::Evaluation;
use super::words::ours;
use crate::check::ChecksError;

/// The word for a contradiction derived under no open assumption: what it rests on contradicts itself.
pub(super) const INCONSISTENT: &str = "inconsistent";

/// What a statement says it is, and how it reads now.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub(crate) struct StatementReading {
    /// Its `statement_kind`.
    pub kind: String,
    /// The word for how it reads, among those of its kind and those of a proof.
    pub reads: &'static str,
    pub why: String,
}

/// The word and why.
type Said = (&'static str, String);

impl Reasoning<'_> {
    /// How the statement, whose claim reads `read` and is shown as `proof` says, reads; none for a record that says no
    /// kind.
    pub(super) fn statement(
        &self,
        id: &str,
        read: &Read,
        proof: Option<&ProofReading>,
    ) -> Result<Option<StatementReading>, ChecksError> {
        let Some(record) = self.held(id)? else {
            return Ok(None);
        };
        let Some(kind) = says::kind(&record.properties) else {
            return Ok(None);
        };
        let (reads, why) = match kind {
            "falsum" => self.as_a_contradiction(id, read)?,
            "failed_route" if record.record_type == record::REQUIREMENT => {
                ("failed_route", self.as_a_failed_route(&record, read)?)
            }
            // A reply is an objection to an objection.
            "objection" | "reply" => self.as_an_attack(id, kind, read)?,
            _ => match self.not_as_its_kind(id, read, proof)? {
                Some(said) => said,
                None => self.as_its_kind(&record, kind, read, proof)?,
            },
        };
        Ok(Some(StatementReading {
            kind: kind.to_string(),
            reads,
            why,
        }))
    }

    /// A contradiction: false when it is derived under an assumption, inconsistent when under none, and never refuted.
    fn as_a_contradiction(&self, id: &str, read: &Read) -> Result<Said, ChecksError> {
        Ok((self.contradiction_reads(id)?, read.why.clone()))
    }

    /// The word a contradiction reads by what it is derived under.
    pub(super) fn contradiction_reads(&self, id: &str) -> Result<&'static str, ChecksError> {
        let derived = Evaluation::new(self).derivation(id, DEPTH)?;
        Ok(if derived.truth != Truth::Holds {
            "stated"
        } else if derived.lightest().assumes.is_empty() {
            INCONSISTENT
        } else {
            "false"
        })
    }

    /// A route that failed, in a sentence: where it led, where it fails and why, and whether the record is disputed.
    fn as_a_failed_route(&self, route: &graph::Record, read: &Read) -> Result<String, ChecksError> {
        let properties = &route.properties;
        let toward = match self.route_claim(properties)? {
            Some(claim) => format!("a failed route toward {claim}"),
            None => "a failed route that names no claim it was a route to (`route_to`)".to_string(),
        };
        let at = match trimmed(properties, "fails_at").or(trimmed(properties, "fails_at_step")) {
            Some(at) => format!(", failing at {at}"),
            None => ", with no step named at which it fails".to_string(),
        };
        let because = match trimmed(properties, "fails_because") {
            Some(because) => format!(", because {because}"),
            None => ", and no reason named".to_string(),
        };
        let condition = trimmed(properties, "would_hold_if")
            .map(|condition| {
                format!(
                    "; it would go through {condition}, a condition said with the route and never a hypothesis of its \
                     claim nor a result shown"
                )
            })
            .unwrap_or_default();
        let itself = if read.truth == Truth::Fails {
            format!(
                ". THE RECORD ITSELF DOES NOT HOLD (an objection to it holds, or an accepted decision withdrew it), so \
                 the route may not fail as recorded: {}",
                read.why
            )
        } else if read.truth == Truth::Unknown && self.is_disputed(&route.id)? {
            format!(
                ". An objection to this record stands, so whether the route fails as recorded is disputed: {}",
                read.why
            )
        } else {
            String::new()
        };
        Ok(format!(
            "{toward}{at}{because}{condition}. It records the space ruled out: it supports nothing and refutes nothing, \
             so nothing reads proven, refuted, contested or open because of it{itself}"
        ))
    }

    /// Whether an objection to the record of a failed route stands. Asked of the objections themselves: a claim is
    /// contested only where its own support holds, and such a record never has any.
    fn is_disputed(&self, id: &str) -> Result<bool, ChecksError> {
        let against = Evaluation::new(self).objections(id, DEPTH, &[Condition::default()])?;
        Ok(against.iter().any(|o| o.standing == "stands"))
    }

    /// An objection or a reply, by how it stands against each record it attacks.
    fn as_an_attack(&self, id: &str, kind: &str, read: &Read) -> Result<Said, ChecksError> {
        let why = &read.why;
        if read.truth == Truth::Fails {
            return Ok((
                "answered",
                format!("answered, so it no longer counts: {why}"),
            ));
        }
        let (mut attacks, mut grants) = (Vec::new(), Vec::new());
        for l in self.out_of(id, link::CONTRADICTS)? {
            if concedes(&l) {
                grants.push(l.to);
            } else if is_an_attack(&l) {
                attacks.push((self.standing_among_attacks(id, &l.to)?, l.to));
            }
        }
        if attacks.is_empty() && !grants.is_empty() {
            return Ok((
                "concedes",
                format!(
                    "a reply that grants {} against what it attacks, and moves the argument on",
                    grants.join(", ")
                ),
            ));
        }
        // The heaviest standing it has is the one it reads by.
        for standing in ["conceded", "refutes", "stands", "answered"] {
            let of: Vec<&str> = attacks
                .iter()
                .filter(|(s, _)| *s == standing)
                .map(|(_, target)| target.as_str())
                .collect();
            if !of.is_empty() {
                let reads = match standing {
                    "refutes" if kind == "reply" => "answers",
                    other => other,
                };
                return Ok((reads, format!("{reads} against {}: {why}", of.join(", "))));
            }
        }
        let n = if kind == "objection" { "n" } else { "" };
        Ok(("stated", format!("a{n} {kind} aimed at nothing yet: {why}")))
    }

    /// What a statement of any other kind reads by what became of it, before its kind is asked: superseded, withdrawn,
    /// refuted, contested or claimed.
    fn not_as_its_kind(
        &self,
        id: &str,
        read: &Read,
        proof: Option<&ProofReading>,
    ) -> Result<Option<Said>, ChecksError> {
        if let Some(why) = self.superseded(id)? {
            return Ok(Some(("superseded", why)));
        }
        if let Some(withdrawn) = self.withdrawn_reading(id)? {
            return Ok(Some(("withdrawn", withdrawn.why)));
        }
        if read.truth == Truth::Fails {
            return Ok(Some(("refuted", read.why.clone())));
        }
        // A claim that steps conclude says the rest by its proof.
        if proof.is_some() {
            return Ok(None);
        }
        if read.truth == Truth::Unknown && !read.contested_by.is_empty() {
            return Ok(Some(("contested", read.why.clone())));
        }
        if read.truth != Truth::Holds {
            let parties = self.claimants_of(id, &BTreeSet::new())?;
            if !parties.is_empty() {
                return Ok(Some(("claimed", claimed_said(&parties))));
            }
        }
        Ok(None)
    }

    /// What a statement reads in the words of its kind.
    fn as_its_kind(
        &self,
        of: &graph::Record,
        kind: &str,
        read: &Read,
        proof: Option<&ProofReading>,
    ) -> Result<Said, ChecksError> {
        let id = of.id.as_str();
        let why = &read.why;
        let shown = proof.map(|p| (p.status.as_str(), p.why.clone()));
        Ok(match (kind, shown) {
            ("bridge", _) => (
                "bridge",
                format!(
                    "a bridge: it says a formal statement models a claim of another field, so what rests on it holds \
                     only as far as the modelling is faithful, and an objection to it contests everything that rests on \
                     it; {why}"
                ),
            ),
            ("unstated_premise", _) if says::is_taken_as_given(&of.properties) => (
                "taken_as_given",
                format!(
                    "an unstated premise the argument relies on, made explicit and taken as given: {why}"
                ),
            ),
            ("unstated_premise", Some((status, why))) => (
                status,
                format!("an unstated premise the argument relies on, made explicit: {why}"),
            ),
            ("unstated_premise", None) => (
                "stated",
                format!(
                    "an unstated premise the argument relies on, made explicit; nothing shows it and it is not taken as \
                     given: {why}"
                ),
            ),
            ("method_rule", None) if read.truth == Truth::Holds => (
                "taken_as_given",
                "a rule of method: how the reasoning proceeds, taken as given by choice"
                    .to_string(),
            ),
            ("hypothesis", _) => self.as_a_hypothesis(id)?,
            ("definition" | "axiom", _) => (
                "taken_as_given",
                format!("a {kind}: what the reasoning starts from, a stated foundation"),
            ),
            ("evidence", None) => {
                let reads = if self.pinned_sources(id)?.is_empty() {
                    "evidence_unverified"
                } else {
                    "cited_as_evidence"
                };
                (reads, why.clone())
            }
            (_, Some(shown)) => shown,
            (_, None) if says::is_cited_result(&of.properties) => {
                let reads = if self.pinned_sources(id)?.is_empty() {
                    "cited_unverified"
                } else {
                    "cited"
                };
                (reads, why.clone())
            }
            ("conjecture", None) => (
                "open",
                "a conjecture no step shows and nothing that holds refutes".to_string(),
            ),
            (_, None) => (
                "stated",
                format!("a {kind} no step concludes yet: stated, not shown"),
            ),
        })
    }

    /// A hypothesis is assumed, never stated and not shown: where it is taken up, and what discharges it there.
    fn as_a_hypothesis(&self, id: &str) -> Result<Said, ChecksError> {
        let assumed_in = self.assuming(id)?;
        if assumed_in.is_empty() {
            return Ok((
                "not_assumed",
                concat!(
                    "a hypothesis no step takes up: a step takes it up as an `assumed` premise ",
                    ours!(how_a_hypothesis_is_taken_up),
                    ", and it is never read as a premise that holds"
                )
                .to_string(),
            ));
        }
        let mut discharged_by = Vec::new();
        for step in self.discharging(id)? {
            // One that rests on none of the steps that assume it names it to no effect.
            if self.rests_on_a_step_of(&step, &assumed_in)? {
                discharged_by.push(step);
            }
        }
        let assumed_in = assumed_in.join(", ");
        Ok(if discharged_by.is_empty() {
            (
                "assumed",
                format!(
                    "a hypothesis: assumed in {assumed_in}, and no step discharges it, so what rests on it holds only \
                     under it"
                ),
            )
        } else {
            (
                "discharged",
                format!(
                    "a hypothesis: assumed in {assumed_in} and discharged by {}, so nothing concluded past that step \
                     rests on it",
                    discharged_by.join(", ")
                ),
            )
        })
    }
}
