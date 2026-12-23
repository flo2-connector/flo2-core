//! `search`: Full-text search over the prose of records, kept in step with each batch's list of changes.
//!
//! See `docs/modules.md` and `docs/detailed-design/05-search.md` for what this module does and may use. It keeps
//! [interface 15](../../../docs/interfaces/15-text-search.md) (text search) and takes part in
//! [interface 5](../../../docs/interfaces/05-list-of-changes.md) as the one consumer that follows behind, on top of
//! `graph` and `views` and nothing else.
//!
//! - [`Search::attach`]: when `tools` puts a design together, the index kept beside the store is opened and
//!   registered with `graph` as the consumer that follows behind, from the commit number its last commit carried.
//!   Opening reads no record.
//! - Each commit rings a bell; one worker thread for the process takes each design's ready lists in, with one index
//!   commit, off the writer's path (choice T3). An ask on a view at commit N first catches up to N on the caller's
//!   thread, under the same lock as the worker (interface 5, rule 5).
//! - [`Search::search`]: hits in order of score, each with its record and its linked records (choice T6).
//! - [`Search::read_alike`]: the records that read like a text, the batch's own counted (choice T5).
//! - [`Search::wait_confirmed`]: the index has confirmed the store's last commit, for taking a design apart.
//!
//! Anything that leaves the index out of step with the store is a rebuild from a view, reported beside the next
//! answer with why (choices T2, T7; interface 5, rule 7).

mod follow;
mod hits;
mod index;
mod near;
mod rebuild;
/// A stand-in for the one ask a kind makes of the text index, for the tests of a module that takes [`ReadsAlike`]. Built
/// only with the `stand-in` feature.
#[cfg(feature = "stand-in")]
pub mod stand_in;

use std::fmt;
use std::path::PathBuf;
use std::sync::Arc;

use graph::{CommitNumber, CommitView, GraphError, Reader, StopSignal, TellsFollowers};

pub use hits::{Hit, SearchResult};
pub use near::{Alike, BatchRecord, ReadAlike};

use follow::Follower;

/// What `kinds` writes and `tools` hands in once, as data, fixed for the life of the open design (choice T6;
/// interface 15, section 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Definitions {
    /// The link types a hit's linked records are read along (reflow2: its review relations and DECOMPOSES).
    pub linked_types: Vec<String>,
    /// How many linked records a hit carries at most (reflow2: 8).
    pub linked_at_most: usize,
    /// Every record type the schema declares, which a rebuild reads through and choice T7 counts. They are handed in
    /// here by `kinds`' definitions unit, which may use `schema` where `search` may not (interface 15, section 2,
    /// settled on the owner's word of 2026-12-07). Which of them have full-text properties, and which properties
    /// those are, is still read through `graph` (interface 15, rule 3).
    pub record_types: Vec<String>,
}

/// Where a design's index is kept (choice T2): in memory, for the in-memory store, or in a directory of its own
/// beside the design's store.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum IndexPlace {
    /// In memory: it holds nothing before it is attached and nothing after it is let go.
    Memory,
    /// A directory of its own.
    Folder(PathBuf),
}

impl IndexPlace {
    /// The place of the index of the design whose store is at `store`: in memory for the in-memory store; for a
    /// store in a folder, the directory beside it named as the folder with `.search` added (a store at
    /// `.flo2/graph` has its index at `.flo2/graph.search`, as its identity file is `.flo2/graph.id.json`).
    pub fn beside(store: &graph::Place) -> IndexPlace {
        match store {
            graph::Place::Memory => IndexPlace::Memory,
            graph::Place::Folder(folder) => {
                let folder: PathBuf = folder.components().collect();
                let folder = match folder.file_name() {
                    Some(_) => folder,
                    None => std::path::absolute(&folder).unwrap_or(folder),
                };
                let mut name = folder
                    .file_name()
                    .map(|n| n.to_os_string())
                    .unwrap_or_default();
                name.push(".search");
                IndexPlace::Folder(folder.with_file_name(name))
            }
        }
    }
}

