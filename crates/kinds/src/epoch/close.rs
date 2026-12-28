//! `close_increment`: an increment that will not be finished is closed as `deferred`, `dropped` or `superseded`, on
//! the owner's word, and every unfinished item scheduled for it is answered for.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/close_increment.rs` (`CloseAs`, `LeftoverFate`, `Leftover`,
//! `IncrementClose`, `ClosedIncrement`, `LeftoverOutcome`, `close_increment`, `write_close_record`), the handler
//! in `crates/reflow2-mcp/src/tools/temporal_tools.rs` (`close_increment`) and `CloseIncrementReq` and
//! `LeftoverReq` in `service.rs`, in reflow2's order and words.
//!
//! - **deferred**: still meant, later. Each unfinished item stays with it, moves to another increment, or is
//!   dropped from it. Staying is an answer given for each item, never a default.
//! - **dropped**: no longer meant, with the reason. Each unfinished item moves or is dropped from it.
//! - **superseded**: by another named increment. Each unfinished item moves, most often to that one, or is dropped
//!   from it. Several increments are folded into one by superseding each with it.
//!
//! An item that moves has its schedule link to the closing increment removed and one drawn to the increment named,
//! with the same modality. An item dropped from the increment has that link removed and nothing else: the
//! requirement or capability itself keeps its status. Before an item leaves, the increment's plan is on the record:
//! its latest snapshot holds it as it stands, or the close files one in the arrived epoch `recorded_in` names. So
//! `arrival_delta` on the closed increment reads each item as deferred to where it went or discontinued there.
//!
//! The close writes one change event, of type `scope_change`, that says how the increment closed and what became of
//! every unfinished item, with `CHANGED` links to the increment, to each item that moved or was dropped, and to each
//! increment that received one. The increment keeps only `close_reason` and `superseded_by`, which a reopening
//! clears.
//!
//! Every check runs before the first write, and every problem with the answers is named in one refusal.
//!
//! Which items are unfinished is `checks`' reading, the one `arrival_delta` and the open increments make: delivery
//! is worked out there, and `kinds` may not use `checks`. So the handler asks `checks` and hands the answer in
//! ([`Unfinished`]), as it carries `reconcile`'s results to this module (interface 13, section 2).
//!
//! Where reflow2's refusals point to a tool flo2-core does not keep, they point to what does that work here
//! (interface 10, rule 7 and section 8): to reopen an increment, `add_epoch` with `status: planned`, where reflow2
//! names `set_epoch_status`; and an item still owed in an increment that arrived is moved with a `draw_edges` item
//! `schedule_for`, where reflow2 names the tool `schedule_for`.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use graph::{Expect, Properties, Record, Value, Writer};
use schema::names;
use serde::{Deserialize, Serialize};

use super::is_closed_status;
use crate::common::fields::not_found;
use crate::common::keep_prior::snapshot_state;
use crate::common::owners_word::{approver_must_exist, authored_by};
use crate::typed_links::schedule::{
    ScheduleFor, moment_withdrawn_by, plan_is_recorded, schedule_for, unschedule_on_the_record,
};
use crate::{Refused, checked};

/// `close_increment`'s arguments (reflow2's `CloseIncrementReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloseIncrement {
    #[serde(alias = "id", alias = "node_id")]
    pub epoch_id: String,
    pub how: String,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub superseded_by: Option<String>,
    #[serde(default)]
    pub leftovers: Vec<LeftoverAnswer>,
    #[serde(default)]
    pub recorded_in: Option<String>,
    #[serde(default)]
    pub approver: Option<String>,
    #[serde(default)]
    pub acted_at: Option<String>,
}

/// One unfinished item's answer (reflow2's `LeftoverReq`): `fate` is `stays`, `moves` (with `to`) or `dropped`
/// (with `reason`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeftoverAnswer {
    #[serde(alias = "id")]
    pub item_id: String,
    pub fate: String,
    #[serde(default)]
    pub to: Option<String>,
    #[serde(default)]
    pub reason: Option<String>,
}

/// What is scheduled for an increment and not finished, as `checks` reads it (reflow2's `Unfinished`): each
/// unfinished item as its type, its id and its claim's modality, and how many scheduled items need no answer
/// because they are delivered, were withdrawn (a question by its status, and any item by an accepted decision), or
/// are requirements marked `dropped`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Unfinished {
    pub items: Vec<(String, String, String)>,
    pub delivered: usize,
    pub withdrawn: usize,
    /// Which of the withdrawn an accepted decision has withdrawn, by id; the others are withdrawn questions.
    pub by_a_decision: BTreeSet<String>,
    /// The scheduled requirements marked `dropped`, by id; none of them is counted in `withdrawn`.
    pub dropped: BTreeSet<String>,
    /// Which of the unfinished items would be delivered if what satisfies them were all of it, and nobody has said so
    /// (flo2-core's own reading; interface 10, section 8).
    pub not_said: Vec<String>,
    /// The functions behind an unfinished item, itself where it is one, that are marked `planned` and show nothing of
    /// their own while a part they are allocated to is built and checked, by the item: whether they are built is asked
    /// (flo2-core's own reading; interface 10, section 8).
    pub whether_built: BTreeMap<String, Vec<String>>,
}

