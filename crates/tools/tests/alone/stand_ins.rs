//! What stands in for the modules below `tools` ([`Below`]): a store that is what a design holds, `graph`'s stand-in design,
//! its view and its batch, `views`' and `search`'s stand-ins, and answers a test writes out for the rest.
//!
//! A served tool is a plain function and has nowhere to hold what it asks, so what was asked and what is answered are kept
//! for the thread a test runs on: each test runs on its own.

use std::any::Any;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use exchange::{Asks, ExchangeError, ExportDocument, ImportReport};
use graph::stand_in::{StandInBatch, StandInDesign, StandInReader};
use graph::{
    Beside, Change, ChangeList, GraphError, Identity, ReadCounter, StopSignal, WriterFacts,
};
use hub::finder::{Finder, Held, Members, NotFound};
use hub::pins::{Declaration, ExternalDependency, KeptOfOthers, UpstreamReport};
use kinds::Refused;
use kinds::common::pin::Pin;
use kinds::requirement::handoff::{ReceiveFromDesign, Received, SendToDesign, Sent};
use reconcile::{
    ChangedCompared, Failed, FilesAsked, FilesCompared, ObservedFile, ObservedOutcome,
    ObservedPath, ObservedTestFile, PathsCompared, RunAsked, RunCompared, Types, WhatTheKindsSay,
};
use search::stand_in::StandInSearch;
use search::{BatchRecord, Hit, IndexPlace, ReadAlike, ReadsAlike, SearchError, SearchResult};
use serde_json::{Value, json};
use store::StoreStats;
use tools::answer::{Answer, Reply};
use tools::assemble::Assembled;
use tools::below::{Below, ToImport};
use tools::served::{Files, Given, Handler, Opened, Tool};
use views::stand_in::StandInResults;
use views::{Direction, Neighbour, ViewsError};

/// What the modules below were asked, and what they answer.
#[derive(Default)]
struct Script {
    said: Vec<String>,
    fails: BTreeMap<&'static str, &'static str>,
    hits: Vec<Hit>,
    files: Option<FilesCompared>,
    run: Option<RunCompared>,
    paths: Option<PathsCompared>,
    imported: ImportReport,
    made_since: BTreeMap<String, u64>,
    out_of_step: BTreeMap<String, &'static str>,
    answers: BTreeMap<&'static str, Box<dyn Any>>,
}

thread_local! {
    static SCRIPT: RefCell<Script> = RefCell::default();
}

fn scripted<T>(with: impl FnOnce(&mut Script) -> T) -> T {
    SCRIPT.with(|script| with(&mut script.borrow_mut()))
}

/// Everything asked since this was last read, in order.
pub fn asked() -> Vec<String> {
    scripted(|s| std::mem::take(&mut s.said))
}

/// From now on the ask of this name fails with these words.
pub fn fails(ask: &'static str, words: &'static str) {
    scripted(|s| s.fails.insert(ask, words));
}

/// The ask of this name is answered again.
pub fn no_longer_fails(ask: &str) {
    scripted(|s| s.fails.remove(ask));
}

/// A search finds these.
pub fn finds(hits: Vec<Hit>) {
    scripted(|s| s.hits = hits);
}

/// The registered files compare so.
pub fn files_compare(compared: FilesCompared) {
    scripted(|s| s.files = Some(compared));
}

/// What a run found compares so.
pub fn run_compares(compared: RunCompared) {
    scripted(|s| s.run = Some(compared));
}

/// The paths swept compare so.
pub fn paths_compare(compared: PathsCompared) {
    scripted(|s| s.paths = Some(compared));
}

/// An import comes to this.
pub fn import_comes_to(report: ImportReport) {
    scripted(|s| s.imported = report);
}

/// So many records were made since the run of this name.
pub fn made_since(run: &str, n: u64) {
    scripted(|s| s.made_since.insert(run.to_string(), n));
}

/// A link that starts at this record would be the copy of a property that says otherwise, in these words.
pub fn out_of_step(from: &str, words: &'static str) {
    scripted(|s| s.out_of_step.insert(from.to_string(), words));
}

/// From now on the ask of this name is answered with this.
pub fn answers<T: 'static>(ask: &'static str, answer: T) {
    scripted(|s| s.answers.insert(ask, Box::new(answer)));
}

