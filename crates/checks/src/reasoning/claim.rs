//! One claim as the report on a line of reasoning reads it: what it says, what it comes to and why, the steps that conclude
//! it, what stands against it, its sources, and what became of it.
//!
//! Every part is the evaluator's own reading of the claim, the one that [`super::one_record`] puts beside a record; nothing
//! is judged here. What is added is what a reader of a whole argument asks and a reader of one record is not told: the
//! claim's truth in the words of a reader, its sources one by one, what it argues for.
//!
//! Drawn from reflow2 0.105.0's `reasoning.rs` (`ClaimReading`, `SupportStep`, `CitedSource`, `claim_reading`,
//! `cited_sources`, `contested_governor`, `reading_role`, `held_reading`, `governed_by_decision`), `inference.rs` (`Grade`,
//! `grade_of`), `equivalence.rs` (`Equivalent`, `equivalents_of`) and `reason_to_exist.rs` (`ArguedEdge`), with their words
//! and their fields. What differs is the second named difference of this unit: a decision, a file or an objection that an
//! accepted decision has withdrawn governs, documents and stands against nothing here.

use std::collections::BTreeSet;

use graph::Properties;
use schema::names::{link, record};

use super::argued::ClaimTruth;
use super::failed_route::FailedRouteReading;
use super::lines::{LineConditions, joined, lines_said};
use super::links::Reasoning;
use super::objections::supports;
use super::proof::ProofStatus;
use super::reading::{
    CheckConditions, ObjectionReading, Read, StatusPeriod, StepReading, WithdrawnReading,
};
use super::reason_to_exist::{ChainVerdict, ReasonToExist};
use super::rules::Truth;
use super::says::{self, text};
use super::statement::StatementReading;
use crate::check::ChecksError;

/// The grade a record carries, as it carries it.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub(crate) struct Grade {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_reliability: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub information_credibility: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reported_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<String>,
}

impl Grade {
    /// None for a record that carries none of the four.
    fn of(properties: &Properties) -> Option<Self> {
        let said = |key: &str| text(properties, key).map(str::to_string);
        let grade = Self {
            source_reliability: said("source_reliability"),
            information_credibility: said("information_credibility"),
            reported_at: said("reported_at"),
            confidence: said("confidence"),
        };
        (grade != Self::default()).then_some(grade)
    }
}

/// A step that concludes the claim.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct SupportStep {
    #[serde(flatten)]
    pub reading: StepReading,
    /// Why its premises support its conclusion, as the step says it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warrant: Option<String>,
    /// The decision that keeps a dispute between rival readings open on purpose and governs this step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dispute: Option<String>,
    /// Whether that decision holds the step as its reading: `held` or `rival`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_reading: Option<&'static str>,
}

/// A file cited for a claim.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct CitedSource {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// Whether a checksum pins the version that was read, somebody read it, and its grade lets it check a citation.
    pub pinned: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub not_read: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grade: Option<Grade>,
    /// Why it pins nothing although it has a checksum.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pins_nothing: Option<String>,
}

/// A statement recorded equivalent to the claim, and how the equivalence stands.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct Equivalent {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// `asserted`, `holds`, `conditional`, `unsupported` or `refuted`.
    pub reads: &'static str,
    pub why: String,
}

/// A link the claim argues for, and what the argument reads.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct ArguedFor {
    pub edge_type: String,
    pub from_id: String,
    pub to_id: String,
    pub reads: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub circular: Option<String>,
}

/// One claim, read whole.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct ClaimReading {
    pub id: String,
    pub node_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Its own words, never cut.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub says: Option<String>,
    pub truth: ClaimTruth,
    pub why: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proof_status: Option<ProofStatus>,
    /// For a decision that steps conclude: its status as its owner set it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acceptance: Option<String>,
    /// And what those steps yield by themselves.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<ChainVerdict>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provenance: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub support: Vec<SupportStep>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub objections: Vec<ObjectionReading>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub objects_to: Vec<String>,
    /// What supports it by a CONTRADICTS that says so: listed, and never counted as support.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub corroborated_by: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<CitedSource>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub taken_as_given: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grade: Option<Grade>,
    /// The cases a principle gives no verdict on.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub silent_on: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub same_formula_as: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement: Option<StatementReading>,
    /// What its lightest line holds under, here and in the four after the lines.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub assumes: Vec<String>,
    /// Every line it holds on, when there is more than one.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub holds_under_any_of: Vec<LineConditions>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub lines_capped: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rests_on_unverified: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rests_on_bridges: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub equivalent_to: Vec<Equivalent>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rests_on_tests: Vec<String>,
    /// What is held on purpose that the evidence supports it under.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub given: Vec<String>,
    /// The decision that keeps the dispute on it, or on the steps that conclude it, open on purpose.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contested_by_design: Option<String>,
    /// What keeps it from holding when only a dispute does.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub contested_by: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_conditions: Option<CheckConditions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason_to_exist: Option<ReasonToExist>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub argues_for: Vec<ArguedFor>,
    /// Who claims it, while nothing here establishes it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub claimed_by: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub status_over_time: Vec<StatusPeriod>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub withdrawn: Option<WithdrawnReading>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub superseded: Option<String>,
    /// What it rests on that the design it was copied from has withdrawn.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rests_on_withdrawn: Vec<String>,
    /// The routes tried toward it that fail; put here by who reads them ([`super::routes`]).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub failed_routes: Vec<FailedRouteReading>,
}

