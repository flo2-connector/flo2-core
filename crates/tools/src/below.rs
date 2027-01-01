//! What the tools ask of the modules below, where the ask opens, reads or writes a design or is work another module does
//! (detailed design 11, section 3, "What the tools ask of the modules below"). The rest of what they use of those modules is
//! plain: a value, a constant, or a function of its arguments alone.
//!
//! The program runs on [`crate::AsItRuns`], which asks the real modules and decides nothing. A test of a handler answers this
//! trait itself, over `graph`'s stand-in design, so what a tool makes of its arguments and of the answer it is given is
//! tested with nothing real below it.
//!
//! No function here takes `self`: a served tool is a plain function, kept in a list, and has nowhere to hold what it asks.

use std::fmt::Debug;
use std::time::{Duration, Instant};

use exchange::{Asks, ExchangeError, ExportDocument, ImportOptions, ImportReport, SettleRule};
use graph::{
    Beside, Change, ChangeList, CommitView, GraphError, Identity, StopSignal, Writer, WriterFacts,
};
use hub::finder::Finder;
use hub::pins::{Declaration, ExternalDependency, KeptOfOthers, UpstreamReport};
use kinds::Refused;
use kinds::common::pin::Pin;
use kinds::requirement::handoff::{ReceiveFromDesign, Received, SendToDesign, Sent};
use reconcile::{
    ChangedCompared, Failed, FilesAsked, FilesCompared, ObservedFile, ObservedOutcome,
    ObservedPath, ObservedTestFile, PathsCompared, RunAsked, RunCompared, Types, WhatTheKindsSay,
};
use search::{IndexPlace, ReadsAlike, SearchError, SearchResult};
use store::StoreStats;
use views::{Neighbour, Results, ViewsError};

mod of_checks;
mod of_kinds;
#[cfg(feature = "planning")]
mod of_planning;
#[cfg(not(feature = "planning"))]
#[path = "below/without_planning.rs"]
mod of_planning;
#[cfg(feature = "sysml")]
mod of_sysml;
#[cfg(not(feature = "sysml"))]
#[path = "below/without_sysml.rs"]
mod of_sysml;

pub use of_checks::{Checks, ReadsReasoning};
pub use of_kinds::Kinds;
pub use of_planning::Plans;
pub use of_sysml::Translates;

/// What an import is asked: the document, how it is to be read, and who asks.
#[derive(Debug)]
pub struct ToImport<'a> {
    /// The document.
    pub document: &'a ExportDocument,
    /// How it is to be read.
    pub options: ImportOptions,
    /// Which stored values settle intent, as `kinds` states them.
    pub settling: &'a [SettleRule],
    /// Who writes.
    pub facts: WriterFacts,
    /// How long the design is waited for.
    pub wait: Duration,
}

