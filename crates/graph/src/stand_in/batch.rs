//! The one write batch of a [`StandInDesign`], for tests: what a kind writes through, with no store below it. It
//! answers [`Writer`], [`ImportWriter`] and [`Reader`], and commits into its design, which tells its consumers.
//!
//! What it does as a [`Batch`](crate::Batch) does, held to it by `tests/the_stand_in_batch.rs`:
//!
//! - every check of an ordinary write, in the same order and with the same words: `graph`'s own functions and the
//!   schema's, asked of what the stand-in holds;
//! - the rules registered with the design, run by the same functions at the same points, a write made by an "after"
//!   rule running none;
//! - a property paired with a link keeps the link in step;
//! - the records named, the undeclared properties met, and marks;
//! - **the times**: a record's created, changed, words and answer time, given by the same functions from the design's
//!   clock ([`StandInDesign::set_clock`]), the words and the answer time later than every one the design holds;
//! - **an import's batch** ([`StandInDesign::import_batch`]): what the schema faults listed and not written, unless the
//!   batch keeps it; a property naming nothing and a link of a record to itself kept and named; a link with an end
//!   nobody holds skipped and named; the times a file brings kept, and marked imported; only the rules registered to
//!   run on an import run; and the design given the id the batch was told;
//! - the view it writes over, and what it has changed against it so far;
//! - the commit: whether there was anything to commit, the list of changes in the order first written, and the receipt.
//!
//! What it does not do:
//!
//! - **It sets no name and marks no run**: `tools` asks those of a batch, and neither a kind nor `exchange` does.
//! - **It holds nothing as bytes**: no key, no encoded value, no index entry. What only those can go wrong in is
//!   `graph`'s own to test.
//! - **A read made to fail** ([`StandInDesign::fail`]) fails the asks made of the batch, a rule's among them, and not
//!   the reads its own checks make, where a store that fails would fail those too.

use std::fmt;
use std::sync::Arc;

use schema::{End, Refusal, RefusalKind};

use super::design::{Key, OneWriter, StandInDesign, entries, key_of};
use super::{Contents, StandInReader};
use crate::batch::{ImportFault, ImportReport, ImportWrite, Mark, Receipt, WriteOutcome};
use crate::beside::Beside;
use crate::changes::{Change, Changes, ConsumerId, DerivedState, links_before_their_records};
use crate::checks::{self, check_id, text_of};
use crate::layout::Layout;
use crate::rules::{Fields, LinkPut, RecordPut, Written};
use crate::stamps::{self, Stamps};
use crate::view::{ById, ReadCounter, Reader, Reading, StopSignal, Stream};
use crate::{
    CommitNumber, Ends, Expect, GraphError, ImportWriter, ImportedTimes, Link, Properties, Record,
    Value, Writer, WriterFacts,
};

/// What one write put in the place of, to go back to.
#[derive(Debug)]
enum Undo {
    Record((String, String), Option<(Properties, Stamps)>),
    Link((String, String, String), Option<Properties>),
}

/// Whether a link is written by the caller, of its own or as a file states it, or by the batch itself: as a paired
/// property's copy, or gone with the record at one of its ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Origin {
    Direct,
    FromAFile,
    Itself,
}

/// The write batch of a [`StandInDesign`]: [`StandInDesign::batch`] opens it. The module's own documentation says what
/// it does as a batch does. Let go of without a commit, it is discarded.
pub struct StandInBatch {
    design: StandInDesign,
    /// What the design held when the batch was opened.
    base: Arc<StandInReader>,
    /// What it holds with the writes made so far.
    now: StandInReader,
    layout: Layout,
    facts: WriterFacts,
    undo: Vec<Undo>,
    touched: Vec<Key>,
    named: Vec<(String, String)>,
    undeclared: Vec<String>,
    after_depth: u32,
    /// The newest words or answer time the design holds, this batch's writes counted.
    newest_time: Option<String>,
    /// For an import's batch, whether it keeps what the schema faults; `None` for an ordinary one.
    import: Option<bool>,
    report: ImportReport,
    /// The id the design is to have.
    id: Option<String>,
    _turn: OneWriter,
}

