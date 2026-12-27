//! `graph`: the records and links of one design: read, list, write, link, delete, and the design's identity.
//!
//! It keeps [interface 3](../../../docs/interfaces/03-read-view-and-write-batch.md) (read view and write batch),
//! [interface 4](../../../docs/interfaces/04-a-kinds-rules.md) (a kind's rules) and
//! [interface 5](../../../docs/interfaces/05-list-of-changes.md) (list of changes), as detailed design 3 says, on top
//! of `store` and `schema` and nothing else.
//!
//! - [`Design`]: an open design. Asked for a [`View`] (never waits), a [`Batch`] (one at a time), and its identity.
//! - [`View`]: the design as of one commit number. Every read ask is on the [`Reader`] trait, which a [`Batch`] also
//!   answers, through its own writes.
//! - [`Batch`]: the writes made so far over a view; committed whole into a [`Receipt`] with its [`ChangeList`], or
//!   discarded.
//! - [`Rule`]: what a kind registers, run at the points of interface 4. `graph` holds no rule about any one kind.
//! - [`TellsInStep`], [`TellsFollowers`] and [`CommitView`]: the open design and a view of it as the two consumers of
//!   the list of changes ask them, `views` and `search`.
//! - `stand_in::StandInReader` and `stand_in::StandInDesign`, with the `stand-in` feature only: a design held in memory
//!   that answers [`Reader`], and one that commits, with no store and no schema, for the tests of the modules above.
//!
//! ```
//! use graph::{Design, Expect, Reader, WriterFacts, props};
//! use std::time::Duration;
//!
//! let design = Design::in_memory(schema::the_schema(), "0123456789abcdef", "my-project").unwrap();
//! let mut batch = design.batch(Duration::from_secs(1), WriterFacts::nobody("a test")).unwrap();
//! batch.put_record("Requirement", "req:one", props! {"name" => "One", "statement" => "It works."}, Expect::New).unwrap();
//! batch.put_record("Capability", "cap:one", props! {"name" => "Do it", "description" => "Does it."}, Expect::New).unwrap();
//! batch.put_link("SATISFIES", "Capability", "cap:one", "Requirement", "req:one", props! {}).unwrap();
//! let receipt = batch.commit().unwrap();
//! assert_eq!(receipt.changes.entries.len(), 3);
//!
//! let view = design.view();
//! assert!(view.record_by_id("req:one").unwrap().one().is_some());
//! let into: Vec<_> = view.links_in("req:one", None).unwrap().collect::<Result<_, _>>().unwrap();
//! assert_eq!(into[0].from, "cap:one");
//! assert_eq!(design.identity().name, "my-project");
//! ```

// Provenance: the storage half of reflow2 0.105.0's crates/reflow2-core/src/graph.rs, graph_read.rs and twins.rs, in
// meaning, rewritten for views and batches (detailed design 3, section 7). Each file says what it carries.

mod batch;
mod beside;
mod changes;
mod checks;
mod clean;
mod hash;
mod held;
mod layout;
mod open;
mod rules;
mod runs;
mod stamps;
/// Stand-ins for a read view, for an open design that commits and for its write batch, for the tests of a module that reads
/// through [`Reader`], writes through [`Writer`] or follows the lists of changes. Built only with the `stand-in` feature.
#[cfg(feature = "stand-in")]
pub mod stand_in;
mod view;
mod writer;

use std::fmt;
use std::time::Duration;

use serde::{Deserialize, Serialize};

pub use batch::{Batch, ImportFault, ImportReport, ImportWrite, Mark, Receipt, WriteOutcome};
pub use beside::Beside;
pub use changes::{
    Bell, Change, ChangeList, Changes, CommitView, ConsumerFailure, ConsumerId, DerivedState,
    FollowerId, InStepConsumer, LIST_LIMIT, LISTS_KEPT, ListsAfter, TellsFollowers, TellsInStep,
};
pub use clean::{SanitizeReport, sanitize_text};
pub use hash::content_hash;
pub use layout::key_spaces;
pub use open::{Design, Identity};
pub use rules::{Fields, LinkPut, RecordPut, Rule, RuleSet, Scope, Written};
pub use runs::Runs;
pub use stamps::{
    Clock, ImportedTimes, STAMP_ANSWERED, STAMP_CHANGED, STAMP_CREATED, STAMP_NAMES, STAMP_WORDS,
    StampOrigin, Stamps, format_stamp_time,
};
pub use view::{ById, ReadCounter, ReadKind, Reader, Reading, StopSignal, Stream, View};
pub use writer::{ImportWriter, RunsRules, Writer};