/// This ask is answered with nothing again.
pub fn no_answer(ask: &str) {
    scripted(|s| s.answers.remove(ask));
}

/// What a test wrote out as the answer of this ask, if it did.
pub fn the_answer<T: Clone + 'static>(ask: &'static str) -> Option<T> {
    scripted(|s| {
        let answer = s.answers.get(ask)?;
        let answer = answer.downcast_ref::<T>();
        Some(
            answer
                .unwrap_or_else(|| panic!("the answer of {ask} is of another type"))
                .clone(),
        )
    })
}

/// Note an ask, and say the words it is to fail with, if it is.
pub fn told(ask: &'static str, of: &str) -> Result<(), &'static str> {
    scripted(|s| {
        s.said.push(format!("{ask} {of}").trim_end().to_string());
        s.fails.get(ask).map_or(Ok(()), |words| Err(*words))
    })
}

pub fn stored(ask: &'static str, of: &str) -> Result<(), GraphError> {
    told(ask, of).map_err(|words| GraphError::Storage(words.into()))
}

pub fn refusable(ask: &'static str, of: &str) -> Result<(), Refused> {
    told(ask, of).map_err(|words| Refused::Refusal(words.into()))
}

/// The modules below, stood in for.
#[derive(Debug, Clone, Copy)]
pub struct StandsIn;

/// A store: what the design on it holds.
#[derive(Debug)]
pub struct Shelf {
    pub holds: StandInReader,
    pub read_only: bool,
}

/// An open design: `graph`'s stand-in, and its name.
#[derive(Debug)]
pub struct Open {
    pub design: StandInDesign,
    pub identity: Mutex<Identity>,
}

/// The text index: `search`'s stand-in for the one ask a kind makes, and where it is kept.
#[derive(Debug)]
pub struct Index {
    alike: StandInSearch,
    pub place: IndexPlace,
}

impl ReadsAlike for Index {
    fn read_alike(
        &self,
        reader: &dyn graph::Reader,
        text: &str,
        how_many: usize,
        batch: &[BatchRecord],
    ) -> Result<ReadAlike, SearchError> {
        self.alike.read_alike(reader, text, how_many, batch)
    }
}

impl Below for StandsIn {
    type Store = Shelf;
    type Design = Open;
    type View = StandInReader;
    type Batch = StandInBatch;
    type Views = StandInResults;
    type Search = Index;

    fn is_read_only(store: &Shelf) -> bool {
        store.read_only
    }

    fn on_store(store: Shelf, new: Option<Identity>) -> Result<Open, GraphError> {
        let identity = new.unwrap_or_else(|| Identity::new("the-stored-id", "the stored name"));
        stored("on_store", &identity.id)?;
        Ok(Open {
            design: StandInDesign::new(&identity.id, store.holds),
            identity: Mutex::new(identity),
        })
    }

    fn register_rules(_design: &Open) -> Result<(), GraphError> {
        stored("register_rules", "")
    }

    fn register_views(_design: &Open) -> Result<StandInResults, GraphError> {
        stored("register_views", "")?;
        let definitions = kinds::common::definitions::view_definitions();
        Ok(StandInResults::new().with_definitions(definitions))
    }

    fn attach_search(
        _design: &Open,
        place: &IndexPlace,
        _views: StandInResults,
    ) -> Result<Index, SearchError> {
        told("attach_search", "").map_err(|words| SearchError::Index(words.into()))?;
        Ok(Index {
            alike: StandInSearch::over(&["Requirement".to_string()]),
            place: place.clone(),
        })
    }

    fn seal(_design: &Open) {
        let _ = told("seal", "");
    }

    fn wait_confirmed(_search: &Index) -> Result<(), SearchError> {
        told("wait_confirmed", "").map_err(|words| SearchError::Index(words.into()))
    }

    fn let_go(_search: &Index) {
        let _ = told("let_go", "");
    }

    fn into_store(design: Open) -> Option<Shelf> {
        told("into_store", "").ok()?;
        Some(Shelf {
            holds: design.design.view().with_counter(ReadCounter::default()),
            read_only: false,
        })
    }

    fn identity(design: &Open) -> Identity {
        design.identity.lock().unwrap().clone()
    }

    fn made_under(_design: &Open) -> Option<u32> {
        Some(schema::the_schema().version())
    }

    fn store_stats(design: &Open) -> StoreStats {
        StoreStats {
            views_held: 1,
            oldest_view_age: None,
            values_copied_out: design.design.counter().total(),
            keys_passed_over: 1_000,
        }
    }

    fn view(design: &Open) -> StandInReader {
        design.design.view().with_counter(design.design.counter())
    }

    fn with_stop(view: &StandInReader, stop: StopSignal) -> StandInReader {
        view.with_stop(stop)
    }

    fn with_beside(view: &StandInReader, beside: Beside) -> StandInReader {
        view.with_beside(beside)
    }

    fn batch(
        design: &Open,
        wait: Duration,
        facts: WriterFacts,
    ) -> Result<StandInBatch, GraphError> {
        stored("batch", "")?;
        design.design.batch(wait, facts)
    }

    fn set_stop(batch: &mut StandInBatch, stop: StopSignal) {
        batch.set_stop(stop);
    }

    fn set_beside(batch: &mut StandInBatch, beside: Beside) {
        batch.set_beside(beside);
    }

    fn commit(batch: StandInBatch) -> Result<ChangeList, GraphError> {
        stored("commit", "")?;
        batch.commit().map(|receipt| receipt.changes)
    }

    fn discard(batch: StandInBatch) {
        let _ = told("discard", "");
        batch.discard();
    }

    fn before(batch: &StandInBatch) -> &StandInReader {
        batch.view_before_writes()
    }

    fn paired_link_refusal(
        _: &StandInBatch,
        link_type: &str,
        from: &str,
        to: &str,
    ) -> Result<Option<GraphError>, GraphError> {
        stored("paired_link_refusal", &format!("{link_type} {from} {to}"))?;
        Ok(scripted(|s| {
            let words = s.out_of_step.get(from);
            words.map(|words| GraphError::refused(*words))
        }))
    }

    fn changes_so_far(batch: &StandInBatch) -> Result<Vec<Change>, GraphError> {
        stored("changes_so_far", "")?;
        Ok(batch.changes_so_far())
    }

    fn mark_ran(_batch: &mut StandInBatch, name: &str) {
        let _ = told("mark_ran", name);
    }

    fn set_name(_batch: &mut StandInBatch, name: &str) {
        let _ = told("set_name", name);
    }

    fn made_since(
        _view: &StandInReader,
        run: &str,
        record_type: &str,
    ) -> Result<Option<u64>, GraphError> {
        stored("made_since", &format!("{run} {record_type}"))?;
        Ok(scripted(|s| s.made_since.get(run).copied()))
    }

    fn neighbours(
        view: &StandInReader,
        id: &str,
        link_types: Option<&[String]>,
    ) -> Result<Vec<Neighbour>, ViewsError> {
        stored("neighbours", id).map_err(ViewsError::Read)?;
        assert!(link_types.is_none(), "every type of link is asked for");
        let read = |links: Result<graph::Stream<'_, graph::Link>, GraphError>, direction| {
            links?
                .map(|link| link.map(|link| Neighbour { link, direction }))
                .collect::<Result<Vec<_>, _>>()
        };
        use graph::Reader as _;
        let mut found = read(view.links_out(id, None), Direction::Out).map_err(ViewsError::Read)?;
        found.extend(read(view.links_in(id, None), Direction::In).map_err(ViewsError::Read)?);
        Ok(found)
    }

    fn search(
        _search: &Index,
        _view: &StandInReader,
        words: &str,
        record_type: Option<&str>,
        limit: usize,
    ) -> Result<SearchResult, SearchError> {
        told("search", &format!("{words:?} {record_type:?} {limit}"))
            .map_err(|words| SearchError::Index(words.into()))?;
        Ok(SearchResult {
            hits: scripted(|s| s.hits.clone()),
            stale: vec!["req:gone".into()],
            limit,
            searched: 7,
            rebuilt: Vec::new(),
        })
    }

    fn export(
        _view: &StandInReader,
        id: &str,
        stamps: bool,
    ) -> Result<ExportDocument, ExchangeError> {
        stored("export", &format!("stamps={stamps}"))?;
        Ok(a_document(id, &["req:a"]))
    }

    fn export_with_words_and_answers(
        _view: &StandInReader,
        id: &str,
    ) -> Result<ExportDocument, ExchangeError> {
        stored("export_with_words_and_answers", "")?;
        Ok(a_document(id, &["req:a"]))
    }

    fn name_last_writers(
        _view: &StandInReader,
        document: &mut ExportDocument,
    ) -> Result<(), ExchangeError> {
        stored("name_last_writers", &document.graph_id)?;
        document.nodes[0].last_written = Some(exchange::WrittenFor {
            writes_for: Some("who:mia".into()),
            through: None,
        });
        Ok(())
    }

    fn import(
        design: &Open,
        import: ToImport<'_>,
        asks: Asks<'_>,
    ) -> Result<ImportReport, ExchangeError> {
        (asks.first)(&*design.design.view()).map_err(ExchangeError::Graph)?;
        let o = &import.options;
        let of = format!(
            "{} of {} newer={} merge={} check={} add={} proposals={} stopped={} settling={} by={:?} wait={:?}",
            import.document.nodes.len(),
            import.document.graph_id,
            o.accept_newer,
            o.merge,
            o.check_only,
            o.add_only,
            o.proposals_only,
            o.stop.is_raised(),
            !import.settling.is_empty(),
            import.facts.writes_for,
            import.wait,
        );
        match told("import", &of) {
            Ok(()) => Ok(scripted(|s| s.imported.clone())),
            Err("busy") => Err(ExchangeError::Graph(
                graph::settings(schema::the_schema()).refusal(graph::Reason::Busy {
                    waited: import.wait,
                }),
            )),
            Err(words) => Err(ExchangeError::LaterVersion(words.into())),
        }
    }

    fn external_dependency(
        _batch: &mut StandInBatch,
        pins: Vec<Pin>,
        others: &dyn Finder<StandInReader>,
        args: ExternalDependency,
    ) -> Result<Declaration, Refused> {
        let there = others.find("another", None).is_ok();
        refusable(
            "external_dependency",
            &format!("{} beside {} there={there}", args.id, pins.len()),
        )?;
        Ok(Declaration {
            record: graph::Record {
                record_type: "Resource".into(),
                id: args.id,
                properties: graph::props! {"name" => args.name.unwrap_or_default()},
            },
            revision: None,
            address_baseline: Some(a_baseline("an address")),
            export_baseline: Some(a_baseline("an export")),
        })
    }

    fn upstream_status(
        kept: KeptOfOthers,
        others: &dyn Finder<StandInReader>,
        arrived: Instant,
    ) -> Result<UpstreamReport, GraphError> {
        let there = others.find("another", None).is_ok();
        let kept_of = format!(
            "pins={} missing={} references={} received={} sent={} there={there} begun={}",
            kept.pins.len(),
            kept.interfaces_not_here.len(),
            kept.references.len(),
            kept.received.len(),
            kept.sent.len(),
            arrived <= Instant::now(),
        );
        stored("upstream_status", &kept_of)?;
        Ok(UpstreamReport {
            findings: Vec::new(),
            members: Vec::new(),
            references: Vec::new(),
            received: Vec::new(),
            sent: Vec::new(),
            designs_declared: 3,
            watched: 2,
            note: "as it was said".into(),
            not_read: None,
        })
    }

    fn receive_from_design(
        _batch: &mut StandInBatch,
        here: &str,
        args: ReceiveFromDesign,
    ) -> Result<Received, Refused> {
        refusable("receive_from_design", here)?;
        Ok(Received {
            requirement_id: args.id,
            name: args.name,
            status: "proposed".into(),
            kind: "moved".into(),
            from_design: args.from_design,
            from_node_id: args.from_node_id,
        })
    }

    fn send_to_design(
        _batch: &mut StandInBatch,
        here: &str,
        args: SendToDesign,
    ) -> Result<Sent, Refused> {
        refusable("send_to_design", here)?;
        Ok(Sent {
            node_id: args.node_id,
            kind: "moved".into(),
            to_design: args.to_design,
            to_node_id: args.to_node_id,
            reference: "ref:there".into(),
        })
    }

    fn compare_files(
        _batch: &StandInBatch,
        says: &dyn WhatTheKindsSay,
        types: &Types<'_>,
        observed: &[ObservedFile],
        asked: &FilesAsked,
    ) -> Result<FilesCompared, Failed> {
        let withdrawn: Vec<bool> = observed
            .iter()
            .map(|o| says.withdrawn(&o.artifact_id))
            .collect::<Result<_, _>>()?;
        let of = format!(
            "{observed:?} {asked:?} {} withdrawn={withdrawn:?} one_form={} agree={} {}",
            types.artifact,
            says.one_form("ABCD"),
            says.agree("sha256:abcd", "sha256:ab"),
            says.agree("sha256:abcd", "sha256:cd"),
        );
        told("compare_files", &of).map_err(|words| Failed::Kinds(words.into()))?;
        Ok(scripted(|s| s.files.clone()).expect("the test says how the files compare"))
    }

    fn compare_changed(
        _batch: &StandInBatch,
        _says: &dyn WhatTheKindsSay,
        types: &Types<'_>,
        changed: &[String],
    ) -> Result<ChangedCompared, Failed> {
        let of = format!("{changed:?} {:?}", types.behind);
        told("compare_changed", &of).map_err(|words| Failed::Kinds(words.into()))?;
        Ok(the_answer("compare_changed").unwrap_or_default())
    }

    fn compare_run(
        _batch: &StandInBatch,
        types: &Types<'_>,
        by_id: &[ObservedOutcome],
        by_file: &[ObservedTestFile],
        asked: &RunAsked,
    ) -> Result<RunCompared, Failed> {
        let of = format!("{by_id:?} {by_file:?} {asked:?} {}", types.verification);
        told("compare_run", &of).map_err(|words| Failed::Kinds(words.into()))?;
        Ok(scripted(|s| s.run.clone()).expect("the test says how the run compares"))
    }

    fn compare_paths(
        _view: &StandInReader,
        types: &Types<'_>,
        observed: &[ObservedPath],
        exclusions: &[String],
        swept_at: Option<&str>,
    ) -> Result<PathsCompared, Failed> {
        let of = format!(
            "{observed:?} {exclusions:?} {swept_at:?} {}",
            types.artifact
        );
        told("compare_paths", &of).map_err(|words| Failed::Kinds(words.into()))?;
        Ok(scripted(|s| s.paths.clone()).expect("the test says how the paths compare"))
    }
}

