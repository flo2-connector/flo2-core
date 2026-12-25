//! What a reading says: of a claim ([`Read`]), of a step ([`StepReading`]), of an objection, of a check's conditions,
//! and of the parts of each.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`Read`, `InferenceReading` and the readings it holds,
//! `ObjectionReading`, `CheckConditions`, `StatusPeriod`, `WithdrawnReading`) and `inference_ruling.rs`
//! (`RulingReading`), with their fields and when each is left out of a reply. What one record says as a whole, its
//! statement and its proof among it, is with the readings themselves ([`super::one_record`]). What a what-if reads is not
//! here yet, and no field stands in for it.

use std::collections::BTreeSet;

use super::lines::{Condition, LineConditions};
use super::rules::Truth;

/// What a claim reads: its truth, why, and what it holds under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Read {
    pub truth: Truth,
    pub why: String,
    /// Every minimal line it holds under, lightest first, and never none: the first is the one a reader rests on when
    /// they rest on the least.
    pub lines: Vec<Condition>,
    /// Whether there are more lines than are kept.
    pub lines_capped: bool,
    /// What keeps it from holding, when only a dispute does: the objections that stand and the decisions held open.
    pub contested_by: BTreeSet<String>,
    /// The suppositions it was derived under that read refuted outside the argument.
    pub refuted_under: BTreeSet<String>,
}

impl Read {
    /// A reading that holds under nothing.
    pub(super) fn plain(truth: Truth, why: impl Into<String>) -> Self {
        Self::one(truth, why, Condition::default())
    }

    /// An unknown one.
    pub(super) fn unknown(why: impl Into<String>) -> Self {
        Self::plain(Truth::Unknown, why)
    }

    /// A reading of one line.
    pub(super) fn one(truth: Truth, why: impl Into<String>, line: Condition) -> Self {
        Self::with_lines(truth, why, vec![line], false)
    }

    /// A reading of several.
    pub(super) fn with_lines(
        truth: Truth,
        why: impl Into<String>,
        mut lines: Vec<Condition>,
        lines_capped: bool,
    ) -> Self {
        if lines.is_empty() {
            lines.push(Condition::default());
        }
        Self {
            truth,
            why: why.into(),
            lines,
            lines_capped,
            contested_by: BTreeSet::new(),
            refuted_under: BTreeSet::new(),
        }
    }

    /// This reading, unknown only because `by` stand against it or against what it rests on.
    pub(super) fn contested(mut self, by: BTreeSet<String>) -> Self {
        self.contested_by = by;
        self
    }

    /// This reading, unknown because it was derived under these refuted suppositions.
    pub(super) fn under_refuted(mut self, under: BTreeSet<String>) -> Self {
        self.refuted_under = under;
        self
    }

    /// This reading carried through the bridge `id`: when it holds, every line of it rests on the bridge too.
    pub(super) fn through_bridge(mut self, id: &str) -> Self {
        if self.truth == Truth::Holds {
            for line in &mut self.lines {
                line.bridges.insert(id.to_string());
            }
        }
        self
    }

    /// The lightest line.
    pub(crate) fn lightest(&self) -> &Condition {
        &self.lines[0]
    }

    /// The lines as a reply serves them: none for a claim of one line, which its `assumes` already says.
    pub(crate) fn served_lines(&self) -> Vec<LineConditions> {
        served(&self.lines)
    }
}

/// Several lines as a reply serves them; none when there is one.
pub(super) fn served(lines: &[Condition]) -> Vec<LineConditions> {
    if lines.len() > 1 {
        lines.iter().map(LineConditions::of).collect()
    } else {
        Vec::new()
    }
}

/// One premise as a step read it.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub(crate) struct PremiseReading {
    pub id: String,
    /// Its name; put here by the report on a whole line of reasoning alone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Its type; none when no single record holds the id.
    pub node_type: Option<String>,
    pub truth: Truth,
    pub why: String,
    /// `assumed` when the step takes it up as a hypothesis, which holds inside the argument whatever its own truth.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<&'static str>,
    /// How many times the step uses it, when more than once.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uses: Option<i64>,
    /// `intent`, or `delivery` when its link says so; absent for a premise read as itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reads_as: Option<&'static str>,
}

/// Who confirmed a step, how, and when.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct Confirmation {
    /// `unconfirmed`, `person` or `checker`.
    pub confirmed_how: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmed_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmed_at: Option<String>,
}

/// The record that states a step's rule, read: the step holds only while it does.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct RuleNodeReading {
    pub id: String,
    pub truth: Truth,
    pub why: String,
}

/// A step's case split: it holds only when a record declares its cases exhaustive, and while that record holds.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct CasesReading {
    /// The hypotheses of the cases, each discharged by the step.
    pub cases: Vec<String>,
    pub declared: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exhaustive_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truth: Option<Truth>,
    pub why: String,
}

/// A step's generalization over its variables: it holds only when nothing the step rests on fixes one, and no
/// assumption still open at the step names one.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct GeneralizationReading {
    pub over: Vec<String>,
    pub holds: bool,
    pub fixed_by: Vec<FixedBy>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub named_by_open_assumptions: Vec<FixedBy>,
    /// The open assumptions that do not say which variables they name, so that it cannot be told.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub undeclared_open_assumptions: Vec<String>,
    pub mentioned_by: Vec<String>,
}

/// A record that fixes a variable, or an open assumption that names one.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct FixedBy {
    pub id: String,
    pub fixes: Vec<String>,
}