/// What a close wrote (reflow2's `ClosedIncrement`), the tool's reply.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Closed {
    pub epoch_id: String,
    /// The increment's new status.
    pub status: &'static str,
    /// The change event recording the close.
    pub change_event_id: String,
    /// The snapshot the close filed of the plan, when it needed one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snapshot_id: Option<String>,
    pub delivered: usize,
    pub withdrawn: usize,
    /// How many of the scheduled requirements were marked `dropped`; absent when none was.
    #[serde(skip_serializing_if = "is_zero")]
    pub dropped: usize,
    /// What became of each unfinished item, in the order given.
    pub leftovers: Vec<LeftoverOutcome>,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// One unfinished item's recorded fate (reflow2's `LeftoverOutcome`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LeftoverOutcome {
    pub item_id: String,
    pub item_type: String,
    /// `stays`, `moves` or `dropped`.
    pub fate: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// What becomes of one unfinished item (reflow2's `LeftoverFate`).
enum Fate {
    Stays,
    Moves(String),
    Dropped(String),
}

/// The status word a way of closing stores, when `how` is one (reflow2's `CloseAs::parse`).
fn closes_as(how: &str) -> Option<&'static str> {
    super::CLOSED_STATUSES.iter().copied().find(|s| *s == how)
}

fn refuse(property: &str, message: String) -> Refused {
    Refused::Refusal(format!(
        "Validation error on {}.{property}: {message}",
        names::record::DESIGN_EPOCH
    ))
}

/// An epoch's status as stored; absent reads as `arrived`, the schema's default (reflow2's `status_of`).
fn status_of(record: &Record) -> &str {
    record
        .properties
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("arrived")
}

fn nonblank(s: Option<&str>) -> Option<&str> {
    s.map(str::trim).filter(|s| !s.is_empty())
}

