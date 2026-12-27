//! The stand-ins of `graph`, for tests: [`StandInReader`], a design held in memory that answers every read ask of
//! interface 3 with no store; [`StandInDesign`] (`stand_in/design.rs`), an open design that commits and tells its
//! consumers, whose view of each commit is a `StandInReader`; and [`StandInBatch`] (`stand_in/batch.rs`), that design's
//! one write batch, which answers [`Writer`](crate::Writer). A module that reads through [`Reader`], writes through
//! `Writer`, or keeps results in step with the lists of changes, is tested alone against them. They are built only with
//! the `stand-in` feature, which a module turns on for its tests. The rest of this page is about the reader.
//!
//! What it answers as a [`View`](crate::View) does:
//!
//! - a record by its type and id, by its id alone, the records of a type in id order, and the counts;
//! - the links out of a record, into a record, of one type, and one link by its type and both ends;
//! - a record's content hash, by `graph`'s own function;
//! - each ask counted by its kind in a [`ReadCounter`], as a view with a counter put around it counts them;
//! - a stream that ends with "stopped" on the first pull after the stop signal is raised, while an ask for one
//!   record, one link or a count still answers.
//!
//! What it does not do:
//!
//! - **What it is given is checked against no schema.** It holds any record and any link it is given, so it accepts
//!   designs the real `graph` would refuse: a type no schema declares, a link whose ends are missing, a record without
//!   a required property.
//! - **It asks a schema only when it was given one** ([`StandInReader::with_schema`]). Then an ask refuses what a view
//!   refuses: a type the schema does not know, an id with a zero byte, a property that is not indexed; it answers the
//!   schema's full-text properties and mark, and orders links of several types as a view does. Without one, an ask for
//!   a type it holds nothing of answers "none", and it knows only the full-text properties it was given
//!   ([`StandInReader::with_fulltext`]): a type given none answers none, whatever its records hold, and the full-text
//!   mark is empty whatever was given.
//! - **It runs only the read rules of the [`StandInDesign`] it is a view of.** One made by itself has none: a record
//!   read in full is the record with no field added and no rule failed.
//! - **It keeps no index.** The records by a property are found by comparing every record of the type.
//! - **It has no clock.** A record's stamps are the ones it was given ([`StandInReader::with_stamps`]), or the ones a
//!   [`StandInBatch`] wrote; a record given none answers stamps with no time recorded, as written here.
//! - **It keeps derived state only as a view of a [`StandInDesign`]**, which has a place for each consumer registered.
//!   One made by itself has none: a state attached is handed back and not kept, as a view does for a consumer it has
//!   no place for, so `views` works every result out again at each ask.
//! - **Given no schema, it does not order links as the store does across types.** The links at a record come in the
//!   order of their link type's name and then the other end's id; a view orders the types by their stored codes, which
//!   are the schema's. Within one link type the order is the view's.
//! - **It writes nothing, and its commit number never changes**: 1 for one made by itself, which holds no list of
//!   changes, and the number of its commit for a view of a [`StandInDesign`].

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use crate::beside::Beside;
use crate::changes::{CommitView, ConsumerId, DerivedState, ListsAfter};
use crate::checks::{Held, check_id};
use crate::layout::Layout;
use crate::open::lock;
use crate::rules::{Fields, RuleSet};
use crate::stamps::{StampOrigin, Stamps};
use crate::view::{ById, ReadCounter, ReadKind, Reader, Reading, StopSignal, Stream};
use crate::{CommitNumber, Ends, GraphError, Link, Properties, Record, Value};

mod batch;
mod design;

pub use batch::StandInBatch;
use design::Lists;
pub use design::StandInDesign;

/// A read that is made to fail: its kind, the type it names when one was chosen, and the failure's words.
#[derive(Debug, Clone)]
struct Failing {
    read: ReadKind,
    type_name: Option<String>,
    message: String,
}

