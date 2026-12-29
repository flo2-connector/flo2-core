//! `reconcile`: one design compared with what the outside reports about the thing it describes.
//!
//! See `docs/modules.md`, `docs/interfaces/17-the-design-compared-with-what-the-outside-reports.md` and
//! `docs/detailed-design/14-reconcile.md` for what this module does and may use. It may use `graph` alone, and of
//! `graph` only the reading of a view: it opens no batch, writes nothing, opens no file, runs no test and reads
//! no clock.
//!
//! It carries the module's read ask, [`Reads`], the comparison of the registered files for `reconcile_artifacts`
//! ([`compare_files`], build 5 step 10) and the comparison of a test run for `reconcile_verification`
//! ([`compare_run`], step 13), and what the design claims of a list of paths for `coverage_report`
//! ([`compare_paths`], step 14); and, since 2026-12-28, what stands behind the files that changed since the version of its
//! source the design describes ([`compare_changed`]), for `reconcile_artifacts`' argument `source`.

mod changed;
mod files;
mod ids;
mod paths;
mod record;
mod run;
mod says;

pub use changed::{ChangedCompared, StandsBehind, compare_changed};
pub use files::{
    Direction, FileDivergence, FileKind, FilesAsked, FilesCompared, ObservedFile, compare_files,
};
pub use paths::{ExcludedPath, ObservedPath, PathsCompared, UnclaimedRegion, compare_paths};
pub use record::{DependsOn, EventToWrite, ToRecord};
pub use run::{
    ObservedOutcome, ObservedTestFile, RunAsked, RunCompared, RunDivergence, compare_run,
};
pub use says::WhatTheKindsSay;

use graph::{GraphError, Link, Record, Stream};

/// The four reads the comparisons make of a design, and no other (interface 17, section 3; agreed by the
/// owner on 2026-12-14). A comparison is written against this trait, so the compiler holds it to these four, and
/// a test's stand-in answers four asks from two lists it writes itself.
///
/// Everything that answers `graph`'s read ask answers this one (the `impl` below), so a handler passes the view
/// it holds, wrapped or not in a read counter or a stop signal.
pub trait Reads {
    /// One record by its type and id, or `None`.
    fn record(&self, record_type: &str, id: &str) -> Result<Option<Record>, GraphError>;

    /// The records of one type, as a stream, in id order.
    fn records_of_type(&self, record_type: &str) -> Result<Stream<'_, Record>, GraphError>;

    /// The links out of a record, of one link type.
    fn links_out(&self, id: &str, link_type: &str) -> Result<Stream<'_, Link>, GraphError>;

    /// The links into a record, of one link type.
    fn links_in(&self, id: &str, link_type: &str) -> Result<Stream<'_, Link>, GraphError>;
}

impl<R: graph::Reader + ?Sized> Reads for R {
    fn record(&self, record_type: &str, id: &str) -> Result<Option<Record>, GraphError> {
        graph::Reader::record(self, record_type, id)
    }

    fn records_of_type(&self, record_type: &str) -> Result<Stream<'_, Record>, GraphError> {
        graph::Reader::records_of_type(self, record_type)
    }

    fn links_out(&self, id: &str, link_type: &str) -> Result<Stream<'_, Link>, GraphError> {
        graph::Reader::links_out(self, id, Some(link_type))
    }

    fn links_in(&self, id: &str, link_type: &str) -> Result<Stream<'_, Link>, GraphError> {
        graph::Reader::links_in(self, id, Some(link_type))
    }
}