/// Close a planned increment without it arriving (reflow2's `close_increment`, handler and core): refused, with
/// nothing written, unless every unfinished item is answered for exactly once and every name given resolves.
/// `unfinished` is what `checks` reads as scheduled for `args.epoch_id` and not finished.
pub fn close(
    batch: &mut dyn Writer,
    args: CloseIncrement,
    unfinished: &Unfinished,
) -> Result<Closed, Refused> {
    let tool = "close_increment";
    let epoch_id = args.epoch_id.as_str();
    // The arguments' check against the tool's description refuses a way or a fate outside its list first, so these
    // two are reached only by a caller that skips that check. reflow2's words for the first go on to
    // `set_epoch_status`; `add_epoch` moves an epoch's status here.
    let Some(how) = closes_as(&args.how) else {
        return Err(Refused::Refusal(format!(
            "`{tool}`: `how` is `{}`; an increment closes as deferred, dropped or superseded. To say it HAPPENED, \
             send add_epoch with `status: arrived`.",
            args.how
        )));
    };
    let Some(approver) = args.approver.as_deref().filter(|a| !a.trim().is_empty()) else {
        return Err(Refused::Refusal(format!(
            "`{tool}`: no `approver`, so nothing was written. Closing an increment without it arriving is the \
             owner's word: name the Contributor whose it is."
        )));
    };
    let mut answers: Vec<(&str, Fate)> = Vec::with_capacity(args.leftovers.len());
    for l in &args.leftovers {
        let fate = match l.fate.as_str() {
            "stays" => Fate::Stays,
            "moves" => Fate::Moves(l.to.clone().unwrap_or_default()),
            "dropped" => Fate::Dropped(l.reason.clone().unwrap_or_default()),
            other => {
                return Err(Refused::Refusal(format!(
                    "`{tool}`: '{}' has fate `{other}`; a leftover stays, moves or is dropped.",
                    l.item_id
                )));
            }
        };
        answers.push((l.item_id.as_str(), fate));
    }
    checked(approver_must_exist(&*batch, Some(approver), tool))?;

    // ---- 1. The increment itself ----
    let Some(epoch) = batch.record(names::record::DESIGN_EPOCH, epoch_id)? else {
        return Err(Refused::Refusal(not_found(
            names::record::DESIGN_EPOCH,
            epoch_id,
        )));
    };
    let now = status_of(&epoch);
    if now != "planned" {
        let hint = if is_closed_status(now) {
            "To close it another way, reopen it first with add_epoch (`status: planned`)."
        } else {
            "It has happened, so there is nothing left to close: arrival_delta says what it delivered, and an item \
             still owed there is moved with a `draw_edges` item `schedule_for`."
        };
        return Err(refuse(
            "status",
            format!(
                "'{epoch_id}' reads `{now}`, and only an open increment (`planned`) can be closed. {hint}"
            ),
        ));
    }
    let reason = nonblank(args.reason.as_deref());
    if how == "dropped" && reason.is_none() {
        return Err(refuse(
            "close_reason",
            format!(
                "dropping '{epoch_id}' needs the reason it is no longer meant, in the owner's words (`reason`). A \
                 drop with no reason is the silent retirement the close exists to replace."
            ),
        ));
    }
    let superseded_by = nonblank(args.superseded_by.as_deref());
    match (how, superseded_by) {
        ("superseded", None) => {
            return Err(refuse(
                "superseded_by",
                format!(
                    "superseding '{epoch_id}' needs the increment that took its place (`superseded_by`, a \
                     DesignEpoch id)."
                ),
            ));
        }
        ("superseded", Some(by)) => {
            if by == epoch_id {
                return Err(refuse(
                    "superseded_by",
                    format!("'{by}' cannot supersede itself."),
                ));
            }
            let Some(successor) = batch.record(names::record::DESIGN_EPOCH, by)? else {
                return Err(refuse(
                    "superseded_by",
                    format!(
                        "no DesignEpoch '{by}' in this design, so it cannot be what superseded '{epoch_id}'. Plan \
                         it with plan_epoch first, or check the id."
                    ),
                ));
            };
            let s = status_of(&successor);
            if is_closed_status(s) {
                return Err(refuse(
                    "superseded_by",
                    format!(
                        "'{by}' is itself closed (`{s}`), so it took nobody's place. Name the increment that \
                         carries the work on."
                    ),
                ));
            }
        }
        (_, Some(_)) => {
            return Err(refuse(
                "superseded_by",
                format!(
                    "`superseded_by` names a successor, which only a `superseded` close has; '{epoch_id}' is \
                     being closed as `{how}`."
                ),
            ));
        }
        (_, None) => {}
    }

    // ---- 2. Every unfinished item answered for, exactly once ----
    let owed: BTreeMap<&str, (&str, &str)> = unfinished
        .items
        .iter()
        .map(|(t, id, m)| (id.as_str(), (t.as_str(), m.as_str())))
        .collect();
    let mut scheduled_here: HashSet<String> = HashSet::new();
    for link in batch.links_in(epoch_id, Some(names::link::SCHEDULED_FOR))? {
        scheduled_here.insert(link?.from);
    }
    let mut problems: Vec<String> = Vec::new();
    let mut seen: HashSet<&str> = HashSet::new();
    for (id, fate) in &answers {
        let id = *id;
        if !seen.insert(id) {
            problems.push(format!("'{id}' is answered for twice; give it one answer"));
            continue;
        }
        if !owed.contains_key(id) {
            problems.push(if !scheduled_here.contains(id) {
                format!("'{id}' is not scheduled for '{epoch_id}'")
            } else if unfinished.by_a_decision.contains(id) {
                format!(
                    "'{id}' is scheduled for '{epoch_id}' but was withdrawn by an accepted decision, so there is \
                     nothing to answer for it; leave it out"
                )
            } else if unfinished.dropped.contains(id) {
                format!(
                    "'{id}' is scheduled for '{epoch_id}' but is marked `dropped`, so there is nothing to answer for \
                     it; leave it out"
                )
            } else {
                format!(
                    "'{id}' is scheduled for '{epoch_id}' but is not unfinished (it is delivered, or a withdrawn \
                     question), so there is nothing to answer for it; leave it out"
                )
            });
            continue;
        }
        match fate {
            Fate::Stays => {
                if how != "deferred" {
                    problems.push(format!(
                        "'{id}' cannot stay: only a deferred increment keeps its items, and '{epoch_id}' is being \
                         closed as `{how}`. Move it or drop it from the increment"
                    ));
                }
            }
            Fate::Moves(to) => {
                let to = to.trim();
                if to.is_empty() {
                    problems.push(format!("'{id}' moves, but to no increment (`to`)"));
                } else if to == epoch_id {
                    problems.push(format!(
                        "'{id}' cannot move to '{to}', the increment being closed"
                    ));
                } else {
                    match batch.record(names::record::DESIGN_EPOCH, to)? {
                        None => problems.push(format!(
                            "'{id}' moves to '{to}', which is no DesignEpoch in this design"
                        )),
                        Some(dest) if status_of(&dest) != "planned" => problems.push(format!(
                            "'{id}' moves to '{to}', which reads `{}`: an item moves to an open (`planned`) \
                             increment, where it can still be delivered",
                            status_of(&dest)
                        )),
                        Some(_) => {
                            if let Some(by) = moment_withdrawn_by(&*batch, to)? {
                                problems.push(format!(
                                    "'{id}' moves to '{to}', which was withdrawn by the accepted decision(s) {by}: an \
                                     item moves to an increment that stands, where it can still be delivered"
                                ));
                            }
                        }
                    }
                }
            }
            Fate::Dropped(why) => {
                if why.trim().is_empty() {
                    problems.push(format!(
                        "'{id}' is dropped from the increment with no reason; say why in the owner's words"
                    ));
                }
            }
        }
    }
    let unanswered: Vec<&str> = owed
        .keys()
        .copied()
        .filter(|id| !seen.contains(id))
        .collect();
    if !unanswered.is_empty() {
        let ways = if how == "deferred" {
            "stays, moves (to an open increment) or dropped (with the reason)"
        } else {
            "moves (to an open increment) or dropped (with the reason)"
        };
        problems.push(format!(
            "{} unfinished item(s) have no answer: {}. None is defaulted: each one {ways}",
            unanswered.len(),
            unanswered.join(", ")
        ));
        let not_said: Vec<&str> = unanswered
            .iter()
            .copied()
            .filter(|id| unfinished.not_said.iter().any(|n| n == id))
            .collect();
        if !not_said.is_empty() {
            problems.push(format!(
                "of those, what satisfies {} is built and checked and does not say how much of it that covers, so ask \
                 first whether it is all of it: a `satisfies` item of draw_edges with `coverage` `full` makes it \
                 delivered, and it needs no answer here",
                not_said.join(", ")
            ));
        }
        let whether_built: BTreeSet<&str> = unanswered
            .iter()
            .filter_map(|id| unfinished.whether_built.get(*id))
            .flatten()
            .map(String::as_str)
            .collect();
        if !whether_built.is_empty() {
            problems.push(format!(
                "behind those, {} read(s) `planned` and shows nothing of its own, while a part it is allocated to is \
                 built and checked, so ask first whether it is built: if it is, set_capability_status moves it on, and it \
                 counts",
                whether_built.into_iter().collect::<Vec<_>>().join(", ")
            ));
        }
    }
    if !problems.is_empty() {
        return Err(refuse(
            "leftovers",
            format!(
                "'{epoch_id}' was not closed, and nothing was written: {}.",
                problems.join("; ")
            ),
        ));
    }

    // ---- 3. The plan on the record before any of it moves ----
    let anything_leaves = answers.iter().any(|(_, f)| !matches!(f, Fate::Stays));
    let needs_snapshot = anything_leaves && !plan_is_recorded(&*batch, epoch_id)?;
    let recorded_in = nonblank(args.recorded_in.as_deref());
    if let Some(at) = recorded_in {
        match batch.record(names::record::DESIGN_EPOCH, at)? {
            Some(e) if status_of(&e) == "arrived" => {}
            Some(e) => {
                return Err(refuse(
                    "recorded_in",
                    format!(
                        "'{at}' reads `{}`, so it has not happened, and a snapshot of the present cannot be filed \
                         in it, nor the close recorded there. Name an arrived epoch.",
                        status_of(&e)
                    ),
                ));
            }
            None => {
                return Err(refuse(
                    "recorded_in",
                    format!("no DesignEpoch '{at}' in this design to record the close in."),
                ));
            }
        }
    } else if needs_snapshot {
        return Err(refuse(
            "recorded_in",
            format!(
                "items leave '{epoch_id}', and its plan is not on the record yet, so moving them would rewrite it \
                 silently. Name an ARRIVED epoch to file the plan's snapshot in (`recorded_in`); nothing else is \
                 asked."
            ),
        ));
    }

    // ---- 4. Write: the snapshot, each item's fate, the close, its record ----
    let acted_at = args.acted_at.as_deref();
    let mut snapshot_id = None;
    if let (true, Some(at)) = (needs_snapshot, recorded_in) {
        snapshot_id = Some(snapshot_state(
            batch,
            at,
            names::record::DESIGN_EPOCH,
            epoch_id,
            &epoch.properties,
        )?);
    }
    let mut outcomes: Vec<LeftoverOutcome> = Vec::with_capacity(answers.len());
    for (id, fate) in &answers {
        let (item_type, modality) = owed[id];
        let outcome = |fate, to, reason| LeftoverOutcome {
            item_id: (*id).to_string(),
            item_type: item_type.to_string(),
            fate,
            to,
            reason,
        };
        match fate {
            Fate::Stays => outcomes.push(outcome("stays", None, None)),
            Fate::Moves(to) => {
                let to = to.trim();
                // An item already scheduled where it moves to keeps the claim it has there.
                if batch.link(names::link::SCHEDULED_FOR, id, to)?.is_none() {
                    schedule_for(
                        batch,
                        ScheduleFor {
                            item_type: Some(item_type.to_string()),
                            item_id: (*id).to_string(),
                            target_type: Some(names::record::DESIGN_EPOCH.to_string()),
                            target_id: to.to_string(),
                            modality: Some(modality.to_string()),
                            recorded_at: acted_at.map(str::to_string),
                        },
                    )?;
                }
                unschedule_on_the_record(batch, id, epoch_id)?;
                outcomes.push(outcome("moves", Some(to.to_string()), None));
            }
            Fate::Dropped(why) => {
                unschedule_on_the_record(batch, id, epoch_id)?;
                outcomes.push(outcome("dropped", None, Some(why.trim().to_string())));
            }
        }
    }

    // The increment keeps its other properties; a reason or a successor left by an earlier close goes.
    let mut set = Properties::new();
    set.insert("status".into(), Value::String(how.to_string()));
    if let Some(r) = reason {
        set.insert("close_reason".into(), Value::String(r.to_string()));
    }
    if let Some(by) = superseded_by {
        set.insert("superseded_by".into(), Value::String(by.to_string()));
    }
    let unset: Vec<String> = ["close_reason", "superseded_by"]
        .iter()
        .filter(|k| !set.contains_key(**k) && epoch.properties.contains_key(**k))
        .map(|k| (*k).to_string())
        .collect();
    batch.change_record(names::record::DESIGN_EPOCH, epoch_id, set, &unset)?;
    checked(authored_by(
        batch,
        names::record::DESIGN_EPOCH,
        epoch_id,
        approver,
        "approver",
        acted_at,
    ))?;

    let change_event_id = write_close_record(
        batch,
        &epoch,
        how,
        reason,
        superseded_by,
        recorded_in,
        approver,
        acted_at,
        &outcomes,
        unfinished,
    )?;

    Ok(Closed {
        epoch_id: epoch_id.to_string(),
        status: how,
        change_event_id,
        snapshot_id,
        delivered: unfinished.delivered,
        withdrawn: unfinished.withdrawn,
        dropped: unfinished.dropped.len(),
        leftovers: outcomes,
    })
}

