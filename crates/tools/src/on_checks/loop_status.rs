//! `loop_status`' and `open_questions`' handlers (reflow2 0.105.0 `crates/reflow2-mcp/src/tools/coherence.rs`,
//! `loop_status`, and `tools/ask.rs`, `open_questions`): the report of [`checks::reports::loop_status`], with what
//! the handler adds beside it.
//!
//! `loop_status` adds: the checks' digest in place of the list; `served_by`, the program's version and whether its
//! file was replaced since it started, as `host` found it, with a line leading `next` when it was or when that could
//! not be told; the session's counts, with a line when a session that may write has read 25 times and written
//! nothing; the lens; the time the call was given and spent. Then the reply is held to its size. reflow2's other
//! blocks read outside the design or keep records flo2-core does not keep, and are not carried (interface 10,
//! section 8; detailed design 7, choice C4): `behind_record`, `repaired_on_open`, `identity_on_open`,
//! `search_index_rebuilt_on_open`, `auto_export`, `artifacts`, `nudge`, the upstream and the saved-copy blocks.
//! `since_export` is an argument still, and answers that it is not computed.
//!
//! One field of `loop_status`'s reply is flo2-core's own, `accepted_unscheduled`: the requirements and ideas that
//! are accepted and scheduled for nothing, on a design with an open increment (interface 10, section 11;
//! `crate::on_planning`). It is put on after the reply is held to its size, so the reply without it is the reply
//! as it was.
//!
//! A second field is flo2-core's own, `unanswered`: what stands unanswered behind the design's sources, and that the
//! design does not read clean while anything does (interface 10, section 11; `crate::unanswered`). It is put on
//! last, and `clean` is false while it is there: the one member of reflow2's reply it moves.
//!
//! A third is flo2-core's own, `carriers_overdue`: whether the comparison of the registered files with the design or
//! the feeding back of test results has not run for more than ten change records (`crate::carriers`). It too makes
//! `clean` false, and is absent when neither is overdue.
//!
//! A fourth is flo2-core's own, `delivery_standing`: the requirements that read as not said or as covered in part, and the
//! checks behind delivered ones that say what they did not show (`crate::delivery_standing`). It is absent when there is
//! nothing to say, and says nothing of `clean`.
//!
//! `members_unlinked` is reflow2's, with its line in `next`: a design this one pins whose relation nobody stated, or that it
//! uses across no interface a change could follow. It reads this design's own pins. One is left out that reflow2 names:
//! where another design the call may read already says the pinned one is a part of it, that question is answered there. One
//! whose design has no place at all is left out too: the line on it asks the same, and more.
//!
//! A fifth is flo2-core's own, `stands_to_others`: which designs name this one, which of a hub's designs none names, and
//! which design is a part of this one while no part here is said to be it (`crate::stands_to_others`). `clean` is false
//! while one waits for an answer, or was not read and it could matter.
//!
//! A sixth is flo2-core's own, `open_now`: what is open now, in this design, or in each design of a hub when the call runs on
//! the hub itself (`crate::open_now`). It says nothing of `clean`.
//!
//! A seventh is flo2-core's own, `exported_file`: how the file the design was last exported to stands to it
//! (`crate::exported_file`). `clean` is false while that file is behind the design, or cannot be read.
//!
//! `open_questions` lists the questions put and not settled; an empty list always says whether the loop is owed
//! anything else, as reflow2's does.

use crate::below::Below;
use schema::names;
use std::time::Duration;
use views::Results;

use hub::place::Places;
use serde_json::{Value, json};

use checks::reports::loop_status::{
    LOOP_SECTIONS, LoopStatus, LoopStatusError, attention_ids, digest, lens_field,
};
use checks::{ChecksError, Until};
use graph::Reader;

use crate::answer::Answer;
use crate::answer::budget::{
    DEFAULT_REPLY_BUDGET_CHARS, bound_reply_list_first, bound_reply_sampling,
};
use crate::served::{GivenOf, Session};
use crate::stands_to_others;
use crate::unanswered::{self, Report};

