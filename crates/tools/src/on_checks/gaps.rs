//! The handlers of `detect_gaps`, `acknowledge_gaps` and `gap_to_prompt` (reflow2 0.105.0
//! `crates/reflow2-mcp/src/tools/coherence.rs`, `detect_gaps`, `acknowledge_gaps` and `lift_parks_route`;
//! `tools/ask.rs`, `gap_to_prompt`, `rehydrate_gaps`, `gap_is_gone`, `with_parks_route` and `replayed_gap_id`;
//! `crates/reflow2-core/src/detect.rs`, `GapPrompt` and `GapCandidate::to_prompt`; `agent.rs`, `prompt_id`,
//! `PromptCollector` and `AgentBackend`).
//!
//! `detect_gaps` reads; the other two write through the kinds' units (detailed design 7, choice C3) and first run
//! the checks on the commit their batch writes over. `gap_to_prompt` runs them on every call and reads only the `id`
//! of the finding it is handed (an echo, not an input): its first pass hands back the prompt an agent fills, and its
//! second phrases the question from the agent's answer and records that it was put.
//!
//! `acknowledge_gaps` also records the two answers a person gives in words to what stands unanswered behind a source
//! (the increment "a change leaves something owed", step 2): it takes no argument more and writes what it writes
//! for any finding, and the id it is handed is the answer. Its reply says so in one added field,
//! `recorded_answers`, and only then.
//!
//! `detect_gaps` adds one field to reflow2's reply, `unanswered`: what stands unanswered behind the design's sources,
//! or behind those in scope, each row with the ids of the two answers in words (interface 10, section 11;
//! `crate::unanswered`). It is put on after the reply is held to its size, and is absent when nothing stands
//! unanswered, so the reply is then reflow2's.
//!
//! It adds a second, `delivery_standing`: the requirements that would read delivered if what satisfies them were all of it,
//! each a row once with the question, the ones covered in part, and the checks behind delivered ones that say what they did
//! not show (interface 10, section 11; `crate::delivery_standing`). `acknowledge_gaps` records the answer that several
//! functions are all of it together, under the row's id, and says so in `recorded_answers`.
//!
//! A finding a `parks` ruling can clear is marked `parks: true` in `detect_gaps`' reply, which carries the parking
//! sentence once; the finding `gap_to_prompt` phrases from carries it in its description, on both passes, so the
//! prompt ids still match.

use crate::below::Below;
use graph::CommitView;
use graph::Writer;
use std::collections::{BTreeMap, BTreeSet};
use views::Results;

use checks::reports::beliefs;
use checks::reports::gaps::{DEFAULT_SCOPE_DEPTH, in_scope, parks, parks_route};
use checks::reports::not_said_of_requirements::{Answered, answered};
use checks::reports::risks::{AnsweredOfARisk, answered_of_a_risk};
use checks::{DEFAULT_REPLY_BUDGET_CHARS, Finding, NARROW_WITH_SCOPE, NotComputed, cut_to_size};
use kinds::Refused;
use kinds::common::bulk::{Failure, checked_note, rejected_words};
use kinds::common::definitions::DIRECT_THREAD;
use kinds::decision::acknowledge::Acknowledge;
use kinds::question::PutForFinding;
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::answer::{Answer, Reply};
use crate::delivery_standing;
use crate::one_box;
use crate::served::GivenOf;
use crate::unanswered::{self, Report};
use crate::{looked, work_elsewhere};

/// What `detect_gaps` says when nothing is open.
const NOTHING_OPEN: &str = "no open gap: every anchored gap has been put to the user or accepted — or the design \
     holds nothing yet to have a gap about";

/// Why nothing is listed when a check did not run: never the sentence for a design with nothing open, because a
/// shorter list must not read as a quieter design (interface 6, rule 3). reflow2 fails the whole call instead, so
/// these words are flo2-core's own (interface 10, section 8).
fn not_every_check_ran(not_computed: usize) -> String {
    format!(
        "no gap is listed, and {not_computed} check(s) did not run: `not_computed` names each, and the call that \
         computes it. This is not a design with no open gap"
    )
}

