//! Which increment is current, and which open increments a write touched: the two readings `tools` asks after a
//! write's commit, for the field `increment` that `callpath`'s stage 12 puts on every write's reply (interface 6,
//! section 3; interface 10, section 11; detailed design 7, "The current increment, and what a write touched").
//!
//! Neither is a report or a check: they run no check, take no kept results, are never cut to a size and write
//! nothing. reflow2 0.105.0 has neither.
//!
//! A third reading is asked by `what_next`'s handler, a read: what is next in the current increment, for the field
//! `current_increment` of its reply (2026-12-16, the increment's sixth step; detailed design 7, "What is next in the
//! current increment"). Which increment is current is worked out for it by the function [`current`] is worked out
//! by, so the two cannot come to name different increments; it then answers what is scheduled for that increment,
//! with the unfinished items in the order their needs give, which `kinds` answers.
//!
//! An increment is open while its `status` reads `planned`, as `loop_status` reads it. The current one is the one a
//! session said, while it is open; otherwise the first in the line that has unfinished work, where unfinished is
//! `arrival_delta`'s reading of one scheduled item and nothing worked out a second time. The line is the owner's
//! (2026-12-16): an increment comes before another when a chain of PRECEDES links leads from it to the other; then
//! the lower `sequence`, one with none last; then the order `loop_status` lists the open increments in, by when
//! each was made and then by id. `loop_status` keeps its own order, which is reflow2's reply.
//!
//! A write touches an open increment when a record it named is the increment, is scheduled for it, or delivers
//! something scheduled for it: a file that realizes it, a check that verifies it, a capability that satisfies a
//! scheduled requirement, and that capability's files and checks. That is `loop_status`' reading of what moves an
//! open increment (`what_moves`), turned around to start from the written record, with the checks beside the files.
//!
//! A change event reaches what it changed (2026-12-16, the increment's fourth step): a write that names a change
//! event is read with every record the event is drawn CHANGED to, whether this write drew the link or an earlier one
//! did. A change event sent again with only its rationale commits the event's record alone, and without this it was
//! read as touching nothing.

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use graph::{Reader, Record, Value};
use kinds::epoch::plan::order_of_needs;
use schema::names;

use crate::ChecksError;
use crate::gaps::common::{out_of, text};
use crate::reports::arrival::{any_unfinished, unfinished_items};
use crate::reports::loop_status::open_increments::cut_name;

/// The status an open increment reads.
const PLANNED: &str = "planned";

/// The status an epoch that states none is read with, as everywhere.
const UNSTATED: &str = "arrived";

/// One open increment: its id, and its name as `loop_status` shows it where it lists the open increments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The increment's id.
    pub epoch_id: String,
    /// Its name, cut as `loop_status` cuts it; empty when it has none.
    pub name: String,
    /// Whether the name was cut.
    pub name_cut: bool,
}

/// What an id reads that was said to be the increment worked on and is not an open increment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotOpen {
    /// No DesignEpoch of this design holds the id.
    Gone,
    /// A DesignEpoch holds it, and this is the status it reads: `arrived` when it states none.
    Reads(String),
}

/// Which increment is current, with what it was worked out from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Current {
    /// The open increments, in order of id.
    pub open: Vec<Open>,
    /// The current increment's id: the one said, while it is open; otherwise the first in the line that has
    /// unfinished work; or none.
    pub current: Option<String>,
    /// Whether the current increment is the one said, not one worked out.
    pub by_session: bool,
    /// What the id this call sent reads, when it is not an open increment.
    pub sent_not_open: Option<NotOpen>,
    /// What the id the session holds reads, when it was the one to go by and is not an open increment.
    pub held_not_open: Option<NotOpen>,
}

/// Which increment is current on the design as `view` holds it. `sent` is the id this call said it is working on,
/// if it said one; `held` is the one the session said before, if it holds one. An id that is an open increment is
/// taken as said, `sent` before `held`, whatever the increment holds. With neither, the current increment is the
/// first in the line with unfinished work, each increment read only as far as its first unfinished item.
pub fn current(
    view: &dyn Reader,
    sent: Option<&str>,
    held: Option<&str>,
) -> Result<Current, ChecksError> {
    let (found, ()) = decided(view, sent, held, |id| {
        Ok(any_unfinished(view, id)?.then_some(()))
    })?;
    Ok(found)
}

