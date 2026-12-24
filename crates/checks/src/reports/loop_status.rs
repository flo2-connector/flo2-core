//! What the coherence loop owes (detailed design 7, section 3): `loop_status`'s report, for the whole design or
//! narrowed to what one contributor was asked to settle.
//!
//! The floor first, always, with no time limit: the questions waiting, the decisions put to someone, the
//! capabilities claiming a result with no passing check, the divergences awaiting a disposition, the follow-ups and
//! deferrals, the breaches, the kept outputs owed a re-run, the repairs, the open increments and every check with
//! when it last ran. Then five sections in a fixed order, each only while time is left: the confirmation ledger, the
//! reasoning, whether a real result ever came back, the gaps and the defects. A section not worked out is named in
//! `not_computed` with what it would have filled, its counts read null, and the answer is never clean.
//!
//! The reasoning section carries a fixed reading on a design that holds steps of reasoning, and nothing on one that
//! holds none: flo2-core stores a line of reasoning and does not evaluate it (choice C5, and the owner's word of
//! 2026-12-13). It is counted in neither `clean` nor `next`.
//!
//! Narrowed to a contributor, the answer attributes only what the design attributes to them: the decisions they were
//! asked to settle (an author link with the role `approver`), the gaps on ground they own, and the questions put to
//! them by name. Everything else is named as not attributable, never counted as theirs.
//!
//! Drawn from reflow2 0.105.0's `report.rs` (`LoopStatus`, `LoopSection`, `LOOP_SECTIONS`, `section`,
//! `GapOnOwnedGround`, `QuestionPutTo`, `LoopScope`, `loop_status_for`, `BREACHES_LISTED`, `OWED_LISTED`) and
//! `graph.rs` (`owned_by_contributor`), with its words. What is withdrawn or dropped is owed nothing and lists
//! nothing here (the owner's word of 2026-12-23), where reflow2 scans every record of some types. Where its words name
//! a tool flo2-core does not keep, they are reworded to the kept way or the pointer is left out (the owner's choice
//! of 2026-12-13; interface 10, rule 7 and section 8): the defects line names no tool, a follow-up or deferral is
//! closed with a `draw_edges` item `invalidates`, the deferral line does not point to `frontier`, and a section's
//! own call, where reflow2 names `confirmation_ledger`, `reasoning_report` or `detect_defects`, is `loop_status`
//! with more time. The pointers to `reconcile_artifacts` on the claims never checked, to `reconcile_verification` on
//! the line that no real result ever came back and to `repair_report` on the repairs line were left out until
//! build 5 steps 10, 13 and 15 served them, and are reflow2's again.

pub(crate) mod awaiting;
pub(crate) mod confirm;
pub(crate) mod follow_ups;
pub(crate) mod kept_record;
pub(crate) mod lens;
pub(crate) mod loop_closure;
pub(crate) mod open_increments;
pub(crate) mod owed;
pub(crate) mod recency;
pub(crate) mod repair;

pub use lens::{lens_field, lens_line, reader_lens};
pub use open_increments::{OPEN_INCREMENTS_LISTED, open_increments};
pub use recency::{digest, invalidated_verifications, needing_attention};

use schema::names;
use std::collections::{BTreeSet, HashSet};

use graph::Reader;
use serde::Serialize;
use views::Kept;

use crate::ChecksError;
use crate::gaps::common::{Deferral, into, open_deferrals, out_of, text};
use crate::gaps::open_breaches::{OpenBreach, open_breaches};
use crate::gaps::stands::Stands;
use crate::not_computed::NotComputed;
use crate::reports::questions::open_questions_among;
use crate::reports::what_next::{AssignedDecision, link_has_role};
use crate::run::{Until, run_checks, set_acknowledged_apart};

use crate::gaps::unresolved_drift::is_of_nothing_wanted;
use crate::shared::live_records;
use awaiting::{AwaitingKind, AwaitingWord};
use follow_ups::FollowUp;
use loop_closure::{LoopClosure, LoopClosureState};
use open_increments::OpenIncrements;
use owed::{OwedComputation, RestingOnStale};
use recency::VerificationRecency;
use repair::RepairLine;

