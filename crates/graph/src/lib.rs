//! `graph`: the records and links of one design: read, list, write, link, delete, and the design's identity.
//!
//! It is built on the shared module of the same name, which it takes as `shared_graph`: that one keeps the records and
//! links of any program, in views, batches and lists of changes. What is a design's is here: the [`settings`] a design
//! is opened with (which versions of the schema it may be written under, the two later times, who each record and link was
//! last written for, a whole number read as the number a property declares) and reflow2's words for what `graph` refuses. The rest it hands on, so a module of
//! flo2-core names this one alone. It keeps [interface 3](../../../docs/interfaces/03-read-view-and-write-batch.md) (read
//! view and write batch), [interface 4](../../../docs/interfaces/04-a-kinds-rules.md) (a kind's rules) and
//! [interface 5](../../../docs/interfaces/05-list-of-changes.md) (list of changes).
//!
//! ```
//! use graph::{Design, Expect, Reader, WriterFacts, props};
//! use std::time::Duration;
//!
//! let settings = graph::settings(schema::the_schema());
//! let design = Design::in_memory(settings, "0123456789abcdef", "my-project").unwrap();
//! let mut batch = design.batch(Duration::from_secs(1), WriterFacts::nobody("a test")).unwrap();
//! batch.put_record("Requirement", "req:one", props! {"name" => "One", "statement" => "It works."}, Expect::New).unwrap();
//! batch.put_record("Capability", "cap:one", props! {"name" => "Do it", "description" => "Does it."}, Expect::New).unwrap();
//! batch.put_link("SATISFIES", "Capability", "cap:one", "Requirement", "req:one", props! {}).unwrap();
//! let receipt = batch.commit().unwrap();
//! assert_eq!(receipt.changes.entries.len(), 3);
//!
//! let view = design.view();
//! assert!(view.record_by_id("req:one").unwrap().one().is_some());
//! assert_eq!(design.identity().name, "my-project");
//! ```

mod words;
mod written_under;

// The items handed on, one by one, so that what `graph` offers is written here and compared with its documents.

/// The stand-ins for a read view, for an open design that commits and for its write batch, for the tests of a module that
/// reads through [`Reader`], writes through [`Writer`] or follows the lists of changes. Built only with the `stand-in`
/// feature.
#[cfg(feature = "stand-in")]
pub mod stand_in {
    pub use shared_graph::stand_in::{StandInBatch, StandInDesign, StandInReader};
}
pub use shared_graph::{
    Batch, Bell, Beside, ById, Change, ChangeList, Changes, Clock, CommitNumber, CommitView,
    ConsumerFailure, ConsumerId, DerivedState, Design, Ends, Established, Expect, Fields,
    FollowerId, GraphError, Identity, ImportFault, ImportReport, ImportWrite, ImportWriter,
    ImportedTimes, InStepConsumer, LIST_LIMIT, LISTS_KEPT, LastWriter, Link, LinkPut, ListsAfter,
    Mark, OpenMode, Place, Properties, ReadCounter, ReadKind, Reader, Reading, Reason, Receipt,
    Record, RecordPut, Refused, Rule, RuleSet, Runs, RunsRules, STAMP_ANSWERED, STAMP_CHANGED,
    STAMP_CREATED, STAMP_NAMES, STAMP_WORDS, SanitizeReport, Schema, Scope, Settings, StampOrigin,
    Stamps, StopSignal, Stream, TellsFollowers, TellsInStep, Value, Versions, View, Words,
    WriteOutcome, Writer, WriterFacts, Written, content_hash, format_stamp_time, key_spaces,
    plain_words, props, sanitize_text,
};

pub use written_under::{MOVES_SCHEMA_TO, held_beyond, moves_to, written_under};

/// The arithmetic of dates and the hash of a text, handed on from `schema` for a module that may use `graph` and not
/// `schema`.
pub use schema::{dates, fnv1a};

/// How a design is kept, over the schema it is opened with: the program's one version number and every one it knows (a
/// design under another is not opened), reflow2's words for a refusal, a whole number widened where the schema declares
/// a number, the two later times, and who each record and link was last written for.
pub fn settings(schema: &'static schema::Schema) -> Settings {
    let mut settings = Settings::new(schema);
    settings.words = words::reflow2s;
    settings.versions = Versions::OneNumber {
        writes: schema.version(),
        known: schema.versions_known(),
    };
    settings.widen_whole_numbers = true;
    settings.later_times = true;
    settings.last_writer = true;
    settings
}