impl fmt::Debug for StandInBatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StandInBatch")
            .field("on_commit", &self.base.commit)
            .field("facts", &self.facts)
            .finish()
    }
}

fn absent(record_type: &str, id: &str) -> GraphError {
    GraphError::DoesNotExist {
        record_type: Some(record_type.to_string()),
        id: id.to_string(),
    }
}

/// A list of changes in the order they were first written, a link's before its records'.
fn in_order(touched: &[Key], mut changes: Vec<Change>) -> Vec<Change> {
    changes.sort_by_key(|change| touched.iter().position(|key| *key == key_of(change)));
    links_before_their_records(changes)
}

impl StandInBatch {
    pub(super) fn new(
        design: StandInDesign,
        layout: Layout,
        facts: WriterFacts,
        turn: OneWriter,
    ) -> Self {
        let base = design.view();
        StandInBatch {
            now: base.copy(),
            base,
            layout,
            facts,
            undo: Vec::new(),
            touched: Vec::new(),
            named: Vec::new(),
            undeclared: Vec::new(),
            after_depth: 0,
            newest_time: design.newest_time(),
            import: None,
            report: ImportReport::default(),
            id: None,
            design,
            _turn: turn,
        }
    }

    pub(super) fn for_an_import(mut self, keep_faulted: bool) -> Self {
        self.import = Some(keep_faulted);
        self
    }

    fn is_import(&self) -> bool {
        self.import.is_some()
    }

    /// Refuse an ask that only an import's batch answers.
    fn an_import(&self, ask: &'static str) -> Result<(), GraphError> {
        match self.is_import() {
            true => Ok(()),
            false => Err(GraphError::WrongBatch { ask }),
        }
    }

    /// List what the schema faults in an import.
    fn fault(&mut self, what: &str, refusals: Vec<String>) {
        let what = what.to_string();
        self.report.faults.push(ImportFault { what, refusals });
    }

    /// Put a read counter around the batch's asks.
    pub fn set_counter(&mut self, counter: ReadCounter) {
        self.now.counter = counter;
    }

    /// Put a stop signal around the batch's streams, and around the view it writes over.
    pub fn set_stop(&mut self, stop: StopSignal) {
        self.base = Arc::new(self.base.with_stop(stop.clone()));
        self.now.stop = stop;
    }

    /// Put `beside` beside the batch, and beside the view it writes over.
    pub fn set_beside(&mut self, beside: Beside) {
        self.base = Arc::new(self.base.with_beside(beside));
    }

    /// The view the batch writes over: what the design held when it was opened.
    pub fn view_before_writes(&self) -> &StandInReader {
        &self.base
    }

    /// What the batch has changed so far against that view, as its commit would list it.
    pub fn changes_so_far(&self) -> Vec<Change> {
        in_order(&self.touched, entries(&self.base.held, &self.now.held))
    }

    /// Nothing is written, and the next batch can be opened. Letting the batch go does the same.
    pub fn discard(self) {}

    /// Commit the batch whole, into the design it was opened on, which hands the list of changes to its consumers.
    pub fn commit(self) -> Result<Receipt, GraphError> {
        let StandInBatch {
            design,
            now,
            touched,
            mut undeclared,
            newest_time,
            id,
            _turn: turn,
            ..
        } = self;
        undeclared.sort();
        undeclared.dedup();
        let in_the_order_written = |entries| in_order(&touched, entries);
        let mut receipt =
            design.commit_held(now.held, id, in_the_order_written, Changes::handed_on);
        if receipt.committed {
            design.raise_newest_time(newest_time);
        }
        receipt.undeclared = undeclared;
        drop(turn);
        design.ring(&receipt);
        Ok(receipt)
    }