/// The value of a property, and the properties of a record or link, handed on from `schema` so that a module that
/// may use `graph` and not `schema` still reads them (interface 2, section 3). Calendar arithmetic and the hash an
/// id is made with are handed on the same way.
pub use schema::{Properties, Value, dates, fnv1a, props};

/// Where a design's store is kept and how it is opened, the two arguments of [`Design::open`], handed on from
/// `store` so that a module that may use `graph` and not `store` can name them (`views`' checks run on both store
/// backends, and may not use `store`).
pub use store::{OpenMode, Place};

/// A whole number that goes up by one with each commit of the design. A new store is at zero.
// `graph`'s own commit number, converted from `store`'s (interface 3, section 3): `store::CommitNumber` has no
// public constructor, and a consumer must be able to name a number it holds, to ask for the lists after it
// (interface 5).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub struct CommitNumber(u64);

impl CommitNumber {
    /// The number of a store no commit has changed.
    pub const ZERO: CommitNumber = CommitNumber(0);

    /// This number, as a consumer that kept it gives it back.
    pub const fn new(n: u64) -> Self {
        CommitNumber(n)
    }

    /// The number as a plain whole number.
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl From<store::CommitNumber> for CommitNumber {
    fn from(n: store::CommitNumber) -> Self {
        CommitNumber(n.get())
    }
}

impl fmt::Display for CommitNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// A record: its type, its id and its properties.
#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    /// The record type's name, as the schema declares it.
    pub record_type: String,
    /// The id: any text without a zero byte (interface 3, rule 12).
    pub id: String,
    /// Its properties, names sorted.
    pub properties: Properties,
}

/// A link: its type, the id of the record it leaves, the id of the record it enters, and its properties.
#[derive(Debug, Clone, PartialEq)]
pub struct Link {
    /// The link type's name, as the schema declares it.
    pub link_type: String,
    /// The id of the record the link leaves.
    pub from: String,
    /// The id of the record the link enters.
    pub to: String,
    /// Its properties, names sorted.
    pub properties: Properties,
}

/// The far ends of the links of one type into a record, as [`Reader::ends_in`] answers them: the ids the links
/// leave, in order of id, and whether there are more than were asked for.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Ends {
    /// The id of the record each link leaves, at most as many as were asked for.
    pub ids: Vec<String>,
    /// Whether the record has more such links than `ids` holds.
    pub more: bool,
}

/// What a put of a record says about the record already stored under its type and id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expect {
    /// It must not exist yet.
    New,
    /// It must exist.
    Existing,
    /// Either.
    Either,
}

/// How the fact of who a write is for was established (interface 9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Established {
    /// The trusted gateway said so, hosted.
    Gateway {
        /// The gateway's name, as the operator gave it (`flo2.io`): a refusal says who named the caller.
        name: String,
        /// The design's owners, as the gateway named them on this call: information only, read by the advisory
        /// rule on who can give the owner's word, and granting nothing. Empty when the gateway named none.
        owners: Vec<String>,
    },
    /// The caller said so, on a person's own machine.
    CallerSaid,
    /// Nobody was named, with why.
    Nobody(String),
    /// Hosted, and nothing establishes who is calling: no gateway was named at start, or the gateway named nobody
    /// on this call. A name the call gave is credited and signs nothing, and no write may sign or settle intent.
    /// With why, in reflow2's words, which each such refusal quotes (build 7 of 8, step 4).
    NotEstablished(String),
}

/// The three facts about the writer, kept with an ordinary batch and handed to a kind's rules. `graph` reads none
/// of them itself (interface 4, section 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriterFacts {
    /// Who the write is for: a contributor's id, or `None` when nobody was named.
    pub writes_for: Option<String>,
    /// How that was established.
    pub established: Established,
    /// The agent acting for them, if one was named.
    pub acting_agent: Option<String>,
}

impl WriterFacts {
    /// A write for nobody named, with why.
    pub fn nobody(why: impl Into<String>) -> Self {
        WriterFacts {
            writes_for: None,
            established: Established::Nobody(why.into()),
            acting_agent: None,
        }
    }
}