/// A design held in memory that answers [`Reader`]: the records and links it was given, a read counter, a stop
/// signal, and the reads it was told to fail. The module's own documentation says what it answers as a view does
/// and what it does not do.
#[derive(Debug)]
pub struct StandInReader {
    held: Arc<Contents>,
    /// The schema it answers by, with the codes its keys would hold; `None`, and it knows no schema.
    layout: Option<Layout>,
    /// The rules of the design this is a view of; none for one made by itself.
    rules: Arc<OnceLock<RuleSet>>,
    commit: CommitNumber,
    /// One place per in-step consumer of the design this is a view of; none for one made by itself.
    slots: Arc<Vec<OnceLock<DerivedState>>>,
    /// The lists of changes of the design this is a view of.
    lists: Arc<Mutex<Lists>>,
    /// Shared by every view of one design, so a read can be made to fail at any time.
    failing: Arc<Mutex<Vec<Failing>>>,
    counter: ReadCounter,
    stop: StopSignal,
    /// The ask at which the stop signal is raised, counted from 1; 0 when no ask raises it.
    stop_from: AtomicU64,
    beside: Option<Beside>,
}

/// What a stand-in reader holds of a design.
#[derive(Debug, Clone, Default, PartialEq)]
struct Contents {
    /// Each record's properties and stamps, by its type and id.
    records: BTreeMap<(String, String), (Properties, Stamps)>,
    /// Each link's properties, by its type and both ends.
    links: BTreeMap<(String, String, String), Properties>,
    /// The names of a type's full-text properties, for each type given some.
    fulltext: BTreeMap<String, &'static [String]>,
}

impl Default for StandInReader {
    fn default() -> Self {
        StandInReader {
            held: Arc::default(),
            layout: None,
            rules: Arc::default(),
            commit: CommitNumber::new(1),
            slots: Arc::default(),
            lists: Arc::default(),
            failing: Arc::default(),
            counter: ReadCounter::new(),
            stop: StopSignal::new(),
            stop_from: AtomicU64::new(0),
            beside: None,
        }
    }
}

/// The stamps of a record given none: no time recorded, as written here.
fn no_times() -> Stamps {
    Stamps {
        created: None,
        changed: None,
        words: None,
        answered: None,
        origin: StampOrigin::Written,
    }
}

impl StandInReader {
    /// A design holding nothing.
    pub fn new() -> Self {
        StandInReader::default()
    }

    /// This design with one more record. A record of the same type and id is replaced, and keeps its stamps.
    pub fn with_record(mut self, record_type: &str, id: &str, properties: Properties) -> Self {
        let held = Arc::make_mut(&mut self.held)
            .records
            .entry((record_type.to_string(), id.to_string()))
            .or_insert_with(|| (Properties::new(), no_times()));
        held.0 = properties;
        self
    }

    /// This design with one more link. Neither end need be a record it holds. A link of the same type and ends is
    /// replaced.
    pub fn with_link(
        mut self,
        link_type: &str,
        from: &str,
        to: &str,
        properties: Properties,
    ) -> Self {
        Arc::make_mut(&mut self.held).links.insert(
            (link_type.to_string(), from.to_string(), to.to_string()),
            properties,
        );
        self
    }

    /// This design without one record, and without every link at its id, as a delete takes a record's links with it.
    /// Without a record it does not hold, it is as it was.
    pub fn without_record(mut self, record_type: &str, id: &str) -> Self {
        let key = (record_type.to_string(), id.to_string());
        if self.held.records.contains_key(&key) {
            let held = Arc::make_mut(&mut self.held);
            held.records.remove(&key);
            held.links.retain(|(_, from, to), _| from != id && to != id);
        }
        self
    }

    /// This design without one link.
    pub fn without_link(mut self, link_type: &str, from: &str, to: &str) -> Self {
        let key = (link_type.to_string(), from.to_string(), to.to_string());
        Arc::make_mut(&mut self.held).links.remove(&key);
        self
    }

    /// This design with `stamps` as the stamps of a record it holds. A record it does not hold is left absent.
    pub fn with_stamps(mut self, record_type: &str, id: &str, stamps: Stamps) -> Self {
        if let Some(held) = Arc::make_mut(&mut self.held)
            .records
            .get_mut(&(record_type.to_string(), id.to_string()))
        {
            held.1 = stamps;
        }
        self
    }

    /// This design with `names` as the full-text properties of `record_type`, in the order given; a type given
    /// them again answers the names given last. The ask answers names that live as long as the program, as the
    /// schema's do, so the names given here are never freed: a few bytes for each call, in a test program only.
    pub fn with_fulltext(mut self, record_type: &str, names: &[&str]) -> Self {
        let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
        Arc::make_mut(&mut self.held)
            .fulltext
            .insert(record_type.to_string(), Vec::leak(names));
        self
    }

