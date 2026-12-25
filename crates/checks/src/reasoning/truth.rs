//! What a claim reads: its own reading, and then what stands against it.
//!
//! A claim lost to a change is unsupported, never false. One that is withdrawn, or that another takes the place of,
//! feeds no chain. Else it reads by its own type ([`super::own`]) or, read as its owner's intent, by its acceptance
//! ([`super::intent`]); an objection that holds inside what the claim holds under refutes it, one that is neither
//! established nor answered contests it. A claim met again while it is being read has no verdict.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`Eval`, `truth_full`, `truth_uncached`, `intent_full`, `node_reading`,
//! `lost_truth`), with its words, but where they call the program by its name: that is flo2-core here. What differs is
//! said in [`super::memo`], and in how delivery is read inside an evaluation ([`Evaluation::delivery`]).

use std::collections::BTreeSet;
use std::sync::Arc;

use graph::Record;
use schema::names::record;

use super::lines::joined;
use super::links::Reasoning;
use super::memo::{Key, Stack, Tables, Tracker};
use super::reading::{Read, StepReading};
use super::rounds::{Round, as_a_read, as_a_standing};
use super::rules::{DEPTH, Truth};
use crate::check::ChecksError;
use crate::gaps::delivery::{AsksSteps, Standing};

/// One question worked out: what is counted as lost, what is being read, and what was read on the way.
pub(super) struct Evaluation<'r, 'a> {
    pub(super) of: &'r Reasoning<'a>,
    pub(super) lost: &'r BTreeSet<String>,
    pub(super) track: Tracker,
    /// What it is at when it does not walk ([`super::rounds`]).
    pub(super) round: Option<Round>,
    /// How many objections, each to what the one before is read for, lead to what is being read.
    pub(super) objections_deep: usize,
}

/// Nothing counted as lost.
static NOTHING: BTreeSet<String> = BTreeSet::new();

impl<'r, 'a> Evaluation<'r, 'a> {
    /// A question of the design as it stands.
    pub(super) fn new(of: &'r Reasoning<'a>) -> Self {
        Self::losing(of, &NOTHING)
    }

    /// A question of the design with these records counted as no longer holding.
    pub(super) fn losing(of: &'r Reasoning<'a>, lost: &'r BTreeSet<String>) -> Self {
        Self::with(of, lost, of.tables(lost))
    }

    /// The same, with what these tables keep of others.
    pub(super) fn with(
        of: &'r Reasoning<'a>,
        lost: &'r BTreeSet<String>,
        tables: Arc<Tables>,
    ) -> Self {
        #[cfg_attr(not(test), expect(unused_mut, reason = "the tests alone set it"))]
        let mut track = Tracker::new(tables);
        #[cfg(test)]
        {
            track.forgets = of.walks_first.is_none();
        }
        Self {
            of,
            lost,
            track,
            round: None,
            objections_deep: 0,
        }
    }

    pub(super) fn key(&self, id: &str, stack: Stack) -> Key {
        self.of.known.key(id, stack)
    }

    /// What the claim reads.
    pub(super) fn truth(&mut self, id: &str, depth: usize) -> Result<Read, ChecksError> {
        if self.lost.contains(id) {
            return self.of.when_lost(id);
        }
        let key = self.key(id, Stack::Claim);
        if self.round.is_some() {
            return match self.answer_in_a_round(key, id, depth) {
                Some(read) => Ok(read),
                None => self.ask_outside(key, depth, |e| e.truth(id, depth), Read::clone),
            };
        }
        if self.track.is_on(key) {
            return Ok(Read::unknown(
                "it comes back to itself, through its support or a circle of objections, and a circle has no \
                 verdict",
            ));
        }
        if let Some(read) = self.track.recall(key, depth, |t| &t.claims) {
            return Ok(read);
        }
        self.look_for_its_circle(key, id, self.track.disagreeing(key, depth, |t| &t.claims))?;
        self.track.open(key, depth);
        let read = self.worked_out(id, depth)?;
        self.track.close(key, depth, &read, |t| &t.claims);
        Ok(read)
    }

    pub(super) fn worked_out(&mut self, id: &str, depth: usize) -> Result<Read, ChecksError> {
        #[cfg(test)]
        self.of.count_one_worked_out()?;
        let record = match self.read_at(id, depth)? {
            Ok(record) => record,
            Err(unknown) => return Ok(unknown),
        };
        if record.record_type == record::INFERENCE {
            return Ok(as_a_claim(*self.step_beneath(id, depth)?));
        }
        self.reading(&record, depth, None)
    }

