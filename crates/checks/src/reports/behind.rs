//! What stands unanswered behind a source: the reading of step 1 of the increment "a change leaves something owed"
//! (interface 6, section 3; detailed design 7, "What stands unanswered behind a source"). When the words of a
//! requirement, an accepted decision or an interface change, the files and checks that stand behind it on the direct
//! thread have not answered that change until each answers again: a file by a checksum accepted, a check by a run
//! recorded. This reading says which have not.
//!
//! It is no report and no check: it runs no check and writes nothing, and it is worked out on each ask from two
//! times `graph` keeps beside every record (interface 3, rule 9), never stored as a mark. reflow2 0.105.0 keeps
//! neither time and has no such reading. No tool asks for it yet: what a write left unanswered is said in the write's
//! reply by step 3 of the increment, and the gap list and the loop's reading by step 4.
//!
//! **The rule.** An item is unanswered behind a source while the time it last answered is absent, or is not later
//! than the time the source's words last changed. A tie reads unanswered. A source with no words time has nothing
//! unanswered behind it: it was stored, or brought in, before the time was kept.
//!
//! **Which records.** The thread is data, and it is `kinds`' (`kinds::common::definitions::DIRECT_THREAD`): the
//! kinds of source, the values of a property with which a record is a source, and for each the rows that lead from
//! an item to it. This module is handed the table and names no record type and no link type of its own. A row is
//! read back from the source, by the links into each id: its last step first, and the records its first step
//! leaves are its items. The records between two steps are the path. They are crossed and never listed.
//!
//! **What is left out.** A source an accepted decision has withdrawn, and an acknowledging decision, are no
//! source. A withdrawn record on the path is not crossed. An item is left out when it has no record of the row's
//! type, when it is withdrawn, or when its standing is one the table says ends it. A record that was deleted took
//! its links with it, so it is nowhere on a thread.
//!
//! **What is read.** One ask for the source's times; then, only for a source that holds a words time, the links
//! into each id on a row, each asked once in a reading however many rows and sources cross it, and one ask for the
//! times of each record a row ends at. Whether a record is withdrawn is asked only of a record that would be
//! crossed or listed, and an item's standing only of one that would be listed.
//!
//! **Two answers a person gives in words** (step 2 of the increment). "Looked at, no change needed" answers for one
//! item behind one source, and "wording only" for every item behind one source. Each is an acknowledgement, written
//! by `acknowledge_gaps` exactly as reflow2 0.105.0 writes any other, under an id this module makes from the
//! source, the item when there is one, and the source's words time ([`item_answer_id`],
//! [`wording_only_answer_id`]). Nothing marks the item: the reading looks the acknowledgement up, by that id, for
//! an item it would otherwise list, and leaves the item out while the acknowledging decision is accepted. Since the
//! words time is in the id, an answer holds for the words it was given on: when they change again the reading
//! looks for another id and finds none, and nothing was deleted. A "wording only" answer covers every item behind
//! the source until its words next change, a file drawn behind it afterwards included.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use graph::{Reader, Value, fnv1a};
use kinds::common::definitions::{ThreadItem, ThreadSource};
use views::{Kept, Withdrawn};

use crate::ChecksError;
use crate::finding::{acknowledgement_id, is_an_acknowledgement};
use crate::gaps::common::text;
use crate::run::{Until, acknowledgement};

/// One item that has not answered since the words of the source it stands behind last changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnansweredItem {
    /// The item's record type, as the thread's row names it.
    pub record_type: String,
    /// Its id.
    pub id: String,
    /// When it last answered: a time not later than the source's words time, or none when it never answered.
    pub answered: Option<String>,
    /// The id under which "looked at, no change needed" is recorded for this item behind this source, as the
    /// source's words now stand ([`item_answer_id`]): what a caller hands `acknowledge_gaps` as `gap_id`.
    pub gap_id: String,
}

/// One source and what stands unanswered behind it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unanswered {
    /// The source's record type.
    pub source_type: String,
    /// Its id.
    pub source: String,
    /// When its words last changed.
    pub words: String,
    /// The id under which "wording only" is recorded for this source, as its words now stand
    /// ([`wording_only_answer_id`]): one acknowledgement under it answers for every item behind the source.
    pub wording_only_gap_id: String,
    /// The items, in order of id and then of record type. Empty only when `more` says the walk stopped before it
    /// came to one.
    pub items: Vec<UnansweredItem>,
    /// Whether the walk stopped at its cap before it had read everything behind the source: there is at least one
    /// item more, or there are records or links behind the source it did not read.
    pub more: bool,
}