/// Everything that decides which increment is current, said once for [`current`] and [`next_in_current`]: the open
/// increments, what was said and whether it is still open, and the line. The two differ in one thing, which each
/// hands in as `unfinished_in`: how an increment of the line is asked for its unfinished work. It answers something
/// when the increment has some, and the first increment of the line that does is the current one. What it answered
/// for that increment is handed back beside the answer, so nothing of the increment is read again; it is the
/// default when the current increment was said, when none is current, and when no increment is open.
fn decided<W: Default>(
    view: &dyn Reader,
    sent: Option<&str>,
    held: Option<&str>,
    mut unfinished_in: impl FnMut(&str) -> Result<Option<W>, ChecksError>,
) -> Result<(Current, W), ChecksError> {
    let records = open_records(view)?;
    let mut found = Current {
        open: records.iter().map(as_open).collect(),
        ..Current::default()
    };
    let is_open = |id: &str| records.iter().any(|r| r.id == id);
    let mut said = held;
    if let Some(sent) = sent {
        if is_open(sent) {
            said = Some(sent);
        } else {
            found.sent_not_open = Some(not_open(view, sent)?);
        }
    }
    if let Some(said) = said {
        if is_open(said) {
            found.current = Some(said.to_string());
            found.by_session = true;
            return Ok((found, W::default()));
        }
        found.held_not_open = Some(not_open(view, said)?);
    }
    for id in line(view, &records)? {
        if let Some(work) = unfinished_in(&id)? {
            found.current = Some(id);
            return Ok((found, work));
        }
    }
    Ok((found, W::default()))
}

/// One unfinished item of the current increment, as it is named where what is next is listed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextItem {
    /// The item's id.
    pub item_id: String,
    /// The item's type.
    pub item_type: String,
    /// What the record is called, cut as an increment's name is: its `name`, or a Question's `question`, the two
    /// properties the schema names the five schedulable types by. None when the record holds neither, or holds it
    /// empty: an item is never named by an empty string.
    pub name: Option<String>,
    /// Whether the name was cut.
    pub name_cut: bool,
}

/// What is scheduled for the current increment, by `arrival_delta`'s reading of each item.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scheduled {
    /// How many scheduled items read delivered.
    pub delivered: usize,
    /// How many are questions that were withdrawn.
    pub withdrawn: usize,
    /// How many are unfinished: every other scheduled item.
    pub unfinished: usize,
    /// The first of the unfinished items, as many as were asked for, in the order their needs give.
    pub next: Vec<NextItem>,
    /// One circle among the unfinished items the needs do not order: each item needing the next and the last the
    /// first, said from its least id. Empty when the needs order every one.
    pub circle: Vec<String>,
}

/// What is next in the current increment: which increment is current, as [`current`] answers it, and what is
/// scheduled for it when one is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NextInCurrent {
    /// Which increment is current, with the open increments it was worked out from.
    pub current: Current,
    /// What is scheduled for the current increment; none when no increment is current.
    pub scheduled: Option<Scheduled>,
}