/// How many open breaches the answer lists; the count is the whole.
pub(crate) const BREACHES_LISTED: usize = 20;
/// How many owed outputs, and records resting on them, the answer lists; the counts are the whole.
pub(crate) const OWED_LISTED: usize = 20;

/// What a section's call says when no other served call computes it.
const NO_OTHER_CALL: &str =
    "loop_status with a larger `time_budget_ms` (no other call computes it)";

/// One of the five sections worked out under the call's time, in the order they run.
#[derive(Debug)]
pub struct LoopSection {
    /// Its key in `not_computed`.
    pub key: &'static str,
    /// What it is, in words.
    pub what: &'static str,
    /// The fields it fills, null when it is not worked out.
    pub fields: &'static [&'static str],
    /// The call that computes it alone.
    pub call: &'static str,
    /// Where it is asked whether to stop.
    checkpoint: &'static str,
}

/// The five, in order.
pub const LOOP_SECTIONS: [&LoopSection; 5] = [
    &SECTION_LEDGER,
    &SECTION_REASONING,
    &SECTION_LOOP_CLOSURE,
    &SECTION_GAPS,
    &SECTION_DEFECTS,
];

const SECTION_LEDGER: LoopSection = LoopSection {
    key: "confirmation_ledger",
    what: "the confirmation ledger",
    fields: &["unexamined_claims"],
    call: NO_OTHER_CALL,
    checkpoint: "loop_status:confirmation_ledger",
};
const SECTION_REASONING: LoopSection = LoopSection {
    key: "reasoning",
    what: "what the reasoning owes",
    fields: &["reasoning"],
    call: NO_OTHER_CALL,
    checkpoint: "loop_status:reasoning",
};
const SECTION_LOOP_CLOSURE: LoopSection = LoopSection {
    key: "loop_closure",
    what: "whether a real result has ever come back",
    fields: &["loop_closure"],
    call: "loop_status with a larger `time_budget_ms` (no other call computes it)",
    checkpoint: "loop_status:loop_closure",
};
const SECTION_GAPS: LoopSection = LoopSection {
    key: "gaps",
    what: "gap detection",
    fields: &[
        "unsurfaced_gaps",
        "answered_with_open_gap",
        "answered_naming_their_record",
        "gaps_on_owned_ground",
    ],
    call: "detect_gaps (and open_questions for the answered questions whose gap is open)",
    checkpoint: "loop_status:gaps",
};
const SECTION_DEFECTS: LoopSection = LoopSection {
    key: "defects",
    what: "defect detection",
    fields: &["structural_defects"],
    call: NO_OTHER_CALL,
    checkpoint: "loop_status:defects",
};

/// The reasoning section's fixed reading.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ReasoningReading {
    /// How many steps of reasoning the design holds.
    pub steps: usize,
    /// That they are stored and not evaluated.
    pub note: &'static str,
}

/// What the reasoning section says on a design that holds steps.
pub const REASONING_NOTE: &str = "flo2-core stores a line of reasoning and does not evaluate it: no reply works out \
                                  which steps are unconfirmed, which premises are uncited, which claims are shown \
                                  but not proven, or whether a record in a line reads as supported or refuted. \
                                  Not counted in `clean` or `next`.";

/// A gap standing on ground the contributor owns.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GapOnOwnedGround {
    /// The finding.
    pub gap_id: String,
    /// Its title.
    pub title: String,
    /// The records it is about that the contributor owns.
    pub owned_ids: Vec<String>,
}

/// A question put to the contributor by name and not yet answered.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct QuestionPutTo {
    /// The question.
    pub question_id: String,
    /// The wording they are to see.
    pub question: String,
    /// Its batch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub batch: Option<String>,
    /// Its number in the batch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub batch_position: Option<i64>,
}

/// What a narrowed answer covered, and what it could not attribute.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LoopScope {
    /// The contributor asked about.
    pub contributor_id: String,
    /// What is owed design-wide and carries no attribution to a person, with how many.
    pub not_attributable: Vec<String>,
}

