//! The tools as the program runs them: what they ask of the modules below ([`Below`]), asked of the real ones, and the list
//! of tools over those. Each function here is one ask handed on, and this file decides nothing:
//! `crates/host/tests/tested_alone.rs` holds it to that, and holds the module's other files to naming nothing real.

use std::sync::OnceLock;
use std::time::{Duration, Instant};

use exchange::{ExchangeError, ExportDocument, ImportReport};
use graph::dates::ClaimAge;
use graph::{
    Batch, Beside, Change, ChangeList, CommitView, Design, GraphError, Identity, Link, Properties,
    Reader, Record, StopSignal, View, Writer, WriterFacts,
};
use hub::finder::Finder;
use hub::flowdown::SentFrom;
use hub::pins::{Declaration, ExternalDependency, KeptOfOthers, UpstreamReport};
use kinds::common::definitions::{search_definitions, view_definitions};
use kinds::common::pin::{self, Pin};
use kinds::requirement::handoff::{self, ReceiveFromDesign, Received, SendToDesign, Sent};
use kinds::{
    Refused, artifact, capability, change_event, claims, common, component, constraint, decision,
    epoch, finding, interface, project_start, question, requirement, typed_links, verification,
};
use reconcile::{
    Failed, FilesAsked, FilesCompared, ObservedFile, ObservedOutcome, ObservedPath,
    ObservedTestFile, PathsCompared, RunAsked, RunCompared, Types, WhatTheKindsSay,
};
use search::{IndexPlace, ReadsAlike, Search, SearchError, SearchResult};
use store::{KeySpace, Place, Store, StoreStats};
use views::{Neighbour, Results, Views, ViewsError};

use crate::assemble::Assembled;
use crate::below::{Below, Keeps, Kinds, ToImport};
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

impl Kinds for AsItRuns {
    type Keeping = common::keep_prior::BeforeAnImport;

    fn keep_before_an_import(
        keeping: &mut common::keep_prior::BeforeAnImport,
        batch: &mut dyn Writer,
        prior: &Record,
        now: &Properties,
    ) -> Result<common::keep_prior::Kept, GraphError> {
        keeping.keep(batch, prior, now)
    }

    fn built_reading(
        views: &dyn Results,
        view: &dyn CommitView,
        component_id: &str,
    ) -> Result<artifact::BuiltReading, ViewsError> {
        artifact::built_reading(views, view, component_id)
    }

    fn set_artifact_checksums(
        batch: &mut dyn Writer,
        args: artifact::checksums::SetChecksums,
    ) -> Result<artifact::checksums::Checksums, Refused> {
        artifact::checksums::set_artifact_checksums(batch, args)
    }

    fn mark_confirmed(
        batch: &mut dyn Writer,
        artifact_id: &str,
        at: &str,
    ) -> Result<bool, Refused> {
        artifact::drift::mark_confirmed(batch, artifact_id, at)
    }

    fn record_drift_event(
        batch: &mut dyn Writer,
        event: &artifact::drift::DriftEvent<'_>,
    ) -> Result<bool, Refused> {
        artifact::drift::record_drift_event(batch, event)
    }

    fn add_artifact(
        batch: &mut dyn Writer,
        args: artifact::register::AddArtifact,
        nulled: &[String],
    ) -> Result<artifact::register::Added, Refused> {
        artifact::register::add_artifact(batch, args, nulled)
    }

    fn link_artifact(
        batch: &mut dyn Writer,
        args: artifact::register::LinkArtifact,
        target_type: &str,
    ) -> Result<artifact::register::Linked, Refused> {
        artifact::register::link_artifact(batch, args, target_type)
    }

    fn realizes(
        batch: &mut dyn Writer,
        artifact_id: &str,
        target_type: &str,
        target_id: &str,
        completeness: Option<&str>,
        conformance: Option<&str>,
    ) -> Result<Properties, GraphError> {
        artifact::register::realizes(
            batch,
            artifact_id,
            target_type,
            target_id,
            completeness,
            conformance,
        )
    }

    fn add_capability(
        batch: &mut dyn Writer,
        search: &dyn ReadsAlike,
        args: capability::AddCapability,
        nulled: &[String],
    ) -> Result<capability::Added, Refused> {
        capability::add(batch, search, args, nulled)
    }

    fn set_capability_status(
        batch: &mut dyn Writer,
        args: capability::SetCapabilityStatus,
    ) -> Result<capability::StatusMoved, Refused> {
        capability::set_status(batch, args)
    }

