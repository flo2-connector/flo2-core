//! What a step reads: its rule over its premises, what holds it back, what it holds under, and what stands against it.
//!
//! A step whose rule holds is still held back by a case split nothing declares exhaustive, by the record of its rule
//! when that does not hold, by a generalization over a variable something beneath it fixes ([`super::gates`]), and by an
//! objection to the step itself. It holds under what the lightest line of each premise its rule needs holds under,
//! less what it discharges.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`step_record`, `step_reading`, `supported_given_line`), with its
//! words. Nothing differs in what a step reads. It is written in parts, because the whole of it is on the stack once
//! for each level of a chain.

use std::collections::BTreeSet;

use graph::Record;
use schema::names::record;

use super::lines::{Condition, crossed, joined, k_of_n, minimal};
use super::links::{Premise, Reasoning};
use super::memo::Stack;
use super::reading::{Confirmation, ObjectionReading, PremiseReading, Read, StepReading, served};
use super::rules::{DEPTH, ReadsAs, Rule, Truth, combine};
use super::says::{self, text, trimmed};
use super::truth::Evaluation;
use crate::check::ChecksError;

/// What a step's record says that its reading does not show.
pub(super) struct Stated {
    pub(super) rule: Result<Rule, String>,
    pub(super) generalizes_over: Vec<String>,
    pub(super) cases: Vec<String>,
    pub(super) cases_exhaustive: Option<String>,
    pub(super) rule_node: Option<String>,
}

/// One premise as the rule counts it.
struct Weighed {
    truth: Truth,
    lines: Vec<Condition>,
    /// What holds it up, when only a dispute does.
    disputed: BTreeSet<String>,
}

/// What the parts of a step's reading hand on to one another.
#[derive(Default)]
pub(super) struct Work {
    premises: Vec<Weighed>,
    /// The refuted suppositions the step, or a premise of it, was derived under.
    refuted: BTreeSet<String>,
    /// Something of the step's own structure holds it back, which is no dispute.
    pub(super) gated: bool,
    /// What the records beside its premises hold under: the one that declares its cases exhaustive, and its rule's.
    pub(super) beside: Vec<Vec<Condition>>,
    /// Its verdict before the objections to it were counted.
    before: Option<Truth>,
}

impl Stated {
    fn of(step: &Record) -> Self {
        let p = &step.properties;
        let k = p.get("k").and_then(graph::Value::as_i64);
        Self {
            rule: Rule::read(text(p, "rule").unwrap_or("all"), k),
            generalizes_over: says::list(p, "generalizes_over"),
            cases: says::list(p, "cases"),
            cases_exhaustive: trimmed(p, "cases_exhaustive").map(str::to_string),
            rule_node: trimmed(p, "rule_node").map(str::to_string),
        }
    }
}

/// A step's reading before anything of it is worked out: unknown, with what its record says.
fn unread(id: &str, record: Option<&Record>, conclusion: Option<String>) -> Box<StepReading> {
    let none = graph::Properties::new();
    let p = record.map_or(&none, |r| &r.properties);
    let said = |key: &str| text(p, key).map(str::to_string);
    Box::new(StepReading {
        inference: id.to_string(),
        rule: said("rule").unwrap_or_else(|| "all".to_string()),
        k: p.get("k").and_then(graph::Value::as_i64),
        rule_name: said("rule_name"),
        rule_node: None,
        establishes: said("establishes"),
        conclusion_form: said("conclusion_form"),
        holds_as: None,
        conclusion,
        verdict: Truth::Unknown,
        holding: 0,
        failing: 0,
        unknown: 0,
        premises: Vec::new(),
        note: None,
        confirmation: Confirmation {
            confirmed_how: said("confirmed_how").unwrap_or_else(|| "unconfirmed".to_string()),
            confirmed_by: said("confirmed_by"),
            confirmed_at: said("confirmed_at"),
        },
        assumes: Vec::new(),
        rests_on_unverified: Vec::new(),
        rests_on_bridges: Vec::new(),
        circular: None,
        rests_on_tests: Vec::new(),
        discharges: says::list(p, "discharges"),
        cases: None,
        generalization: None,
        independence: Vec::new(),
        status_over_time: Vec::new(),
        withdrawn: None,
        claimed_by: None,
        holds_under_any_of: Vec::new(),
        lines_capped: false,
        objections: Vec::new(),
        objected: None,
        contested_by: Vec::new(),
        rests_on_refuted_suppositions: Vec::new(),
        lines: vec![Condition::default()],
    })
}

