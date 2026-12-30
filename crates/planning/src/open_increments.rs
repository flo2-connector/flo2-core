//! Every increment planned and never closed, oldest first: how much of what was scheduled for it is delivered, and
//! which signs it shows of having been started and not finished.
//!
//! An increment is a DesignEpoch whose `status` reads `planned`. Its signals: done but not closed (something still
//! intended is scheduled for it and all of that is delivered), overtaken (an epoch it PRECEDES, directly or down a
//! chain, has arrived), empty (nothing still intended is scheduled for it). Nothing is called stalled: each carries
//! how many of the design's recorded changes, newest first, have passed since one named anything scheduled for it,
//! or something that delivers it. No date enters a signal; the store's creation times only order things, and a
//! record with none is older than every record with one.
//!
//! Drawn from reflow2 0.105.0's `open_increments.rs` (`OpenIncrement`, `OpenIncrements`, `listed`, `counts_line`,
//! `cut_name`, `open_increments_now`, `overtaken_by`, `changes_by_recency`, `what_moves`, `last_change_naming`)
//! and `temporal.rs` (`scheduled_now`, `scheduled_item`, `item_is_delivered`, `question_status`), with its words.
//! Only how many items are delivered and withdrawn is read of the schedule, so the outcomes `arrival_delta` tells
//! apart beyond those two are not worked out. `graph_report` names them by id (`by_id`) and lists them as a
//! document (`OpenIncrement::line`).

use std::collections::{HashMap, HashSet, VecDeque};

use checks::ChecksError;
use checks::delivered::{Reads, ReadsDelivery};
use checks::reports::loop_status::{
    DONE_BUT_NOT_CLOSED, EMPTY, OVERTAKEN, OpenIncrement, OpenIncrements, READS, SinceMoved,
};
use graph::{Reader, Record, Value};
use schema::names;
use views::Kept;

use crate::arrival::item_is_delivered;
use crate::below::Below;
use crate::reads::{into, out_of, record_by_id, text};
use crate::step::is_set_down;

fn status(r: &Record) -> Option<&str> {
    r.properties.get("status").and_then(Value::as_str)
}

struct ChangeOrder {
    after: HashMap<String, (usize, bool)>,
    recorded: usize,
    untimed: usize,
}

/// When each record of a type was created, as the store holds it, in order of id.
fn created_stamps(
    view: &dyn Reader,
    record_type: &str,
) -> Result<Vec<(String, Option<String>)>, ChecksError> {
    let mut out = Vec::new();
    for r in view.records_of_type(record_type)? {
        let r = r?;
        let created = view.stamps(record_type, &r.id)?.and_then(|s| s.created);
        out.push((r.id, created));
    }
    Ok(out)
}