/// The failures of `graph` (detailed design 3, section 5). Where reflow2 0.105.0 has words for a refusal, its
/// `Display` gives them, so a refused tool call reads as it did.
// Detailed design 3, section 5's table has named these eight since 2026-12-15, which the asks needed from the
// start: `BadId` (a zero byte would break G1's key layout), `NotIndexed`, `StampNamed`, `AddedWriteRefused`
// (interface 4, section 6 says an "after" rule's refused write refuses the whole write; this keeps which rule),
// `NoIdentity`, `IdentityMismatch`, `RuleScopeWrong` and `WrongBatch`. `AlreadyExists` is the table's "already
// exists" row (interface 3's "expect new"; reflow2 replaced). `RuleFailed` and `RegisteredTooLate` are in interface
// 4's table (its section 6).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum GraphError {
    /// A record type the schema does not know.
    RecordTypeNotKnown(String),
    /// A link type the schema does not know.
    LinkTypeNotKnown(String),
    /// The schema's check refused a write: its first refusal.
    RefusedBySchema(schema::Refusal),
    /// A write named a reserved stamp name as a property (interface 3, rule 9).
    StampNamed { type_name: String, property: String },
    /// A property declared as naming a record names none this design holds (interface 3, rule 13).
    NamesNoRecord {
        type_name: String,
        property: String,
        id: String,
    },
    /// A link from a record to itself, where the schema forbids it (interface 3, rule 13).
    LinksToItself {
        link_type: String,
        refusal: schema::Refusal,
    },
    /// A paired link put or deleted directly: the property named rules it (interface 3, rule 8).
    PairedLinkWrittenDirectly {
        link_type: String,
        record_type: String,
        property: String,
        message: String,
    },
    /// A kind's rule refused, in its own words, passed up unchanged (interface 4, rule 4).
    RefusedByRule { message: String },
    /// A kind's rule failed for another reason (interface 4, section 6).
    RuleFailed {
        rule: String,
        failure: Box<GraphError>,
    },
    /// What an "after a write" rule wrote was refused; the first write was undone with it (interface 4, section 6).
    AddedWriteRefused {
        rule: String,
        refusal: Box<GraphError>,
    },
    /// A put that said "must be new" found the record.
    AlreadyExists { record_type: String, id: String },
    /// A put or change that said "must exist" found no record, or a link's end is missing. The type is `None`
    /// where only the id was given (a link's end).
    DoesNotExist {
        record_type: Option<String>,
        id: String,
    },
    /// An id holding a zero byte (interface 3, rule 12).
    BadId { id: String },
    /// Records by a property that is not indexed, or by a value of a kind the index does not hold.
    NotIndexed {
        record_type: String,
        property: String,
        why: String,
    },
    /// Another batch was still open after the wait.
    Busy { waited: Duration },
    /// A pull on a stream after the stop signal was raised.
    Stopped,
    /// The design is written under a schema version this program does not know, newer or not (choice G4).
    SchemaVersionNotKnown {
        /// The version the design says it is written under.
        found: u32,
        /// Every version the program knows, oldest first.
        known: Vec<u32>,
    },
    /// The store holds no design identity, and none was given to write in its first commit.
    NoIdentity,
    /// The store holds another design than the one named.
    IdentityMismatch { stored: String, given: String },
    /// A rule registered after the design was put together (interface 4, section 6): a fault in the build.
    RegisteredTooLate { what: String },
    /// A rule registered for a type its point cannot be about (a link rule for a record type, say).
    RuleScopeWrong {
        rule: String,
        point: &'static str,
        type_name: String,
    },
    /// A batch of the wrong kind for the ask: an import write in an ordinary batch.
    WrongBatch { ask: &'static str },
    /// The store failed: its message, unchanged; or a stored value that does not read.
    Storage(String),
}

impl GraphError {
    /// A kind's refusal, in its own words (interface 4, rule 4).
    pub fn refused(message: impl Into<String>) -> Self {
        GraphError::RefusedByRule {
            message: message.into(),
        }
    }

    pub(crate) fn storage(e: store::StoreError) -> Self {
        GraphError::Storage(e.to_string())
    }
}

impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GraphError::RecordTypeNotKnown(name) => write!(f, "Unknown node type: {name}"),
            GraphError::LinkTypeNotKnown(name) => write!(f, "Unknown edge type: {name}"),
            GraphError::RefusedBySchema(refusal) => refusal.fmt(f),
            // The two names reflow2 0.105.0 does not know are refused in words of their own: reflow2's speak of
            // a time written when a node is created or its content changes, which is neither of them.
            GraphError::StampNamed {
                type_name,
                property,
            } if stamps::STAMP_NAMES_ADDED.contains(&property.as_str()) => write!(
                f,
                "Validation error on {type_name}.{property}: REFUSED: `{property}` is a time flo2-core keeps \
                 itself, from its own clock, beside the two stamps reflow2 records, and a write cannot set or \
                 move it. Leave it out; date what you observed in the node's own fields (reported_at, \
                 valid_from, acted_at) instead."
            ),
            GraphError::StampNamed { type_name, property } => write!(
                f,
                "Validation error on {type_name}.{property}: REFUSED: `{property}` is a stamp flo2-core \
                 records from its own clock when a node is created or its content changes, and a write \
                 cannot set or move it. Leave it out; date what you observed in the node's own fields \
                 (reported_at, valid_from, acted_at) instead."
            ),
            GraphError::NamesNoRecord {
                type_name,
                property,
                id,
            } => write!(
                f,
                "Validation error on {type_name}.{property}: '{id}' names no node in this design. This \
                 property is declared a node reference, so a value that resolves to nothing would be a \
                 record about something the design does not have — the same refusal an edge to a \
                 missing node already gets. Check the id, or create the node first."
            ),
            GraphError::LinksToItself { refusal, .. } => refusal.fmt(f),
            GraphError::PairedLinkWrittenDirectly { message, .. } => f.write_str(message),
            GraphError::RefusedByRule { message } => f.write_str(message),
            GraphError::RuleFailed { rule, failure } => {
                write!(f, "the rule `{rule}` failed: {failure}")
            }
            GraphError::AddedWriteRefused { refusal, .. } => refusal.fmt(f),
            GraphError::AlreadyExists { record_type, id } => {
                write!(f, "Node already exists: {record_type} {id}")
            }
            GraphError::DoesNotExist {
                record_type: Some(t),
                id,
            } => write!(f, "Node not found: {t} {id}"),
            GraphError::DoesNotExist {
                record_type: None,
                id,
            } => write!(f, "Node not found: {id}"),
            GraphError::BadId { id } => write!(
                f,
                "Invalid node_id: {:?} holds a zero byte, which no id may hold",
                id
            ),
            GraphError::NotIndexed {
                record_type,
                property,
                why,
            } => write!(f, "{record_type}.{property} cannot be looked up by value: {why}"),
            GraphError::Busy { waited } => write!(
                f,
                "another write held the design for {} ms; nothing was written",
                waited.as_millis()
            ),
            GraphError::Stopped => f.write_str("stopped"),
            GraphError::SchemaVersionNotKnown { found, known } => {
                let knows = match known.as_slice() {
                    [one] => format!("schema version {one}"),
                    many => format!(
                        "schema versions {}",
                        many.iter()
                            .map(u32::to_string)
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                };
                let what_to_do = if known.iter().all(|k| found > k) {
                    format!("Open it with a newer flo2-core, one that knows schema version {found}.")
                } else {
                    format!(
                        "Open it with the program that wrote it, or with a flo2-core that knows schema version {found}."
                    )
                };
                write!(
                    f,
                    "this design is written under schema version {found}, and this program knows {knows}. Read under a \
                     version it was not written under, it could show less than is there, so it was not opened, and \
                     nothing in it was changed. {what_to_do}"
                )
            }
            GraphError::NoIdentity => f.write_str(
                "the store holds no design's identity, and none was given to write in its first commit",
            ),
            GraphError::IdentityMismatch { stored, given } => write!(
                f,
                "the store holds the design {stored}, not {given}"
            ),
            GraphError::RegisteredTooLate { what } => write!(
                f,
                "{what} was registered after the design was put together; the set is fixed by then"
            ),
            GraphError::RuleScopeWrong {
                rule,
                point,
                type_name,
            } => write!(
                f,
                "the rule `{rule}` runs {point}, and cannot be registered for {type_name}"
            ),
            GraphError::WrongBatch { ask } => {
                write!(f, "{ask} is asked of an import batch only")
            }
            GraphError::Storage(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for GraphError {}