    // ---- the low level --------------------------------------------------------------------------------------

    fn contents(&mut self) -> &mut Contents {
        Arc::make_mut(&mut self.now.held)
    }

    fn touch(&mut self, key: Key) {
        if !self.touched.contains(&key) {
            self.touched.push(key);
        }
    }

    fn set_record(&mut self, key: (String, String), held: Option<(Properties, Stamps)>) {
        let records = &mut self.contents().records;
        let before = match held {
            Some(held) => records.insert(key.clone(), held),
            None => records.remove(&key),
        };
        self.undo.push(Undo::Record(key, before));
    }

    fn set_link(&mut self, key: (String, String, String), held: Option<Properties>) {
        let links = &mut self.contents().links;
        let before = match held {
            Some(held) => links.insert(key.clone(), held),
            None => links.remove(&key),
        };
        self.undo.push(Undo::Link(key.clone(), before));
        self.touch(Key::Link(key));
    }

    /// Run one write: on a failure, the batch is as it was before it.
    fn whole<T>(
        &mut self,
        write: impl FnOnce(&mut Self) -> Result<T, GraphError>,
    ) -> Result<T, GraphError> {
        let mark = self.mark();
        let result = write(self);
        if result.is_err() {
            self.go_back(&mark);
        }
        result
    }

    /// The time for a record's words or its answer: later than every one the design holds.
    fn a_later_time(&mut self, now: &str) -> String {
        let time = stamps::later_than(self.newest_time.as_deref(), now);
        self.newest_time = Some(time.clone());
        time
    }

    fn after_write(&mut self, written: &Written) -> Result<Fields, GraphError> {
        if self.after_depth > 0 {
            return Ok(Fields::new());
        }
        let cell = Arc::clone(&self.now.rules);
        let Some(rules) = cell.get() else {
            return Ok(Fields::new());
        };
        self.after_depth += 1;
        let import = self.is_import();
        let fields = rules.after_write(self, written, import);
        self.after_depth -= 1;
        fields
    }

    // ---- records --------------------------------------------------------------------------------------------

    fn put_a_record(
        &mut self,
        record_type: &str,
        id: &str,
        mut properties: Properties,
        expect: Expect,
        from_a_file: Option<Option<ImportedTimes>>,
    ) -> Result<Option<WriteOutcome>, GraphError> {
        let schema = self.layout.schema();
        let what = format!("{record_type} {id}");
        let Some(def) = schema.record_type(record_type) else {
            let unknown = GraphError::RecordTypeNotKnown(record_type.to_string());
            if from_a_file.is_none() {
                return Err(unknown);
            }
            self.fault(&what, vec![unknown.to_string()]);
            return Ok(None);
        };
        check_id(id)?;
        if let Err(refused) = checks::refuse_stamp_names(record_type, properties.keys()) {
            if from_a_file.is_none() {
                return Err(refused);
            }
            self.fault(&what, vec![refused.to_string()]);
            return Ok(None);
        }
        checks::widen(&def.properties, &mut properties);
        let old = self.now.held(record_type, id).cloned();
        match (expect, &old) {
            (Expect::New, Some(_)) => {
                return Err(GraphError::AlreadyExists {
                    record_type: record_type.to_string(),
                    id: id.to_string(),
                });
            }
            (Expect::Existing, None) => return Err(absent(record_type, id)),
            _ => {}
        }
        let report = schema.check_record(record_type, properties);
        if let Some(first) = report.first_refusal() {
            if from_a_file.is_none() {
                return Err(GraphError::RefusedBySchema(first.clone()));
            }
            self.fault(
                &what,
                report.refusals.iter().map(ToString::to_string).collect(),
            );
            if self.import != Some(true) {
                return Ok(None);
            }
        }
        if self.is_import() {
            for (property, named) in checks::named_ids(&def.properties, &report.properties) {
                if !self.holds(&named) {
                    self.report.names_no_record.push(format!(
                        "{record_type}.{property} on '{id}' names '{named}', which this design does not hold"
                    ));
                }
            }
        } else if let Some(e) = checks::first_naming_nothing(
            &self.now,
            record_type,
            &def.properties,
            &report.properties,
        )? {
            return Err(e);
        }
        let record = Record {
            record_type: record_type.to_string(),
            id: id.to_string(),
            properties: report.properties,
        };
        let before = old.as_ref().map(|(properties, _)| Record {
            properties: properties.clone(),
            ..record.clone()
        });
        if let Some(rules) = self.now.rules.get() {
            let put = RecordPut {
                record: &record,
                before: before.as_ref(),
                facts: &self.facts,
            };
            rules.before_record_put(self, &put, self.is_import())?;
        }
        self.write_record(&record, old.as_ref(), from_a_file);
        self.keep_pairs(&record, before.as_ref())?;
        let fields = self.after_write(&Written::RecordPut { record, before })?;
        self.named.push((record_type.to_string(), id.to_string()));
        let undeclared = report.undeclared;
        self.undeclared
            .extend(undeclared.iter().map(|p| format!("{record_type}.{p}")));
        Ok(Some(WriteOutcome { undeclared, fields }))
    }