/// What the loop owes. The fields, their order and the rules for leaving them out are reflow2's.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LoopStatus {
    /// Open findings about records that no question was asked about; null when the gaps were not worked out.
    pub unsurfaced_gaps: Option<usize>,
    /// Questions waiting on their answer.
    pub unanswered_questions: usize,
    /// Answered questions whose finding is still open; null when the gaps were not worked out.
    pub answered_with_open_gap: Option<usize>,
    /// How many of those name the record that answered them; null when the gaps were not worked out.
    pub answered_naming_their_record: Option<usize>,
    /// Proposed decisions a named person was asked to settle.
    pub unsettled_assigned_decisions: usize,
    /// Open defects; null when the defects were not worked out.
    pub structural_defects: Option<usize>,
    /// Capabilities claiming realized or verified with no passing check.
    pub unproven_capabilities: usize,
    /// Divergences awaiting a disposition.
    pub undispositioned_drift: usize,
    /// Built capabilities never checked against reality; null when the ledger was not worked out.
    pub unexamined_claims: Option<usize>,
    /// How many follow-ups are open.
    pub follow_ups_open: usize,
    /// The open follow-ups, oldest first.
    pub follow_ups: Vec<FollowUp>,
    /// How many deferrals are open.
    pub deferrals_open: usize,
    /// The open deferrals, oldest first.
    pub deferrals: Vec<Deferral>,
    /// How many breaches are open.
    pub breaches_open: usize,
    /// The newest of them, at most [`BREACHES_LISTED`].
    pub breaches: Vec<OpenBreach>,
    /// How many kept outputs are owed a re-run.
    pub computations_owed: usize,
    /// The nearest of them, at most [`OWED_LISTED`].
    pub owed_computations: Vec<OwedComputation>,
    /// How many records rest on an owed output.
    pub stale_number_dependents: usize,
    /// The nearest of them, at most [`OWED_LISTED`].
    pub resting_on_stale_numbers: Vec<RestingOnStale>,
    /// How many live repairs name no finding they answered.
    pub fixes_answering_nothing: usize,
    /// The standing patches and repairs nobody labelled.
    pub repairs: RepairLine,
    /// The open increments, the oldest [`OPEN_INCREMENTS_LISTED`].
    pub open_increments: OpenIncrements,
    /// The debt as to-do lines, most blocking first; empty when the loop is clean.
    pub next: Vec<String>,
    /// Every check with its status and when it last ran. The handler gives their digest.
    pub verifications: Vec<VerificationRecency>,
    /// Whether a real result ever came back; null when it was not worked out.
    pub loop_closure: Option<LoopClosure>,
    /// The fixed reading on reasoning, on a design that holds steps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<ReasoningReading>,
    /// The decisions put to someone.
    pub assigned_decisions: Vec<AssignedDecision>,
    /// The gaps on ground the contributor owns; empty when not narrowed.
    pub gaps_on_owned_ground: Vec<GapOnOwnedGround>,
    /// The questions put to the contributor by name; empty when not narrowed.
    pub questions_put_to_them: Vec<QuestionPutTo>,
    /// Built work awaiting an owner's word; empty when not narrowed.
    pub awaiting_word: Vec<AwaitingWord>,
    /// What a narrowed answer covered.
    pub scope: Option<LoopScope>,
    /// Nothing owed, or, narrowed, nothing owed by that person. Never true while `not_computed` names anything.
    pub clean: bool,
    /// The sections not worked out.
    pub not_computed: Vec<NotComputed>,
}

/// Why the report could not be given.
#[derive(Debug, Clone, PartialEq)]
pub enum LoopStatusError {
    /// No Contributor has the id it was narrowed to.
    NoSuchContributor(String),
    /// Reading failed.
    Checks(ChecksError),
}

impl From<ChecksError> for LoopStatusError {
    fn from(e: ChecksError) -> Self {
        LoopStatusError::Checks(e)
    }
}

impl From<graph::GraphError> for LoopStatusError {
    fn from(e: graph::GraphError) -> Self {
        LoopStatusError::Checks(e.into())
    }
}