/// The id both answers are made by: `gap:` and 16 hex digits, as a finding's id is made, from what kind of answer
/// it is, the records it is about and the time the source's words last changed. No finding has either name, so
/// no finding's id is one of these.
fn answer_id(kind: &str, about: &str, words: &str) -> String {
    format!("gap:{:016x}", fnv1a(&format!("{kind}|{about}|{words}")))
}

/// The id under which "looked at, no change needed" is recorded for the item `item` behind the source `source`,
/// whose words last changed at `words`. An acknowledgement written under it clears that item behind that source,
/// and no other, until the source's words change again.
pub fn item_answer_id(source: &str, item: &str, words: &str) -> String {
    answer_id("unanswered_item", &format!("{item},{source}"), words)
}

/// The id under which "wording only" is recorded for the source `source`, whose words last changed at `words`. An
/// acknowledgement written under it clears every item behind the source until its words change again, a file
/// drawn behind it afterwards included.
pub fn wording_only_answer_id(source: &str, words: &str) -> String {
    answer_id("wording_only", source, words)
}

/// One of the two answers, as [`recorded_answer`] found an acknowledgement's id to be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedAnswer {
    /// The source's record type.
    pub source_type: String,
    /// The source the answer was given behind.
    pub source: String,
    /// The one item it answers for; none when it is "wording only" and answers for every item.
    pub item: Option<String>,
    /// The time the source's words last changed, which the answer holds for.
    pub words: String,
}

/// Whether an acknowledgement under `gap_id`, about the records `affected`, is one of the two answers as the
/// design now stands, and which. It is one when a record among `affected` is a source by `thread` that holds a
/// words time and stands, and `gap_id` is that source's "wording only" id, or its id for another record among
/// `affected` as the item. An id made for earlier words is none, and neither is one whose source `affected` does
/// not name.
///
/// It reads, for each record of `affected`, its times once for each kind of source until one holds it, and its
/// record when that kind is told apart by a value: what it reads follows the caller's own list.
pub fn recorded_answer(
    view: &dyn Reader,
    thread: &[ThreadSource],
    gap_id: &str,
    affected: &[String],
) -> Result<Option<RecordedAnswer>, ChecksError> {
    let given = acknowledgement_id(gap_id);
    for source in affected {
        if is_an_acknowledgement(source) {
            continue;
        }
        for of in thread {
            let Some(words) = view.stamps(of.record_type, source)?.and_then(|s| s.words) else {
                continue;
            };
            let all = acknowledgement_id(&wording_only_answer_id(source, &words));
            let item = if given == all {
                Some(None)
            } else {
                affected
                    .iter()
                    .find(|item| {
                        *item != source
                            && given == acknowledgement_id(&item_answer_id(source, item, &words))
                    })
                    .map(|item| Some(item.clone()))
            };
            let Some(item) = item else {
                continue;
            };
            if !(of.only_while.is_empty() && of.never_while.is_empty())
                && !view
                    .record(of.record_type, source)?
                    .is_some_and(|record| stands(of, &record.properties))
            {
                continue;
            }
            return Ok(Some(RecordedAnswer {
                source_type: of.record_type.to_string(),
                source: source.clone(),
                item,
                words,
            }));
        }
    }
    Ok(None)
}

/// The name the whole-design reading is kept under with its view.
const KEPT: &str = "checks: what stands unanswered behind each source";

/// The whole-design reading as it is kept for one commit: the result, beside the table it was read by.
#[derive(Debug)]
struct KeptReading {
    thread: Vec<ThreadSource>,
    found: Arc<Vec<Unanswered>>,
}

