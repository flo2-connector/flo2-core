// Draws from reflow2 0.105.0 crates/reflow2-core/src/graph_read.rs (the read asks, absence is not an error, an unknown
// type is) and graph.rs (`StoreReads`, the read counter), rewritten for a view of one commit (detailed design 3).
//! A read view: every read ask of interface 3, the read counter and the stop signal.
//!
//! Every ask is a few gets or one prefix scan (detailed design 3, section 3, "Reading"). Absence is not a failure:
//! a record that is not there is `Ok(None)`, a type with no records an empty stream. A type the schema does not
//! know is a failure, never an empty answer.

use std::cmp::Ordering as Order;
use std::collections::{BTreeMap, VecDeque};
use std::fmt;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::Instant;

use store::{Direction, KeyRange, StoreView};

use crate::beside::Beside;
use crate::changes::{ConsumerId, DerivedState};
use crate::checks::check_id;
use crate::held::{Held, HeldDesign, HeldEnd, HeldLinks, HeldRecords, InUse};
use crate::layout::{CODE_LEN, Kind, Layout, META_KEY, Space};
use crate::rules::{Fields, RuleSet};
use crate::runs::Runs;
use crate::stamps::{self, Stamps};
use crate::{CommitNumber, Ends, GraphError, Link, Properties, Record, Value};

/// A stream of records or links, read as it is pulled: it holds one at a time, plus a small chunk of keys, however
/// many it covers (interface 3, rule 11). It ends with `Err(GraphError::Stopped)` once its view's stop signal is
/// raised.
pub type Stream<'a, T> = Box<dyn Iterator<Item = Result<T, GraphError>> + 'a>;

/// How many links or records a stream reads by one "get many" (`store`'s choice C7).
const CHUNK: usize = 256;

/// One record by its id alone.
#[derive(Debug, Clone, PartialEq)]
pub enum ById {
    /// No record has this id.
    Absent,
    /// The one record with this id.
    One(Record),
    /// More than one type holds a record with this id: their names, sorted. Which is meant is the caller's to say.
    Several(Vec<String>),
}

impl ById {
    /// The record, when exactly one has the id.
    pub fn one(self) -> Option<Record> {
        match self {
            ById::One(record) => Some(record),
            _ => None,
        }
    }
}

/// A record read in full: the record, the fields each read rule of its type added, and the rules that failed (a
/// failed read rule does not fail the read, and the reply says so: interface 4, section 9).
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    /// The record.
    pub record: Record,
    /// The fields the read rules added, in the order the rules gave them.
    pub fields: Fields,
    /// The rules that failed, whose fields are missing.
    pub failed_rules: Vec<String>,
}

/// Each kind of read ask, as the read counter counts it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReadKind {
    Record,
    RecordById,
    RecordsOfType,
    CountRecords,
    LinksOut,
    LinksIn,
    Link,
    LinksOfType,
    RecordsByProperty,
    Stamps,
    ContentHash,
    FulltextProperties,
    Derived,
    Reading,
}

impl ReadKind {
    const COUNT: usize = 14;

    fn index(self) -> usize {
        self as usize
    }
}

/// A count of the read asks made through a view or a batch it is put around, by kind. It counts asks, which do not
/// change from one machine to the next the way a duration does (interface 3, section 3). Cloned, it is the same
/// counter.
#[derive(Clone, Default)]
pub struct ReadCounter {
    counts: Arc<[AtomicU64; ReadKind::COUNT]>,
}

impl ReadCounter {
    /// A counter at zero.
    pub fn new() -> Self {
        ReadCounter::default()
    }

    /// The asks of one kind counted so far.
    pub fn get(&self, kind: ReadKind) -> u64 {
        self.counts[kind.index()].load(Ordering::Relaxed)
    }

    /// Every ask counted so far.
    pub fn total(&self) -> u64 {
        self.counts.iter().map(|c| c.load(Ordering::Relaxed)).sum()
    }

    pub(crate) fn count(&self, kind: ReadKind) {
        self.counts[kind.index()].fetch_add(1, Ordering::Relaxed);
    }
}

impl fmt::Debug for ReadCounter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReadCounter")
            .field("total", &self.total())
            .finish()
    }
}

/// A stop signal: once raised, the next pull on any stream of a view it is put around ends with "stopped". This is
/// how a call that ran past its time is ended without holding anything. Cloned, it is the same signal.
#[derive(Clone, Default)]
pub struct StopSignal {
    raised: Arc<AtomicBool>,
    /// The time at which it is raised of itself, for a signal made with one.
    time: Option<Arc<Time>>,
}

/// The time of a signal that is raised of itself.
struct Time {
    ends: Instant,
    /// Whether a reader asked after it had passed, and so was stopped by it.
    stopped: AtomicBool,
}

impl StopSignal {
    /// A signal not raised.
    pub fn new() -> Self {
        StopSignal::default()
    }

    /// Raise it.
    pub fn raise(&self) {
        self.raised.store(true, Ordering::Relaxed);
    }

    /// Whether it is raised.
    pub fn is_raised(&self) -> bool {
        if self.raised.load(Ordering::Relaxed) {
            return true;
        }
        let Some(time) = &self.time else {
            return false;
        };
        let passed = Instant::now() >= time.ends;
        if passed {
            time.stopped.store(true, Ordering::Relaxed);
        }
        passed
    }

    /// The same signal, raised of itself too once `ends` has passed: for one part of a call that has a time of its
    /// own. Raising either raises both; the time is this one's alone.
    pub fn with_time(&self, ends: Instant) -> Self {
        StopSignal {
            raised: Arc::clone(&self.raised),
            time: Some(Arc::new(Time {
                ends,
                stopped: AtomicBool::new(false),
            })),
        }
    }

    /// Whether its time, and nothing raising it, stopped a reader: one asked it after the time had passed. What was
    /// read to its end before that, or without asking again, was not stopped.
    pub fn time_stopped_it(&self) -> bool {
        !self.raised.load(Ordering::Relaxed)
            && self
                .time
                .as_ref()
                .is_some_and(|time| time.stopped.load(Ordering::Relaxed))
    }
}

impl fmt::Debug for StopSignal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StopSignal")
            .field("raised", &self.is_raised())
            .finish()
    }
}

/// Every read ask of interface 3, answered alike by a [`View`] and by a [`crate::Batch`] (which reads its own
/// writes). A kind's read rule is handed one, and so is a module that reads a design and holds no view of its own:
/// it takes `&dyn Reader`, and can be tested alone against a stand-in. A reader can be printed for a failure's
/// words, so whatever holds one can be too.
pub trait Reader: fmt::Debug {
    /// The commit number this reader is as of (for a batch: the commit it was opened on).
    fn commit_number(&self) -> CommitNumber;

    /// One record by its type and id, or `None`.
    fn record(&self, record_type: &str, id: &str) -> Result<Option<Record>, GraphError>;

    /// One record by its id alone.
    fn record_by_id(&self, id: &str) -> Result<ById, GraphError>;

    /// The records of one type, as a stream, in id order.
    fn records_of_type(&self, record_type: &str) -> Result<Stream<'_, Record>, GraphError>;

    /// How many records of a type, or of every type; no record is read.
    fn count_records(&self, record_type: Option<&str>) -> Result<u64, GraphError>;

    /// The links out of a record, narrowed to one link type by the key when one is given.
    fn links_out(&self, id: &str, link_type: Option<&str>) -> Result<Stream<'_, Link>, GraphError>;

    /// The links into a record, narrowed to one link type by the key when one is given.
    fn links_in(&self, id: &str, link_type: Option<&str>) -> Result<Stream<'_, Link>, GraphError>;

    /// The far ends of the links of one type into a record: the id each link leaves, in order of id, at most
    /// `most` of them, and whether there are more. For a reader that wants the records behind one and not what the
    /// links say, and that must not read more than a number it was given.
    ///
    /// A view answers from the keys of the links into the record alone, where the far end is written: it passes
    /// over at most `most + 1` stored keys, the one more being how it knows there are more, and copies no value
    /// out, however many links the record has. A reader that does not say otherwise answers through
    /// [`Reader::links_in`], with the same answer and without that bound; a batch does, since it reads its own
    /// writes. It is counted as an ask for the links into a record.
    fn ends_in(&self, id: &str, link_type: &str, most: usize) -> Result<Ends, GraphError> {
        let mut ends = Ends::default();
        for link in self.links_in(id, Some(link_type))? {
            let link = link?;
            if ends.ids.len() == most {
                ends.more = true;
                break;
            }
            ends.ids.push(link.from);
        }
        Ok(ends)
    }

    /// One link by its type and both ends, or `None`.
    fn link(&self, link_type: &str, from: &str, to: &str) -> Result<Option<Link>, GraphError>;

    /// Every link of one type, as a stream.
    fn links_of_type(&self, link_type: &str) -> Result<Stream<'_, Link>, GraphError>;

    /// The records of a type whose indexed property holds this value (text, a whole number, or true or false).
    fn records_by_property(
        &self,
        record_type: &str,
        property: &str,
        value: &Value,
    ) -> Result<Stream<'_, Record>, GraphError>;

    /// Whether the record `id` of a type is there and its indexed property holds this value. For a reader that asks
    /// one thing of a record and must not read it where the answer is no.
    ///
    /// A view answers from the one index key that says so: one stored item where it is there, and none where it is
    /// not. A reader that does not say otherwise reads the record; a batch does, since it reads its own writes.
    fn holds_value(
        &self,
        record_type: &str,
        id: &str,
        property: &str,
        value: &Value,
    ) -> Result<bool, GraphError> {
        let record = self.record(record_type, id)?;
        Ok(record.is_some_and(|r| r.properties.get(property) == Some(value)))
    }

    /// A record's stamps, or `None` when there is no such record.
    fn stamps(&self, record_type: &str, id: &str) -> Result<Option<Stamps>, GraphError>;

    /// A record's content hash (reflow2's, stamps left out: choice G8), or `None` when there is no such record.
    fn content_hash(&self, record_type: &str, id: &str) -> Result<Option<String>, GraphError>;

    /// The names of a type's full-text properties, handed on from `schema`.
    fn fulltext_properties(&self, record_type: &str) -> Result<&'static [String], GraphError>;

    /// The short text that changes whenever any full-text property is added or dropped, handed on from `schema`.
    fn fulltext_mark(&self) -> &'static str;

    /// What an in-step consumer attached to this view (for a batch: to the view it was opened on), or `None`.
    fn derived(&self, consumer: ConsumerId) -> Option<DerivedState>;

    /// One record read in full: the record, with the fields its type's read rules add (interface 4).
    fn reading(&self, record_type: &str, id: &str) -> Result<Option<Reading>, GraphError>;