    /// This design with `schema` as the schema it answers by. What it is given is still held as given; a
    /// [`StandInDesign`] made of it checks each write of a batch by that schema.
    pub fn with_schema(mut self, schema: &'static schema::Schema) -> Self {
        self.layout = Some(Layout::standard(schema));
        self
    }

    /// This design with one read made to fail: every ask of the kind `read` answers `GraphError::Storage(message)`.
    /// With a `type_name`, only the asks that name that record type or link type fail. The ask itself fails, for a
    /// stream too; no fulltext mark and no derived state can be made to fail, because those two asks answer no
    /// failure.
    pub fn failing(self, read: ReadKind, type_name: Option<&str>, message: &str) -> Self {
        lock(&self.failing).push(Failing {
            read,
            type_name: type_name.map(str::to_string),
            message: message.to_string(),
        });
        self
    }

    /// This design with its stop signal raised as the `n`-th ask is made, counted from 1 as the read counter
    /// counts: that ask and every later one find it raised. Before it, [`Reader::is_stopped`] answers false.
    pub fn stopped_from_read(self, n: u64) -> Self {
        self.stop_from.store(n, Ordering::Relaxed);
        self
    }

    /// A copy of this reader with `counter` put around it: the same design, commit and derived state, as a view with a
    /// counter put around it is the same view, and it keeps the view's stop signal. The asks made through the copy are
    /// counted there and not here.
    pub fn with_counter(&self, counter: ReadCounter) -> Self {
        StandInReader {
            counter,
            stop: self.stop.clone(),
            ..self.copy()
        }
    }

    /// A copy of this reader with `stop` as its stop signal: raised, it stops the copy and not this one.
    pub fn with_stop(&self, stop: StopSignal) -> Self {
        StandInReader {
            stop,
            ..self.copy()
        }
    }

    /// A copy of this reader with `beside` put beside it, as a view with something beside it, which keeps its stop signal.
    pub fn with_beside(&self, beside: Beside) -> Self {
        StandInReader {
            beside: Some(beside),
            stop: self.stop.clone(),
            ..self.copy()
        }
    }

    /// The same design, commit, derived state and counter, and what is beside it, with a stop signal of its own that
    /// nothing raises yet.
    fn copy(&self) -> Self {
        StandInReader {
            held: Arc::clone(&self.held),
            layout: self.layout,
            rules: Arc::clone(&self.rules),
            commit: self.commit,
            slots: Arc::clone(&self.slots),
            lists: Arc::clone(&self.lists),
            failing: Arc::clone(&self.failing),
            counter: self.counter.clone(),
            stop: StopSignal::new(),
            stop_from: AtomicU64::new(0),
            beside: self.beside.clone(),
        }
    }

    /// Raise the stop signal now: the reader says it is stopped before any further read.
    pub fn stop(&self) {
        self.stop.raise();
    }

    /// The count of the asks made so far, by kind. Cloned, it is the same counter.
    pub fn counter(&self) -> &ReadCounter {
        &self.counter
    }

    /// Count one ask, raise the stop signal when this is the ask it was set for, and fail when the ask is one made
    /// to fail.
    fn ask(&self, read: ReadKind, type_name: Option<&str>) -> Result<(), GraphError> {
        self.counter.count(read);
        let stop_from = self.stop_from.load(Ordering::Relaxed);
        if stop_from != 0 && self.counter.total() >= stop_from {
            self.stop.raise();
        }
        let failing = lock(&self.failing);
        let failed = failing.iter().find(|f| {
            f.read == read && (f.type_name.is_none() || f.type_name.as_deref() == type_name)
        });
        match failed {
            Some(f) => Err(GraphError::Storage(f.message.clone())),
            None => Ok(()),
        }
    }

    /// Refuse a record type the schema given does not know; anything, when none was given.
    fn known_record(&self, record_type: &str) -> Result<(), GraphError> {
        self.layout
            .map_or(Ok(()), |l| l.record_code(record_type).map(drop))
    }

    /// Refuse a link type the schema given does not know.
    fn known_link(&self, link_type: &str) -> Result<(), GraphError> {
        self.layout
            .map_or(Ok(()), |l| l.link_code(link_type).map(drop))
    }

    /// Refuse an id a view refuses, when a schema was given.
    fn known_id(&self, id: &str) -> Result<(), GraphError> {
        self.layout.map_or(Ok(()), |_| check_id(id))
    }

