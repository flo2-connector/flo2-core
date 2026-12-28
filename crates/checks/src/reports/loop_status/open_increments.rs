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

use schema::names;
use std::collections::{HashMap, HashSet, VecDeque};

use graph::{Reader, Record, Value};
use serde::{Serialize, Serializer};
use views::Kept;

use crate::ChecksError;
use crate::gaps::common::{into, out_of, record_by_id, text};
use crate::gaps::deliveries::Deliveries;
use crate::gaps::delivery::Standing;
use crate::reports::arrival::item_is_delivered;
use crate::reports::step::is_set_down;
use crate::shared::live_records;

/// How many open increments `loop_status` lists.
pub const OPEN_INCREMENTS_LISTED: usize = 10;

/// The signal of an increment whose work is all delivered.
pub(crate) const DONE_BUT_NOT_CLOSED: &str = "done_but_not_closed";
/// The signal of an increment a later one has overtaken.
pub(crate) const OVERTAKEN: &str = "overtaken";
/// The signal of an increment with nothing still intended scheduled for it.
pub(crate) const EMPTY: &str = "empty";

const NAME_CHARS: usize = 76;

const READS: &str = "Oldest first. `changes_since_it_moved` counts the design's recorded changes, \
     newest first, back to the last one that named anything scheduled for the increment, or \
     something that delivers it; `never` means none did. Nothing here is called stalled.";

/// How many recorded changes have passed since an increment moved, or that none named it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SinceMoved {
    /// That many.
    Changes(usize),
    /// No recorded change named anything scheduled for it.
    Never,
}

impl Serialize for SinceMoved {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            SinceMoved::Changes(n) => s.serialize_u64(*n as u64),
            SinceMoved::Never => s.serialize_str("never"),
        }
    }
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// One open increment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OpenIncrement {
    /// The epoch.
    pub epoch_id: String,
    /// Its name, cut when listed.
    pub name: String,
    /// Whether the name was cut.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub name_cut: bool,
    /// How many items are scheduled for it.
    pub scheduled: usize,
    /// How many of them are delivered.
    pub delivered: usize,
    /// How many of them were withdrawn: a question by its status, and any item by an accepted decision.
    #[serde(skip_serializing_if = "is_zero")]
    pub withdrawn: usize,
    /// How many of them are requirements marked `dropped`, and not withdrawn.
    #[serde(skip_serializing_if = "is_zero")]
    pub dropped: usize,
    /// How many of them would read delivered if what satisfies them were all of it, and nobody has said so. This and the
    /// next two are flo2-core's own (interface 10, section 11), each absent when it is none.
    #[serde(skip_serializing_if = "is_zero")]
    pub not_said: usize,
    /// How many of them are covered in part by what is built.
    #[serde(skip_serializing_if = "is_zero")]
    pub in_part: usize,
    /// How many of the delivered rest on a check that says what it did not show.
    #[serde(skip_serializing_if = "is_zero")]
    pub on_a_check_that_shows_less: usize,
    /// Its signals.
    pub signals: Vec<&'static str>,
    /// The arrived epoch that overtook it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overtaken_by: Option<String>,
    /// How many recorded changes have passed since it moved.
    pub changes_since_it_moved: SinceMoved,
    /// Whether that count rests on a change with no recorded time, so is a floor.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub or_more: bool,
    /// Why it never moved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why_never: Option<&'static str>,
    /// How many epochs it precedes.
    pub precedes: usize,
    /// How many epochs precede it.
    pub preceded_by: usize,
}