/// What is next in the current increment on the design as `view` holds it, for the field `current_increment` of
/// `what_next`'s reply (interface 10, section 11; detailed design 7, "What is next in the current increment").
/// `held` is the increment the session said it is working on, if it holds one; a read sends none of its own. `show`
/// is how many unfinished items are named. It answers nothing on a design with no open increment, unless the
/// session holds an id that is no longer an open increment: then it answers that no increment is current and what
/// that id reads now (`Current`'s `held_not_open`), as the reading after a write does, so the read can say it.
///
/// Which increment is current is [`current`]'s answer for the same view and the same held id, worked out by the one
/// function the two share. Where `current` reads each increment of the line as far as its first unfinished item,
/// this reads each one's plan whole by [`unfinished_items`] and keeps the answer for the one that turns out
/// current, so no item's delivery is read twice. The unfinished items are then put in the order their needs give,
/// which `kinds` answers, and the name is read of each item shown and of no other.
pub fn next_in_current(
    view: &dyn Reader,
    held: Option<&str>,
    show: usize,
) -> Result<Option<NextInCurrent>, ChecksError> {
    let (current, read) = decided(view, None, held, |id| {
        let all = unfinished_items(view, id)?;
        Ok((!all.items.is_empty()).then_some(Some(all)))
    })?;
    if current.open.is_empty() && current.held_not_open.is_none() {
        return Ok(None);
    }
    let Some(id) = current.current.as_deref() else {
        return Ok(Some(NextInCurrent {
            current,
            scheduled: None,
        }));
    };
    // An increment taken as the session said it was read by nobody on the way here.
    let all = match read {
        Some(all) => all,
        None => unfinished_items(view, id)?,
    };
    let types: HashMap<&str, &str> = all
        .items
        .iter()
        .map(|(item_type, item_id, _)| (item_id.as_str(), item_type.as_str()))
        .collect();
    let ids: BTreeSet<String> = all.items.iter().map(|(_, id, _)| id.clone()).collect();
    let ordered = order_of_needs(view, &ids)?;
    let mut next = Vec::with_capacity(show.min(ordered.order.len()));
    for item_id in ordered.order.iter().take(show) {
        let item_type = types.get(item_id.as_str()).copied().unwrap_or_default();
        let record = view.record(item_type, item_id)?;
        let (name, name_cut) = record.as_ref().map_or((None, false), name_as_shown);
        next.push(NextItem {
            item_id: item_id.clone(),
            item_type: item_type.to_string(),
            name_cut,
            name,
        });
    }
    let scheduled = Scheduled {
        delivered: all.delivered,
        withdrawn: all.withdrawn,
        unfinished: all.items.len(),
        next,
        circle: ordered.circle,
    };
    Ok(Some(NextInCurrent {
        current,
        scheduled: Some(scheduled),
    }))
}

/// A record's name as an item is shown: its `name`, or for a question its `question`, the first that is not blank,
/// cut as `loop_status` cuts an open increment's name; and whether it was cut. None when the record holds neither,
/// or only blank ones. Said once, for what is next in the current increment, for what is accepted and scheduled
/// for nothing, and for a function a write left built with no requirement behind it (`reports/functions.rs`).
pub(crate) fn name_as_shown(record: &Record) -> (Option<String>, bool) {
    let called = ["name", "question"]
        .into_iter()
        .filter_map(|property| text(&record.properties, property))
        .find(|said| !said.trim().is_empty());
    let cut = called.and_then(cut_name);
    let name_cut = cut.is_some();
    (cut.or_else(|| called.map(str::to_string)), name_cut)
}

/// The records of the open increments, in order of id: one ask of the index for the DesignEpoch records whose
/// `status` reads `planned`. "Open" is said here once, for [`current`] and for the reading of which open increments
/// a walk's radius reaches (`reports/propagate/increments.rs`). It is also asked for what is accepted and
/// scheduled for nothing (`reports/unscheduled.rs`).
pub(crate) fn open_records(view: &dyn Reader) -> Result<Vec<Record>, ChecksError> {
    let mut records: Vec<Record> = view
        .records_by_property(
            names::record::DESIGN_EPOCH,
            "status",
            &Value::String(PLANNED.to_string()),
        )?
        .collect::<Result<_, _>>()?;
    records.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(records)
}

/// The open increments among `open` that a write touched, by id. `ids` is every id the write's list of changes
/// names: each record entry's id and both ends of each link entry. `events` is those of them that are change events:
/// the id of each ChangeEvent record entry created or changed, and the `from` end of each CHANGED link entry created
/// or changed. The CHANGED links out of each event are asked once, and each record one ends at is read as one of the
/// ids. The links out of each id are then read and followed toward the increments, never an increment's whole plan,
/// and no further once every open increment is touched.
pub fn touched(
    view: &dyn Reader,
    ids: &BTreeSet<String>,
    events: &BTreeSet<String>,
    open: &[Open],
) -> Result<BTreeSet<String>, ChecksError> {
    let mut found = BTreeSet::new();
    if open.is_empty() {
        return Ok(found);
    }
    let mut toward = Toward {
        view,
        open: open.iter().map(|o| o.epoch_id.as_str()).collect(),
        scheduled: HashMap::new(),
        satisfies: HashMap::new(),
    };
    // An increment's own record first, which needs no read.
    found.extend(
        ids.iter()
            .filter(|id| toward.open.contains(id.as_str()))
            .cloned(),
    );
    // Then what each change event is drawn CHANGED to, before the walk, so that no record's links are asked twice:
    // a record the write named itself is among the ids already.
    let mut changed = BTreeSet::new();
    for event in events {
        if found.len() == open.len() {
            break;
        }
        for link in out_of(view, event, names::link::CHANGED)? {
            if ids.contains(&link.to) {
                continue;
            }
            if toward.open.contains(link.to.as_str()) {
                found.insert(link.to.clone());
            }
            changed.insert(link.to);
        }
    }
    for id in ids.iter().chain(&changed) {
        // Once every open increment is touched there is nothing left to find: with one open increment, the
        // reading stops at the first record that touches it.
        if found.len() == open.len() {
            break;
        }
        toward.reached_from(id, &mut found)?;
        for link_type in [names::link::REALIZES, names::link::VERIFIES] {
            for delivers in out_of(view, id, link_type)? {
                toward.reached_from(&delivers.to, &mut found)?;
            }
        }
    }
    Ok(found)
}

