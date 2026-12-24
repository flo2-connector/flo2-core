//! What stands unanswered behind a source: the reading of step 1 of the increment "a change leaves something owed"
//! (interface 6, section 3; detailed design 7, "What stands unanswered behind a source"). When the words of a
//! requirement, an accepted decision or an interface change, the files and checks that stand behind it on the direct
//! thread have not answered that change until each answers again: a file by a checksum accepted, a check by a run
//! recorded. This reading says which have not.
//!
//! It is no report and no check: it runs no check and writes nothing, and it is worked out on each ask from two
//! times `graph` keeps beside every record (interface 3, rule 9), never stored as a mark. reflow2 0.105.0 keeps
//! neither time and has no such reading. What a write left unanswered is said in the write's reply (step 3 of the
//! increment: `tools` asks [`unanswered_behind`] for the call path's stage 12), and the gap list and the loop's
//! reading say it over the whole design with step 4.
//!
//! **The rule.** An item is unanswered behind a source while the time it last answered is absent, or is not later
//! than the time the source's words last changed. A tie reads unanswered. A source with no words time has nothing
//! unanswered behind it: it was stored, or brought in, before the time was kept.
//!
//! **Which records.** The thread is data, and it is `kinds`' (`kinds::common::definitions::DIRECT_THREAD`): the
//! kinds of source, the values of a property with which a record is a source, and for each the rows that lead from
//! an item to it. This module is handed the table and names no record type of its own, and one link type: the one
//! that can lead to a requirement on the path. A row is read back from the source, by the links into each id: its
//! last step first, and the records its first step leaves are its items. The records between two steps are the
//! path. They are crossed and never listed.
//!
//! **What is left out.** A source an accepted decision has withdrawn, and an acknowledging decision, are no source.
//! A withdrawn record on the path is not crossed, and neither is a requirement marked `dropped`, which is no source
//! either and which a decision may govern. An item is left out when it has no record of the row's type, when it is
//! withdrawn, or when its standing is one the table says ends it. A record that was deleted took its links with it,
//! so it is nowhere on a thread.
//!
//! **What is read.** One ask for the source's times; then, only for a source that holds a words time, the far ends
//! of the links into each id on a row (`Reader::ends_in`: the ids the links leave, read from the links' keys alone,
//! since the reading never needs what a link says), each asked once in a reading however many rows and sources
//! cross it, and one ask for the times of each record a row ends at. Whether a record is withdrawn is asked only of
//! a record that would be crossed or listed, whether it is a dropped requirement only of one a decision governs
//! that would be crossed, and an item's standing only of one that would be listed.
//!
//! **Two ways it is asked.** Over the whole design ([`unanswered_in_design`]), with no bound, kept with the view
//! for one commit. And for one source after a write ([`unanswered_behind`]), within an [`Allowance`] of stored
//! items: the walk makes no ask whose most it cannot pay for, so what the store reads for it is held by the
//! allowance whatever stands behind the source, and it says when the allowance ended it (step 3 of the increment,
//! which puts the reading in a write's reply).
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

use graph::{Change, ChangeList, Reader, Value, fnv1a};
use kinds::common::definitions::{ThreadItem, ThreadSource};
use schema::names;
use views::{Kept, Withdrawn};

use crate::ChecksError;
use crate::finding::{acknowledgement_id, is_an_acknowledgement};
use crate::gaps::common::text;
use crate::gaps::stands::Stands;
use crate::run::{Until, acknowledgement_and_items_read};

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
    /// The items, in order of id and then of record type. Empty only when `more` says the walk ended before it
    /// came to one.
    pub items: Vec<UnansweredItem>,
    /// Whether the walk ended before it had read everything behind the source, its allowance spent: there may be
    /// items it did not come to. Never set by the reading of the whole design, which has no allowance.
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

/// The stored items a reading for a write's reply may still read: the values the store copies out and the keys it
/// passes over, the two counts `store` keeps and the bound on a call's reads is held in. The reading makes no ask
/// whose most it cannot pay for, and takes off what each ask read, so what it reads is held by this number
/// whatever stands behind a source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Allowance {
    left: usize,
}

