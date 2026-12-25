//! What the claims of a line of reasoning come to together: the lists of `reasoning_report`, each of every claim the read went
//! through.
//!
//! Drawn from reflow2 0.105.0's `reasoning.rs` (`reasoning_report_walking`, `StillContested`, `StepObjected`, `HeldOpen`,
//! `Position`, `Unsupported`, `EvidenceItem`, `FormulaOccurrences`), in its order and with its words.

use super::{BTreeMap, BTreeSet, ChecksError, ClaimReading, Reasoning, Serialize};
use crate::reasoning::argued::ClaimTruth;
use crate::reasoning::assumptions::Assumption;
use crate::reasoning::circular::Circular;
use crate::reasoning::claim::Grade;
use crate::reasoning::lines::LineConditions;
use crate::reasoning::prediction_order::OrderReading;
use crate::reasoning::proof::ProofStatus;
use crate::reasoning::reading::{IndependenceReading, PremiseReading, RulingReading};
use crate::reasoning::routes::{FAILED_ROUTE, FailedRoutesRead};
use crate::reasoning::rules::Truth;
use schema::names::record;

/// A claim something stands against, neither established nor answered, that nobody keeps open on purpose.
#[derive(Debug, Clone, Serialize)]
struct StillContested {
    claim: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    /// The steps that conclude it.
    for_it: Vec<String>,
    against: Vec<String>,
}

/// A step that an objection aimed at it defeats, contests, or is granted against.
#[derive(Debug, Clone, Serialize)]
struct StepObjected {
    step: String,
    conclusion: String,
    /// `defeated`, `contested` or `conceded`.
    reads: &'static str,
    against: Vec<String>,
}

/// A dispute kept open on purpose, and its sides.
#[derive(Debug, Clone, Serialize)]
struct HeldOpen {
    decision: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    sides: Vec<String>,
    /// The side the decision holds as its reading, when it holds one.
    #[serde(skip_serializing_if = "Option::is_none")]
    held_reading: Option<String>,
}

/// One side of the decision asked about, with what it rests on.
#[derive(Debug, Clone, Serialize)]
struct Position {
    id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    truth: ClaimTruth,
    #[serde(skip_serializing_if = "Option::is_none")]
    proof_status: Option<ProofStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    as_reading: Option<&'static str>,
    rests_on: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    assumes: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    holds_under_any_of: Vec<LineConditions>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    contested_by: Vec<String>,
}

/// A claim that nothing supports.
#[derive(Debug, Clone, Serialize)]
struct Unsupported {
    id: String,
    node_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    why: String,
}

/// A report cited as evidence, a judgement, or another record that carries a grade.
#[derive(Debug, Clone, Serialize)]
struct Evidence {
    id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reads: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    grade: Option<Grade>,
}

/// One formula and the statements read that are occurrences of it.
#[derive(Debug, Clone, Serialize)]
struct Formula {
    formula: String,
    /// The formula's own record first, when it was read.
    occurrences: Vec<String>,
}

/// The lists, under the names the reply serves them by.
#[derive(Debug, Clone, Serialize)]
pub(super) struct Lists {
    /// The premises no step concludes.
    rests_on: Vec<String>,
    /// Under one claim: the premises of what stands against it, and of nothing that supports it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    against_rests_on: Vec<String>,
    uncited_premises: Vec<String>,
    stated_foundations: Vec<String>,
    /// Premises a step takes as their owner's intent, which their owner accepted.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    held_on_the_owners_word: Vec<String>,
    /// And those nobody accepted yet.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    awaiting_the_owners_word: Vec<String>,
    still_contested: Vec<StillContested>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    refuted_by_ruling: Vec<RulingReading>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    steps_objected: Vec<StepObjected>,
    contested_by_design: Vec<HeldOpen>,
    /// The sides of the decision asked about.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    positions: Vec<Position>,
    unsupported: Vec<Unsupported>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    assumptions: Vec<Assumption>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    independence: Vec<IndependenceReading>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    generalizations_not_holding: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    evidence: Vec<Evidence>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    formulas: Vec<Formula>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    bridges: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    circular_steps: Vec<Circular>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    prediction_order: Vec<OrderReading>,
    #[serde(skip_serializing_if = "Option::is_none")]
    failed_routes: Option<FailedRoutesRead>,
}

fn is_a_bridge(claim: &ClaimReading) -> bool {
    claim.statement.as_ref().is_some_and(|s| s.kind == "bridge")
}