/// Why an index was built again from a view (detailed design 5, section 5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    /// The index held no commit this program made: it was new.
    New,
    /// The index could not be read at open, and was set aside: what reading it met.
    Unreadable(String),
    /// Its last commit was made for another design: the id it carried.
    OtherDesign(String),
    /// Its last commit was made with another document format: the format it carried.
    OtherFormat(u32),
    /// The full-text mark changed: a full-text property was added or dropped since it was built.
    MarkChanged,
    /// The store did not know its commit number: the index was at `index`, the store at `store` (a store restored
    /// from an older backup; interface 5, rule 7).
    UnknownCommit { index: u64, store: u64 },
    /// A list of changes it needed was no longer kept, or was kept as "everything may have changed".
    ListsNotKept,
    /// A search found nothing, and the index held `indexed` documents where the store held `searchable` records of
    /// the types with full-text properties (choice T7).
    CountsDiffered { indexed: u64, searchable: u64 },
    /// Taking a list in failed, and the index was marked untrusted: what it met.
    FailedToTakeIn(String),
}

impl fmt::Display for Why {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Why::New => f.write_str("the text index was new, and held nothing of this design"),
            Why::Unreadable(why) => write!(
                f,
                "the text index could not be read ({why}), and was set aside"
            ),
            Why::OtherDesign(id) => {
                write!(f, "the text index was built for another design ({id})")
            }
            Why::OtherFormat(format) => write!(
                f,
                "the text index was built with document format {format}, and this program writes {}",
                index::FORMAT
            ),
            Why::MarkChanged => f.write_str(
                "the text index was built over other full-text properties than this program searches",
            ),
            Why::UnknownCommit { index, store } => write!(
                f,
                "the text index was at commit {index}, which the store, at commit {store}, did not know"
            ),
            Why::ListsNotKept => f.write_str(
                "a list of changes the text index needed was no longer kept, so everything may have changed",
            ),
            Why::CountsDiffered {
                indexed,
                searchable,
            } => write!(
                f,
                "a search found nothing, and the text index held {indexed} document(s) where the design \
                 holds {searchable} record(s) that belong in it"
            ),
            Why::FailedToTakeIn(why) => {
                write!(
                    f,
                    "the text index failed to take a list of changes in: {why}"
                )
            }
        }
    }
}

/// A rebuild, reported beside the next answer (interface 5, rule 7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rebuilt {
    /// Why the index was built again.
    pub why: Why,
    /// How many records it was built from.
    pub records: u64,
    /// The commit number of the view it was built from.
    pub at: CommitNumber,
}

impl fmt::Display for Rebuilt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the text index was built again from the design at commit {}, {} record(s): {}",
            self.at, self.records, self.why
        )
    }
}

/// The failures of an ask (detailed design 5, section 5). A rebuild is not one: it is reported beside the answer.
#[derive(Debug, Clone, PartialEq)]
pub enum SearchError {
    /// Reading the design failed, or was stopped: the failure, unchanged.
    Read(GraphError),
    /// Reading a hit's linked records from `views` failed.
    Views(views::ViewsError),
    /// The index failed.
    Index(String),
    /// Another program is writing this design's index. It is never taken from it.
    HeldByAnotherProgram { directory: PathBuf, why: String },
    /// The design was taken apart.
    Closed,
}

impl fmt::Display for SearchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SearchError::Read(e) => e.fmt(f),
            SearchError::Views(e) => e.fmt(f),
            SearchError::Index(why) => write!(f, "the text index failed: {why}"),
            SearchError::HeldByAnotherProgram { directory, why } => write!(
                f,
                "another program is writing this design's text index at {} ({why}); it is never taken \
                 from it. Stop that program, or open this design where it does not run.",
                directory.display()
            ),
            SearchError::Closed => f.write_str("the design was taken apart"),
        }
    }
}

impl std::error::Error for SearchError {}

impl From<GraphError> for SearchError {
    fn from(e: GraphError) -> Self {
        SearchError::Read(e)
    }
}

impl From<views::ViewsError> for SearchError {
    fn from(e: views::ViewsError) -> Self {
        SearchError::Views(e)
    }
}

/// The one ask a kind makes of the text index, before it writes a new record: which records read like a text (interface
/// 15, section 2). A module that makes it takes `&dyn ReadsAlike`; [`Search`] answers it, and a test hands in a stand-in
/// instead (`stand_in::StandInSearch`, with the `stand-in` feature).
pub trait ReadsAlike {
    /// The records of every type that read like `text`: [`Search::read_alike`].
    fn read_alike(
        &self,
        reader: &dyn Reader,
        text: &str,
        how_many: usize,
        batch: &[BatchRecord],
    ) -> Result<ReadAlike, SearchError>;
}