    fn add_change_event(
        batch: &mut dyn Writer,
        args: change_event::AddChangeEvent,
        nulled: &[String],
    ) -> Result<change_event::ChangeAdded, Refused> {
        change_event::add_change_event(batch, args, nulled)
    }

    fn snapshot_before_change(
        batch: &mut dyn Writer,
        args: change_event::SnapshotBeforeChange,
    ) -> Result<change_event::Recorded, Refused> {
        change_event::snapshot_before_change(batch, args)
    }

    fn claim_region(
        batch: &mut dyn Writer,
        claim: &claims::ClaimRegion<'_>,
        liveness: &dyn Fn(&str) -> claims::Liveness,
    ) -> Result<claims::Claim, Refused> {
        claims::claim_region(batch, claim, liveness)
    }

    fn release_claim(
        batch: &mut dyn Writer,
        contributor_id: &str,
        seed_id: &str,
    ) -> Result<bool, Refused> {
        claims::release_claim(batch, contributor_id, seed_id)
    }

    fn claim_age(
        reader: &dyn Reader,
        record: &Record,
        today: &str,
    ) -> Result<ClaimAge, GraphError> {
        common::claim_age::claim_age(reader, record, today)
    }

    fn kept_references(reader: &dyn Reader) -> Result<Vec<(String, String, String)>, GraphError> {
        common::design_reference::kept_references(reader)
    }

    fn references(
        reader: &dyn Reader,
    ) -> Result<Vec<common::design_reference::Reference>, GraphError> {
        common::design_reference::references(reader)
    }

    fn revise_or_create(
        batch: &mut dyn Writer,
        record_type: &str,
        id: &str,
        set: Properties,
    ) -> Result<Option<Record>, GraphError> {
        common::fields::revise_or_create(batch, record_type, id, set)
    }

    fn preserve_prior(
        batch: &mut dyn Writer,
        prior: &Record,
        now: &Properties,
    ) -> Result<(), GraphError> {
        common::keep_prior::preserve_prior(batch, prior, now)
    }

    fn revision_of(
        reader: &dyn Reader,
        prior: &Record,
        now: &Properties,
    ) -> Result<common::keep_prior::Revision, GraphError> {
        common::keep_prior::revision_of(reader, prior, now)
    }

    fn approver_must_exist(
        batch: &dyn Writer,
        approver: Option<&str>,
        tool: &str,
    ) -> Result<Result<(), String>, GraphError> {
        common::owners_word::approver_must_exist(batch, approver, tool)
    }

    fn owner_can_settle(batch: &dyn Writer) -> Result<bool, GraphError> {
        common::owners_word::owner_can_settle(batch)
    }

    fn require_contributor(
        reader: &dyn Reader,
        id: &str,
        tool: &str,
        verb: &str,
    ) -> Result<Result<(), String>, GraphError> {
        common::owners_word::require_contributor(reader, id, tool, verb)
    }

    fn sign_as_approver(
        batch: &mut dyn Writer,
        record_type: &str,
        id: &str,
        approver: Option<&str>,
        acted_at: Option<&str>,
    ) -> Result<Result<(), String>, GraphError> {
        common::owners_word::sign_as_approver(batch, record_type, id, approver, acted_at)
    }

    fn interfaces_not_here(
        reader: &dyn Reader,
        pin: &common::pin::Pin,
    ) -> Result<Vec<String>, GraphError> {
        common::pin::interfaces_not_here(reader, pin)
    }

    fn pins(reader: &dyn Reader) -> Result<Vec<common::pin::Pin>, GraphError> {
        common::pin::pins(reader)
    }

    fn first_type_holding(reader: &dyn Reader, id: &str) -> Result<Option<String>, GraphError> {
        common::resolve::first_type_holding(reader, id)
    }

    fn resolve(
        reader: &dyn Reader,
        given: Option<&str>,
        id: &str,
        field: &str,
    ) -> Result<String, common::resolve::Unresolved> {
        common::resolve::resolve(reader, given, id, field)
    }

    fn is_an_agent(reader: &dyn Reader, id: &str) -> Result<bool, GraphError> {
        common::who_acted::is_an_agent(reader, id)
    }

    fn on_link(
        reader: &dyn Reader,
        link: &Link,
    ) -> Result<Option<common::who_acted::WhoActed>, GraphError> {
        common::who_acted::on_link(reader, link)
    }