fn a_baseline(of: &str) -> hub::pins::Baseline {
    hub::pins::Baseline {
        taken: false,
        fingerprint: None,
        graph_id: None,
        nodes: None,
        state: None,
        note: Some(of.into()),
    }
}

/// A pin on another design, which this one uses through an interface.
pub fn a_pin() -> Pin {
    Pin {
        id: "dep:another".into(),
        name: "Another".into(),
        source: "s".into(),
        version: "1".into(),
        components: vec![],
        features: vec![],
        declared_in: None,
        graph_id: Some("fedcba9876543210".into()),
        design_export: None,
        design_export_hash: None,
        design_export_seen_at: None,
        design_address: None,
        design_address_hash: None,
        design_address_seen_at: None,
        note: None,
        relation: vec!["uses".into()],
        interfaces: vec!["ifc:not-here".into()],
    }
}

/// The export of the design `id` with a requirement of each of these ids.
pub fn a_document(id: &str, requirements: &[&str]) -> ExportDocument {
    let nodes: Vec<Value> = requirements
        .iter()
        .map(|r| json!({"node_id": r, "node_type": "Requirement", "properties": {"name": r}}))
        .collect();
    let text = json!({"graph_id": id, "nodes": nodes, "edges": []}).to_string();
    ExportDocument::from_text(&text).expect("it reads as an export")
}

