// Draws from reflow2 0.105.0 crates/reflow2-core/src/graph.rs, the storage half: the write path's order (type,
// widening a whole number, the schema check, record-naming properties, then the kind's rules), the link path's order
// (type known first, then both ends, then the rest), deleting a record with its links, and the list of records a write
// named; and from src/twins.rs, keeping a paired link in step on every write. Rewritten for one batch over a view.
//! A write batch: the writes made so far over a view, marks, reading through the batch, commit and discard.

use std::collections::HashSet;
use std::fmt;
use std::sync::{Arc, PoisonError};

use schema::{End, Refusal, RefusalKind, TypeKind};

use crate::changes::{
    Change, ChangeList, Changes, ConsumerFailure, ConsumerId, DerivedState, LISTS_KEPT,
    links_before_their_records, prefixes_covering,
};
use crate::checks::{self, text_of};
use crate::layout::{CODE_LEN, Kind, META_KEY, Space};
use crate::open::{Shared, WriterGuard, lock};
use crate::rules::{Fields, LinkPut, Point, PointKind, RecordPut, Written, passed_up};
use crate::runs::RunMark;
use crate::stamps::{self, ImportedTimes, Stamps};
use crate::view::{
    ById, Ctx, Overlaid, Overlay, ReadCounter, Reader, Reading, Source, StopSignal, Stream, View,
};
use crate::{CommitNumber, Expect, GraphError, Link, Properties, Record, Value, WriterFacts};

/// What a put of a record or link answers: the properties the type does not declare (accepted and kept, never
/// refused), and the fields the "after a write" rules gave for the reply.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WriteOutcome {
    /// The names of the properties the type does not declare, sorted.
    pub undeclared: Vec<String>,
    /// The fields the "after a write" rules gave.
    pub fields: Fields,
}

/// A caught panic's words, as a consumer failure carries them.
fn panicked(payload: &(dyn std::any::Any + Send)) -> String {
    let words = payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "with no message".to_string());
    format!("panicked: {words}")
}

/// What a commit answers.
#[derive(Debug, Clone, PartialEq)]
pub struct Receipt {
    /// The new commit number; the current one when nothing was committed.
    pub commit: CommitNumber,
    /// Whether anything was committed: a batch that wrote nothing commits nothing.
    pub committed: bool,
    /// The commit's list of changes (interface 5).
    pub changes: ChangeList,
    /// The undeclared properties met, as `Type.property`, sorted.
    pub undeclared: Vec<String>,
    /// The in-step consumers that failed to move their state forward. The commit stands.
    pub consumer_failures: Vec<ConsumerFailure>,
}

/// A point in a batch to go back to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    undo: usize,
    touched: usize,
    named: usize,
    undeclared: usize,
    name: Option<String>,
    id: Option<String>,
    report: [usize; 4],
}

/// What an import write did with what it was given.
#[derive(Debug, Clone, PartialEq)]
pub enum ImportWrite {
    /// Written.
    Written(WriteOutcome),
    /// Faulted by the schema, and not written; the fault is in the report.
    Faulted,
    /// A link whose end is in neither the file nor the design, skipped and named in the report (interface 3, rule 7).
    Skipped,
}

/// One record or link the schema faulted in an import, with every fault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportFault {
    /// Which record (`Type id`) or link (`TYPE from -> to`).
    pub what: String,
    /// Every refusal, in reflow2's words.
    pub refusals: Vec<String>,
}

/// What an import batch met that an ordinary batch would refuse (interface 3, rules 6, 7 and 13).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportReport {
    /// Records and links the schema faulted.
    pub faults: Vec<ImportFault>,
    /// Record-naming properties that name no record the design holds, kept.
    pub names_no_record: Vec<String>,
    /// Links from a record to itself where the schema forbids it, kept.
    pub links_to_themselves: Vec<String>,
    /// Links skipped because an end is in neither the file nor the design.
    pub links_skipped: Vec<String>,
}

impl ImportReport {
    fn lens(&self) -> [usize; 4] {
        [
            self.faults.len(),
            self.names_no_record.len(),
            self.links_to_themselves.len(),
            self.links_skipped.len(),
        ]
    }

    fn truncate(&mut self, lens: [usize; 4]) {
        self.faults.truncate(lens[0]);
        self.names_no_record.truncate(lens[1]);
        self.links_to_themselves.truncate(lens[2]);
        self.links_skipped.truncate(lens[3]);
    }
}

/// A record or link a batch wrote, in the order first written.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Touched {
    Record(&'static str, String),
    Link(&'static str, String, String),
}

/// One write's undo step: the batch's entry for a key before the write (`None`: the key was not written).
#[derive(Debug)]
struct Undo {
    slot: (Space, Vec<u8>),
    before: Option<Option<Vec<u8>>>,
}

/// Why a link is being written: by a caller directly, or by `graph` itself, as a paired property's copy or with
/// the record at one of its ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Origin {
    Direct,
    Paired,
    WithRecord,
}

/// Whether a link's ends are yet to be checked, or are known to be held under the types named: an imported link's
/// ends were looked up by `put_imported_link`, and a paired copy's ends are the record being written and the one
/// its property names, found there. `list_faults`: an import lists a schema fault and goes on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ends {
    ToCheck,
    Held { list_faults: bool },
}

/// The one write batch of a design: the writes made so far over a view of the last commit. It reads its own
/// writes; nothing outside it sees them before the commit. Let go of without a commit, it is discarded.
pub struct Batch {
    shared: Arc<Shared>,
    base: View,
    writes: Overlaid,
    facts: WriterFacts,
    /// `Some(keep_faulted)` for an import batch.
    import: Option<bool>,
    undo: Vec<Undo>,
    touched: Vec<Touched>,
    touched_set: HashSet<Touched>,
    named: Vec<(String, String)>,
    undeclared: Vec<String>,
    name: Option<String>,
    id: Option<String>,
    report: ImportReport,
    after_depth: u32,
    /// The newest words or answer time this batch wrote or an import brought, when it wrote or brought one. With
    /// the commit it becomes the design's, in `meta`, when it is later than the one held there.
    newest_time: Option<String>,
    /// The names of the runs this batch was told ran ([`Batch::mark_ran`]), in the order told, each once.
    ran: Vec<String>,
    counter: Option<ReadCounter>,
    stop: Option<StopSignal>,
    _guard: WriterGuard,
}

impl fmt::Debug for Batch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Batch")
            .field("on_commit", &self.base.inner.commit)
            .field("import", &self.import.is_some())
            .field("keys_written", &self.writes.overlay.len())
            .field("facts", &self.facts)
            .finish()
    }
}

fn check_id(id: &str) -> Result<(), GraphError> {
    if id.as_bytes().contains(&0) {
        return Err(GraphError::BadId { id: id.to_string() });
    }
    Ok(())
}