fn listed(set: &BTreeSet<String>) -> Vec<String> {
    set.iter().cloned().collect()
}

impl Reasoning<'_> {
    /// The claim read whole, but for the routes that fail toward it.
    pub(crate) fn claim(&self, id: &str) -> Result<ClaimReading, ChecksError> {
        self.goes_on()?;
        let held = self.held(id)?;
        let nothing = Properties::new();
        let properties = held.as_ref().map_or(&nothing, |r| &r.properties);
        let node_type = held.as_ref().map(|r| r.record_type.clone());
        let node_type = node_type.unwrap_or_default();
        let said = |key: &str| text(properties, key).map(str::to_string);

        let read = self.truth(id)?;
        let proof = self.proof(id, &read)?;
        let line = read.lightest();
        let given = match self.supported_given(&read)? {
            Some(line) if read.truth == Truth::Holds => listed(&line.assumes),
            _ => Vec::new(),
        };
        let truth = match ClaimTruth::of(&read) {
            // The evidence bears it out on a line that otherwise rests only on what is held on purpose.
            ClaimTruth::Conditional if !given.is_empty() => ClaimTruth::Supported,
            truth => truth,
        };
        let claimed_by = match read.truth {
            Truth::Unknown => listed(&self.claimants_of(id, &BTreeSet::new())?),
            _ => Vec::new(),
        };
        let steps = self.concluding(id)?;
        let (mut acceptance, mut chain) = (None, None);
        if node_type == record::DECISION && !steps.is_empty() {
            acceptance = Some(said("status").unwrap_or_else(|| "proposed".to_string()));
            chain = self.chain(id)?.map(|read| ChainVerdict {
                verdict: read.truth,
                why: read.why,
            });
        }
        let support = self.support_of_a_claim(&steps)?;
        let steps_dispute = support.iter().find_map(|s| s.dispute.clone());
        let (objects_to, corroborated_by) = self.contradictions_of(id)?;
        let reason_to_exist = match &held {
            Some(record) => self.reason_to_exist(record)?,
            None => None,
        };
        Ok(ClaimReading {
            id: id.to_string(),
            name: said("name"),
            says: ["statement", "chose", "decision", "description", "summary"]
                .iter()
                .find_map(|key| said(key).filter(|v| !v.trim().is_empty())),
            truth,
            why: self.why_for_a_reader(&read, truth, &given, &claimed_by)?,
            acceptance,
            chain,
            provenance: said("provenance"),
            support,
            objections: self.objections_to(id)?,
            objects_to,
            corroborated_by,
            sources: self.cited_sources(id)?,
            taken_as_given: says::is_taken_as_given(properties),
            grade: Grade::of(properties),
            silent_on: says::list(properties, "silent_on"),
            same_formula_as: said("same_formula_as"),
            statement: self.statement(id, &read, proof.as_ref())?,
            proof_status: proof.map(|p| p.status),
            assumes: listed(&line.assumes),
            holds_under_any_of: read.served_lines(),
            lines_capped: read.lines_capped,
            rests_on_unverified: listed(&line.unverified),
            rests_on_bridges: listed(&line.bridges),
            equivalent_to: self.equivalents_read(id)?,
            rests_on_tests: listed(&line.evidential),
            given,
            contested_by_design: self.contested_governor(id)?.or(steps_dispute),
            contested_by: listed(&read.contested_by),
            check_conditions: self.check_conditions(id)?,
            reason_to_exist,
            argues_for: self.argues_for(id)?,
            claimed_by,
            status_over_time: self.status_over_time(id)?,
            withdrawn: self.withdrawn_reading(id)?,
            superseded: self.superseded(id)?,
            rests_on_withdrawn: self.rests_on_withdrawn(id)?,
            failed_routes: Vec::new(),
            node_type,
        })
    }

    /// Why the claim reads as it does, with what a reader must not miss said first: that it is supported and not proven, or
    /// holds only under something, or that a named party claims it and nobody has shown it.
    fn why_for_a_reader(
        &self,
        read: &Read,
        truth: ClaimTruth,
        given: &[String],
        claimed_by: &[String],
    ) -> Result<String, ChecksError> {
        let line = read.lightest();
        let why = &read.why;
        let why = match truth {
            ClaimTruth::Supported if !given.is_empty() => format!(
                "supported given what is held on purpose, never proven: the evidence under it bears it out on a line that \
                 otherwise rests only on {}, so it holds as far as each of them holds; {why}",
                self.held_said(given)?
            ),
            ClaimTruth::Supported => format!(
                "supported at α, never proven: it holds only through the statistical test(s) {}, which are evidence at \
                 their significance level; {why}",
                joined(&line.evidential)
            ),
            ClaimTruth::Conditional if read.lines.len() > 1 => format!(
                "conditional: it holds on {} lines, under any one of them — {} — and never on its own; {why}",
                read.lines.len(),
                lines_said(&read.lines)
            ),
            ClaimTruth::Conditional if !line.assumes.is_empty() => format!(
                "conditional: it holds only under the assumption(s) {}, which no step on the way to it discharges, never on \
                 its own; {why}",
                joined(&line.assumes)
            ),
            ClaimTruth::Conditional if line.unverified.is_empty() => format!(
                "conditional: it holds only as far as the bridge(s) {} model what they are taken to model, never plainly; \
                 {why}",
                joined(&line.bridges)
            ),
            ClaimTruth::Conditional => format!(
                "conditional: it holds only if the unverified citation(s) {} say what they are recalled to say, never \
                 plainly; {why}",
                joined(&line.unverified)
            ),
            ClaimTruth::Holds | ClaimTruth::Fails | ClaimTruth::Unknown => why.clone(),
        };
        Ok(if claimed_by.is_empty() || !read.contested_by.is_empty() {
            why
        } else {
            format!(
                "claimed by {}, unverified: no line here establishes it; {why}",
                claimed_by.join(" and ")
            )
        })
    }

    fn support_of_a_claim(&self, steps: &[String]) -> Result<Vec<SupportStep>, ChecksError> {
        let mut support = Vec::with_capacity(steps.len());
        for step in steps {
            let Some(reading) = self.step(step)? else {
                continue;
            };
            let dispute = self.contested_governor(step)?;
            let as_reading = match &dispute {
                Some(decision) => self.role_of_a_side(step, decision)?,
                None => None,
            };
            let record = self.get(record::INFERENCE, step)?;
            support.push(SupportStep {
                reading,
                warrant: record.and_then(|r| text(&r.properties, "warrant").map(str::to_string)),
                dispute,
                as_reading,
            });
        }
        Ok(support)
    }

    /// What the record stands against, and what corroborates it, each in order of id.
    fn contradictions_of(&self, id: &str) -> Result<(Vec<String>, Vec<String>), ChecksError> {
        let mut objects_to = Vec::new();
        if !self.is_withdrawn(id)? {
            let out = self.out_of(id, link::CONTRADICTS)?;
            objects_to.extend(out.into_iter().filter(|l| !supports(l)).map(|l| l.to));
        }
        let mut corroborated_by = Vec::new();
        for l in self.into(id, link::CONTRADICTS)? {
            if supports(&l) && !self.is_withdrawn(&l.from)? {
                corroborated_by.push(l.from);
            }
        }
        objects_to.sort();
        corroborated_by.sort();
        Ok((objects_to, corroborated_by))
    }

    /// The files that document the record, in order of id; for a check, every record it names.
    pub(super) fn cited_sources(&self, id: &str) -> Result<Vec<CitedSource>, ChecksError> {
        let mut sources = Vec::new();
        if let Some(check) = self.get(record::VERIFICATION, id)? {
            for kept in self.records_of(&check)? {
                let file = self.get(record::ARTIFACT, &kept.id)?;
                let name = file
                    .as_ref()
                    .and_then(|f| text(&f.properties, "name"))
                    .filter(|name| !name.trim().is_empty());
                sources.push(CitedSource {
                    name: name.map(str::to_string),
                    location: kept.location,
                    pinned: kept.pinned,
                    not_read: false,
                    grade: None,
                    pins_nothing: None,
                    id: kept.id,
                });
            }
            return Ok(sources);
        }
        for l in self.into(id, link::DOCUMENTS)? {
            let Some(file) = self.get(record::ARTIFACT, &l.from)? else {
                continue;
            };
            if self.is_withdrawn(&l.from)? {
                continue;
            }
            let properties = &file.properties;
            let not_read = says::is_not_read(properties);
            let has_a_checksum = text(properties, "checksum").is_some_and(|c| !c.is_empty());
            let pins_nothing = match (has_a_checksum, not_read) {
                (false, _) => None,
                (true, true) => {
                    Some("named, not read: a source nobody read checks nothing".to_string())
                }
                (true, false) => says::too_weakly_graded(properties),
            };
            sources.push(CitedSource {
                name: text(properties, "name").map(str::to_string),
                location: text(properties, "location").map(str::to_string),
                pinned: has_a_checksum && pins_nothing.is_none(),
                not_read,
                grade: Grade::of(properties),
                pins_nothing,
                id: l.from,
            });
        }
        sources.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(sources)
    }

    /// Every statement recorded equivalent to this one, in order of id, with how what shows it reads.
    fn equivalents_read(&self, id: &str) -> Result<Vec<Equivalent>, ChecksError> {
        let mut out = Vec::new();
        for (other, by) in self.equivalent_to(id)? {
            let why = match &by {
                Some(by) => format!("shown by {by}: {}", self.truth(by)?.why),
                None => "recorded equivalent, and the edge names no biconditional that shows it"
                    .to_string(),
            };
            out.push(Equivalent {
                id: other,
                reads: self.equivalence_reads(by.as_deref())?,
                by,
                why,
            });
        }
        out.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(out)
    }

    /// The links that name the claim in `argued_by`, each with what the argument reads.
    fn argues_for(&self, id: &str) -> Result<Vec<ArguedFor>, ChecksError> {
        let mut out = Vec::new();
        for argued in self.links_argued_by(id)? {
            let l = self
                .view
                .link(&argued.link_type, &argued.from, &argued.to)?;
            let Some(argument) = l.map(|l| self.argument_for(&l)).transpose()?.flatten() else {
                continue;
            };
            out.push(ArguedFor {
                edge_type: argued.link_type.clone(),
                from_id: argued.from.clone(),
                to_id: argued.to.clone(),
                reads: argument.reads,
                circular: argument.circular,
            });
        }
        Ok(out)
    }

    /// Whether the record is a decision that keeps its question open on purpose.
    pub(crate) fn is_held_open(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(self
            .get(record::DECISION, id)?
            .is_some_and(|d| text(&d.properties, "status") == Some("contested"))
            && !self.is_withdrawn(id)?)
    }

    /// The first decision in order of id that governs the record and is held open.
    pub(super) fn contested_governor(&self, id: &str) -> Result<Option<String>, ChecksError> {
        let mut found: Option<String> = None;
        for l in self.out_of(id, link::GOVERNED_BY)? {
            if found.as_ref().is_none_or(|f| l.to < *f) && self.is_held_open(&l.to)? {
                found = Some(l.to);
            }
        }
        Ok(found)
    }

    /// How the decision holds the side: `held` when it is the reading it holds, `rival` when another is, and nothing when it
    /// holds none.
    pub(crate) fn role_of_a_side(
        &self,
        side: &str,
        decision: &str,
    ) -> Result<Option<&'static str>, ChecksError> {
        let held = self.held_reading(decision)?;
        Ok(held.map(|held| if held == side { "held" } else { "rival" }))
    }

    /// The side a decision holds as its reading, the first in order of id.
    pub(crate) fn held_reading(&self, decision: &str) -> Result<Option<String>, ChecksError> {
        let mut held = None;
        for l in self.into(decision, link::GOVERNED_BY)? {
            if text(&l.properties, "ruling") == Some("held")
                && held.as_ref().is_none_or(|h| l.from < *h)
                && !self.counts_nowhere(&l.from)?
            {
                held = Some(l.from);
            }
        }
        Ok(held)
    }

    /// What the decision governs, in order of id.
    pub(crate) fn sides_of(&self, decision: &str) -> Result<Vec<String>, ChecksError> {
        let mut sides = BTreeSet::new();
        for l in self.into(decision, link::GOVERNED_BY)? {
            if !self.counts_nowhere(&l.from)? {
                sides.insert(l.from);
            }
        }
        Ok(sides.into_iter().collect())
    }

    /// What the claim rests on that the design it was copied from has withdrawn, in order of id. What lies beneath it is
    /// walked only where the design holds such a premise at all.
    fn rests_on_withdrawn(&self, id: &str) -> Result<Vec<String>, ChecksError> {
        let mirrors = self.withdrawn_at_their_source()?;
        if mirrors.is_empty() {
            return Ok(Vec::new());
        }
        let steps = self.steps()?;
        let beneath = steps.records_beneath(steps.concluding(id));
        let mut found: Vec<String> = beneath
            .into_iter()
            .filter(|b| mirrors.contains(*b))
            .map(str::to_string)
            .collect();
        found.sort();
        Ok(found)
    }
}