    /// The links at one end of a record, in the order a view answers them when a schema was given: by the stored code of
    /// their type, then as held.
    fn links_at(&self, link_type: Option<&str>, at: impl Fn(&str, &str) -> bool) -> Vec<Link> {
        let mut links = self
            .links_where(|t, from, to| at(from, to) && link_type.is_none_or(|asked| t == asked));
        if let Some(layout) = self.layout {
            links.sort_by_key(|link| layout.link_code(&link.link_type).ok());
        }
        links
    }

    /// `items` as a stream that ends with "stopped" on the first pull after the stop signal is raised.
    fn stream<'a, T: 'a>(&'a self, items: Vec<T>) -> Stream<'a, T> {
        let mut items = items.into_iter();
        let mut ended = false;
        Box::new(std::iter::from_fn(move || {
            if ended {
                return None;
            }
            if self.stop.is_raised() {
                ended = true;
                return Some(Err(GraphError::Stopped));
            }
            let item = items.next();
            ended = item.is_none();
            item.map(Ok)
        }))
    }

    fn held(&self, record_type: &str, id: &str) -> Option<&(Properties, Stamps)> {
        self.held
            .records
            .get(&(record_type.to_string(), id.to_string()))
    }

    fn record_of(&self, record_type: &str, id: &str) -> Option<Record> {
        self.held(record_type, id).map(|(properties, _)| Record {
            record_type: record_type.to_string(),
            id: id.to_string(),
            properties: properties.clone(),
        })
    }

    fn records_where(&self, keep: impl Fn(&str, &Properties) -> bool) -> Vec<Record> {
        self.held
            .records
            .iter()
            .filter(|((record_type, _), (properties, _))| keep(record_type, properties))
            .map(|((record_type, id), (properties, _))| Record {
                record_type: record_type.clone(),
                id: id.clone(),
                properties: properties.clone(),
            })
            .collect()
    }

    fn links_where(&self, keep: impl Fn(&str, &str, &str) -> bool) -> Vec<Link> {
        self.held
            .links
            .iter()
            .filter(|((link_type, from, to), _)| keep(link_type, from, to))
            .map(|((link_type, from, to), properties)| Link {
                link_type: link_type.clone(),
                from: from.clone(),
                to: to.clone(),
                properties: properties.clone(),
            })
            .collect()
    }
}

impl Reader for StandInReader {
    fn commit_number(&self) -> CommitNumber {
        self.commit
    }

    fn record(&self, record_type: &str, id: &str) -> Result<Option<Record>, GraphError> {
        self.ask(ReadKind::Record, Some(record_type))?;
        self.known_record(record_type)?;
        self.known_id(id)?;
        Ok(self.record_of(record_type, id))
    }

    fn record_by_id(&self, id: &str) -> Result<ById, GraphError> {
        self.ask(ReadKind::RecordById, None)?;
        self.known_id(id)?;
        let mut found: Vec<Record> = self
            .held
            .records
            .iter()
            .filter(|((_, held), _)| held == id)
            .map(|((record_type, id), (properties, _))| Record {
                record_type: record_type.clone(),
                id: id.clone(),
                properties: properties.clone(),
            })
            .collect();
        Ok(match found.len() {
            0 => ById::Absent,
            1 => ById::One(found.remove(0)),
            // The records are held in the order of their types' names, so the names come out sorted.
            _ => ById::Several(found.into_iter().map(|r| r.record_type).collect()),
        })
    }

    fn records_of_type(&self, record_type: &str) -> Result<Stream<'_, Record>, GraphError> {
        self.ask(ReadKind::RecordsOfType, Some(record_type))?;
        self.known_record(record_type)?;
        Ok(self.stream(self.records_where(|t, _| t == record_type)))
    }

    fn count_records(&self, record_type: Option<&str>) -> Result<u64, GraphError> {
        self.ask(ReadKind::CountRecords, record_type)?;
        record_type.map_or(Ok(()), |t| self.known_record(t))?;
        Ok(self
            .held
            .records
            .keys()
            .filter(|(t, _)| record_type.is_none_or(|asked| t == asked))
            .count() as u64)
    }

