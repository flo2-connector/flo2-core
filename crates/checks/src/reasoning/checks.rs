//! What a check reads as a premise: by its status, by the record a computed one keeps, by the claims it was run
//! against, and, for a statistical test, by the test's record.
//!
//! A passing check says nothing once a claim it was run against no longer holds outright. One made by computation
//! counts only through its kept record. A statistical test that rejected its null hypothesis supports what rests on it
//! as evidence, while its assumptions hold, its level is no more than it spends, and its criteria stand as they were
//! when its data came.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`own_truth` for a Verification, `check_conditions`,
//! `condition_readings`, `test_read`), `kept_record.rs` (`computed_check_truth`) and `hypothesis.rs`
//! (`alpha_overspent`), with their words. What differs: a budget an accepted decision has withdrawn limits no test, and
//! the files at a location are asked of the index and not read through.

use std::collections::BTreeSet;

use graph::{Record, Value};
use kinds::verification::hypothesis_test::HypothesisTest;
use kinds::verification::reconciled::failed_when_it_last_ran;
use schema::names::{link, record};

use super::lines::Condition;
use super::links::Reasoning;
use super::reading::{CheckConditions, ConditionReading, Read};
use super::rules::{DEPTH, Truth};
use super::says::text;
use super::truth::Evaluation;
use crate::check::ChecksError;
use crate::gaps::criteria_changed_after_data::finding_id_of;
use crate::gaps::hypothesis::criteria_changes;
use crate::gaps::stands::Stands;
use crate::reports::loop_status::kept_record::{
    CheckRecord, check_is_computed, records_of_check, str_prop,
};

impl Evaluation<'_, '_> {
    /// A check that nothing concludes.
    pub(super) fn check(&mut self, of: &Record, depth: usize) -> Result<Read, ChecksError> {
        let read = self.check_read(of, depth)?;
        self.may_fail_once_it_is_known();
        Ok(read)
    }

    fn check_read(&mut self, of: &Record, depth: usize) -> Result<Read, ChecksError> {
        match text(&of.properties, "status") {
            // Its last run says otherwise than its status, and the run is what was seen (the owner's word of 2026-12-31).
            Some("passing") if failed_when_it_last_ran(&of.properties) => {
                let on = text(&of.properties, "last_failed_run_at")
                    .map_or(String::new(), |day| format!(", on {day}"));
                return Ok(Read::plain(
                    Truth::Fails,
                    format!("the check failed when it last ran{on}"),
                ));
            }
            Some("passing") => {}
            Some("failing") => return Ok(Read::plain(Truth::Fails, "the check is failing")),
            other => {
                return Ok(Read::unknown(format!(
                    "the check is {}, so it says nothing either way",
                    other.unwrap_or("planned")
                )));
            }
        }
        let lost: Vec<String> = self
            .conditions(&of.id, depth)?
            .iter()
            .filter(|c| c.reads != "holds")
            .map(|c| format!("{} ({})", c.id, c.reads))
            .collect();
        if !lost.is_empty() {
            return Ok(Read::unknown(format!(
                "stale: it was run against conditions that no longer hold — {}",
                lost.join("; ")
            )));
        }
        let records = self.of.records_of(of)?;
        if !check_is_computed(&of.properties, &records) {
            return Ok(Read::plain(Truth::Holds, "the check is passing"));
        }
        let (truth, why) = by_its_record(of, &records);
        if truth == Truth::Holds && HypothesisTest::is_held(&of.properties) {
            return self.test(of, depth);
        }
        Ok(Read::plain(truth, why))
    }

    /// The claims that constrain the check and belong to a line of reasoning, each as it reads now.
    pub(super) fn conditions(
        &mut self,
        id: &str,
        depth: usize,
    ) -> Result<Vec<ConditionReading>, ChecksError> {
        let from = self.of.into(id, link::CONSTRAINS)?;
        let ids: BTreeSet<String> = from.into_iter().map(|l| l.from).collect();
        let mut out = Vec::new();
        for id in ids {
            if !self.of.is_in_a_line_of_reasoning(&id)? {
                continue;
            }
            let r = self.truth(&id, depth.saturating_sub(1))?;
            let line = r.lightest();
            let reads = match r.truth {
                Truth::Holds if !line.assumes.is_empty() || !line.unverified.is_empty() => {
                    "conditional"
                }
                Truth::Holds => "holds",
                Truth::Fails => "refuted",
                Truth::Unknown if !r.contested_by.is_empty() => "contested",
                Truth::Unknown => "unsupported",
            };
            out.push(ConditionReading {
                id,
                reads,
                why: r.why,
            });
        }
        Ok(out)
    }

