//! The tools as the program runs them: what they ask of the modules below ([`Below`]), asked of the real ones, and the list
//! of tools over those. Each function here is one ask handed on, and this file decides nothing:
//! `crates/host/tests/tested_alone.rs` holds it to that, and holds the module's other files to naming nothing real.

use std::sync::OnceLock;
use std::time::{Duration, Instant};

use exchange::{ExchangeError, ExportDocument, ImportReport};
use graph::{
    Batch, Beside, Change, ChangeList, Design, GraphError, Identity, StopSignal, View, WriterFacts,
};
use hub::finder::Finder;
use hub::flowdown::SentFrom;
use hub::pins::{Declaration, ExternalDependency, KeptOfOthers, UpstreamReport};
use kinds::Refused;
use kinds::common::definitions::{search_definitions, view_definitions};
use kinds::common::pin::{self, Pin};
use kinds::requirement::handoff::{self, ReceiveFromDesign, Received, SendToDesign, Sent};
use reconcile::{
    Failed, FilesAsked, FilesCompared, ObservedFile, ObservedOutcome, ObservedPath,
    ObservedTestFile, PathsCompared, RunAsked, RunCompared, Types, WhatTheKindsSay,
};
use search::{IndexPlace, Search, SearchError, SearchResult};
use store::{KeySpace, Place, Store, StoreStats};
use views::{Neighbour, Views, ViewsError};

use crate::assemble::Assembled;
use crate::below::{Below, Keeps, ToImport};
use crate::served::Tool;

/// The real modules below.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AsItRuns;

static SERVED: OnceLock<Vec<Tool>> = OnceLock::new();

/// Every served tool, in the order reflow2 listed them.
pub fn served_tools() -> &'static [Tool] {
    SERVED.get_or_init(crate::served::every_tool::<AsItRuns>)
}

/// One served tool, by name.
pub fn served_tool(name: &str) -> Option<&'static Tool> {
    crate::served::named(served_tools(), name)
}

/// The key spaces `graph` names, for `host` to open a store with (interface 1: "named by `graph`").
pub fn key_spaces() -> Vec<KeySpace> {
    graph::key_spaces()
}

/// Before `host` opens the store at `place` for writing: whether the design there is written under a schema version
/// this program knows, asked without writing anything, or the refusal in `graph`'s words. Any other fault is left for
/// the open itself to say.
pub fn look_first(place: &Place) -> Result<(), String> {
    Design::look_first(schema::the_schema(), place).map_err(|e| e.to_string())
}

/// A design put together from the store `host` opened at `place` ([`crate::assemble::put_together`]).
pub fn put_together(
    place: &Place,
    store: Store,
    new: Option<(String, String)>,
) -> Result<Assembled, String> {
    crate::assemble::put_together(place, store, new)
}

impl Below for AsItRuns {
    type Store = Store;
    type Design = Design;
    type View = View;
    type Batch = Batch;
    type Views = Views;
    type Search = Search;

    fn is_read_only(store: &Store) -> bool {
        store.is_read_only()
    }

    fn on_store(store: Store, new: Option<Identity>) -> Result<Design, GraphError> {
        Design::from_store(schema::the_schema(), store, new)
    }

    fn register_rules(design: &Design) -> Result<(), GraphError> {
        kinds::register_rules(design)
    }

    fn register_views(design: &Design) -> Result<Views, GraphError> {
        Views::register(design, view_definitions())
    }

    fn attach_search(
        design: &Design,
        place: &IndexPlace,
        views: Views,
    ) -> Result<Search, SearchError> {
        Search::attach(design, search_definitions(), place, views)
    }

    fn seal(design: &Design) {
        design.seal();
    }

    fn wait_confirmed(search: &Search) -> Result<(), SearchError> {
        search.wait_confirmed().map(|_| ())
    }

    fn let_go(search: &Search) {
        search.let_go();
    }

    fn into_store(design: Design) -> Option<Store> {
        design.into_store().ok()
    }

    fn identity(design: &Design) -> Identity {
        design.identity()
    }

    fn store_stats(design: &Design) -> StoreStats {
        design.store_stats()
    }

    fn view(design: &Design) -> View {
        design.view()
    }

    fn with_stop(view: &View, stop: StopSignal) -> View {
        view.with_stop(stop)
    }

    fn with_beside(view: &View, beside: Beside) -> View {
        view.with_beside(beside)
    }

    fn batch(design: &Design, wait: Duration, facts: WriterFacts) -> Result<Batch, GraphError> {
        design.batch(wait, facts)
    }

    fn set_stop(batch: &mut Batch, stop: StopSignal) {
        batch.set_stop(stop);
    }