/// How long `loop_status` may take when the call names no time (reflow2's `DEFAULT_MS`).
pub(crate) const DEFAULT_MS: u64 = 20_000;

/// A session that may write and has read this often with no write is told a finding is owed.
pub(crate) const READS_BEFORE_A_WRITE_IS_OWED: u64 = 25;

/// What `served_by.stale_note` says when the program's file was replaced (reflow2's `STALE_NOTE`, its refresh
/// reworded: flo2-core has no shared daemon to stop, so restarting the server is the refresh).
pub const STALE_NOTE: &str = "STALE: this server's program file has been replaced since it started, so every \
     computed rollup it returns came from code that is no longer on disk. Graph WRITES are unaffected (the store is \
     the store). TO REFRESH: restart the server, then make any tool call.";

/// What `served_by.stale_note` says when it could not be told (reflow2's `UNKNOWN_NOTE`, with the one check
/// flo2-core makes).
pub(crate) const UNKNOWN_NOTE: &str = "unknown: /proc/self/exe is unreadable, so the check could not run. Unknown is not \
     `false` — this server cannot tell you whether it is current, so verify the running version another way before \
     trusting a rollup.";

/// The line leading `next` when the program's file was replaced (reflow2's `STALE_NEXT`, reworded as the note is).
pub const STALE_NEXT: &str = "THE SERVER ANSWERING THIS IS NOT THE PROGRAM ON DISK — every computed rollup here \
     came from code that has been replaced. Graph WRITES are unaffected. Restart the server, then make any tool \
     call. See `served_by.stale_note`.";

/// The line leading `next` when it could not be told (reflow2's `UNKNOWN_NEXT`).
pub const UNKNOWN_NEXT: &str = "This server CANNOT TELL whether it is still the binary it started from (/proc \
     unreadable — non-Linux or restricted). Unknown is not `false`: verify the running build another way before \
     trusting a rollup. See `served_by.stale_note`.";

/// What `loop_status` says the reply's lists hold when they were cut (reflow2's words).
const BOUND_HINT: &str = "Each list is counted beside it (`breaches_open`, `next`). Read a row in full with \
     get_node on its id, the breaches with detect_gaps, or pass a larger budget_chars.";

/// What `open_questions` says its list holds when it was cut (reflow2's `MORE`).
const MORE: &str = "Read one question's gap in full with get_node on its gap or question id, or pass `asked_of` to \
     read one person's batch.";

/// The time a call was given: the call's own `time_budget_ms`, else [`DEFAULT_MS`], counted from when it arrived.
#[derive(Debug, Clone, Copy)]
struct CallTime {
    budget_ms: u64,
    by_argument: bool,
    arrived: std::time::Instant,
}

impl CallTime {
    fn of<B: Below>(given: &GivenOf<'_, B>, asked: Option<u64>) -> Self {
        Self {
            budget_ms: asked.unwrap_or(DEFAULT_MS),
            by_argument: asked.is_some(),
            arrived: given.session.arrived,
        }
    }

    fn until(&self) -> Until {
        Until(
            self.arrived
                .checked_add(Duration::from_millis(self.budget_ms)),
        )
    }

    /// The `time_budget` block (reflow2's `CallBudget::block`). A server-wide time is not carried, so `set_by` is
    /// `argument` or `default`.
    fn block(&self, status: &LoopStatus) -> Value {
        let mut b = json!({
            "budget_ms": self.budget_ms,
            "set_by": if self.by_argument { "argument" } else { "default" },
            "elapsed_ms": u64::try_from(self.arrived.elapsed().as_millis()).unwrap_or(u64::MAX),
            "complete": status.not_computed.is_empty(),
        });
        if !status.not_computed.is_empty() {
            b["note"] = json!(format!(
                "This answer is PARTIAL: {} of the {} whole-design analyses were not computed \
                 within the budget (or the caller gave up), named in `not_computed` with the call \
                 that computes each alone. Their counts read null, never zero, and the answer is \
                 not clean. The floor and the analyses before them were computed in full.",
                status.not_computed.len(),
                LOOP_SECTIONS.len()
            ));
        }
        b
    }
}