    /// A statistical test whose kept record counts.
    fn test(&mut self, of: &Record, depth: usize) -> Result<Read, ChecksError> {
        let test = match HypothesisTest::of(&of.properties) {
            Some(Ok(test)) => test,
            Some(Err(e)) => {
                return Ok(Read::unknown(format!(
                    "its hypothesis test cannot be read: {e}"
                )));
            }
            None => return Ok(Read::unknown("it carries no hypothesis test to read")),
        };
        if !test.reject_h0 {
            return Ok(Read::unknown(test.not_rejected()));
        }
        let mut line = Condition {
            evidential: BTreeSet::from([of.id.clone()]),
            ..Condition::default()
        };
        let mut against = Vec::new();
        for l in self.of.out_of(&of.id, link::DEPENDS_ON)? {
            let r = self.truth(&l.to, depth.saturating_sub(1))?;
            match r.truth {
                Truth::Holds => line = line.and(r.lightest()),
                Truth::Fails => against.push(format!("{} is refuted: {}", l.to, r.why)),
                Truth::Unknown => {
                    against.push(format!("{} is not established: {}", l.to, r.why));
                }
            }
        }
        if !against.is_empty() {
            return Ok(Read::unknown(format!(
                "its test rejected H0 at α = {} (p = {}), but an assumption it rests on does not hold, so it supports nothing (unsupported, never refuted): {}",
                test.alpha,
                test.p_shown(),
                against.join("; ")
            )));
        }
        if let Some(why) = self.of.does_not_count(of, &test)? {
            return Ok(Read::unknown(why));
        }
        Ok(Read::one(Truth::Holds, test.supported(), line))
    }
}

impl Reasoning<'_> {
    /// The files a check names as its records.
    pub(super) fn records_of(&self, check: &Record) -> Result<Vec<CheckRecord>, ChecksError> {
        records_of_check(
            Stands::of(self.view, self.kept),
            &check.id,
            &check.properties,
            |location| {
                let at = Value::String(location.to_string());
                let files = self
                    .view
                    .records_by_property(record::ARTIFACT, "location", &at)?;
                files.map(|file| Ok(file?.id)).collect()
            },
        )
    }

    /// Why a test that rejected its null hypothesis supports nothing all the same: it was run at more than it spends
    /// of a budget, or its criteria moved after its data and nobody has acknowledged it.
    fn does_not_count(
        &self,
        of: &Record,
        test: &HypothesisTest,
    ) -> Result<Option<String>, ChecksError> {
        if let Some(over) = self.overspent(&of.id, test)? {
            return Ok(Some(format!(
                "its test rejected H0, but it was {over} (p = {}, {}, {})",
                test.p_shown(),
                test.named(),
                test.n_shown()
            )));
        }
        let moved = criteria_changes(self.view, &of.id, &of.properties)?;
        if moved.is_empty()
            || self
                .outside
                .is_acknowledged(&finding_id_of(&of.id, &moved))?
        {
            return Ok(None);
        }
        let moved: Vec<String> = moved
            .iter()
            .map(|c| format!("{} `{}`", c.criterion, c.field))
            .collect();
        Ok(Some(format!(
            "its criteria moved after its data ({}): it supports nothing until the owner acknowledges the change with \
             a reason (acknowledge the criteria_changed_after_data gap); then it reads as before",
            moved.join(", ")
        )))
    }

    /// The first budget of error whose share for this test is less than the level it was run at, in words.
    fn overspent(&self, id: &str, test: &HypothesisTest) -> Result<Option<String>, ChecksError> {
        let Some(level) = test.level() else {
            return Ok(None);
        };
        for l in self.into(id, link::CONSTRAINS)? {
            let Some(spent) = l.properties.get("contribution").and_then(Value::as_f64) else {
                continue;
            };
            let budget = self.get(record::CONSTRAINT, &l.from)?;
            let limited =
                budget.is_some_and(|b| b.properties.get("limit").and_then(Value::as_f64).is_some());
            if limited && level > spent * (1.0 + 1e-12) && !self.is_withdrawn(&l.from)? {
                return Ok(Some(format!(
                    "tested at α = {}, more than the {} it spends of {}: the family's error rate is not controlled \
                     at that budget, so this test supports nothing until it is run at its share or its share is raised",
                    test.alpha,
                    serde_json::Value::from(spent),
                    l.from
                )));
            }
        }
        Ok(None)
    }

    /// What the claims a check was run against read now, and whether it is stale for them. None for a check no claim
    /// of a line of reasoning constrains, and for a record that is no check.
    pub(crate) fn check_conditions(
        &self,
        id: &str,
    ) -> Result<Option<CheckConditions>, ChecksError> {
        if self.get(record::VERIFICATION, id)?.is_none() {
            return Ok(None);
        }
        let conditions = Evaluation::new(self).conditions(id, DEPTH)?;
        if conditions.is_empty() {
            return Ok(None);
        }
        let lost: Vec<&str> = conditions
            .iter()
            .filter(|c| c.reads != "holds")
            .map(|c| c.id.as_str())
            .collect();
        let why = if lost.is_empty() {
            "every condition it was run against holds".to_string()
        } else {
            format!(
                "STALE: the condition(s) {} it was run against no longer hold outright, so whatever status it records \
                 says nothing about them until they are settled or it is run again",
                lost.join(", ")
            )
        };
        Ok(Some(CheckConditions {
            stale: !lost.is_empty(),
            why,
            conditions,
        }))
    }
}