    /// Whether a record of any type holds this id.
    fn holds(&self, named: &str) -> bool {
        self.now.held.records.keys().any(|(_, id)| id == named)
    }

    /// The record with its stamps. A write that changes no property keeps the stamps and writes nothing; one a file
    /// states takes the times it brings (`from_a_file`), as does whatever else an import writes of a record held.
    fn write_record(
        &mut self,
        record: &Record,
        old: Option<&(Properties, Stamps)>,
        from_a_file: Option<Option<ImportedTimes>>,
    ) {
        let changed = old.is_none_or(|(before, _)| *before != record.properties);
        let old_stamps = old.map(|(_, stamps)| stamps);
        let words_changed = changed
            && old.is_some_and(|(before, _)| {
                stamps::words_changed(
                    self.layout.schema(),
                    &record.record_type,
                    before,
                    &record.properties,
                )
            });
        let stamps = if self.is_import() && (from_a_file.is_some() || old.is_some()) {
            let times = from_a_file.flatten();
            let clock = self.design.clone();
            let stamps = stamps::stamps_for_import(
                old_stamps,
                changed,
                times.as_ref(),
                words_changed,
                &mut || self.a_later_time(&clock.now()),
            );
            for time in [&stamps.words, &stamps.answered].into_iter().flatten() {
                if stamps::is_stamp_time(time) && self.newest_time.as_ref() < Some(time) {
                    self.newest_time = Some(time.clone());
                }
            }
            stamps
        } else {
            let now = self.design.now();
            let words = (old.is_none() || words_changed).then(|| self.a_later_time(&now));
            stamps::stamps_for_write(old_stamps, changed, &now, words)
        };
        if !changed && old_stamps == Some(&stamps) {
            return;
        }
        let key = (record.record_type.clone(), record.id.clone());
        self.set_record(key.clone(), Some((record.properties.clone(), stamps)));
        self.touch(Key::Record(key));
    }