/// The walk from a written record toward the open increments, each record's links read once.
struct Toward<'a> {
    view: &'a dyn Reader,
    open: HashSet<&'a str>,
    /// The open increments each record read so far is scheduled for.
    scheduled: HashMap<String, Vec<String>>,
    /// The records each record read so far satisfies.
    satisfies: HashMap<String, Vec<String>>,
}

impl Toward<'_> {
    /// The open increments `id` is scheduled for.
    fn scheduled_for(&mut self, id: &str) -> Result<&[String], ChecksError> {
        if !self.scheduled.contains_key(id) {
            let at: Vec<String> = out_of(self.view, id, names::link::SCHEDULED_FOR)?
                .into_iter()
                .map(|l| l.to)
                .filter(|to| self.open.contains(to.as_str()))
                .collect();
            self.scheduled.insert(id.to_string(), at);
        }
        Ok(self.scheduled.get(id).map_or(&[][..], Vec::as_slice))
    }

    /// The open increments `id` is scheduled for, and those a requirement it satisfies is scheduled for.
    fn reached_from(&mut self, id: &str, found: &mut BTreeSet<String>) -> Result<(), ChecksError> {
        found.extend(self.scheduled_for(id)?.iter().cloned());
        if !self.satisfies.contains_key(id) {
            let requirements: Vec<String> = out_of(self.view, id, names::link::SATISFIES)?
                .into_iter()
                .map(|l| l.to)
                .collect();
            self.satisfies.insert(id.to_string(), requirements);
        }
        for requirement in self.satisfies.get(id).cloned().unwrap_or_default() {
            found.extend(self.scheduled_for(&requirement)?.iter().cloned());
        }
        Ok(())
    }
}

/// An open increment's record as it is named: its id, and its name cut as `loop_status` cuts it.
pub(crate) fn as_open(epoch: &Record) -> Open {
    let name = text(&epoch.properties, "name").unwrap_or_default();
    let cut = cut_name(name);
    Open {
        epoch_id: epoch.id.clone(),
        name_cut: cut.is_some(),
        name: cut.unwrap_or_else(|| name.to_string()),
    }
}

fn not_open(view: &dyn Reader, id: &str) -> Result<NotOpen, ChecksError> {
    Ok(match view.record(names::record::DESIGN_EPOCH, id)? {
        None => NotOpen::Gone,
        Some(epoch) => NotOpen::Reads(
            text(&epoch.properties, "status")
                .unwrap_or(UNSTATED)
                .to_string(),
        ),
    })
}

/// Where an open increment stands when PRECEDES does not say: by `sequence`, one with none after those that have
/// one; then by when the store recorded its making, one with no such time first; then by id. The last two are the
/// order `loop_status` lists the open increments in.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Standing {
    no_sequence: bool,
    sequence: i64,
    made: Option<String>,
    id: String,
}