/// The answer when the report could not be given.
fn refused(e: LoopStatusError) -> Answer {
    match e {
        LoopStatusError::NoSuchContributor(id) => Answer::BadArguments(
            kinds::common::fields::not_found(names::record::CONTRIBUTOR, &id),
        ),
        LoopStatusError::Checks(e) => Answer::Failure(e.to_string()),
    }
}

/// The `served_by` block, and the line it puts first in `next` when the program is not known to be current.
pub(crate) fn served_by(session: &Session) -> (Value, Option<&'static str>) {
    let mut block = json!({
        "flo2_core_version": session.program_version,
        "stale": session.program_stale,
    });
    match session.program_stale {
        Some(false) => (block, None),
        Some(true) => {
            block["stale_note"] = json!(STALE_NOTE);
            (block, Some(STALE_NEXT))
        }
        None => {
            block["stale_note"] = json!(UNKNOWN_NOTE);
            (block, Some(UNKNOWN_NEXT))
        }
    }
}

/// The `session` block, and the line it puts first in `next` when a finding is owed (reflow2's words).
fn session_block(session: &Session) -> (Value, Option<String>) {
    let (reads, writes) = (session.reads, session.writes);
    let owed = !session.read_only && writes == 0 && reads >= READS_BEFORE_A_WRITE_IS_OWED;
    let line = owed.then(|| {
        format!(
            "THIS SESSION: {reads} read(s) of the design and no write. A finding is \
             the agent's own observation and needs no permission — if this session \
             has noticed anything (a contradiction, a number, a cause), record_finding \
             writes it now, before the next answer; a session that reads for an hour \
             and writes nothing looks clean to every other signal here."
        )
    });
    let counted = reads + writes > 1;
    let mut b = json!({
        "seat": session.seat.clone().unwrap_or_default(),
        "reads": reads,
        "writes": writes,
        "read_only": session.read_only,
        "reads_before_a_write_is_owed": READS_BEFORE_A_WRITE_IS_OWED,
        "counted": counted,
    });
    if !counted {
        // Where a seat is named the caller is counted, not the server, and others may have called it before.
        let none_seen = match &session.seat {
            Some(_) => {
                "this connection has carried at most one call of this caller before this one"
            }
            None => "this server instance has seen no call before this one",
        };
        b["note"] = json!(format!(
            "{none_seen}, so it \
             cannot count the session: a gateway or a per-request transport \
             may start one per call. `reads` and `writes` here say nothing \
             about what the session wrote."
        ));
    }
    (b, line)
}