fn ids_of_steps(claim: &ClaimReading) -> impl Iterator<Item = &String> {
    claim.support.iter().map(|s| &s.reading.inference)
}

/// The lists of everything these claims are. A premise that is an assumption has its reason led by how that one reads.
pub(super) fn of(
    reasoning: &Reasoning<'_>,
    asked: Option<&str>,
    claims: &mut [ClaimReading],
    failed_routes: Option<FailedRoutesRead>,
) -> Result<Lists, ChecksError> {
    let steps: BTreeSet<String> = claims.iter().flat_map(ids_of_steps).cloned().collect();
    let assumptions = reasoning.assumed_in(&steps)?;
    lead_with_how_it_is_assumed(claims, &assumptions);
    let claims = &*claims;
    let rests = Rests::of(reasoning, asked, claims)?;
    // What counts nowhere is in no list but what the reasoning rests on.
    let mut counted: Vec<&ClaimReading> = Vec::with_capacity(claims.len());
    for claim in claims {
        if !reasoning.counts_nowhere(&claim.id)? {
            counted.push(claim);
        }
    }
    let by_id: BTreeMap<&str, &ClaimReading> =
        counted.iter().map(|c| (c.id.as_str(), *c)).collect();
    // A premise the walk did not come to is not read here, and nothing is said of it.
    let premises_that = |is: &dyn Fn(&ClaimReading) -> bool| -> Vec<String> {
        let mut found = rests.on.clone();
        found.retain(|id| by_id.get(id.as_str()).is_some_and(|c| is(c)));
        found.into_iter().collect()
    };
    let mut held_on_the_owners_word = Vec::new();
    let mut awaiting_the_owners_word = Vec::new();
    for (id, held) in &rests.as_intent {
        if reasoning.counts_nowhere(id)? {
            continue;
        }
        match held {
            true => held_on_the_owners_word.push(id.clone()),
            false => awaiting_the_owners_word.push(id.clone()),
        }
    }
    let mut generalizations_not_holding = BTreeSet::new();
    let mut circular_steps = BTreeMap::new();
    for step in claims.iter().flat_map(|c| &c.support) {
        let id = &step.reading.inference;
        if step
            .reading
            .generalization
            .as_ref()
            .is_some_and(|g| !g.holds)
        {
            generalizations_not_holding.insert(id.clone());
        }
        if step.reading.circular.is_some()
            && let Some(circular) = reasoning.circular(id)?
        {
            circular_steps.insert(id.clone(), circular);
        }
    }
    let independence = claims.iter().flat_map(|c| &c.support);
    Ok(Lists {
        against_rests_on: rests.against.difference(&rests.on).cloned().collect(),
        uncited_premises: premises_that(&|c| {
            !rests.is_only_intent(&c.id)
                && c.node_type != record::ARTIFACT
                && c.sources.iter().all(|s| s.not_read)
                && !c.taken_as_given
                && !is_a_bridge(c)
        }),
        stated_foundations: premises_that(&|c| c.taken_as_given && !is_a_bridge(c)),
        bridges: premises_that(&is_a_bridge),
        held_on_the_owners_word,
        awaiting_the_owners_word,
        still_contested: still_contested(reasoning, &counted)?,
        refuted_by_ruling: rulings(claims),
        steps_objected: claims.iter().flat_map(steps_objected).collect(),
        contested_by_design: held_open(reasoning, &counted)?,
        positions: positions(reasoning, asked, claims)?,
        unsupported: unsupported(reasoning, &counted, &assumptions, &rests)?,
        independence: independence
            .flat_map(|s| s.reading.independence.iter().cloned())
            .collect(),
        generalizations_not_holding: generalizations_not_holding.into_iter().collect(),
        evidence: counted.iter().filter_map(|c| evidence(c)).collect(),
        formulas: formulas(&counted),
        circular_steps: circular_steps.into_values().collect(),
        prediction_order: reasoning
            .prediction_order(&steps, claims.iter().map(|c| c.id.as_str()))?,
        rests_on: rests.on.into_iter().collect(),
        assumptions,
        failed_routes,
    })
}

fn lead_with_how_it_is_assumed(claims: &mut [ClaimReading], assumptions: &[Assumption]) {
    let reads: BTreeMap<&str, &str> = assumptions
        .iter()
        .map(|a| (a.id.as_str(), a.reads.as_str()))
        .collect();
    let steps = claims.iter_mut().flat_map(|c| &mut c.support);
    for premise in steps.flat_map(|s| &mut s.reading.premises) {
        if premise.role == Some("assumed")
            && let Some(reads) = reads.get(premise.id.as_str())
        {
            premise.why = format!("{reads}; {}", premise.why);
        }
    }
}