/// The note on acknowledgements that carry nobody's name. reflow2's also says `check_intent_authority` will report
/// them, a tool flo2-core does not keep, so that clause is left out (interface 10, rule 7 and section 8).
const NOBODYS_NAME: &str = "These acknowledgements carry NOBODY'S NAME. Each mints an accepted Decision — settled \
     intent — and `rule:design-intent-moves-only-on-the-owners-word` says that needs a name. Pass `approver` on each \
     item (the Contributor whose judgement it is) to record it. Recorded anyway rather than refused, as the single-gap \
     form does.";

fn to_usize(n: u64) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX)
}

fn failed(e: impl std::fmt::Display) -> Answer {
    Answer::Failure(e.to_string())
}

/// Mark every finding a `parks` ruling can clear, anywhere in the reply, and add the sentence saying how once when
/// any is marked (reflow2's `lift_parks_route`).
fn lift_parks_route(mut out: Value) -> Value {
    fn mark(v: &mut Value, marked: &mut usize) {
        match v {
            Value::Object(m) => {
                if m.get("gap_source")
                    .and_then(Value::as_str)
                    .is_some_and(parks)
                {
                    m.insert("parks".into(), Value::Bool(true));
                    *marked += 1;
                }
                for x in m.values_mut() {
                    mark(x, marked);
                }
            }
            Value::Array(a) => {
                for x in a {
                    mark(x, marked);
                }
            }
            _ => {}
        }
    }
    let mut marked = 0usize;
    mark(&mut out, &mut marked);
    if marked > 0
        && let Some(obj) = out.as_object_mut()
    {
        obj.insert("parks_route".into(), Value::String(parks_route().into()));
    }
    out
}

/// The open findings of `view`, the checks that did not run or finish, and of each check whether it looked.
fn open_findings<B: Below>(
    view: &dyn CommitView,
    views: &dyn Results,
) -> Result<(Vec<Finding>, Vec<NotComputed>, checks::WhetherLooked), checks::ChecksError> {
    let found = crate::on_checks::findings::<B>(view, views)?;
    Ok((found.open, found.not_computed, found.looked))
}

/// A check that stopped or failed is named in the reply, so a shorter list is never read as a quieter design
/// (interface 6, rule 3). reflow2 fails the whole call instead; the field is absent when every check ran.
fn with_not_computed(mut v: Value, not_computed: Vec<NotComputed>) -> Value {
    if !not_computed.is_empty()
        && let Some(obj) = v.as_object_mut()
    {
        obj.insert("not_computed".into(), json!(not_computed));
    }
    v
}