/// Every open increment (reflow2's `open_increments`).
pub fn open_increments<B: Below>(
    view: &dyn Reader,
    kept: &dyn Kept,
) -> Result<OpenIncrements, ChecksError> {
    let deliveries = &*B::delivery(view, Some(kept));
    // One that an accepted decision withdrew is not open, and overtakes none (the owner's word of 2026-12-23).
    let mut epochs = Vec::new();
    for epoch in view.records_of_type(names::record::DESIGN_EPOCH)? {
        let epoch = epoch?;
        if !deliveries.is_withdrawn(&epoch.id)? {
            epochs.push(epoch);
        }
    }
    let arrived: HashSet<&str> = epochs
        .iter()
        .filter(|e| status(e).unwrap_or("arrived") == "arrived")
        .map(|e| e.id.as_str())
        .collect();
    let created: HashMap<String, Option<String>> =
        created_stamps(view, names::record::DESIGN_EPOCH)?
            .into_iter()
            .collect();
    let mut open: Vec<(Option<&str>, &Record)> = epochs
        .iter()
        .filter(|e| status(e) == Some("planned"))
        .map(|e| (created.get(&e.id).and_then(|c| c.as_deref()), e))
        .collect();
    open.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.id.cmp(&b.1.id)));

    let mut report = OpenIncrements {
        open: open.len(),
        done_but_not_closed: 0,
        overtaken: 0,
        empty: 0,
        no_signal: 0,
        never_moved: 0,
        deferred: epochs
            .iter()
            .filter(|e| status(e) == Some("deferred"))
            .count(),
        changes_recorded: 0,
        changes_with_no_recorded_time: 0,
        increments_with_no_recorded_time: open.iter().filter(|(c, _)| c.is_none()).count(),
        increments: Vec::with_capacity(open.len()),
        reads: "",
        full_list: None,
    };
    if open.is_empty() {
        return Ok(report);
    }
    report.reads = READS;
    let order = changes_by_recency(view)?;
    report.changes_recorded = order.recorded;
    report.changes_with_no_recorded_time = order.untimed;
    let mut last_named: HashMap<String, Option<(usize, bool)>> = HashMap::new();

    for (_, epoch) in open {
        let id = epoch.id.as_str();
        let Plan {
            delivered,
            withdrawn,
            dropped,
            not_said,
            in_part,
            on_a_check_that_shows_less,
            items,
        } = scheduled_now(deliveries, view, id)?;
        let scheduled = items.len();
        let still_intended = scheduled - withdrawn - dropped;
        let mut signals = Vec::new();
        if still_intended > 0 && delivered == still_intended {
            signals.push(DONE_BUT_NOT_CLOSED);
            report.done_but_not_closed += 1;
        }
        let overtaken_by = overtaken_by(view, id, &arrived)?;
        if overtaken_by.is_some() {
            signals.push(OVERTAKEN);
            report.overtaken += 1;
        }
        if still_intended == 0 {
            signals.push(EMPTY);
            report.empty += 1;
        }
        if signals.is_empty() {
            report.no_signal += 1;
        }
        let mut moved: Option<(usize, bool)> = None;
        for (item_type, item_id) in &items {
            for watched in what_moves(view, item_type, item_id)? {
                let named = match last_named.get(&watched) {
                    Some(known) => *known,
                    None => {
                        let found = last_change_naming(view, &order, &watched)?;
                        last_named.insert(watched, found);
                        found
                    }
                };
                moved = match (moved, named) {
                    (Some(a), Some(b)) => Some(a.min(b)),
                    (a, b) => a.or(b),
                };
            }
        }
        let (changes_since_it_moved, or_more, why_never) = match moved {
            Some((n, floor)) => (SinceMoved::Changes(n), floor, None),
            None => {
                report.never_moved += 1;
                let why = if scheduled == 0 {
                    "nothing is scheduled for it"
                } else {
                    "no recorded change names anything scheduled for it, or anything that \
                     delivers it"
                };
                (SinceMoved::Never, false, Some(why))
            }
        };
        report.increments.push(OpenIncrement {
            epoch_id: id.to_string(),
            name: text(&epoch.properties, "name")
                .unwrap_or_default()
                .to_string(),
            name_cut: false,
            scheduled,
            delivered,
            withdrawn,
            dropped,
            not_said,
            in_part,
            on_a_check_that_shows_less,
            signals,
            overtaken_by,
            changes_since_it_moved,
            or_more,
            why_never,
            precedes: deliveries.how_many_stand_out(id, names::link::PRECEDES)?,
            preceded_by: deliveries.how_many_stand_in(id, names::link::PRECEDES)?,
        });
    }
    Ok(report)
}

/// What is scheduled for an epoch: how many items are delivered, how many withdrawn or dropped, how many are said
/// in no link to be covered or are covered in part, how many of the delivered rest on a check that says less, and
/// each item's type and id. An item the design does not hold is skipped.
#[derive(Default)]
struct Plan {
    delivered: usize,
    withdrawn: usize,
    dropped: usize,
    not_said: usize,
    in_part: usize,
    on_a_check_that_shows_less: usize,
    items: Vec<(String, String)>,
}