/// The names of the record and link types a comparison reads, handed in by the handler. `reconcile` may use `graph`
/// alone, and a type's name is held once, in `schema`'s table: so the handler, which may use `schema`, hands the
/// names in as plain data, as `views` is handed what withdraws a record (detailed design 14, choice E13).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Types<'a> {
    /// The record type of a registered file.
    pub artifact: &'a str,
    /// The link type from a registered file to what it implements.
    pub realizes: &'a str,
    /// The record type of a check.
    pub verification: &'a str,
    /// The record type of a drift event.
    pub drift_event: &'a str,
    /// The link type from a check to what it verifies.
    pub verifies: &'a str,
    /// The link type from a registered file to the check it carries out.
    pub implements: &'a str,
    /// The link type from a drift event to the record it is about.
    pub depends_on: &'a str,
    /// The link types from a registered file to what it stands behind.
    pub behind: &'a [&'a str],
}

/// Why a comparison ended with no answer (interface 17, section 8). Nothing is to be recorded, and there is no part
/// answer.
#[derive(Debug)]
pub enum Failed {
    /// The stop signal was raised while a stream was read.
    Stopped,
    /// A read failed: the store's failure, unchanged.
    Storage(GraphError),
    /// An answer of the kinds failed: that failure's words, unchanged.
    Kinds(String),
}

impl std::fmt::Display for Failed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Failed::Stopped => f.write_str("stopped"),
            Failed::Storage(e) => e.fmt(f),
            Failed::Kinds(words) => f.write_str(words),
        }
    }
}

impl std::error::Error for Failed {}

impl From<GraphError> for Failed {
    fn from(e: GraphError) -> Self {
        match e {
            GraphError::Stopped => Failed::Stopped,
            other => Failed::Storage(other),
        }
    }
}

#[cfg(test)]
mod stand_in;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stand_in::TwoLists;

    /// What a comparison will be handed: anything that answers the four reads.
    fn ids_of(reads: &dyn Reads, record_type: &str) -> Vec<String> {
        reads
            .records_of_type(record_type)
            .unwrap()
            .map(|r| r.unwrap().id)
            .collect()
    }

    #[test]
    fn a_stand_in_of_two_lists_answers_the_four_reads_with_no_store() {
        let design = TwoLists::default()
            .with_record("Artifact", "art:b")
            .with_record("Artifact", "art:a")
            .with_record("Verification", "ver:x")
            .with_link("REALIZES", "art:a", "cap:one")
            .with_link("IMPLEMENTS", "art:a", "ver:x")
            .with_link("IMPLEMENTS", "art:b", "ver:x");

        assert_eq!(ids_of(&design, "Artifact"), ["art:a", "art:b"]);
        assert!(
            Reads::record(&design, "Artifact", "art:a")
                .unwrap()
                .is_some()
        );
        assert!(
            Reads::record(&design, "Verification", "art:a")
                .unwrap()
                .is_none()
        );

        let out: Vec<String> = Reads::links_out(&design, "art:a", "REALIZES")
            .unwrap()
            .map(|l| l.unwrap().to)
            .collect();
        assert_eq!(out, ["cap:one"]);

        let into: Vec<String> = Reads::links_in(&design, "ver:x", "IMPLEMENTS")
            .unwrap()
            .map(|l| l.unwrap().from)
            .collect();
        assert_eq!(into, ["art:a", "art:b"]);

        let asked = design.asked();
        assert_eq!(
            (
                asked.record,
                asked.records_of_type,
                asked.links_out,
                asked.links_in
            ),
            (2, 1, 1, 1),
            "the stand-in counts each ask"
        );
    }

    /// Everything that answers `graph`'s read ask answers the four reads: this compiles, and that is the check.
    #[allow(dead_code)]
    fn a_reader_of_graph_is_handed_on_as_it_is<R: graph::Reader>(view: &R) -> &dyn Reads {
        view
    }

    #[test]
    fn a_read_that_stopped_is_told_apart_from_one_that_failed() {
        assert!(matches!(Failed::from(GraphError::Stopped), Failed::Stopped));
        assert!(matches!(
            Failed::from(GraphError::Storage("gone".into())),
            Failed::Storage(GraphError::Storage(words)) if words == "gone"
        ));
    }
}