/// The open increments in the line, by id. With fewer than two there is no line to make and nothing is read.
fn line(view: &dyn Reader, open: &[Record]) -> Result<Vec<String>, ChecksError> {
    if open.len() < 2 {
        return Ok(open.iter().map(|e| e.id.clone()).collect());
    }
    let mut standings = Vec::with_capacity(open.len());
    for epoch in open {
        let sequence = epoch.properties.get("sequence").and_then(Value::as_i64);
        standings.push(Standing {
            no_sequence: sequence.is_none(),
            sequence: sequence.unwrap_or_default(),
            made: view
                .stamps(names::record::DESIGN_EPOCH, &epoch.id)?
                .and_then(|s| s.created),
            id: epoch.id.clone(),
        });
    }
    let at: HashMap<&str, usize> = open
        .iter()
        .enumerate()
        .map(|(i, e)| (e.id.as_str(), i))
        .collect();
    // The PRECEDES links out of each epoch reached, asked once however many increments lead to it.
    let mut later: HashMap<String, Vec<String>> = HashMap::new();
    let mut reaches: Vec<HashSet<usize>> = Vec::with_capacity(open.len());
    for epoch in open {
        let mut reached = HashSet::new();
        let mut seen: HashSet<String> = HashSet::from([epoch.id.clone()]);
        let mut queue: VecDeque<String> = VecDeque::from([epoch.id.clone()]);
        while let Some(from) = queue.pop_front() {
            if !later.contains_key(&from) {
                let next: Vec<String> = out_of(view, &from, names::link::PRECEDES)?
                    .into_iter()
                    .map(|l| l.to)
                    .collect();
                later.insert(from.clone(), next);
            }
            for next in later.get(&from).cloned().unwrap_or_default() {
                if !seen.insert(next.clone()) {
                    continue;
                }
                if let Some(i) = at.get(next.as_str()) {
                    reached.insert(*i);
                }
                queue.push_back(next);
            }
        }
        reaches.push(reached);
    }
    Ok(placed(&standings, &reaches)
        .into_iter()
        .map(|i| standings[i].id.clone())
        .collect())
}

/// The line, as places in `standings`: the increments placed one at a time, each time the lowest standing among
/// those not yet placed that no other unplaced one reaches. `reaches[i]` holds the increments a chain of PRECEDES
/// links leads to from increment `i`. When none is free, PRECEDES runs in a circle among what is left, and what is
/// left is placed by standing.
fn placed(standings: &[Standing], reaches: &[HashSet<usize>]) -> Vec<usize> {
    let mut left: Vec<usize> = (0..standings.len()).collect();
    let mut line = Vec::with_capacity(left.len());
    while !left.is_empty() {
        let free = left
            .iter()
            .copied()
            .filter(|&one| {
                !left
                    .iter()
                    .any(|&other| other != one && reaches[other].contains(&one))
            })
            .min_by(|a, b| standings[*a].cmp(&standings[*b]));
        match free {
            Some(next) => {
                line.push(next);
                left.retain(|&one| one != next);
            }
            None => {
                left.sort_by(|a, b| standings[*a].cmp(&standings[*b]));
                line.append(&mut left);
            }
        }
    }
    line
}

#[cfg(test)]
mod tests {
    use graph::Properties;
    use graph::stand_in::StandInReader;
    use kinds::typed_links::schedule::live_plan;

    use super::*;
    use crate::reports::loop_status::open_increments::what_moves;

    /// Whether an increment has unfinished work is `arrival_delta`'s reading and no second one: read one link at
    /// a time and stopped at the first unfinished item, it says what the whole list of unfinished items says.
    #[test]
    fn whether_anything_is_unfinished_is_what_the_list_of_unfinished_items_says() {
        let mut design = StandInReader::new();
        for (id, status) in [
            ("q:asked", "asked"),
            ("q:answered", "answered"),
            ("q:withdrawn", "withdrawn"),
        ] {
            design = design.with_record(
                names::record::QUESTION,
                id,
                graph::props! {"question" => id, "status" => status},
            );
        }
        design = design.with_record(
            names::record::REQUIREMENT,
            "req:unmet",
            graph::props! {"name" => "Unmet"},
        );
        for (item, epoch) in [
            // Nothing unfinished: an answered question, a withdrawn one, and a link from an id no record holds.
            ("q:answered", "epoch:done"),
            ("q:withdrawn", "epoch:done"),
            ("req:deleted", "epoch:done"),
            // The unfinished item is the last link read, the first, and one moved to another increment.
            ("q:answered", "epoch:last"),
            ("req:unmet", "epoch:last"),
            ("q:asked", "epoch:first"),
            ("q:withdrawn", "epoch:first"),
        ] {
            design = design.with_link(names::link::SCHEDULED_FOR, item, epoch, Properties::new());
        }
        for (epoch, unfinished) in [
            ("epoch:done", false),
            ("epoch:last", true),
            ("epoch:first", true),
            ("epoch:empty", false),
        ] {
            assert_eq!(
                any_unfinished(&design, epoch).unwrap(),
                unfinished,
                "{epoch}"
            );
            assert_eq!(
                !unfinished_items(&design, epoch).unwrap().items.is_empty(),
                unfinished,
                "{epoch}"
            );
        }
        // Stopped at the first unfinished item: the one link read, its record found and read, and its schedule.
        let before = design.counter().total();
        assert!(any_unfinished(&design, "epoch:first").unwrap());
        assert_eq!(design.counter().total() - before, 5);
    }