fn scheduled_now(
    deliveries: &dyn ReadsDelivery,
    view: &dyn Reader,
    epoch_id: &str,
) -> Result<Plan, ChecksError> {
    let mut plan = Plan::default();
    for l in into(view, epoch_id, names::link::SCHEDULED_FOR)? {
        let Some(item) = record_by_id(view, &l.from)? else {
            continue;
        };
        let question_status = || -> Result<String, ChecksError> {
            Ok(view
                .record(names::record::QUESTION, &l.from)?
                .and_then(|q| text(&q.properties, "status").map(str::to_string))
                .unwrap_or_else(|| "asked".to_string()))
        };
        // reflow2 tells an undelivered item pointed only elsewhere (deferred) or nowhere (discontinued) from one
        // still pointed here (outstanding). Read through the link into this epoch, every such item is still pointed
        // here, so only what was withdrawn or dropped is discontinued: a question by its status, a decision turned down
        // or replaced (flo2-core's own, `step.rs`), a requirement marked `dropped`, and any item by an accepted decision, whatever was built for it (the owner's word of
        // 2026-12-23). It is still intended by nobody, so the rest decides whether the increment is done, and with
        // no rest it is empty.
        match item.record_type.as_str() {
            _ if deliveries.is_withdrawn(&l.from)? => plan.withdrawn += 1,
            names::record::REQUIREMENT => match deliveries.standing(&l.from)? {
                Reads::Delivered(by) => {
                    plan.delivered += 1;
                    if deliveries.rests_on_less(&l.from, &by)? {
                        plan.on_a_check_that_shows_less += 1;
                    }
                }
                Reads::NotSaid => plan.not_said += 1,
                Reads::InPart => plan.in_part += 1,
                Reads::NotWanted => plan.dropped += 1,
                Reads::Not => {}
            },
            names::record::QUESTION => match question_status()?.as_str() {
                "answered" => plan.delivered += 1,
                "withdrawn" => plan.withdrawn += 1,
                _ => {}
            },
            names::record::DECISION if is_set_down(view, &l.from)? => plan.withdrawn += 1,
            other if item_is_delivered(deliveries, view, (epoch_id, other, &l.from))? => {
                plan.delivered += 1;
            }
            _ => {}
        }
        plan.items.push((item.record_type, l.from));
    }
    Ok(plan)
}

fn overtaken_by(
    view: &dyn Reader,
    start: &str,
    arrived: &HashSet<&str>,
) -> Result<Option<String>, ChecksError> {
    let mut seen: HashSet<String> = HashSet::from([start.to_string()]);
    let mut queue: VecDeque<String> = VecDeque::from([start.to_string()]);
    while let Some(at) = queue.pop_front() {
        let mut later: Vec<String> = out_of(view, &at, names::link::PRECEDES)?
            .into_iter()
            .map(|l| l.to)
            .collect();
        later.sort();
        for next in later {
            if !seen.insert(next.clone()) {
                continue;
            }
            if arrived.contains(next.as_str()) {
                return Ok(Some(next));
            }
            queue.push_back(next);
        }
    }
    Ok(None)
}

fn changes_by_recency(view: &dyn Reader) -> Result<ChangeOrder, ChecksError> {
    let mut timed: Vec<(String, String)> = Vec::new();
    let mut untimed: Vec<String> = Vec::new();
    for (id, created) in created_stamps(view, names::record::CHANGE_EVENT)? {
        match created {
            Some(at) => timed.push((at, id)),
            None => untimed.push(id),
        }
    }
    timed.sort_by(|a, b| b.cmp(a));
    let floor = timed.len();
    let mut order = ChangeOrder {
        after: HashMap::with_capacity(floor + untimed.len()),
        recorded: floor + untimed.len(),
        untimed: untimed.len(),
    };
    for (rank, (_, id)) in timed.into_iter().enumerate() {
        order.after.insert(id, (rank, false));
    }
    for id in untimed {
        order.after.insert(id, (floor, true));
    }
    Ok(order)
}

/// The records a recorded change may name to count as moving an increment `item_id` is scheduled for: the item,
/// the files that realize it, and for a requirement the capabilities that satisfy it and their files. The reading
/// of what a write touched (`increment.rs`) is held to read each of them as touching the increment.
pub(crate) fn what_moves(
    view: &dyn Reader,
    item_type: &str,
    item_id: &str,
) -> Result<Vec<String>, ChecksError> {
    let mut watched = vec![item_id.to_string()];
    for file in into(view, item_id, names::link::REALIZES)? {
        watched.push(file.from);
    }
    if item_type == names::record::REQUIREMENT {
        for by in into(view, item_id, names::link::SATISFIES)? {
            for file in into(view, &by.from, names::link::REALIZES)? {
                watched.push(file.from);
            }
            watched.push(by.from);
        }
    }
    Ok(watched)
}

fn last_change_naming(
    view: &dyn Reader,
    order: &ChangeOrder,
    id: &str,
) -> Result<Option<(usize, bool)>, ChecksError> {
    Ok(into(view, id, names::link::CHANGED)?
        .iter()
        .filter_map(|l| order.after.get(&l.from).copied())
        .min())
}