impl Allowance {
    /// An allowance of this many stored items.
    pub fn of(stored_items: usize) -> Self {
        Self { left: stored_items }
    }

    /// How many stored items may still be read.
    pub fn left(&self) -> usize {
        self.left
    }
}

/// How it is asked whether an accepted decision has withdrawn a record.
enum Withdrawal<'a> {
    /// From the set the design keeps: for the whole design.
    Kept(&'a dyn Kept),
    /// From the one record's own links: after a write, where the set may not be built.
    Read(&'a Withdrawn),
}

/// When a record last answered, as the walk is told it: the outer `None` for no such record.
type Answered = Option<Option<String>>;

/// One reading: the view, how withdrawn is asked, what it may still read, and what has been asked so far.
///
/// Every ask is one of five: the far ends of one type's links into a record, a record's times, a record, an
/// acknowledgement, and whether a requirement is marked `dropped`. Each says what it can cost the store at most
/// before it is made: a record or its times one stored item, and the far ends as many keys as are asked for and one
/// more. With an allowance, an ask whose most is more than what is left is not made, the walk ends there and says
/// so; and what an ask did read is taken off: one for a record that is there and none for one that is not, and one
/// for each far end.
struct Walk<'a> {
    view: &'a dyn Reader,
    withdrawal: Withdrawal<'a>,
    /// The stored items the walk may still read; `None` for a reading with no allowance.
    left: Option<usize>,
    /// Whether the walk left something unread because its allowance would not pay for it.
    out: bool,
    /// The records the links of one type into an id leave, by the id and the link type.
    into: HashMap<(String, String), Arc<[String]>>,
    /// Whether a record is withdrawn, where that was read from its own links.
    withdrawn: HashMap<String, bool>,
    /// Whether a record is a requirement marked `dropped`.
    dropped: HashMap<String, bool>,
    /// When a record of a type last answered; `None` for no such record.
    answered: HashMap<(&'static str, String), Answered>,
    /// Whether an item's standing ends it.
    ended: HashMap<(&'static str, String), bool>,
}

impl<'a> Walk<'a> {
    fn new(view: &'a dyn Reader, withdrawal: Withdrawal<'a>, allowance: Option<Allowance>) -> Self {
        Self {
            view,
            withdrawal,
            left: allowance.map(|a| a.left),
            out: false,
            into: HashMap::new(),
            withdrawn: HashMap::new(),
            dropped: HashMap::new(),
            answered: HashMap::new(),
            ended: HashMap::new(),
        }
    }

    /// Whether an ask that can read `most` stored items may be made. When it may not, the walk is out.
    fn affords(&mut self, most: usize) -> bool {
        let affords = self.left.is_none_or(|left| left >= most);
        if !affords {
            self.out = true;
        }
        affords
    }

    /// Take off what an ask read.
    fn spent(&mut self, stored_items: usize) {
        if let Some(left) = &mut self.left {
            *left = left.saturating_sub(stored_items);
        }
    }

    /// The records the links of one type into `id` leave, asked of the view the first time only; `None` when the
    /// allowance has nothing left to ask with. With an allowance it asks for one end fewer than it may read, the
    /// one more being the key that says there are more; when there are more, the walk is out.
    fn into(&mut self, id: &str, link_type: &str) -> Result<Option<Arc<[String]>>, ChecksError> {
        let key = (id.to_string(), link_type.to_string());
        if let Some(known) = self.into.get(&key) {
            return Ok(Some(Arc::clone(known)));
        }
        if !self.affords(1) {
            return Ok(None);
        }
        let most = self.left.map_or(usize::MAX, |left| left - 1);
        let ends = self.view.ends_in(id, link_type, most)?;
        self.spent(ends.ids.len() + usize::from(ends.more));
        if ends.more {
            self.out = true;
        }
        let ends: Arc<[String]> = ends.ids.into();
        self.into.insert(key, Arc::clone(&ends));
        Ok(Some(ends))
    }

    /// Whether the record `id` is withdrawn; `None` when the allowance would not pay for asking.
    fn is_withdrawn(&mut self, id: &str) -> Result<Option<bool>, ChecksError> {
        let definition = match &self.withdrawal {
            Withdrawal::Kept(kept) => return Ok(Some(kept.is_withdrawn(id)?)),
            Withdrawal::Read(definition) => *definition,
        };
        if let Some(known) = self.withdrawn.get(id) {
            return Ok(Some(*known));
        }
        // What `views` reads of one record's own links (`Withdrawn::is_withdrawn_in`), an ask at a time: the links
        // of the withdrawing type into it, and the record each leaves, which withdraws it when it reads accepted.
        let Some(by) = self.into(id, &definition.link_type)? else {
            return Ok(None);
        };
        let mut withdrawn = false;
        for from in by.iter() {
            if !self.affords(1) {
                return Ok(None);
            }
            let record = self.view.record(&definition.by_type, from)?;
            self.spent(usize::from(record.is_some()));
            if record.is_some_and(|r| {
                text(&r.properties, &definition.property) == Some(definition.value.as_str())
            }) {
                withdrawn = true;
                break;
            }
        }
        self.withdrawn.insert(id.to_string(), withdrawn);
        Ok(Some(withdrawn))
    }

    /// Whether the record `id`, crossed by a link of `link_type`, is a requirement marked `dropped`. Only
    /// GOVERNED_BY leads to a requirement, so nothing is asked of another. It costs one stored item where it is,
    /// and none where it is not, so a design with nothing dropped is read as far as it was before this was asked.
    fn is_dropped(&mut self, link_type: &str, id: &str) -> Result<bool, ChecksError> {
        if link_type != names::link::GOVERNED_BY {
            return Ok(false);
        }
        if let Withdrawal::Kept(kept) = &self.withdrawal {
            return Stands::of(self.view, Some(*kept)).is_dropped(id);
        }
        if let Some(known) = self.dropped.get(id) {
            return Ok(*known);
        }
        // With nothing left to ask with, nothing behind it is read either, so what it reads makes no difference.
        if self.left == Some(0) {
            return Ok(false);
        }
        let dropped = Stands::of(self.view, None).is_dropped(id)?;
        self.spent(usize::from(dropped));
        self.dropped.insert(id.to_string(), dropped);
        Ok(dropped)
    }

    /// When the record `id` of `record_type` last answered, the inner `None` for no such record; the outer `None`
    /// when the allowance would not pay for asking.
    fn answered(
        &mut self,
        record_type: &'static str,
        id: &str,
    ) -> Result<Option<Answered>, ChecksError> {
        let key = (record_type, id.to_string());
        if let Some(known) = self.answered.get(&key) {
            return Ok(Some(known.clone()));
        }
        if !self.affords(1) {
            return Ok(None);
        }
        let answered = self.view.stamps(record_type, id)?.map(|s| s.answered);
        self.spent(usize::from(answered.is_some()));
        self.answered.insert(key, answered.clone());
        Ok(Some(answered))
    }

    /// Whether the standing of the item `id` ends it: its `property` reads one of the values the table names. An
    /// item the table names no value for is not read. `None` when the allowance would not pay for asking.
    fn ended(
        &mut self,
        property: &str,
        item: &ThreadItem,
        id: &str,
    ) -> Result<Option<bool>, ChecksError> {
        if item.never_while.is_empty() {
            return Ok(Some(false));
        }
        let key = (item.record_type, id.to_string());
        if let Some(known) = self.ended.get(&key) {
            return Ok(Some(*known));
        }
        if !self.affords(1) {
            return Ok(None);
        }
        let record = self.view.record(item.record_type, id)?;
        self.spent(usize::from(record.is_some()));
        let ended = record.is_some_and(|record| {
            text(&record.properties, property).is_some_and(|v| item.never_while.contains(&v))
        });
        self.ended.insert(key, ended);
        Ok(Some(ended))
    }

    /// Whether an accepted acknowledgement that stands is recorded under `gap_id`: one record read, and what withdrew
    /// it. `None` when the allowance
    /// would not pay for asking.
    fn is_answered_in_words(&mut self, gap_id: &str) -> Result<Option<bool>, ChecksError> {
        if !self.affords(1) {
            return Ok(None);
        }
        let (accepted, items_read) = acknowledgement_and_items_read(self.view, gap_id)?;
        self.spent(items_read);
        Ok(Some(accepted.is_some()))
    }

    /// What stands unanswered behind the source `id`, whose words last changed at `words`, and whether the walk
    /// ended before it had read everything behind the source, its allowance spent. The items come in order of id.
    ///
    /// An item that would be listed is first looked up among the answers given in words: "wording only" for the
    /// source, asked once and only when the first such item is found, and then the item's own. So a source with
    /// nothing unanswered behind it costs no ask more. With "wording only" recorded nothing stands unanswered,
    /// whatever the walk left unread.
    fn behind(
        &mut self,
        source: &ThreadSource,
        id: &str,
        words: &str,
    ) -> Result<(Vec<UnansweredItem>, bool), ChecksError> {
        let mut items: Vec<UnansweredItem> = Vec::new();
        let mut listed: BTreeSet<(String, &'static str)> = BTreeSet::new();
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
                for from in &at {
                    for &link_type in *step {
                        let Some(ends) = self.into(from, link_type)? else {
                            break 'rows;
                        };
                        for end in ends.iter() {
                            if !reached.insert(end.clone()) {
                                continue;
                            }
                            match self.is_withdrawn(end)? {
                                None => break 'rows,
                                Some(true) => continue,
                                Some(false) => {}
                            }
                            if !self.is_dropped(link_type, end)? {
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
                    let Some(ends) = self.into(from, link_type)? else {
                        break 'rows;
                    };
                    for end in ends.iter() {
                        if listed.contains(&(end.clone(), of)) || answered_in_words.contains(end) {
                            continue;
                        }
                        let Some(answered) = self.answered(of, end)? else {
                            break 'rows;
                        };
                        let Some(answered) = answered else {
                            continue;
                        };
                        if answered.as_deref().is_some_and(|at| at > words) {
                            continue;
                        }
                        match self.is_withdrawn(end)? {
                            None => break 'rows,
                            Some(true) => continue,
                            Some(false) => {}
                        }
                        match self.ended(source.property, &row.item, end)? {
                            None => break 'rows,
                            Some(true) => continue,
                            Some(false) => {}
                        }
                        if !asked_of_the_source {
                            match self.is_answered_in_words(&wording_only_answer_id(id, words))? {
                                None => break 'rows,
                                Some(true) => return Ok((Vec::new(), false)),
                                Some(false) => asked_of_the_source = true,
                            }
                        }
                        let gap_id = item_answer_id(id, end, words);
                        match self.is_answered_in_words(&gap_id)? {
                            None => break 'rows,
                            Some(true) => {
                                answered_in_words.insert(end.clone());
                                continue;
                            }
                            Some(false) => {}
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
        Ok((items, self.out))
    }
}

/// Whether a record with these properties stands as a source of its kind: its `property` reads one of the values
/// the table asks for, when it asks for any, and none of the values it rules out.
fn stands(source: &ThreadSource, properties: &graph::Properties) -> bool {
    let value = text(properties, source.property);
    (source.only_while.is_empty() || value.is_some_and(|v| source.only_while.contains(&v)))
        && !value.is_some_and(|v| source.never_while.contains(&v))
}

/// The records a write made sources to read, from the list of changes of its commit, as `(record type, id)`: a
/// record of a kind of source in the table that the write created, or changed in one of its type's full-text
/// properties (its words) or in the property the table tells a source by (a decision made accepted). The changed
/// come first and the created after them, each in the order of the list, and a record is named once. An
/// acknowledging decision is no source and is left out. It reads nothing: a type's full-text properties are
/// `schema`'s, handed on by the view.
///
/// Whether such a record stands as a source, and what stands unanswered behind it, is [`unanswered_behind`]'s to
/// read. A link drawn behind a source the write did not change is not looked for here.
pub fn sources_changed(
    view: &dyn Reader,
    thread: &[ThreadSource],
    changes: &ChangeList,
) -> Result<Vec<(String, String)>, ChecksError> {
    let mut changed: Vec<(String, String)> = Vec::new();
    let mut created: Vec<(String, String)> = Vec::new();
    for change in &changes.entries {
        let (record_type, id, into) = match change {
            Change::RecordCreated { record_type, id } => (record_type, id, &mut created),
            Change::RecordChanged {
                record_type,
                id,
                properties,
            } => {
                let Some(of) = thread.iter().find(|s| s.record_type == record_type) else {
                    continue;
                };
                let words = view.fulltext_properties(record_type)?;
                if !properties
                    .iter()
                    .any(|p| p == of.property || words.contains(p))
                {
                    continue;
                }
                (record_type, id, &mut changed)
            }
            _ => continue,
        };
        if is_an_acknowledgement(id) || !thread.iter().any(|s| s.record_type == record_type) {
            continue;
        }
        into.push((record_type.clone(), id.clone()));
    }
    let mut seen: HashSet<(String, String)> = HashSet::new();
    changed.extend(created);
    changed.retain(|source| seen.insert(source.clone()));
    Ok(changed)
}

/// What stands unanswered behind one source, or nothing, read within an allowance of stored items: the reading a
/// write's reply is made from. `thread` is the table of the direct thread, `withdrawn` what withdraws a record
/// (both `kinds`' definitions), and `view` reads the design after the write's commit.
///
/// It answers nothing when `source_type` is no kind of source in the table, when the record is an acknowledging
/// decision, holds no words time, does not stand as a source (a decision not accepted, a requirement dropped), or
/// is withdrawn, and when every item behind it answered after its words last changed or is answered in words
/// (step 2 of the increment: an accepted acknowledgement under the item's id or under the source's "wording only"
/// id). A record that holds no words time costs one stored item.
///
/// `allowance` is what the reading may read, and what is left of it afterwards: handed on from one source to the
/// next, it holds the readings of one write together. No ask is made that the allowance could not pay for, so
/// the store reads no more for the reading than the allowance held. When the allowance ends the walk, the answer
/// holds what was found by then, in order of id, and `more` is set: there may be items it did not come to. A walk
/// ended before its first item answers the source with no item and `more` set. Handed an allowance with nothing
/// left, it reads nothing and answers nothing: the caller says such a source was not read.
pub fn unanswered_behind(
    view: &dyn Reader,
    withdrawn: &Withdrawn,
    thread: &[ThreadSource],
    source_type: &str,
    source: &str,
    allowance: &mut Allowance,
) -> Result<Option<Unanswered>, ChecksError> {
    let Some(of) = thread.iter().find(|s| s.record_type == source_type) else {
        return Ok(None);
    };
    if is_an_acknowledgement(source) || allowance.left == 0 {
        return Ok(None);
    }
    let mut walk = Walk::new(view, Withdrawal::Read(withdrawn), Some(*allowance));
    let found = one_source(&mut walk, of, source);
    allowance.left = walk.left.unwrap_or(0);
    found
}

/// One source read by a walk that holds an allowance of at least one stored item.
fn one_source(
    walk: &mut Walk<'_>,
    of: &ThreadSource,
    source: &str,
) -> Result<Option<Unanswered>, ChecksError> {
    let stamps = walk.view.stamps(of.record_type, source)?;
    walk.spent(usize::from(stamps.is_some()));
    let Some(words) = stamps.and_then(|s| s.words) else {
        return Ok(None);
    };
    // The source as far as it was read when the allowance ended: no item, and more to read.
    let unread = |words: String| Unanswered {
        source_type: of.record_type.to_string(),
        source: source.to_string(),
        wording_only_gap_id: wording_only_answer_id(source, &words),
        words,
        items: Vec::new(),
        more: true,
    };
    if !(of.only_while.is_empty() && of.never_while.is_empty()) {
        if !walk.affords(1) {
            return Ok(Some(unread(words)));
        }
        let record = walk.view.record(of.record_type, source)?;
        walk.spent(usize::from(record.is_some()));
        if !record.is_some_and(|record| stands(of, &record.properties)) {
            return Ok(None);
        }
    }
    match walk.is_withdrawn(source)? {
        None => return Ok(Some(unread(words))),
        Some(true) => return Ok(None),
        Some(false) => {}
    }
    let (items, more) = walk.behind(of, source, &words)?;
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
    let mut walk = Walk::new(view, Withdrawal::Kept(views), None);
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
            // With no allowance every ask is made, so each is answered.
            if walk.is_withdrawn(&id)? != Some(false) {
                continue;
            }
            let (items, more) = walk.behind(source, &id, &words)?;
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