/// The change event that records a close (reflow2's `write_close_record`): how, why, and every unfinished item's
/// fate, linked to what moved. An increment reopened and closed again the same way gets a record of its own,
/// numbered: the first close is history and is never written over.
#[allow(clippy::too_many_arguments)]
fn write_close_record(
    batch: &mut dyn Writer,
    epoch: &Record,
    how: &str,
    reason: Option<&str>,
    superseded_by: Option<&str>,
    recorded_in: Option<&str>,
    approver: &str,
    acted_at: Option<&str>,
    outcomes: &[LeftoverOutcome],
    unfinished: &Unfinished,
) -> Result<String, Refused> {
    let epoch_id = epoch.id.as_str();
    let slug = epoch_id.strip_prefix("epoch:").unwrap_or(epoch_id);
    let base = format!("chg:{slug}-closed-as-{how}");
    let mut id = base.clone();
    let mut n = 2;
    while batch.record(names::record::CHANGE_EVENT, &id)?.is_some() {
        id = format!("{base}-{n}");
        n += 1;
    }
    let epoch_name = epoch
        .properties
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or(epoch_id);
    let mut summary = format!("'{epoch_id}' ({epoch_name}) closed as {how} without arriving");
    if let Some(by) = superseded_by {
        summary.push_str(&format!(", superseded by '{by}'"));
    }
    if let Some(r) = reason {
        summary.push_str(&format!(": {r}"));
    }
    summary.push_str(&format!(
        ". Of what was scheduled for it, {} delivered",
        unfinished.delivered
    ));
    for (n, how) in [
        (unfinished.withdrawn, "withdrawn"),
        (unfinished.dropped.len(), "marked `dropped`"),
    ] {
        if n > 0 {
            summary.push_str(&format!(", {n} {how}"));
        }
    }
    if outcomes.is_empty() {
        summary.push_str("; nothing unfinished.");
    } else {
        let lines: Vec<String> = outcomes
            .iter()
            .map(|o| match o.fate {
                "moves" => format!(
                    "'{}' moved to '{}'",
                    o.item_id,
                    o.to.as_deref().unwrap_or_default()
                ),
                "dropped" => format!(
                    "'{}' dropped from it ({})",
                    o.item_id,
                    o.reason.as_deref().unwrap_or_default()
                ),
                _ => format!("'{}' stays with it", o.item_id),
            })
            .collect();
        summary.push_str(&format!(
            "; {} unfinished: {}.",
            outcomes.len(),
            lines.join("; ")
        ));
    }
    let rationale = format!(
        "Closed on the word of '{approver}'{}, as req:an-increment-that-will-not-be-finished-can-be-closed-honestly \
         provides: every unfinished item was answered for, none defaulted. An item dropped from the increment keeps \
         its own status.",
        acted_at.map(|d| format!(" on {d}")).unwrap_or_default()
    );
    let mut props = Properties::new();
    props.insert(
        "name".into(),
        Value::String(format!("'{epoch_id}' closed as {how}")),
    );
    props.insert("change_type".into(), Value::String("scope_change".into()));
    props.insert("summary".into(), Value::String(summary));
    props.insert("rationale".into(), Value::String(rationale));
    if let Some(at) = acted_at {
        props.insert("detected_at".into(), Value::String(at.to_string()));
    }
    batch.put_record(names::record::CHANGE_EVENT, &id, props, Expect::New)?;
    crate::change_event::changed(
        batch,
        &id,
        names::record::DESIGN_EPOCH,
        epoch_id,
        "modified",
    )?;
    let mut touched: HashSet<&str> = HashSet::new();
    for o in outcomes {
        if o.fate == "stays" {
            continue;
        }
        if touched.insert(o.item_id.as_str()) {
            crate::change_event::changed(batch, &id, &o.item_type, &o.item_id, "modified")?;
        }
        if let Some(to) = o.to.as_deref()
            && touched.insert(to)
        {
            crate::change_event::changed(batch, &id, names::record::DESIGN_EPOCH, to, "modified")?;
        }
    }
    if let Some(at) = recorded_in {
        crate::change_event::pin_at_epoch(batch, names::record::CHANGE_EVENT, &id, at)?;
    }
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{batch, refusal};
    use graph::Reader as _;
    use graph::props;
    use graph::stand_in::StandInDesign;

    /// A design with the rules registered, so a delete of a schedule link meets the plan's guard as it does when
    /// served: the owner, an arrived epoch, two planned ones, and three requirements scheduled for the first.
    fn farm() -> StandInDesign {
        let d = crate::testing::empty();
        crate::register_rules(&d).unwrap();
        let mut b = batch(&d);
        b.put_record(
            "Contributor",
            "who:owner",
            props! {"name" => "The Owner"},
            Expect::New,
        )
        .unwrap();
        for (id, name, status) in [
            ("epoch:now", "Lambing done", "arrived"),
            ("epoch:spring", "Spring planting", "planned"),
            ("epoch:summer", "Summer haymaking", "planned"),
        ] {
            b.put_record(
                "DesignEpoch",
                id,
                props! {"name" => name, "epoch_type" => "milestone", "status" => status},
                Expect::New,
            )
            .unwrap();
        }
        for id in ["req:seed", "req:plough", "req:fence"] {
            b.put_record(
                "Requirement",
                id,
                props! {"name" => id, "statement" => id},
                Expect::New,
            )
            .unwrap();
            schedule_for(
                &mut b,
                ScheduleFor {
                    item_type: None,
                    item_id: id.into(),
                    target_type: None,
                    target_id: "epoch:spring".into(),
                    modality: (id == "req:seed").then(|| "required".to_string()),
                    recorded_at: None,
                },
            )
            .unwrap();
        }
        b.commit().unwrap();
        d
    }

    /// What `checks` would read of spring: the three requirements, none delivered.
    fn three() -> Unfinished {
        Unfinished {
            items: vec![
                ("Requirement".into(), "req:fence".into(), "expected".into()),
                ("Requirement".into(), "req:plough".into(), "expected".into()),
                ("Requirement".into(), "req:seed".into(), "required".into()),
            ],
            delivered: 0,
            not_said: Vec::new(),
            whether_built: BTreeMap::new(),
            withdrawn: 0,
            by_a_decision: BTreeSet::new(),
            dropped: BTreeSet::new(),
        }
    }

    fn args(how: &str) -> CloseIncrement {
        CloseIncrement {
            epoch_id: "epoch:spring".into(),
            how: how.into(),
            approver: Some("who:owner".into()),
            ..Default::default()
        }
    }

    fn answer(item: &str, fate: &str, to: Option<&str>, reason: Option<&str>) -> LeftoverAnswer {
        LeftoverAnswer {
            item_id: item.into(),
            fate: fate.into(),
            to: to.map(str::to_string),
            reason: reason.map(str::to_string),
        }
    }

    #[test]
    fn a_close_needs_the_owners_word_an_open_increment_and_an_answer_for_each_item() {
        let d = farm();
        let mut b = batch(&d);
        let mut nobody = args("deferred");
        nobody.approver = Some("  ".into());
        assert_eq!(
            refusal(close(&mut b, nobody, &three())),
            "`close_increment`: no `approver`, so nothing was written. Closing an increment without it arriving is \
             the owner's word: name the Contributor whose it is."
        );
        let mut arrived = args("deferred");
        arrived.epoch_id = "epoch:now".into();
        assert_eq!(
            refusal(close(&mut b, arrived, &Unfinished::default())),
            "Validation error on DesignEpoch.status: 'epoch:now' reads `arrived`, and only an open increment \
             (`planned`) can be closed. It has happened, so there is nothing left to close: arrival_delta says \
             what it delivered, and an item still owed there is moved with a `draw_edges` item `schedule_for`."
        );
        assert!(
            refusal(close(&mut b, args("dropped"), &three())).starts_with(
                "Validation error on DesignEpoch.close_reason: dropping 'epoch:spring' needs"
            )
        );
        assert_eq!(
            refusal(close(&mut b, args("deferred"), &three())),
            "Validation error on DesignEpoch.leftovers: 'epoch:spring' was not closed, and nothing was written: 3 \
             unfinished item(s) have no answer: req:fence, req:plough, req:seed. None is defaulted: each one stays, \
             moves (to an open increment) or dropped (with the reason)."
        );
        let mut leaving = args("deferred");
        leaving.leftovers = vec![
            answer("req:seed", "moves", Some("epoch:summer"), None),
            answer("req:plough", "dropped", None, Some("The field is fallow.")),
            answer("req:fence", "stays", None, None),
        ];
        assert!(
            refusal(close(&mut b, leaving, &three())).starts_with(
                "Validation error on DesignEpoch.recorded_in: items leave 'epoch:spring', and its plan is not on \
                 the record yet"
            )
        );
        b.discard();
    }

    #[test]
    fn a_close_moves_and_drops_its_items_past_the_plans_guard_and_records_each_fate() {
        let d = farm();
        let mut b = batch(&d);
        let mut leaving = args("deferred");
        leaving.reason = Some(" The seed is late. ".into());
        leaving.recorded_in = Some("epoch:now".into());
        leaving.acted_at = Some("2026-12-16".into());
        leaving.leftovers = vec![
            answer("req:seed", "moves", Some("epoch:summer"), None),
            answer("req:plough", "dropped", None, Some("The field is fallow.")),
            answer("req:fence", "stays", None, None),
        ];
        let closed = close(&mut b, leaving, &three()).unwrap();
        assert_eq!(closed.status, "deferred");
        assert_eq!(closed.change_event_id, "chg:spring-closed-as-deferred");
        assert_eq!(
            closed.snapshot_id.as_deref(),
            Some("snap:epoch:now:epoch:spring")
        );
        let fates: Vec<(&str, &str)> = closed
            .leftovers
            .iter()
            .map(|o| (o.item_id.as_str(), o.fate))
            .collect();
        assert_eq!(
            fates,
            [
                ("req:seed", "moves"),
                ("req:plough", "dropped"),
                ("req:fence", "stays")
            ]
        );

        let epoch = b.record("DesignEpoch", "epoch:spring").unwrap().unwrap();
        assert_eq!(epoch.properties["status"], Value::String("deferred".into()));
        assert_eq!(
            epoch.properties["close_reason"],
            Value::String("The seed is late.".into())
        );
        // The item that moved keeps its modality and carries the day; the two that left are gone from spring.
        let moved = b
            .link("SCHEDULED_FOR", "req:seed", "epoch:summer")
            .unwrap()
            .unwrap();
        assert_eq!(
            moved.properties["modality"],
            Value::String("required".into())
        );
        assert_eq!(
            moved.properties["recorded_at"],
            Value::String("2026-12-16".into())
        );
        for (item, there) in [
            ("req:seed", false),
            ("req:plough", false),
            ("req:fence", true),
        ] {
            assert_eq!(
                b.link("SCHEDULED_FOR", item, "epoch:spring")
                    .unwrap()
                    .is_some(),
                there,
                "{item}"
            );
        }
        let signed = b
            .link("AUTHORED_BY", "epoch:spring", "who:owner")
            .unwrap()
            .unwrap();
        assert_eq!(
            signed.properties["approved_at"],
            Value::String("2026-12-16".into())
        );
        let record = b
            .record("ChangeEvent", "chg:spring-closed-as-deferred")
            .unwrap()
            .unwrap();
        assert_eq!(
            record.properties["summary"],
            Value::String(
                "'epoch:spring' (Spring planting) closed as deferred without arriving: The seed is late.. Of what \
                 was scheduled for it, 0 delivered; 3 unfinished: 'req:seed' moved to 'epoch:summer'; 'req:plough' \
                 dropped from it (The field is fallow.); 'req:fence' stays with it."
                    .into()
            )
        );
        for to in ["epoch:spring", "req:seed", "epoch:summer", "req:plough"] {
            assert!(
                b.link("CHANGED", "chg:spring-closed-as-deferred", to)
                    .unwrap()
                    .is_some(),
                "{to}"
            );
        }
        assert!(
            b.link("CHANGED", "chg:spring-closed-as-deferred", "req:fence")
                .unwrap()
                .is_none()
        );
        assert!(
            b.link("AT_EPOCH", "chg:spring-closed-as-deferred", "epoch:now")
                .unwrap()
                .is_some()
        );

        // The close is over: the plan's guard holds again for a delete that is not a close's.
        let guarded = b
            .delete_link("SCHEDULED_FOR", "req:fence", "epoch:spring")
            .unwrap_err();
        assert!(
            guarded
                .to_string()
                .contains("the plan for 'epoch:spring' is not on the record"),
            "{guarded}"
        );
        b.discard();
    }

    /// What was withdrawn and what was dropped is told in, each by its own word: an answer for either is refused,
    /// and the record of the close counts it.
    #[test]
    fn a_close_answers_for_nothing_that_was_withdrawn_or_dropped_and_says_which_it_was() {
        let d = farm();
        let mut b = batch(&d);
        let told = || Unfinished {
            items: vec![("Requirement".into(), "req:fence".into(), "expected".into())],
            withdrawn: 1,
            by_a_decision: BTreeSet::from(["req:seed".into()]),
            dropped: BTreeSet::from(["req:plough".into()]),
            ..Unfinished::default()
        };
        for (id, why) in [
            ("req:seed", "was withdrawn by an accepted decision"),
            ("req:plough", "is marked `dropped`"),
        ] {
            let mut answered = args("deferred");
            answered.leftovers = vec![answer(id, "stays", None, None)];
            let words = refusal(close(&mut b, answered, &told()));
            let expected = format!(
                "'{id}' is scheduled for 'epoch:spring' but {why}, so there is nothing to answer for it; leave it out"
            );
            assert!(words.contains(&expected), "{words}");
        }
        let mut answered = args("deferred");
        answered.leftovers = vec![answer("req:fence", "stays", None, None)];
        let closed = close(&mut b, answered, &told()).unwrap();
        assert_eq!((closed.withdrawn, closed.dropped), (1, 1));
        let record = b.record("ChangeEvent", &closed.change_event_id).unwrap();
        let summary = record.unwrap().properties["summary"].clone();
        let Value::String(summary) = summary else {
            panic!("{summary:?}")
        };
        assert!(
            summary.contains("0 delivered, 1 withdrawn, 1 marked `dropped`; 1 unfinished"),
            "{summary}"
        );
        b.discard();
    }

    /// An item moves to an increment that stands, and the refusal says who withdrew the other.
    #[test]
    fn an_item_moves_to_no_withdrawn_increment() {
        let d = farm();
        crate::testing::withdraw(&d, "dec:no-summer", "DesignEpoch", "epoch:summer");
        let told = Unfinished {
            items: vec![("Requirement".into(), "req:fence".into(), "expected".into())],
            ..Unfinished::default()
        };
        let mut b = batch(&d);
        let mut answered = args("deferred");
        answered.leftovers = vec![answer("req:fence", "moves", Some("epoch:summer"), None)];
        let words = refusal(close(&mut b, answered, &told));
        assert!(
            words.contains(
                "'req:fence' moves to 'epoch:summer', which was withdrawn by the accepted decision(s) 'dec:no-summer'"
            ),
            "{words}"
        );
        assert!(
            b.link("SCHEDULED_FOR", "req:fence", "epoch:summer")
                .unwrap()
                .is_none()
        );
        b.discard();
    }

    #[test]
    fn an_increment_reopened_and_closed_again_gets_a_record_of_its_own_and_loses_its_old_reason() {
        let d = farm();
        let mut b = batch(&d);
        let stay = |how: &str| {
            let mut a = args(how);
            a.leftovers = ["req:seed", "req:plough", "req:fence"]
                .iter()
                .map(|i| answer(i, "stays", None, None))
                .collect();
            a
        };
        let mut first = stay("deferred");
        first.reason = Some("Too wet.".into());
        assert_eq!(
            close(&mut b, first, &three()).unwrap().change_event_id,
            "chg:spring-closed-as-deferred"
        );
        assert!(
            refusal(close(&mut b, stay("deferred"), &three())).ends_with(
                "To close it another way, reopen it first with add_epoch (`status: planned`)."
            )
        );
        // Reopened as a stored status alone, the old reason still there: the next close takes it away.
        b.change_record(
            "DesignEpoch",
            "epoch:spring",
            props! {"status" => "planned"},
            &[],
        )
        .unwrap();
        let again = close(&mut b, stay("deferred"), &three()).unwrap();
        assert_eq!(again.change_event_id, "chg:spring-closed-as-deferred-2");
        assert_eq!(again.snapshot_id, None);
        let epoch = b.record("DesignEpoch", "epoch:spring").unwrap().unwrap();
        assert!(!epoch.properties.contains_key("close_reason"));
        b.discard();
    }
}