/// What the steps read rest on that no step concludes.
#[derive(Default)]
struct Rests {
    /// Premises of the reasoning, or under one claim of its own support.
    on: BTreeSet<String>,
    /// Under one claim, premises of what stands against it.
    against: BTreeSet<String>,
    /// Those a step takes as their owner's intent, and whether one that does finds it accepted.
    as_intent: BTreeMap<String, bool>,
    /// Those a step takes as anything else.
    as_themselves: BTreeSet<String>,
}

impl Rests {
    fn of(
        reasoning: &Reasoning<'_>,
        asked: Option<&str>,
        claims: &[ClaimReading],
    ) -> Result<Self, ChecksError> {
        let own_support = asked.map(|id| reasoning.own_support(id)).transpose()?;
        let mut rests = Self::default();
        for claim in claims {
            let supports = own_support.as_ref().is_none_or(|o| o.contains(&claim.id));
            for premise in claim.support.iter().flat_map(|s| &s.reading.premises) {
                // What is assumed is listed as that, and a step taken up is a claim itself.
                if premise.role == Some("assumed")
                    || premise.node_type.as_deref() == Some(record::INFERENCE)
                    || reasoning.is_concluded(&premise.id)?
                {
                    continue;
                }
                if supports {
                    rests.take_up(premise);
                } else {
                    rests.against.insert(premise.id.clone());
                }
            }
        }
        Ok(rests)
    }

    fn take_up(&mut self, premise: &PremiseReading) {
        self.on.insert(premise.id.clone());
        if premise.reads_as == Some("intent") {
            let accepted = self.as_intent.entry(premise.id.clone()).or_default();
            *accepted |= premise.truth == Truth::Holds;
        } else {
            self.as_themselves.insert(premise.id.clone());
        }
    }

    /// Whether every step that takes it up takes it as its owner's intent.
    fn is_only_intent(&self, id: &str) -> bool {
        self.as_intent.contains_key(id) && !self.as_themselves.contains(id)
    }

    /// Whether it is held on its owner's word and on nothing else.
    fn is_held_as_intent(&self, id: &str) -> bool {
        self.is_only_intent(id) && self.as_intent.get(id) == Some(&true)
    }
}

/// A claim an objection stands against, or whose every line a dispute holds up.
fn still_contested(
    reasoning: &Reasoning<'_>,
    claims: &[&ClaimReading],
) -> Result<Vec<StillContested>, ChecksError> {
    let mut found = Vec::new();
    for claim in claims {
        let objections = claim.objections.iter();
        let mut against: Vec<String> = objections
            .filter(|o| o.standing == "stands")
            .map(|o| o.id.clone())
            .collect();
        if against.is_empty() && claim.truth == ClaimTruth::Unknown {
            for id in &claim.contested_by {
                if !reasoning.is_held_open(id)? {
                    against.push(id.clone());
                }
            }
        }
        if !against.is_empty() && claim.contested_by_design.is_none() {
            found.push(StillContested {
                claim: claim.id.clone(),
                name: claim.name.clone(),
                for_it: ids_of_steps(claim).cloned().collect(),
                against,
            });
        }
    }
    Ok(found)
}

/// Each ruling in force on a result that stands against one of the claims, once, in order.
fn rulings(claims: &[ClaimReading]) -> Vec<RulingReading> {
    let objections = claims.iter().flat_map(|c| &c.objections);
    let mut found: Vec<RulingReading> = Vec::new();
    for ruling in objections.filter_map(|o| o.ruling.as_ref()) {
        if !found
            .iter()
            .any(|r| r.ruling == ruling.ruling && r.result == ruling.result)
        {
            found.push(ruling.clone());
        }
    }
    found.sort_by(|a, b| (&a.ruling, &a.result).cmp(&(&b.ruling, &b.result)));
    found
}

fn steps_objected(claim: &ClaimReading) -> impl Iterator<Item = StepObjected> {
    claim.support.iter().filter_map(|step| {
        let reads = step.reading.objected.filter(|o| *o != "answered")?;
        let against = step.reading.objections.iter();
        Some(StepObjected {
            step: step.reading.inference.clone(),
            conclusion: claim.id.clone(),
            reads,
            against: against
                .filter(|o| o.standing != "answered")
                .map(|o| o.id.clone())
                .collect(),
        })
    })
}

