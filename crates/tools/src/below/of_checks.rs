//! What the tools ask of `checks`, as one trait ([`Checks`]), which [`Below`](super::Below) includes: every report and check
//! of it that reads a design. A small function of its arguments alone, a value, an argument type and a constant are used as
//! they are (detailed design 11, section 3, "What the tools ask of the modules below").
//!
//! `checks` reads a line of reasoning a record at a time and remembers what it has read, so what it reads with is a trait of
//! its own, [`ReadsReasoning`]. What it answers there, and in two of its reports, is put on a reply as it is, so nothing is
//! asked of those types but that they can be.

use std::collections::BTreeSet;
use std::fmt::Debug;
use std::sync::Arc;

use checks::{ChecksError, far, reports};
use graph::{Change, ChangeList, GraphError, Link, Reader, Record};
use kinds::common::definitions::ThreadSource;
use serde::Serialize;
use views::Kept;

/// The reasoning of a design as one call asks it, a record or a link at a time. The program's answer is `checks`'
/// `Readings`.
pub trait ReadsReasoning: Debug {
    /// What a record says of its part in a line of reasoning: an object with a field for each part that applies.
    type OfARecord: Serialize;
    /// What a step reads.
    type OfAStep: Serialize;
    /// What the claim that argues for a link reads.
    type OfALink: Serialize;

    /// All that the record says of its part in a line of reasoning, as the design stands.
    fn of_a_record(&self, record: &Record) -> Result<Self::OfARecord, ChecksError>;

    /// What the step reads; none when no step holds the id.
    fn of_a_step(&self, id: &str) -> Result<Option<Self::OfAStep>, ChecksError>;

    /// What the claim reads, in a sentence.
    fn of_a_claim(&self, id: &str) -> Result<String, ChecksError>;

    /// What the claim the link names in `argued_by` reads; none for a link that names none.
    fn of_a_link(&self, link: &Link) -> Result<Option<Self::OfALink>, ChecksError>;
}

/// What a tool asks of `checks`. The program's answer is `AsItRuns`.
pub trait Checks {
    /// What reads a line of reasoning, for as long as one call reads the design.
    type Reasoning<'a>: ReadsReasoning;
    /// A claim or a step that a write turned refuted.
    type Turned: Serialize;
    /// A line of reasoning read back.
    type ReasoningReport: Serialize;