impl ReadsAlike for Search {
    fn read_alike(
        &self,
        reader: &dyn Reader,
        text: &str,
        how_many: usize,
        batch: &[BatchRecord],
    ) -> Result<ReadAlike, SearchError> {
        Search::read_alike(self, reader, text, how_many, batch)
    }
}

/// The consumer registered with an open design, holding its index and the definitions it was handed.
#[derive(Debug)]
pub struct Search {
    follower: Arc<Follower>,
}

/// Dropped, it lets go of the design on the dropping thread. The worker holds the follower only while it takes
/// lists in, but it may hold it last; without this, the design, and a store on disk with it, would be closed on the
/// worker's thread, which the program does not wait for and may be ending under (a store closed while the process
/// exits aborts it).
impl Drop for Search {
    fn drop(&mut self) {
        self.follower.let_go();
    }
}

impl Search {
    /// Open the index at `place` and register with `design` as its consumer that follows behind, from the commit
    /// number the index's last commit carried (detailed design 5, section 3, "Attaching, once"). Before the design
    /// is sealed. Reads no record; whether the index can be trusted is settled at the first list taken in or the
    /// first ask, which rebuild it if not. `views` answers the counts and the linked records.
    ///
    /// The design is whatever tells its followers of each commit, and the results whatever answers them (2026-12-23):
    /// `graph`'s open design and `views`' own in the program, and in a test the stand-ins those two modules ship.
    pub fn attach(
        design: &(impl TellsFollowers + Clone + 'static),
        definitions: Definitions,
        place: &IndexPlace,
        views: impl views::Results + 'static,
    ) -> Result<Search, SearchError> {
        let design = Arc::new(design.clone());
        Ok(Search {
            follower: Follower::attach(design, definitions, place, Box::new(views))?,
        })
    }

    /// Search `view` for `words`, of `record_type` when one is given, at most `limit` hits (detailed design 5,
    /// section 3, "Search"). `stop` ends a rebuild the ask has to make that runs past its call's time.
    pub fn search(
        &self,
        view: &dyn CommitView,
        words: &str,
        record_type: Option<&str>,
        limit: usize,
        stop: Option<&StopSignal>,
    ) -> Result<SearchResult, SearchError> {
        hits::search(&self.follower, view, words, record_type, limit, stop)
    }

    /// The records of every type that read like `text`, as of `reader`'s commit, at most `how_many`, highest score
    /// first, with `batch`'s own records scored as if they were in the index (choice T5). A view or a batch is
    /// given; for a batch, its records of types with full-text properties are `batch`.
    pub fn read_alike<R: Reader + ?Sized>(
        &self,
        reader: &R,
        text: &str,
        how_many: usize,
        batch: &[BatchRecord],
    ) -> Result<ReadAlike, SearchError> {
        near::read_alike(
            &self.follower,
            reader.commit_number(),
            text,
            how_many,
            batch,
        )
    }

    /// Take in what is ready, on this thread, and answer once the index has confirmed the store's last commit:
    /// the commit number it confirmed (detailed design 5, section 3, "Has the index confirmed the last commit").
    pub fn wait_confirmed(&self) -> Result<CommitNumber, SearchError> {
        self.follower.wait_confirmed()
    }

    /// Let go of the design, so that it can be taken apart: nothing more is taken in.
    pub fn let_go(&self) {
        self.follower.let_go();
    }

    /// How many times the index has been built again from a view since it was attached.
    pub fn rebuilds(&self) -> u64 {
        self.follower.rebuilds()
    }

    /// How many index commits have been made since it was attached.
    pub fn index_commits(&self) -> u64 {
        self.follower.index_commits()
    }

    /// The commit number the index's last commit carried, when the index is trusted.
    pub fn at(&self) -> Option<CommitNumber> {
        self.follower.at()
    }

    /// For tests: hold the worker back from this design while `held`, so its lists wait until an ask takes them
    /// in.
    pub fn hold(&self, held: bool) {
        self.follower.hold(held);
    }

    /// For tests: while `closed`, every list taken in, and every rebuild, stops at the gate with its writer open,
    /// and goes on when the gate is opened. No clock is read, so a check that uses it does not depend on how fast
    /// the machine is.
    pub fn gate(&self, closed: bool) {
        self.follower.gate(closed);
    }

    /// For tests: how many take-ins and rebuilds are stopped at the gate now.
    pub fn at_the_gate(&self) -> usize {
        self.follower.at_the_gate()
    }
}