    /// The record, when a level is left to read it at and one type holds the id; else why it is unknown.
    fn read_at(
        &mut self,
        id: &str,
        depth: usize,
    ) -> Result<Result<std::rc::Rc<Record>, Read>, ChecksError> {
        // A stop signal ends no single read, so a long question asks for it at each claim.
        if self.of.view.is_stopped() {
            return Err(ChecksError::Stopped);
        }
        if !self.track.reaches(depth) {
            return Ok(Err(Read::unknown(format!(
                "the chain of steps is deeper than {DEPTH}"
            ))));
        }
        Ok(self
            .of
            .held(id)?
            .ok_or_else(|| Read::unknown("no single node of the design holds this id")))
    }

    /// What the premise reads as its owner's intent. `conclusion` is what the step taking it up concludes: a decision
    /// never lends acceptance to a premise of its own step. It is read for that step, and not kept.
    pub(super) fn intent(
        &mut self,
        id: &str,
        conclusion: Option<&str>,
        depth: usize,
    ) -> Result<Read, ChecksError> {
        if self.lost.contains(id) {
            return self.of.when_lost(id);
        }
        match self.read_at(id, depth)? {
            Ok(record) => self.weighed_apart(|e| e.reading(&record, depth, Some(conclusion))),
            Err(unknown) => Ok(unknown),
        }
    }

    /// One record's reading with what stands against it counted: by its own type, or as its owner's intent.
    fn reading(
        &mut self,
        record: &Record,
        depth: usize,
        intent: Option<Option<&str>>,
    ) -> Result<Read, ChecksError> {
        if let Some(read) = self.of.feeds_no_chain(record)? {
            return Ok(read);
        }
        let own = match intent {
            None => self.own(record, depth)?,
            Some(conclusion) => {
                let (truth, why) = self.of.accepted(record, conclusion)?;
                Read::plain(truth, why)
            }
        };
        if self.is_watched() {
            return self.counted_in_a_round(own, &record.id, depth);
        }
        let objections = self.objections(&record.id, depth, &own.lines, false)?;
        Ok(super::objections::counted(own, &objections))
    }

    /// How the requirement stands, the steps that conclude it read too, inside this evaluation: what comes back to a
    /// requirement whose delivery is being read delivers nothing.
    ///
    /// reflow2 reads delivery in an evaluation of its own with nothing counted as lost, and a circle through both runs
    /// until the levels are used up. Here such a circle is cut where it closes. With something counted as lost delivery
    /// is read as reflow2 reads it, of the design as it stands.
    pub(super) fn delivery(&mut self, id: &str, depth: usize) -> Result<Standing, ChecksError> {
        if !self.lost.is_empty() {
            let mut as_it_stands = Evaluation::new(self.of);
            let standing = as_it_stands.delivery(id, depth)?;
            self.track.also_reached(&as_it_stands.track);
            return Ok(standing);
        }
        let key = self.key(id, Stack::Delivery);
        if self.round.is_some() {
            return match self.answer_in_a_round(key, id, depth) {
                Some(read) => Ok(as_a_standing(&read)),
                None => self.ask_outside(key, depth, |e| e.delivery(id, depth), as_a_read),
            };
        }
        if self.track.is_on(key) {
            return Ok(Standing::Not);
        }
        if let Some(standing) = self.track.recall(key, depth, |t| &t.deliveries) {
            return Ok(standing);
        }
        self.track.open(key, depth);
        let standing = self.standing_by_its_steps(id, depth)?;
        self.track.close(key, depth, &standing, |t| &t.deliveries);
        Ok(standing)
    }

    pub(super) fn standing_by_its_steps(
        &mut self,
        id: &str,
        depth: usize,
    ) -> Result<Standing, ChecksError> {
        if !self.track.reaches(depth) {
            return Ok(Standing::Not);
        }
        let of = self.of;
        let mut steps = Steps {
            evaluation: self,
            depth,
        };
        of.outside.standing(id, &mut steps)
    }
}

/// The evaluator, as the reading of delivery asks it.
struct Steps<'e, 'r, 'a> {
    evaluation: &'e mut Evaluation<'r, 'a>,
    depth: usize,
}