impl Evaluation<'_, '_> {
    /// What the step reads.
    pub(super) fn step(&mut self, id: &str, depth: usize) -> Result<Box<StepReading>, ChecksError> {
        self.step_said(id, depth, true)
    }

    /// The same for a reading above it, which asks no words of the objections to it.
    pub(super) fn step_beneath(
        &mut self,
        id: &str,
        depth: usize,
    ) -> Result<Box<StepReading>, ChecksError> {
        self.step_said(id, depth, false)
    }

    fn step_said(
        &mut self,
        id: &str,
        depth: usize,
        said: bool,
    ) -> Result<Box<StepReading>, ChecksError> {
        let record = self.of.get(record::INFERENCE, id)?;
        let mut reading = unread(id, record.as_deref(), self.of.conclusion(id)?);
        let Some(record) = record else {
            reading.note = Some("no Inference holds this id".to_string());
            return Ok(reading);
        };
        let key = self.key(id, Stack::Step);
        if let Some((verdict, why)) = self.says_nothing(id, key, depth)? {
            reading.verdict = verdict;
            reading.note = Some(why);
            return Ok(reading);
        }
        let stated = Stated::of(&record);
        let mut work = Box::<Work>::default();
        self.track.push(key);
        let before = self.begin_a_step(key);
        for premise in self.of.premises(id)? {
            self.weigh(premise, depth, &mut reading, &mut work)?;
        }
        if !work.refuted.is_empty() {
            self.rests_on_a_refuted_one();
        }
        work.count(&stated.rule, &mut reading);
        self.cases_hold(&stated, depth, &mut reading, &mut work)?;
        self.rule_holds(&stated, depth, &mut reading, &mut work)?;
        let union = self.of.lines_of(&stated, &mut reading, &mut work)?;
        self.holds_on_any_of(&work.holding(), needed(&stated.rule));
        if !stated.generalizes_over.is_empty() {
            self.leans_on_its_lines();
        }
        let objections = if self.is_watched() {
            self.against_the_step_in_a_round(id, depth, reading.verdict, &reading.lines)?
        } else {
            self.objections(id, depth, &reading.lines, said)?
        };
        self.track.pop(key);
        work.finish(self.of, &stated.rule, union, objections, &mut reading)?;
        let is_undone = !reading.rests_on_refuted_suppositions.is_empty();
        self.end_a_step(key, before, reading.verdict != Truth::Unknown || is_undone);
        Ok(reading)
    }

    /// The verdict of a step whose premises are not read, and why.
    fn says_nothing(
        &mut self,
        id: &str,
        key: super::memo::Key,
        depth: usize,
    ) -> Result<Option<(Truth, String)>, ChecksError> {
        if self.lost.contains(id) {
            let lost = self.of.when_lost(id)?;
            return Ok(Some((lost.truth, lost.why)));
        }
        if self.track.is_on(key) {
            self.met_the_circle();
            return Ok(Some((
                Truth::Unknown,
                "it rests, through its premises, on its own conclusion: circular reasoning has no verdict"
                    .to_string(),
            )));
        }
        if !self.track.reaches(depth) {
            return Ok(Some((
                Truth::Unknown,
                format!("the chain of steps under it is deeper than {DEPTH}"),
            )));
        }
        Ok(self.of.is_withdrawn(id)?.then(|| {
            (
                Truth::Fails,
                "the step is discontinued by an accepted decision".to_string(),
            )
        }))
    }