    /// Whether a stop signal put around this reader has been raised; false for a reader that has none, which is
    /// what a reader answers unless it says otherwise. It reads nothing: work that reads nothing for a while asks it
    /// between steps and ends as "stopped".
    fn is_stopped(&self) -> bool {
        false
    }

    /// What was put beside this reader for the length of a call; none for a reader that has nothing beside it, which is
    /// what a reader answers unless it says otherwise. It reads nothing.
    fn beside(&self) -> Option<&Beside> {
        None
    }

    /// Say that nearly every record and link of the design is about to be asked for, and many of them again and again, as
    /// the gap checks do. A view then reads them once and answers from memory for as long as it lasts, the same records
    /// and links in the same order, and the view of the next commit starts from what this one holds; what a reader
    /// answers changes in nothing, and one that keeps nothing, which is what a reader does unless it says otherwise,
    /// does nothing. A reading that asks for each of them once has no use for it.
    fn hold_links(&self) {}
}

// =================================================================================================================
// Where the bytes come from: a view of the store, or a batch's writes over one
// =================================================================================================================

/// Keys and values from a scan; the value is `None` when the scan asked for keys only.
pub(crate) type KvStream<'a> =
    Box<dyn Iterator<Item = Result<(Vec<u8>, Option<Vec<u8>>), GraphError>> + 'a>;

/// What the logical reads are made from: a store view, or a batch's writes over one.
pub(crate) trait Source {
    fn fetch(&self, space: Space, key: &[u8]) -> Result<Option<Vec<u8>>, GraphError>;
    fn fetch_many(
        &self,
        space: Space,
        keys: &[Vec<u8>],
    ) -> Result<Vec<Option<Vec<u8>>>, GraphError>;
    fn scan_under(
        &self,
        space: Space,
        prefix: Vec<u8>,
        values: bool,
    ) -> Result<KvStream<'_>, GraphError>;
    fn count_under(&self, space: Space, prefix: &[u8]) -> Result<u64, GraphError>;
    /// Whether this exact key is there, reading no value.
    fn holds(&self, space: Space, key: &[u8]) -> Result<bool, GraphError>;
}

// A view of the store is read through `store`'s trait, never by its type: the real store's view, or in a test the
// view of a stand-in whose read fails.
impl Source for dyn StoreView {
    fn fetch(&self, space: Space, key: &[u8]) -> Result<Option<Vec<u8>>, GraphError> {
        self.get(space.name(), key).map_err(GraphError::storage)
    }

    fn fetch_many(
        &self,
        space: Space,
        keys: &[Vec<u8>],
    ) -> Result<Vec<Option<Vec<u8>>>, GraphError> {
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        self.get_many(space.name(), keys)
            .map_err(GraphError::storage)
    }

    fn scan_under(
        &self,
        space: Space,
        prefix: Vec<u8>,
        values: bool,
    ) -> Result<KvStream<'_>, GraphError> {
        let range = KeyRange::prefix(prefix);
        if values {
            let scan = self
                .scan(space.name(), range, Direction::Forwards)
                .map_err(GraphError::storage)?;
            Ok(Box::new(scan.map(|item| {
                item.map(|(k, v)| (k, Some(v))).map_err(GraphError::storage)
            })))
        } else {
            let scan = self
                .scan_keys(space.name(), range, Direction::Forwards)
                .map_err(GraphError::storage)?;
            Ok(Box::new(scan.map(|item| {
                item.map(|k| (k, None)).map_err(GraphError::storage)
            })))
        }
    }

    fn count_under(&self, space: Space, prefix: &[u8]) -> Result<u64, GraphError> {
        self.count(space.name(), prefix)
            .map_err(GraphError::storage)
    }

    fn holds(&self, space: Space, key: &[u8]) -> Result<bool, GraphError> {
        let mut scan = self
            .scan_keys(
                space.name(),
                KeyRange::between(key.to_vec(), key.to_vec()),
                Direction::Forwards,
            )
            .map_err(GraphError::storage)?;
        match scan.next() {
            Some(Ok(found)) => Ok(found == key),
            Some(Err(e)) => Err(GraphError::storage(e)),
            None => Ok(false),
        }
    }
}

/// A store view, and for each key space whether the view holds no key there: found on the first read of that space
/// and kept, since a store view never changes. A read of a space the view holds nothing in does not reach the store,
/// so a new design, above all one a first import fills, reads almost nothing from it. Clones share what was found.
/// Found 2026-12-06: a 10,000-record import onto a new design looked at the store for every end of every link and
/// every record it wrote, each look finding nothing (see the test of what a batch on a new design reads).
///
/// The look is made by one reader at a time (2026-12-16). Two threads read the view a commit left at the same
/// moment: the text index's follower, and the call path's stage that reads the increment after a write. Each found
/// the space not yet looked at and looked, so a key was read twice or once as the threads happened to run, and the
/// count of what a call reads, which is held to the same number on a design ten times larger, moved by one.
#[derive(Clone)]
pub(crate) struct Based {
    view: Arc<dyn StoreView>,
    empty: Arc<[OnceLock<bool>; Space::ALL.len()]>,
    /// Held while a key space is looked at for the first time, so that a second reader waits for what the first
    /// finds. A read of a space already looked at does not take it.
    looking: Arc<Mutex<()>>,
    /// The place for the records and links when a reading of the whole design has said it will ask for them, which
    /// every view of the design shares (`held.rs`).
    pub(crate) held: Arc<Held>,
}

impl Based {
    pub(crate) fn new(view: Arc<dyn StoreView>, held: Arc<Held>) -> Self {
        Based {
            view,
            empty: Arc::new(Default::default()),
            looking: Arc::new(Mutex::new(())),
            held,
        }
    }

    pub(crate) fn store(&self) -> &(dyn StoreView + 'static) {
        self.view.as_ref()
    }

    /// Whether the view holds no key in this key space: at most one key read, once for each space.
    fn holds_nothing_in(&self, space: Space) -> Result<bool, GraphError> {
        let slot = &self.empty[space as usize];
        if let Some(empty) = slot.get() {
            return Ok(*empty);
        }
        // One reader looks; another that came at the same moment waits here and finds the answer kept. The lock
        // guards nothing a panic could leave half done, so a poisoned one is taken as it is.
        let _looking = self.looking.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(empty) = slot.get() {
            return Ok(*empty);
        }
        let empty = self
            .view
            .scan_under(space, Vec::new(), false)?
            .next()
            .transpose()?
            .is_none();
        Ok(*slot.get_or_init(|| empty))
    }
}

impl Source for Based {
    fn fetch(&self, space: Space, key: &[u8]) -> Result<Option<Vec<u8>>, GraphError> {
        if self.holds_nothing_in(space)? {
            return Ok(None);
        }
        self.view.fetch(space, key)
    }

    fn fetch_many(
        &self,
        space: Space,
        keys: &[Vec<u8>],
    ) -> Result<Vec<Option<Vec<u8>>>, GraphError> {
        if keys.is_empty() || self.holds_nothing_in(space)? {
            return Ok(vec![None; keys.len()]);
        }
        self.view.fetch_many(space, keys)
    }

    fn scan_under(
        &self,
        space: Space,
        prefix: Vec<u8>,
        values: bool,
    ) -> Result<KvStream<'_>, GraphError> {
        if self.holds_nothing_in(space)? {
            return Ok(Box::new(std::iter::empty()));
        }
        self.view.scan_under(space, prefix, values)
    }

    fn count_under(&self, space: Space, prefix: &[u8]) -> Result<u64, GraphError> {
        if self.holds_nothing_in(space)? {
            return Ok(0);
        }
        self.view.count_under(space, prefix)
    }

    fn holds(&self, space: Space, key: &[u8]) -> Result<bool, GraphError> {
        if self.holds_nothing_in(space)? {
            return Ok(false);
        }
        self.view.holds(space, key)
    }
}

/// A batch's writes so far: for each key written, its new value or "deleted".
pub(crate) type Overlay = BTreeMap<(Space, Vec<u8>), Option<Vec<u8>>>;

/// A batch's writes over the view it was opened on: a read looks in the writes first, then in the view (interface
/// 3, rule 2).
pub(crate) struct Overlaid {
    pub(crate) base: Based,
    pub(crate) overlay: Overlay,
}

impl Overlaid {
    /// The writes under a prefix of one key space, in key order.
    fn written_under(&self, space: Space, prefix: &[u8]) -> Vec<(Vec<u8>, Option<Vec<u8>>)> {
        self.overlay
            .range((space, prefix.to_vec())..)
            .take_while(|((s, k), _)| *s == space && k.starts_with(prefix))
            .map(|((_, k), v)| (k.clone(), v.clone()))
            .collect()
    }
}

impl Source for Overlaid {
    fn fetch(&self, space: Space, key: &[u8]) -> Result<Option<Vec<u8>>, GraphError> {
        match self.overlay.get(&(space, key.to_vec())) {
            Some(written) => Ok(written.clone()),
            None => self.base.fetch(space, key),
        }
    }

    fn fetch_many(
        &self,
        space: Space,
        keys: &[Vec<u8>],
    ) -> Result<Vec<Option<Vec<u8>>>, GraphError> {
        let mut out: Vec<Option<Option<Vec<u8>>>> = keys
            .iter()
            .map(|k| self.overlay.get(&(space, k.clone())).cloned())
            .collect();
        let unknown: Vec<Vec<u8>> = keys
            .iter()
            .zip(&out)
            .filter(|(_, known)| known.is_none())
            .map(|(k, _)| k.clone())
            .collect();
        let mut from_base = self.base.fetch_many(space, &unknown)?.into_iter();
        for slot in &mut out {
            if slot.is_none() {
                *slot = Some(from_base.next().flatten());
            }
        }
        Ok(out.into_iter().map(Option::flatten).collect())
    }

    fn scan_under(
        &self,
        space: Space,
        prefix: Vec<u8>,
        values: bool,
    ) -> Result<KvStream<'_>, GraphError> {
        let written = self.written_under(space, &prefix);
        let base = self.base.scan_under(space, prefix, values)?;
        if written.is_empty() {
            return Ok(base);
        }
        Ok(Box::new(Merge {
            base,
            pending: None,
            base_done: false,
            written,
            at: 0,
            values,
        }))
    }

    fn count_under(&self, space: Space, prefix: &[u8]) -> Result<u64, GraphError> {
        let mut count = self.base.count_under(space, prefix)? as i64;
        for (key, written) in self.written_under(space, prefix) {
            let in_base = self.base.holds(space, &key)?;
            match (written.is_some(), in_base) {
                (true, false) => count += 1,
                (false, true) => count -= 1,
                _ => {}
            }
        }
        Ok(count.max(0) as u64)
    }

    fn holds(&self, space: Space, key: &[u8]) -> Result<bool, GraphError> {
        match self.overlay.get(&(space, key.to_vec())) {
            Some(written) => Ok(written.is_some()),
            None => self.base.holds(space, key),
        }
    }
}