/// Run one section: its result, or `None` with the section named in `not_computed` when the call was stopped or its
/// time used before or while it ran.
fn section<T>(
    not_computed: &mut Vec<NotComputed>,
    s: &LoopSection,
    view: &dyn Reader,
    until: Until,
    compute: impl FnOnce() -> Result<Result<T, (String, String)>, ChecksError>,
) -> Result<Option<T>, ChecksError> {
    let entry = |why: &str, started: bool, stopped_at: String| NotComputed {
        section: s.key.to_string(),
        what: s.what.to_string(),
        fields: s.fields.iter().map(|f| f.to_string()).collect(),
        call: s.call.to_string(),
        why: why.to_string(),
        started,
        stopped_at,
    };
    let why_stopped = || {
        if view.is_stopped() {
            "caller_gone"
        } else {
            "budget"
        }
    };
    if view.is_stopped() || until.is_past() {
        not_computed.push(entry(why_stopped(), false, s.checkpoint.to_string()));
        return Ok(None);
    }
    match compute() {
        Ok(Ok(v)) => Ok(Some(v)),
        Ok(Err((why, at))) => {
            not_computed.push(entry(&why, true, at));
            Ok(None)
        }
        Err(ChecksError::Stopped) => {
            not_computed.push(entry(
                why_stopped(),
                true,
                format!("{}:check", s.checkpoint),
            ));
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

/// The records a contributor owns: each with an OWNED_BY link to them (reflow2's `owned_by_contributor`).
fn owned_by_contributor(view: &dyn Reader, id: &str) -> Result<BTreeSet<String>, ChecksError> {
    Ok(into(view, id, names::link::OWNED_BY)?
        .into_iter()
        .map(|l| l.from)
        .collect())
}

/// What the loop owes, for the whole design or narrowed to `contributor` (reflow2's `loop_status_for`).
pub fn loop_status_for(
    view: &dyn Reader,
    views: &dyn Kept,
    contributor: Option<&str>,
    until: Until,
) -> Result<LoopStatus, LoopStatusError> {
    if let Some(id) = contributor
        && view.record(names::record::CONTRIBUTOR, id)?.is_none()
    {
        return Err(LoopStatusError::NoSuchContributor(id.to_string()));
    }
    // The floor, the gaps and the defects between them ask for the links of nearly every record, many times over.
    view.hold_links();
    // ---- The floor ----
    let asked = open_questions_among(view, views, &BTreeSet::new(), None)?;
    let unanswered_questions = asked.len();
    let mut questions_put_to_them: Vec<QuestionPutTo> = match contributor {
        Some(id) => asked
            .iter()
            .filter(|q| q.status == "asked" && q.asked_of.as_deref() == Some(id))
            .map(|q| QuestionPutTo {
                question_id: q.question_id.clone(),
                question: q.question.clone(),
                batch: q.batch.clone(),
                batch_position: q.batch_position,
            })
            .collect(),
        None => Vec::new(),
    };
    questions_put_to_them.sort_by(|a, b| {
        (&a.batch, a.batch_position, &a.question_id).cmp(&(
            &b.batch,
            b.batch_position,
            &b.question_id,
        ))
    });
    let owned = match contributor {
        Some(id) => owned_by_contributor(view, id)?,
        None => BTreeSet::new(),
    };
    let stands = Stands::of(view, Some(views));
    let mut assigned_decisions = Vec::new();
    for dec in view.records_of_type(names::record::DECISION)? {
        let dec = dec?;
        // One that was withdrawn is nobody's to settle, as `what_next` reads it.
        if text(&dec.properties, "status") != Some("proposed") || stands.is_withdrawn(&dec.id)? {
            continue;
        }
        for l in out_of(view, &dec.id, names::link::AUTHORED_BY)? {
            if !link_has_role(&l, "approver") {
                continue;
            }
            if contributor.is_some_and(|want| want != l.to) {
                continue;
            }
            assigned_decisions.push(AssignedDecision::from_approver_link(
                &dec.id,
                text(&dec.properties, "name").unwrap_or_default(),
                &l,
            ));
        }
    }
    let unsettled_assigned_decisions = assigned_decisions.len();
    let mut unproven_capabilities = 0usize;
    for cap in view.records_of_type(names::record::CAPABILITY)? {
        let cap = cap?;
        let claims_built = matches!(
            text(&cap.properties, "status"),
            Some("realized" | "verified")
        );
        // A withdrawn function owes no check (the owner's word of 2026-12-23).
        if claims_built
            && !stands.is_checked_somewhere(&cap.id)?
            && !stands.is_withdrawn(&cap.id)?
        {
            unproven_capabilities += 1;
        }
    }
    let mut undispositioned_drift = 0usize;
    for d in view.records_of_type(names::record::DRIFT_EVENT)? {
        let d = d?;
        if !d
            .properties
            .get("resolved")
            .and_then(graph::Value::as_bool)
            .unwrap_or(false)
            && !is_of_nothing_wanted(stands, &d.id)?
        {
            undispositioned_drift += 1;
        }
    }
    let follow_ups = follow_ups::open_follow_ups(stands)?;
    let follow_ups_open = follow_ups.len();
    let deferrals = open_deferrals(stands)?;
    let deferrals_open = deferrals.len();
    let mut breaches = open_breaches(view, views)?;
    let breaches_open = breaches.len();
    breaches.truncate(BREACHES_LISTED);
    let owed = owed::owed_computations(view, views)?;
    let computations_owed = owed.computations.len();
    let stale_number_dependents = owed.resting_on_stale_numbers.len();
    let mut owed_computations = owed.computations;
    owed_computations.truncate(OWED_LISTED);
    let mut resting_on_stale_numbers = owed.resting_on_stale_numbers;
    resting_on_stale_numbers.truncate(OWED_LISTED);
    let fixes_answering_nothing = repair::fixes_answering_nothing(view, views)?.len();
    let repairs = RepairLine::of(view, views)?;
    let open_increments =
        open_increments::open_increments(view, views)?.listed(OPEN_INCREMENTS_LISTED);
    let verifications = recency::verification_recency(view, views)?;

    // ---- The five sections, each under the call's time ----
    let mut not_computed: Vec<NotComputed> = Vec::new();
    let unexamined_claims = section(&mut not_computed, &SECTION_LEDGER, view, until, || {
        Ok(Ok(confirm::unexamined(view, views)?))
    })?;
    let reasoning = section(&mut not_computed, &SECTION_REASONING, view, until, || {
        let steps = live_records(view, views, names::record::INFERENCE)?.len();
        Ok(Ok((steps > 0).then_some(ReasoningReading {
            steps,
            note: REASONING_NOTE,
        })))
    })?
    .flatten();
    let loop_closure = section(
        &mut not_computed,
        &SECTION_LOOP_CLOSURE,
        view,
        until,
        || Ok(Ok(loop_closure::loop_closure(view, views, until)?)),
    )?;
    let gaps = section(&mut not_computed, &SECTION_GAPS, view, until, || {
        let found = run_checks(view, views, crate::gaps::ALL, until, "detect_gaps")?;
        if let Some(stopped) = found.not_computed.first() {
            return Ok(Err((stopped.why.clone(), stopped.stopped_at.clone())));
        }
        let open = set_acknowledged_apart(view, found.findings)?.open;
        let still_open: BTreeSet<String> = open.iter().map(|g| g.id.clone()).collect();
        let questions = open_questions_among(view, views, &still_open, None)?;
        let surfaced: HashSet<&str> = questions.iter().map(|q| q.gap_id.as_str()).collect();
        let unsurfaced: Vec<_> = open
            .into_iter()
            .filter(|g| !g.affected_ids.is_empty() && !surfaced.contains(g.id.as_str()))
            .collect();
        let answered_with_open_gap = questions.iter().filter(|q| q.status == "answered").count();
        let mut answered_naming_their_record = 0usize;
        for q in questions.iter().filter(|q| q.status == "answered") {
            if !into(view, &q.question_id, names::link::ANSWERS)?.is_empty() {
                answered_naming_their_record += 1;
            }
        }
        let gaps_on_owned_ground: Vec<GapOnOwnedGround> = if owned.is_empty() {
            Vec::new()
        } else {
            unsurfaced
                .iter()
                .filter(|g| g.affected_ids.iter().any(|id| owned.contains(id)))
                .map(|g| GapOnOwnedGround {
                    gap_id: g.id.clone(),
                    title: g.title.clone(),
                    owned_ids: g
                        .affected_ids
                        .iter()
                        .filter(|id| owned.contains(*id))
                        .cloned()
                        .collect(),
                })
                .collect()
        };
        Ok(Ok((
            unsurfaced.len(),
            answered_with_open_gap,
            answered_naming_their_record,
            gaps_on_owned_ground,
        )))
    })?;
    let structural_defects = section(&mut not_computed, &SECTION_DEFECTS, view, until, || {
        let found =
            crate::defects::run_defects(view, views, crate::defects::ALL, until, "loop_status")?;
        if let Some(stopped) = found.not_computed.first() {
            return Ok(Err((stopped.why.clone(), stopped.stopped_at.clone())));
        }
        Ok(Ok(crate::defects::open(view, found.defects)?.len()))
    })?;
    let (unsurfaced_gaps, answered_with_open_gap, answered_naming_their_record) = match &gaps {
        Some((u, a, n, _)) => (Some(*u), Some(*a), Some(*n)),
        None => (None, None, None),
    };
    let gaps_on_owned_ground = gaps.map(|(_, _, _, g)| g).unwrap_or_default();

    // ---- The to-do lines ----
    let mut next = Vec::new();
    if unanswered_questions > 0 {
        next.push(format!(
            "{unanswered_questions} question(s) are waiting on the user — follow up, \
             don't re-ask (open_questions)"
        ));
    }
    if let (Some(answered_with_open_gap), Some(answered_naming_their_record)) =
        (answered_with_open_gap, answered_naming_their_record)
        && answered_with_open_gap > 0
    {
        next.push(format!(
            "{answered_with_open_gap} answered question(s) still have an open gap, \
             {answered_naming_their_record} of which name the record that answered them. \
             An unnamed one is NOT evidence the answer went unwritten — nothing here \
             looks for it: read them (open_questions), and draw `answers` with draw_edges as you \
             write each answer in, so a later session can tell the two apart"
        ));
    }
    if unsettled_assigned_decisions > 0 {
        next.push(format!(
            "{unsettled_assigned_decisions} open decision(s) name someone who was asked \
             to settle them — decide (set_decision_status), or drop the approver if \
             nobody was actually asked"
        ));
    }
    if breaches_open > 0 {
        next.push(format!(
            "{breaches_open} open breach(es) — something the design records as broken \
             and nothing has closed: a defect finding, a limit its own readings exceed, \
             a VIOLATES edge into a limit, or a rule violation ruled must-fix (listed in \
             `breaches`, newest first; each is an `open_breach` gap that says how it \
             closes). Close each one, or rule on its gap if it stands on purpose"
        ));
    }
    if computations_owed > 0 {
        next.push(format!(
            "{computations_owed} kept output(s) owed a re-run or a redraw: an input they used \
             moved since they were made, and {stale_number_dependents} decision(s), limit(s) \
             or check(s) rest on a stale number until they are re-run (listed in \
             `owed_computations` and `resting_on_stale_numbers`, nearest first). Re-run each \
             in its calculator, then register its new version with what it used \
             (set_artifact_checksums, then add_artifact `inputs`); propagate_from on the \
             changed input gives the whole redo list"
        ));
    }
    if let Some(unsurfaced_gaps) = unsurfaced_gaps
        && unsurfaced_gaps > 0
    {
        next.push(format!(
            "{unsurfaced_gaps} open gap(s) have never been put to the user — run \
             detect-and-ask"
        ));
    }
    if let Some(structural_defects) = structural_defects
        && structural_defects > 0
    {
        next.push(format!(
            "{structural_defects} structural defect(s) outstanding"
        ));
    }
    if unproven_capabilities > 0 {
        next.push(format!(
            "{unproven_capabilities} capability(ies) claim realized/verified with no \
             passing check — add or run their Verification"
        ));
    }
    if undispositioned_drift > 0 {
        next.push(format!(
            "{undispositioned_drift} recorded divergence(s) await a disposition \
             (set_artifact_checksums)"
        ));
    }
    if let Some(unexamined_claims) = unexamined_claims
        && unexamined_claims > 0
    {
        next.push(format!(
            "{unexamined_claims} built capability(ies) never checked against reality (reconcile_artifacts)"
        ));
    }
    if follow_ups_open > 0 {
        let count = |t: Option<&str>| follow_ups.iter().filter(|f| f.tag.as_deref() == t).count();
        let (issues, ideas, untagged) = (count(Some("issue")), count(Some("idea")), count(None));
        let other = follow_ups_open - issues - ideas - untagged;
        let other = if other > 0 {
            format!(", {other} otherwise tagged")
        } else {
            String::new()
        };
        next.push(format!(
            "{follow_ups_open} follow-up(s) captured and never revisited ({issues} issue, \
             {ideas} idea, {untagged} untagged{other}) — listed in `follow_ups`, each with \
             `settle_toward`. An issue goes to root-cause, then a finding with a cause or a \
             planned check; an idea to brainstorm or capture-intent; an untagged one is sorted \
             with the person. Close each with INVALIDATES (a `draw_edges` item `invalidates`) from \
             the record that answered it, or `valid_to` on the fact if it simply lapsed"
        ));
    }
    if deferrals_open > 0 {
        next.push(format!(
            "{deferrals_open} part(s) captured structurally with intent deliberately deferred — \
             listed in `deferrals`. Settle each by recovering the intent (adopt Phase 3) and closing \
             the marker: `valid_to` on the fact, or INVALIDATES (a `draw_edges` item `invalidates`) \
             from the record that answered it"
        ));
    }
    let gaps_not_attributable = unsurfaced_gaps
        .unwrap_or(0)
        .saturating_sub(gaps_on_owned_ground.len());
    let scope = contributor.map(|id| {
        let mut not_attributable = Vec::new();
        for (n, what) in [
            (gaps_not_attributable, "open gap(s) on ground nobody owns"),
            (
                unanswered_questions.saturating_sub(questions_put_to_them.len()),
                "question(s) waiting on an answer and not put to them by name",
            ),
            (
                answered_with_open_gap.unwrap_or(0),
                "answered question(s) whose gap is still open",
            ),
            (structural_defects.unwrap_or(0), "structural defect(s)"),
            (
                unproven_capabilities,
                "capability(ies) claiming built with no passing check",
            ),
            (
                undispositioned_drift,
                "recorded divergence(s) awaiting a disposition",
            ),
            (
                unexamined_claims.unwrap_or(0),
                "built capability(ies) never checked against reality",
            ),
            (follow_ups_open, "follow-up(s) captured and never revisited"),
            (deferrals_open, "part(s) with intent deliberately deferred"),
            (breaches_open, "open breach(es)"),
            (computations_owed, "kept output(s) owed a re-run"),
        ] {
            if n > 0 {
                not_attributable.push(format!("{n} {what}"));
            }
        }
        LoopScope {
            contributor_id: id.to_string(),
            not_attributable,
        }
    });
    let awaiting_word = if contributor.is_some() {
        awaiting::awaiting_word(view, views)?
    } else {
        Vec::new()
    };
    if let Some(s) = &scope {
        next.clear();
        if unsettled_assigned_decisions > 0 {
            next.push(format!(
                "{unsettled_assigned_decisions} open decision(s) name {} as the person \
                 asked to settle them — decide (set_decision_status), or drop the \
                 approver if nobody was actually asked. They are listed in \
                 `assigned_decisions`.",
                s.contributor_id
            ));
        } else if questions_put_to_them.is_empty() {
            next.push(format!("Nothing is assigned to {}.", s.contributor_id));
        }
        if !questions_put_to_them.is_empty() {
            next.push(format!(
                "{n} question(s) were put to {who} by name and are waiting on their \
                 answer — listed in `questions_put_to_them`. open_questions(asked_of: \
                 {who}) returns them as the batch they were put in, each with the \
                 evidence it rests on as links to read; record each reply with \
                 answer_question(answered_by: {who}, record: <what it became>).",
                n = questions_put_to_them.len(),
                who = s.contributor_id
            ));
        }
        if !gaps_on_owned_ground.is_empty() {
            next.push(format!(
                "{} open gap(s) stand on ground {} owns — listed in \
                 `gaps_on_owned_ground` with the owned nodes each one touches.",
                gaps_on_owned_ground.len(),
                s.contributor_id
            ));
        }
        if !awaiting_word.is_empty() {
            let requirements = awaiting_word
                .iter()
                .filter(|a| a.kind == AwaitingKind::DeliveredRequirement)
                .count();
            next.push(format!(
                "{n} built item(s) await an owner's word to close: {requirements} proposed \
                 requirement(s) already delivered and {ideas} open idea(s) whose promotion \
                 landed — listed in `awaiting_word`, each with what delivers it and the call \
                 that closes it. A requirement closes with set_requirement_status (`accepted` \
                 if it is the need they want, `met`, or `dropped`; left `proposed` if what \
                 was built does not answer it); an idea with set_decision_status `accepted`, \
                 the owner as approver and what answered it in the rationale. They are \
                 design-wide: nothing records whose word closes them, so they are not \
                 counted as {who}'s and `clean` does not include them. Closing one is the \
                 owner's act, never an agent's.",
                n = awaiting_word.len(),
                ideas = awaiting_word.len() - requirements,
                who = s.contributor_id
            ));
        }
        if !s.not_attributable.is_empty() {
            next.push(format!(
                "The rest of the loop's debt carries no per-person attribution and is \
                 NOT counted as {}'s: {}. Call loop_status without a contributor for \
                 the design-wide picture.",
                s.contributor_id,
                s.not_attributable.join(", ")
            ));
        }
    }
    for (i, n) in not_computed.iter().enumerate() {
        next.insert(i, n.line());
    }
    let clean = not_computed.is_empty()
        && match &scope {
            Some(_) => {
                unsettled_assigned_decisions == 0
                    && gaps_on_owned_ground.is_empty()
                    && questions_put_to_them.is_empty()
            }
            None => next.is_empty(),
        };
    if scope.is_none() {
        if fixes_answering_nothing > 0 {
            next.push(format!(
                "{fixes_answering_nothing} fix(es) (defect_fix or test_failure_fix) name no \
                 finding they answered — revise each with add_change_event's `answers`: the \
                 findings it closed (INVALIDATES is drawn in the same call), or `answers: \
                 []` if it answered none. Not counted against `clean`."
            ));
        }
        if let Some(line) = repairs.line() {
            next.push(line);
        }
        if open_increments.open > 0 {
            next.push(format!(
                "{}. `open_increments` lists the oldest, at most {}, each with how \
                 much of what was scheduled for it is delivered. Mention them at the \
                 start or end of a session, never mid-task; an increment leaves the \
                 list when it is closed. Not counted against `clean`.",
                open_increments.counts_line(),
                OPEN_INCREMENTS_LISTED
            ));
        }
        if let Some(loop_closure) = &loop_closure
            && loop_closure.state == LoopClosureState::NeverClosed
        {
            next.push(format!(
                "NO REAL RESULT HAS EVER COME BACK: {} Not counted against `clean` — feeding \
                 runs back is the owner's choice — but say it when reporting status. The \
                 route in is reconcile_verification with record_events and a detected_at.",
                loop_closure.summary
            ));
        }
    }
    Ok(LoopStatus {
        unsurfaced_gaps,
        unanswered_questions,
        answered_with_open_gap,
        answered_naming_their_record,
        unsettled_assigned_decisions,
        structural_defects,
        unproven_capabilities,
        undispositioned_drift,
        unexamined_claims,
        follow_ups_open,
        follow_ups,
        deferrals_open,
        deferrals,
        breaches_open,
        breaches,
        computations_owed,
        owed_computations,
        stale_number_dependents,
        resting_on_stale_numbers,
        fixes_answering_nothing,
        repairs,
        open_increments,
        next,
        verifications,
        loop_closure,
        reasoning,
        assigned_decisions,
        gaps_on_owned_ground,
        questions_put_to_them,
        awaiting_word,
        scope,
        clean,
        not_computed,
    })
}

/// Whether the design's checks need attention, for the digest: the ids of those neither passing nor superseded.
pub fn attention_ids(status: &LoopStatus) -> Vec<&str> {
    recency::needing_attention(&status.verifications)
}

#[cfg(test)]
mod tests {
    use super::LOOP_SECTIONS;

    #[test]
    fn the_five_sections_run_in_reflow2s_order() {
        let keys: Vec<&str> = LOOP_SECTIONS.iter().map(|s| s.key).collect();
        assert_eq!(
            keys,
            [
                "confirmation_ledger",
                "reasoning",
                "loop_closure",
                "gaps",
                "defects"
            ]
        );
    }
}