impl OpenIncrement {
    /// The increment in one line, as `graph_report`'s document lists it (reflow2's `line`).
    pub fn line(&self) -> String {
        let mut s = format!(
            "`{}` {}: {} of {} scheduled delivered",
            self.epoch_id, self.name, self.delivered, self.scheduled
        );
        if self.withdrawn > 0 {
            s.push_str(&format!(", {} withdrawn", self.withdrawn));
        }
        if self.dropped > 0 {
            s.push_str(&format!(", {} dropped", self.dropped));
        }
        for (n, says) in [
            (
                self.not_said,
                "not said: its link does not say how much it covers",
            ),
            (self.in_part, "covered in part"),
            (
                self.on_a_check_that_shows_less,
                "of the delivered on a check that says what it did not show",
            ),
        ] {
            if n > 0 {
                s.push_str(&format!(", {n} {says}"));
            }
        }
        for signal in &self.signals {
            match *signal {
                DONE_BUT_NOT_CLOSED => s.push_str("; done but not closed"),
                OVERTAKEN => s.push_str(&format!(
                    "; overtaken ({} has arrived)",
                    self.overtaken_by.as_deref().unwrap_or("a later epoch")
                )),
                _ => s.push_str(&format!(
                    "; empty (it precedes {} epoch(s), {} precede it)",
                    self.precedes, self.preceded_by
                )),
            }
        }
        match self.changes_since_it_moved {
            SinceMoved::Changes(n) => s.push_str(&format!(
                "; {n}{} change(s) since it moved",
                if self.or_more { " or more" } else { "" }
            )),
            SinceMoved::Never => s.push_str("; never moved"),
        }
        s
    }
}

/// One open increment, named by id (reflow2's `IncrementId`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IncrementId {
    /// The planned epoch.
    pub epoch_id: String,
}

/// Every count of the open increments, and the oldest few by id only (reflow2's `OpenIncrementsById`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OpenIncrementsById {
    /// How many are open.
    pub open: usize,
    /// How many are done but not closed.
    pub done_but_not_closed: usize,
    /// How many are overtaken.
    pub overtaken: usize,
    /// How many are empty.
    pub empty: usize,
    /// How many show no signal.
    pub no_signal: usize,
    /// How many never moved.
    pub never_moved: usize,
    /// How many epochs their owner deferred.
    #[serde(skip_serializing_if = "is_zero")]
    pub deferred: usize,
    /// How many changes the design records.
    pub changes_recorded: usize,
    /// How many of those have no recorded time.
    pub changes_with_no_recorded_time: usize,
    /// How many open increments have no recorded time.
    pub increments_with_no_recorded_time: usize,
    /// The oldest, by id.
    pub increments: Vec<IncrementId>,
    /// Where they are listed in full, when any is open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_list: Option<String>,
}

/// Every open increment, with the counts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct OpenIncrements {
    /// How many are open.
    pub open: usize,
    /// How many are done but not closed.
    pub done_but_not_closed: usize,
    /// How many are overtaken.
    pub overtaken: usize,
    /// How many are empty.
    pub empty: usize,
    /// How many show no signal.
    pub no_signal: usize,
    /// How many never moved.
    pub never_moved: usize,
    /// How many epochs their owner deferred.
    #[serde(skip_serializing_if = "is_zero")]
    pub deferred: usize,
    /// How many changes the design records.
    pub changes_recorded: usize,
    /// How many of those have no recorded time.
    pub changes_with_no_recorded_time: usize,
    /// How many open increments have no recorded time.
    pub increments_with_no_recorded_time: usize,
    /// The increments, oldest first.
    pub increments: Vec<OpenIncrement>,
    /// How to read them, when any is open.
    #[serde(skip_serializing_if = "str::is_empty")]
    pub reads: &'static str,
    /// Where the rest are listed, when the list was cut.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_list: Option<String>,
}

impl OpenIncrements {
    /// At most `at_most` of them, each name cut to size.
    pub fn listed(&self, at_most: usize) -> OpenIncrements {
        let mut view = self.clone();
        view.increments.truncate(at_most);
        for i in &mut view.increments {
            if let Some(cut) = cut_name(&i.name) {
                i.name = cut;
                i.name_cut = true;
            }
        }
        if self.open > view.increments.len() {
            view.full_list = Some(format!(
                "graph_report with include_open_increments: true lists all {}.",
                self.open
            ));
        }
        view
    }

