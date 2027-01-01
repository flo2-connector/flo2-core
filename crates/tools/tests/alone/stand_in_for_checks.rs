//! What stands in for `checks` ([`Checks`]): what each function was asked is kept, and it answers what the test wrote out
//! for it ([`answers`](crate::stand_ins::answers)). Nothing here asks the real `checks`: a read nobody wrote an answer for
//! finds nothing, and a report nobody wrote out is an empty one, or ends the test where no empty one can be made.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::sync::Arc;

use checks::{ChecksError, far, reports};
use graph::{Change, ChangeList, GraphError, Link, Reader, Record};
use kinds::common::definitions::ThreadSource;
use serde_json::{Value, json};
use tools::below::{Checks, ReadsReasoning};
use views::Kept;

use crate::stand_ins::{StandsIn, the_answer, told};

/// The words of a call that was stopped.
pub const STOPPED: &str = "stopped";

/// The answer a test wrote out for this ask, which it must have.
pub fn says<T: Clone + 'static>(ask: &'static str) -> T {
    the_answer(ask).unwrap_or_else(|| panic!("the test says what {ask} answers"))
}

/// Note an ask. It fails in the words the test gave, which are those of a call that was stopped or of a store that failed.
pub fn stored(ask: &'static str, of: &str) -> Result<(), ChecksError> {
    told(ask, of).map_err(|words| match words {
        STOPPED => ChecksError::Stopped,
        words => ChecksError::Storage(words.into()),
    })
}

/// What reads a line of reasoning here: it answers what the test wrote out.
#[derive(Debug)]
pub struct StandInReasoning;

impl ReadsReasoning for StandInReasoning {
    type OfARecord = Value;
    type OfAStep = Value;
    type OfALink = Value;

    fn of_a_record(&self, record: &Record) -> Result<Value, ChecksError> {
        stored("reasoning_of_a_record", &record.id)?;
        Ok(the_answer("reasoning_of_a_record").unwrap_or_else(|| json!({})))
    }

    fn of_a_step(&self, id: &str) -> Result<Option<Value>, ChecksError> {
        stored("reasoning_of_a_step", id)?;
        Ok(the_answer("reasoning_of_a_step"))
    }

    fn of_a_claim(&self, id: &str) -> Result<String, ChecksError> {
        stored("reasoning_of_a_claim", id)?;
        Ok(the_answer("reasoning_of_a_claim").unwrap_or_default())
    }

    fn of_a_link(&self, link: &Link) -> Result<Option<Value>, ChecksError> {
        stored("reasoning_of_a_link", &link.to)?;
        Ok(the_answer("reasoning_of_a_link"))
    }
}

impl Checks for StandsIn {
    type Reasoning<'a> = StandInReasoning;
    type Turned = Value;
    type ReasoningReport = Value;