impl Batch {
    pub(crate) fn new(
        shared: Arc<Shared>,
        base: View,
        facts: WriterFacts,
        import: Option<bool>,
        guard: WriterGuard,
    ) -> Batch {
        let writes = Overlaid {
            base: base.inner.store.clone(),
            overlay: Overlay::new(),
        };
        Batch {
            shared,
            base,
            writes,
            facts,
            import,
            undo: Vec::new(),
            touched: Vec::new(),
            touched_set: HashSet::new(),
            named: Vec::new(),
            undeclared: Vec::new(),
            name: None,
            id: None,
            report: ImportReport::default(),
            after_depth: 0,
            newest_time: None,
            ran: Vec::new(),
            counter: None,
            stop: None,
            _guard: guard,
        }
    }

    // ---- what the batch is ----------------------------------------------------------------------------------

    /// The writer's facts the batch was opened with.
    pub fn writer_facts(&self) -> &WriterFacts {
        &self.facts
    }

    /// The view of the commit this batch writes over: what the design held when the batch was opened, without any of
    /// the batch's writes. A write tool that first runs a report on the design as it stands (`acknowledge_gaps`,
    /// `gap_to_prompt`) reads it here, so the report and the write see the same commit (interface 3, section 3).
    pub fn view_before_writes(&self) -> &View {
        &self.base
    }

    /// Whether this is an import batch.
    pub(crate) fn is_import(&self) -> bool {
        self.import.is_some()
    }

    /// Every record a put, change or delete named so far, changed or not, as `(type, id)`, for the writer's credit
    /// (choice G3). A write refused, or undone by going back to a mark, is not named.
    pub fn records_named(&self) -> &[(String, String)] {
        &self.named
    }

    /// What an import batch met that an ordinary batch would refuse.
    pub fn import_report(&self) -> &ImportReport {
        &self.report
    }

    /// Put a read counter around the batch's reads.
    pub fn set_counter(&mut self, counter: ReadCounter) {
        self.counter = Some(counter);
    }

    /// Put a stop signal around the batch's streams, and around the view it writes over: once raised, the next pull
    /// on any stream of either ends with "stopped" (interface 3, section 3). `callpath` puts the call's signal here
    /// before the handler runs (interface 9, rule 7).
    pub fn set_stop(&mut self, stop: StopSignal) {
        self.base = self.base.with_stop(stop.clone());
        self.stop = Some(stop);
    }

    // ---- marks ----------------------------------------------------------------------------------------------

    /// A point to go back to.
    pub fn mark(&self) -> Mark {
        Mark {
            undo: self.undo.len(),
            touched: self.touched.len(),
            named: self.named.len(),
            undeclared: self.undeclared.len(),
            name: self.name.clone(),
            id: self.id.clone(),
            report: self.report.lens(),
        }
    }

    /// Undo every write made since the mark, by playing its undo steps backwards.
    pub fn go_back(&mut self, mark: &Mark) {
        while self.undo.len() > mark.undo {
            let Some(step) = self.undo.pop() else { break };
            match step.before {
                Some(value) => {
                    self.writes.overlay.insert(step.slot, value);
                }
                None => {
                    self.writes.overlay.remove(&step.slot);
                }
            }
        }
        for gone in self.touched.drain(mark.touched.min(self.touched.len())..) {
            self.touched_set.remove(&gone);
        }
        self.named.truncate(mark.named);
        self.undeclared.truncate(mark.undeclared);
        self.name.clone_from(&mark.name);
        self.id.clone_from(&mark.id);
        self.report.truncate(mark.report);
    }

    /// Run one write: on a failure, the batch is as it was before it (detailed design 3, section 5).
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

    // ---- the low level --------------------------------------------------------------------------------------

    fn set(&mut self, space: Space, key: Vec<u8>, value: Option<Vec<u8>>) {
        let slot = (space, key);
        let before = self.writes.overlay.get(&slot).cloned();
        self.undo.push(Undo {
            slot: slot.clone(),
            before,
        });
        self.writes.overlay.insert(slot, value);
    }

    fn touch(&mut self, touched: Touched) {
        if self.touched_set.insert(touched.clone()) {
            self.touched.push(touched);
        }
    }