/// What a passing check made by computation reads by the records it names.
fn by_its_record(check: &Record, records: &[CheckRecord]) -> (Truth, String) {
    let kept: Vec<&CheckRecord> = records.iter().filter(|r| r.is_kept()).collect();
    if kept.is_empty() {
        let mut why = "asserted, not passing: the check was made by computation and is set passing with no kept record \
                       behind it. Name its record — an Artifact with a checksum that DOCUMENTS the check, that the \
                       check PRODUCES, or that its `location` names"
            .to_string();
        let unkept: Vec<String> = records
            .iter()
            .map(|r| {
                let state = if r.pinned {
                    "has drifted from its checksum"
                } else {
                    "carries no checksum"
                };
                format!("{} {state}", r.id)
            })
            .collect();
        if !unkept.is_empty() {
            why.push_str(&format!(" ({})", unkept.join("; ")));
        }
        return (Truth::Unknown, why);
    }
    // What the link to the record says of its result comes first; else the check's own findings restate it.
    let stated: Vec<(&str, &str)> = kept
        .iter()
        .filter_map(|r| Some((r.id.as_str(), r.outcome.as_deref()?)))
        .collect();
    if let Some((id, o)) = stated.iter().find(|(_, o)| matches!(*o, "fail" | "error")) {
        return (
            Truth::Fails,
            format!("the check is set passing, but its kept record {id} states the result `{o}`"),
        );
    }
    if let Some((id, _)) = stated.iter().find(|(_, o)| *o == "pass") {
        return (
            Truth::Holds,
            format!(
                "the computed check is passing, and its kept record {id} states the result `pass`"
            ),
        );
    }
    if let Some((id, o)) = stated.first() {
        return (
            Truth::Unknown,
            format!("its kept record {id} states the result `{o}`, which is neither pass nor fail"),
        );
    }
    let ids: Vec<&str> = kept.iter().map(|r| r.id.as_str()).collect();
    let ids = ids.join(", ");
    let states_it = |what: &str| {
        format!(
            "the computed check is passing through its kept record {ids}, and its {what} the result"
        )
    };
    if str_prop(&check.properties, "findings").is_some() {
        return (Truth::Holds, states_it("findings state"));
    }
    if str_prop(&check.properties, "hypothesis_test").is_some() {
        return (Truth::Holds, states_it("hypothesis test states"));
    }
    (
        Truth::Unknown,
        format!(
            "asserted, not passing: its record {ids} is kept, but nothing states the result — record the run's \
             findings, or the `outcome` on the check's PRODUCES edge to it"
        ),
    )
}