/// A stated independence of two lines of reasoning, held to their structure.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct IndependenceReading {
    pub step: String,
    /// The step that ends the other line.
    pub of: String,
    pub holds: bool,
    /// The steps both rest on, under no lemma the statement names.
    pub shared_steps: Vec<String>,
    /// The cited results and the evidence both rest on.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub shared_citations: Vec<String>,
    /// The statements both rest on that neither derives.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub shared_premises: Vec<String>,
    /// What both share that leaves them independent: the vocabulary, and what both last steps take up.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub shared_setting: Vec<String>,
    /// The lemmas the statement names that both do rest on.
    pub shares_named: Vec<String>,
    pub except: Vec<String>,
    pub why: String,
}

/// The owner's ruling on a result, in force.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub(crate) struct RulingReading {
    /// The decision that rules.
    pub ruling: String,
    /// The evidence, or the statistical test, it rules on.
    pub result: String,
    pub signed_by: Vec<String>,
    /// What the result goes against, which the ruling refutes.
    pub against: Vec<String>,
    /// The hypotheses it refutes with it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hypotheses: Vec<String>,
    /// The models and principles held on purpose that it holds under.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub given: Vec<String>,
    pub why: String,
}

/// One objection against a claim or a step.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct ObjectionReading {
    pub id: String,
    pub node_type: Option<String>,
    pub truth: Truth,
    pub why: String,
    /// `refutes`, `stands`, `answered` or `conceded`.
    pub standing: &'static str,
    /// What the link says of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence: Option<String>,
    /// What it holds only under, and what it opposes does not: it then contests and never refutes.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub holds_only_under: Vec<String>,
    /// The reply, or the ruling, that grants it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conceded_by: Option<String>,
    /// The reading that reply moves the argument to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moves_to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ruling: Option<RulingReading>,
}

impl ObjectionReading {
    /// Whether it counts against its target as one that holds: it refutes, or somebody grants it.
    pub(super) fn counts_as_holding(&self) -> bool {
        matches!(self.standing, "refutes" | "conceded")
    }
}

/// One status a record held over a period, as a dated fact about it says.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct StatusPeriod {
    pub fact: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub says: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
}

/// A record that held for a period and holds no more.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub(crate) struct WithdrawnReading {
    pub held: String,
    pub fact: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub says: Option<String>,
    pub withdrawn_by: Vec<String>,
    pub why: String,
}

/// What the claims a check was run against read now.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct CheckConditions {
    /// Whether one of them no longer holds outright.
    pub stale: bool,
    pub why: String,
    pub conditions: Vec<ConditionReading>,
}

/// One condition of a check.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub(crate) struct ConditionReading {
    pub id: String,
    /// `holds`, `conditional`, `contested`, `unsupported` or `refuted`.
    pub reads: &'static str,
    pub why: String,
}

/// What the rule of one step gives over its premises, and how the step stands (reflow2's `InferenceReading`).
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct StepReading {
    pub inference: String,
    pub rule: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub k: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_node: Option<RuleNodeReading>,
    /// `entailment` or `derivability`, when it says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub establishes: Option<String>,
    /// `conjunction` or `biconditional`, when its conclusion is made of its premises.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conclusion_form: Option<String>,
    /// `conditional` or `supported`, when it holds and not outright.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holds_as: Option<&'static str>,
    pub conclusion: Option<String>,
    pub verdict: Truth,
    pub holding: usize,
    pub failing: usize,
    pub unknown: usize,
    pub premises: Vec<PremiseReading>,
    /// Why the verdict is not what the rule alone would give, or why the rule cannot be applied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub confirmation: Confirmation,
    /// The assumptions it rests on that no step on the way discharges.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub assumes: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rests_on_unverified: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rests_on_bridges: Vec<String>,
    /// Why it only restates its conclusion, when it does: a flag beside the verdict. Read on the step asked for only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub circular: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rests_on_tests: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub discharges: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cases: Option<CasesReading>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generalization: Option<GeneralizationReading>,
    /// Read on the step asked for only, as the next three are.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub independence: Vec<IndependenceReading>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub status_over_time: Vec<StatusPeriod>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub withdrawn: Option<WithdrawnReading>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claimed_by: Option<String>,
    /// Every line it holds on, when there is more than one.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub holds_under_any_of: Vec<LineConditions>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub lines_capped: bool,
    /// The objections to the step itself, not to a premise or to its conclusion.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub objections: Vec<ObjectionReading>,
    /// `defeated`, `conceded`, `contested` or `answered`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub objected: Option<&'static str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub contested_by: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rests_on_refuted_suppositions: Vec<String>,
    /// Every minimal line, for the readings above it.
    #[serde(skip)]
    pub(super) lines: Vec<Condition>,
}

impl StepReading {
    /// Add why to the note.
    pub(super) fn noting(&mut self, why: String) {
        self.note = Some(match self.note.take() {
            Some(note) => format!("{note}; {why}"),
            None => why,
        });
    }

    /// Serve what the line holds under as the step's own.
    pub(super) fn rests_on(&mut self, line: &Condition) {
        let listed = |set: &BTreeSet<String>| set.iter().cloned().collect();
        self.assumes = listed(&line.assumes);
        self.rests_on_unverified = listed(&line.unverified);
        self.rests_on_bridges = listed(&line.bridges);
        self.rests_on_tests = listed(&line.evidential);
    }

    /// Whether it holds and rests on no open assumption, unverified citation or bridge.
    pub(super) fn holds_outright(&self) -> bool {
        self.verdict == Truth::Holds
            && self.assumes.is_empty()
            && self.rests_on_unverified.is_empty()
            && self.rests_on_bridges.is_empty()
    }
}