fn held_open(
    reasoning: &Reasoning<'_>,
    claims: &[&ClaimReading],
) -> Result<Vec<HeldOpen>, ChecksError> {
    let mut found = Vec::new();
    for claim in claims {
        if reasoning.is_held_open(&claim.id)? {
            found.push(HeldOpen {
                decision: claim.id.clone(),
                name: claim.name.clone(),
                sides: reasoning.sides_of(&claim.id)?,
                held_reading: reasoning.held_reading(&claim.id)?,
            });
        }
    }
    Ok(found)
}

/// The sides of the decision asked about, each with what it rests on; none for any other claim.
fn positions(
    reasoning: &Reasoning<'_>,
    asked: Option<&str>,
    claims: &[ClaimReading],
) -> Result<Vec<Position>, ChecksError> {
    let decision = claims.first().filter(|c| {
        // The walk begins at the claim asked about.
        asked == Some(c.id.as_str()) && c.node_type == record::DECISION
    });
    let Some(decision) = decision else {
        return Ok(Vec::new());
    };
    let mut positions = Vec::new();
    for side in reasoning.sides_of(&decision.id)? {
        let claim = match claims.iter().find(|c| c.id == side) {
            Some(claim) => claim.clone(),
            None => reasoning.claim(&side)?,
        };
        positions.push(Position {
            as_reading: reasoning.role_of_a_side(&side, &decision.id)?,
            rests_on: reasoning.grounds_of(&side)?,
            id: side,
            name: claim.name,
            truth: claim.truth,
            proof_status: claim.proof_status,
            assumes: claim.assumes,
            holds_under_any_of: claim.holds_under_any_of,
            contested_by: claim.contested_by,
        });
    }
    Ok(positions)
}

/// The claims that are unknown, that no step concludes and that cite nothing, but for those that say why they need not be
/// shown: a dispute held open, a supposition that was discharged, a route that fails, a need whose reason stands or whose
/// owner's word is all that is asked of it, and what the reasoning starts from.
fn unsupported(
    reasoning: &Reasoning<'_>,
    claims: &[&ClaimReading],
    assumptions: &[Assumption],
    rests: &Rests,
) -> Result<Vec<Unsupported>, ChecksError> {
    let mut only_discharged = BTreeSet::new();
    for assumption in assumptions {
        if !assumption.discharged_by.is_empty() && !reasoning.is_relied_on(&assumption.id)? {
            only_discharged.insert(assumption.id.as_str());
        }
    }
    let mut found = Vec::new();
    for claim in claims {
        let is_a_route = claim
            .statement
            .as_ref()
            .is_some_and(|s| s.kind == FAILED_ROUTE);
        let has_a_reason = claim
            .reason_to_exist
            .as_ref()
            .is_some_and(|r| r.reads == "stands");
        if claim.truth != ClaimTruth::Unknown
            || !claim.support.is_empty()
            || !claim.sources.is_empty()
            || claim.node_type == record::ARTIFACT
            || claim.taken_as_given
            || is_a_route
            || has_a_reason
            || only_discharged.contains(claim.id.as_str())
            || rests.is_held_as_intent(&claim.id)
            || reasoning.is_held_open(&claim.id)?
        {
            continue;
        }
        found.push(Unsupported {
            id: claim.id.clone(),
            node_type: claim.node_type.clone(),
            name: claim.name.clone(),
            why: format!(
                "no step concludes it, no source is cited for it, and on its own it is unknown: {}",
                claim.why
            ),
        });
    }
    Ok(found)
}

fn evidence(claim: &ClaimReading) -> Option<Evidence> {
    let statement = claim.statement.as_ref();
    let is_weighed = statement.is_some_and(|s| matches!(s.kind.as_str(), "evidence" | "judgement"));
    (claim.grade.is_some() || is_weighed).then(|| Evidence {
        id: claim.id.clone(),
        name: claim.name.clone(),
        kind: statement.map(|s| s.kind.clone()),
        reads: statement.map(|s| s.reads),
        grade: claim.grade.clone(),
    })
}

fn formulas(claims: &[&ClaimReading]) -> Vec<Formula> {
    let mut grouped: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for claim in claims {
        if let Some(formula) = &claim.same_formula_as {
            grouped.entry(formula).or_default().insert(&claim.id);
        }
    }
    let of = |(formula, mut others): (&str, BTreeSet<&str>)| {
        others.remove(formula);
        let own = claims.iter().any(|c| c.id == formula).then_some(formula);
        Formula {
            formula: formula.to_string(),
            occurrences: own.into_iter().chain(others).map(str::to_string).collect(),
        }
    };
    grouped.into_iter().map(of).collect()
}