    /// Each paired link of a record in step with its property (interface 3, rule 8).
    fn keep_pairs(&mut self, record: &Record, prior: Option<&Record>) -> Result<(), GraphError> {
        for pair in checks::pairs_of_record(self.layout.schema(), &record.record_type) {
            let now = text_of(&record.properties, &pair.property);
            let before = prior.and_then(|p| text_of(&p.properties, &pair.property));
            if let Some(before) = before
                && now != Some(before)
            {
                let (from, to) = checks::paired_ends(pair.twin.names, &record.id, before);
                self.delete_a_link(&pair.twin.edge, from, to, Origin::Itself)?;
            }
            let Some(named) = now.filter(|named| !named.contains('\0')) else {
                continue;
            };
            let (from, to) = checks::paired_ends(pair.twin.names, &record.id, named);
            let key = (pair.twin.edge.clone(), from.to_string(), to.to_string());
            if self.now.held.links.contains_key(&key) {
                continue;
            }
            // The named record's type: the one the sibling property names, when a record of it has the id; otherwise the
            // first type holding the id.
            let hinted = pair.twin.type_property.as_deref();
            let hinted = hinted.and_then(|name| text_of(&record.properties, name));
            let hinted = hinted.filter(|t| self.now.held(t, named).is_some());
            let mut holding = self.now.held.records.keys().filter(|(_, id)| id == named);
            let held_as = hinted.or_else(|| holding.next().map(|(t, _)| t.as_str()));
            let Some(named_type) = held_as.map(str::to_string) else {
                continue;
            };
            let (from_type, to_type) =
                checks::paired_ends(pair.twin.names, &record.record_type, &named_type);
            self.put_a_link(
                &pair.twin.edge,
                [from_type, from],
                [to_type, to],
                Properties::new(),
                Origin::Itself,
            )?;
        }
        Ok(())
    }

    fn delete_a_record(&mut self, record_type: &str, id: &str) -> Result<bool, GraphError> {
        self.layout.record_code(record_type)?;
        check_id(id)?;
        let Some(record) = self.now.record_of(record_type, id) else {
            return Ok(false);
        };
        if let Some(rules) = self.now.rules.get() {
            rules.before_record_delete(self, &record, self.is_import())?;
        }
        let mut links = self.now.links_at(None, |from, _| from == id);
        links.extend(self.now.links_at(None, |_, to| to == id));
        for link in links {
            self.delete_a_link(&link.link_type, &link.from, &link.to, Origin::Itself)?;
        }
        let key = (record_type.to_string(), id.to_string());
        self.set_record(key.clone(), None);
        self.touch(Key::Record(key.clone()));
        self.after_write(&Written::RecordDeleted { record })?;
        self.named.push(key);
        Ok(true)
    }

    // ---- links ----------------------------------------------------------------------------------------------

