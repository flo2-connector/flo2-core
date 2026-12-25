//! How a line of reasoning reads: what each claim of it comes to, what each step yields, and what stands against them.
//!
//! A step (an Inference) takes records as premises by PREMISE_OF and concludes one by CONCLUDES, by a rule: all, any,
//! k of n, or an immediate grasp. Nobody marks a claim proven. Its truth is worked out from what lies beneath it, in
//! three values: it holds, it fails, or it is unknown, and unknown always says why. A claim that loses its support is
//! unsupported, which is unknown and never false. Only what holds against a claim refutes it.
//!
//! [`Reasoning`] is asked about one design. It is handed a view, the results kept with the view where there are any,
//! and what is known outside the reasoning ([`outside::Outside`]). It answers:
//!
//! - what a claim reads ([`Reasoning::truth`]);
//! - what a premise reads in a step, as its owner's intent or as delivered ([`Reasoning::premise_in_step`]);
//! - what a step yields ([`Reasoning::step`]), and what a claim's chain does beside its owner's word
//!   ([`Reasoning::chain`]);
//! - what stands against a claim, and how a check stands to the claims it was run against;
//! - how a requirement stands with the steps that conclude it read too ([`Reasoning::standing`]);
//! - all that one record says of its part in a line of reasoning ([`Reasoning::record_reading`]), and what the argument
//!   for a link reads ([`Reasoning::argument_for`]);
//! - what a whole line of reasoning reads, a claim at a time: which claims a read goes through ([`Reasoning::walked`]), each
//!   read whole ([`Reasoning::claim`]), and what they assume, predict and fail at ([`assumptions`], [`prediction_order`],
//!   [`routes`]);
//! - what a write turned refuted ([`Reasoning::watch_refutations`], [`Reasoning::refuted_since`]);
//! - what a change to some records does to all of it ([`Reasoning::change`]);
//! - what the reasoning of the whole design still owes ([`Reasoning::debt`]), and the findings made of it
//!   ([`Reasoning::conclusion_does_not_follow`], [`Reasoning::unconfirmed_reasoning`],
//!   [`Reasoning::reasoning_not_as_stated`]);
//! - what is a defect of the reasoning ([`Reasoning::single_points`]) and what is none ([`Reasoning::is_no_defect`]);
//! - what delivers a requirement, a step among it, and what that comes down to ([`Reasoning::delivered`],
//!   [`Reasoning::comes_down_to`]).
//!
//! The parts, each saying what it is drawn from in reflow2 0.105.0: the values and the rules ([`rules`]), what a claim
//! holds under ([`lines`]), what a reading says ([`reading`]), what a record's properties say ([`says`]), the
//! structure read off the links ([`links`]), what is kept of what was read ([`memo`]), claims that go round in a circle
//! ([`circles`], [`rounds`], [`watch`]), a claim ([`truth`], [`own`], [`intent`], [`sources`], [`checks`]), a step
//! ([`step`], [`gates`], [`independence`], [`circular`], [`periods`]), and what stands against either ([`objections`],
//! [`rulings`]). What one record says ([`one_record`]) has
//! its parts too: the walks to the ground ([`beneath`]), foundations, proof status, statements, failed routes, reasons to
//! exist and tests ([`foundations`], [`proof`], [`statement`], [`failed_route`], [`reason_to_exist`], [`tested`]).
//! [`argued`] reads a link's argument, and [`refuted`] what a write turned refuted. So has what a change does
//! ([`change`], [`walk`], [`what_if`], [`impact`], [`reason_lost`], [`whole`]). What a whole design owes is read from
//! the ground up ([`ground_up`], [`owed`], [`debt`], [`not_as_stated`], [`findings`], [`single_points`]), and
//! [`delivered`] says what a step delivers.
//!
//! Three differences from reflow2 are the owner's. A requirement that a step rests on as delivered reads by this
//! program's own rule of delivery, so that a part is never taken for the whole. What an accepted decision has withdrawn
//! counts nowhere: a step, an objection, a reply, a ruling. And a claim more than 64 steps above its ground always reads
//! unknown, whatever was asked first (2026-12-24); in reflow2 it holds when a claim nearer the ground was read before it.
//!
//! A premise that stands for a record of another design reads as it reads there, by a reading the call was handed
//! ([`far`], [`crate::far`]); with none it is unknown and says so. Who asks this unit is a list, which a test holds.
//!
//! Where this program says a text of reflow2's in other words, both are in [`words`] and nowhere else.