/// `loop_status`: what the coherence loop owes.
///
/// `places` is what the other designs this call may read say of one another, where it can reach any.
pub(crate) fn loop_status<B: Below>(
    given: &GivenOf<'_, B>,
    view: &B::View,
    places: Option<&Places>,
) -> Answer {
    let contributor = given.args.get("contributor_id").and_then(Value::as_str);
    let time = CallTime::of(
        given,
        given.args.get("time_budget_ms").and_then(Value::as_u64),
    );
    let status =
        match B::loop_status_for(view, &*given.views.kept_of(view), contributor, time.until()) {
            Ok(status) => status,
            Err(e) => return refused(e),
        };
    let mut payload = match serde_json::to_value(&status) {
        Ok(v) => v,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let invalidated = match B::invalidated_verifications(view, &attention_ids(&status)) {
        Ok(i) => i,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let verifications = match digest(&status.verifications, &invalidated) {
        Ok(d) => d,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let lens = match B::reader_lens(view) {
        Ok(lens) => Some(lens_field(&lens)),
        // A lens that could withhold the debt would trade a reminder for an outage (reflow2's rule).
        Err(_) => None,
    };
    let Some(obj) = payload.as_object_mut() else {
        return Answer::Failure("the report is not an object".into());
    };
    obj.insert("verifications".into(), verifications);
    if let Some(words) = crate::on_planning::NOT_HERE {
        obj.insert("open_increments".into(), words.into());
    }
    let (served, stale_line) = served_by(&given.session);
    let (session, session_line) = session_block(&given.session);
    if let Some(next) = obj.get_mut("next").and_then(Value::as_array_mut) {
        if let Some(line) = stale_line {
            next.insert(0, json!(line));
        }
        if let Some(line) = session_line {
            next.insert(0, json!(line));
        }
    }
    let here = given.design.id.as_str();
    let unlinked = match unlinked::<B>(view, here, places) {
        Ok(unlinked) => unlinked,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let not_tied = match B::not_tied(view) {
        Ok(not_tied) => not_tied,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let lower = match B::lives_lower(view, &*given.views.kept_of(view)) {
        Ok(lower) => lower,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    if let Some(next) = obj.get_mut("next").and_then(Value::as_array_mut) {
        next.extend(unlinked.iter().map(|line| json!(line)));
        let lines = stands_to_others::lines(places, &not_tied, &lower, here);
        next.extend(lines.into_iter().map(Value::String));
    }
    if !unlinked.is_empty() {
        obj.insert(MEMBERS_UNLINKED.into(), json!(unlinked));
    }
    obj.insert("served_by".into(), served);
    obj.insert("session".into(), session);
    if let Some(lens) = lens {
        obj.insert("lens".into(), json!(lens));
    }
    if given.args.get("since_export").and_then(Value::as_bool) == Some(true) {
        obj.insert(
            "since_export_unavailable".into(),
            json!(
                "not computed: flo2-core does not list what the design holds that its last exported file does \
                 not, so what this session introduced cannot be told from it. `exported_file` says whether that file \
                 is behind"
            ),
        );
    }
    obj.insert("time_budget".into(), time.block(&status));
    let budget = given.budget_chars.map_or(DEFAULT_REPLY_BUDGET_CHARS, |n| {
        usize::try_from(n).unwrap_or(usize::MAX)
    });
    let mut reply = bound_reply_list_first(
        payload,
        budget,
        "awaiting_word",
        &["next", "not_computed"],
        BOUND_HINT,
    );
    // What is accepted and scheduled for nothing (interface 10, section 11): flo2-core's own field, put on after
    // reflow2's reply is held to its size, and read last, with what is left of the call's time. On a design with
    // no open increment nothing is asked and the reply is reflow2's.
    if status.open_increments.open > 0 {
        match crate::on_planning::on_a_report::<B>(
            view,
            &*given.views.kept_of(view),
            false,
            time.until(),
        ) {
            Ok(Some(field)) => {
                if let Some(reply) = reply.as_object_mut() {
                    reply.insert(crate::on_planning::UNSCHEDULED.into(), field);
                }
            }
            Ok(None) => {}
            Err(e) => return Answer::Failure(e.to_string()),
        }
    }
    // What stands unanswered (interface 10, section 11): flo2-core's own field, put on last, with what is left of
    // the call's time. The design does not read clean while it is there. When nothing stands unanswered the field is
    // absent.
    match unanswered::on_a_report::<B>(
        view,
        &*given.views.kept_of(view),
        Report::Loop,
        None,
        budget,
        time.until(),
    ) {
        Ok(field) => unanswered::put_on(&mut reply, unanswered::FIELD, field),
        Err(e) => return Answer::Failure(e.to_string()),
    }
    // Whether a carrier back from the build is overdue (interface 10, section 11): flo2-core's own field, put on
    // last, outside `budget_chars`. It reads the view's marks, one stored item, and does not stop for the call's
    // time. When neither carrier is overdue the field is absent.
    match crate::carriers::on_the_loop::<B>(view) {
        Ok(field) => unanswered::put_on(&mut reply, crate::carriers::FIELD, field),
        Err(e) => return Answer::Failure(e.to_string()),
    }
    // The defects whose cause nobody has looked for (interface 10, section 11): flo2-core's own field, with what is left of
    // the call's time. When none is owed the field is absent.
    match crate::causes_not_looked_for::on_the_loop::<B>(
        view,
        &*given.views.kept_of(view),
        time.until(),
    ) {
        Ok(field) => unanswered::put_on(&mut reply, crate::causes_not_looked_for::FIELD, field),
        Err(e) => return Answer::Failure(e.to_string()),
    }
    // What a failed run took back, and what is shown and what only claimed (interface 10, section 11): flo2-core's own fields.
    match crate::what_checks_show::on_a_report::<B>(view, &*given.views.kept_of(view), time.until())
    {
        Ok(fields) => {
            for (name, field) in fields {
                unanswered::put_on(&mut reply, name, field);
            }
        }
        Err(e) => return Answer::Failure(e.to_string()),
    }
    // Whether each gap check looked (interface 10, section 11): flo2-core's own field, on every reply. Where the call's time
    // ended first, the checks it did not reach are counted as not finished.
    match crate::looked::on_a_report::<B>(view, &*given.views.kept_of(view), time.until()) {
        Ok(field) => unanswered::put_on(&mut reply, crate::looked::FIELD, Some(field)),
        Err(e) => return Answer::Failure(e.to_string()),
    }
    // What still rests on a belief that is true no longer (interface 10, section 11): flo2-core's own field, with what is
    // left of the call's time. When nothing does the field is absent.
    match crate::beliefs::on_the_loop::<B>(view, &*given.views.kept_of(view), time.until()) {
        Ok(field) => unanswered::put_on(&mut reply, crate::beliefs::FIELD, field),
        Err(e) => return Answer::Failure(e.to_string()),
    }
    // What may go wrong and what did (interface 10, section 11): flo2-core's own field, with what is left of the call's time.
    // What a risk that happened threatened keeps the design from reading clean until it is answered for; an open one only asks.
    match risks_now::<B>(given, view, time.until()) {
        Ok(field) => {
            if field.as_ref().is_some_and(crate::risks::is_owed) {
                reply["clean"] = json!(false);
            }
            unanswered::put_on(&mut reply, crate::risks::FIELD, field);
        }
        Err(e) => return Answer::Failure(e.to_string()),
    }
    // How the file the design was last exported to stands to it (interface 10, section 11): flo2-core's own field. It is
    // read whole each time, on a person's own machine only, and is absent when the design was never exported to one.
    let file = match crate::exported_file::on_the_loop::<B>(given, view) {
        Ok(field) => field,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    if crate::exported_file::is_owed(file.as_ref()) {
        reply["clean"] = json!(false);
    }
    unanswered::put_on(&mut reply, crate::exported_file::FIELD, file);
    // Any of the five keeps the design from reading clean (the owner's settled choice, 2026-12-17), a reading the call's
    // time did not reach included, as reflow2 has it for its own. `next` is left as it is: the field says what is owed.
    if [
        unanswered::FIELD,
        crate::carriers::FIELD,
        crate::causes_not_looked_for::FIELD,
        crate::beliefs::FIELD,
        crate::what_checks_show::FAILED,
    ]
    .iter()
    .any(|field| reply.get(field).is_some())
    {
        reply["clean"] = json!(false);
    }
    // What is not said of how much is delivered (interface 10, section 11): flo2-core's own field, with what is left of
    // the call's time. It adds no line to `next` and is not counted against `clean`: nothing is broken, a question waits.
    match crate::delivery_standing::on_a_report::<B>(
        view,
        &*given.views.kept_of(view),
        None,
        Some(budget),
        false,
        time.until(),
    ) {
        Ok(field) => unanswered::put_on(&mut reply, crate::delivery_standing::FIELD, field),
        Err(e) => return Answer::Failure(e.to_string()),
    }
    // The parts given many functions with no parts inside them (interface 10, section 11): flo2-core's own field. It is a
    // question for a person and breaks nothing, so `clean` and `next` stay.
    match crate::one_box::on_a_report::<B>(view, &*given.views.kept_of(view), None) {
        Ok(field) => unanswered::put_on(&mut reply, crate::one_box::FIELD, field),
        Err(e) => return Answer::Failure(e.to_string()),
    }
    // The functions whose work sits in parts other than their own (interface 10, section 11): a question on the same terms.
    match crate::work_elsewhere::on_a_report::<B>(view, &*given.views.kept_of(view), None) {
        Ok(field) => unanswered::put_on(&mut reply, crate::work_elsewhere::FIELD, field),
        Err(e) => return Answer::Failure(e.to_string()),
    }
    // The numbers of decisions that no origin is given for (interface 10, section 11): named until each has one or a person
    // said it needs none, and never a defect, so `clean` and `next` stay.
    match crate::numbers_with_no_origin::on_the_loop::<B>(
        view,
        &*given.views.kept_of(view),
        time.until(),
    ) {
        Ok(field) => unanswered::put_on(&mut reply, crate::numbers_with_no_origin::FIELD, field),
        Err(e) => return Answer::Failure(e.to_string()),
    }
    // What the records name in their text and no link joins (interface 10, section 11): links read from the text, never a
    // defect, so `clean` and `next` stay.
    match crate::named_in_text::on_the_loop::<B>(view, time.until()) {
        Ok(field) => unanswered::put_on(&mut reply, crate::named_in_text::FIELD, field),
        Err(e) => return Answer::Failure(e.to_string()),
    }
    // What the accepted requirements do not say (interface 10, section 11): a count with a few named, asked of a person and
    // never a defect, so `clean` and `next` stay.
    match crate::not_said_of_requirements::on_the_loop::<B>(
        view,
        &*given.views.kept_of(view),
        time.until(),
    ) {
        Ok(field) => unanswered::put_on(&mut reply, crate::not_said_of_requirements::FIELD, field),
        Err(e) => return Answer::Failure(e.to_string()),
    }
    // How the design stands to the others (interface 10, section 11): flo2-core's own field, worked out before the
    // handler ran, with which part a design that is a part of this one is. One that waits for a person's answer makes
    // `clean` false; and where one was not read, whether any waits is not known, which is not clean either.
    if stands_to_others::is_owed(places, &not_tied, here) {
        reply["clean"] = json!(false);
    }
    let field = stands_to_others::field(places, &not_tied, &lower, here);
    unanswered::put_on(&mut reply, stands_to_others::FIELD, field);
    // What is open now (interface 10, section 11): flo2-core's own field, with what is left of the call's time. Each part of
    // it is said elsewhere in the reply, or is a reading of its own that breaks nothing, so `clean` and `next` stay.
    match crate::open_now::on_the_loop::<B>(given, view, places, budget, time.until()) {
        Ok(field) => unanswered::put_on(&mut reply, crate::open_now::FIELD, field),
        Err(e) => return Answer::Failure(e.to_string()),
    }
    // Which designs of a hub the records tie together (interface 10, section 11): flo2-core's own field, added up before the
    // handler ran. Nothing is owed by it, so `clean` and `next` stay.
    let field = crate::designs_tied::on_the_loop(places, here, budget);
    unanswered::put_on(&mut reply, crate::designs_tied::FIELD, field);
    Answer::data(reply)
}

/// What the design's risks ask now, with the increment the session is on.
fn risks_now<B: Below>(
    given: &GivenOf<'_, B>,
    view: &B::View,
    until: Until,
) -> Result<Option<Value>, ChecksError> {
    if view.count_records(Some(names::record::RISK))? == 0 {
        return Ok(None);
    }
    let increment = crate::on_planning::current::<B>(view, given.session.working_on.as_deref())?;
    crate::risks::on_the_loop::<B>(
        view,
        &*given.views.kept_of(view),
        increment.as_deref(),
        until,
    )
}

/// reflow2's field for the designs this one pins that nothing says how they stand to it.
const MEMBERS_UNLINKED: &str = "members_unlinked";

/// What the design's own pins leave unsaid, one line for one question; without a pin whose design another already says is a part
/// of it, or that is asked about as one with no place.
fn unlinked<B: Below>(
    view: &B::View,
    here: &str,
    places: Option<&Places>,
) -> Result<Vec<String>, graph::GraphError> {
    let (mut pins, not_here) = crate::on_hub::pins_and_what_they_miss::<B>(view)?;
    let answered = |design: &str| {
        places.is_some_and(|p| {
            p.is_a_part_elsewhere(design, here)
                || p.not_placed(here).iter().any(|says| says.design == design)
        })
    };
    pins.retain(|pin| {
        let design = pin.graph_id.as_deref().unwrap_or_default().trim();
        !pin.relation.is_empty() || !answered(design)
    });
    Ok(hub::pins::unlinked(&pins, &not_here))
}

/// The one line saying what the loop is owed, for an empty read (reflow2's `read_debt_summary`).
///
/// `ours` is what flo2-core counts beside reflow2's: what stands unanswered, and a carrier that is overdue.
pub(crate) fn read_debt_summary(s: &LoopStatus, ours: Vec<&str>) -> String {
    let mut parts = Vec::new();
    let mut add = |n: usize, label: &str| {
        if n > 0 {
            parts.push(format!("{n} {label}"));
        }
    };
    add(s.unsurfaced_gaps.unwrap_or(0), "gap(s) never asked");
    add(s.unanswered_questions, "question(s) awaiting the user");
    add(
        s.answered_with_open_gap.unwrap_or(0),
        "answered question(s) with an open gap",
    );
    add(
        s.unsettled_assigned_decisions,
        "decision(s) awaiting a named approver",
    );
    add(s.structural_defects.unwrap_or(0), "structural defect(s)");
    add(
        s.unproven_capabilities,
        "capability(ies) claiming built with no check",
    );
    add(s.undispositioned_drift, "drift(s) awaiting disposition");
    add(
        s.unexamined_claims.unwrap_or(0),
        "built capability(ies) never checked",
    );
    add(s.breaches_open, "open breach(es)");
    parts.extend(ours.into_iter().map(str::to_string));
    for n in &s.not_computed {
        parts.push(format!("{} not computed this call", n.what));
    }
    format!(
        "loop owes: {} — run loop_status for the ordered to-do list",
        parts.join(", ")
    )
}

/// What keeps the design from reading clean beside reflow2's own reading, in words for the one line: the fields that make
/// `loop_status`' `clean` false.
fn owed_beside_reflow2s<B: Below>(
    given: &GivenOf<'_, B>,
    view: &B::View,
    places: Option<&Places>,
    until: Until,
) -> Result<Vec<&'static str>, String> {
    let kept = given.views.kept_of(view);
    let mut owed = Vec::new();
    let stands = unanswered::on_a_report::<B>(view, &*kept, Report::Loop, None, usize::MAX, until);
    if stands.map_err(|e| e.to_string())?.is_some() {
        owed.push("what a change of words left unanswered");
    }
    if crate::carriers::on_the_loop::<B>(view)
        .map_err(|e| e.to_string())?
        .is_some()
    {
        owed.push("an overdue comparison with the build");
    }
    if crate::causes_not_looked_for::on_the_loop::<B>(view, &*kept, until)
        .map_err(|e| e.to_string())?
        .is_some()
    {
        owed.push("a defect whose cause nobody has looked for");
    }
    if crate::beliefs::on_the_loop::<B>(view, &*kept, until)
        .map_err(|e| e.to_string())?
        .is_some()
    {
        owed.push("what rests on a belief that is true no longer");
    }
    if crate::what_checks_show::on_a_report::<B>(view, &*kept, until)
        .map_err(|e| e.to_string())?
        .iter()
        .any(|(name, field)| *name == crate::what_checks_show::FAILED && field.is_some())
    {
        owed.push("what a failed check no longer shows to work");
    }
    if risks_now::<B>(given, view, until)
        .map_err(|e| e.to_string())?
        .is_some_and(|field| crate::risks::is_owed(&field))
    {
        owed.push("what a risk that happened threatened");
    }
    let file = crate::exported_file::on_the_loop::<B>(given, view).map_err(|e| e.to_string())?;
    if crate::exported_file::is_owed(file.as_ref()) {
        owed.push("an exported file that is behind the design");
    }
    if let Some(places) = places {
        let here = given.design.id.as_str();
        if !places.not_placed(here).is_empty() {
            owed.push("a design of this hub with no place yet");
        } else if places.is_partial(here) {
            owed.push("a design of this hub that was not read");
        }
    }
    if !B::not_tied(view).map_err(|e| e.to_string())?.is_empty() {
        owed.push("a design that is a part of this one and not said to be any part here");
    }
    Ok(owed)
}

/// `open_questions`: the questions put and not settled, all of them or one addressee's batch. `places` as for
/// [`loop_status`], since an empty list says whether anything else is owed.
pub(crate) fn open_questions<B: Below>(
    given: &GivenOf<'_, B>,
    view: &B::View,
    places: Option<&Places>,
) -> Answer {
    let asked_of = given
        .args
        .get("asked_of")
        .and_then(Value::as_str)
        .map(str::to_string);
    if let Some(who) = &asked_of {
        match B::require_contributor(view, who, "open_questions", "read the questions put to") {
            Ok(Ok(())) => {}
            Ok(Err(words)) => return Answer::Refusal(words),
            Err(e) => return Answer::Failure(e.to_string()),
        }
    }
    let found = match B::open_questions_for(view, &*given.views.kept_of(view), asked_of.as_deref())
    {
        Ok(r) => r,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let empty = found.is_empty();
    // Each row as reflow2 gives it, with `who_acted` beside an answer no agent was recorded for, outside the budget
    // (interface 10, section 11).
    let records = match crate::who_acted::asked_rows::<B>(view, &found) {
        Ok(rows) => rows,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let reply = match &asked_of {
        None => json!({ "count": records.len(), "items": records }),
        Some(who) => {
            let all = match B::open_questions_for(view, &*given.views.kept_of(view), None) {
                Ok(all) => all.len(),
                Err(e) => return Answer::Failure(e.to_string()),
            };
            json!({
                "count": records.len(),
                "items": records,
                "asked_of": who,
                "not_put_to_them": all - records.len(),
            })
        }
    };
    if empty {
        // An empty list is never bare: it says whether anything else is owed, under loop_status' own time.
        let time = CallTime::of(given, None);
        let status = match B::loop_status_for(view, &*given.views.kept_of(view), None, time.until())
        {
            Ok(status) => status,
            Err(e) => return refused(e),
        };
        let ours = match owed_beside_reflow2s(given, view, places, time.until()) {
            Ok(ours) => ours,
            Err(e) => return Answer::Failure(e),
        };
        let hint = if status.clean && ours.is_empty() {
            "nothing here, and the loop is owed nothing else either — this is an all-clear, \
             not an empty list"
                .to_string()
        } else {
            format!(
                "nothing here, but that is not an all-clear — {}",
                read_debt_summary(&status, ours)
            )
        };
        let mut reply = reply;
        reply["loop_hint"] = json!(hint);
        return Answer::data(reply);
    }
    let budget = given.budget_chars.map_or(DEFAULT_REPLY_BUDGET_CHARS, |n| {
        usize::try_from(n).unwrap_or(usize::MAX)
    });
    // The rows are fitted to the budget as reflow2 fits them, and the member is put on those still shown.
    let mut reply = reply;
    let held =
        crate::who_acted::take_off(reply.get_mut("items"), crate::who_acted::question_key, None);
    let mut reply = bound_reply_sampling(reply, budget, MORE);
    crate::who_acted::put_back(
        reply.get_mut("items"),
        crate::who_acted::question_key,
        None,
        held,
    );
    Answer::data(reply)
}