impl AsksSteps for Steps<'_, '_, '_> {
    fn steps_that_hold(&mut self, requirement: &str) -> Result<Option<Vec<String>>, ChecksError> {
        let steps = self.evaluation.of.concluding(requirement)?;
        if steps.is_empty() {
            return Ok(None);
        }
        let mut holding = Vec::new();
        for step in steps {
            // One that holds only under an assumption, a citation or a bridge is a result inside an argument, and
            // delivers nothing.
            let read = self.evaluation.step_beneath(&step, self.depth)?;
            if read.holds_outright() {
                holding.push(step);
            }
        }
        Ok(Some(holding))
    }

    fn standing_of(&mut self, piece: &str) -> Result<Standing, ChecksError> {
        self.evaluation.delivery(piece, self.depth - 1)
    }
}

impl Reasoning<'_> {
    /// What a record counted as lost reads: unsupported, never false. One that fails on its own goes on failing, so
    /// that a what-if never reads better than the design does.
    pub(super) fn when_lost(&self, id: &str) -> Result<Read, ChecksError> {
        let now = Evaluation::new(self).truth(id, DEPTH)?;
        Ok(match now.truth {
            Truth::Fails => Read::plain(Truth::Fails, now.why),
            _ => Read::unknown("unsupported: counted as no longer holding by this change"),
        })
    }

    /// What a record reads that feeds no chain, whatever is said for it: one that was withdrawn, here or in the design
    /// it was copied from, one another takes the place of, and one that is history.
    fn feeds_no_chain(&self, record: &Record) -> Result<Option<Read>, ChecksError> {
        if self.is_withdrawn(&record.id)? {
            return Ok(Some(Read::plain(
                Truth::Fails,
                "discontinued by an accepted decision",
            )));
        }
        if let Some(why) = self.withdrawn_at_its_source(&record.id, &record.properties)? {
            return Ok(Some(Read::unknown(why)));
        }
        if let Some(by) = self.replaced_by(&record.id)? {
            return Ok(Some(Read::unknown(format!(
                "replaced by {by}: a claim another takes the place of feeds no chain; what rested on it rests on \
                 {by} only if a step says so"
            ))));
        }
        // A reply answers an argument, never the event that carried it.
        Ok((record.record_type == record::CHANGE_EVENT).then(|| {
            Read::unknown(
                "a ChangeEvent is history: it records that something happened, so flo2-core computes no truth for it \
                 and an objection never makes it false. An argument it carried is recorded as a statement of its own \
                 (a Requirement with `statement_kind`) that CONTRADICTS the claim, and answered there",
            )
        }))
    }
}

/// A step read as a claim: as a premise of another, or as what objects.
fn as_a_claim(step: StepReading) -> Read {
    let verdict = step.verdict.as_str();
    let why = match &step.note {
        Some(note) if matches!(step.objected, Some("defeated" | "conceded")) => {
            format!("a step defeated by an objection to the step itself: {note}")
        }
        Some(note) if step.verdict == Truth::Unknown => {
            format!("a step whose verdict is unknown: {note}")
        }
        _ if step.rule == "immediate" => {
            format!("not an inference: an immediate grasp (rule `immediate`), which {verdict}")
        }
        _ => format!("a step whose rule `{}` {verdict}", step.rule),
    };
    Read::with_lines(step.verdict, why, step.lines, step.lines_capped)
        .contested(step.contested_by.into_iter().collect())
        .under_refuted(step.rests_on_refuted_suppositions.into_iter().collect())
}

impl Evaluation<'_, '_> {
    /// What the steps that conclude the record yield: it holds when any one of them does, under the lightest of their
    /// lines, and is else unsupported, never false. None when no step concludes it.
    pub(super) fn concluded(
        &mut self,
        id: &str,
        record_type: &str,
        depth: usize,
    ) -> Result<Option<Read>, ChecksError> {
        let steps = self.of.concluding(id)?;
        if steps.is_empty() {
            return Ok(None);
        }
        // What is built and checked for a requirement delivers it, whatever is argued.
        if record_type == record::REQUIREMENT {
            let by = self.of.delivered_by(id)?;
            if !by.is_empty() {
                return Ok(Some(Read::plain(
                    Truth::Holds,
                    format!("delivered directly by {}", by.join(", ")),
                )));
            }
        }
        let mut routes = Vec::new();
        for step in steps {
            let read = self.only_what_it_yields(|e| e.step_beneath(&step, depth))?;
            routes.push(Route::of(*read));
        }
        let holding: Vec<_> = routes
            .iter()
            .map(|r| &r.lines)
            .filter(|l| !l.is_empty())
            .collect();
        self.holds_on_any_of(&holding, 1);
        self.of.any_of(routes).map(Some)
    }
}