    /// The batch's own reads, uncounted.
    fn inner(&self) -> Ctx<'_> {
        Ctx {
            src: &self.writes,
            layout: self.shared.layout,
            counter: None,
            stop: None,
            rules: self.shared.rules.get(),
        }
    }

    fn ctx(&self) -> Ctx<'_> {
        Ctx {
            src: &self.writes,
            layout: self.shared.layout,
            counter: self.counter.as_ref(),
            stop: self.stop.as_ref(),
            rules: self.shared.rules.get(),
        }
    }

    fn now(&self) -> String {
        let clock = self
            .shared
            .clock
            .read()
            .unwrap_or_else(PoisonError::into_inner);
        clock()
    }

    /// The newest words or answer time the design holds, this batch's writes counted.
    fn newest_time(&self) -> Option<String> {
        let held = lock(&self.shared.meta).newest_time.clone();
        match (&self.newest_time, held) {
            (Some(here), Some(held)) => Some(here.clone().max(held)),
            (here, held) => here.clone().or(held),
        }
    }

    /// The time for a record's words or its answer, now: the later of the clock and one microsecond past the newest
    /// such time the design holds (`stamps::later_than`). It is then the newest.
    fn a_later_time(&mut self) -> String {
        let now = self.now();
        self.a_later_time_at(&now)
    }

    /// The same, for a write that has read the clock already: `now` is what it read.
    fn a_later_time_at(&mut self, now: &str) -> String {
        let time = stamps::later_than(self.newest_time().as_deref(), now);
        self.newest_time = Some(time.clone());
        time
    }

    /// Hold `time`, which an import brought and which reads as a time, as the newest when it is later.
    fn raise_newest_time(&mut self, time: &str) {
        if stamps::is_stamp_time(time)
            && self
                .newest_time
                .as_deref()
                .is_none_or(|newest| newest < time)
        {
            self.newest_time = Some(time.to_string());
        }
    }

    fn fault(&mut self, what: String, refusals: Vec<String>) {
        self.report
            .faults
            .push(crate::ImportFault { what, refusals });
    }

    // ---- the rules ------------------------------------------------------------------------------------------

    fn before_record_put(&self, put: &RecordPut<'_>) -> Result<(), GraphError> {
        let cell = Arc::clone(&self.shared.rules);
        let Some(rules) = cell.get() else {
            return Ok(());
        };
        for (i, rule) in rules.at(
            PointKind::BeforeRecordPut,
            &put.record.record_type,
            self.is_import(),
        ) {
            rules.ran(i);
            if let Point::BeforeRecordPut(check) = &rule.point {
                check(self, put).map_err(|e| passed_up(rule, e))?;
            }
        }
        Ok(())
    }

    /// Whether any "before a link is put" rule runs on a link of this type in this batch.
    fn any_rule_before_link_put(&self, link_type: &str) -> bool {
        self.shared.rules.get().is_some_and(|rules| {
            rules
                .at(PointKind::BeforeLinkPut, link_type, self.is_import())
                .next()
                .is_some()
        })
    }

    fn before_link_put(&self, put: &LinkPut<'_>) -> Result<(), GraphError> {
        let cell = Arc::clone(&self.shared.rules);
        let Some(rules) = cell.get() else {
            return Ok(());
        };
        for (i, rule) in rules.at(
            PointKind::BeforeLinkPut,
            &put.link.link_type,
            self.is_import(),
        ) {
            rules.ran(i);
            if let Point::BeforeLinkPut(check) = &rule.point {
                check(self, put).map_err(|e| passed_up(rule, e))?;
            }
        }
        Ok(())
    }

    fn before_record_delete(&self, record: &Record) -> Result<(), GraphError> {
        let cell = Arc::clone(&self.shared.rules);
        let Some(rules) = cell.get() else {
            return Ok(());
        };
        for (i, rule) in rules.at(
            PointKind::BeforeRecordDelete,
            &record.record_type,
            self.is_import(),
        ) {
            rules.ran(i);
            if let Point::BeforeRecordDelete(check) = &rule.point {
                check(self, record).map_err(|e| passed_up(rule, e))?;
            }
        }
        Ok(())
    }

    fn before_link_delete(&self, link: &Link) -> Result<(), GraphError> {
        let cell = Arc::clone(&self.shared.rules);
        let Some(rules) = cell.get() else {
            return Ok(());
        };
        for (i, rule) in rules.at(
            PointKind::BeforeLinkDelete,
            &link.link_type,
            self.is_import(),
        ) {
            rules.ran(i);
            if let Point::BeforeLinkDelete(check) = &rule.point {
                check(self, link, &self.facts).map_err(|e| passed_up(rule, e))?;
            }
        }
        Ok(())
    }

    /// The "after a write" rules of what was written, unless this write was itself made by one (interface 4,
    /// rule 5).
    fn after_write(&mut self, written: Written) -> Result<Fields, GraphError> {
        let mut fields = Fields::new();
        if self.after_depth > 0 {
            return Ok(fields);
        }
        let cell = Arc::clone(&self.shared.rules);
        let Some(rules) = cell.get() else {
            return Ok(fields);
        };
        let indexes: Vec<usize> = rules
            .at(PointKind::AfterWrite, written.type_name(), self.is_import())
            .map(|(i, _)| i)
            .collect();
        if indexes.is_empty() {
            return Ok(fields);
        }
        let facts = self.facts.clone();
        self.after_depth += 1;
        let mut failed = None;
        for i in indexes {
            rules.ran(i);
            let rule = rules.rule(i);
            if let Point::AfterWrite(add) = &rule.point {
                match add(self, &written, &facts) {
                    Ok(more) => fields.extend(more),
                    Err(e) => {
                        failed = Some(match e {
                            GraphError::Storage(_)
                            | GraphError::Stopped
                            | GraphError::RuleFailed { .. } => GraphError::RuleFailed {
                                rule: rule.name.clone(),
                                failure: Box::new(e),
                            },
                            refusal => GraphError::AddedWriteRefused {
                                rule: rule.name.clone(),
                                refusal: Box::new(refusal),
                            },
                        });
                        break;
                    }
                }
            }
        }
        self.after_depth -= 1;
        match failed {
            Some(e) => Err(e),
            None => Ok(fields),
        }
    }

    // ---- records --------------------------------------------------------------------------------------------

    /// Put a record: its whole property map, replacing what is stored (defaults filled in). `expect` says whether
    /// it must be new, must exist, or either. Answers the undeclared properties and the "after" rules' fields, or a
    /// refusal; a refused write leaves the batch as it was.
    pub fn put_record(
        &mut self,
        record_type: &str,
        id: &str,
        properties: Properties,
        expect: Expect,
    ) -> Result<WriteOutcome, GraphError> {
        self.whole(|b| {
            b.put_record_inner(record_type, id, properties, expect, None, false)
                .map(|written| written.unwrap_or_default())
        })
    }

    /// Change some properties of a record that exists: set these, remove those. A required property cannot be
    /// removed.
    // The record must exist ("Node not found: T id", reflow2's words for its unset ask): a change never creates one.
    // reflow2's `upsert_node` merged or created; that write is kinds' revise-or-create, a read and a put in one batch
    // (owner's word of 2026-12-08, interface 3 and detailed designs 3 and 6).
    pub fn change_record(
        &mut self,
        record_type: &str,
        id: &str,
        set: Properties,
        remove: &[String],
    ) -> Result<WriteOutcome, GraphError> {
        self.whole(|b| {
            let schema = b.shared.layout.schema();
            let def = schema
                .record_type(record_type)
                .ok_or_else(|| GraphError::RecordTypeNotKnown(record_type.to_string()))?;
            let code = b.shared.layout.record_code(record_type)?;
            check_id(id)?;
            checks::refuse_stamp_names(record_type, set.keys().chain(remove))?;
            let Some((_, mut properties)) = b.inner().raw_record(code, id)? else {
                return Err(GraphError::DoesNotExist {
                    record_type: Some(record_type.to_string()),
                    id: id.to_string(),
                });
            };
            for name in remove {
                if def.properties.get(name).is_some_and(|d| d.required) {
                    return Err(GraphError::RefusedBySchema(Refusal {
                        kind: RefusalKind::MissingRequired,
                        on: TypeKind::Record,
                        type_name: record_type.to_string(),
                        property: Some(name.clone()),
                        reason: format!(
                            "`{name}` is REQUIRED on {record_type} and cannot be unset: a null here would \
                             leave a node the schema cannot read. Omit the field to keep the stored value, \
                             or pass a value."
                        ),
                    }));
                }
                properties.remove(name);
            }
            properties.extend(set);
            b.put_record_inner(record_type, id, properties, Expect::Existing, None, false)
                .map(|written| written.unwrap_or_default())
        })
    }

    /// Put an imported record (import batch only): the times it brings kept and marked imported; every schema
    /// fault listed in the report, and the record kept despite them only when the batch keeps what is faulted; a
    /// record-naming property naming nothing kept and named in the report.
    pub fn put_imported_record(
        &mut self,
        record_type: &str,
        id: &str,
        properties: Properties,
        times: Option<ImportedTimes>,
    ) -> Result<ImportWrite, GraphError> {
        if !self.is_import() {
            return Err(GraphError::WrongBatch {
                ask: "putting an imported record",
            });
        }
        self.whole(|b| {
            b.put_record_inner(
                record_type,
                id,
                properties,
                Expect::Either,
                times.as_ref(),
                true,
            )
            .map(|written| written.map_or(ImportWrite::Faulted, ImportWrite::Written))
        })
    }

    /// Mark a record as having answered, now: its answer time is written, the later of the clock and one
    /// microsecond past the newest words or answer time the design holds, and nothing else of it is touched. It
    /// is written whether or not anything of the record changed, so a kind that records the same outcome twice
    /// still moves the time. No property changes, so the write makes no entry in the commit's list of changes,
    /// names no record for the writer's credit and runs no rule. What an answer is, and which records answer, is
    /// the kind's to say: `graph` knows only that it was asked. The record must exist.
    pub fn mark_answered(&mut self, record_type: &str, id: &str) -> Result<(), GraphError> {
        let code = self.shared.layout.record_code(record_type)?;
        check_id(id)?;
        let Some((mut stamps, properties)) = self.inner().raw_record(code, id)? else {
            return Err(GraphError::DoesNotExist {
                record_type: Some(record_type.to_string()),
                id: id.to_string(),
            });
        };
        stamps.answered = Some(self.a_later_time());
        let key = self.shared.layout.record_key(code, id);
        self.set(
            Space::Records,
            key,
            Some(stamps::encode_record(&stamps, &properties)?),
        );
        Ok(())
    }

    /// Steps 1 to 9 of a record's write (detailed design 3, section 3). `None` when an import listed a fault and
    /// did not write.
    fn put_record_inner(
        &mut self,
        record_type: &str,
        id: &str,
        mut properties: Properties,
        expect: Expect,
        times: Option<&ImportedTimes>,
        list_faults: bool,
    ) -> Result<Option<WriteOutcome>, GraphError> {
        let schema = self.shared.layout.schema();
        let what = format!("{record_type} {id}");
        // 1. The type must be known.
        let Some(def) = schema.record_type(record_type) else {
            let e = GraphError::RecordTypeNotKnown(record_type.to_string());
            if list_faults {
                self.fault(what, vec![e.to_string()]);
                return Ok(None);
            }
            return Err(e);
        };
        let code = self.shared.layout.record_code(record_type)?;
        let name = self.shared.layout.type_name(&code, Kind::Record)?;
        check_id(id)?;
        // 2. A caller's property under a stamp name is refused.
        if let Err(e) = checks::refuse_stamp_names(record_type, properties.keys()) {
            if list_faults {
                self.fault(what, vec![e.to_string()]);
                return Ok(None);
            }
            return Err(e);
        }
        // 3. A whole number given for a number is widened.
        checks::widen(&def.properties, &mut properties);
        let old = self.inner().raw_record(code, id)?;
        match (expect, &old) {
            (Expect::New, Some(_)) => {
                return Err(GraphError::AlreadyExists {
                    record_type: record_type.to_string(),
                    id: id.to_string(),
                });
            }
            (Expect::Existing, None) => {
                return Err(GraphError::DoesNotExist {
                    record_type: Some(record_type.to_string()),
                    id: id.to_string(),
                });
            }
            _ => {}
        }
        // 4. The schema's check: defaults filled in, the first refusal returned (an import lists them all).
        let report = schema.check_record(record_type, properties);
        if !report.refusals.is_empty() {
            if list_faults {
                let refusals = report.refusals.iter().map(ToString::to_string).collect();
                self.fault(what, refusals);
                if self.import != Some(true) {
                    return Ok(None);
                }
            } else if let Some(first) = report.first_refusal() {
                return Err(GraphError::RefusedBySchema(first.clone()));
            }
        }
        let properties = report.properties;
        // 5. A property naming a record must name one this design holds (an import keeps it and names it).
        if self.is_import() {
            for (property, named) in checks::named_ids(&def.properties, &properties) {
                if named.as_bytes().contains(&0) || self.inner().types_of(&named)?.is_empty() {
                    self.report.names_no_record.push(format!(
                        "{record_type}.{property} on '{id}' names '{named}', which this design does not hold"
                    ));
                }
            }
        } else if let Some(e) =
            checks::first_naming_nothing(&self.inner(), record_type, &def.properties, &properties)?
        {
            return Err(e);
        }
        // 6. The "before a record is put" rules.
        let record = Record {
            record_type: record_type.to_string(),
            id: id.to_string(),
            properties,
        };
        let before = old.as_ref().map(|(_, properties)| Record {
            record_type: record_type.to_string(),
            id: id.to_string(),
            properties: properties.clone(),
        });
        self.before_record_put(&RecordPut {
            record: &record,
            before: before.as_ref(),
            facts: &self.facts,
        })?;
        // 7. The write: the value with its stamps, `id_types` on the first write, the index entries that moved.
        self.write_record(
            code,
            name,
            id,
            &record.properties,
            old.as_ref(),
            (times, list_faults),
        )?;
        // 8. The paired links follow their properties.
        self.keep_pairs(name, id, &record.properties, old.as_ref().map(|(_, p)| p))?;
        // 9. The "after a write" rules.
        let fields = self.after_write(Written::RecordPut { record, before })?;
        self.named.push((record_type.to_string(), id.to_string()));
        let undeclared = report.undeclared;
        self.undeclared
            .extend(undeclared.iter().map(|p| format!("{record_type}.{p}")));
        Ok(Some(WriteOutcome { undeclared, fields }))
    }

    /// Write a record's keys. A write that changes no property keeps its stamps and writes nothing. `brought` is the
    /// times a file brings and whether the record is a file's: one an import batch makes that no file states, such as
    /// the snapshot of what the import replaced, is written here and now, and stamped so.
    fn write_record(
        &mut self,
        code: [u8; CODE_LEN],
        name: &'static str,
        id: &str,
        properties: &Properties,
        old: Option<&(Stamps, Properties)>,
        (times, from_a_file): (Option<&ImportedTimes>, bool),
    ) -> Result<(), GraphError> {
        let changed = old.is_none_or(|(_, before)| before != properties);
        let old_stamps = old.map(|(stamps, _)| stamps);
        // The record's words are its type's full-text properties, as `schema` names them: `graph` names none.
        let words_changed = changed
            && old.is_some_and(|(_, before)| {
                self.shared
                    .layout
                    .schema()
                    .fulltext_properties(name)
                    .unwrap_or_default()
                    .iter()
                    .any(|property| before.get(property) != properties.get(property))
            });
        let stamps = if self.is_import() && (from_a_file || old.is_some()) {
            let stamps =
                stamps::stamps_for_import(old_stamps, changed, times, words_changed, &mut || {
                    self.a_later_time()
                });
            // A time a file brought is from another clock: the design's newest is raised to it, so no write
            // here is given an earlier one.
            for time in [&stamps.words, &stamps.answered].into_iter().flatten() {
                self.raise_newest_time(time);
            }
            stamps
        } else {
            // The clock is read once for the write, as it was before the words time: the two older times are
            // the clock's, and the words time is the clock's unless the design holds a newer one.
            let now = self.now();
            let words = (old.is_none() || words_changed).then(|| self.a_later_time_at(&now));
            stamps::stamps_for_write(old_stamps, changed, &now, words)
        };
        if !changed && old_stamps == Some(&stamps) {
            return Ok(());
        }
        let layout = self.shared.layout;
        self.set(
            Space::Records,
            layout.record_key(code, id),
            Some(stamps::encode_record(&stamps, properties)?),
        );
        if old.is_none() {
            self.set(
                Space::IdTypes,
                layout.id_types_key(id, code),
                Some(Vec::new()),
            );
        }
        let indexed = self
            .shared
            .layout
            .schema()
            .indexed_properties(name)
            .unwrap_or_default();
        for property in indexed {
            let before = old.and_then(|(_, p)| p.get(property));
            let after = properties.get(property);
            if before == after {
                continue;
            }
            if let Some(key) = before.and_then(|v| layout.index_key(code, property, v, id)) {
                self.set(Space::Index, key, None);
            }
            if let Some(key) = after.and_then(|v| layout.index_key(code, property, v, id)) {
                self.set(Space::Index, key, Some(Vec::new()));
            }
        }
        self.touch(Touched::Record(name, id.to_string()));
        Ok(())
    }

    /// Keep each paired link of a record in step with its property (interface 3, rule 8): when the property moved,
    /// the link the old value drew goes with it; when the link is missing, it is drawn. A value naming nothing is
    /// left to the record-naming check (and a pair that may outlive its far end).
    fn keep_pairs(
        &mut self,
        record_type: &'static str,
        id: &str,
        properties: &Properties,
        prior: Option<&Properties>,
    ) -> Result<(), GraphError> {
        for pair in checks::pairs_of_record(self.shared.layout.schema(), record_type) {
            let now = text_of(properties, &pair.property).map(str::to_string);
            let before = prior
                .and_then(|p| text_of(p, &pair.property))
                .map(str::to_string);
            if let Some(b) = before.as_deref()
                && now.as_deref() != Some(b)
            {
                let (from, to) = checks::paired_ends(pair.twin.names, id, b);
                self.delete_link_inner(&pair.twin.edge, from, to, Origin::Paired)?;
            }
            let Some(named) = now else { continue };
            if named.as_bytes().contains(&0) {
                continue;
            }
            let (from, to) = checks::paired_ends(pair.twin.names, id, &named);
            let link_code = self.shared.layout.link_code(&pair.twin.edge)?;
            if self.inner().raw_link(link_code, from, to)?.is_some() {
                continue;
            }
            // The named record's type: from the sibling property that holds it, when the pair declares one and a
            // record of that type has the id; otherwise the first type holding the id.
            let hinted = pair
                .twin
                .type_property
                .as_deref()
                .and_then(|tp| text_of(properties, tp))
                .filter(|t| self.shared.layout.schema().record_type(t).is_some());
            let named_type = match hinted {
                Some(t)
                    if self
                        .inner()
                        .raw_record(self.shared.layout.record_code(t)?, &named)?
                        .is_some() =>
                {
                    Some(t.to_string())
                }
                _ => self
                    .inner()
                    .types_of(&named)?
                    .first()
                    .map(|t| t.to_string()),
            };
            let Some(named_type) = named_type else {
                continue;
            };
            let (from_type, to_type) =
                checks::paired_ends(pair.twin.names, record_type, &named_type);
            self.put_link_inner(
                &pair.twin.edge,
                from,
                to,
                Properties::new(),
                Origin::Paired,
                (from_type, to_type),
                Ends::Held { list_faults: false },
            )?;
        }
        Ok(())
    }

    /// Delete a record, with every link out of it and into it. Answers whether it existed.
    pub fn delete_record(&mut self, record_type: &str, id: &str) -> Result<bool, GraphError> {
        self.whole(|b| b.delete_record_inner(record_type, id))
    }

    fn delete_record_inner(&mut self, record_type: &str, id: &str) -> Result<bool, GraphError> {
        let code = self.shared.layout.record_code(record_type)?;
        let name = self.shared.layout.type_name(&code, Kind::Record)?;
        check_id(id)?;
        let Some((_, properties)) = self.inner().raw_record(code, id)? else {
            return Ok(false);
        };
        let record = Record {
            record_type: record_type.to_string(),
            id: id.to_string(),
            properties,
        };
        self.before_record_delete(&record)?;
        // Its links: two prefix scans under its own id, so the cost follows the record's links, not the design.
        let out = self.inner().ends_at(id, true)?;
        let into = self.inner().ends_at(id, false)?;
        for (link_type, to) in out {
            self.delete_link_inner(link_type, id, &to, Origin::WithRecord)?;
        }
        for (link_type, from) in into {
            self.delete_link_inner(link_type, &from, id, Origin::WithRecord)?;
        }
        let layout = self.shared.layout;
        for property in self
            .shared
            .layout
            .schema()
            .indexed_properties(name)
            .unwrap_or_default()
        {
            if let Some(key) = record
                .properties
                .get(property)
                .and_then(|v| layout.index_key(code, property, v, id))
            {
                self.set(Space::Index, key, None);
            }
        }
        self.set(Space::IdTypes, layout.id_types_key(id, code), None);
        self.set(Space::Records, layout.record_key(code, id), None);
        self.touch(Touched::Record(name, id.to_string()));
        self.after_write(Written::RecordDeleted { record })?;
        self.named.push((record_type.to_string(), id.to_string()));
        Ok(true)
    }

    // ---- links ----------------------------------------------------------------------------------------------

    /// Put a link between two records that exist under the types named (read through the batch: a record put
    /// earlier in it counts). Each end is given with its record type, in the order reflow2's core `create_edge`
    /// takes them: `graph` never works out the type of an end a caller names (owner's word of 2026-12-08;
    /// interface 3).
    pub fn put_link(
        &mut self,
        link_type: &str,
        from_type: &str,
        from: &str,
        to_type: &str,
        to: &str,
        properties: Properties,
    ) -> Result<WriteOutcome, GraphError> {
        self.whole(|b| {
            b.put_link_inner(
                link_type,
                from,
                to,
                properties,
                Origin::Direct,
                (from_type, to_type),
                Ends::ToCheck,
            )
            .map(|written| written.unwrap_or_default())
        })
    }

    /// Why putting this link directly would be refused as the copy of a record's property that disagrees with it,
    /// or `None`: read through the batch, writing nothing (interface 3, rule 8). For a caller that names every such
    /// link before it writes any, as reflow2's `create_edges` does (added 2026-12-11). The ends need not exist: the
    /// record whose property rules the link is read where it is held, as reflow2's `twin_edge_refusal` reads it. A
    /// link type the schema does not know is no property's copy, and is left to the write to refuse.
    pub fn paired_link_refusal(
        &self,
        link_type: &str,
        from: &str,
        to: &str,
    ) -> Result<Option<GraphError>, GraphError> {
        check_id(from)?;
        check_id(to)?;
        checks::paired_refusal(&self.inner(), link_type, from, to, false)
    }

    /// Put an imported link (import batch only). Each end is given with its record type, found by `exchange` as
    /// reflow2's import finds it (detailed design 8). A link whose end is not held under that type is skipped and
    /// named; every schema fault is listed; a link to itself and a record-naming property naming nothing are kept
    /// and named.
    pub fn put_imported_link(
        &mut self,
        link_type: &str,
        from_type: &str,
        from: &str,
        to_type: &str,
        to: &str,
        properties: Properties,
    ) -> Result<ImportWrite, GraphError> {
        if !self.is_import() {
            return Err(GraphError::WrongBatch {
                ask: "putting an imported link",
            });
        }
        self.whole(|b| {
            // Each end is looked up once, here, by one key: the end check and the rules need no second look (the
            // import pays every read once per link; see the test of what an imported link reads).
            for (record_type, end) in [(from_type, from), (to_type, to)] {
                let held = !end.as_bytes().contains(&0)
                    && b.shared.layout.schema().record_type(record_type).is_some()
                    && b.holds_end(record_type, end)?;
                if !held {
                    b.report.links_skipped.push(format!(
                        "{link_type} {from} -> {to}: '{end}' is in neither the file nor the design"
                    ));
                    return Ok(ImportWrite::Skipped);
                }
            }
            b.put_link_inner(
                link_type,
                from,
                to,
                properties,
                Origin::Direct,
                (from_type, to_type),
                Ends::Held { list_faults: true },
            )
            .map(|written| written.map_or(ImportWrite::Faulted, ImportWrite::Written))
        })
    }

    /// Whether a record of this type holds this id, read through the batch by one key and no value. A type the
    /// schema does not declare holds none, so a link's end named under it "does not exist", naming the type, as
    /// interface 3 says and reflow2 answers ("Node not found: Gizmo req:a"; captured from reflow2 0.105.0's
    /// `create_edge` and `create_edges` on 2026-12-11).
    fn holds_end(&self, record_type: &str, id: &str) -> Result<bool, GraphError> {
        let code = match self.shared.layout.record_code(record_type) {
            Ok(code) => code,
            Err(GraphError::RecordTypeNotKnown(_)) => return Ok(false),
            Err(e) => return Err(e),
        };
        let inner = self.inner();
        inner
            .src
            .holds(Space::IdTypes, &inner.layout.id_types_key(id, code))
    }

    /// The steps of a link's write (detailed design 3, section 3). `None` when an import listed a fault and did
    /// not write.
    #[allow(clippy::too_many_arguments)]
    fn put_link_inner(
        &mut self,
        link_type: &str,
        from: &str,
        to: &str,
        mut properties: Properties,
        origin: Origin,
        types: (&str, &str),
        ends: Ends,
    ) -> Result<Option<WriteOutcome>, GraphError> {
        let list_faults = matches!(ends, Ends::Held { list_faults: true });
        let schema = self.shared.layout.schema();
        let what = format!("{link_type} {from} -> {to}");
        // The type must be known first: a vocabulary error before an instance error, as reflow2 orders them.
        let Some(def) = schema.link_type(link_type) else {
            let e = GraphError::LinkTypeNotKnown(link_type.to_string());
            if list_faults {
                self.fault(what, vec![e.to_string()]);
                return Ok(None);
            }
            return Err(e);
        };
        let code = self.shared.layout.link_code(link_type)?;
        let name = self.shared.layout.type_name(&code, Kind::Link)?;
        check_id(from)?;
        check_id(to)?;
        // Both ends must exist under the types named, read through the batch; a missing one is refused naming the
        // type it was looked for under, in reflow2's words ("Node not found: T id").
        let (from_type, to_type) = (types.0.to_string(), types.1.to_string());
        if ends == Ends::ToCheck {
            for (record_type, id) in [(&from_type, from), (&to_type, to)] {
                if !self.holds_end(record_type, id)? {
                    return Err(GraphError::DoesNotExist {
                        record_type: Some(record_type.clone()),
                        id: id.to_string(),
                    });
                }
            }
        }
        checks::widen(&def.properties, &mut properties);
        let existing = self.inner().raw_link(code, from, to)?;
        // The schema's check with both end types. A link already stored and written again is never refused for
        // joining a record to itself (reflow2 treats it as an update).
        let report = schema.check_link(
            link_type,
            End {
                record_type: &from_type,
                id: from,
            },
            End {
                record_type: &to_type,
                id: to,
            },
            properties,
        );
        let mut refusals: Vec<&Refusal> = report
            .refusals
            .iter()
            .filter(|r| !(r.kind == RefusalKind::LinksToItself && existing.is_some()))
            .collect();
        if self.is_import()
            && let Some(at) = refusals
                .iter()
                .position(|r| r.kind == RefusalKind::LinksToItself)
        {
            // An import keeps a link to itself and names it (interface 3, rule 13).
            self.report.links_to_themselves.push(what.clone());
            refusals.remove(at);
        }
        if !refusals.is_empty() {
            if list_faults {
                let listed = refusals.iter().map(ToString::to_string).collect();
                self.fault(what.clone(), listed);
                if self.import != Some(true) {
                    return Ok(None);
                }
            } else {
                let first = refusals[0].clone();
                return Err(if first.kind == RefusalKind::LinksToItself {
                    GraphError::LinksToItself {
                        link_type: link_type.to_string(),
                        refusal: first,
                    }
                } else {
                    GraphError::RefusedBySchema(first)
                });
            }
        }
        let properties = report.properties;
        // A property naming a record must name one the design holds (an import keeps it and names it).
        if self.is_import() {
            for (property, named) in checks::named_ids(&def.properties, &properties) {
                if named.as_bytes().contains(&0) || self.inner().types_of(&named)?.is_empty() {
                    self.report.names_no_record.push(format!(
                        "{what}: {link_type}.{property} names '{named}', which this design does not hold"
                    ));
                }
            }
        } else if let Some(e) =
            checks::first_naming_nothing(&self.inner(), link_type, &def.properties, &properties)?
        {
            return Err(e);
        }
        // A link that is a property's copy is not written directly (interface 3, rule 8).
        if origin == Origin::Direct
            && !self.is_import()
            && let Some(e) = checks::paired_refusal(&self.inner(), link_type, from, to, false)?
        {
            return Err(e);
        }
        // The "before a link is put" rules, with both end records, read only when a rule will be handed them: both
        // ends are known to exist by now (`holds_end`), and an import pays this once for every link.
        let link = Link {
            link_type: link_type.to_string(),
            from: from.to_string(),
            to: to.to_string(),
            properties,
        };
        if self.any_rule_before_link_put(link_type) {
            let from_record = self.end_record(&from_type, from)?;
            let to_record = self.end_record(&to_type, to)?;
            self.before_link_put(&LinkPut {
                link: &link,
                from: &from_record,
                to: &to_record,
                facts: &self.facts,
            })?;
        }
        // The three keys; a link written again unchanged writes nothing.
        if existing.as_ref() != Some(&link.properties) {
            let layout = self.shared.layout;
            self.set(
                Space::Links,
                layout.link_key(code, from, to),
                Some(stamps::encode_properties(&link.properties)?),
            );
            self.set(
                Space::LinksOut,
                layout.end_key(from, code, to),
                Some(Vec::new()),
            );
            self.set(
                Space::LinksIn,
                layout.end_key(to, code, from),
                Some(Vec::new()),
            );
            self.touch(Touched::Link(name, from.to_string(), to.to_string()));
        }
        let undeclared = report.undeclared;
        self.undeclared
            .extend(undeclared.iter().map(|p| format!("{link_type}.{p}")));
        let before = existing.map(|properties| Link {
            properties,
            ..link.clone()
        });
        let fields = if origin == Origin::Direct {
            self.after_write(Written::LinkPut { link, before })?
        } else {
            Fields::new()
        };
        Ok(Some(WriteOutcome { undeclared, fields }))
    }

    fn end_record(&self, record_type: &str, id: &str) -> Result<Record, GraphError> {
        let code = self.shared.layout.record_code(record_type)?;
        match self.inner().raw_record(code, id)? {
            Some((_, properties)) => Ok(Record {
                record_type: record_type.to_string(),
                id: id.to_string(),
                properties,
            }),
            None => Err(GraphError::DoesNotExist {
                record_type: Some(record_type.to_string()),
                id: id.to_string(),
            }),
        }
    }

    /// Delete a link. Answers whether it existed ("absent" is `false`).
    pub fn delete_link(
        &mut self,
        link_type: &str,
        from: &str,
        to: &str,
    ) -> Result<bool, GraphError> {
        self.whole(|b| b.delete_link_inner(link_type, from, to, Origin::Direct))
    }

    fn delete_link_inner(
        &mut self,
        link_type: &str,
        from: &str,
        to: &str,
        origin: Origin,
    ) -> Result<bool, GraphError> {
        let code = self.shared.layout.link_code(link_type)?;
        let name = self.shared.layout.type_name(&code, Kind::Link)?;
        check_id(from)?;
        check_id(to)?;
        let Some(properties) = self.inner().raw_link(code, from, to)? else {
            return Ok(false);
        };
        if origin == Origin::Direct
            && !self.is_import()
            && let Some(e) = checks::paired_refusal(&self.inner(), link_type, from, to, true)?
        {
            return Err(e);
        }
        let link = Link {
            link_type: link_type.to_string(),
            from: from.to_string(),
            to: to.to_string(),
            properties,
        };
        // A link deleted with the record at one of its ends is guarded by that record's own "before a record is
        // deleted" rules, as reflow2 guards it (owner's word of 2026-12-11).
        if origin == Origin::Direct {
            self.before_link_delete(&link)?;
        }
        let layout = self.shared.layout;
        self.set(Space::Links, layout.link_key(code, from, to), None);
        self.set(Space::LinksOut, layout.end_key(from, code, to), None);
        self.set(Space::LinksIn, layout.end_key(to, code, from), None);
        self.touch(Touched::Link(name, from.to_string(), to.to_string()));
        if origin == Origin::Direct {
            self.after_write(Written::LinkDeleted { link })?;
        }
        Ok(true)
    }

    // ---- the design's name ----------------------------------------------------------------------------------

    /// Set the design's name: written into `meta` with the commit, beside its id (detailed design 11, choice L6).
    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = Some(name.into());
    }

    /// Set the design's id (import batch only): an empty design takes the id of the file it imports, written into
    /// `meta` with the commit, so a batch that is let go of leaves the id as it was (detailed design 8, section 3,
    /// step 2).
    pub fn set_id(&mut self, id: impl Into<String>) -> Result<(), GraphError> {
        if !self.is_import() {
            return Err(GraphError::WrongBatch {
                ask: "setting the design's id",
            });
        }
        self.id = Some(id.into());
        Ok(())
    }

    // ---- a run marked ---------------------------------------------------------------------------------------

    /// Say that the run of this name ran in this batch (2026-12-18; interface 3, section 3 and rule 14). The commit
    /// writes, in `meta`, the commit's number beside the name and the count of records of each type made as it
    /// stands after the commit, in place of the run's last mark. A batch told this commits even when it writes
    /// nothing else, so a run that found nothing to record is marked too: its commit's list of changes is empty.
    /// Going back to a mark of the batch does not take it back; a batch discarded writes nothing.
    pub fn mark_ran(&mut self, name: &str) {
        if !self.ran.iter().any(|n| n == name) {
            self.ran.push(name.to_string());
        }
    }

    // ---- commit and discard ---------------------------------------------------------------------------------

    /// Nothing is written; the writer lock is let go. Letting the batch go does the same.
    pub fn discard(self) {}

    /// Commit the batch whole: its writes and its list of changes in one `store` commit; then each in-step
    /// consumer moves its state forward, the new view becomes the current one in one swap, the writer lock is let
    /// go, and each follow-behind consumer's bell is rung (detailed design 3, section 3, "Commit").
    pub fn commit(self) -> Result<Receipt, GraphError> {
        let Batch {
            shared,
            base,
            mut writes,
            touched,
            undeclared,
            name,
            id,
            newest_time,
            import,
            ran,
            _guard: guard,
            ..
        } = self;
        let layout = shared.layout;
        let before = base.inner.commit;
        let mut undeclared = undeclared;
        undeclared.sort();
        undeclared.dedup();

        // The list of changes, from what the batch wrote against the view it was opened on.
        let entries = list_entries(&touched, &writes, layout)?;

        // Only the writes that change a key are sent. The writes are in key-space order, and each space's keys are
        // read from the base at once.
        let mut sent = Vec::new();
        let mut written = std::mem::take(&mut writes.overlay).into_iter().peekable();
        while let Some(((space, key), value)) = written.next() {
            let mut run = vec![(key, value)];
            while let Some(((_, key), value)) = written.next_if(|((next, _), _)| *next == space) {
                run.push((key, value));
            }
            let keys: Vec<Vec<u8>> = run.iter().map(|(key, _)| key.clone()).collect();
            let held = writes.base.fetch_many(space, &keys)?;
            for ((key, value), held) in run.into_iter().zip(held) {
                if value != held {
                    sent.push((space, key, value));
                }
            }
        }
        let mut meta = lock(&shared.meta).clone();
        let renamed = name.filter(|n| *n != meta.name);
        let re_id = id.filter(|i| *i != meta.id);
        if sent.is_empty() && renamed.is_none() && re_id.is_none() && ran.is_empty() {
            return Ok(Receipt {
                commit: before,
                committed: false,
                changes: ChangeList {
                    before,
                    after: before,
                    entries: Vec::new(),
                },
                undeclared,
                consumer_failures: Vec::new(),
            });
        }

        let after = CommitNumber::new(before.get() + 1);
        let list = ChangeList {
            before,
            after,
            entries,
        };
        let mut batch = store::Batch::new();
        for (space, key, value) in sent {
            match value {
                Some(value) => batch.put(space.name(), key, value),
                None => batch.delete(space.name(), key),
            };
        }
        let mut meta_changed = false;
        if let Some(name) = renamed {
            meta.name = name;
            meta_changed = true;
        }
        if let Some(id) = re_id {
            meta.id = id;
            meta_changed = true;
        }
        // The newest words or answer time the design holds is kept with the commit that wrote or brought it, so
        // the next write, in this run of the program or another, is given a later one.
        if let Some(newest) = newest_time
            && meta
                .newest_time
                .as_deref()
                .is_none_or(|held| held < newest.as_str())
        {
            meta.newest_time = Some(newest);
            meta_changed = true;
        }
        // The records each type's commits made, from this commit's list, and the runs: an import's commit clears
        // every mark, since what was run on the design was not run on what it brought; then each run this batch
        // was told of is marked at this commit, with the count as it stands after it.
        for change in &list.entries {
            if let Change::RecordCreated { record_type, .. } = change {
                *meta.made.entry(record_type.clone()).or_insert(0) += 1;
                meta_changed = true;
            }
        }
        if import.is_some() && !meta.runs.is_empty() {
            meta.runs.clear();
            meta_changed = true;
        }
        for name in ran {
            let mark = RunMark {
                commit: after.get(),
                made: meta.made.clone(),
            };
            meta.runs.insert(name, mark);
            meta_changed = true;
        }
        for (follower, through) in lock(&shared.confirmed).iter() {
            let held = meta.followers.entry(follower.clone()).or_insert(0);
            if *held < *through {
                *held = *through;
                meta_changed = true;
            }
        }
        // A list is written only when a follower is known (registered now, or confirmed in `meta` before), and a
        // confirmation is written into `meta` with the next commit rather than a commit of its own (interface 5,
        // rule 6).
        let followers = shared.known_followers(&meta);
        if !followers.is_empty() {
            batch.put(
                Space::Changes.name(),
                layout.change_key(after.get()),
                Changes::handed_on(&list).encode()?,
            );
            // Keep the lists not yet confirmed by every known follower, and at most `LISTS_KEPT` of them (G7).
            let confirmed = followers
                .iter()
                .map(|f| meta.followers.get(f).copied().unwrap_or(0))
                .min()
                .unwrap_or(0);
            let low = confirmed.max(after.get().saturating_sub(LISTS_KEPT));
            if low > meta.lists_kept_after {
                for prefix in prefixes_covering(meta.lists_kept_after + 1, low) {
                    batch.delete_prefix(Space::Changes.name(), prefix);
                }
                meta.lists_kept_after = low;
                meta_changed = true;
            }
        }
        if meta_changed {
            batch.put(Space::Meta.name(), META_KEY, meta.encode()?);
        }
        let number = CommitNumber::from(shared.store.commit(batch).map_err(GraphError::storage)?);
        // The list is stored under `before + 1` before `store` answers the number: `store` numbers each commit one
        // more than the last (its choice C2) and `graph`, holding the one writer lock, is its only committer
        // (detailed design 3, "Lists of changes kept, and replayed"). A store that numbered otherwise would leave
        // the list under the wrong number.
        debug_assert_eq!(
            number, after,
            "the store numbers each commit one more than the last"
        );
        if meta_changed {
            *lock(&shared.meta) = meta;
        }

        // The view after, with each in-step consumer's state moved forward.
        let after_view = shared.fresh_view()?;
        let mut consumer_failures = Vec::new();
        if let Some(sealed) = shared.sealed.get() {
            let handed = Changes::handed_on(&list);
            for (i, consumer) in sealed.in_step.iter().enumerate() {
                let Some(state) = base.inner.slots.get(i).and_then(|slot| slot.get()) else {
                    continue;
                };
                // A consumer that panics is a consumer that failed (owner's word, 2026-12-06): the commit is on
                // disk, so the panic is caught here, reported, and its state dropped (interface 5, rule 2).
                let moved = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    consumer.move_forward(&handed, &base, &after_view, state)
                }))
                .unwrap_or_else(|payload| Err(panicked(payload.as_ref())));
                match moved {
                    Ok(state) => {
                        let _ = after_view.attach_derived(ConsumerId(i), state);
                    }
                    Err(failure) => consumer_failures.push(ConsumerFailure {
                        consumer: consumer.name().to_string(),
                        failure,
                    }),
                }
            }
        }
        *lock(&shared.current) = after_view;
        drop(guard);
        if let Some(sealed) = shared.sealed.get() {
            for bell in &sealed.bells {
                bell(number);
            }
        }
        Ok(Receipt {
            commit: number,
            committed: true,
            changes: list,
            undeclared,
            consumer_failures,
        })
    }
}