    /// Read one premise and count it.
    fn weigh(
        &mut self,
        premise: Premise,
        depth: usize,
        reading: &mut StepReading,
        work: &mut Work,
    ) -> Result<(), ChecksError> {
        let (read, reads_as) = if premise.assumed {
            (self.supposed(&premise.id, depth, work)?, None)
        } else {
            self.premise_read(&premise, reading.conclusion.as_deref(), depth - 1)?
        };
        reading.lines_capped |= read.lines_capped;
        self.holds_under(&read.lines);
        if read.truth != Truth::Holds {
            work.refuted.extend(read.refuted_under);
        }
        work.premises.push(Weighed {
            truth: read.truth,
            lines: read.lines,
            disputed: match read.truth {
                Truth::Unknown => read.contested_by,
                _ => BTreeSet::new(),
            },
        });
        reading.premises.push(PremiseReading {
            node_type: self.of.type_of(&premise.id)?,
            id: premise.id,
            name: None,
            truth: read.truth,
            why: read.why,
            role: premise.assumed.then_some("assumed"),
            uses: premise.uses,
            reads_as: reads_as.and_then(ReadsAs::served),
        });
        Ok(())
    }

    /// An assumed premise: held inside the argument whatever its own truth, and carried until a step discharges it.
    /// One that no step discharges and that reads refuted outside is no live support for what is derived under it.
    fn supposed(&mut self, id: &str, depth: usize, work: &mut Work) -> Result<Read, ChecksError> {
        if !self.of.is_discharged_somewhere(id)? && self.supposition_fails(id, depth - 1)? {
            work.refuted.insert(id.to_string());
            return Ok(Read::unknown(
                "assumed, but the supposition reads refuted outside the argument: what is derived under it rests on \
                 a refuted supposition",
            ));
        }
        Ok(Read::one(
            Truth::Holds,
            "assumed: taken up by this step for the sake of argument, and held inside it whatever its own truth",
            Condition::assuming(id),
        ))
    }

    /// An ordinary premise as the step that concludes `conclusion` reads it, and what it is read as.
    fn premise_read(
        &mut self,
        premise: &Premise,
        conclusion: Option<&str>,
        depth: usize,
    ) -> Result<(Read, Option<ReadsAs>), ChecksError> {
        let id = premise.id.as_str();
        // A reductio rests on "a contradiction follows", never on "a contradiction is true".
        let is_falsum = self
            .of
            .held(id)?
            .is_some_and(|r| says::is_falsum(&r.properties));
        let reads_as = self
            .of
            .reads_as(id, premise.reads_as.as_deref(), conclusion)?;
        let read = if is_falsum {
            self.derivation(id, depth)?
        } else if reads_as == Some(ReadsAs::Intent) {
            self.intent(id, conclusion, depth)?
        } else {
            self.truth(id, depth)?
        };
        Ok((read, reads_as))
    }
}

/// How many of the premises that hold a step of this rule needs, where any will do; every one where not.
fn needed(rule: &Result<Rule, String>) -> usize {
    match rule {
        Ok(Rule::Any) => 1,
        Ok(Rule::KOfN(k)) => usize::try_from(*k).unwrap_or(0),
        _ => usize::MAX,
    }
}

impl Work {
    /// The lines of each premise that holds.
    fn holding(&self) -> Vec<&Vec<Condition>> {
        let holding = self.premises.iter().filter(|p| p.truth == Truth::Holds);
        holding.map(|p| &p.lines).collect()
    }

    fn values(&self) -> Vec<Truth> {
        self.premises.iter().map(|p| p.truth).collect()
    }

    /// The rule over the premises.
    fn count(&self, rule: &Result<Rule, String>, reading: &mut StepReading) {
        let values = self.values();
        let of = |truth: Truth| values.iter().filter(|v| **v == truth).count();
        reading.holding = of(Truth::Holds);
        reading.failing = of(Truth::Fails);
        reading.unknown = of(Truth::Unknown);
        match rule.clone().and_then(|rule| combine(rule, &values)) {
            Ok(verdict) => reading.verdict = verdict,
            Err(why) => reading.note = Some(why),
        }
    }