/// No other design is held, but `another`.
#[derive(Debug)]
pub struct Others;

#[derive(Debug)]
struct Another(StandInReader);

impl Held<StandInReader> for Another {
    fn design(&self) -> &StandInReader {
        &self.0
    }
}

impl Finder<StandInReader> for Others {
    fn members(&self) -> Option<Members> {
        None
    }

    fn find(
        &self,
        id: &str,
        _until: Option<Instant>,
    ) -> Result<Box<dyn Held<StandInReader>>, NotFound> {
        match id {
            "another" => Ok(Box::new(Another(StandInReader::new()))),
            _ => Err(NotFound::NotHere(id.into())),
        }
    }

    fn is_here(&self, _id: &str) -> bool {
        false
    }
}

// ---- running a tool ---------------------------------------------------------------------------------------------------

/// The 76 tools over the stand-ins.
pub fn tools_alone() -> Vec<Tool<Assembled<StandsIn>>> {
    tools::served::every_tool::<StandsIn>()
}

/// A design put together that holds this, on a store in memory.
pub fn holding(holds: StandInReader) -> Assembled<StandsIn> {
    let shelf = Shelf {
        holds: holds.with_settings(graph::settings(schema::the_schema())),
        read_only: false,
    };
    let new = Some(("0123456789abcdef".to_string(), "alone".to_string()));
    let open = tools::assemble::put_together(&store::Place::Memory, shelf, new).unwrap();
    asked();
    open
}

