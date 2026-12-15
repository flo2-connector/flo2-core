//! What is to be recorded: a list a comparison returns beside its answer. `reconcile` writes none of it; the
//! handler has `kinds` write each item through the batch (interface 17, rule 2; detailed design 14, choice E2).
//!
//! Drawn from the write halves of reflow2 0.105.0 `crates/reflow2-core/src/drift.rs` (`write_drift_event`,
//! `stamp_confirmed`), as data. The two items of a test run arrive with `reconcile_verification` (step 13).

/// One thing to record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToRecord {
    /// A drift event to write once: one already there under its id is left as it is.
    Event(EventToWrite),
    /// A file to mark as confirmed at the caller's time: it was seen to match its recorded checksum.
    FileConfirmed {
        /// The registered file.
        artifact_id: String,
        /// The time the caller gave.
        at: String,
    },
}

/// A drift event to write once, and the link to draw from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventToWrite {
    /// Its id, fixed by what it is about (interface 17, rule 6).
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its summary: the divergence's words.
    pub summary: String,
    /// Its drift type, one of the schema's.
    pub drift_type: &'static str,
    /// Its severity.
    pub severity: &'static str,
    /// The caller's time, when one was given.
    pub detected_at: Option<String>,
    /// The record it depends on: the registered file. `None` when no such file is registered.
    pub depends_on: Option<String>,
}