    /// Whether the rule would hold were every dispute under the step settled its way: it is then a contested route,
    /// and not an unsupported one.
    fn would_hold(&self, rule: &Result<Rule, String>) -> bool {
        let settled: Vec<Truth> = self
            .premises
            .iter()
            .map(|p| {
                if p.disputed.is_empty() {
                    p.truth
                } else {
                    Truth::Holds
                }
            })
            .collect();
        rule.clone().and_then(|rule| combine(rule, &settled)) == Ok(Truth::Holds)
    }

    /// Count the objections to the step itself, and say how it stands in the end.
    fn finish(
        &self,
        of: &Reasoning<'_>,
        rule: &Result<Rule, String>,
        union: Condition,
        objections: Vec<ObjectionReading>,
        reading: &mut StepReading,
    ) -> Result<(), ChecksError> {
        if !objections.is_empty() {
            objected(reading, objections);
        }
        if reading.verdict != Truth::Holds && !self.refuted.is_empty() {
            reading.noting(format!(
                "it rests on the refuted supposition(s) {}: held inside the argument, but refuted outside it, so \
                 what it concludes is no live conditional support",
                joined(&self.refuted)
            ));
            reading.rests_on_refuted_suppositions = self.refuted.iter().cloned().collect();
        }
        if reading.verdict == Truth::Unknown && !self.gated {
            reading.contested_by = self.contested_by(rule, reading);
        }
        if reading.verdict == Truth::Holds {
            reading.rests_on(&reading.lines[0].clone());
            reading.holds_under_any_of = served(&reading.lines);
            reading.holds_as = of.holds_as(&reading.lines)?;
        } else {
            // One that does not hold reads what every premise of it rests on.
            reading.rests_on(&union);
            reading.lines = vec![union];
            reading.lines_capped = false;
        }
        Ok(())
    }

    /// The disputes that hold the step up, when nothing else does: the objections that stand against it, and those
    /// under its premises.
    fn contested_by(&self, rule: &Result<Rule, String>, reading: &StepReading) -> Vec<String> {
        let contested = reading.objected == Some("contested");
        let unsettled = self.before == Some(Truth::Unknown);
        let premises_hold_up =
            self.before == Some(Truth::Holds) || (unsettled && self.would_hold(rule));
        if !premises_hold_up || !(contested || unsettled) {
            return Vec::new();
        }
        let mut by = BTreeSet::new();
        if contested {
            let standing = reading.objections.iter().filter(|o| o.standing == "stands");
            by.extend(standing.map(|o| o.id.clone()));
        }
        if unsettled {
            by.extend(self.premises.iter().flat_map(|p| p.disputed.clone()));
        }
        by.into_iter().collect()
    }
}