    fn links_out(&self, id: &str, link_type: Option<&str>) -> Result<Stream<'_, Link>, GraphError> {
        self.ask(ReadKind::LinksOut, link_type)?;
        self.known_id(id)?;
        link_type.map_or(Ok(()), |t| self.known_link(t))?;
        Ok(self.stream(self.links_at(link_type, |from, _| from == id)))
    }

    fn links_in(&self, id: &str, link_type: Option<&str>) -> Result<Stream<'_, Link>, GraphError> {
        self.ask(ReadKind::LinksIn, link_type)?;
        self.known_id(id)?;
        link_type.map_or(Ok(()), |t| self.known_link(t))?;
        Ok(self.stream(self.links_at(link_type, |_, to| to == id)))
    }

    /// The far ends of one type's links into a record, from the links held, in order of id: counted and failed as
    /// an ask for the links into a record, as a view counts it.
    fn ends_in(&self, id: &str, link_type: &str, most: usize) -> Result<Ends, GraphError> {
        self.ask(ReadKind::LinksIn, Some(link_type))?;
        self.known_id(id)?;
        self.known_link(link_type)?;
        if self.stop.is_raised() {
            return Err(GraphError::Stopped);
        }
        let mut ends = Ends::default();
        let into = self
            .held
            .links
            .keys()
            .filter(|(t, _, to)| t == link_type && to == id);
        for (_, from, _) in into {
            if ends.ids.len() == most {
                ends.more = true;
                break;
            }
            ends.ids.push(from.clone());
        }
        Ok(ends)
    }

    fn link(&self, link_type: &str, from: &str, to: &str) -> Result<Option<Link>, GraphError> {
        self.ask(ReadKind::Link, Some(link_type))?;
        self.known_link(link_type)?;
        self.known_id(from)?;
        self.known_id(to)?;
        Ok(self
            .held
            .links
            .get(&(link_type.to_string(), from.to_string(), to.to_string()))
            .map(|properties| Link {
                link_type: link_type.to_string(),
                from: from.to_string(),
                to: to.to_string(),
                properties: properties.clone(),
            }))
    }

    fn links_of_type(&self, link_type: &str) -> Result<Stream<'_, Link>, GraphError> {
        self.ask(ReadKind::LinksOfType, Some(link_type))?;
        self.known_link(link_type)?;
        Ok(self.stream(self.links_where(|t, _, _| t == link_type)))
    }

    fn records_by_property(
        &self,
        record_type: &str,
        property: &str,
        value: &Value,
    ) -> Result<Stream<'_, Record>, GraphError> {
        self.ask(ReadKind::RecordsByProperty, Some(record_type))?;
        if let Some(layout) = self.layout {
            layout.asked_index(record_type, property, value)?;
        }
        Ok(self.stream(self.records_where(|t, properties| {
            t == record_type && properties.get(property) == Some(value)
        })))
    }

    fn stamps(&self, record_type: &str, id: &str) -> Result<Option<Stamps>, GraphError> {
        self.ask(ReadKind::Stamps, Some(record_type))?;
        self.known_record(record_type)?;
        self.known_id(id)?;
        Ok(self.held(record_type, id).map(|(_, stamps)| stamps.clone()))
    }

    fn content_hash(&self, record_type: &str, id: &str) -> Result<Option<String>, GraphError> {
        self.ask(ReadKind::ContentHash, Some(record_type))?;
        self.known_record(record_type)?;
        self.known_id(id)?;
        Ok(self
            .held(record_type, id)
            .map(|(properties, _)| crate::hash::content_hash(properties)))
    }

    fn fulltext_properties(&self, record_type: &str) -> Result<&'static [String], GraphError> {
        self.ask(ReadKind::FulltextProperties, Some(record_type))?;
        self.known_record(record_type)?;
        let of_the_schema = || self.layout?.schema().fulltext_properties(record_type);
        let given = self.held.fulltext.get(record_type).copied();
        Ok(given.or_else(of_the_schema).unwrap_or(&[]))
    }

    fn fulltext_mark(&self) -> &'static str {
        self.layout.map_or("", |l| l.schema().fulltext_mark())
    }

    fn derived(&self, consumer: ConsumerId) -> Option<DerivedState> {
        // Counted as a view counts it; an ask that answers no failure cannot be made to fail.
        let _ = self.ask(ReadKind::Derived, None);
        self.slots.get(consumer.0).and_then(|s| s.get().cloned())
    }

    fn reading(&self, record_type: &str, id: &str) -> Result<Option<Reading>, GraphError> {
        self.ask(ReadKind::Reading, Some(record_type))?;
        self.known_record(record_type)?;
        self.known_id(id)?;
        Ok(self.record_of(record_type, id).map(|record| {
            let (fields, failed_rules) = match self.rules.get() {
                Some(rules) => rules.read_fields(self, &record),
                None => (Fields::new(), Vec::new()),
            };
            Reading {
                record,
                fields,
                failed_rules,
            }
        }))
    }

    fn is_stopped(&self) -> bool {
        self.stop.is_raised()
    }

    fn beside(&self) -> Option<&Beside> {
        self.beside.as_ref()
    }
}