    fn reasoning_of<'a>(
        _view: &'a dyn Reader,
        _kept: Option<&'a dyn Kept>,
    ) -> Result<StandInReasoning, ChecksError> {
        stored("reasoning_of", "")?;
        Ok(StandInReasoning)
    }

    fn read_for_another(
        _view: &dyn Reader,
        _kept: &dyn Kept,
        design: &str,
        records: &[String],
    ) -> Result<Vec<far::FarReading>, ChecksError> {
        stored("read_for_another", &format!("{design} {records:?}"))?;
        Ok(the_answer("read_for_another").unwrap_or_default())
    }

    fn reasoning_references(
        _view: &dyn Reader,
        _kept: &dyn Kept,
        _every_reference: fn(&dyn Reader) -> Result<Vec<far::Reference>, GraphError>,
    ) -> Result<Arc<Vec<far::Reference>>, ChecksError> {
        stored("reasoning_references", "")?;
        Ok(the_answer("reasoning_references").unwrap_or_default())
    }

    fn recorded_answer(
        _view: &dyn Reader,
        _thread: &[ThreadSource],
        gap_id: &str,
        affected: &[String],
    ) -> Result<Option<reports::behind::RecordedAnswer>, ChecksError> {
        stored("recorded_answer", &format!("{gap_id} {affected:?}"))?;
        Ok(the_answer("recorded_answer"))
    }

    fn sources_changed(
        _view: &dyn Reader,
        _thread: &[ThreadSource],
        _changes: &ChangeList,
    ) -> Result<Vec<(String, String)>, ChecksError> {
        stored("sources_changed", "")?;
        Ok(the_answer("sources_changed").unwrap_or_default())
    }

    fn unanswered_behind(
        _view: &dyn Reader,
        _withdrawn: &views::Withdrawn,
        _thread: &[ThreadSource],
        source_type: &str,
        source: &str,
        _allowance: &mut reports::behind::Allowance,
    ) -> Result<Option<reports::behind::Unanswered>, ChecksError> {
        stored("unanswered_behind", &format!("{source_type} {source}"))?;
        Ok(the_answer("unanswered_behind"))
    }

    fn unanswered_in_design(
        _view: &dyn Reader,
        _kept: &dyn Kept,
        _thread: &[ThreadSource],
        _until: checks::Until,
    ) -> Result<Arc<Vec<reports::behind::Unanswered>>, ChecksError> {
        stored("unanswered_in_design", "")?;
        Ok(the_answer("unanswered_in_design").unwrap_or_default())
    }

    fn closure_report(
        _view: &dyn Reader,
        _kept: &dyn Kept,
    ) -> Result<reports::closure::ClosureReport, ChecksError> {
        stored("closure_report", "")?;
        Ok(says("closure_report"))
    }

    fn choices_in_doubt(
        _view: &dyn Reader,
        _kept: &dyn Kept,
    ) -> Result<reports::doubt::DoubtReport, ChecksError> {
        stored("choices_in_doubt", "")?;
        Ok(says("choices_in_doubt"))
    }

    fn built_with_no_requirement(
        _view: &dyn Reader,
        _changes: &[Change],
    ) -> Result<Option<reports::functions::BuiltWithNoRequirement>, ChecksError> {
        stored("built_with_no_requirement", "")?;
        Ok(the_answer("built_with_no_requirement"))
    }

    fn with_no_module(
        _view: &dyn Reader,
        _changes: &[Change],
    ) -> Result<reports::functions::WithNoModule, ChecksError> {
        stored("with_no_module", "")?;
        Ok(the_answer("with_no_module").unwrap_or_default())
    }

    fn lives_lower(
        _view: &dyn Reader,
        _views: &dyn Kept,
    ) -> Result<Vec<reports::lives_lower::LivesLower>, ChecksError> {
        stored("lives_lower", "")?;
        Ok(the_answer("lives_lower").unwrap_or_default())
    }

    fn many_functions(
        _view: &dyn Reader,
        _views: &dyn Kept,
    ) -> Result<reports::many_functions::OneBox, ChecksError> {
        stored("many_functions", "")?;
        Ok(the_answer("many_functions").unwrap_or_default())
    }

    fn ended_by_the_write(
        _before: &dyn Reader,
        _after: &dyn Reader,
        _changes: &[Change],
    ) -> Result<Vec<reports::beliefs::Ended>, ChecksError> {
        stored("ended_by_the_write", "")?;
        Ok(the_answer("ended_by_the_write").unwrap_or_default())
    }

    fn happened_by_the_write(
        _before: &dyn Reader,
        _after: &dyn Reader,
        _changes: &[Change],
    ) -> Result<Vec<reports::risks::Happened>, ChecksError> {
        stored("happened_by_the_write", "")?;
        Ok(the_answer("happened_by_the_write").unwrap_or_default())
    }

    fn risks(
        _view: &dyn Reader,
        _views: &dyn Kept,
        increment: Option<&str>,
        _until: checks::Until,
    ) -> Result<reports::risks::Risks, ChecksError> {
        stored("risks", increment.unwrap_or_default())?;
        Ok(the_answer("risks").unwrap_or_default())
    }

    fn no_longer_shown(
        _view: &dyn Reader,
        _views: &dyn Kept,
        _until: checks::Until,
    ) -> Result<Vec<reports::what_checks_show::NoLongerShown>, ChecksError> {
        stored("no_longer_shown", "")?;
        Ok(the_answer("no_longer_shown").unwrap_or_default())
    }

    fn shown_or_claimed(
        _view: &dyn Reader,
        _views: &dyn Kept,
        _until: checks::Until,
    ) -> Result<reports::what_checks_show::ShownOrClaimed, ChecksError> {
        stored("shown_or_claimed", "")?;
        Ok(the_answer("shown_or_claimed").unwrap_or_default())
    }

    fn still_rested_on(
        _view: &dyn Reader,
        _views: &dyn Kept,
        _until: checks::Until,
    ) -> Result<Vec<reports::beliefs::Ended>, ChecksError> {
        stored("still_rested_on", "")?;
        Ok(the_answer("still_rested_on").unwrap_or_default())
    }

    fn not_said_of_requirements(
        _view: &dyn Reader,
        _views: &dyn Kept,
        _until: checks::Until,
    ) -> Result<reports::not_said_of_requirements::NotSaid, ChecksError> {
        stored("not_said_of_requirements", "")?;
        Ok(the_answer("not_said_of_requirements").unwrap_or_default())
    }

    fn numbers_with_no_origin(
        _view: &dyn Reader,
        _views: &dyn Kept,
        _until: checks::Until,
    ) -> Result<Vec<reports::numbers_with_no_origin::NoOrigin>, ChecksError> {
        stored("numbers_with_no_origin", "")?;
        Ok(the_answer("numbers_with_no_origin").unwrap_or_default())
    }

    fn numbers_with_no_origin_of(
        _after: &dyn Reader,
        _changes: &[Change],
    ) -> Result<Vec<reports::numbers_with_no_origin::NoOrigin>, ChecksError> {
        stored("numbers_with_no_origin_of", "")?;
        Ok(the_answer("numbers_with_no_origin_of").unwrap_or_default())
    }

    fn named_in_text(
        _view: &dyn Reader,
        _until: checks::Until,
    ) -> Result<Vec<reports::named_in_text::Names>, ChecksError> {
        stored("named_in_text", "")?;
        Ok(the_answer("named_in_text").unwrap_or_default())
    }

    fn named_in_text_of(
        _after: &dyn Reader,
        _changes: &[Change],
    ) -> Result<Vec<reports::named_in_text::Names>, ChecksError> {
        stored("named_in_text_of", "")?;
        Ok(the_answer("named_in_text_of").unwrap_or_default())
    }

    fn named_in_text_by(
        _view: &dyn Reader,
        _of: &graph::Record,
    ) -> Result<Option<reports::named_in_text::Names>, ChecksError> {
        stored("named_in_text_by", "")?;
        Ok(the_answer("named_in_text_by").unwrap_or_default())
    }

    fn that_name_in_text(
        _view: &dyn Reader,
        _id: &str,
        _candidates: &[(String, String)],
    ) -> Result<Vec<reports::named_in_text::Named>, ChecksError> {
        stored("that_name_in_text", "")?;
        Ok(the_answer("that_name_in_text").unwrap_or_default())
    }

    fn that_name_the_design_pinned(
        _view: &dyn Reader,
        _id: &str,
        _until: checks::Until,
    ) -> Result<Vec<reports::named_in_text::Named>, ChecksError> {
        stored("that_name_the_design_pinned", "")?;
        Ok(the_answer("that_name_the_design_pinned").unwrap_or_default())
    }

    fn settled(
        _before: &dyn Reader,
        _after: &dyn Reader,
        _changes: &[Change],
    ) -> Result<Vec<reports::rests_on::RestsOn>, ChecksError> {
        stored("settled", "")?;
        Ok(the_answer("settled").unwrap_or_default())
    }

    fn answered_of_a_number(
        _view: &dyn Reader,
        _answer_under: &str,
        _named: &[String],
    ) -> Result<Option<(String, String)>, ChecksError> {
        stored("answered_of_a_number", "")?;
        Ok(the_answer("answered_of_a_number").unwrap_or_default())
    }

    fn works_within(
        _view: &dyn Reader,
        _views: &dyn Kept,
        seeds: &[String],
    ) -> Result<reports::works_within::WorksWithin, ChecksError> {
        stored("works_within", &format!("{seeds:?}"))?;
        Ok(the_answer("works_within").unwrap_or_default())
    }

    fn work_elsewhere(
        _view: &dyn Reader,
        _views: &dyn Kept,
    ) -> Result<reports::work_elsewhere::WorkElsewhere, ChecksError> {
        stored("work_elsewhere", "")?;
        Ok(the_answer("work_elsewhere").unwrap_or_default())
    }

    fn written_lower(
        _view: &dyn Reader,
        _changes: &[Change],
    ) -> Result<Vec<reports::lives_lower::LivesLower>, ChecksError> {
        stored("written_lower", "")?;
        Ok(the_answer("written_lower").unwrap_or_default())
    }

    fn holds_a_record(_view: &dyn Reader, seed: &str) -> Result<bool, ChecksError> {
        stored("holds_a_record", seed)?;
        Ok(the_answer("holds_a_record").unwrap_or(true))
    }

    fn region_around(
        _view: &dyn Reader,
        seed: &str,
        depth: usize,
    ) -> Result<BTreeSet<String>, ChecksError> {
        stored("region_around", &format!("{seed} {depth}"))?;
        Ok(the_answer("region_around").unwrap_or_default())
    }

    fn graph_report(
        _view: &dyn Reader,
        _kept: &dyn Kept,
    ) -> Result<reports::graph_report::GraphReport, ChecksError> {
        stored("graph_report", "")?;
        Ok(the_answer("graph_report").unwrap_or_default())
    }

    fn invalidated_verifications(
        _view: &dyn Reader,
        ids: &[&str],
    ) -> Result<Vec<reports::loop_status::InvalidatedCheck>, ChecksError> {
        stored("invalidated_verifications", &format!("{ids:?}"))?;
        Ok(the_answer("invalidated_verifications").unwrap_or_default())
    }

    fn loop_status_for(
        _view: &dyn Reader,
        _kept: &dyn Kept,
        contributor: Option<&str>,
        _until: checks::Until,
    ) -> Result<reports::loop_status::LoopStatus, reports::loop_status::LoopStatusError> {
        stored("loop_status_for", contributor.unwrap_or(""))?;
        Ok(the_answer("loop_status_for").unwrap_or_default())
    }

    fn open_increments(
        _view: &dyn Reader,
        _kept: &dyn Kept,
    ) -> Result<reports::loop_status::OpenIncrements, ChecksError> {
        stored("open_increments", "")?;
        Ok(the_answer("open_increments").unwrap_or_default())
    }

    fn reader_lens(_view: &dyn Reader) -> Result<reports::loop_status::ReaderLens, ChecksError> {
        stored("reader_lens", "")?;
        Ok(the_answer("reader_lens").unwrap_or_default())
    }

    fn change_seeds(_view: &dyn Reader, change: &str) -> Result<Option<Vec<String>>, ChecksError> {
        stored("change_seeds", change)?;
        Ok(the_answer("change_seeds"))
    }

    fn propagate_arriving(
        _view: &dyn Reader,
        _kept: &dyn Kept,
        here: &str,
        from: &str,
        interfaces: &[String],
        max_depth: usize,
    ) -> Result<Option<reports::propagate::Arriving>, ChecksError> {
        stored(
            "propagate_arriving",
            &format!("{here} {from} {interfaces:?} {max_depth}"),
        )?;
        Ok(the_answer("propagate_arriving"))
    }

    fn propagate_from(
        _view: &dyn Reader,
        _kept: &dyn Kept,
        here: &str,
        seeds: &[String],
        max_depth: usize,
    ) -> Result<reports::propagate::BlastRadius, ChecksError> {
        stored("propagate_from", &format!("{here} {seeds:?} {max_depth}"))?;
        Ok(the_answer("propagate_from").unwrap_or_default())
    }

    fn stale_edge_evidence(
        _view: &dyn Reader,
        id: &str,
    ) -> Result<reports::propagate::EdgeProseReport, ChecksError> {
        stored("stale_edge_evidence", id)?;
        Ok(says("stale_edge_evidence"))
    }

    fn open_questions_for(
        _view: &dyn Reader,
        _kept: &dyn Kept,
        asked_of: Option<&str>,
    ) -> Result<Vec<reports::questions::AskedRecord>, ChecksError> {
        stored("open_questions_for", asked_of.unwrap_or(""))?;
        Ok(the_answer("open_questions_for").unwrap_or_default())
    }

    fn turned_refuted(
        _before: &dyn Reader,
        _after: &dyn Reader,
        _changes: &[Change],
    ) -> Result<Vec<Value>, ChecksError> {
        stored("turned_refuted", "")?;
        Ok(the_answer("turned_refuted").unwrap_or_default())
    }

    fn budgets(
        _view: &dyn Reader,
        _kept: &dyn Kept,
    ) -> Result<Vec<reports::budgets::BudgetStands>, ChecksError> {
        stored("budgets", "")?;
        Ok(the_answer("budgets").unwrap_or_default())
    }

    fn budgets_moved(
        _before: &dyn Reader,
        _after: &dyn Reader,
        _changes: &[Change],
    ) -> Result<Vec<reports::budgets::BudgetMoved>, ChecksError> {
        stored("budgets_moved", "")?;
        Ok(the_answer("budgets_moved").unwrap_or_default())
    }

    fn reasoning_report(
        _view: &dyn Reader,
        _kept: &dyn Kept,
        asked: reports::reasoning_report::Asked<'_>,
    ) -> Result<Option<Value>, ChecksError> {
        let of = format!("{:?} {:?} {:?}", asked.claim, asked.limit, asked.offset);
        stored("reasoning_report", &of)?;
        Ok(the_answer("reasoning_report"))
    }

    fn repair_report(
        _view: &dyn Reader,
        _kept: &dyn Kept,
    ) -> Result<reports::repair::RepairReport, ChecksError> {
        stored("repair_report", "")?;
        Ok(says("repair_report"))
    }

    fn said_of_delivery(
        _view: &dyn Reader,
        _kept: &dyn Kept,
        _until: checks::Until,
    ) -> Result<Arc<reports::said_of_delivery::SaidOfDelivery>, ChecksError> {
        stored("said_of_delivery", "")?;
        Ok(the_answer("said_of_delivery").unwrap_or_default())
    }

    fn said_of_delivery_of<'a>(
        _view: &dyn Reader,
        _kept: &dyn Kept,
        ids: impl IntoIterator<Item = &'a str>,
    ) -> Result<reports::said_of_delivery::SaidOfDelivery, ChecksError> {
        let ids: Vec<&str> = ids.into_iter().collect();
        stored("said_of_delivery_of", &format!("{ids:?}"))?;
        Ok(the_answer("said_of_delivery_of").unwrap_or_default())
    }

    fn acknowledgement(
        _view: &dyn Reader,
        id: &str,
    ) -> Result<Option<checks::Acknowledgement>, ChecksError> {
        stored("acknowledgement", id)?;
        Ok(the_answer("acknowledgement"))
    }

    fn together_answer(
        _view: &dyn Reader,
        gap_id: &str,
        affected: &[String],
    ) -> Result<Option<(String, Vec<String>)>, ChecksError> {
        stored("together_answer", &format!("{gap_id} {affected:?}"))?;
        Ok(the_answer("together_answer"))
    }

    fn still_planned_answer(
        _view: &dyn Reader,
        gap_id: &str,
        affected: &[String],
    ) -> Result<Option<String>, ChecksError> {
        stored("still_planned_answer", &format!("{gap_id} {affected:?}"))?;
        Ok(the_answer("still_planned_answer"))
    }

    fn causes_not_looked_for(
        _view: &dyn Reader,
        _kept: &dyn Kept,
        _until: checks::Until,
    ) -> Result<Vec<checks::reports::causes_not_looked_for::Owed>, ChecksError> {
        stored("causes_not_looked_for", "")?;
        Ok(the_answer("causes_not_looked_for").unwrap_or_default())
    }

    fn not_tied(_view: &dyn Reader) -> Result<Vec<reports::not_tied::NotTied>, ChecksError> {
        stored("not_tied", "")?;
        Ok(the_answer("not_tied").unwrap_or_default())
    }

    fn open_now(
        _view: &dyn Reader,
        _kept: &dyn Kept,
        held: Option<&str>,
        _until: checks::Until,
    ) -> Result<reports::open_now::OpenNow, ChecksError> {
        stored("open_now", held.unwrap_or_default())?;
        Ok(the_answer("open_now").unwrap_or_default())
    }

    fn records(_view: &dyn Reader) -> Result<BTreeMap<String, String>, ChecksError> {
        stored("records", "")?;
        Ok(the_answer("records").unwrap_or_default())
    }

    fn drawn(_view: &dyn Reader, _kept: &dyn Kept) -> Result<reports::drawn::Drawn, ChecksError> {
        stored("drawn", "")?;
        Ok(the_answer("drawn").unwrap_or_default())
    }

    fn unclaimed_findings_near(
        _view: &dyn Reader,
        change_event_ids: &[&str],
    ) -> Result<reports::unclaimed::UnclaimedFindings, ChecksError> {
        stored("unclaimed_findings_near", &format!("{change_event_ids:?}"))?;
        Ok(says("unclaimed_findings_near"))
    }

    fn what_next(
        _view: &dyn Reader,
        _kept: &dyn Kept,
        limit: usize,
    ) -> Result<reports::what_next::WhatNext, ChecksError> {
        stored("what_next", &format!("{limit}"))?;
        Ok(says("what_next"))
    }

    fn run_checks(
        _view: &dyn Reader,
        _kept: &dyn Kept,
        _checks_list: &[&dyn checks::Check],
        _until: checks::Until,
        call: &str,
    ) -> Result<checks::Found, ChecksError> {
        stored("run_checks", call)?;
        Ok(the_answer("run_checks").unwrap_or_default())
    }

    /// Every finding stays open, but for what the test wrote out.
    fn set_acknowledged_apart(
        _view: &dyn Reader,
        findings: Vec<checks::Finding>,
    ) -> Result<checks::SetApart, ChecksError> {
        let ids: Vec<&str> = findings.iter().map(|f| f.id.as_str()).collect();
        stored("set_acknowledged_apart", &format!("{ids:?}"))?;
        Ok(
            the_answer("set_acknowledged_apart").unwrap_or(checks::SetApart {
                open: findings,
                acknowledged: vec![],
            }),
        )
    }
}
