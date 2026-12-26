//! The write asks a kind makes of a batch, as a trait beside [`Reader`], and what takes a kind's rules: what a module
//! above `graph` writes through, so that a stand-in can stand where the open design and its one write batch do
//! (the owner's word of 2026-12-23).
//!
//! [`Batch`] answers [`Writer`] by its own function of the same name, and [`ImportWriter`], the asks `exchange` alone
//! makes, the same way; and [`Design`] answers [`RunsRules`]; with the
//! `stand-in` feature `stand_in::StandInBatch` and `stand_in::StandInDesign` do. Opening a batch, committing it and
//! letting it go are not asks of a kind: they are its opener's, and stand in neither trait.

use crate::batch::{ImportReport, ImportWrite, Mark, WriteOutcome};
use crate::rules::Rule;
use crate::{Batch, Design, Expect, GraphError, ImportedTimes, Properties, Reader, WriterFacts};

/// The write asks a module above `graph` makes of the batch it is handed (interface 3, section 3). It reads its own
/// writes, through [`Reader`]. A module takes it as `&mut dyn Writer`, or `&dyn Writer` where it only reads, and a rule
/// is handed one: rules are kept as a list of functions, and no such function can be generic.
pub trait Writer: Reader {
    /// The writer's facts the batch was opened with.
    fn writer_facts(&self) -> &WriterFacts;

    /// What the design held when the batch was opened, without any of the batch's writes.
    fn before_writes(&self) -> &dyn Reader;

    /// Every record a put, change or delete named so far, changed or not, as `(type, id)`.
    fn records_named(&self) -> &[(String, String)];

    /// Put a record: its whole property map, replacing what is stored (defaults filled in).
    fn put_record(
        &mut self,
        record_type: &str,
        id: &str,
        properties: Properties,
        expect: Expect,
    ) -> Result<WriteOutcome, GraphError>;

    /// Change some properties of a record that exists: set these, remove those.
    fn change_record(
        &mut self,
        record_type: &str,
        id: &str,
        set: Properties,
        remove: &[String],
    ) -> Result<WriteOutcome, GraphError>;

    /// Delete a record, with every link at it. Answers whether it existed.
    fn delete_record(&mut self, record_type: &str, id: &str) -> Result<bool, GraphError>;

    /// Mark a record as having answered, now.
    fn mark_answered(&mut self, record_type: &str, id: &str) -> Result<(), GraphError>;

    /// Put a link between two records that exist under the types named.
    fn put_link(
        &mut self,
        link_type: &str,
        from_type: &str,
        from: &str,
        to_type: &str,
        to: &str,
        properties: Properties,
    ) -> Result<WriteOutcome, GraphError>;

    /// Delete a link. Answers whether it existed.
    fn delete_link(&mut self, link_type: &str, from: &str, to: &str) -> Result<bool, GraphError>;

    /// A point to go back to.
    fn mark(&self) -> Mark;

    /// Undo every write made since the mark.
    fn go_back(&mut self, mark: &Mark);
}

/// The further asks `exchange` makes of the one batch it reads a whole document into (interface 3, rules 6, 7 and 13;
/// the owner's word of 2026-12-23). An import batch answers them, the open design's or its stand-in's; one opened for
/// an ordinary write refuses each that writes with [`GraphError::WrongBatch`]. Opening the batch is no ask of it:
/// `exchange` alone opens one.
pub trait ImportWriter: Writer {
    /// Set the design's id, written with the commit: an empty design takes the id of the file it imports.
    fn set_id(&mut self, id: String) -> Result<(), GraphError>;

    /// Put a record a file states, with the times it brings. What the schema faults is listed in the report.
    fn put_imported_record(
        &mut self,
        record_type: &str,
        id: &str,
        properties: Properties,
        times: Option<ImportedTimes>,
    ) -> Result<ImportWrite, GraphError>;

    /// Put a link a file states, each end with its record type. One whose end is not held is skipped and named.
    fn put_imported_link(
        &mut self,
        link_type: &str,
        from_type: &str,
        from: &str,
        to_type: &str,
        to: &str,
        properties: Properties,
    ) -> Result<ImportWrite, GraphError>;

    /// What the batch met that an ordinary batch would refuse.
    fn import_report(&self) -> &ImportReport;
}

/// What takes a kind's rules while a design is put together, and runs them from then on (interface 4): the open design,
/// or in a test its stand-in.
pub trait RunsRules {
    /// Register a kind's rule. Refused once the first view or batch was asked for.
    fn register_rule(&self, rule: Rule) -> Result<(), GraphError>;
}

impl RunsRules for Design {
    fn register_rule(&self, rule: Rule) -> Result<(), GraphError> {
        Design::register_rule(self, rule)
    }
}

impl Writer for Batch {
    fn writer_facts(&self) -> &WriterFacts {
        Batch::writer_facts(self)
    }

    fn before_writes(&self) -> &dyn Reader {
        self.view_before_writes()
    }

    fn records_named(&self) -> &[(String, String)] {
        Batch::records_named(self)
    }

    fn put_record(
        &mut self,
        record_type: &str,
        id: &str,
        properties: Properties,
        expect: Expect,
    ) -> Result<WriteOutcome, GraphError> {
        Batch::put_record(self, record_type, id, properties, expect)
    }

    fn change_record(
        &mut self,
        record_type: &str,
        id: &str,
        set: Properties,
        remove: &[String],
    ) -> Result<WriteOutcome, GraphError> {
        Batch::change_record(self, record_type, id, set, remove)
    }

    fn delete_record(&mut self, record_type: &str, id: &str) -> Result<bool, GraphError> {
        Batch::delete_record(self, record_type, id)
    }

    fn mark_answered(&mut self, record_type: &str, id: &str) -> Result<(), GraphError> {
        Batch::mark_answered(self, record_type, id)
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
        Batch::put_link(self, link_type, from_type, from, to_type, to, properties)
    }

    fn delete_link(&mut self, link_type: &str, from: &str, to: &str) -> Result<bool, GraphError> {
        Batch::delete_link(self, link_type, from, to)
    }

    fn mark(&self) -> Mark {
        Batch::mark(self)
    }

    fn go_back(&mut self, mark: &Mark) {
        Batch::go_back(self, mark);
    }
}

impl ImportWriter for Batch {
    fn set_id(&mut self, id: String) -> Result<(), GraphError> {
        Batch::set_id(self, id)
    }

    fn put_imported_record(
        &mut self,
        record_type: &str,
        id: &str,
        properties: Properties,
        times: Option<ImportedTimes>,
    ) -> Result<ImportWrite, GraphError> {
        Batch::put_imported_record(self, record_type, id, properties, times)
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
        Batch::put_imported_link(self, link_type, from_type, from, to_type, to, properties)
    }

    fn import_report(&self) -> &ImportReport {
        Batch::import_report(self)
    }
}