/// What one step yields for what it concludes.
struct Route {
    /// The step and its verdict, as the texts name it.
    said: String,
    step: String,
    lines: Vec<super::lines::Condition>,
    lines_capped: bool,
    contested_by: Vec<String>,
    refuted_under: Vec<String>,
}

impl Route {
    fn of(read: StepReading) -> Self {
        let holds = read.verdict == Truth::Holds;
        Self {
            said: format!("{} {}", read.inference, read.verdict.as_str()),
            step: read.inference,
            lines: if holds { read.lines } else { Vec::new() },
            lines_capped: holds && read.lines_capped,
            contested_by: read.contested_by,
            refuted_under: if holds {
                Vec::new()
            } else {
                read.rests_on_refuted_suppositions
            },
        }
    }
}

impl Reasoning<'_> {
    /// What several routes to one claim yield together.
    fn any_of(&self, routes: Vec<Route>) -> Result<Read, ChecksError> {
        let said: Vec<&str> = routes.iter().map(|r| r.said.as_str()).collect();
        let said = said.join("; ");
        let holding: Vec<_> = routes.iter().flat_map(|r| r.lines.clone()).collect();
        if !holding.is_empty() {
            let (lines, capped) = super::lines::minimal(holding);
            let capped = capped || routes.iter().any(|r| r.lines_capped);
            let why = self.how_it_holds(&said, &lines, capped)?;
            return Ok(Read::with_lines(Truth::Holds, why, lines, capped));
        }
        let contested: Vec<&Route> = routes
            .iter()
            .filter(|r| !r.contested_by.is_empty())
            .collect();
        if !contested.is_empty() {
            let against: Vec<String> = contested
                .iter()
                .map(|r| format!("{} by {}", r.step, r.contested_by.join(", ")))
                .collect();
            let by = contested.iter().flat_map(|r| r.contested_by.clone());
            return Ok(Read::unknown(format!(
                "contested: no route holds while a dispute holds up {} of its {} route(s) — {} — neither \
                 established nor answered ({said})",
                contested.len(),
                routes.len(),
                against.join("; ")
            ))
            .contested(by.collect()));
        }
        let refuted: BTreeSet<String> = routes.into_iter().flat_map(|r| r.refuted_under).collect();
        if !refuted.is_empty() {
            return Ok(Read::unknown(format!(
                "unsupported: it rests on the refuted supposition(s) {} — derived under a supposition that now reads \
                 refuted, so it no longer holds even conditionally ({said})",
                joined(&refuted)
            ))
            .under_refuted(refuted));
        }
        Ok(Read::unknown(format!(
            "unsupported: no step concluding it holds ({said}); losing its support does not make it false"
        )))
    }

    fn how_it_holds(
        &self,
        said: &str,
        lines: &[super::lines::Condition],
        capped: bool,
    ) -> Result<String, ChecksError> {
        let lightest = &lines[0];
        let mut why = format!("concluded by {said}");
        if !lightest.assumes.is_empty() {
            why.push_str(&format!(
                ", under the assumption(s) {}, which no step on the way discharges",
                joined(&lightest.assumes)
            ));
        }
        if !lightest.unverified.is_empty() {
            why.push_str(&format!(
                ", resting on the unverified citation(s) {}",
                joined(&lightest.unverified)
            ));
        }
        if !lightest.bridges.is_empty() {
            why.push_str(&format!(
                ", and only as far as the bridge(s) {} model what they are taken to model",
                joined(&lightest.bridges)
            ));
        }
        if !lightest.evidential.is_empty() {
            why.push_str(&format!(
                ", resting on the evidence {}",
                self.evidence_said(&lightest.evidential)?
            ));
        }
        if lines.len() > 1 {
            why.push_str(&format!(
                "; it holds on {} lines, under any one of them: {}",
                lines.len(),
                super::lines::lines_said(lines)
            ));
            if capped {
                why.push_str(&format!(
                    " (and more: only the lightest {} are kept)",
                    super::lines::LINES_CAP
                ));
            }
        }
        Ok(why)
    }
}