    /// Every count, and the `at_most` oldest by id only: what `graph_report`'s JSON carries unless every one is
    /// asked for (reflow2's `by_id`).
    pub fn by_id(&self, at_most: usize) -> OpenIncrementsById {
        OpenIncrementsById {
            open: self.open,
            done_but_not_closed: self.done_but_not_closed,
            overtaken: self.overtaken,
            empty: self.empty,
            no_signal: self.no_signal,
            never_moved: self.never_moved,
            deferred: self.deferred,
            changes_recorded: self.changes_recorded,
            changes_with_no_recorded_time: self.changes_with_no_recorded_time,
            increments_with_no_recorded_time: self.increments_with_no_recorded_time,
            increments: self
                .increments
                .iter()
                .take(at_most)
                .map(|i| IncrementId {
                    epoch_id: i.epoch_id.clone(),
                })
                .collect(),
            full_list: (self.open > 0).then(|| {
                format!(
                    "graph_report with include_open_increments: true lists all {} in full.",
                    self.open
                )
            }),
        }
    }

    /// The counts, in a line.
    pub(crate) fn counts_line(&self) -> String {
        let mut line = format!(
            "{} open increment(s) (planned and never closed): {} done but not closed, {} \
             overtaken, {} empty",
            self.open, self.done_but_not_closed, self.overtaken, self.empty
        );
        if self.deferred > 0 {
            line.push_str(&format!(
                "; {} deferred by their owner (closed for now, not listed)",
                self.deferred
            ));
        }
        line
    }
}

pub(crate) fn cut_name(name: &str) -> Option<String> {
    if name.chars().count() <= NAME_CHARS {
        return None;
    }
    let head: String = name.chars().take(NAME_CHARS).collect();
    let kept = match head.rfind(char::is_whitespace) {
        Some(at) if at > NAME_CHARS / 2 => head[..at].trim_end(),
        _ => head.as_str(),
    };
    Some(format!("{kept}…"))
}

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
pub fn open_increments(view: &dyn Reader, kept: &dyn Kept) -> Result<OpenIncrements, ChecksError> {
    let deliveries = Deliveries::of(view, Some(kept));
    let stands = deliveries.stands();
    // One that an accepted decision withdrew is not open, and overtakes none (the owner's word of 2026-12-23).
    let epochs = live_records(view, kept, names::record::DESIGN_EPOCH)?;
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
        } = scheduled_now(&deliveries, view, id)?;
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
            precedes: stands.near_ends(id, names::link::PRECEDES)?.stand.len(),
            preceded_by: stands.far_ends(id, names::link::PRECEDES)?.stand.len(),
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
    deliveries: &Deliveries<'_>,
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
        // or replaced (flo2-core's own, `reports::step`), a requirement marked `dropped`, and any item by an accepted decision, whatever was built for it (the owner's word of
        // 2026-12-23). It is still intended by nobody, so the rest decides whether the increment is done, and with
        // no rest it is empty.
        match item.record_type.as_str() {
            _ if deliveries.is_withdrawn(&l.from)? => plan.withdrawn += 1,
            names::record::REQUIREMENT => match deliveries.standing(&l.from)? {
                Standing::Delivered(by) => {
                    plan.delivered += 1;
                    if !deliveries.rests_on(&l.from, &by)?.is_empty() {
                        plan.on_a_check_that_shows_less += 1;
                    }
                }
                Standing::NotSaid(_) => plan.not_said += 1,
                Standing::InPart(_) => plan.in_part += 1,
                Standing::NotWanted(_) => plan.dropped += 1,
                Standing::Not => {}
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
/// of what a write touched (`reports::increment`) is held to read each of them as touching the increment.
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

#[cfg(test)]
mod tests {
    use super::cut_name;

    #[test]
    fn a_long_name_is_cut_at_a_space_past_its_middle() {
        assert_eq!(cut_name("short"), None);
        let long = "word ".repeat(30);
        let cut = cut_name(&long).expect("cut");
        assert!(cut.ends_with('…'));
        assert!(cut.chars().count() <= 77);
    }
}