    /// Whatever `loop_status` reads as moving an open increment is read here as touching it: for every item
    /// scheduled for an open increment, each record `what_moves` gives. The design holds each shape that reading
    /// follows: a scheduled capability with a file, a scheduled requirement with a file of its own, and
    /// capabilities that satisfy it, with and without files.
    #[test]
    fn whatever_loop_status_reads_as_moving_an_open_increment_is_read_as_touching_it() {
        let mut design = StandInReader::new();
        for (record_type, id, status) in [
            (names::record::DESIGN_EPOCH, "epoch:one", Some(PLANNED)),
            (names::record::DESIGN_EPOCH, "epoch:two", Some(PLANNED)),
            (names::record::REQUIREMENT, "req:kept", None),
            (names::record::REQUIREMENT, "req:other", None),
            (names::record::CAPABILITY, "cap:scheduled", None),
            (names::record::CAPABILITY, "cap:keeps", None),
            (names::record::CAPABILITY, "cap:keeps-too", None),
            (names::record::QUESTION, "q:which", None),
        ] {
            let mut properties = graph::props! {"name" => id};
            if let Some(status) = status {
                properties.insert("status".into(), Value::from(status));
            }
            design = design.with_record(record_type, id, properties);
        }
        for (link_type, from, to) in [
            (names::link::SCHEDULED_FOR, "req:kept", "epoch:one"),
            (names::link::SCHEDULED_FOR, "cap:scheduled", "epoch:one"),
            (names::link::SCHEDULED_FOR, "req:other", "epoch:two"),
            (names::link::SCHEDULED_FOR, "q:which", "epoch:two"),
            (names::link::SCHEDULED_FOR, "cap:scheduled", "epoch:two"),
            (names::link::REALIZES, "art:scheduled", "cap:scheduled"),
            (names::link::REALIZES, "art:kept", "req:kept"),
            (names::link::REALIZES, "art:keeps", "cap:keeps"),
            (names::link::REALIZES, "art:keeps-again", "cap:keeps"),
            (names::link::SATISFIES, "cap:keeps", "req:kept"),
            (names::link::SATISFIES, "cap:keeps-too", "req:kept"),
            (names::link::SATISFIES, "cap:keeps-too", "req:other"),
        ] {
            design = design.with_link(link_type, from, to, Properties::new());
        }
        let open = current(&design, None, None).unwrap().open;
        assert_eq!(open.len(), 2);
        let mut held = 0;
        for increment in &open {
            let plan = live_plan(&design, &increment.epoch_id).unwrap();
            assert!(!plan.is_empty());
            for (item_type, item_id, _) in &plan {
                for moves in what_moves(&design, item_type, item_id).unwrap() {
                    let read = touched(
                        &design,
                        &BTreeSet::from([moves.clone()]),
                        &BTreeSet::new(),
                        &open,
                    )
                    .unwrap();
                    assert!(
                        read.contains(&increment.epoch_id),
                        "{moves} moves {} through {item_id} and is not read as touching it: {read:?}",
                        increment.epoch_id
                    );
                    held += 1;
                }
            }
        }
        // Each item, each file and each capability on the way, counted once for each item it moves.
        assert_eq!(held, (1 + 1 + 3 + 1) + 2 + (1 + 1) + 1 + 2);
    }

    fn standing(id: &str, sequence: Option<i64>, made: Option<&str>) -> Standing {
        Standing {
            no_sequence: sequence.is_none(),
            sequence: sequence.unwrap_or_default(),
            made: made.map(str::to_string),
            id: id.to_string(),
        }
    }