    fn put_a_link(
        &mut self,
        link_type: &str,
        [from_type, from]: [&str; 2],
        [to_type, to]: [&str; 2],
        mut properties: Properties,
        origin: Origin,
    ) -> Result<Option<WriteOutcome>, GraphError> {
        let schema = self.layout.schema();
        let what = format!("{link_type} {from} -> {to}");
        let Some(def) = schema.link_type(link_type) else {
            let unknown = GraphError::LinkTypeNotKnown(link_type.to_string());
            if origin != Origin::FromAFile {
                return Err(unknown);
            }
            self.fault(&what, vec![unknown.to_string()]);
            return Ok(None);
        };
        check_id(from)?;
        check_id(to)?;
        for (record_type, id) in [(from_type, from), (to_type, to)] {
            if self.now.held(record_type, id).is_none() {
                return Err(absent(record_type, id));
            }
        }
        checks::widen(&def.properties, &mut properties);
        let key = (link_type.to_string(), from.to_string(), to.to_string());
        let existing = self.now.held.links.get(&key).cloned();
        let end = |record_type, id| End { record_type, id };
        let report = schema.check_link(
            link_type,
            end(from_type, from),
            end(to_type, to),
            properties,
        );
        // A link already there and written again is never refused for joining a record to itself.
        let to_itself = |r: &Refusal| matches!(*r.kind, RefusalKind::LinksToItself { .. });
        let mut refusals = report.refusals;
        refusals.retain(|r| !(to_itself(r) && existing.is_some()));
        if self.is_import()
            && let Some(at) = refusals.iter().position(to_itself)
        {
            self.report.links_to_themselves.push(what.clone());
            refusals.remove(at);
        }
        if origin == Origin::FromAFile && !refusals.is_empty() {
            self.fault(&what, refusals.iter().map(ToString::to_string).collect());
            if self.import != Some(true) {
                return Ok(None);
            }
        } else if let Some(refusal) = refusals.into_iter().next() {
            return Err(if to_itself(&refusal) {
                GraphError::LinksToItself {
                    link_type: link_type.to_string(),
                    refusal,
                }
            } else {
                GraphError::RefusedBySchema(refusal)
            });
        }
        if self.is_import() {
            for (property, named) in checks::named_ids(&def.properties, &report.properties) {
                if !self.holds(&named) {
                    self.report.names_no_record.push(format!(
                        "{what}: {link_type}.{property} names '{named}', which this design does not hold"
                    ));
                }
            }
        } else if let Some(e) =
            checks::first_naming_nothing(&self.now, link_type, &def.properties, &report.properties)?
        {
            return Err(e);
        }
        if origin != Origin::Itself
            && !self.is_import()
            && let Some(e) = checks::paired_refusal(&self.now, schema, link_type, from, to, false)?
        {
            return Err(e);
        }
        let link = Link {
            link_type: key.0.clone(),
            from: key.1.clone(),
            to: key.2.clone(),
            properties: report.properties,
        };
        if let Some(rules) = self.now.rules.get() {
            let end = |record_type, id| {
                self.now
                    .record_of(record_type, id)
                    .ok_or_else(|| absent(record_type, id))
            };
            let put = LinkPut {
                link: &link,
                from: &end(from_type, from)?,
                to: &end(to_type, to)?,
                facts: &self.facts,
            };
            rules.before_link_put(self, &put, self.is_import())?;
        }
        if existing.as_ref() != Some(&link.properties) {
            self.set_link(key, Some(link.properties.clone()));
        }
        let undeclared = report.undeclared;
        self.undeclared
            .extend(undeclared.iter().map(|p| format!("{link_type}.{p}")));
        let before = existing.map(|properties| Link {
            properties,
            ..link.clone()
        });
        let fields = match origin {
            Origin::Direct | Origin::FromAFile => {
                self.after_write(&Written::LinkPut { link, before })?
            }
            Origin::Itself => Fields::new(),
        };
        Ok(Some(WriteOutcome { undeclared, fields }))
    }

    fn delete_a_link(
        &mut self,
        link_type: &str,
        from: &str,
        to: &str,
        origin: Origin,
    ) -> Result<bool, GraphError> {
        self.layout.link_code(link_type)?;
        check_id(from)?;
        check_id(to)?;
        let key = (link_type.to_string(), from.to_string(), to.to_string());
        let Some(properties) = self.now.held.links.get(&key).cloned() else {
            return Ok(false);
        };
        let link = Link {
            link_type: key.0.clone(),
            from: key.1.clone(),
            to: key.2.clone(),
            properties,
        };
        if origin == Origin::Direct {
            let schema = self.layout.schema();
            if !self.is_import()
                && let Some(e) =
                    checks::paired_refusal(&self.now, schema, link_type, from, to, true)?
            {
                return Err(e);
            }
            if let Some(rules) = self.now.rules.get() {
                rules.before_link_delete(self, &link, self.is_import())?;
            }
        }
        self.set_link(key, None);
        if origin == Origin::Direct {
            self.after_write(&Written::LinkDeleted { link })?;
        }
        Ok(true)
    }
}

impl Writer for StandInBatch {
    fn writer_facts(&self) -> &WriterFacts {
        &self.facts
    }

    fn before_writes(&self) -> &dyn Reader {
        &*self.base
    }

    fn records_named(&self) -> &[(String, String)] {
        &self.named
    }

    fn put_record(
        &mut self,
        record_type: &str,
        id: &str,
        properties: Properties,
        expect: Expect,
    ) -> Result<WriteOutcome, GraphError> {
        self.whole(|b| {
            b.put_a_record(record_type, id, properties, expect, None)
                .map(Option::unwrap_or_default)
        })
    }