/// A view's scan merged with a batch's writes under the same prefix: a write wins over the view, and "deleted"
/// hides the key.
struct Merge<'a> {
    base: KvStream<'a>,
    pending: Option<(Vec<u8>, Option<Vec<u8>>)>,
    base_done: bool,
    written: Vec<(Vec<u8>, Option<Vec<u8>>)>,
    at: usize,
    values: bool,
}

impl Iterator for Merge<'_> {
    type Item = Result<(Vec<u8>, Option<Vec<u8>>), GraphError>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if self.pending.is_none() && !self.base_done {
                match self.base.next() {
                    Some(Ok(kv)) => self.pending = Some(kv),
                    Some(Err(e)) => {
                        self.base_done = true;
                        return Some(Err(e));
                    }
                    None => self.base_done = true,
                }
            }
            let written_key = self.written.get(self.at).map(|(k, _)| k.as_slice());
            let order = match (&self.pending, written_key) {
                (None, None) => return None,
                (Some(_), None) => Order::Less,
                (None, Some(_)) => Order::Greater,
                (Some((base_key, _)), Some(written_key)) => base_key.as_slice().cmp(written_key),
            };
            if order == Order::Less {
                return self.pending.take().map(Ok);
            }
            if order == Order::Equal {
                self.pending = None;
            }
            let (key, value) = std::mem::take(&mut self.written[self.at]);
            self.at += 1;
            if let Some(value) = value {
                return Some(Ok((key, self.values.then_some(value))));
            }
        }
    }
}

// =================================================================================================================
// The logical reads, over either source
// =================================================================================================================

/// One reader's means: where the bytes come from, the key layout, and what is put around it.
pub(crate) struct Ctx<'a> {
    pub(crate) src: &'a dyn Source,
    /// The design in memory, asked before `src`; `None` when the reader holds none, as a batch does not.
    pub(crate) held: Option<&'a HeldDesign>,
    pub(crate) layout: Layout,
    pub(crate) counter: Option<&'a ReadCounter>,
    pub(crate) stop: Option<&'a StopSignal>,
    pub(crate) rules: Option<&'a RuleSet>,
}

impl<'a> Ctx<'a> {
    fn count(&self, kind: ReadKind) {
        if let Some(counter) = self.counter {
            counter.count(kind);
        }
    }

    fn guarded<T: 'a>(&self, inner: Stream<'a, T>) -> Stream<'a, T> {
        match self.stop {
            None => inner,
            Some(stop) => Box::new(Guarded {
                inner,
                stop: stop.clone(),
                ended: false,
            }),
        }
    }

    fn held_records(&self) -> Option<&'a HeldRecords> {
        self.held?.records.as_ref()
    }

    fn held_links(&self) -> Option<&'a HeldLinks> {
        self.held?.links.as_ref()
    }

    // ---- reads `graph` makes for itself, not counted --------------------------------------------------------

    /// A record's stamps and properties, by its type code.
    pub(crate) fn raw_record(
        &self,
        code: [u8; CODE_LEN],
        id: &str,
    ) -> Result<Option<(Stamps, Properties)>, GraphError> {
        self.src
            .fetch(Space::Records, &self.layout.record_key(code, id))?
            .map(|bytes| stamps::decode_record(&bytes))
            .transpose()
    }

    /// A record's properties, by its type code.
    fn properties(&self, code: [u8; CODE_LEN], id: &str) -> Result<Option<Properties>, GraphError> {
        match self.held_records() {
            Some(held) => Ok(held.get(code, id).cloned()),
            None => Ok(self.raw_record(code, id)?.map(|(_, properties)| properties)),
        }
    }

    /// The names of every record type holding a record with this id, sorted.
    pub(crate) fn types_of(&self, id: &str) -> Result<Vec<&'static str>, GraphError> {
        let mut types = Vec::new();
        if let Some(held) = self.held_records() {
            for code in held.types_of(id) {
                types.push(self.layout.type_name(&code, Kind::Record)?);
            }
            types.sort_unstable();
            return Ok(types);
        }
        for item in self
            .src
            .scan_under(Space::IdTypes, self.layout.id_types_prefix(id), false)?
        {
            let (key, _) = item?;
            if let Some(code) = self.layout.parse_id_types_key(&key, id) {
                types.push(self.layout.type_name(&code, Kind::Record)?);
            }
        }
        types.sort_unstable();
        Ok(types)
    }

    /// A link's properties, by its type code.
    pub(crate) fn raw_link(
        &self,
        code: [u8; CODE_LEN],
        from: &str,
        to: &str,
    ) -> Result<Option<Properties>, GraphError> {
        self.src
            .fetch(Space::Links, &self.layout.link_key(code, from, to))?
            .map(|bytes| stamps::decode_properties(&bytes))
            .transpose()
    }

    /// Every link at one end of a record, as `(link type, other end)`, in key order. For a record's delete.
    pub(crate) fn ends_at(
        &self,
        id: &str,
        outgoing: bool,
    ) -> Result<Vec<(&'static str, String)>, GraphError> {
        let space = if outgoing {
            Space::LinksOut
        } else {
            Space::LinksIn
        };
        let mut out = Vec::new();
        for item in self
            .src
            .scan_under(space, self.layout.end_prefix(id, None), false)?
        {
            let (key, _) = item?;
            let (code, other) = self.layout.parse_end_key(&key, id)?;
            out.push((self.layout.type_name(&code, Kind::Link)?, other.to_string()));
        }
        Ok(out)
    }

    // ---- the asks of interface 3 ----------------------------------------------------------------------------

    pub(crate) fn record(&self, record_type: &str, id: &str) -> Result<Option<Record>, GraphError> {
        self.count(ReadKind::Record);
        let code = self.layout.record_code(record_type)?;
        check_id(id)?;
        Ok(self.properties(code, id)?.map(|properties| Record {
            record_type: record_type.to_string(),
            id: id.to_string(),
            properties,
        }))
    }

    pub(crate) fn record_by_id(&self, id: &str) -> Result<ById, GraphError> {
        self.count(ReadKind::RecordById);
        check_id(id)?;
        let types = self.types_of(id)?;
        match types.as_slice() {
            [] => Ok(ById::Absent),
            [one] => {
                let code = self.layout.record_code(one)?;
                Ok(match self.properties(code, id)? {
                    Some(properties) => ById::One(Record {
                        record_type: one.to_string(),
                        id: id.to_string(),
                        properties,
                    }),
                    None => ById::Absent,
                })
            }
            several => Ok(ById::Several(
                several.iter().map(|t| t.to_string()).collect(),
            )),
        }
    }

    pub(crate) fn records_of_type(
        &self,
        record_type: &str,
    ) -> Result<Stream<'a, Record>, GraphError> {
        self.count(ReadKind::RecordsOfType);
        let code = self.layout.record_code(record_type)?;
        let name = self.layout.type_name(&code, Kind::Record)?;
        if let Some(held) = self.held_records() {
            let records = held.of_type(code).map(move |(id, properties)| {
                Ok(Record {
                    record_type: name.to_string(),
                    id: id.to_string(),
                    properties: properties.clone(),
                })
            });
            return Ok(self.guarded(Box::new(records)));
        }
        let layout = self.layout;
        let scan = self
            .src
            .scan_under(Space::Records, layout.records_prefix(code), true)?;
        let records = scan.map(move |item| {
            let (key, value) = item?;
            let (_, id) = layout.parse_record_key(&key)?;
            let (_, properties) = stamps::decode_record(&value.unwrap_or_default())?;
            Ok(Record {
                record_type: name.to_string(),
                id: id.to_string(),
                properties,
            })
        });
        Ok(self.guarded(Box::new(records)))
    }

    pub(crate) fn count_records(&self, record_type: Option<&str>) -> Result<u64, GraphError> {
        self.count(ReadKind::CountRecords);
        match record_type {
            Some(t) => {
                let code = self.layout.record_code(t)?;
                if let Some(held) = self.held_records() {
                    return Ok(held.count(code));
                }
                self.src
                    .count_under(Space::Records, &self.layout.records_prefix(code))
            }
            // One count under each type's code: no scan across prefixes, which a key space read by a fixed-length
            // prefix does not promise.
            None => {
                let mut total = 0;
                for t in self.layout.schema().record_types() {
                    let code = self.layout.record_code(t)?;
                    total += self
                        .src
                        .count_under(Space::Records, &self.layout.records_prefix(code))?;
                }
                Ok(total)
            }
        }
    }

    /// The far ends of the links of one type into `id`, from the keys alone: at most `most + 1` keys are passed
    /// over and no value is copied out ([`Reader::ends_in`]). Only a view of the store asks this way: a batch's
    /// keys can still hold a link the batch has deleted, which only the link's value tells.
    pub(crate) fn ends_in(
        &self,
        id: &str,
        link_type: &str,
        most: usize,
    ) -> Result<Ends, GraphError> {
        self.count(ReadKind::LinksIn);
        check_id(id)?;
        let code = self.layout.link_code(link_type)?;
        let mut ends = Ends::default();
        if let Some(held) = self.held_links() {
            if self.stop.is_some_and(StopSignal::is_raised) {
                return Err(GraphError::Stopped);
            }
            let held = held.at(id, Some(code), false);
            ends.ids = held
                .iter()
                .take(most)
                .map(|end| end.other.to_string())
                .collect();
            ends.more = held.len() > most;
            return Ok(ends);
        }
        for item in self.src.scan_under(
            Space::LinksIn,
            self.layout.end_prefix(id, Some(code)),
            false,
        )? {
            if self.stop.is_some_and(StopSignal::is_raised) {
                return Err(GraphError::Stopped);
            }
            let (key, _) = item?;
            if ends.ids.len() == most {
                ends.more = true;
                break;
            }
            let (_, other) = self.layout.parse_end_key(&key, id)?;
            ends.ids.push(other.to_string());
        }
        Ok(ends)
    }

    pub(crate) fn links_at(
        &self,
        id: &str,
        link_type: Option<&str>,
        outgoing: bool,
    ) -> Result<Stream<'a, Link>, GraphError> {
        self.count(if outgoing {
            ReadKind::LinksOut
        } else {
            ReadKind::LinksIn
        });
        check_id(id)?;
        let code = link_type.map(|t| self.layout.link_code(t)).transpose()?;
        if let Some(held) = self.held_links() {
            return Ok(self.guarded(Box::new(HeldEnds {
                ends: held.at(id, code, outgoing).iter(),
                layout: self.layout,
                end: id.to_string(),
                outgoing,
            })));
        }
        let space = if outgoing {
            Space::LinksOut
        } else {
            Space::LinksIn
        };
        let keys = self
            .src
            .scan_under(space, self.layout.end_prefix(id, code), false)?;
        Ok(self.guarded(Box::new(EndLinks {
            keys,
            src: self.src,
            layout: self.layout,
            end: id.to_string(),
            outgoing,
            ready: VecDeque::new(),
            done: false,
        })))
    }

    pub(crate) fn link(
        &self,
        link_type: &str,
        from: &str,
        to: &str,
    ) -> Result<Option<Link>, GraphError> {
        self.count(ReadKind::Link);
        let code = self.layout.link_code(link_type)?;
        check_id(from)?;
        check_id(to)?;
        let properties = match self.held_links() {
            Some(held) => held.get(code, from, to).cloned(),
            None => self.raw_link(code, from, to)?,
        };
        Ok(properties.map(|properties| Link {
            link_type: link_type.to_string(),
            from: from.to_string(),
            to: to.to_string(),
            properties,
        }))
    }

    pub(crate) fn links_of_type(&self, link_type: &str) -> Result<Stream<'a, Link>, GraphError> {
        self.count(ReadKind::LinksOfType);
        let code = self.layout.link_code(link_type)?;
        let name = self.layout.type_name(&code, Kind::Link)?;
        if let Some(held) = self.held_links() {
            let links = held.of_type(code).map(move |(from, to, properties)| {
                Ok(Link {
                    link_type: name.to_string(),
                    from: from.to_string(),
                    to: to.to_string(),
                    properties: properties.clone(),
                })
            });
            return Ok(self.guarded(Box::new(links)));
        }
        let layout = self.layout;
        let scan = self
            .src
            .scan_under(Space::Links, layout.links_prefix(code), true)?;
        let links = scan.map(move |item| {
            let (key, value) = item?;
            let (_, from, to) = layout.parse_link_key(&key)?;
            Ok(Link {
                link_type: name.to_string(),
                from: from.to_string(),
                to: to.to_string(),
                properties: stamps::decode_properties(&value.unwrap_or_default())?,
            })
        });
        Ok(self.guarded(Box::new(links)))
    }

    // A property not indexed, or a value G1's index does not order (a decimal number, a list, a map, null), is
    // refused (`NotIndexed`) rather than scanned (interface 3, sections 5 and 7).
    pub(crate) fn records_by_property(
        &self,
        record_type: &str,
        property: &str,
        value: &Value,
    ) -> Result<Stream<'a, Record>, GraphError> {
        self.count(ReadKind::RecordsByProperty);
        let code = self.layout.record_code(record_type)?;
        let name = self.layout.type_name(&code, Kind::Record)?;
        let prefix = self.layout.asked_index(record_type, property, value)?;
        let prefix_len = prefix.len();
        let keys = self.src.scan_under(Space::Index, prefix, false)?;
        Ok(self.guarded(Box::new(IndexedRecords {
            keys,
            prefix_len,
            src: self.src,
            held: self.held_records(),
            layout: self.layout,
            code,
            record_type: name,
            ready: VecDeque::new(),
            done: false,
        })))
    }

    /// Whether one record's indexed property holds a value, from its index key alone ([`Reader::holds_value`]).
    /// Only a view of the store asks this way: a batch's own writes are not in the index yet.
    pub(crate) fn holds_value(
        &self,
        record_type: &str,
        id: &str,
        property: &str,
        value: &Value,
    ) -> Result<bool, GraphError> {
        self.count(ReadKind::RecordsByProperty);
        check_id(id)?;
        let mut key = self.layout.asked_index(record_type, property, value)?;
        key.extend_from_slice(id.as_bytes());
        Ok(self.src.fetch(Space::Index, &key)?.is_some())
    }

    pub(crate) fn stamps(&self, record_type: &str, id: &str) -> Result<Option<Stamps>, GraphError> {
        self.count(ReadKind::Stamps);
        let code = self.layout.record_code(record_type)?;
        check_id(id)?;
        // The stamps are at the front of the value: one get serves both (choice G2).
        self.src
            .fetch(Space::Records, &self.layout.record_key(code, id))?
            .map(|bytes| stamps::decode_stamps(&bytes).map(|(stamps, _)| stamps))
            .transpose()
    }

    pub(crate) fn content_hash(
        &self,
        record_type: &str,
        id: &str,
    ) -> Result<Option<String>, GraphError> {
        self.count(ReadKind::ContentHash);
        let code = self.layout.record_code(record_type)?;
        check_id(id)?;
        Ok(self
            .properties(code, id)?
            .map(|properties| crate::hash::content_hash(&properties)))
    }

    pub(crate) fn fulltext_properties(
        &self,
        record_type: &str,
    ) -> Result<&'static [String], GraphError> {
        self.count(ReadKind::FulltextProperties);
        self.layout
            .schema()
            .fulltext_properties(record_type)
            .ok_or_else(|| GraphError::RecordTypeNotKnown(record_type.to_string()))
    }

    pub(crate) fn reading(
        &self,
        reader: &dyn Reader,
        record_type: &str,
        id: &str,
    ) -> Result<Option<Reading>, GraphError> {
        self.count(ReadKind::Reading);
        let code = self.layout.record_code(record_type)?;
        check_id(id)?;
        let Some(properties) = self.properties(code, id)? else {
            return Ok(None);
        };
        let record = Record {
            record_type: record_type.to_string(),
            id: id.to_string(),
            properties,
        };
        let (fields, failed_rules) = match self.rules {
            Some(rules) => rules.read_fields(reader, &record),
            None => (Fields::new(), Vec::new()),
        };
        Ok(Some(Reading {
            record,
            fields,
            failed_rules,
        }))
    }
}