/// `detect_gaps`: the open findings of the whole design, or of one part of it.
pub(crate) fn detect_gaps<B: Below>(given: &GivenOf<'_, B>, view: &B::View) -> Answer {
    let budget = given
        .budget_chars
        .map_or(DEFAULT_REPLY_BUDGET_CHARS, to_usize);
    let scope = given
        .args
        .get("scope")
        .and_then(Value::as_str)
        .map(str::to_string);
    let depth = given
        .args
        .get("depth")
        .and_then(Value::as_u64)
        .map_or(DEFAULT_SCOPE_DEPTH, to_usize);
    if let Some(seed) = &scope {
        match B::holds_a_record(view, seed) {
            Ok(true) => {}
            Ok(false) => {
                return Answer::BadArguments(kinds::common::fields::not_found("any", seed));
            }
            Err(e) => return failed(e),
        }
    }
    let (open, not_computed, looked) = match open_findings::<B>(view, given.views) {
        Ok(found) => found,
        Err(e) => return failed(e),
    };
    // Whether each check looked (interface 10, section 11): flo2-core's own field, on every reply. It is of the whole
    // design, with a scope too: what a check needs is asked of the design, never of a part of it.
    let looked = looked::field(&looked);
    // What stands unanswered (interface 10, section 11): flo2-core's own field, put on after reflow2's reply is
    // made and held to its size. When nothing stands unanswered it is absent and the reply is reflow2's.
    let unanswered = |region: Option<&BTreeSet<String>>| {
        unanswered::on_a_report::<B>(
            view,
            &*given.views.kept_of(view),
            Report::Gaps,
            region,
            budget,
            checks::Until::none(),
        )
    };
    // What is not said of how much is delivered, put on the same way: the question is asked from here, so every row the
    // field's share of `budget_chars` holds is listed.
    let standing = |region: Option<&BTreeSet<String>>| {
        delivery_standing::on_a_report::<B>(
            view,
            &*given.views.kept_of(view),
            region,
            Some(budget),
            true,
            checks::Until::none(),
        )
    };
    // The questions about how the design is divided, put on the same way: the parts given many functions with no parts
    // inside them, and the functions whose work sits in parts other than their own.
    let of_parts = |region: Option<&BTreeSet<String>>| -> Result<_, checks::ChecksError> {
        let kept = given.views.kept_of(view);
        Ok([
            (
                one_box::FIELD,
                one_box::on_a_report::<B>(view, &*kept, region)?,
            ),
            (
                work_elsewhere::FIELD,
                work_elsewhere::on_a_report::<B>(view, &*kept, region)?,
            ),
        ])
    };
    match scope {
        None => {
            let list = cut_to_size(open, budget, NARROW_WITH_SCOPE);
            let v = match serde_json::to_value(&list) {
                Ok(v) => v,
                Err(e) => return failed(e),
            };
            let because = if not_computed.is_empty() {
                NOTHING_OPEN.to_string()
            } else {
                not_every_check_ran(not_computed.len())
            };
            let field = match unanswered(None) {
                Ok(field) => field,
                Err(e) => return failed(e),
            };
            let answer = Answer::data_or_why(
                with_not_computed(lift_parks_route(v), not_computed),
                &because,
            );
            let of_parts = match of_parts(None) {
                Ok(of_parts) => of_parts,
                Err(e) => return failed(e),
            };
            match standing(None) {
                Ok(standing) => with_fields(answer, field, standing, of_parts, looked),
                Err(e) => failed(e),
            }
        }
        Some(seed) => {
            let region = match B::region_around(view, &seed, depth) {
                Ok(r) => r,
                Err(e) => return failed(e),
            };
            let field = match unanswered(Some(&region)) {
                Ok(field) => field,
                Err(e) => return failed(e),
            };
            let standing = match standing(Some(&region)) {
                Ok(standing) => standing,
                Err(e) => return failed(e),
            };
            let of_parts = match of_parts(Some(&region)) {
                Ok(of_parts) => of_parts,
                Err(e) => return failed(e),
            };
            let scoped = in_scope(open, &seed, depth, &region, budget);
            match serde_json::to_value(&scoped) {
                Ok(v) => with_fields(
                    Answer::data(with_not_computed(lift_parks_route(v), not_computed)),
                    field,
                    standing,
                    of_parts,
                    looked,
                ),
                Err(e) => failed(e),
            }
        }
    }
}

/// `detect_gaps`' answer with the fields `unanswered` and `delivery_standing` and those about parts put on, each when there
/// is one, and `looked` always.
fn with_fields(
    answer: Answer,
    unanswered: Option<Value>,
    standing: Option<Value>,
    of_parts: [(&str, Option<Value>); 2],
    looked: Value,
) -> Answer {
    let Answer::Reply(Reply::Data(mut reply)) = answer else {
        return answer;
    };
    let first = [
        (unanswered::FIELD, unanswered),
        (delivery_standing::FIELD, standing),
        (looked::FIELD, Some(looked)),
    ];
    for (name, field) in first.into_iter().chain(of_parts) {
        if let Some(field) = field {
            reply.insert(name.into(), field);
        }
    }
    Answer::Reply(Reply::Data(reply))
}