impl Reasoning<'_> {
    /// What a premise is read as by a step that concludes `conclusion`; none when it reads as itself.
    pub(super) fn reads_as(
        &self,
        premise: &str,
        mark: Option<&str>,
        conclusion: Option<&str>,
    ) -> Result<Option<ReadsAs>, ChecksError> {
        if !self.says_what_is_wanted(premise)? {
            return Ok(None);
        }
        let concludes_a_decision = match conclusion {
            Some(id) => self.type_of(id)?.as_deref() == Some(record::DECISION),
            None => false,
        };
        Ok(Some(ReadsAs::of(mark, concludes_a_decision)))
    }

    /// The lines the step holds on, put on its reading, with its generalization checked against the lightest; and what
    /// every premise of it rests on together, which it reads when it does not hold.
    fn lines_of(
        &self,
        stated: &Stated,
        reading: &mut StepReading,
        work: &mut Work,
    ) -> Result<Condition, ChecksError> {
        let premises = &work.premises;
        // The cases of a case split are discharged by it, as `discharges` would.
        let discharge = |line: &mut Condition| {
            for id in reading.discharges.iter().chain(&stated.cases) {
                line.assumes.remove(id);
            }
        };
        let first_lines = premises.iter().map(|p| &p.lines).chain(&work.beside);
        let mut union = first_lines.fold(Condition::default(), |all, lines| all.and(&lines[0]));
        discharge(&mut union);
        let mut capped = false;
        let mut lines = if reading.verdict == Truth::Holds {
            let holding: Vec<&Vec<Condition>> = premises
                .iter()
                .filter(|p| p.truth == Truth::Holds)
                .map(|p| &p.lines)
                .collect();
            let (mut lines, more) = match stated.rule {
                Ok(Rule::Any) => minimal(holding.into_iter().flatten().cloned().collect()),
                Ok(Rule::KOfN(k)) => k_of_n(&holding, k),
                _ => crossed(&holding),
            };
            capped |= more;
            for beside in &work.beside {
                let (with, more) = crossed(&[&lines, beside]);
                capped |= more;
                lines = with;
            }
            lines
        } else {
            vec![union.clone()]
        };
        lines.iter_mut().for_each(discharge);
        let (lines, more) = minimal(lines);
        reading.lines_capped |= capped || more;
        if !stated.generalizes_over.is_empty() {
            self.generalizes(&stated.generalizes_over, &lines[0].assumes, reading, work)?;
        }
        reading.lines = lines;
        work.before = Some(reading.verdict);
        Ok(union)
    }

    /// How something that holds on these lines holds, when not outright: `conditional` on an assumption, a citation or
    /// a bridge, or `supported` by evidence, given at most what is held on purpose.
    fn holds_as(&self, lines: &[Condition]) -> Result<Option<&'static str>, ChecksError> {
        if !lines[0].is_conditional() {
            return Ok((!lines[0].evidential.is_empty()).then_some("supported"));
        }
        for line in lines {
            if self.is_supported_given(line)? {
                return Ok(Some("supported"));
            }
        }
        Ok(Some("conditional"))
    }

    /// Whether the line rests on evidence, and otherwise only on what is held on purpose: a model or a principle.
    pub(super) fn is_supported_given(&self, line: &Condition) -> Result<bool, ChecksError> {
        if line.evidential.is_empty()
            || line.assumes.is_empty()
            || !line.unverified.is_empty()
            || !line.bridges.is_empty()
        {
            return Ok(false);
        }
        for id in &line.assumes {
            if !self.is_held_on_purpose(id)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

/// Count the objections to a step itself: its warrant or its rule, not a premise and not its conclusion.
fn objected(reading: &mut StepReading, objections: Vec<ObjectionReading>) {
    let of = |standing: &str| -> Vec<&ObjectionReading> {
        objections
            .iter()
            .filter(|o| o.standing == standing)
            .collect()
    };
    let ids = |of: Vec<&ObjectionReading>| -> String {
        let ids: Vec<&str> = of.iter().map(|o| o.id.as_str()).collect();
        ids.join(", ")
    };
    let conceded: Vec<String> = of("conceded")
        .into_iter()
        .map(|o| {
            let moves = o.moves_to.as_deref();
            format!(
                "{} grants {} against it{}",
                o.conceded_by.as_deref().unwrap_or(""),
                o.id,
                moves
                    .map(|m| format!(" and moves the argument to {m}"))
                    .unwrap_or_default()
            )
        })
        .collect();
    let (word, why) = if !conceded.is_empty() {
        reading.verdict = Truth::Fails;
        (
            "conceded",
            format!(
                "conceded: {}; this reading supports nothing, and the argument is meant as the one it moves to",
                conceded.join("; ")
            ),
        )
    } else if !of("refutes").is_empty() {
        reading.verdict = Truth::Fails;
        (
            "defeated",
            format!(
                "defeated by {}, which holds: an objection to this step itself (its warrant or rule), not to a \
                 premise or the conclusion, and nothing answers it, so the step supports nothing; its conclusion is \
                 left unsupported by it, never refuted",
                ids(of("refutes"))
            ),
        )
    } else if !of("stands").is_empty() {
        if reading.verdict == Truth::Holds {
            reading.verdict = Truth::Unknown;
        }
        (
            "contested",
            format!(
                "contested: {} stand(s) against this step itself (its warrant or rule), neither established nor \
                 answered, so it supports its conclusion only once that is settled",
                ids(of("stands"))
            ),
        )
    } else {
        ("answered", String::new())
    };
    reading.objected = Some(word);
    if word != "answered" {
        reading.noting(why);
    }
    reading.objections = objections;
}