pub(crate) mod argued;
pub(crate) mod assumptions;
mod beneath;
pub(crate) mod change;
mod checks;
mod circles;
pub(crate) mod circular;
pub(crate) mod claim;
pub(crate) mod debt;
mod delivered;
mod failed_route;
mod far;
mod findings;
mod foundations;
mod gates;
mod ground_up;
mod impact;
mod independence;
pub(crate) mod intent;
pub(crate) mod lines;
mod links;
mod memo;
mod not_as_stated;
mod objections;
pub(crate) mod one_record;
pub(crate) mod outside;
mod owed;
mod own;
mod periods;
pub(crate) mod prediction_order;
pub(crate) mod proof;
mod read_back;
pub(crate) mod reading;
mod reason_lost;
mod reason_to_exist;
pub(crate) mod refuted;
mod rounds;
pub(crate) mod routes;
pub(crate) mod rules;
mod rulings;
mod says;
mod single_points;
mod sources;
mod statement;
mod step;
mod tested;
#[cfg(test)]
mod tests;
mod truth;
mod walk;
mod watch;
mod what_if;
mod whole;
mod words;

use schema::names::record;

pub(crate) use delivered::Through;
pub(crate) use links::Reasoning;
pub(crate) use read_back::{NOTHING_TO_READ, WHAT_THIS_MEANS};
pub(crate) use reading::{Read, StepReading};
use rules::DEPTH;
pub use sources::{CITED_UNVERIFIED, EVIDENCE_UNVERIFIED};
pub use words::REASONING_SAID_OTHERWISE;

use crate::check::ChecksError;
use crate::gaps::delivery::Standing;
use memo::Stack;
use truth::Evaluation;

impl Reasoning<'_> {
    /// What the claim reads, as the design stands.
    pub(crate) fn truth(&self, id: &str) -> Result<Read, ChecksError> {
        Evaluation::new(self).truth(id, DEPTH)
    }

    /// What the claim reads with these records counted as no longer holding, for the tests: a change asks it of its own
    /// readings.
    #[cfg(test)]
    pub(crate) fn truth_losing(
        &self,
        id: &str,
        lost: &std::collections::BTreeSet<String>,
    ) -> Result<Read, ChecksError> {
        Evaluation::losing(self, lost).truth(id, DEPTH)
    }

    /// What the premise reads as its owner's intent or as itself, whichever its step takes it as, and which of them:
    /// `intent`, `delivery` when its link says so, nothing when it reads as itself. None when it is no premise of the
    /// step.
    pub(crate) fn premise_in_step(
        &self,
        step: &str,
        premise: &str,
    ) -> Result<Option<(Read, Option<&'static str>)>, ChecksError> {
        let premises = self.premises(step)?;
        let Some(premise) = premises.into_iter().find(|p| p.id == premise) else {
            return Ok(None);
        };
        let conclusion = self.conclusion(step)?;
        let (read, reads_as) = self.premise_reads(&premise, conclusion.as_deref())?;
        Ok(Some((read, reads_as.and_then(rules::ReadsAs::served))))
    }

    /// What the premise reads in a step that concludes `conclusion`, and as which of the two.
    fn premise_reads(
        &self,
        premise: &links::Premise,
        conclusion: Option<&str>,
    ) -> Result<(Read, Option<rules::ReadsAs>), ChecksError> {
        let reads_as = self.reads_as(&premise.id, premise.reads_as.as_deref(), conclusion)?;
        let read = if reads_as == Some(rules::ReadsAs::Intent) {
            Evaluation::new(self).intent(&premise.id, conclusion, DEPTH)?
        } else {
            self.truth(&premise.id)?
        };
        Ok((read, reads_as))
    }

    /// What the step yields, with what is read of the step asked for alone: the independence it states, whether it
    /// only restates its conclusion, what it was held to be over time. None when no step holds the id.
    pub(crate) fn step(&self, id: &str) -> Result<Option<StepReading>, ChecksError> {
        let Some(record) = self.get(record::INFERENCE, id)? else {
            return Ok(None);
        };
        let mut reading = *Evaluation::new(self).step(id, DEPTH)?;
        reading.independence = self.independence_of(id)?;
        reading.circular = self.circularity_of(id)?;
        reading.status_over_time = self.status_over_time(id)?;
        reading.withdrawn = self.withdrawn_reading(id)?;
        reading.claimed_by = says::claimed_by(&record.properties).map(str::to_string);
        Ok(Some(reading))
    }

    /// What the steps that conclude the record yield, whatever its own word is: what is read beside a decision its
    /// owner accepted. None when no step concludes it.
    pub(crate) fn chain(&self, id: &str) -> Result<Option<Read>, ChecksError> {
        let Some(record) = self.held(id)? else {
            return Ok(None);
        };
        let mut evaluation = Evaluation::new(self);
        let key = evaluation.key(id, Stack::Claim);
        evaluation.track.begin_at(key);
        evaluation.concluded(id, &record.record_type, DEPTH)
    }

    /// How the requirement stands with the steps that conclude it read as well as its functions and its pieces.
    pub(crate) fn standing(&self, requirement: &str) -> Result<Standing, ChecksError> {
        Evaluation::new(self).delivery(requirement, DEPTH)
    }
}