    /// The reasoning of `view`; a batch hands in nothing kept.
    fn reasoning_of<'a>(
        view: &'a dyn Reader,
        kept: Option<&'a dyn Kept>,
    ) -> Result<Self::Reasoning<'a>, ChecksError>;

    /// What each of `records` reads in `design`, whose view this is, for a reference to it in another design, in the
    /// order asked (reflow2's `read_for_another_design`).
    fn read_for_another(
        view: &dyn Reader,
        kept: &dyn Kept,
        design: &str,
        records: &[String],
    ) -> Result<Vec<far::FarReading>, ChecksError>;

    /// Every reference to a record of another design that takes part in this design's reasoning, in order of id.
    fn reasoning_references(
        view: &dyn Reader,
        kept: &dyn Kept,
        every_reference: fn(&dyn Reader) -> Result<Vec<far::Reference>, GraphError>,
    ) -> Result<Arc<Vec<far::Reference>>, ChecksError>;

    /// The delta for the moment `target_id`, a record of `target_type` the caller found (reflow2's `arrival_delta`,
    /// after its two refusals).
    fn arrival_delta(
        view: &dyn Reader,
        kept: &dyn Kept,
        target_type: &str,
        target_id: &str,
    ) -> Result<reports::arrival::ArrivalDelta, ChecksError>;

    /// What is scheduled for the increment `epoch_id` now and not finished (reflow2's `unfinished_items`).
    fn unfinished_items(
        view: &dyn Reader,
        epoch_id: &str,
    ) -> Result<kinds::epoch::close::Unfinished, ChecksError>;

    /// The accepted acknowledgement of the finding `id`, if one stands and no accepted decision has withdrawn it.
    fn acknowledgement(
        view: &dyn Reader,
        id: &str,
    ) -> Result<Option<checks::Acknowledgement>, ChecksError>;

    /// Whether an acknowledgement under `gap_id`, about the records `affected`, is one of the two answers as the
    /// design now stands, and which.
    fn recorded_answer(
        view: &dyn Reader,
        thread: &[ThreadSource],
        gap_id: &str,
        affected: &[String],
    ) -> Result<Option<reports::behind::RecordedAnswer>, ChecksError>;

    /// The records a write made sources to read, from the list of changes of its commit, as `(record type, id)`.
    fn sources_changed(
        view: &dyn Reader,
        thread: &[ThreadSource],
        changes: &ChangeList,
    ) -> Result<Vec<(String, String)>, ChecksError>;

    /// What stands unanswered behind one source, or nothing, read within an allowance of stored items.
    fn unanswered_behind(
        view: &dyn Reader,
        withdrawn: &views::Withdrawn,
        thread: &[ThreadSource],
        source_type: &str,
        source: &str,
        allowance: &mut reports::behind::Allowance,
    ) -> Result<Option<reports::behind::Unanswered>, ChecksError>;

    /// What stands unanswered behind every source of the design.
    fn unanswered_in_design(
        view: &dyn Reader,
        kept: &dyn Kept,
        thread: &[ThreadSource],
        until: checks::Until,
    ) -> Result<Arc<Vec<reports::behind::Unanswered>>, ChecksError>;

    /// The report (reflow2's `closure_report`).
    fn closure_report(
        view: &dyn Reader,
        kept: &dyn Kept,
    ) -> Result<reports::closure::ClosureReport, ChecksError>;

    /// The report over the whole design.
    fn choices_in_doubt(
        view: &dyn Reader,
        kept: &dyn Kept,
    ) -> Result<reports::doubt::DoubtReport, ChecksError>;

    /// The functions a write left built with no requirement behind it, or nothing.
    fn built_with_no_requirement(
        view: &dyn Reader,
        changes: &[Change],
    ) -> Result<Option<reports::functions::BuiltWithNoRequirement>, ChecksError>;

    /// The functions a write made, or took the last part from, that no part provides, in order of id.
    fn with_no_module(
        view: &dyn Reader,
        changes: &[Change],
    ) -> Result<reports::functions::WithNoModule, ChecksError>;

    /// The requirements of this design that may belong wholly to one design below it, in order of id.
    fn lives_lower(
        view: &dyn Reader,
        views: &dyn Kept,
    ) -> Result<Vec<reports::lives_lower::LivesLower>, ChecksError>;

    /// The requirements, decisions and findings a write made that may belong wholly to one design below, by their names.
    fn written_lower(
        view: &dyn Reader,
        changes: &[Change],
    ) -> Result<Vec<reports::lives_lower::LivesLower>, ChecksError>;

    /// Whether `seed` names a record of this design, under any type.
    fn holds_a_record(view: &dyn Reader, seed: &str) -> Result<bool, ChecksError>;

    /// The region of `seed` at `depth`.
    fn region_around(
        view: &dyn Reader,
        seed: &str,
        depth: usize,
    ) -> Result<BTreeSet<String>, ChecksError>;

    /// The report (reflow2's `graph_report`).
    fn graph_report(
        view: &dyn Reader,
        kept: &dyn Kept,
    ) -> Result<reports::graph_report::GraphReport, ChecksError>;

    /// Which increment is current on the design as `view` holds it.
    fn current_increment(
        view: &dyn Reader,
        sent: Option<&str>,
        held: Option<&str>,
    ) -> Result<reports::increment::Current, ChecksError>;

    /// Whether the design itself tells that the increment worked out is the one being worked on.
    fn increment_told_by_the_design(view: &dyn Reader, epoch_id: &str)
    -> Result<bool, ChecksError>;

    /// What is next in the current increment on the design as `view` holds it, or nothing where no increment is open.
    fn next_in_current(
        view: &dyn Reader,
        kept: &dyn Kept,
        held: Option<&str>,
        show: usize,
    ) -> Result<Option<reports::increment::NextInCurrent>, ChecksError>;

    /// The open increments among `open` that a write touched, by id.
    fn increments_touched(
        view: &dyn Reader,
        ids: &BTreeSet<String>,
        events: &BTreeSet<String>,
        open: &[reports::increment::Open],
    ) -> Result<BTreeSet<String>, ChecksError>;

    /// The checks among `ids` that something INVALIDATES, in order of id.
    fn invalidated_verifications(
        view: &dyn Reader,
        ids: &[&str],
    ) -> Result<Vec<reports::loop_status::InvalidatedCheck>, ChecksError>;

    /// What the loop owes, for the whole design or narrowed to `contributor` (reflow2's `loop_status_for`).
    fn loop_status_for(
        view: &dyn Reader,
        kept: &dyn Kept,
        contributor: Option<&str>,
        until: checks::Until,
    ) -> Result<reports::loop_status::LoopStatus, reports::loop_status::LoopStatusError>;

    /// Every open increment (reflow2's `open_increments`).
    fn open_increments(
        view: &dyn Reader,
        kept: &dyn Kept,
    ) -> Result<reports::loop_status::OpenIncrements, ChecksError>;

    /// The design's contributors, sorted into those four.
    fn reader_lens(view: &dyn Reader) -> Result<reports::loop_status::ReaderLens, ChecksError>;

    /// The records a recorded change CHANGED, in the order its links are read.
    fn change_seeds(view: &dyn Reader, change: &str) -> Result<Option<Vec<String>>, ChecksError>;

    /// The open increments the radius of `radius` reaches on the design as `view` holds it, or nothing on a design
    /// with no open increment.
    fn increments_reached(
        view: &dyn Reader,
        kept: &dyn Kept,
        radius: &reports::propagate::BlastRadius,
    ) -> Result<Option<reports::propagate::IncrementsReached>, ChecksError>;

    /// A change from the design `from` carried on into this one (reflow2's `propagate_arriving`).
    fn propagate_arriving(
        view: &dyn Reader,
        kept: &dyn Kept,
        here: &str,
        from: &str,
        interfaces: &[String],
        max_depth: usize,
    ) -> Result<Option<reports::propagate::Arriving>, ChecksError>;

    /// What a change to `seeds` reaches, to `max_depth` links (reflow2's `propagate_from`).
    fn propagate_from(
        view: &dyn Reader,
        kept: &dyn Kept,
        here: &str,
        seeds: &[String],
        max_depth: usize,
    ) -> Result<reports::propagate::BlastRadius, ChecksError>;

    /// The links touching `id` whose note still uses words the record has dropped since its latest snapshot.
    fn stale_edge_evidence(
        view: &dyn Reader,
        id: &str,
    ) -> Result<reports::propagate::EdgeProseReport, ChecksError>;

    /// The open questions, or those put to `asked_of` (reflow2's `open_questions_for`).
    fn open_questions_for(
        view: &dyn Reader,
        kept: &dyn Kept,
        asked_of: Option<&str>,
    ) -> Result<Vec<reports::questions::AskedRecord>, ChecksError>;

    /// What the changes a batch made turned refuted, defeated or conceded, in order of id.
    fn turned_refuted(
        before: &dyn Reader,
        after: &dyn Reader,
        changes: &[Change],
    ) -> Result<Vec<Self::Turned>, ChecksError>;

    /// The line of reasoning read back.
    fn reasoning_report(
        view: &dyn Reader,
        kept: &dyn Kept,
        asked: reports::reasoning_report::Asked<'_>,
    ) -> Result<Option<Self::ReasoningReport>, ChecksError>;

    /// The report over the live repairs.
    fn repair_report(
        view: &dyn Reader,
        kept: &dyn Kept,
    ) -> Result<reports::repair::RepairReport, ChecksError>;

    /// What is not said of the delivery of the whole design.
    fn said_of_delivery(
        view: &dyn Reader,
        kept: &dyn Kept,
        until: checks::Until,
    ) -> Result<Arc<reports::said_of_delivery::SaidOfDelivery>, ChecksError>;

    /// What is not said of the delivery of these records, those of them that are requirements, read as
    /// `arrival_delta` reads what is scheduled.
    fn said_of_delivery_of<'a>(
        view: &dyn Reader,
        kept: &dyn Kept,
        ids: impl IntoIterator<Item = &'a str>,
    ) -> Result<reports::said_of_delivery::SaidOfDelivery, ChecksError>;

    /// Whether an acknowledgement under `gap_id`, about the records `affected`, is the answer "together they are all
    /// of it", and of which requirement.
    fn together_answer(
        view: &dyn Reader,
        gap_id: &str,
        affected: &[String],
    ) -> Result<Option<(String, Vec<String>)>, ChecksError>;

    /// Whether an acknowledgement under `gap_id`, about the records `affected`, is the answer "it is still planned", and of
    /// which function.
    fn still_planned_answer(
        view: &dyn Reader,
        gap_id: &str,
        affected: &[String],
    ) -> Result<Option<String>, ChecksError>;

    /// Each step of `ids`, for every open increment it is scheduled for, with what it is missing to read done.
    fn steps_read(
        view: &dyn Reader,
        ids: &[String],
    ) -> Result<Vec<reports::step::Step>, ChecksError>;

    /// The open steps the change `event` touches, but for the ones in `named`.
    fn steps_not_named(
        view: &dyn Reader,
        event: &str,
        named: &std::collections::BTreeSet<String>,
    ) -> Result<Vec<reports::step::Step>, ChecksError>;

    /// The open increments among `ids` with nothing open left, each with how many of its steps are done.
    fn nothing_left(
        view: &dyn Reader,
        ids: &std::collections::BTreeSet<String>,
    ) -> Result<Vec<(String, usize)>, ChecksError>;

    /// The findings of a defect that say their cause was not looked for, in order of id.
    fn causes_not_looked_for(
        view: &dyn Reader,
        kept: &dyn Kept,
        until: checks::Until,
    ) -> Result<Vec<reports::causes_not_looked_for::Owed>, ChecksError>;

    /// The designs that are a part of this one and that no part here is said to be.
    fn not_tied(view: &dyn Reader) -> Result<Vec<reports::not_tied::NotTied>, ChecksError>;

    /// What is open in the design now. `held` is the increment the session said it works on.
    fn open_now(
        view: &dyn Reader,
        kept: &dyn Kept,
        held: Option<&str>,
        until: checks::Until,
    ) -> Result<reports::open_now::OpenNow, ChecksError>;

    /// What is drawn of the design on a page.
    fn drawn(view: &dyn Reader, kept: &dyn Kept) -> Result<reports::drawn::Drawn, ChecksError>;

    /// The open, unclaimed findings near the changes `change_event_ids` (reflow2's `unclaimed_findings_near`).
    fn unclaimed_findings_near(
        view: &dyn Reader,
        change_event_ids: &[&str],
    ) -> Result<reports::unclaimed::UnclaimedFindings, ChecksError>;

    /// Every accepted requirement and idea of the design that is scheduled for nothing.
    fn accepted_unscheduled(
        view: &dyn Reader,
        kept: &dyn Kept,
        show: usize,
        until: checks::Until,
    ) -> Result<Option<reports::unscheduled::AcceptedUnscheduled>, ChecksError>;

    /// Which of the records a write left newly accepted are scheduled for nothing, in order of id.
    fn unscheduled_among(
        view: &dyn Reader,
        accepted: &[(String, String)],
        open: &[reports::increment::Open],
    ) -> Result<Vec<reports::unscheduled::UnscheduledItem>, ChecksError>;

    /// Rank the open decisions into the four bands, `limit` of each (reflow2's `what_next`).
    fn what_next(
        view: &dyn Reader,
        kept: &dyn Kept,
        limit: usize,
    ) -> Result<reports::what_next::WhatNext, ChecksError>;

    /// Run `checks` in order on `view`, sharing one run's results.
    fn run_checks(
        view: &dyn Reader,
        kept: &dyn Kept,
        checks: &[&dyn checks::Check],
        until: checks::Until,
        call: &str,
    ) -> Result<checks::Found, ChecksError>;

    /// Set the acknowledged findings apart from the open ones, keeping the order of each.
    fn set_acknowledged_apart(
        view: &dyn Reader,
        findings: Vec<checks::Finding>,
    ) -> Result<checks::SetApart, ChecksError>;
}
