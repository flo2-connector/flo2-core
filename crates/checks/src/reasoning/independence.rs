//! A stated independence of two lines of reasoning, held to their structure.
//!
//! A step that names another in `independent_of` says that its line and the other's stand apart. They may share no
//! step, no cited result or evidence, and no statement neither derives, but for what `independent_except` names and
//! what lies beneath it. The vocabulary, and what both last steps take up, are shared by every proof of one theorem
//! and leave the lines independent.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`independence_of`), with its words. What differs is the second named
//! difference of this unit: a step an accepted decision has withdrawn is no second line, and is shared by none.

use std::collections::BTreeSet;

use schema::names::record;

use super::links::Reasoning;
use super::reading::IndependenceReading;
use super::says;
use crate::check::ChecksError;

/// One line of reasoning: the step that ends it, the steps beneath, and the records.
struct Line {
    steps: BTreeSet<String>,
    records: BTreeSet<String>,
    /// What its last step takes up itself.
    direct: BTreeSet<String>,
}

/// What the statement lets both lines rest on.
struct Allowed {
    named: Vec<String>,
    steps: BTreeSet<String>,
    records: BTreeSet<String>,
}

/// What both rest on that the statement does not name.
#[derive(Default)]
struct InCommon {
    steps: Vec<String>,
    citations: Vec<String>,
    premises: Vec<String>,
    setting: Vec<String>,
    named: Vec<String>,
}

impl Reasoning<'_> {
    /// Each independence the step states, checked.
    pub(crate) fn independence_of(
        &self,
        step: &str,
    ) -> Result<Vec<IndependenceReading>, ChecksError> {
        let Some(stated) = self.get(record::INFERENCE, step)? else {
            return Ok(Vec::new());
        };
        let others = says::list(&stated.properties, "independent_of");
        if others.is_empty() {
            return Ok(Vec::new());
        }
        let allowed = self.allowed(says::list(&stated.properties, "independent_except"))?;
        let mine = self.line_ending_in(step)?;
        let mut out = Vec::new();
        for of in others {
            let is_another = of != step
                && self.get(record::INFERENCE, &of)?.is_some()
                && !self.is_withdrawn(&of)?;
            let (holds, shared, why) = if is_another {
                let shared = self.shared(&mine, &self.line_ending_in(&of)?, &allowed)?;
                let holds = shared.nothing_unnamed();
                let why = if holds {
                    shared.why_independent(step, &of)
                } else {
                    shared.why_not()
                };
                (holds, shared, why)
            } else {
                let why = format!(
                    "'{of}' is not another step of the design, so there is no second line to be independent of"
                );
                (false, InCommon::default(), why)
            };
            out.push(IndependenceReading {
                step: step.to_string(),
                of,
                holds,
                shared_steps: shared.steps,
                shared_citations: shared.citations,
                shared_premises: shared.premises,
                shared_setting: shared.setting,
                shares_named: shared.named,
                except: allowed.named.clone(),
                why,
            });
        }
        Ok(out)
    }

    fn line_ending_in(&self, step: &str) -> Result<Line, ChecksError> {
        Ok(Line {
            steps: self.steps_under(step)?,
            records: self.beneath_step(step)?,
            direct: self.premises(step)?.into_iter().map(|p| p.id).collect(),
        })
    }

    /// What a named lemma rests on is the lemma's: naming it accepts that too.
    fn allowed(&self, named: Vec<String>) -> Result<Allowed, ChecksError> {
        let mut steps = BTreeSet::new();
        let mut records: BTreeSet<String> = named.iter().cloned().collect();
        for lemma in &named {
            for step in self.concluding(lemma)? {
                steps.extend(self.steps_under(&step)?);
            }
            records.extend(self.beneath(lemma)?);
        }
        Ok(Allowed {
            named,
            steps,
            records,
        })
    }

    fn shared(
        &self,
        mine: &Line,
        theirs: &Line,
        allowed: &Allowed,
    ) -> Result<InCommon, ChecksError> {
        let mut shared = InCommon {
            steps: mine
                .steps
                .intersection(&theirs.steps)
                .filter(|s| !allowed.steps.contains(*s))
                .cloned()
                .collect(),
            named: allowed
                .named
                .iter()
                .filter(|l| mine.records.contains(*l) && theirs.records.contains(*l))
                .cloned()
                .collect(),
            ..InCommon::default()
        };
        for id in mine.records.intersection(&theirs.records) {
            if allowed.named.contains(id) {
                continue;
            }
            let held = self.held(id)?;
            let says = |what: fn(&graph::Properties) -> bool| {
                held.as_ref().is_some_and(|r| what(&r.properties))
            };
            if says(says::is_cited_result) || says(says::is_evidence) {
                shared.citations.push(id.clone());
                continue;
            }
            // One a step derives is shared through that step, and one some step discharges costs neither line
            // anything when it is lost.
            if allowed.records.contains(id)
                || !self.concluding(id)?.is_empty()
                || self.get(record::INFERENCE, id)?.is_some()
                || self.is_discharged_somewhere(id)?
            {
                continue;
            }
            let is_setting = mine.direct.contains(id) && theirs.direct.contains(id);
            if is_setting || says(says::is_vocabulary) {
                shared.setting.push(id.clone());
            } else {
                shared.premises.push(id.clone());
            }
        }
        Ok(shared)
    }
}

impl InCommon {
    fn nothing_unnamed(&self) -> bool {
        self.steps.is_empty() && self.citations.is_empty() && self.premises.is_empty()
    }

    fn why_independent(&self, step: &str, of: &str) -> String {
        let setting = if self.setting.is_empty() {
            String::new()
        } else {
            format!(
                "; both start from {}, the vocabulary or the theorem's own setting, which leaves them independent",
                self.setting.join(", ")
            )
        };
        if self.named.is_empty() {
            format!(
                "the two lines share no step and no premise: {step} and {of} are independent{setting}"
            )
        } else {
            format!(
                "the two lines share no step and no premise beyond the named lemma(s) {}{setting}",
                self.named.join(", ")
            )
        }
    }

    fn why_not(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if !self.steps.is_empty() {
            parts.push(format!("the step(s) {}", self.steps.join(", ")));
        }
        if !self.citations.is_empty() {
            parts.push(format!(
                "the cited foundation(s) {} — a result or a piece of evidence neither line shows",
                self.citations.join(", ")
            ));
        }
        if !self.premises.is_empty() {
            parts.push(format!(
                "the premise(s) {} — neither line derives them, and losing one costs both",
                self.premises.join(", ")
            ));
        }
        format!(
            "the two lines both rest on {}, under no lemma the statement names, so they stand or fall together and \
             are not independent as stated: name what they share in `independent_except` (a lemma, or a premise you \
             accept both rest on), or the lines are one argument",
            parts.join("; and ")
        )
    }
}