/// What the tools ask of the modules below them.
pub trait Below: Checks + Kinds + Plans + Translates + Debug + Sized + 'static {
    /// An open store.
    type Store: Debug;
    /// An open design (`graph`).
    type Design: Debug;
    /// A read view of it.
    type View: CommitView + Debug;
    /// A write batch of it.
    type Batch: Writer + Debug;
    /// The results kept current from each commit (`views`).
    type Views: Results + Clone + Debug;
    /// The text index (`search`).
    type Search: ReadsAlike + Debug;

    // A design put together, read, written and taken apart.

    /// Whether the store was opened for reading only.
    fn is_read_only(store: &Self::Store) -> bool;

    /// A design on `store`; `new` is the id and name of one just made.
    fn on_store(store: Self::Store, new: Option<Identity>) -> Result<Self::Design, GraphError>;

    /// Register the kinds' rules with a design.
    fn register_rules(design: &Self::Design) -> Result<(), GraphError>;

    /// Register the kept results with a design.
    fn register_views(design: &Self::Design) -> Result<Self::Views, GraphError>;

    /// Attach the text index, kept at `place`, to a design.
    fn attach_search(
        design: &Self::Design,
        place: &IndexPlace,
        views: Self::Views,
    ) -> Result<Self::Search, SearchError>;

    /// Fix what was registered: nothing is registered after it.
    fn seal(design: &Self::Design);

    /// Wait until the text index has taken in the last commit.
    fn wait_confirmed(search: &Self::Search) -> Result<(), SearchError>;

    /// Have the text index let go of the design.
    fn let_go(search: &Self::Search);

    /// The store of a design nothing else holds; `None` while something does.
    fn into_store(design: Self::Design) -> Option<Self::Store>;

    /// The design's id and name.
    fn identity(design: &Self::Design) -> Identity;

    /// The version of the schema its store was made under.
    fn made_under(design: &Self::Design) -> Option<u32>;

    /// What the design's store reports of itself.
    fn store_stats(design: &Self::Design) -> StoreStats;

    /// The design as it stands.
    fn view(design: &Self::Design) -> Self::View;

    /// The view with a stop signal around it.
    fn with_stop(view: &Self::View, stop: StopSignal) -> Self::View;

    /// The view with `beside` beside it.
    fn with_beside(view: &Self::View, beside: Beside) -> Self::View;

    /// The one write batch, waited for up to `wait`.
    fn batch(
        design: &Self::Design,
        wait: Duration,
        facts: WriterFacts,
    ) -> Result<Self::Batch, GraphError>;

    /// Put a stop signal around a batch and the view it writes over.
    fn set_stop(batch: &mut Self::Batch, stop: StopSignal);

    /// Put `beside` beside a batch and the view it writes over.
    fn set_beside(batch: &mut Self::Batch, beside: Beside);

    /// Commit a batch, whole or not at all.
    fn commit(batch: Self::Batch) -> Result<ChangeList, GraphError>;

    /// Let a batch go, with nothing of it written.
    fn discard(batch: Self::Batch);

    /// The view of the commit a batch writes over.
    fn before(batch: &Self::Batch) -> &Self::View;

    /// What a batch has changed so far, as its commit would list it.
    fn changes_so_far(batch: &Self::Batch) -> Result<Vec<Change>, GraphError>;

    /// Why putting this link would be refused as the copy of a record's property that disagrees with it, or `None`. Nothing
    /// is written.
    fn paired_link_refusal(
        batch: &Self::Batch,
        link_type: &str,
        from: &str,
        to: &str,
    ) -> Result<Option<GraphError>, GraphError>;

    /// Mark in a batch that the run of this name ran.
    fn mark_ran(batch: &mut Self::Batch, name: &str);

    /// Give the design another name, in a batch.
    fn set_name(batch: &mut Self::Batch, name: &str);

    /// How many records of a type were made since the run of this name last ran; `None` when it never ran.
    fn made_since(
        view: &Self::View,
        run: &str,
        record_type: &str,
    ) -> Result<Option<u64>, GraphError>;

    // Of `views` and `search`.

    /// The records linked to `id`, along `link_types` when they are given.
    fn neighbours(
        view: &Self::View,
        id: &str,
        link_types: Option<&[String]>,
    ) -> Result<Vec<Neighbour>, ViewsError>;

    /// The records whose text matches `words`.
    fn search(
        search: &Self::Search,
        view: &Self::View,
        words: &str,
        record_type: Option<&str>,
        limit: usize,
    ) -> Result<SearchResult, SearchError>;

    // Of `exchange`.

    /// A design as a document, with the times its records carry when `stamps` is asked.
    fn export(view: &Self::View, id: &str, stamps: bool) -> Result<ExportDocument, ExchangeError>;

    /// The same with every time, the two reflow2 does not know included.
    fn export_with_words_and_answers(
        view: &Self::View,
        id: &str,
    ) -> Result<ExportDocument, ExchangeError>;

    /// Say in an export who each record and link was last written for.
    fn name_last_writers(
        view: &Self::View,
        document: &mut ExportDocument,
    ) -> Result<(), ExchangeError>;

    /// Import a document, whole or not at all, asking `asks` before anything is read into the batch and of what each
    /// record held.
    fn import(
        design: &Self::Design,
        import: ToImport<'_>,
        asks: Asks<'_>,
    ) -> Result<ImportReport, ExchangeError>;

    // Of `hub`, handed what `kinds` writes and `exchange` works out.

    /// Declare what this design keeps of another.
    fn external_dependency(
        batch: &mut Self::Batch,
        pins: Vec<Pin>,
        others: &dyn Finder<Self::View>,
        args: ExternalDependency,
    ) -> Result<Declaration, Refused>;

    /// How each design this one keeps something of has moved since.
    fn upstream_status(
        kept: KeptOfOthers,
        others: &dyn Finder<Self::View>,
        arrived: Instant,
    ) -> Result<UpstreamReport, GraphError>;

    /// Hold intent another design sent.
    fn receive_from_design(
        batch: &mut Self::Batch,
        here: &str,
        args: ReceiveFromDesign,
    ) -> Result<Received, Refused>;

    /// Record where intent of this design went.
    fn send_to_design(
        batch: &mut Self::Batch,
        here: &str,
        args: SendToDesign,
    ) -> Result<Sent, Refused>;

    // Of `reconcile`.

    /// Compare the files a caller saw with what a batch holds of them.
    fn compare_files(
        batch: &Self::Batch,
        says: &dyn WhatTheKindsSay,
        types: &Types<'_>,
        observed: &[ObservedFile],
        asked: &FilesAsked,
    ) -> Result<FilesCompared, Failed>;

    /// Say what stands behind the files that changed since the version of its source the design describes.
    fn compare_changed(
        batch: &Self::Batch,
        says: &dyn WhatTheKindsSay,
        types: &Types<'_>,
        changed: &[String],
    ) -> Result<ChangedCompared, Failed>;

    /// Compare what a run found with the checks a batch holds.
    fn compare_run(
        batch: &Self::Batch,
        types: &Types<'_>,
        by_id: &[ObservedOutcome],
        by_file: &[ObservedTestFile],
        asked: &RunAsked,
    ) -> Result<RunCompared, Failed>;

    /// Compare the paths a caller swept with the files the design holds.
    fn compare_paths(
        view: &Self::View,
        types: &Types<'_>,
        observed: &[ObservedPath],
        exclusions: &[String],
        swept_at: Option<&str>,
    ) -> Result<PathsCompared, Failed>;
}