    fn change_record(
        &mut self,
        record_type: &str,
        id: &str,
        set: Properties,
        remove: &[String],
    ) -> Result<WriteOutcome, GraphError> {
        self.whole(|b| {
            let def = b
                .layout
                .schema()
                .record_type(record_type)
                .ok_or_else(|| GraphError::RecordTypeNotKnown(record_type.to_string()))?;
            check_id(id)?;
            checks::refuse_stamp_names(record_type, set.keys().chain(remove))?;
            let Some((mut properties, _)) = b.now.held(record_type, id).cloned() else {
                return Err(absent(record_type, id));
            };
            for name in remove {
                if def.properties.get(name).is_some_and(|d| d.required) {
                    return Err(checks::cannot_be_unset(
                        b.layout.schema(),
                        record_type,
                        name,
                    ));
                }
                properties.remove(name);
            }
            properties.extend(set);
            b.put_a_record(record_type, id, properties, Expect::Existing, None)
                .map(Option::unwrap_or_default)
        })
    }

    fn delete_record(&mut self, record_type: &str, id: &str) -> Result<bool, GraphError> {
        self.whole(|b| b.delete_a_record(record_type, id))
    }

    fn mark_answered(&mut self, record_type: &str, id: &str) -> Result<(), GraphError> {
        self.layout.record_code(record_type)?;
        check_id(id)?;
        let Some((properties, mut stamps)) = self.now.held(record_type, id).cloned() else {
            return Err(absent(record_type, id));
        };
        let now = self.design.now();
        stamps.answered = Some(self.a_later_time(&now));
        let key = (record_type.to_string(), id.to_string());
        self.set_record(key, Some((properties, stamps)));
        Ok(())
    }

    fn put_link(
        &mut self,
        link_type: &str,
        from_type: &str,
        from: &str,
        to_type: &str,
        to: &str,
        properties: Properties,
    ) -> Result<WriteOutcome, GraphError> {
        self.whole(|b| {
            let (from, to) = ([from_type, from], [to_type, to]);
            b.put_a_link(link_type, from, to, properties, Origin::Direct)
                .map(Option::unwrap_or_default)
        })
    }

    fn delete_link(&mut self, link_type: &str, from: &str, to: &str) -> Result<bool, GraphError> {
        self.whole(|b| b.delete_a_link(link_type, from, to, Origin::Direct))
    }

    fn mark(&self) -> Mark {
        Mark {
            undo: self.undo.len(),
            touched: self.touched.len(),
            named: self.named.len(),
            undeclared: self.undeclared.len(),
            name: None,
            id: self.id.clone(),
            report: self.report.lens(),
        }
    }

    fn go_back(&mut self, mark: &Mark) {
        while self.undo.len() > mark.undo {
            let contents = Arc::make_mut(&mut self.now.held);
            match self.undo.pop() {
                Some(Undo::Record(key, Some(held))) => drop(contents.records.insert(key, held)),
                Some(Undo::Record(key, None)) => drop(contents.records.remove(&key)),
                Some(Undo::Link(key, Some(held))) => drop(contents.links.insert(key, held)),
                Some(Undo::Link(key, None)) => drop(contents.links.remove(&key)),
                None => break,
            }
        }
        self.touched.truncate(mark.touched);
        self.named.truncate(mark.named);
        self.undeclared.truncate(mark.undeclared);
        self.id.clone_from(&mark.id);
        self.report.truncate(mark.report);
    }
}

impl ImportWriter for StandInBatch {
    fn set_id(&mut self, id: String) -> Result<(), GraphError> {
        self.an_import("setting the design's id")?;
        self.id = Some(id);
        Ok(())
    }

    fn put_imported_record(
        &mut self,
        record_type: &str,
        id: &str,
        properties: Properties,
        times: Option<ImportedTimes>,
    ) -> Result<ImportWrite, GraphError> {
        self.an_import("putting an imported record")?;
        self.whole(|b| {
            b.put_a_record(record_type, id, properties, Expect::Either, Some(times))
                .map(|written| written.map_or(ImportWrite::Faulted, ImportWrite::Written))
        })
    }