/// The entries of a list of changes: one per record or link the batch wrote, in the order first written, those
/// that changed nothing left out, each deleted record after its deleted links.
fn list_entries(
    touched: &[Touched],
    writes: &Overlaid,
    layout: crate::layout::Layout,
) -> Result<Vec<Change>, GraphError> {
    let mut entries = Vec::new();
    for item in touched {
        match item {
            Touched::Record(record_type, id) => {
                let key = layout.record_key(layout.record_code(record_type)?, id);
                let Some(now) = writes.overlay.get(&(Space::Records, key.clone())) else {
                    continue;
                };
                let was = writes.base.fetch(Space::Records, &key)?;
                let entry = match (was, now) {
                    (None, Some(_)) => Some(Change::RecordCreated {
                        record_type: record_type.to_string(),
                        id: id.clone(),
                    }),
                    (Some(_), None) => Some(Change::RecordDeleted {
                        record_type: record_type.to_string(),
                        id: id.clone(),
                    }),
                    (Some(was), Some(now)) => {
                        let (_, before) = stamps::decode_record(&was)?;
                        let (_, after) = stamps::decode_record(now)?;
                        let properties = changed_names(&before, &after);
                        (!properties.is_empty()).then(|| Change::RecordChanged {
                            record_type: record_type.to_string(),
                            id: id.clone(),
                            properties,
                        })
                    }
                    (None, None) => None,
                };
                entries.extend(entry);
            }
            Touched::Link(link_type, from, to) => {
                let key = layout.link_key(layout.link_code(link_type)?, from, to);
                let Some(now) = writes.overlay.get(&(Space::Links, key.clone())) else {
                    continue;
                };
                let was = writes.base.fetch(Space::Links, &key)?;
                let (link_type, from, to) = (link_type.to_string(), from.clone(), to.clone());
                let entry = match (was, now) {
                    (None, Some(_)) => Some(Change::LinkCreated {
                        link_type,
                        from,
                        to,
                    }),
                    (Some(_), None) => Some(Change::LinkDeleted {
                        link_type,
                        from,
                        to,
                    }),
                    (Some(was), Some(now)) => (stamps::decode_properties(&was)?
                        != stamps::decode_properties(now)?)
                    .then_some(Change::LinkChanged {
                        link_type,
                        from,
                        to,
                    }),
                    (None, None) => None,
                };
                entries.extend(entry);
            }
        }
    }
    Ok(links_before_their_records(entries))
}

/// The names of the properties whose values differ between two maps, sorted.
fn changed_names(before: &Properties, after: &Properties) -> Vec<String> {
    let mut names: Vec<String> = before
        .iter()
        .filter(|(k, v)| after.get(*k) != Some(*v))
        .map(|(k, _)| k.clone())
        .chain(after.keys().filter(|k| !before.contains_key(*k)).cloned())
        .collect();
    names.sort();
    names
}

impl Reader for Batch {
    fn commit_number(&self) -> CommitNumber {
        self.base.inner.commit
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
        self.shared.layout.schema().fulltext_mark()
    }

    /// As of the last commit, not of the batch's writes (interface 5, rule 8).
    fn derived(&self, consumer: ConsumerId) -> Option<DerivedState> {
        self.base.derived(consumer)
    }

    fn reading(&self, record_type: &str, id: &str) -> Result<Option<Reading>, GraphError> {
        self.ctx().reading(self, record_type, id)
    }

    fn is_stopped(&self) -> bool {
        self.stop.as_ref().is_some_and(StopSignal::is_raised)
    }
}