/// The function this answer says is meant to have work in a part it is not given to, and that part, when it is that answer and
/// names both.
fn meant_to_be_in<'a>(gap_id: &str, named: &'a [String]) -> Option<(&'a String, &'a String)> {
    let pairs = named
        .iter()
        .flat_map(|function| named.iter().map(move |part| (function, part)));
    pairs
        .into_iter()
        .find(|(function, part)| checks::meant_to_be_in_id(function, part) == gap_id)
}

/// The text of an optional argument, when given.
fn text(args: &Map<String, Value>, field: &str) -> Option<String> {
    args.get(field).and_then(Value::as_str).map(str::to_string)
}

fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// The field flo2-core adds to `acknowledge_gaps`' reply (interface 10, section 11): the acknowledgements of the
/// call that are one of the two answers a person gives in words to what stands unanswered behind a source.
const RECORDED_ANSWERS: &str = "recorded_answers";

/// `acknowledge_gaps`: accept findings the person judged fine, each with its own reason; all of it or none of it.
///
/// An acknowledgement whose id is the one `checks` makes for an item behind a source, or for every item behind
/// it, as the source's words now stand, is one of the two answers in words. It is written as every other is, and
/// the reply names it in `recorded_answers`. A reply with no such acknowledgement holds no such field, so it is
/// reflow2's.
pub(crate) fn acknowledge_gaps<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let items: Vec<Acknowledge> = given
        .args
        .get("gaps")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_object)
                .map(|g| Acknowledge {
                    gap_id: text(g, "gap_id").unwrap_or_default(),
                    affected_ids: strings(g.get("affected_ids")),
                    reason: text(g, "reason").unwrap_or_default(),
                    approver: text(g, "approver"),
                    acted_at: text(g, "acted_at"),
                })
                .collect()
        })
        .unwrap_or_default();
    let check_only = given
        .args
        .get("check_only")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    // An acknowledgement settles by being made; one that names nobody is recorded and said on a person's own
    // machine (the owner's word of 2026-12-13), and behind the trusted gateway with the caller established. Where
    // nothing establishes the caller on a design served for others, the decision unit's rule refuses it, as reflow2
    // refuses it there (build 7 of 8, step 5).
    let unsigned: Vec<String> = items
        .iter()
        .filter(|i| i.approver.is_none())
        .map(|i| i.gap_id.clone())
        .collect();
    let start = batch.mark();
    let mut written = Vec::with_capacity(items.len());
    let mut failures = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let mark = batch.mark();
        match B::record_acknowledgement(batch, item) {
            Ok(id) => written.push(id),
            Err(Refused::Failure(words)) => return Answer::Failure(words),
            Err(Refused::Refusal(error)) => {
                batch.go_back(&mark);
                failures.push(Failure {
                    index,
                    id: item.gap_id.clone(),
                    error,
                });
            }
        }
    }
    if check_only {
        batch.go_back(&start);
        return Answer::data(json!({
            "check_only": true,
            "applied": false,
            "checked": written.len() + failures.len(),
            "would_apply": failures.is_empty(),
            "failures": failures,
            "note": checked_note(&failures),
        }));
    }
    if !failures.is_empty() {
        batch.go_back(&start);
        return Answer::BadArgumentsWithData(
            rejected_words(&failures),
            json!({ "failures": failures }),
        );
    }
    let rows: Vec<Value> = written
        .iter()
        .map(|id| json!({ "decision_id": id }))
        .collect();
    // Which of them answer in words: read through the batch, after its writes, from each item's own list of ids.
    let mut answers: Vec<Value> = Vec::new();
    for (item, id) in items.iter().zip(&written) {
        match B::recorded_answer(&*batch, &DIRECT_THREAD, &item.gap_id, &item.affected_ids) {
            Ok(Some(answer)) => {
                let mut row = json!({
                    "decision_id": id,
                    "source": answer.source,
                    "words_changed_at": answer.words,
                });
                match answer.item {
                    Some(one) => row["item"] = json!(one),
                    None => row["all"] = json!(true),
                }
                answers.push(row);
            }
            // Or it says that the functions of a requirement are all of it together.
            Ok(None) => match B::together_answer(&*batch, &item.gap_id, &item.affected_ids) {
                Ok(Some((requirement, functions))) => answers.push(json!({
                    "decision_id": id,
                    "requirement_id": requirement,
                    "together_all_of_it": functions,
                })),
                // Or that a function whose part is built is still planned, a design of a hub belongs to nothing, or no
                // part here is a design that is a part of this one.
                Ok(None) => {
                    match B::still_planned_answer(&*batch, &item.gap_id, &item.affected_ids) {
                        Ok(None) => {}
                        Ok(Some(function)) => {
                            answers.push(json!({
                                "decision_id": id,
                                "capability_id": function,
                                "still_planned": true,
                            }));
                            continue;
                        }
                        Err(e) => return failed(e),
                    }
                    let mut named = item.affected_ids.iter();
                    if let Some(design) =
                        named.find(|d| checks::belongs_to_nothing_id(d) == item.gap_id)
                    {
                        answers.push(json!({
                            "decision_id": id,
                            "design": design,
                            "belongs_to_nothing": true,
                        }));
                    }
                    let mut named = item.affected_ids.iter();
                    if let Some(design) = named.find(|d| checks::no_part_is_it_id(d) == item.gap_id)
                    {
                        answers.push(json!({
                            "decision_id": id,
                            "design": design,
                            "no_part_is_it": true,
                        }));
                    }
                    // Or that a record that may belong lower belongs here.
                    let mut named = item.affected_ids.iter();
                    if let Some(record) = named.find(|d| checks::belongs_here_id(d) == item.gap_id)
                    {
                        answers.push(json!({
                            "decision_id": id,
                            "node_id": record,
                            "belongs_here": true,
                        }));
                    }
                    // Or that work of a function is meant to sit in another part than its own.
                    if let Some((function, part)) = meant_to_be_in(&item.gap_id, &item.affected_ids)
                    {
                        answers.push(json!({
                            "decision_id": id,
                            "capability_id": function,
                            "meant_to_be_in": part,
                        }));
                    }
                    // Or that a part given many functions is right as one box.
                    let mut named = item.affected_ids.iter();
                    if let Some(part) =
                        named.find(|d| checks::one_box_is_right_id(d) == item.gap_id)
                    {
                        answers.push(json!({
                            "decision_id": id,
                            "component_id": part,
                            "one_box_is_right": true,
                        }));
                    }
                    // Or that a record stands without a belief that is true no longer.
                    if let Some((record, belief)) =
                        beliefs::answered(&item.gap_id, &item.affected_ids)
                    {
                        answers.push(json!({
                            "decision_id": id,
                            "node_id": record,
                            "stands_without": belief,
                        }));
                    }
                    // Or that a risk is taken as it stands: that it needs no owner, no answer or nothing named that it
                    // threatens, or that it is taken into an increment.
                    match answered_of_a_risk(&item.gap_id, &item.affected_ids) {
                        Some(AnsweredOfARisk::NeedsNo(risk, lack)) => answers.push(json!({
                            "decision_id": id,
                            "risk_id": risk,
                            "needs_none": lack.name(),
                        })),
                        Some(AnsweredOfARisk::TakenInto(risk, increment)) => answers.push(json!({
                            "decision_id": id,
                            "risk_id": risk,
                            "taken_into": increment,
                        })),
                        None => {}
                    }
                    // Or that a requirement needs no more said of it, or that the design has no need of its own to state.
                    match answered(&item.gap_id, &item.affected_ids) {
                        Some(Answered::OfRequirement(requirement, what)) => answers.push(json!({
                            "decision_id": id,
                            "requirement_id": requirement,
                            "needs_none": what.name(),
                        })),
                        Some(Answered::StatesNoNeed) => answers.push(json!({
                            "decision_id": id,
                            "states_no_need": true,
                        })),
                        None => {}
                    }
                    // Or that a number a decision states needs no origin, or whose word it is.
                    match B::answered_of_a_number(&*batch, &item.gap_id, &item.affected_ids) {
                        Ok(Some((decision, number))) => answers.push(json!({
                            "decision_id": id,
                            "of_decision": decision,
                            "number": number,
                            "origin_is_answered": true,
                        })),
                        Ok(None) => {}
                        Err(e) => return failed(e),
                    }
                }
                Err(e) => return failed(e),
            },
            Err(e) => return failed(e),
        }
    }
    let mut reply = json!({ "applied": true, "written": rows.len(), "items": rows });
    if !unsigned.is_empty() {
        reply["unattributed"] = json!({ "gap_ids": unsigned, "note": NOBODYS_NAME });
    }
    if !answers.is_empty() {
        reply[RECORDED_ANSWERS] = json!(answers);
    }
    Answer::data(reply)
}

