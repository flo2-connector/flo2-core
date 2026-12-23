//! Where a kind registers its rules, and the points of a write or a read at which `graph` runs them (interface 4).
//!
//! `graph` holds no rule about any one kind of record. A unit of `kinds` registers its rules once, while the design
//! is put together; the set is sealed before the first batch and never changes after (interface 4, rule 1).
//!
//! | Point | When | A rule is handed | It may |
//! |---|---|---|---|
//! | before a record is put | an ordinary write of a record | the batch, to read; the record as it would be stored and as it is stored now; the writer's facts | refuse |
//! | before a link is put | an ordinary write of a link | the batch, to read; the link; both end records; the writer's facts | refuse |
//! | before a record is deleted | an ordinary delete of a record | the batch, to read; the record | refuse |
//! | before a link is deleted | an ordinary delete of a link, not one deleted with its record (those are the record's rules' to guard) | the batch, to read; the link; the writer's facts | refuse |
//! | after a write | any of the four, once made in the batch | the batch, to read and write; what was written; the writer's facts | add writes; give fields for the reply |
//! | when a record is read in full | a handler asks for a record's reading | a reader; the record | give fields for the reply |
//!
//! A refusal is a [`GraphError::RefusedByRule`], passed up unchanged. Any other failure a rule meets (storage,
//! stopped) is passed up as [`GraphError::RuleFailed`], naming the rule.

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::{GraphError, Link, Reader, Record, Value, Writer, WriterFacts};

/// Named fields a rule adds to a reply, in the order the rules gave them.
pub type Fields = Vec<(String, Value)>;

/// What a "before a record is put" rule is handed.
#[derive(Debug, Clone, Copy)]
pub struct RecordPut<'a> {
    /// The record as it would be stored: defaults filled in, whole numbers widened.
    pub record: &'a Record,
    /// The record as it is stored now, read through the batch; `None` for a new record.
    pub before: Option<&'a Record>,
    /// The writer's facts.
    pub facts: &'a WriterFacts,
}

/// What a "before a link is put" rule is handed.
#[derive(Debug, Clone, Copy)]
pub struct LinkPut<'a> {
    /// The link as it would be stored.
    pub link: &'a Link,
    /// The record at its start.
    pub from: &'a Record,
    /// The record at its end.
    pub to: &'a Record,
    /// The writer's facts.
    pub facts: &'a WriterFacts,
}

/// What was written, as an "after a write" rule is handed it.
#[derive(Debug, Clone, PartialEq)]
pub enum Written {
    /// A record put or changed: as stored now, and as it was before (`None` for a new record).
    RecordPut {
        record: Record,
        before: Option<Record>,
    },
    /// A link put: as stored now, and as it was before.
    LinkPut { link: Link, before: Option<Link> },
    /// A record deleted, with its links.
    RecordDeleted { record: Record },
    /// A link deleted.
    LinkDeleted { link: Link },
}

impl Written {
    /// The type of the record or link written.
    pub fn type_name(&self) -> &str {
        match self {
            Written::RecordPut { record, .. } | Written::RecordDeleted { record } => {
                &record.record_type
            }
            Written::LinkPut { link, .. } | Written::LinkDeleted { link } => &link.link_type,
        }
    }
}

type BeforeRecordPutFn =
    dyn Fn(&dyn Writer, &RecordPut<'_>) -> Result<(), GraphError> + Send + Sync;
type BeforeLinkPutFn = dyn Fn(&dyn Writer, &LinkPut<'_>) -> Result<(), GraphError> + Send + Sync;
type BeforeRecordDeleteFn = dyn Fn(&dyn Writer, &Record) -> Result<(), GraphError> + Send + Sync;
type BeforeLinkDeleteFn =
    dyn Fn(&dyn Writer, &Link, &WriterFacts) -> Result<(), GraphError> + Send + Sync;
type AfterWriteFn =
    dyn Fn(&mut dyn Writer, &Written, &WriterFacts) -> Result<Fields, GraphError> + Send + Sync;
type ReadFn = dyn Fn(&dyn Reader, &Record) -> Result<Fields, GraphError> + Send + Sync;

/// The type a rule is registered for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope {
    /// One record type or link type, by name.
    Type(String),
    /// Every type. Has to be said on purpose (interface 4, section 3).
    EveryType,
}

impl Scope {
    /// One type, by name.
    pub fn of(type_name: impl Into<String>) -> Scope {
        Scope::Type(type_name.into())
    }

    fn covers(&self, type_name: &str) -> bool {
        match self {
            Scope::Type(t) => t == type_name,
            Scope::EveryType => true,
        }
    }
}

/// The point at which a rule runs, with the rule.
pub(crate) enum Point {
    BeforeRecordPut(Box<BeforeRecordPutFn>),
    BeforeLinkPut(Box<BeforeLinkPutFn>),
    BeforeRecordDelete(Box<BeforeRecordDeleteFn>),
    BeforeLinkDelete(Box<BeforeLinkDeleteFn>),
    AfterWrite(Box<AfterWriteFn>),
    Read(Box<ReadFn>),
}

impl Point {
    fn name(&self) -> &'static str {
        match self {
            Point::BeforeRecordPut(_) => "before a record is put",
            Point::BeforeLinkPut(_) => "before a link is put",
            Point::BeforeRecordDelete(_) => "before a record is deleted",
            Point::BeforeLinkDelete(_) => "before a link is deleted",
            Point::AfterWrite(_) => "after a write",
            Point::Read(_) => "when a record is read in full",
        }
    }
}