    fn on_record(
        reader: &dyn Reader,
        record: &Record,
    ) -> Result<Option<common::who_acted::WhoActed>, GraphError> {
        common::who_acted::on_record(reader, record)
    }

    fn add_component(
        batch: &mut dyn Writer,
        search: &dyn ReadsAlike,
        args: component::AddComponent,
        nulled: &[String],
    ) -> Result<component::Added, Refused> {
        component::add(batch, search, args, nulled)
    }

    fn add_constraint(
        batch: &mut dyn Writer,
        search: &dyn ReadsAlike,
        args: constraint::AddConstraint,
        nulled: &[String],
    ) -> Result<constraint::Added, Refused> {
        constraint::add(batch, search, args, nulled)
    }

    fn record_acknowledgement(
        batch: &mut dyn Writer,
        ack: &decision::acknowledge::Acknowledge,
    ) -> Result<String, Refused> {
        decision::acknowledge::record_acknowledgement(batch, ack)
    }

    fn add_decision(
        batch: &mut dyn Writer,
        search: &dyn ReadsAlike,
        this_design: &str,
        args: decision::AddDecision,
        nulled: &[String],
    ) -> Result<decision::DecisionAdded, Refused> {
        decision::add(batch, search, this_design, args, nulled)
    }

    fn discontinued(
        views: &dyn Results,
        view: &dyn CommitView,
        id: &str,
    ) -> Result<bool, ViewsError> {
        decision::discontinued(views, view, id)
    }

    fn set_quality_target(
        batch: &mut dyn Writer,
        args: decision::SetQualityTarget,
    ) -> Result<Record, Refused> {
        decision::set_quality_target(batch, args)
    }

    fn set_decision_status(
        batch: &mut dyn Writer,
        args: decision::SetDecisionStatus,
    ) -> Result<decision::StatusMoved, Refused> {
        decision::set_status(batch, args)
    }

    fn add_epoch(
        batch: &mut dyn Writer,
        args: epoch::AddEpoch,
        nulled: &[String],
        planned: bool,
    ) -> Result<epoch::Written, Refused> {
        epoch::add(batch, args, nulled, planned)
    }

    fn add_release(
        batch: &mut dyn Writer,
        args: epoch::AddRelease,
        nulled: &[String],
    ) -> Result<epoch::Written, Refused> {
        epoch::add_release(batch, args, nulled)
    }

    fn close_increment(
        batch: &mut dyn Writer,
        args: epoch::close::CloseIncrement,
        unfinished: &epoch::close::Unfinished,
    ) -> Result<epoch::close::Closed, Refused> {
        epoch::close::close(batch, args, unfinished)
    }

    fn includes_all(
        batch: &mut dyn Writer,
        args: epoch::includes_all::IncludesAll,
    ) -> Result<epoch::includes_all::Manifest, Refused> {
        epoch::includes_all::includes_all(batch, args)
    }

    fn plan_epoch(
        batch: &mut dyn Writer,
        args: epoch::AddEpoch,
        nulled: &[String],
        steps: Vec<epoch::plan::Step>,
    ) -> Result<epoch::plan::Planned, Refused> {
        epoch::plan::plan(batch, args, nulled, steps)
    }

    fn record_finding(
        batch: &mut dyn Writer,
        args: finding::RecordFinding,
        nulled: &[String],
    ) -> Result<finding::Recorded, Refused> {
        finding::record(batch, args, nulled)
    }

    fn add_interface(
        batch: &mut dyn Writer,
        search: &dyn ReadsAlike,
        args: interface::AddInterface,
        nulled: &[String],
    ) -> Result<interface::Added, Refused> {
        interface::add(batch, search, args, nulled)
    }

    fn set_interface_spec(
        batch: &mut dyn Writer,
        args: interface::SetInterfaceSpec,
    ) -> Result<Record, Refused> {
        interface::set_spec(batch, args)
    }

    fn genesis(
        batch: &mut dyn Writer,
        args: project_start::Genesis,
    ) -> Result<project_start::Started, Refused> {
        project_start::genesis(batch, args)
    }

    fn set_closure_criterion(
        batch: &mut dyn Writer,
        args: project_start::SetClosureCriterion,
    ) -> Result<Record, Refused> {
        project_start::set_closure_criterion(batch, args)
    }