    fn put_imported_link(
        &mut self,
        link_type: &str,
        from_type: &str,
        from: &str,
        to_type: &str,
        to: &str,
        properties: Properties,
    ) -> Result<ImportWrite, GraphError> {
        self.an_import("putting an imported link")?;
        self.whole(|b| {
            for (record_type, end) in [(from_type, from), (to_type, to)] {
                if b.now.held(record_type, end).is_none() {
                    b.report.links_skipped.push(format!(
                        "{link_type} {from} -> {to}: '{end}' is in neither the file nor the design"
                    ));
                    return Ok(ImportWrite::Skipped);
                }
            }
            let (from, to) = ([from_type, from], [to_type, to]);
            b.put_a_link(link_type, from, to, properties, Origin::FromAFile)
                .map(|written| written.map_or(ImportWrite::Faulted, ImportWrite::Written))
        })
    }

    fn import_report(&self) -> &ImportReport {
        &self.report
    }
}

/// Every ask is answered by the stand-in reader over what the batch holds now.
impl Reader for StandInBatch {
    fn commit_number(&self) -> CommitNumber {
        self.now.commit_number()
    }

    fn record(&self, record_type: &str, id: &str) -> Result<Option<Record>, GraphError> {
        self.now.record(record_type, id)
    }

    fn record_by_id(&self, id: &str) -> Result<ById, GraphError> {
        self.now.record_by_id(id)
    }

    fn records_of_type(&self, record_type: &str) -> Result<Stream<'_, Record>, GraphError> {
        self.now.records_of_type(record_type)
    }

    fn count_records(&self, record_type: Option<&str>) -> Result<u64, GraphError> {
        self.now.count_records(record_type)
    }

    fn links_out(&self, id: &str, link_type: Option<&str>) -> Result<Stream<'_, Link>, GraphError> {
        self.now.links_out(id, link_type)
    }

    fn links_in(&self, id: &str, link_type: Option<&str>) -> Result<Stream<'_, Link>, GraphError> {
        self.now.links_in(id, link_type)
    }

    fn ends_in(&self, id: &str, link_type: &str, most: usize) -> Result<Ends, GraphError> {
        self.now.ends_in(id, link_type, most)
    }

    fn link(&self, link_type: &str, from: &str, to: &str) -> Result<Option<Link>, GraphError> {
        self.now.link(link_type, from, to)
    }

    fn links_of_type(&self, link_type: &str) -> Result<Stream<'_, Link>, GraphError> {
        self.now.links_of_type(link_type)
    }

    fn records_by_property(
        &self,
        record_type: &str,
        property: &str,
        value: &Value,
    ) -> Result<Stream<'_, Record>, GraphError> {
        self.now.records_by_property(record_type, property, value)
    }

    fn stamps(&self, record_type: &str, id: &str) -> Result<Option<Stamps>, GraphError> {
        self.now.stamps(record_type, id)
    }

    fn content_hash(&self, record_type: &str, id: &str) -> Result<Option<String>, GraphError> {
        self.now.content_hash(record_type, id)
    }

    fn fulltext_properties(&self, record_type: &str) -> Result<&'static [String], GraphError> {
        self.now.fulltext_properties(record_type)
    }

    fn fulltext_mark(&self) -> &'static str {
        self.now.fulltext_mark()
    }

    /// As of the last commit, not of the batch's writes (interface 5, rule 8).
    fn derived(&self, consumer: ConsumerId) -> Option<DerivedState> {
        self.base.derived(consumer)
    }

    fn reading(&self, record_type: &str, id: &str) -> Result<Option<Reading>, GraphError> {
        self.now.reading(record_type, id)
    }

    fn is_stopped(&self) -> bool {
        self.now.is_stopped()
    }

    fn beside(&self) -> Option<&Beside> {
        self.base.beside()
    }
}