/// How a call reached a tool: the files it may open, and the folder it works in.
#[derive(Clone)]
pub struct Way {
    pub files: Files,
    pub folder: Option<std::path::PathBuf>,
    pub stop: StopSignal,
    pub budget: Option<u64>,
    /// What the other designs say of one another, where the call reaches any.
    pub places: Option<hub::place::Places>,
    /// What a page is drawn from; none where it cannot be read.
    pub picture: Option<hub::picture::Picture>,
}

impl Default for Way {
    fn default() -> Self {
        Way {
            files: Files::Served,
            folder: None,
            stop: StopSignal::default(),
            budget: None,
            places: None,
            picture: None,
        }
    }
}

/// Call a tool as `callpath` does, committing what a reply leaves in the batch.
pub fn call(open: &Assembled<StandsIn>, tool: &str, args: Value) -> Answer {
    call_by(open, tool, args, &Way::default())
}

pub fn call_by(open: &Assembled<StandsIn>, tool: &str, args: Value, way: &Way) -> Answer {
    let identity = open.identity();
    let session = tools::served::Session {
        working_folder: way.folder.clone(),
        ..Default::default()
    };
    let given = Given {
        args: args.as_object().cloned().unwrap(),
        design: &identity,
        views: open.views(),
        search: open.search(),
        budget_chars: way.budget,
        files: way.files,
        today: "2026-12-27".into(),
        transport: tools::arguments::Transport::Session,
        session,
    };
    let served = tools_alone();
    let tool = tools::served::named(&served, tool).expect("it is served");
    let facts = WriterFacts::nobody("a test");
    let seen = || open.seen(way.stop.clone(), None);
    let written = |run: &dyn Fn(&mut StandInBatch) -> Answer| {
        let wait = Duration::from_secs(1);
        let mut batch = open
            .write(wait, facts.clone(), way.stop.clone(), None)
            .unwrap();
        let answer = run(&mut batch);
        match &answer {
            Answer::Reply(_) => drop(Assembled::<StandsIn>::commit(batch).unwrap()),
            _ => Assembled::<StandsIn>::discard(batch),
        }
        answer
    };
    match tool.handler {
        Handler::Reads(run) => run(&given, &seen()),
        Handler::ReadsCarried(run) => run(&given, &seen(), None),
        Handler::ReadsPlaced(run) => run(&given, &seen(), way.places.as_ref()),
        Handler::ReadsPictured(run) => {
            let picture = |standing: bool| {
                let mut picture = way.picture.clone().ok_or("no picture is read here")?;
                if !standing {
                    picture.designs.iter_mut().for_each(|d| d.stands = None);
                }
                Ok(picture)
            };
            run(&given, &seen(), &picture)
        }
        Handler::ReadsAcross(run) => run(&given, &seen(), &Others),
        Handler::Writes(run) => written(&|batch| run(&given, batch)),
        Handler::WritesAcross(run) => written(&|batch| run(&given, batch, &Others)),
        Handler::Imports(run) => {
            match run(&given, open.design(), facts.clone(), way.stop.clone()) {
                Ok(answer) => answer,
                Err(why) => Answer::Failure(format!("not begun: {why}")),
            }
        }
    }
}

/// The data of a reply.
pub fn data(answer: Answer) -> Value {
    match answer {
        Answer::Reply(Reply::Data(data)) => Value::Object(data),
        other => panic!("no data: {other:?}"),
    }
}

/// Every read of these tools is the one whose failure is theirs, in its words.
pub fn each_read_that_fails_is_the_answer(
    open: &Assembled<StandsIn>,
    tool: &str,
    args: &Value,
    reads: &[&'static str],
) {
    for read in reads {
        fails(read, "the disk is gone");
        match call(open, tool, args.clone()) {
            Answer::Failure(words) => {
                assert!(words.contains("the disk is gone"), "{read}: {words}")
            }
            other => panic!("{tool} with {read}: {other:?}"),
        }
        no_longer_fails(read);
    }
    asked();
}