    fn answer_question(
        batch: &mut dyn Writer,
        named: &str,
        args: question::AnswerQuestion,
    ) -> Result<question::Answered, Refused> {
        question::answer(batch, named, args)
    }

    fn ask_question(
        batch: &mut dyn Writer,
        args: question::AskQuestion,
    ) -> Result<question::Asked, Refused> {
        question::ask(batch, args)
    }

    fn record_put_for_finding(
        batch: &mut dyn Writer,
        put: &question::PutForFinding,
    ) -> Result<String, Refused> {
        question::record_put_for_finding(batch, put)
    }

    fn add_requirement(
        batch: &mut dyn Writer,
        search: &dyn ReadsAlike,
        args: requirement::AddRequirement,
        nulled: &[String],
    ) -> Result<requirement::Added, Refused> {
        requirement::add(batch, search, args, nulled)
    }

    fn received(reader: &dyn Reader) -> Result<Vec<requirement::handoff::Received>, GraphError> {
        requirement::handoff::received(reader)
    }

    fn sent(reader: &dyn Reader) -> Result<Vec<requirement::handoff::Sent>, GraphError> {
        requirement::handoff::sent(reader)
    }

    fn set_requirement_lineage(
        batch: &mut dyn Writer,
        args: requirement::SetRequirementLineage,
    ) -> Result<Record, Refused> {
        requirement::set_lineage(batch, args)
    }

    fn set_requirement_status(
        batch: &mut dyn Writer,
        args: requirement::SetRequirementStatus,
    ) -> Result<requirement::StatusMoved, Refused> {
        requirement::set_status(batch, args)
    }

    fn draw_edges(
        batch: &mut dyn Writer,
        items: &[typed_links::draw::Item],
        unfit: &[Option<String>],
        check_only: bool,
    ) -> Result<typed_links::draw::Drawn, Refused> {
        typed_links::draw::draw_edges(batch, items, unfit, check_only)
    }

    fn authored_by(
        batch: &mut dyn Writer,
        args: typed_links::govern::AuthoredBy,
    ) -> Result<Link, Refused> {
        typed_links::govern::authored_by(batch, args)
    }

    fn governed_by(
        batch: &mut dyn Writer,
        args: typed_links::govern::GovernedBy,
    ) -> Result<typed_links::govern::Governed, Refused> {
        typed_links::govern::governed_by(batch, args)
    }

    fn reference_target(
        reader: &dyn Reader,
        id: &str,
    ) -> Result<Option<(String, String)>, GraphError> {
        typed_links::reference_target(reader, id)
    }

    fn review_relations(
        batch: &mut dyn Writer,
        this_design: &str,
        args: typed_links::review::Review,
    ) -> Result<typed_links::review::Reviewed, Refused> {
        typed_links::review::review(batch, this_design, args)
    }

    fn schedule_accepted(
        batch: &mut dyn Writer,
        item_type: &str,
        item_id: &str,
        epoch_id: &str,
    ) -> Result<(), Refused> {
        typed_links::schedule::schedule_accepted(batch, item_type, item_id, epoch_id)
    }

    fn add_inference(
        batch: &mut dyn Writer,
        args: &typed_links::step::AddInference,
        nulled: &[String],
        says_both: &dyn Fn(&Record) -> bool,
    ) -> Result<typed_links::step::StepWritten, Refused> {
        typed_links::step::write(batch, args, nulled, says_both)
    }

    fn add_verification(
        batch: &mut dyn Writer,
        args: verification::AddVerification,
        nulled: &[String],
        reads: &dyn Fn(&dyn Reader, &str) -> Result<String, Refused>,
    ) -> Result<verification::Added, Refused> {
        verification::add(batch, args, nulled, reads)
    }

    fn mark_drift_resolved(batch: &mut dyn Writer, event_id: &str) -> Result<bool, Refused> {
        verification::reconciled::mark_drift_resolved(batch, event_id)
    }

    fn stamp_compared(
        batch: &mut dyn Writer,
        verification_id: &str,
        outcome: &str,
        at: Option<&str>,
    ) -> Result<bool, Refused> {
        verification::reconciled::stamp_compared(batch, verification_id, outcome, at)
    }

    fn set_verification_status(
        batch: &mut dyn Writer,
        args: verification::SetVerificationStatus,
    ) -> Result<verification::StatusMoved, Refused> {
        verification::set_status(batch, args)
    }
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