/// The system framing of the request a finding is phrased by.
const SYSTEM: &str = "You help a designer fill gaps in their design by asking clear, constructive questions grounded in \
     their own work, in the register they work in.";

/// The request a finding is phrased by (reflow2's `GapCandidate::to_prompt`), with its words.
fn prompt_for(f: &Finding) -> String {
    format!(
        "Rewrite this design gap as one question the reader can answer, in THEIR vocabulary. Match their domain: keep \
         the words their field uses — a systems engineer wants `interface` and `verification` kept, a clinician wants \
         theirs. Drop only flo2-core's own internal vocabulary (gap-source names, node and edge types), because that is \
         jargon nobody outside this tool shares. Swapping vocabulary is not simplifying, and simplifying is not what \
         is wanted here. Return only the question.\n\nGap: {}\nWhy it matters: {}",
        f.title, f.description
    )
}

/// A prompt's id: a hash of its system framing, its text and whether it expects JSON (reflow2's `prompt_id`).
fn prompt_id(system: &str, prompt: &str, expect_json: bool) -> String {
    format!(
        "{:016x}",
        graph::fnv1a(&format!("{system}\u{1f}{prompt}\u{1f}{expect_json}"))
    )
}

/// One prompt the agent is asked to fill (reflow2's `AgentPrompt`).
#[derive(Debug, Serialize)]
struct AgentPrompt {
    id: String,
    system: Option<String>,
    prompt: String,
    expect_json: bool,
}