/// One rule of a kind: its name, the type it is for, whether it runs on an import too, and the point it runs at.
pub struct Rule {
    pub(crate) name: String,
    pub(crate) scope: Scope,
    pub(crate) on_import: bool,
    pub(crate) point: Point,
}

impl fmt::Debug for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Rule")
            .field("name", &self.name)
            .field("scope", &self.scope)
            .field("on_import", &self.on_import)
            .field("point", &self.point.name())
            .finish()
    }
}

impl Rule {
    fn new(name: impl Into<String>, scope: Scope, point: Point) -> Rule {
        Rule {
            name: name.into(),
            scope,
            on_import: false,
            point,
        }
    }

    /// A rule run before a record of this scope is put or changed in an ordinary batch. It reads and does not
    /// write; an `Err(GraphError::RefusedByRule)` refuses the write.
    pub fn before_record_put(
        name: impl Into<String>,
        scope: Scope,
        rule: impl Fn(&dyn Writer, &RecordPut<'_>) -> Result<(), GraphError> + Send + Sync + 'static,
    ) -> Rule {
        Rule::new(name, scope, Point::BeforeRecordPut(Box::new(rule)))
    }

    /// A rule run before a link of this scope is put in an ordinary batch.
    pub fn before_link_put(
        name: impl Into<String>,
        scope: Scope,
        rule: impl Fn(&dyn Writer, &LinkPut<'_>) -> Result<(), GraphError> + Send + Sync + 'static,
    ) -> Rule {
        Rule::new(name, scope, Point::BeforeLinkPut(Box::new(rule)))
    }

    /// A rule run before a record of this scope is deleted in an ordinary batch.
    pub fn before_record_delete(
        name: impl Into<String>,
        scope: Scope,
        rule: impl Fn(&dyn Writer, &Record) -> Result<(), GraphError> + Send + Sync + 'static,
    ) -> Rule {
        Rule::new(name, scope, Point::BeforeRecordDelete(Box::new(rule)))
    }

    /// A rule run before a link of this scope is deleted on its own in an ordinary batch. A link deleted with the
    /// record at one of its ends is guarded by that record's "before a record is deleted" rules instead, as reflow2
    /// guards it (owner's word of 2026-12-11).
    pub fn before_link_delete(
        name: impl Into<String>,
        scope: Scope,
        rule: impl Fn(&dyn Writer, &Link, &WriterFacts) -> Result<(), GraphError>
        + Send
        + Sync
        + 'static,
    ) -> Rule {
        Rule::new(name, scope, Point::BeforeLinkDelete(Box::new(rule)))
    }

    /// A rule run after a write of this scope has been made in the batch. It may write through the same batch;
    /// what it writes is checked like any write and starts no "after" rule of its own (interface 4, rule 5).
    pub fn after_write(
        name: impl Into<String>,
        scope: Scope,
        rule: impl Fn(&mut dyn Writer, &Written, &WriterFacts) -> Result<Fields, GraphError>
        + Send
        + Sync
        + 'static,
    ) -> Rule {
        Rule::new(name, scope, Point::AfterWrite(Box::new(rule)))
    }

    /// A rule run when a record of this scope is read in full. It adds fields and changes none (interface 4, rule
    /// 8); a failure does not fail the read (section 9).
    pub fn when_read(
        name: impl Into<String>,
        scope: Scope,
        rule: impl Fn(&dyn Reader, &Record) -> Result<Fields, GraphError> + Send + Sync + 'static,
    ) -> Rule {
        Rule::new(name, scope, Point::Read(Box::new(rule)))
    }

    /// Run this rule in an import batch too (interface 4, rule 3).
    pub fn on_import_too(mut self) -> Rule {
        self.on_import = true;
        self
    }

    /// The rule's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether the scope names a type this point can be about.
    pub(crate) fn check_scope(&self, schema: &schema::Schema) -> Result<(), GraphError> {
        let Scope::Type(name) = &self.scope else {
            return Ok(());
        };
        let is_record = schema.record_type(name).is_some();
        let is_link = schema.link_type(name).is_some();
        let fits = match self.point {
            Point::BeforeRecordPut(_) | Point::BeforeRecordDelete(_) | Point::Read(_) => is_record,
            Point::BeforeLinkPut(_) | Point::BeforeLinkDelete(_) => is_link,
            Point::AfterWrite(_) => is_record || is_link,
        };
        if fits {
            Ok(())
        } else if is_record || is_link {
            Err(GraphError::RuleScopeWrong {
                rule: self.name.clone(),
                point: self.point.name(),
                type_name: name.clone(),
            })
        } else if matches!(
            self.point,
            Point::BeforeLinkPut(_) | Point::BeforeLinkDelete(_)
        ) {
            Err(GraphError::LinkTypeNotKnown(name.clone()))
        } else {
            Err(GraphError::RecordTypeNotKnown(name.clone()))
        }
    }
}

/// The registered rules, fixed once the design is put together, with how many times each has run.
pub struct RuleSet {
    rules: Vec<Rule>,
    runs: Vec<AtomicU64>,
}

impl fmt::Debug for RuleSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RuleSet")
            .field("rules", &self.rules)
            .finish()
    }
}