/// A stream that ends with "stopped" once its signal is raised.
struct Guarded<'a, T> {
    inner: Stream<'a, T>,
    stop: StopSignal,
    ended: bool,
}

impl<T> Iterator for Guarded<'_, T> {
    type Item = Result<T, GraphError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.ended {
            return None;
        }
        if self.stop.is_raised() {
            self.ended = true;
            return Some(Err(GraphError::Stopped));
        }
        let item = self.inner.next();
        if matches!(item, Some(Err(_)) | None) {
            self.ended = true;
        }
        item
    }
}

/// The links at one end of a record, from memory.
struct HeldEnds<'a> {
    ends: std::slice::Iter<'a, HeldEnd>,
    layout: Layout,
    end: String,
    outgoing: bool,
}

impl Iterator for HeldEnds<'_> {
    type Item = Result<Link, GraphError>;

    fn next(&mut self) -> Option<Self::Item> {
        let held = self.ends.next()?;
        let link_type = match self.layout.type_name(&held.code, Kind::Link) {
            Ok(name) => name.to_string(),
            Err(e) => return Some(Err(e)),
        };
        let (from, to) = if self.outgoing {
            (self.end.clone(), held.other.to_string())
        } else {
            (held.other.to_string(), self.end.clone())
        };
        Some(Ok(Link {
            link_type,
            from,
            to,
            properties: held.kept.properties().clone(),
        }))
    }
}

/// The links at one end of a record: keys from `links_out` or `links_in`, their properties from `links` by one
/// "get many" per chunk (choice G1).
struct EndLinks<'a> {
    keys: KvStream<'a>,
    src: &'a dyn Source,
    layout: Layout,
    end: String,
    outgoing: bool,
    ready: VecDeque<Link>,
    done: bool,
}

impl EndLinks<'_> {
    fn fill(&mut self) -> Result<(), GraphError> {
        let mut found: Vec<(&'static str, String, String)> = Vec::new();
        while found.len() < CHUNK {
            let Some(item) = self.keys.next() else {
                self.done = true;
                break;
            };
            let (key, _) = item?;
            let (code, other) = self.layout.parse_end_key(&key, &self.end)?;
            let name = self.layout.type_name(&code, Kind::Link)?;
            let (from, to) = if self.outgoing {
                (self.end.clone(), other.to_string())
            } else {
                (other.to_string(), self.end.clone())
            };
            found.push((name, from, to));
        }
        let keys: Vec<Vec<u8>> = found
            .iter()
            .map(|(name, from, to)| {
                self.layout
                    .link_code(name)
                    .map(|code| self.layout.link_key(code, from, to))
            })
            .collect::<Result<_, _>>()?;
        let values = self.src.fetch_many(Space::Links, &keys)?;
        for ((name, from, to), value) in found.into_iter().zip(values) {
            // A link's three keys are written and deleted together, so a missing value is a link the batch has
            // deleted and the scan has not; it is not there.
            if let Some(bytes) = value {
                self.ready.push_back(Link {
                    link_type: name.to_string(),
                    from,
                    to,
                    properties: stamps::decode_properties(&bytes)?,
                });
            }
        }
        Ok(())
    }
}

impl Iterator for EndLinks<'_> {
    type Item = Result<Link, GraphError>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(link) = self.ready.pop_front() {
                return Some(Ok(link));
            }
            if self.done {
                return None;
            }
            if let Err(e) = self.fill() {
                self.done = true;
                return Some(Err(e));
            }
        }
    }
}

/// The records an index scan names, read by one "get many" per chunk.
struct IndexedRecords<'a> {
    keys: KvStream<'a>,
    prefix_len: usize,
    src: &'a dyn Source,
    held: Option<&'a HeldRecords>,
    layout: Layout,
    code: [u8; CODE_LEN],
    record_type: &'static str,
    ready: VecDeque<Record>,
    done: bool,
}

impl IndexedRecords<'_> {
    fn fill(&mut self) -> Result<(), GraphError> {
        let mut ids = Vec::new();
        while ids.len() < CHUNK {
            let Some(item) = self.keys.next() else {
                self.done = true;
                break;
            };
            let (key, _) = item?;
            ids.push(
                self.layout
                    .parse_index_id(&key, self.prefix_len)?
                    .to_string(),
            );
        }
        if let Some(held) = self.held {
            self.ready.extend(ids.into_iter().filter_map(|id| {
                let properties = held.get(self.code, &id)?.clone();
                Some(Record {
                    record_type: self.record_type.to_string(),
                    id,
                    properties,
                })
            }));
            return Ok(());
        }
        let keys: Vec<Vec<u8>> = ids
            .iter()
            .map(|id| self.layout.record_key(self.code, id))
            .collect();
        for (id, value) in ids
            .into_iter()
            .zip(self.src.fetch_many(Space::Records, &keys)?)
        {
            if let Some(bytes) = value {
                let (_, properties) = stamps::decode_record(&bytes)?;
                self.ready.push_back(Record {
                    record_type: self.record_type.to_string(),
                    id,
                    properties,
                });
            }
        }
        Ok(())
    }
}

impl Iterator for IndexedRecords<'_> {
    type Item = Result<Record, GraphError>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(record) = self.ready.pop_front() {
                return Some(Ok(record));
            }
            if self.done {
                return None;
            }
            if let Err(e) = self.fill() {
                self.done = true;
                return Some(Err(e));
            }
        }
    }
}