/// How it is asked whether an accepted decision has withdrawn a record.
enum Withdrawal<'a> {
    /// From the set the design keeps: for the whole design.
    Kept(&'a dyn Kept),
    /// From the one record's own links: after a write, where the set may not be built.
    Read(&'a Withdrawn),
}

/// One reading: the view, how withdrawn is asked, and what has been asked so far.
struct Walk<'a> {
    view: &'a dyn Reader,
    withdrawal: Withdrawal<'a>,
    /// The most links the walk takes from the answer to one ask: one past the cap, so that a longer list is known
    /// to be longer. The view may have read more of them by then, a chunk at a time.
    limit: usize,
    /// Whether an ask left links unread.
    cut: bool,
    /// The records the links of one type into an id leave, by the id and the link type.
    into: HashMap<(String, &'static str), Arc<[String]>>,
    /// Whether a record is withdrawn, where that was read from its own links.
    withdrawn: HashMap<String, bool>,
    /// When a record of a type last answered; `None` for no such record.
    answered: HashMap<(&'static str, String), Option<Option<String>>>,
    /// Whether an item's standing ends it.
    ended: HashMap<(&'static str, String), bool>,
}

impl<'a> Walk<'a> {
    fn new(view: &'a dyn Reader, withdrawal: Withdrawal<'a>, cap: usize) -> Self {
        Self {
            view,
            withdrawal,
            limit: cap.saturating_add(1),
            cut: false,
            into: HashMap::new(),
            withdrawn: HashMap::new(),
            answered: HashMap::new(),
            ended: HashMap::new(),
        }
    }

    /// The records the links of one type into `id` leave, asked of the view the first time only, and no more of
    /// them taken than the limit.
    fn into(&mut self, id: &str, link_type: &'static str) -> Result<Arc<[String]>, ChecksError> {
        let key = (id.to_string(), link_type);
        if let Some(known) = self.into.get(&key) {
            return Ok(Arc::clone(known));
        }
        let mut ends = Vec::new();
        for link in self.view.links_in(id, Some(link_type))? {
            let link = link?;
            if ends.len() == self.limit {
                self.cut = true;
                break;
            }
            ends.push(link.from);
        }
        let ends: Arc<[String]> = ends.into();
        self.into.insert(key, Arc::clone(&ends));
        Ok(ends)
    }

    fn is_withdrawn(&mut self, id: &str) -> Result<bool, ChecksError> {
        match &self.withdrawal {
            Withdrawal::Kept(kept) => Ok(kept.is_withdrawn(id)?),
            Withdrawal::Read(definition) => {
                if let Some(known) = self.withdrawn.get(id) {
                    return Ok(*known);
                }
                let withdrawn = definition.is_withdrawn_in(self.view, id)?;
                self.withdrawn.insert(id.to_string(), withdrawn);
                Ok(withdrawn)
            }
        }
    }

    /// When the record `id` of `record_type` last answered; the outer `None` for no such record.
    fn answered(
        &mut self,
        record_type: &'static str,
        id: &str,
    ) -> Result<Option<Option<String>>, ChecksError> {
        let key = (record_type, id.to_string());
        if let Some(known) = self.answered.get(&key) {
            return Ok(known.clone());
        }
        let answered = self.view.stamps(record_type, id)?.map(|s| s.answered);
        self.answered.insert(key, answered.clone());
        Ok(answered)
    }

    /// Whether the standing of the item `id` ends it: its `property` reads one of the values the table names. An
    /// item the table names no value for is not read.
    fn ended(&mut self, property: &str, item: &ThreadItem, id: &str) -> Result<bool, ChecksError> {
        if item.never_while.is_empty() {
            return Ok(false);
        }
        let key = (item.record_type, id.to_string());
        if let Some(known) = self.ended.get(&key) {
            return Ok(*known);
        }
        let ended = self
            .view
            .record(item.record_type, id)?
            .is_some_and(|record| {
                text(&record.properties, property).is_some_and(|v| item.never_while.contains(&v))
            });
        self.ended.insert(key, ended);
        Ok(ended)
    }

    /// Whether an accepted acknowledgement is recorded under `gap_id`: one record read.
    fn is_answered_in_words(&self, gap_id: &str) -> Result<bool, ChecksError> {
        Ok(acknowledgement(self.view, gap_id)?.is_some())
    }

    /// What stands unanswered behind the source `id`, whose words last changed at `words`, and whether the walk
    /// stopped at `cap`: at the first item past `cap` items, at the first record past `cap` records crossed at one
    /// step of a row, or at a record with more links into it than the walk takes. The items come in order of id.
    ///
    /// An item that would be listed is first looked up among the answers given in words: "wording only" for the
    /// source, asked once and only when the first such item is found, and then the item's own. So a source with
    /// nothing unanswered behind it costs no ask more, and an answered item does not count towards `cap`. With
    /// "wording only" recorded nothing stands unanswered, whatever the walk left unread.
    fn behind(
        &mut self,
        source: &ThreadSource,
        id: &str,
        words: &str,
        cap: usize,
    ) -> Result<(Vec<UnansweredItem>, bool), ChecksError> {
        let mut items: Vec<UnansweredItem> = Vec::new();
        let mut listed: BTreeSet<(String, &'static str)> = BTreeSet::new();
        let mut stopped = false;
        let mut asked_of_the_source = false;
        let mut answered_in_words: HashSet<String> = HashSet::new();
        'rows: for row in source.rows {
            let Some((first, path)) = row.steps.split_first() else {
                continue;
            };
            // The path, from the source outward: the row's last step first.
            let mut at = vec![id.to_string()];
            for step in path.iter().rev() {
                let mut next: Vec<String> = Vec::new();
                let mut reached: HashSet<String> = HashSet::new();
                'step: for from in &at {
                    for &link_type in *step {
                        for end in self.into(from, link_type)?.iter() {
                            if reached.contains(end) {
                                continue;
                            }
                            if next.len() == cap {
                                stopped = true;
                                break 'step;
                            }
                            reached.insert(end.clone());
                            if !self.is_withdrawn(end)? {
                                next.push(end.clone());
                            }
                        }
                    }
                }
                at = next;
            }
            // The row's first step leaves its items.
            let of = row.item.record_type;
            for from in &at {
                for &link_type in *first {
                    for end in self.into(from, link_type)?.iter() {
                        if listed.contains(&(end.clone(), of)) {
                            continue;
                        }
                        let Some(answered) = self.answered(of, end)? else {
                            continue;
                        };
                        if answered.as_deref().is_some_and(|at| at > words) {
                            continue;
                        }
                        if self.is_withdrawn(end)? || self.ended(source.property, &row.item, end)? {
                            continue;
                        }
                        if answered_in_words.contains(end) {
                            continue;
                        }
                        if !asked_of_the_source {
                            asked_of_the_source = true;
                            if self.is_answered_in_words(&wording_only_answer_id(id, words))? {
                                return Ok((Vec::new(), false));
                            }
                        }
                        let gap_id = item_answer_id(id, end, words);
                        if self.is_answered_in_words(&gap_id)? {
                            answered_in_words.insert(end.clone());
                            continue;
                        }
                        if items.len() == cap {
                            stopped = true;
                            break 'rows;
                        }
                        listed.insert((end.clone(), of));
                        items.push(UnansweredItem {
                            record_type: of.to_string(),
                            id: end.clone(),
                            answered,
                            gap_id,
                        });
                    }
                }
            }
        }
        items.sort_by(|a, b| (&a.id, &a.record_type).cmp(&(&b.id, &b.record_type)));
        Ok((items, stopped || self.cut))
    }
}

/// Whether a record with these properties stands as a source of its kind: its `property` reads one of the values
/// the table asks for, when it asks for any, and none of the values it rules out.
fn stands(source: &ThreadSource, properties: &graph::Properties) -> bool {
    let value = text(properties, source.property);
    (source.only_while.is_empty() || value.is_some_and(|v| source.only_while.contains(&v)))
        && !value.is_some_and(|v| source.never_while.contains(&v))
}

/// What stands unanswered behind one source, or nothing. `thread` is the table of the direct thread, `withdrawn`
/// what withdraws a record (both `kinds`' definitions), and `view` reads the design, after a write's commit when a
/// write asks.
///
/// It answers nothing when `source_type` is no kind of source in the table, when the record is an acknowledging
/// decision, holds no words time, does not stand as a source (a decision not accepted, a requirement dropped), or
/// is withdrawn, and when every item behind it answered after its words last changed or is answered in words
/// (step 2 of the increment: an accepted acknowledgement under the item's id or under the source's "wording only"
/// id). A record that holds no words time costs one ask.
///
/// The walk lists at most `cap` items, crosses at most `cap` records at each step of a row, and takes at most one
/// link past `cap` from the answer to any one ask, and says in `more` that it stopped there. A walk that stopped
/// before it came to an item answers the source with no item and `more` set.
///
/// `cap` bounds what the walk takes, and so the asks it makes, and not what the store reads for an ask: `graph`
/// reads the links at a record in chunks of 256, so one ask can read up to that many links whatever the walk
/// takes of them. And `cap` is applied at each step of a row, so the most the walk can ask grows with the square
/// of `cap`. Neither grows with the design. Bounding the stored items a write's reading may read is step 3 of the
/// increment's, with an ask of `graph` for a record's links that reads no more than a number it is handed.
pub fn unanswered_behind(
    view: &dyn Reader,
    withdrawn: &Withdrawn,
    thread: &[ThreadSource],
    source_type: &str,
    source: &str,
    cap: usize,
) -> Result<Option<Unanswered>, ChecksError> {
    let Some(of) = thread.iter().find(|s| s.record_type == source_type) else {
        return Ok(None);
    };
    if is_an_acknowledgement(source) {
        return Ok(None);
    }
    let Some(words) = view.stamps(of.record_type, source)?.and_then(|s| s.words) else {
        return Ok(None);
    };
    if !(of.only_while.is_empty() && of.never_while.is_empty()) {
        let Some(record) = view.record(of.record_type, source)? else {
            return Ok(None);
        };
        if !stands(of, &record.properties) {
            return Ok(None);
        }
    }
    let mut walk = Walk::new(view, Withdrawal::Read(withdrawn), cap);
    if walk.is_withdrawn(source)? {
        return Ok(None);
    }
    let (items, more) = walk.behind(of, source, &words, cap)?;
    Ok((more || !items.is_empty()).then(|| Unanswered {
        source_type: of.record_type.to_string(),
        source: source.to_string(),
        wording_only_gap_id: wording_only_answer_id(source, &words),
        words,
        items,
        more,
    }))
}

/// What stands unanswered behind every source of the design: one entry for each source with at least one item, in
/// the order of the table's kinds of source and then of id. Nothing is capped. An item answered in words is left
/// out as one that answered is.
///
/// The result is kept with the view under its own name, for one commit: a second ask at the same commit, with the
/// same table, reads nothing. Every commit lets go of it, one that only marks an answer included (detailed design
/// 3), and the commit that writes an acknowledgement too, so a kept result never outlives an answer.
///
/// A kind of source the table tells apart by a value is found through the index, one ask for each value; any other
/// by one pass over its type. When the call's time is used, or the view is stopped, the reading fails as stopped and
/// nothing is kept.
pub fn unanswered_in_design(
    view: &dyn Reader,
    views: &dyn Kept,
    thread: &[ThreadSource],
    until: Until,
) -> Result<Arc<Vec<Unanswered>>, ChecksError> {
    if let Some(kept) = views::kept::<KeptReading>(views, KEPT)
        && kept.thread == thread
    {
        return Ok(Arc::clone(&kept.found));
    }
    let mut walk = Walk::new(view, Withdrawal::Kept(views), usize::MAX);
    let mut found = Vec::new();
    for source in thread {
        let mut ids: BTreeSet<String> = BTreeSet::new();
        if source.only_while.is_empty() {
            for record in view.records_of_type(source.record_type)? {
                let record = record?;
                if stands(source, &record.properties) {
                    ids.insert(record.id);
                }
            }
        } else {
            for value in source.only_while {
                let value = Value::String(value.to_string());
                for record in
                    view.records_by_property(source.record_type, source.property, &value)?
                {
                    let record = record?;
                    if stands(source, &record.properties) {
                        ids.insert(record.id);
                    }
                }
            }
        }
        for id in ids {
            if until.is_past() {
                return Err(ChecksError::Stopped);
            }
            if is_an_acknowledgement(&id) {
                continue;
            }
            let Some(words) = view.stamps(source.record_type, &id)?.and_then(|s| s.words) else {
                continue;
            };
            if walk.is_withdrawn(&id)? {
                continue;
            }
            let (items, more) = walk.behind(source, &id, &words, usize::MAX)?;
            if !items.is_empty() {
                found.push(Unanswered {
                    source_type: source.record_type.to_string(),
                    wording_only_gap_id: wording_only_answer_id(&id, &words),
                    source: id,
                    words,
                    items,
                    more,
                });
            }
        }
    }
    let found = Arc::new(found);
    let kept = views::keep(
        views,
        KEPT,
        Arc::new(KeptReading {
            thread: thread.to_vec(),
            found: Arc::clone(&found),
        }),
    );
    // What is kept is this result, unless a reading by another table was kept first at this commit.
    Ok(if kept.thread == thread {
        Arc::clone(&kept.found)
    } else {
        found
    })
}