/// Which kind of point a run is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PointKind {
    BeforeRecordPut,
    BeforeLinkPut,
    BeforeRecordDelete,
    BeforeLinkDelete,
    AfterWrite,
    Read,
}

impl RuleSet {
    pub(crate) fn new(rules: Vec<Rule>) -> RuleSet {
        let runs = rules.iter().map(|_| AtomicU64::new(0)).collect();
        RuleSet { rules, runs }
    }

    /// How many rules are registered.
    pub fn len(&self) -> usize {
        self.rules.len()
    }

    /// Whether no rule is registered.
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// Every rule registered, in the order registered: its name, the point it runs at (in `graph`'s words, as
    /// "before a link is put"), and the type it is for, or `None` for every type. What a check lists the rules by,
    /// so a rule registered later is not missed by it (interface 4, section 10).
    pub fn listed(&self) -> Vec<(&str, &'static str, Option<&str>)> {
        self.rules
            .iter()
            .map(|rule| {
                let scope = match &rule.scope {
                    Scope::Type(name) => Some(name.as_str()),
                    Scope::EveryType => None,
                };
                (rule.name.as_str(), rule.point.name(), scope)
            })
            .collect()
    }

    /// How many times the rule of this name has run since the design was opened (interface 4, section 10: counted
    /// where the rules are run).
    pub fn runs(&self, name: &str) -> u64 {
        self.rules
            .iter()
            .zip(&self.runs)
            .filter(|(rule, _)| rule.name == name)
            .map(|(_, runs)| runs.load(Ordering::Relaxed))
            .sum()
    }