    fn the_line(standings: &[Standing], precedes: &[(usize, usize)]) -> Vec<String> {
        // What each reaches down a chain: the links given, closed over.
        let mut reaches: Vec<HashSet<usize>> = vec![HashSet::new(); standings.len()];
        for &(from, to) in precedes {
            reaches[from].insert(to);
        }
        loop {
            let mut grew = false;
            for from in 0..reaches.len() {
                let further: Vec<usize> = reaches[from]
                    .iter()
                    .flat_map(|&to| reaches[to].iter().copied())
                    .filter(|&to| to != from)
                    .collect();
                for to in further {
                    grew |= reaches[from].insert(to);
                }
            }
            if !grew {
                break;
            }
        }
        placed(standings, &reaches)
            .into_iter()
            .map(|i| standings[i].id.clone())
            .collect()
    }

    #[test]
    fn precedes_orders_two_increments_against_the_order_they_were_made_in() {
        // The later one was made a month before the earlier one, and has the lower sequence too.
        let standings = [
            standing("epoch:later", Some(1), Some("2026-11-16T00:00:00Z")),
            standing("epoch:earlier", Some(9), Some("2026-12-09T00:00:00Z")),
        ];
        assert_eq!(
            the_line(&standings, &[]),
            ["epoch:later", "epoch:earlier"],
            "with no link, the lower sequence is first"
        );
        assert_eq!(
            the_line(&standings, &[(1, 0)]),
            ["epoch:earlier", "epoch:later"],
            "a PRECEDES link from the one made last puts it first"
        );
    }

    #[test]
    fn where_precedes_does_not_order_two_the_lower_sequence_is_first_and_none_is_last() {
        let standings = [
            standing("epoch:a", None, Some("2026-01-01T00:00:00Z")),
            standing("epoch:b", Some(40), Some("2026-03-01T00:00:00Z")),
            standing("epoch:c", Some(30), Some("2026-06-01T00:00:00Z")),
        ];
        assert_eq!(the_line(&standings, &[]), ["epoch:c", "epoch:b", "epoch:a"]);
    }

    #[test]
    fn where_sequence_does_not_order_two_they_stand_as_they_are_listed_today() {
        // By when each was made, one with no such time first, then by id.
        let standings = [
            standing("epoch:z", Some(5), Some("2026-02-01T00:00:00Z")),
            standing("epoch:y", Some(5), Some("2026-03-01T00:00:00Z")),
            standing("epoch:x", Some(5), None),
            standing("epoch:w", Some(5), Some("2026-03-01T00:00:00Z")),
        ];
        assert_eq!(
            the_line(&standings, &[]),
            ["epoch:x", "epoch:z", "epoch:w", "epoch:y"]
        );
    }

    #[test]
    fn a_chain_through_other_epochs_orders_and_only_what_it_orders() {
        // 0 comes before 2 down a chain; 1 is ordered by nothing and has the lowest sequence.
        let standings = [
            standing("epoch:first", Some(50), None),
            standing("epoch:free", Some(10), None),
            standing("epoch:last", Some(20), None),
        ];
        assert_eq!(
            the_line(&standings, &[(0, 2)]),
            ["epoch:free", "epoch:first", "epoch:last"],
            "each time the lowest standing among those nothing unplaced comes before"
        );
    }

    #[test]
    fn a_circle_of_precedes_is_placed_by_standing_and_nothing_fails() {
        let standings = [
            standing("epoch:a", Some(3), None),
            standing("epoch:b", Some(2), None),
            standing("epoch:c", Some(1), None),
            standing("epoch:apart", Some(9), None),
        ];
        // a, b and c precede each other in a circle; the fourth is apart from it.
        assert_eq!(
            the_line(&standings, &[(0, 1), (1, 2), (2, 0)]),
            ["epoch:apart", "epoch:c", "epoch:b", "epoch:a"],
            "what no unplaced increment comes before is placed first, then the circle by standing"
        );
        // Every increment is placed once, whatever the links.
        let line = the_line(&standings, &[(0, 1), (1, 0), (2, 2), (3, 0)]);
        assert_eq!(line.len(), 4);
        assert_eq!(line.iter().collect::<HashSet<_>>().len(), 4);
    }
}
