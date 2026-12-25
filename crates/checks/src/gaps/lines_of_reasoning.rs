//! The three checks about lines of reasoning: a conclusion whose own status says more than its steps support; the
//! confirming and citing that the reasoning owes, as one finding; and reasoning that is not as it says it is. A design that
//! holds no step is asked for none of them.
//!
//! What each finds is worked out by the evaluator ([`crate::reasoning`]) from readings kept for the commit, which the debt
//! of `loop_status` is made of too. Drawn from reflow2 0.105.0's `detect.rs` (`detect_conclusions_that_do_not_follow`,
//! `detect_unconfirmed_reasoning`, `detect_reasoning_not_as_stated`), with its words but where `reasoning/words.rs` says
//! otherwise.

use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::Finding;
use crate::names::FindingName;
use crate::reasoning::Reasoning;
use crate::shared::SharedResult;
use schema::names;

/// The record type without which none of the three applies.
const A_STEP: &[&str] = &[names::record::INFERENCE];

fn of_the_reasoning<F>(
    reading: &Reading<'_>,
    find: impl FnOnce(&Reasoning<'_>) -> Result<F, ChecksError>,
) -> Result<Ran, ChecksError>
where
    F: IntoIterator<Item = Finding>,
{
    let found = find(&Reasoning::of_the_design(
        reading.view,
        Some(reading.views),
    )?)?;
    Ok(Ran::Findings(found.into_iter().collect()))
}

/// The check for conclusions that do not follow.
#[derive(Debug)]
pub(crate) struct ConclusionsThatDoNotFollow;

impl Check for ConclusionsThatDoNotFollow {
    fn name(&self) -> &'static str {
        "conclusions_that_do_not_follow"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::ConclusionDoesNotFollow]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn applies_when(&self) -> &'static [&'static str] {
        A_STEP
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        of_the_reasoning(reading, |r| r.conclusion_does_not_follow())
    }
}

/// The check for reasoning nobody confirmed or cited.
#[derive(Debug)]
pub(crate) struct UnconfirmedReasoning;

impl Check for UnconfirmedReasoning {
    fn name(&self) -> &'static str {
        "unconfirmed_reasoning"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::UnconfirmedReasoning]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn applies_when(&self) -> &'static [&'static str] {
        A_STEP
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        of_the_reasoning(reading, |r| r.unconfirmed_reasoning())
    }
}

/// The check for reasoning that is not as it says it is.
#[derive(Debug)]
pub(crate) struct ReasoningNotAsStated;

impl Check for ReasoningNotAsStated {
    fn name(&self) -> &'static str {
        "reasoning_not_as_stated"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::ReasoningNotAsStated]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn applies_when(&self) -> &'static [&'static str] {
        A_STEP
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        of_the_reasoning(reading, |r| r.reasoning_not_as_stated())
    }
}