/// A finding phrased as a question (reflow2's `GapPrompt`).
#[derive(Debug, Serialize)]
struct GapPrompt {
    context_setter: String,
    question: String,
    hints: Vec<String>,
    candidate_id: String,
    rephrase_degraded: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    degrade_reason: Option<String>,
}

/// The refusal of a finding no longer open, with the reason as data a client can branch on (reflow2's
/// `gap_is_gone`).
fn gap_is_gone(gap_id: &str) -> Answer {
    Answer::BadArgumentsWithData(
        format!(
            "no open gap has the id {gap_id}. The gap you replayed is resolved by ID against a fresh detect_gaps — the \
             text you send back is an echo and is not read — so this means the gap itself was CLOSED or ACKNOWLEDGED \
             since you took it, not that your payload was wrong. Re-run detect_gaps and ask about what is still open."
        ),
        json!({ "reason": "gap_closed", "gap_id": gap_id }),
    )
}

/// `gap_to_prompt`: a finding phrased as a plain question, in two passes, the second recording that it was put.
pub(crate) fn gap_to_prompt<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let args = &given.args;
    let gap_id = match args
        .get("gap")
        .and_then(Value::as_object)
        .and_then(|g| g.get("id"))
        .and_then(Value::as_str)
    {
        Some(id) if !id.trim().is_empty() => id.to_string(),
        _ => {
            return Answer::BadArguments(
                "`gap` needs the gap's `id` (`gap:…`, as detect_gaps returned it) — it is the only field read; the \
                 server resolves the rest afresh. Pass the row as detect_gaps gave it, or just {\"id\": \"gap:…\"}."
                    .into(),
            );
        }
    };
    let open = match open_findings::<B>(B::before(batch), given.views) {
        Ok((open, _, _)) => open,
        Err(e) => return failed(e),
    };
    let Some(mut gap) = open.into_iter().find(|f| f.id == gap_id) else {
        return gap_is_gone(&gap_id);
    };
    if parks(gap.gap_source.as_str()) {
        gap.description = format!("{} {}", gap.description, parks_route());
    }
    let prompt = prompt_for(&gap);
    let id = prompt_id(SYSTEM, &prompt, false);
    let answers: BTreeMap<String, String> = args
        .get("answers")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_object)
                .filter_map(|x| Some((text(x, "id")?, text(x, "text")?)))
                .collect()
        })
        .unwrap_or_default();
    if answers.is_empty() {
        return Answer::data(json!({
            "status": "needs_llm",
            "prompts": [AgentPrompt {
                id,
                system: Some(SYSTEM.into()),
                prompt,
                expect_json: false,
            }],
            "gap": { "id": gap.id, "title": gap.title, "why": gap.description },
        }));
    }
    let phrased = match answers.get(&id) {
        Some(answer) => GapPrompt {
            context_setter: gap.title.clone(),
            question: answer.trim().to_string(),
            hints: Vec::new(),
            candidate_id: gap.id.clone(),
            rephrase_degraded: false,
            degrade_reason: None,
        },
        None => GapPrompt {
            context_setter: gap.title.clone(),
            question: gap.description.clone(),
            hints: Vec::new(),
            candidate_id: gap.id.clone(),
            rephrase_degraded: true,
            degrade_reason: Some(format!(
                "LLM backend error: no ambient-agent answer for prompt id {id}: prepare/serve desync (the op issued a \
                 prompt the agent was not asked to fill). The commonest cause is EDITING THE PAYLOAD BETWEEN THE TWO \
                 PASSES: the id is a hash of the prompt text, the prompt text is built from the gap's own title and \
                 description, so trimming either one re-keys every answer you are sending back. Replay the object \
                 from the prepare pass unchanged."
            )),
        },
    };
    let unused: Vec<String> = answers
        .keys()
        .filter(|k| **k != id)
        .cloned()
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect();
    let put = PutForFinding {
        gap_id: gap.id.clone(),
        affected_ids: gap.affected_ids.clone(),
        question: phrased.question.clone(),
        prompt_id: None,
        context_setter: Some(phrased.context_setter.clone()),
        asked_at: text(args, "asked_at"),
        rephrase_degraded: phrased.rephrase_degraded,
        asked_of: text(args, "asked_of"),
        batch: text(args, "batch"),
        evidence: strings(args.get("evidence")),
    };
    let question_id = match B::record_put_for_finding(batch, &put) {
        Ok(id) => id,
        Err(Refused::Refusal(words)) => return Answer::BadArguments(words),
        Err(Refused::Failure(words)) => return Answer::Failure(words),
    };
    let mut reply = json!({ "status": "ok", "prompt": phrased, "question_id": question_id });
    if !unused.is_empty() {
        reply["unused_answers_note"] = json!(format!(
            "{} answer(s) you supplied were never requested by this gap. An answer is matched by an id hashed from \
             the prompt text, and that text is built from the gap's own title and description — so an edited gap \
             re-keys every answer. Replay the gap object from the prepare pass unchanged.",
            unused.len()
        ));
        reply["unused_answers"] = json!(unused);
    }
    Answer::data(reply)
}