    /// The rules of one point for one type, in the order registered; in an import batch only those that run on an
    /// import too (interface 4, rules 2, 3 and 6).
    fn at(
        &self,
        kind: PointKind,
        type_name: &str,
        import: bool,
    ) -> impl Iterator<Item = (usize, &Rule)> + '_ {
        let type_name = type_name.to_string();
        self.rules.iter().enumerate().filter(move |(_, rule)| {
            let point = match rule.point {
                Point::BeforeRecordPut(_) => PointKind::BeforeRecordPut,
                Point::BeforeLinkPut(_) => PointKind::BeforeLinkPut,
                Point::BeforeRecordDelete(_) => PointKind::BeforeRecordDelete,
                Point::BeforeLinkDelete(_) => PointKind::BeforeLinkDelete,
                Point::AfterWrite(_) => PointKind::AfterWrite,
                Point::Read(_) => PointKind::Read,
            };
            point == kind && rule.scope.covers(&type_name) && (!import || rule.on_import)
        })
    }

    /// Count one run of a rule.
    fn ran(&self, index: usize) {
        self.runs[index].fetch_add(1, Ordering::Relaxed);
    }

    /// Whether any "before a link is put" rule runs on a link of this type.
    pub(crate) fn any_before_link_put(&self, link_type: &str, import: bool) -> bool {
        self.at(PointKind::BeforeLinkPut, link_type, import)
            .next()
            .is_some()
    }

    /// Run the rules of one "before" point for one type, in order, until one refuses: `run` asks one of them.
    fn before(
        &self,
        kind: PointKind,
        type_name: &str,
        import: bool,
        run: impl Fn(&Point) -> Result<(), GraphError>,
    ) -> Result<(), GraphError> {
        for (i, rule) in self.at(kind, type_name, import) {
            self.ran(i);
            run(&rule.point).map_err(|e| passed_up(rule, e))?;
        }
        Ok(())
    }

    /// The "before a record is put" rules, asked of the batch the record is about to be put in.
    pub(crate) fn before_record_put(
        &self,
        batch: &dyn Writer,
        put: &RecordPut<'_>,
        import: bool,
    ) -> Result<(), GraphError> {
        let type_name = &put.record.record_type;
        self.before(
            PointKind::BeforeRecordPut,
            type_name,
            import,
            |point| match point {
                Point::BeforeRecordPut(check) => check(batch, put),
                _ => Ok(()),
            },
        )
    }

    /// The "before a link is put" rules.
    pub(crate) fn before_link_put(
        &self,
        batch: &dyn Writer,
        put: &LinkPut<'_>,
        import: bool,
    ) -> Result<(), GraphError> {
        let type_name = &put.link.link_type;
        self.before(
            PointKind::BeforeLinkPut,
            type_name,
            import,
            |point| match point {
                Point::BeforeLinkPut(check) => check(batch, put),
                _ => Ok(()),
            },
        )
    }

    /// The "before a record is deleted" rules.
    pub(crate) fn before_record_delete(
        &self,
        batch: &dyn Writer,
        record: &Record,
        import: bool,
    ) -> Result<(), GraphError> {
        let type_name = &record.record_type;
        self.before(
            PointKind::BeforeRecordDelete,
            type_name,
            import,
            |point| match point {
                Point::BeforeRecordDelete(check) => check(batch, record),
                _ => Ok(()),
            },
        )
    }

    /// The "before a link is deleted" rules.
    pub(crate) fn before_link_delete(
        &self,
        batch: &dyn Writer,
        link: &Link,
        import: bool,
    ) -> Result<(), GraphError> {
        self.before(
            PointKind::BeforeLinkDelete,
            &link.link_type,
            import,
            |point| match point {
                Point::BeforeLinkDelete(check) => check(batch, link, batch.writer_facts()),
                _ => Ok(()),
            },
        )
    }

    /// The "after a write" rules of what was written, in order, and the fields they give for the reply. The caller sees
    /// to it that a write made by one runs none (interface 4, rule 5).
    pub(crate) fn after_write(
        &self,
        batch: &mut dyn Writer,
        written: &Written,
        import: bool,
    ) -> Result<Fields, GraphError> {
        let mut fields = Fields::new();
        let mut facts = None;
        for (i, rule) in self.at(PointKind::AfterWrite, written.type_name(), import) {
            self.ran(i);
            let Point::AfterWrite(add) = &rule.point else {
                continue;
            };
            let facts = facts.get_or_insert_with(|| batch.writer_facts().clone());
            match add(batch, written, facts) {
                Ok(more) => fields.extend(more),
                Err(
                    e @ (GraphError::Storage(_)
                    | GraphError::Stopped
                    | GraphError::RuleFailed { .. }),
                ) => {
                    return Err(GraphError::RuleFailed {
                        rule: rule.name.clone(),
                        failure: Box::new(e),
                    });
                }
                Err(refusal) => {
                    return Err(GraphError::AddedWriteRefused {
                        rule: rule.name.clone(),
                        refusal: Box::new(refusal),
                    });
                }
            }
        }
        Ok(fields)
    }

    /// The fields the read rules of a record's type give, and the names of those that failed (a failed read rule
    /// does not fail the read: interface 4, section 9).
    pub(crate) fn read_fields(
        &self,
        reader: &dyn Reader,
        record: &Record,
    ) -> (Fields, Vec<String>) {
        let mut fields = Fields::new();
        let mut failed = Vec::new();
        let indexes: Vec<usize> = self
            .at(PointKind::Read, &record.record_type, false)
            .map(|(i, _)| i)
            .collect();
        for i in indexes {
            self.ran(i);
            let rule = &self.rules[i];
            if let Point::Read(read) = &rule.point {
                match read(reader, record) {
                    Ok(more) => fields.extend(more),
                    Err(_) => failed.push(rule.name.clone()),
                }
            }
        }
        (fields, failed)
    }
}

/// A rule's answer, as `graph` passes it up: a refusal unchanged, anything else as the rule's failure.
fn passed_up(rule: &Rule, failure: GraphError) -> GraphError {
    match failure {
        GraphError::RefusedByRule { .. } => failure,
        other => GraphError::RuleFailed {
            rule: rule.name.clone(),
            failure: Box::new(other),
        },
    }
}