    fn set_beside(batch: &mut Batch, beside: Beside) {
        batch.set_beside(beside);
    }

    fn commit(batch: Batch) -> Result<ChangeList, GraphError> {
        batch.commit().map(|receipt| receipt.changes)
    }

    fn discard(batch: Batch) {
        batch.discard();
    }

    fn before(batch: &Batch) -> &View {
        batch.view_before_writes()
    }

    fn paired_link_refusal(
        batch: &Batch,
        link_type: &str,
        from: &str,
        to: &str,
    ) -> Result<Option<GraphError>, GraphError> {
        batch.paired_link_refusal(link_type, from, to)
    }

    fn changes_so_far(batch: &Batch) -> Result<Vec<Change>, GraphError> {
        batch.changes_so_far()
    }

    fn mark_ran(batch: &mut Batch, name: &str) {
        batch.mark_ran(name);
    }

    fn set_name(batch: &mut Batch, name: &str) {
        batch.set_name(name);
    }

    fn made_since(view: &View, run: &str, record_type: &str) -> Result<Option<u64>, GraphError> {
        view.runs().map(|runs| runs.made_since(run, record_type))
    }

    fn neighbours(
        view: &View,
        id: &str,
        link_types: Option<&[String]>,
    ) -> Result<Vec<Neighbour>, ViewsError> {
        views::neighbours(view, id, link_types)
    }

    fn search(
        search: &Search,
        view: &View,
        words: &str,
        record_type: Option<&str>,
        limit: usize,
    ) -> Result<SearchResult, SearchError> {
        search.search(view, words, record_type, limit, None)
    }

    fn export(view: &View, id: &str, stamps: bool) -> Result<ExportDocument, ExchangeError> {
        exchange::export(view, id, stamps)
    }

    fn export_with_words_and_answers(
        view: &View,
        id: &str,
    ) -> Result<ExportDocument, ExchangeError> {
        exchange::export_with_words_and_answers(view, id)
    }

    fn import(
        design: &Design,
        import: ToImport<'_>,
        keeps: Keeps<'_>,
    ) -> Result<ImportReport, ExchangeError> {
        exchange::import(
            design,
            import.document,
            import.options,
            import.settling,
            keeps,
            import.facts,
            import.wait,
        )
    }

    fn external_dependency(
        batch: &mut Batch,
        pins: Vec<Pin>,
        others: &dyn Finder<View>,
        args: ExternalDependency,
    ) -> Result<Declaration, Refused> {
        hub::pins::external_dependency(
            batch,
            pins,
            others,
            exchange::fingerprint,
            |batch, pin| pin::declare(batch, pin),
            args,
        )
    }

    fn upstream_status(
        kept: KeptOfOthers,
        others: &dyn Finder<View>,
        arrived: Instant,
    ) -> Result<UpstreamReport, GraphError> {
        hub::pins::upstream_status(kept, others, exchange::fingerprint, arrived)
    }

    fn receive_from_design(
        batch: &mut Batch,
        here: &str,
        args: ReceiveFromDesign,
    ) -> Result<Received, Refused> {
        hub::flowdown::receive_from_design(
            batch,
            here,
            |batch, here, args| handoff::receive(batch, here, args),
            args,
        )
    }

    fn send_to_design(batch: &mut Batch, here: &str, args: SendToDesign) -> Result<Sent, Refused> {
        hub::flowdown::send_to_design(
            batch,
            here,
            &SentFrom {
                requirement: |batch, here, args| handoff::send(batch, here, args),
                decision: |batch, here, args| kinds::decision::send(batch, here, args),
            },
            args,
        )
    }

    fn compare_files(
        batch: &Batch,
        says: &dyn WhatTheKindsSay,
        types: &Types<'_>,
        observed: &[ObservedFile],
        asked: &FilesAsked,
    ) -> Result<FilesCompared, Failed> {
        reconcile::compare_files(batch, says, types, observed, asked)
    }

    fn compare_run(
        batch: &Batch,
        types: &Types<'_>,
        by_id: &[ObservedOutcome],
        by_file: &[ObservedTestFile],
        asked: &RunAsked,
    ) -> Result<RunCompared, Failed> {
        reconcile::compare_run(batch, types, by_id, by_file, asked)
    }

    fn compare_paths(
        view: &View,
        types: &Types<'_>,
        observed: &[ObservedPath],
        exclusions: &[String],
        swept_at: Option<&str>,
    ) -> Result<PathsCompared, Failed> {
        reconcile::compare_paths(view, types, observed, exclusions, swept_at)
    }
}