// =================================================================================================================
// The view
// =================================================================================================================

/// What every copy of one view shares.
pub(crate) struct ViewInner {
    pub(crate) store: Based,
    pub(crate) commit: CommitNumber,
    /// One place per in-step consumer for the state it attached to this view.
    pub(crate) slots: Vec<OnceLock<DerivedState>>,
    pub(crate) rules: Arc<OnceLock<RuleSet>>,
    pub(crate) layout: Layout,
}

impl ViewInner {
    pub(crate) fn new(
        store: Based,
        consumers: usize,
        rules: Arc<OnceLock<RuleSet>>,
        layout: Layout,
    ) -> Self {
        let commit = CommitNumber::from(store.store().commit_number());
        ViewInner {
            store,
            commit,
            slots: (0..consumers).map(|_| OnceLock::new()).collect(),
            rules,
            layout,
        }
    }
}

/// The design as it stood at one commit number, with every in-step consumer's state attached. It never changes,
/// never makes a writer wait, can be sent to any thread, and is cheap to clone.
#[derive(Clone)]
pub struct View {
    pub(crate) inner: Arc<ViewInner>,
    counter: Option<ReadCounter>,
    stop: Option<StopSignal>,
    beside: Option<Beside>,
    /// The design held in memory, once this copy has asked for anything when it is. Only a copy handed out has it, and
    /// never the one the design keeps: what is let go of is then freed when the last call that reads it ends.
    held: OnceLock<InUse>,
}

impl fmt::Debug for View {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("View")
            .field("commit_number", &self.inner.commit)
            .field("counter", &self.counter)
            .field("stop", &self.stop)
            .finish()
    }
}

impl View {
    pub(crate) fn new(inner: Arc<ViewInner>) -> Self {
        View {
            inner,
            counter: None,
            stop: None,
            beside: None,
            held: OnceLock::new(),
        }
    }

    /// The design held in memory, when a reading of the whole design has asked for that.
    fn held(&self) -> Option<&HeldDesign> {
        if let Some(held) = self.held.get() {
            return Some(held);
        }
        let (layout, commit) = (self.inner.layout, self.inner.commit.get());
        let held = self.inner.store.held.take(layout, commit)?;
        Some(self.held.get_or_init(|| held))
    }

    /// This view, with a read counter put around it: every ask through the copy answered is counted.
    pub fn with_counter(&self, counter: ReadCounter) -> View {
        View {
            counter: Some(counter),
            ..self.clone()
        }
    }

    /// This view, with a stop signal put around it: once raised, the next pull on any of its streams is "stopped".
    pub fn with_stop(&self, stop: StopSignal) -> View {
        View {
            stop: Some(stop),
            ..self.clone()
        }
    }

    /// This view, with `beside` put beside it for whoever reads through the copy.
    pub fn with_beside(&self, beside: Beside) -> View {
        View {
            beside: Some(beside),
            ..self.clone()
        }
    }

    /// Whether a stop signal put around this view has been raised; false when none was put around it (interface 3,
    /// section 3, added on the owner's word of 2026-12-07). It reads nothing: work that reads nothing for a while,
    /// such as the centrality measure's count of pairs, asks it between steps and ends as "stopped".
    pub fn is_stopped(&self) -> bool {
        self.stop.as_ref().is_some_and(StopSignal::is_raised)
    }

    /// Attach an in-step consumer's state to this view, built from it, when none is attached yet (interface 5,
    /// rule 3: a consumer builds its state from a view the first time it is needed). Every copy of this view sees
    /// it, and so does the next commit, which moves it forward. Answers the state now attached: this one, or one
    /// attached first by another thread.
    pub fn attach_derived(&self, consumer: ConsumerId, state: DerivedState) -> DerivedState {
        match self.inner.slots.get(consumer.0) {
            Some(slot) => Arc::clone(slot.get_or_init(|| state)),
            None => state,
        }
    }

    /// The lists of changes after commit number `after`, through this view's commit, in order; or "everything may
    /// have changed" when one of them is no longer kept (interface 5, section 5). A follow-behind consumer asked a
    /// question on this view catches up with these first (interface 5, rule 5). Read from this view, a list deleted
    /// by a later commit is still read.
    pub fn lists_after(&self, after: CommitNumber) -> Result<crate::ListsAfter, GraphError> {
        let last = self.inner.commit.get();
        if after.get() >= last {
            return Ok(crate::ListsAfter::Lists(Vec::new()));
        }
        let layout = self.inner.layout;
        let first = after.get() + 1;
        let scan = self
            .inner
            .store
            .store()
            .scan(
                Space::Changes.name(),
                KeyRange::between(layout.change_key(first), layout.change_key(last)),
                Direction::Forwards,
            )
            .map_err(GraphError::storage)?;
        let mut lists = Vec::new();
        let mut expected = first;
        for item in scan {
            let (key, value) = item.map_err(GraphError::storage)?;
            if layout.parse_change_key(&key)? != expected {
                return Ok(crate::ListsAfter::EverythingMayHaveChanged);
            }
            lists.push(crate::Changes::decode(&value)?);
            expected += 1;
        }
        if expected != last + 1 {
            return Ok(crate::ListsAfter::EverythingMayHaveChanged);
        }
        Ok(crate::ListsAfter::Lists(lists))
    }

    /// The last run of each thing that marks its runs, and how many records of each type the design's commits have
    /// made, as this view's commit holds them (2026-12-18; interface 3, section 3 and rule 14). It reads one stored
    /// item, the design's `meta`, and no record; the read counter does not count it, as it is none of the read
    /// asks. A design written before holds no run and counts from its next commit.
    pub fn runs(&self) -> Result<Runs, GraphError> {
        let Some(bytes) = self
            .inner
            .store
            .store()
            .get(Space::Meta.name(), META_KEY)
            .map_err(GraphError::storage)?
        else {
            return Ok(Runs::default());
        };
        let meta = crate::open::Meta::decode(&bytes)?;
        Ok(Runs {
            made: meta.made,
            last: meta.runs,
        })
    }

    pub(crate) fn ctx(&self) -> Ctx<'_> {
        Ctx {
            src: &self.inner.store,
            held: self.held(),
            layout: self.inner.layout,
            counter: self.counter.as_ref(),
            stop: self.stop.as_ref(),
            rules: self.inner.rules.get(),
        }
    }
}

impl Reader for View {
    fn commit_number(&self) -> CommitNumber {
        self.inner.commit
    }

    fn record(&self, record_type: &str, id: &str) -> Result<Option<Record>, GraphError> {
        self.ctx().record(record_type, id)
    }

    fn record_by_id(&self, id: &str) -> Result<ById, GraphError> {
        self.ctx().record_by_id(id)
    }