/// Read as `graph`'s own checks read a batch: neither counted nor made to fail.
impl Held for StandInReader {
    fn holds_id(&self, id: &str) -> Result<bool, GraphError> {
        Ok(self.held.records.keys().any(|(_, held)| held == id))
    }

    fn properties_of(&self, record_type: &str, id: &str) -> Result<Option<Properties>, GraphError> {
        Ok(self
            .held(record_type, id)
            .map(|(properties, _)| properties.clone()))
    }
}

impl CommitView for StandInReader {
    fn attach_derived(&self, consumer: ConsumerId, state: DerivedState) -> DerivedState {
        match self.slots.get(consumer.0) {
            Some(slot) => Arc::clone(slot.get_or_init(|| state)),
            None => state,
        }
    }

    fn lists_after(&self, after: CommitNumber) -> Result<ListsAfter, GraphError> {
        lock(&self.lists).between(after, self.commit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::props;

    /// Two requirements, a capability that satisfies one of them, and an id held by records of two types.
    fn design() -> StandInReader {
        StandInReader::new()
            .with_record(
                "Requirement",
                "req:b",
                props! {"name" => "B", "status" => "open"},
            )
            .with_record(
                "Requirement",
                "req:a",
                props! {"name" => "A", "status" => "met"},
            )
            .with_record("Capability", "cap:one", props! {"name" => "One"})
            .with_record("Capability", "twice", props! {"name" => "As a capability"})
            .with_record(
                "Requirement",
                "twice",
                props! {"name" => "As a requirement"},
            )
            .with_link("SATISFIES", "cap:one", "req:a", props! {"note" => "fully"})
            .with_link("SATISFIES", "cap:one", "req:b", props! {})
            .with_link("DEPENDS_ON", "cap:one", "twice", props! {})
    }

    fn ids(stream: Stream<'_, Record>) -> Vec<String> {
        stream.map(|r| r.unwrap().id).collect()
    }

    fn ends(stream: Stream<'_, Link>) -> Vec<(String, String, String)> {
        stream
            .map(|l| l.unwrap())
            .map(|l| (l.link_type, l.from, l.to))
            .collect()
    }

    fn end(link_type: &str, from: &str, to: &str) -> (String, String, String) {
        (link_type.to_string(), from.to_string(), to.to_string())
    }

    /// The far ends of one type's links into a record, which the stand-in answers through the links themselves:
    /// in order of id, no more than asked for, with whether there are more, counted and failed as an ask for the
    /// links into a record. `graph`'s own check holds a view and a batch to the same answers.
    #[test]
    fn the_far_ends_of_the_links_into_a_record_are_answered_as_a_view_answers_them() {
        let design = StandInReader::new()
            .with_link("SATISFIES", "cap:c", "req:a", props! {})
            .with_link("SATISFIES", "cap:a", "req:a", props! {})
            .with_link("SATISFIES", "cap:b", "req:a", props! {})
            .with_link("DEPENDS_ON", "req:z", "req:a", props! {})
            .with_link("SATISFIES", "cap:a", "req:b", props! {});
        let ends = |most| design.ends_in("req:a", "SATISFIES", most).unwrap();
        assert_eq!((ends(0).ids.len(), ends(0).more), (0, true));
        assert_eq!(
            (ends(2).ids, ends(2).more),
            (vec!["cap:a".to_string(), "cap:b".into()], true)
        );
        assert_eq!(ends(3).ids, ["cap:a", "cap:b", "cap:c"]);
        assert!(!ends(3).more && !ends(usize::MAX).more);
        assert_eq!(
            design.ends_in("req:none", "SATISFIES", 5).unwrap(),
            crate::Ends::default()
        );
        assert_eq!(design.counter().get(ReadKind::LinksIn), 8);
        assert_eq!(design.counter().total(), 8);

        let failing = design.failing(ReadKind::LinksIn, Some("SATISFIES"), "the disk is gone");
        assert!(failing.ends_in("req:a", "SATISFIES", 5).is_err());
        assert!(failing.ends_in("req:a", "DEPENDS_ON", 5).is_ok());
    }

    #[test]
    fn records_are_read_by_type_and_id_by_id_alone_by_type_and_by_a_property() {
        let design = design();
        let one = design.record("Requirement", "req:a").unwrap().unwrap();
        assert_eq!(one.properties, props! {"name" => "A", "status" => "met"});
        assert_eq!(design.record("Capability", "req:a").unwrap(), None);

        assert_eq!(design.record_by_id("nobody").unwrap(), ById::Absent);
        assert_eq!(
            design
                .record_by_id("req:b")
                .unwrap()
                .one()
                .unwrap()
                .record_type,
            "Requirement"
        );
        assert_eq!(
            design.record_by_id("twice").unwrap(),
            ById::Several(vec!["Capability".to_string(), "Requirement".to_string()])
        );

        // In id order, whatever order they were given in.
        assert_eq!(
            ids(design.records_of_type("Requirement").unwrap()),
            ["req:a", "req:b", "twice"]
        );
        assert_eq!(
            ids(design.records_of_type("Decision").unwrap()),
            Vec::<String>::new()
        );
        assert_eq!(design.count_records(Some("Requirement")).unwrap(), 3);
        assert_eq!(design.count_records(None).unwrap(), 5);
        let met = design
            .records_by_property("Requirement", "status", &Value::from("met"))
            .unwrap();
        assert_eq!(ids(met), ["req:a"]);
    }

    #[test]
    fn links_are_read_at_either_end_by_type_and_one_by_one() {
        let design = design();
        assert_eq!(
            ends(design.links_out("cap:one", None).unwrap()),
            [
                end("DEPENDS_ON", "cap:one", "twice"),
                end("SATISFIES", "cap:one", "req:a"),
                end("SATISFIES", "cap:one", "req:b"),
            ]
        );
        assert_eq!(
            ends(design.links_out("cap:one", Some("DEPENDS_ON")).unwrap()),
            [end("DEPENDS_ON", "cap:one", "twice")]
        );
        assert_eq!(
            ends(design.links_in("req:a", None).unwrap()),
            [end("SATISFIES", "cap:one", "req:a")]
        );
        assert!(ends(design.links_in("req:a", Some("DEPENDS_ON")).unwrap()).is_empty());
        assert_eq!(ends(design.links_of_type("SATISFIES").unwrap()).len(), 2);
        let one = design
            .link("SATISFIES", "cap:one", "req:a")
            .unwrap()
            .unwrap();
        assert_eq!(one.properties, props! {"note" => "fully"});
        assert_eq!(design.link("SATISFIES", "req:a", "cap:one").unwrap(), None);
    }

    #[test]
    fn stamps_a_content_hash_and_a_full_reading_are_answered_for_a_record_it_holds() {
        let given = Stamps {
            created: Some("2026-01-02T03:04:05.000000Z".to_string()),
            changed: None,
            words: Some("2026-01-02T03:04:06.000000Z".to_string()),
            answered: None,
            origin: StampOrigin::Imported,
        };
        let design = design().with_stamps("Requirement", "req:a", given.clone());
        assert_eq!(design.stamps("Requirement", "req:a").unwrap(), Some(given));
        assert_eq!(
            design.stamps("Requirement", "req:b").unwrap(),
            Some(no_times())
        );
        assert_eq!(design.stamps("Requirement", "nobody").unwrap(), None);

        let properties = props! {"name" => "A", "status" => "met"};
        assert_eq!(
            design.content_hash("Requirement", "req:a").unwrap(),
            Some(crate::content_hash(&properties))
        );
        assert_eq!(design.content_hash("Requirement", "nobody").unwrap(), None);

        let reading = design.reading("Requirement", "req:a").unwrap().unwrap();
        assert_eq!(reading.record.properties, properties);
        assert_eq!(reading.fields, Fields::new());
        assert_eq!(reading.failed_rules, Vec::<String>::new());
        assert_eq!(design.reading("Requirement", "nobody").unwrap(), None);
        assert_eq!(
            design.fulltext_properties("Requirement").unwrap(),
            &[] as &[String]
        );
        assert_eq!(design.commit_number(), CommitNumber::new(1));
    }

    #[test]
    fn a_types_full_text_properties_are_the_ones_it_was_given_and_the_mark_stays_empty() {
        let design = design()
            .with_fulltext("Requirement", &["name"])
            .with_fulltext("Requirement", &["statement", "name"]);
        // The names given last, in the order given; a type given none answers none.
        assert_eq!(
            design.fulltext_properties("Requirement").unwrap(),
            ["statement", "name"]
        );
        assert_eq!(
            design.fulltext_properties("Capability").unwrap(),
            &[] as &[String]
        );
        assert_eq!(design.fulltext_mark(), "");
        let failing = design.failing(ReadKind::FulltextProperties, Some("Requirement"), "no");
        assert_eq!(
            failing.fulltext_properties("Requirement"),
            Err(GraphError::Storage("no".to_string()))
        );
    }

    #[test]
    fn each_ask_is_counted_by_its_kind() {
        let design = design();
        design.record("Requirement", "req:a").unwrap();
        design.record("Requirement", "req:b").unwrap();
        drop(design.records_of_type("Requirement").unwrap());
        drop(design.links_in("req:a", None).unwrap());
        design.count_records(None).unwrap();
        let counter = design.counter();
        assert_eq!(counter.get(ReadKind::Record), 2);
        assert_eq!(counter.get(ReadKind::RecordsOfType), 1);
        assert_eq!(counter.get(ReadKind::LinksIn), 1);
        assert_eq!(counter.get(ReadKind::CountRecords), 1);
        assert_eq!(counter.total(), 5);
    }

    #[test]
    fn a_chosen_read_fails_with_a_storage_failure_and_the_others_answer() {
        let design = design()
            .failing(
                ReadKind::RecordsOfType,
                Some("Capability"),
                "the disk failed",
            )
            .failing(ReadKind::Link, None, "no link reads");
        let failed = design.records_of_type("Capability").err();
        assert_eq!(
            failed,
            Some(GraphError::Storage("the disk failed".to_string()))
        );
        assert_eq!(ids(design.records_of_type("Requirement").unwrap()).len(), 3);
        assert!(design.record("Capability", "cap:one").unwrap().is_some());
        assert_eq!(
            design.link("SATISFIES", "cap:one", "req:a"),
            Err(GraphError::Storage("no link reads".to_string()))
        );
        assert_eq!(
            design.link("DEPENDS_ON", "cap:one", "twice"),
            Err(GraphError::Storage("no link reads".to_string()))
        );
        // A failed ask is counted like any other.
        assert_eq!(design.counter().total(), 5);
    }

    #[test]
    fn stopped_before_any_read_every_stream_ends_as_stopped_and_one_record_still_answers() {
        let design = design();
        assert!(!design.is_stopped());
        design.stop();
        assert!(design.is_stopped());
        let mut stream = design.records_of_type("Requirement").unwrap();
        assert_eq!(stream.next(), Some(Err(GraphError::Stopped)));
        assert_eq!(stream.next(), None);
        assert!(design.record("Requirement", "req:a").unwrap().is_some());
        assert_eq!(design.count_records(None).unwrap(), 5);
    }

    /// What is put around a view stays around it when more is, in either order.
    #[test]
    fn a_copy_with_a_counter_or_something_beside_it_is_stopped_with_the_one_it_is_of() {
        let stop = StopSignal::new();
        let stopped = design().with_stop(stop.clone());
        let beside = stopped.with_beside(Beside::of(7_u8));
        let counted = beside.with_counter(ReadCounter::new());
        assert!(!counted.is_stopped());
        stop.raise();
        for copy in [&stopped, &beside, &counted] {
            assert!(copy.is_stopped());
            let mut stream = copy.records_of_type("Requirement").unwrap();
            assert_eq!(stream.next(), Some(Err(GraphError::Stopped)));
        }
    }

    #[test]
    fn stopped_from_the_third_read_the_first_two_answer_and_an_open_stream_ends() {
        let design = design().stopped_from_read(3);
        let mut open = design.records_of_type("Requirement").unwrap();
        assert_eq!(open.next().unwrap().unwrap().id, "req:a");
        assert_eq!(ends(design.links_of_type("SATISFIES").unwrap()).len(), 2);
        assert!(!design.is_stopped());

        let mut third = design.links_out("cap:one", None).unwrap();
        assert!(design.is_stopped());
        assert_eq!(third.next(), Some(Err(GraphError::Stopped)));
        // A stream opened before the signal was raised ends on its next pull, as a view's does.
        assert_eq!(open.next(), Some(Err(GraphError::Stopped)));
        assert_eq!(open.next(), None);
    }
}