    fn records_of_type(&self, record_type: &str) -> Result<Stream<'_, Record>, GraphError> {
        self.ctx().records_of_type(record_type)
    }

    fn count_records(&self, record_type: Option<&str>) -> Result<u64, GraphError> {
        self.ctx().count_records(record_type)
    }

    fn links_out(&self, id: &str, link_type: Option<&str>) -> Result<Stream<'_, Link>, GraphError> {
        self.ctx().links_at(id, link_type, true)
    }

    fn links_in(&self, id: &str, link_type: Option<&str>) -> Result<Stream<'_, Link>, GraphError> {
        self.ctx().links_at(id, link_type, false)
    }

    fn ends_in(&self, id: &str, link_type: &str, most: usize) -> Result<Ends, GraphError> {
        self.ctx().ends_in(id, link_type, most)
    }

    fn link(&self, link_type: &str, from: &str, to: &str) -> Result<Option<Link>, GraphError> {
        self.ctx().link(link_type, from, to)
    }

    fn links_of_type(&self, link_type: &str) -> Result<Stream<'_, Link>, GraphError> {
        self.ctx().links_of_type(link_type)
    }

    fn records_by_property(
        &self,
        record_type: &str,
        property: &str,
        value: &Value,
    ) -> Result<Stream<'_, Record>, GraphError> {
        self.ctx().records_by_property(record_type, property, value)
    }

    fn holds_value(
        &self,
        record_type: &str,
        id: &str,
        property: &str,
        value: &Value,
    ) -> Result<bool, GraphError> {
        self.ctx().holds_value(record_type, id, property, value)
    }

    fn stamps(&self, record_type: &str, id: &str) -> Result<Option<Stamps>, GraphError> {
        self.ctx().stamps(record_type, id)
    }

    fn content_hash(&self, record_type: &str, id: &str) -> Result<Option<String>, GraphError> {
        self.ctx().content_hash(record_type, id)
    }

    fn fulltext_properties(&self, record_type: &str) -> Result<&'static [String], GraphError> {
        self.ctx().fulltext_properties(record_type)
    }

    fn fulltext_mark(&self) -> &'static str {
        self.inner.layout.schema().fulltext_mark()
    }

    fn derived(&self, consumer: ConsumerId) -> Option<DerivedState> {
        if let Some(counter) = &self.counter {
            counter.count(ReadKind::Derived);
        }
        self.inner
            .slots
            .get(consumer.0)
            .and_then(|slot| slot.get().cloned())
    }

    fn reading(&self, record_type: &str, id: &str) -> Result<Option<Reading>, GraphError> {
        self.ctx().reading(self, record_type, id)
    }

    fn is_stopped(&self) -> bool {
        View::is_stopped(self)
    }

    fn beside(&self) -> Option<&Beside> {
        self.beside.as_ref()
    }

    fn hold_links(&self) {
        let (inner, commit) = (&self.inner, self.inner.commit.get());
        let held = &inner.store.held;
        held.is_wanted();
        // What this view reads already it goes on reading, whatever has been written since.
        if self.held.get().is_none()
            && let Some(held) = held.hold(inner.layout, commit, inner.store.store())
        {
            let _ = self.held.set(held);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Duration;

    use super::*;
    use crate::held::Room;
    use crate::{Design, Expect, WriterFacts, props};

    /// A source that counts what the store hands over: each key a scan, a get or a "get many" reads, and each value
    /// among them. It shows what `store`'s own counter cannot: how many keys a key-only scan passed over.
    struct Counting<'a> {
        inner: &'a dyn Source,
        keys: AtomicU64,
        values: AtomicU64,
    }

    impl<'a> Counting<'a> {
        fn new(inner: &'a dyn Source) -> Self {
            Counting {
                inner,
                keys: AtomicU64::new(0),
                values: AtomicU64::new(0),
            }
        }

        fn taken(&self) -> (u64, u64) {
            (
                self.keys.swap(0, Ordering::Relaxed),
                self.values.swap(0, Ordering::Relaxed),
            )
        }

        fn saw(&self, keys: usize, values: usize) {
            self.keys.fetch_add(keys as u64, Ordering::Relaxed);
            self.values.fetch_add(values as u64, Ordering::Relaxed);
        }
    }

    impl Source for Counting<'_> {
        fn fetch(&self, space: Space, key: &[u8]) -> Result<Option<Vec<u8>>, GraphError> {
            let value = self.inner.fetch(space, key)?;
            self.saw(1, usize::from(value.is_some()));
            Ok(value)
        }

        fn fetch_many(
            &self,
            space: Space,
            keys: &[Vec<u8>],
        ) -> Result<Vec<Option<Vec<u8>>>, GraphError> {
            let values = self.inner.fetch_many(space, keys)?;
            self.saw(keys.len(), values.iter().flatten().count());
            Ok(values)
        }

        fn scan_under(
            &self,
            space: Space,
            prefix: Vec<u8>,
            values: bool,
        ) -> Result<KvStream<'_>, GraphError> {
            let scan = self.inner.scan_under(space, prefix, values)?;
            Ok(Box::new(scan.inspect(|item| {
                if let Ok((_, value)) = item {
                    self.saw(1, usize::from(value.is_some()));
                }
            })))
        }

        fn count_under(&self, space: Space, prefix: &[u8]) -> Result<u64, GraphError> {
            self.inner.count_under(space, prefix)
        }

        fn holds(&self, space: Space, key: &[u8]) -> Result<bool, GraphError> {
            self.saw(1, 0);
            self.inner.holds(space, key)
        }
    }

    /// A record with 200 links of one type and 3 of another, each way.
    fn hub(design: &Design) {
        let mut b = design
            .batch(Duration::from_secs(1), WriterFacts::nobody("a test"))
            .unwrap();
        let req = |name: &str| props! {"name" => name, "statement" => "S."};
        b.put_record("Requirement", "req:hub", req("Hub"), Expect::New)
            .unwrap();
        for i in 0..200 {
            let id = format!("req:dep{i:03}");
            b.put_record("Requirement", &id, req("Dep"), Expect::New)
                .unwrap();
            b.put_link(
                "DEPENDS_ON",
                "Requirement",
                "req:hub",
                "Requirement",
                &id,
                props! {},
            )
            .unwrap();
            b.put_link(
                "DEPENDS_ON",
                "Requirement",
                &id,
                "Requirement",
                "req:hub",
                props! {},
            )
            .unwrap();
        }
        for i in 0..3 {
            let id = format!("cap:sat{i}");
            b.put_record(
                "Capability",
                &id,
                props! {"name" => "Sat", "description" => "D."},
                Expect::New,
            )
            .unwrap();
            b.put_link(
                "SATISFIES",
                "Requirement",
                "req:hub",
                "Capability",
                &id,
                props! {},
            )
            .unwrap();
            b.put_link(
                "SATISFIES",
                "Capability",
                &id,
                "Requirement",
                "req:hub",
                props! {},
            )
            .unwrap();
        }
        b.commit().unwrap();
    }

    /// Interface 3, section 8: narrowing links by type reads only links of that type. The type is narrowed by the
    /// key: the scan passes over the keys of that type alone, not over every link of the record and then filters.
    fn narrowing_links_by_type_passes_over_only_the_keys_of_that_type(design: &Design) {
        hub(design);
        let view = design.view();
        let counting = Counting::new(&view.inner.store);
        let ctx = Ctx {
            src: &counting,
            held: None,
            layout: view.inner.layout,
            counter: None,
            stop: None,
            rules: None,
        };
        for outgoing in [true, false] {
            let links = |t: Option<&str>| -> Vec<Link> {
                ctx.links_at("req:hub", t, outgoing)
                    .unwrap()
                    .collect::<Result<_, _>>()
                    .unwrap()
            };
            assert_eq!(links(Some("SATISFIES")).len(), 3);
            // Three keys scanned at the end, then three link keys asked for by one "get many": six keys, three
            // values.
            assert_eq!(counting.taken(), (6, 3));
            assert!(links(Some("BLOCKS")).is_empty());
            assert_eq!(counting.taken(), (0, 0));
            assert_eq!(links(None).len(), 203);
            assert_eq!(counting.taken(), (406, 203));
        }
    }

    /// A view learns once, at one key's read at most, that it holds nothing in a key space, and answers every read
    /// of that space after from what it learned: the store's own counter cannot see a look that finds nothing, so
    /// what the view learned is looked at here. A view after a commit learns again.
    #[test]
    fn a_view_learns_once_which_key_spaces_hold_nothing_and_answers_them_without_the_store() {
        let design = Design::in_memory(schema::the_schema(), "0123456789abcdef", "test").unwrap();
        let view = design.view();
        let records = Space::Records as usize;
        let key = view.inner.layout.record_key(
            view.inner.layout.record_code("Requirement").unwrap(),
            "req:a",
        );
        assert_eq!(view.inner.store.empty[records].get(), None);
        assert_eq!(view.inner.store.fetch(Space::Records, &key).unwrap(), None);
        assert_eq!(view.inner.store.empty[records].get(), Some(&true));

        let mut b = design
            .batch(Duration::from_secs(1), WriterFacts::nobody("a test"))
            .unwrap();
        let a = props! {"name" => "A", "statement" => "S."};
        b.put_record("Requirement", "req:a", a, Expect::New)
            .unwrap();
        assert!(b.record("Requirement", "req:a").unwrap().is_some());
        b.commit().unwrap();

        let after = design.view();
        assert_eq!(after.inner.store.empty[records].get(), None);
        assert!(after.record("Requirement", "req:a").unwrap().is_some());
        assert_eq!(after.inner.store.empty[records].get(), Some(&false));
        assert_eq!(view.record("Requirement", "req:a").unwrap(), None);
    }

    /// Many readers of one view at the same moment look at a key space once between them: the store passes over
    /// one key for each space found to hold something, however many threads read (2026-12-16). Before the look was
    /// made by one reader at a time, each thread that found the space not yet looked at looked for itself.
    #[test]
    fn many_readers_of_one_view_at_once_look_at_a_key_space_once_between_them() {
        const READERS: usize = 16;
        for _ in 0..20 {
            let design =
                Design::in_memory(schema::the_schema(), "0123456789abcdef", "test").unwrap();
            let mut b = design
                .batch(Duration::from_secs(1), WriterFacts::nobody("a test"))
                .unwrap();
            let a = props! {"name" => "A", "statement" => "S."};
            b.put_record("Requirement", "req:a", a, Expect::New)
                .unwrap();
            b.commit().unwrap();
            let view = design.view();
            let before = design.store_stats();
            let together = std::sync::Barrier::new(READERS);
            std::thread::scope(|threads| {
                for _ in 0..READERS {
                    threads.spawn(|| {
                        together.wait();
                        assert!(view.record("Requirement", "req:a").unwrap().is_some());
                    });
                }
            });
            let after = design.store_stats();
            let found_holding_something = view
                .inner
                .store
                .empty
                .iter()
                .filter(|slot| slot.get() == Some(&false))
                .count();
            assert!(found_holding_something >= 1);
            assert_eq!(
                (after.keys_passed_over - before.keys_passed_over) as usize,
                found_holding_something,
                "one key passed over for each key space found to hold something"
            );
        }
    }

    /// The ids and types the tests of what is held ask about, some held by no record.
    const ASKED: [&str; 9] = [
        "req:hub",
        "req:dep000",
        "req:dep199",
        "cap:sat1",
        "req:none",
        "a",
        "ab",
        "b",
        "two",
    ];
    const RECORD_TYPES: [&str; 4] = ["Requirement", "Capability", "Component", "Decision"];
    const LINK_TYPES: [&str; 4] = ["DEPENDS_ON", "SATISFIES", "ALLOCATED_TO", "BLOCKS"];

    /// Every ask that may be answered from memory, asked, and each answer written out.
    fn every_answer(ctx: &Ctx<'_>) -> Vec<String> {
        fn all<T: fmt::Debug>(stream: Result<Stream<'_, T>, GraphError>) -> String {
            format!(
                "{:?}",
                stream.unwrap().collect::<Result<Vec<_>, _>>().unwrap()
            )
        }
        let mut answers = Vec::new();
        for t in RECORD_TYPES {
            answers.push(all(ctx.records_of_type(t)));
            answers.push(format!("{:?}", ctx.count_records(Some(t)).unwrap()));
            for id in ASKED {
                answers.push(format!("{:?}", ctx.record(t, id).unwrap()));
                answers.push(format!("{:?}", ctx.content_hash(t, id).unwrap()));
            }
        }
        for status in ["proposed", "accepted"] {
            answers.push(all(ctx.records_by_property(
                "Requirement",
                "status",
                &status.into(),
            )));
        }
        for t in LINK_TYPES {
            answers.push(all(ctx.links_of_type(t)));
        }
        for id in ASKED {
            answers.push(format!("{:?}", ctx.record_by_id(id).unwrap()));
            for t in LINK_TYPES {
                for most in [0, 1, 200, 500] {
                    answers.push(format!("{:?}", ctx.ends_in(id, t, most).unwrap()));
                }
                for to in ASKED {
                    answers.push(format!("{:?}", ctx.link(t, id, to).unwrap()));
                }
            }
            for t in LINK_TYPES.map(Some).into_iter().chain([None]) {
                for outgoing in [true, false] {
                    answers.push(all(ctx.links_at(id, t, outgoing)));
                }
            }
        }
        answers
    }

    /// What the view answers from the store, whatever it holds.
    fn from_the_store(view: &View) -> Vec<String> {
        every_answer(&Ctx {
            held: None,
            ..view.ctx()
        })
    }

    /// A view told that nearly everything will be asked for reads the design once and answers from memory: the same
    /// records and links, in the same order, and no record or link more read from the store; and where they take
    /// more than may be held, from the store as before.
    fn what_is_held_is_the_stores_own(design: &Design) {
        hub(design);
        let view = design.view();
        let read = || design.store_stats().values_copied_out;
        let answers = from_the_store(&view);
        let before = read();
        assert_eq!(every_answer(&view.ctx()), answers);
        assert!(
            read() > before,
            "not told, a view goes to the store each time"
        );
        let (layout, commit) = (view.inner.layout, view.inner.commit.get());
        let hold_in = |most| {
            let held = Held::in_room(&Room::of(most));
            let in_use = held.hold(layout, commit, view.inner.store.store()).unwrap();
            (held, in_use)
        };
        let takes = hold_in(usize::MAX).0.takes();
        // Each room: for everything, for the links alone, for nothing.
        for (most, links, records) in [
            (2 * takes, true, true),
            (takes * 3 / 4, true, false),
            (4096, false, false),
        ] {
            let (place, in_use) = hold_in(most);
            assert!(place.takes() <= most);
            let held: &HeldDesign = &in_use;
            assert_eq!(
                (held.links.is_some(), held.records.is_some()),
                (links, records),
                "{most}"
            );
            let ctx = Ctx {
                src: &view.inner.store,
                held: Some(held),
                ..view.ctx()
            };
            let before = read();
            assert_eq!(every_answer(&ctx), answers);
            assert_eq!(read() == before, links && records, "{most}");
        }
        // Asked of the view itself, and of a copy of it.
        view.hold_links();
        let copy = view.with_counter(ReadCounter::new());
        assert_eq!(every_answer(&copy.ctx()), answers);
        let before = read();
        assert_eq!(every_answer(&view.ctx()), answers);
        assert_eq!(read(), before);
    }

    #[test]
    fn what_is_held_is_the_stores_own_in_memory() {
        let design = Design::in_memory(schema::the_schema(), "0123456789abcdef", "test").unwrap();
        what_is_held_is_the_stores_own(&design);
    }

    #[cfg(feature = "rocksdb")]
    #[test]
    fn what_is_held_is_the_stores_own_on_rocksdb() {
        let folder = std::env::temp_dir().join(format!("graph-unit-held-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let design = Design::open(
            schema::the_schema(),
            &store::Place::Folder(folder.clone()),
            store::OpenMode::MakeNew,
            Some(crate::Identity::new("0123456789abcdef", "test")),
        )
        .unwrap();
        what_is_held_is_the_stores_own(&design);
        drop(design);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Carried from commit to commit, what is held answers as the store does after every one of a long run of writes of
    /// every kind, and so does what an earlier view still holds; and the design is not read from end to end again.
    #[test]
    fn what_is_held_is_carried_from_commit_to_commit_and_stays_the_stores_own() {
        let design = Design::in_memory(schema::the_schema(), "0123456789abcdef", "test").unwrap();
        hub(&design);
        let first = design.view();
        first.hold_links();
        let first_answers = every_answer(&first.ctx());
        // Numbers in an order that looks like none, the same each run (Knuth's multiplier).
        let mut n = 1u64;
        let mut next = move |below: usize| {
            n = n.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (n >> 33) as usize % below
        };
        let mut made_and_deleted = [0; 4];
        for commit in 0..300 {
            let mut b = design
                .batch(Duration::from_secs(1), WriterFacts::nobody("a test"))
                .unwrap();
            for _ in 0..=next(4) {
                let id = |n: usize| ASKED[5..][n % 4].to_string();
                let (one, other) = (id(next(4)), id(next(4)));
                // The same few ids under two types, so that an id is held by none, by one and by both.
                let (t, words) =
                    [("Requirement", "statement"), ("Capability", "description")][next(2)];
                match next(6) {
                    0..=2 => {
                        let status = [["proposed", "accepted"], ["planned", "realized"]]
                            [usize::from(t == "Capability")][next(2)];
                        let named = props! {"name" => format!("{t} {commit}"), words => "W.", "status" => status};
                        b.put_record(t, &one, named, Expect::Either).unwrap();
                        made_and_deleted[0] += 1;
                    }
                    3 => made_and_deleted[1] += usize::from(b.delete_record(t, &one).unwrap()),
                    4 => {
                        let of_type = |id: &str| {
                            b.record_by_id(id)
                                .unwrap()
                                .one()
                                .map(|record| record.record_type)
                        };
                        let link = ["DEPENDS_ON", "SATISFIES"][next(2)];
                        let says = [
                            props! {},
                            props! {"rationale" => format!("Because {commit}.")},
                        ];
                        if let (Some(from_type), Some(to_type)) = (of_type(&one), of_type(&other)) {
                            let says = says[next(2)].clone();
                            let put = b.put_link(link, &from_type, &one, &to_type, &other, says);
                            made_and_deleted[2] += usize::from(put.is_ok());
                        }
                    }
                    _ => {
                        let link = ["DEPENDS_ON", "SATISFIES"][next(2)];
                        made_and_deleted[3] +=
                            usize::from(b.delete_link(link, &one, &other).unwrap());
                    }
                }
            }
            b.commit().unwrap();
            // Most commits are not followed by a reading: the next one has more than one commit to put on.
            if next(3) > 0 {
                continue;
            }
            let view = design.view();
            let before = design.store_stats().values_copied_out;
            if next(2) > 0 {
                view.hold_links();
            }
            let held = every_answer(&view.ctx());
            assert_eq!(
                design.store_stats().values_copied_out,
                before,
                "commit {commit}: the design is not read again"
            );
            assert_eq!(held, from_the_store(&view), "commit {commit}");
        }
        assert!(
            made_and_deleted.iter().all(|n| *n > 3),
            "{made_and_deleted:?}"
        );
        assert_eq!(every_answer(&first.ctx()), first_answers);
    }

    /// The design in a room of its own test, which no other test's designs are in.
    fn in_the_room(room: &Arc<Room>) -> Design {
        let mut design =
            Design::in_memory(schema::the_schema(), "0123456789abcdef", "test").unwrap();
        let shared = Arc::get_mut(&mut design.shared).unwrap();
        shared.held = Held::in_room(room);
        *crate::open::lock(&shared.current) = shared.fresh_view().unwrap();
        hub(&design);
        design
    }

    /// Write this many of the hub's requirements anew, each with a statement of so many letters.
    fn write_anew(design: &Design, records: usize, letters: usize) {
        let mut b = design
            .batch(Duration::from_secs(1), WriterFacts::nobody("a test"))
            .unwrap();
        let commit = design.view().inner.commit.get();
        for i in 0..records {
            let named =
                props! {"name" => format!("Dep {commit}"), "statement" => "S".repeat(letters)};
            let id = format!("req:dep{i:03}");
            b.put_record("Requirement", &id, named, Expect::Existing)
                .unwrap();
        }
        b.commit().unwrap();
    }

    /// Have a reading of the whole design ask for it: whether it was read from the store, its answers being the store's.
    fn read_whole(design: &Design) -> bool {
        let view = design.view();
        let before = design.store_stats().values_copied_out;
        view.hold_links();
        let read = design.store_stats().values_copied_out > before;
        assert_eq!(every_answer(&view.ctx()), from_the_store(&view));
        read
    }

    /// What one design of the hub takes, held.
    fn one_takes() -> usize {
        let room = Room::of(usize::MAX);
        let design = in_the_room(&room);
        assert!(read_whole(&design));
        design.shared.held.takes()
    }

    /// More designs than there is room for: what they hold between them stays in the room, the one least recently asked is
    /// let go of, and it answers as before, from the store, and is read again when a reading of the whole of it asks.
    #[test]
    fn what_all_designs_hold_together_stays_in_one_room() {
        let most = one_takes() * 4;
        let room = Room::of(most);
        let designs: Vec<Design> = (0..5).map(|_| in_the_room(&room)).collect();
        let held = || designs.iter().map(|d| d.shared.held.takes() > 0);
        let are_held = |which: [bool; 5]| {
            assert!(room.taken() <= most, "{} of {most}", room.taken());
            assert_eq!(held().collect::<Vec<_>>(), which);
        };
        for design in &designs[..3] {
            assert!(read_whole(design));
        }
        are_held([true, true, true, false, false]);
        // The first is asked for one record, so the second is the one least recently asked.
        let ask = |design: &Design| design.view().record("Requirement", "req:hub").unwrap();
        assert!(ask(&designs[0]).is_some());
        assert!(read_whole(&designs[3]));
        are_held([true, false, true, true, false]);
        let view = designs[1].view();
        assert!(view.ctx().held.is_none());
        assert_eq!(
            every_answer(&view.ctx()),
            every_answer(&designs[0].view().ctx())
        );
        // Held, the design is not read again; let go of, it is.
        for (which, read) in [(3, false), (4, true), (1, true), (4, false)] {
            assert_eq!(read_whole(&designs[which]), read, "{which}");
        }
        are_held([false, true, false, true, true]);
        drop(view);
        drop(designs);
        assert_eq!(room.taken(), 0, "a design closed takes nothing");
    }

    /// A design a call is reading keeps its place: another is read as far as there is room, answers the same, and is held
    /// whole once the call has ended.
    #[test]
    fn a_design_a_call_is_reading_is_not_let_go_for_another() {
        let room = Room::of(one_takes() * 7 / 4);
        let (first, second) = (in_the_room(&room), in_the_room(&room));
        let reading = first.view();
        reading.hold_links();
        let is_whole = |design: &Design| {
            let view = design.view();
            view.hold_links();
            let held = view.ctx().held.unwrap();
            held.links.is_some() && held.records.is_some()
        };
        assert!(!is_whole(&second));
        let before = second.store_stats().values_copied_out;
        assert!(!is_whole(&second));
        assert_eq!(
            second.store_stats().values_copied_out,
            before,
            "not tried again before there is room"
        );
        assert_eq!(
            every_answer(&second.view().ctx()),
            from_the_store(&second.view())
        );
        assert!(is_whole(&first));
        assert!(room.taken() <= one_takes() * 7 / 4);
        drop(reading);
        assert!(
            is_whole(&second),
            "the first is let go, and the second read"
        );
        assert_eq!(first.shared.held.takes(), 0);
    }

    /// A view of the store that does something once, as it is first read through.
    struct AsItIsRead {
        view: View,
        does: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    }

    impl std::fmt::Debug for AsItIsRead {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("AsItIsRead")
        }
    }

    impl StoreView for AsItIsRead {
        fn commit_number(&self) -> store::CommitNumber {
            self.view.inner.store.store().commit_number()
        }
        fn get(&self, space: &str, key: &[u8]) -> Result<Option<Vec<u8>>, store::StoreError> {
            self.view.inner.store.store().get(space, key)
        }
        fn get_many(
            &self,
            space: &str,
            keys: &[Vec<u8>],
        ) -> Result<Vec<Option<Vec<u8>>>, store::StoreError> {
            self.view.inner.store.store().get_many(space, keys)
        }
        fn scan(
            &self,
            space: &str,
            range: store::KeyRange,
            direction: store::Direction,
        ) -> Result<store::Scan, store::StoreError> {
            let does = self.does.lock().unwrap().take();
            if let Some(does) = does {
                does();
            }
            self.view.inner.store.store().scan(space, range, direction)
        }
        fn scan_keys(
            &self,
            space: &str,
            range: store::KeyRange,
            direction: store::Direction,
        ) -> Result<store::KeyScan, store::StoreError> {
            let store = self.view.inner.store.store();
            store.scan_keys(space, range, direction)
        }
        fn count(&self, space: &str, prefix: &[u8]) -> Result<u64, store::StoreError> {
            self.view.inner.store.store().count(space, prefix)
        }
    }

    /// While a design is read whole its room is its own: another that asks meanwhile is not read whole, for one of the two
    /// would not fit and be read for nothing. And what the design takes is told by that reading alone, though a view of
    /// what was held before is dropped meanwhile: told too small, it would be read again and again where it does not fit.
    #[test]
    fn a_design_being_read_has_its_room_and_weighs_what_it_weighs() {
        let one = one_takes();
        let room = Room::of(one * 2);
        let (first, second) = (in_the_room(&room), Arc::new(in_the_room(&room)));
        let hold = |design: &Design, store: &(dyn StoreView + 'static)| {
            let view = design.view();
            let (layout, commit) = (view.inner.layout, view.inner.commit.get());
            design.shared.held.hold(layout, commit, store).unwrap()
        };
        let of_the_store = |design: &Design| hold(design, design.view().inner.store.store());
        // The second is being read by a call, so of the first the links alone are held, and what it takes is known.
        let reading = of_the_store(&second);
        assert!(reading.records.is_some());
        let links_alone = of_the_store(&first);
        assert!(links_alone.records.is_none());
        let about = first.shared.held.whole();
        assert!(
            (one * 3 / 4..one * 5 / 4).contains(&about),
            "{about} of {one}"
        );
        drop(reading);
        second.shared.held.let_go();

        let asks = Arc::clone(&second);
        let meanwhile = move || {
            drop(links_alone);
            let view = asks.view();
            view.hold_links();
            assert!(view.ctx().held.unwrap().records.is_none());
        };
        let store = AsItIsRead {
            view: first.view(),
            does: Mutex::new(Some(Box::new(meanwhile))),
        };
        assert!(hold(&first, &store).records.is_some());
        assert!(store.does.lock().unwrap().is_none());
        assert_eq!(first.shared.held.whole(), first.shared.held.takes());
        assert!(room.taken() <= one * 2);
        // And once it is read, the room is there for whoever asks.
        assert!(read_whole(&second));

        // Nor does what is held from before count, when it is still there after.
        let design = in_the_room(&Room::of(usize::MAX));
        let before = of_the_store(&design);
        design.shared.held.let_go();
        drop(of_the_store(&design));
        drop(before);
        assert_eq!(design.shared.held.whole(), design.shared.held.takes());
    }

    /// However many designs are asked for at once, and whatever they find held, records leave room for links: the last design
    /// that comes has its links, where all of the room would have gone to those before it.
    #[test]
    fn the_last_of_the_room_is_left_to_links() {
        let one = one_takes();
        let room = Room::of(one * 2);
        let designs: Vec<Design> = (0..2).map(|_| in_the_room(&room)).collect();
        let views: Vec<View> = designs.iter().map(Design::view).collect();
        let held = views.iter().map(|view| {
            view.hold_links();
            let held = view.ctx().held.unwrap();
            (held.links.is_some(), held.records.is_some())
        });
        assert_eq!(held.collect::<Vec<_>>(), [(true, true), (true, false)]);
        assert!(room.taken() <= one * 2 - one / 8);
    }

    /// A design is cut short after a few of its links: they take many times what the rest do, and what the design takes is not
    /// told from them, for it would never be found out.
    #[test]
    fn what_a_design_takes_is_not_told_from_its_first_links() {
        let one = one_takes();
        let room = Room::of(one * 2);
        let (first, second) = (in_the_room(&room), in_the_room(&room));
        first.shared.held.while_reading(one * 2, false, || {
            second.view().hold_links();
        });
        assert!(second.shared.held.whole() < one);
        assert!(read_whole(&second));
        assert_eq!(second.shared.held.whole(), second.shared.held.takes());
    }

    /// Links go before the records still being read of another design, whose reader then gives way. Where the room is taken for
    /// good they do not fit, and that is not for always: they are read as soon as they do.
    #[test]
    fn links_go_before_the_records_another_design_is_still_reading() {
        let one = one_takes();
        let room = Room::of(one);
        let (first, second) = (in_the_room(&room), in_the_room(&room));
        let has_links = || {
            let view = second.view();
            view.hold_links();
            assert_eq!(every_answer(&view.ctx()), from_the_store(&view));
            let held = view.ctx().held.unwrap();
            assert!(held.records.is_none());
            held.links.is_some()
        };
        let most_of_it = one * 3 / 4;
        first.shared.held.while_reading(most_of_it, true, || {
            assert!(has_links(), "the records give way");
        });
        second.shared.held.let_go();
        first.shared.held.while_reading(most_of_it, false, || {
            assert!(!has_links(), "there is no room");
            assert!(second.shared.held.whole() > one * 3 / 4);
        });
        first.shared.held.while_reading(one / 4, false, || {
            assert!(has_links(), "there is room for them now");
        });
    }

    /// What is held weighs what it holds: what an earlier commit shares with the next is counted once, and what was written
    /// over or deleted no more, so a design written again and again takes what it takes read anew. And what is let go of
    /// is freed, though the design's own view was asked by a consumer in step.
    #[test]
    fn what_is_held_weighs_no_more_for_being_written_again() {
        struct Asks;
        impl crate::InStepConsumer for Asks {
            fn name(&self) -> &str {
                "asks"
            }
            fn move_forward(
                &self,
                _: &crate::Changes,
                before: &dyn Reader,
                after: &dyn Reader,
                state: &DerivedState,
            ) -> Result<DerivedState, String> {
                for view in [before, after] {
                    assert!(view.record("Requirement", "req:hub").unwrap().is_some());
                }
                Ok(Arc::clone(state))
            }
        }
        let room = Room::of(usize::MAX);
        let mut design =
            Design::in_memory(schema::the_schema(), "0123456789abcdef", "test").unwrap();
        Arc::get_mut(&mut design.shared).unwrap().held = Held::in_room(&room);
        design
            .shared
            .current
            .lock()
            .unwrap()
            .clone_from(&design.shared.fresh_view().unwrap());
        let consumer = design.register_in_step(Arc::new(Asks)).unwrap();
        hub(&design);
        design.view().attach_derived(consumer, Arc::new(()));
        assert!(read_whole(&design));
        let anew = room.taken();
        for _ in 0..500 {
            write_anew(&design, 2, 1);
            assert!(!read_whole(&design), "carried, and not read again");
        }
        // Three commits are kept, and differ by the lists the two records stand in.
        let takes = room.taken();
        assert!(takes < anew * 5 / 4, "{takes}, and {anew} read anew");
        design.shared.held.let_go();
        assert_eq!(room.taken(), 0, "a view the design keeps holds on to it");
        assert!(read_whole(&design));
        assert!(room.taken().abs_diff(anew) < anew / 50);
    }

    /// The commits kept for the next reading are counted, by their bytes: past the room they are let go of, with what
    /// they were to be put on.
    ///
    /// The same design takes up to one part in 200 more or less each time it is held, for its maps are laid out by a seed of
    /// their own: so what is written goes well past the room, and not just up to it.
    #[test]
    fn what_is_written_and_not_yet_asked_for_has_to_fit_too() {
        let one = one_takes();
        let room = Room::of(one * 2);
        let design = in_the_room(&room);
        assert!(read_whole(&design));
        let before = room.taken();
        let written = one * 3 / 5;
        write_anew(&design, 1, written);
        assert!(room.taken() >= before + written, "it is counted");
        write_anew(&design, 1, written);
        assert_eq!(room.taken(), 0, "past the room, all of it is let go");
        assert!(read_whole(&design));
    }

    /// A call that began before a write, and says after it that it will ask for everything, is answered from memory as of
    /// its own commit.
    #[test]
    fn what_is_held_answers_for_the_commits_just_before_the_last() {
        let design = in_the_room(&Room::of(usize::MAX));
        assert!(read_whole(&design));
        let earlier = design.view();
        write_anew(&design, 1, 1);
        assert!(!read_whole(&design));
        let before = design.store_stats().values_copied_out;
        earlier.hold_links();
        let answers = every_answer(&earlier.ctx());
        assert_eq!(design.store_stats().values_copied_out, before);
        assert_eq!(answers, from_the_store(&earlier));
        assert_ne!(answers, from_the_store(&design.view()));
        // One too far back is read by itself, and what is held stays.
        for _ in 0..4 {
            write_anew(&design, 1, 1);
            assert!(!read_whole(&design));
        }
        let far_back = View::new(Arc::clone(&earlier.inner));
        far_back.hold_links();
        assert_eq!(every_answer(&far_back.ctx()), answers);
        assert!(!read_whole(&design));
        // Told again, as each check of a report tells it, a view that holds it reads nothing more.
        let before = design.store_stats().values_copied_out;
        far_back.hold_links();
        assert_eq!(design.store_stats().values_copied_out, before);
    }

    /// A design written on and on with no reading of the whole of it lets go of what an earlier view held, though each
    /// view is asked for a record; and it is read anew when a reading asks.
    #[test]
    fn what_is_held_is_let_go_when_a_design_is_written_and_not_read() {
        let design = Design::in_memory(schema::the_schema(), "0123456789abcdef", "test").unwrap();
        hub(&design);
        let view = design.view();
        assert!(!design.shared.held.is_carried_past(100));
        assert!(view.ctx().held.is_none(), "a view not told holds nothing");
        view.hold_links();
        assert!(view.ctx().held.is_some());
        drop(view);
        let mut commits = 0;
        let mut write_a_hundred = || {
            let mut b = design
                .batch(Duration::from_secs(1), WriterFacts::nobody("a test"))
                .unwrap();
            for i in 0..100 {
                let named = props! {"name" => format!("Dep {commits}"), "statement" => "S."};
                b.put_record(
                    "Requirement",
                    &format!("req:dep{i:03}"),
                    named,
                    Expect::Existing,
                )
                .unwrap();
            }
            b.commit().unwrap();
            commits += 1;
            let view = design.view();
            assert!(view.record("Requirement", "req:hub").unwrap().is_some());
            view.ctx().held.is_some()
        };
        for written in 1..=10 {
            assert!(write_a_hundred(), "let go after {written} hundred");
        }
        assert!(!write_a_hundred(), "what was held is still kept");
        let view = design.view();
        view.hold_links();
        assert!(view.ctx().held.is_some());
        assert_eq!(every_answer(&view.ctx()), from_the_store(&view));
    }

    #[test]
    fn narrowing_links_by_type_passes_over_only_the_keys_of_that_type_in_memory() {
        let design = Design::in_memory(schema::the_schema(), "0123456789abcdef", "test").unwrap();
        narrowing_links_by_type_passes_over_only_the_keys_of_that_type(&design);
    }

    #[cfg(feature = "rocksdb")]
    #[test]
    fn narrowing_links_by_type_passes_over_only_the_keys_of_that_type_on_rocksdb() {
        let folder =
            std::env::temp_dir().join(format!("graph-unit-narrowing-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let design = Design::open(
            schema::the_schema(),
            &store::Place::Folder(folder.clone()),
            store::OpenMode::MakeNew,
            Some(crate::Identity::new("0123456789abcdef", "test")),
        )
        .unwrap();
        narrowing_links_by_type_passes_over_only_the_keys_of_that_type(&design);
        drop(design);
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
