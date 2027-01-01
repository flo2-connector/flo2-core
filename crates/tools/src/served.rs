//! The tools that are served, each its entry and its handler (detailed design 11, choice L2; interface
//! 7, section 2). A tool is served, and listed, only once its handler is built: build 1 of 8 serves
//! `add_requirement` and `get_node`; build 2 adds `export_graph`, `import_graph` and `create_edge`; build 3
//! adds `scan_nodes`, `describe_schema` and `search_design`; build 4 adds the writing tools, one unit at a time,
//! starting with the requirement unit, then the capability and constraint units and the decision unit's moves,
//! the epoch, release, artifact and change-event units, the typed links with `add_decision`, the check and finding
//! units, the question unit, the project-start unit, the writes of a record of any type, the writes of many
//! links and the deletes, a record's text edited in place with the design's identity, and intent handed between
//! designs; build 5 adds the report tools, starting with `propagate_from`, then `detect_gaps` with the two writes
//! that run the checks first, `acknowledge_gaps` and `gap_to_prompt`, then `what_next` and `unclaimed_findings`, then `loop_status` and `open_questions`, then `graph_report`,
//! `closure_report` and `arrival_delta`, then `reconcile_artifacts`, the first tool of `reconcile`,
//! `reconcile_verification`, its second, and `coverage_report`, its third, then `choices_in_doubt` and
//! `repair_report`, two more reports of `checks`, then `add_component`, `add_interface` and `set_interface_spec`,
//! from the part and interface units of `kinds`; after build 5, `close_increment`, from the epoch unit of `kinds`;
//! build 6 adds `get_skill` and `get_instructions`, the texts `skills` holds.
//! build 6 adds `find_tools`, whose work is `tools`' own, and `mint_seat`, from the claims and seats unit of
//! `kinds`; build 7 adds `claim_region` and `release_claim`, from the same unit; build 8 adds `external_dependency` and
//! `upstream_status`, the last two of the 74. `reasoning_report`, the 75th, is a report of `checks`, brought over with
//! the evaluator it reads from; `add_inference`, the 76th, writes a step whole, from the typed links' unit of `kinds`.

use serde_json::{Map, Value};

use crate::answer::Answer;
use crate::assemble::Assembled;
use crate::below::Below;
use crate::list::{Access, Entry, captured_entry};

/// What an open design offers `callpath`, which holds it through a call, and the handlers it runs (interface 7, sections 2
/// and 3). [`Assembled`] is the one the program runs on; a test of the steps around a call writes its own, with handlers
/// over it. What a view, a batch, the kept results and the text index are is the design's own: `callpath` hands them on
/// and looks into none.
pub trait Opened: std::fmt::Debug + Sized + 'static {
    /// The design itself, which an import is handed and no other tool is.
    type Design: std::fmt::Debug;
    /// A read view of it.
    type View: std::fmt::Debug;
    /// A write batch of it.
    type Batch: std::fmt::Debug;
    /// The results kept current from each commit.
    type Views: std::fmt::Debug;
    /// Its text index.
    type Search: std::fmt::Debug;

    /// Its id and its name.
    fn identity(&self) -> graph::Identity;

    /// The version of the schema its store was made under; none reads as the newest.
    fn made_under(&self) -> Option<u32>;

    /// The design itself.
    fn whole(&self) -> &Self::Design;

    /// The results kept current from each commit.
    fn kept(&self) -> &Self::Views;

    /// Its text index.
    fn index(&self) -> &Self::Search;

    /// It as it stands, with `stop` around the view and `beside` beside it where there is any.
    fn seen(&self, stop: graph::StopSignal, beside: Option<graph::Beside>) -> Self::View;

    /// Its one write batch, waited for up to `wait`, with `stop` around it and the view it writes over, and `beside`
    /// beside it where there is any.
    fn write(
        &self,
        wait: std::time::Duration,
        facts: graph::WriterFacts,
        stop: graph::StopSignal,
        beside: Option<graph::Beside>,
    ) -> Result<Self::Batch, graph::GraphError>;

    /// Commit a batch, whole or not at all, and answer what it changed.
    fn commit(batch: Self::Batch) -> Result<graph::ChangeList, graph::GraphError>;

    /// Let a batch go, with nothing of it written.
    fn discard(batch: Self::Batch);

    /// What its store has read so far: the values it copied out and the keys it passed over.
    fn reads(&self) -> u64;
}

/// What a handler is handed beside the design: its arguments, decoded and checked, with the general
/// arguments `callpath` takes taken out; the design's identity, its derived results and its text index; the
/// size allowed for the reply; and the day the call arrived (interface 7, section 3, "Handed to a handler").
#[derive(Debug)]
pub struct Given<'a, D: Opened = Assembled> {
    /// The arguments.
    pub args: Map<String, Value>,
    /// The design's identity, for the `graph_id` reflow2 puts in a record's reply.
    pub design: &'a graph::Identity,
    /// The results kept current from each commit.
    pub views: &'a D::Views,
    /// The design's text index, following behind (interface 15): `search_design` asks it for hits, and the
    /// near-match check of a constructor for records that read alike.
    pub search: &'a D::Search,
    /// The size allowed for the reply, in characters, when the caller named one.
    pub budget_chars: Option<u64>,
    /// Whether a tool may open a file a path names (interface 9, section 2; detailed design 8, choice X3).
    pub files: Files,
    /// The day the call arrived, in UTC, as `YYYY-MM-DD`: what a claim's age is counted to. `callpath` reads the
    /// clock once per call; a handler never does (interface 7, rule 7).
    pub today: String,
    /// Which way the caller reached the server: what a refusal of a `draw_edges` item's arguments advises, as the
    /// call path's own check of a call's arguments does (interface 7, rule 7).
    pub transport: crate::arguments::Transport,
    /// What the session says of this call: when it arrived, the connection's counts, and the program serving it.
    pub session: Session,
}

/// What a handler over the modules below that `B` answers for is handed.
pub type GivenOf<'a, B> = Given<'a, Assembled<B>>;

/// The folders a path in a pin is read from on a person's own machine (interface 8, section 3): the design's own, the one
/// that holds its store's folder, and then the one the session works in. So a pin written from the design's own folder
/// names its file from wherever the program is started, and in a copy of that folder.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Folders {
    /// The design's own.
    pub own: Option<std::path::PathBuf>,
    /// The session's; `None` for a program that reads a path against its own.
    pub working: Option<std::path::PathBuf>,
}

impl Folders {
    /// Every place `path` may name, in the order they are looked in: the first where something is, is the one it names. A
    /// path from the root of the disk names one place.
    pub fn places(&self, path: &str) -> Vec<std::path::PathBuf> {
        let own = self.own.as_ref().map(|folder| folder.join(path));
        let working = match &self.working {
            Some(folder) => folder.join(path),
            None => path.into(),
        };
        let mut places: Vec<_> = own.into_iter().chain([working]).collect();
        places.dedup();
        places
    }
}

/// What the session says of a call, for the handlers that report it (`loop_status`; interface 7, section 3,
/// "Handed to a handler"): `callpath` reads each once per call, and a handler reads no clock and no file.
#[derive(Debug, Clone)]
pub struct Session {
    /// When the call arrived: what a call's time is counted from.
    pub arrived: std::time::Instant,
    /// The caller's reads on this connection before this call.
    pub reads: u64,
    /// The caller's writes on this connection before this call.
    pub writes: u64,
    /// The design is served for reading only.
    pub read_only: bool,
    /// The host's short handle for the caller, if one was sent.
    pub seat: Option<String>,
    /// The open increment the session said it is working on, for this design, if it said one on an earlier write
    /// and holds it still (interface 9, section 2). `what_next`'s handler reads it; no handler changes it.
    pub working_on: Option<String>,
    /// The version of the schema the design's store was made under; none reads as the newest. What an export says the design
    /// is under is worked out from it (`graph::written_under`).
    pub made_under: Option<u32>,
    /// The end-of-batch hints held back on this call, as `callpath` found them in its table for this caller: a write
    /// words its `loop_hint` by it (detailed design 11, choice L3). None held back, unless `callpath` says.
    pub held_back: crate::hints::HeldBack,
    /// The running program's version.
    pub program_version: &'static str,
    /// Whether the running program's file was replaced since it started; `None` when `host` could not look.
    pub program_stale: Option<bool>,
    /// The folder a relative path the tool is sent is read against, when it is not this program's own: the working
    /// folder of the program the session was started as, when the holder serves it (interface 9, section 2).
    pub working_folder: Option<std::path::PathBuf>,
    /// The design's own folder, on a person's own machine: a path in a pin is read from it first ([`Folders`]).
    pub design_folder: Option<std::path::PathBuf>,
    /// Where the note of the file the design was last exported to is kept, on a person's own machine
    /// (`crate::exported_file`).
    pub export_note: Option<std::path::PathBuf>,
    /// The process serving the call serves other sessions too (the holder, or a hosted program), so a seat it mints
    /// is not followed: `mint_seat` says so, as reflow2 does on a shared server (interface 9, section 2).
    pub serves_many: bool,
    /// This machine's name, as `host` read it (interface 9, section 2): what a seat `mint_seat` hands out starts with.
    pub machine: String,
    /// This session's own seat, which `callpath` makes once for each connection, as reflow2 makes one for each
    /// session: what a claim carries when the call passes no seat. `None` where each call stands alone (a protocol
    /// version with no sessions), and in a session made by default.
    pub own_seat: Option<String>,
    /// Whether a seat this program made for a connection is held still: `Some(true)` while its connection lasts,
    /// `Some(false)` once it has gone, `None` for a seat it never made. `callpath` keeps the register (reflow2's
    /// register of the seats it holds); by default no seat is known.
    pub seat_held: fn(&str) -> Option<bool>,
}

impl Default for Session {
    /// A call arriving now, the first of its connection, on a program that is current.
    fn default() -> Self {
        Self {
            arrived: std::time::Instant::now(),
            reads: 0,
            writes: 0,
            read_only: false,
            seat: None,
            working_on: None,
            made_under: None,
            held_back: crate::hints::HeldBack::default(),
            program_version: env!("CARGO_PKG_VERSION"),
            program_stale: Some(false),
            working_folder: None,
            design_folder: None,
            export_note: None,
            serves_many: false,
            machine: "this-machine".into(),
            own_seat: None,
            seat_held: |_| None,
        }
    }
}

/// Whether a tool may open a file a path names, as the way of running allows (interface 9, section 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Files {
    /// On a person's own machine: a file may be read and written.
    Served,
    /// On a person's own machine, serving the design for reading only: a file may be read, and none is written.
    ReadOnly,
    /// Hosted: no file is opened by a path.
    NotServed,
}

/// How another design of the same hub is reached, as a tool of `hub` is handed it (interface 7, section 3; interface
/// 8, section 2): each design it gives is a read view, with the call's stop signal around it.
type OtherDesigns<'a, D> = &'a dyn hub::finder::Finder<<D as Opened>::View>;

/// What a page is drawn from, read when it is asked for, and how each design stands with it when that is `true`; `Err` says why it could not be.
pub type AsksForAPicture<'a> = &'a dyn Fn(bool) -> Result<hub::picture::Picture, String>;

/// The handler of an import, handed the design, the writer's facts and the call's stop signal.
type Imports<D> = fn(
    &Given<'_, D>,
    &<D as Opened>::Design,
    graph::WriterFacts,
    graph::StopSignal,
) -> Result<Answer, graph::GraphError>;

/// A handler: a read is handed a view, a write a batch, and an import the design itself. The four tools of `hub`,
/// and no other, are handed the call's finder too, so which tools may reach another design is held by the type.
#[derive(Debug)]
pub enum Handler<D: Opened = Assembled> {
    /// A tool that reads.
    Reads(fn(&Given<'_, D>, &D::View) -> Answer),
    /// A tool that writes.
    Writes(fn(&Given<'_, D>, &mut D::Batch) -> Answer),
    /// `propagate_from`, a tool of `checks` that reads: on a call through a hub's address it is handed, beside the view,
    /// the walk of its design and what that was carried into in the hub's others, and nothing by which to reach one
    /// (interface 8, section 3; detailed design 9, "Carrying a change's spread into other members"). `callpath` makes
    /// it, with [`crate::on_checks::propagate::set_out`] and `hub::walk`; `None` on any other call.
    ReadsCarried(fn(&Given<'_, D>, &D::View, Option<&hub::walk::Carried>) -> Answer),
    /// `loop_status`, and `open_questions` whose empty list says what the loop is owed: tools of `checks` that read. Where the call can reach other designs it is handed, beside the view,
    /// what those say of one another, and nothing by which to reach one (interface 8, section 3; detailed design 9,
    /// `place.rs`). `callpath` reads it, with `hub::place`; `None` on any other call.
    ReadsPlaced(fn(&Given<'_, D>, &D::View, Option<&hub::place::Places>) -> Answer),
    /// `graph_report`, a tool of `checks` that reads: it is handed, beside the view, a way to ask for what a page of this
    /// design and those it pins is drawn from, and nothing by which to reach one (interface 8, section 3; detailed design 9,
    /// `picture.rs`). `callpath` reads it, with `hub::picture`, when it is asked for and not before.
    ReadsPictured(fn(&Given<'_, D>, &D::View, AsksForAPicture<'_>) -> Answer),
    /// A tool of `hub` that reads, handed the finder.
    ReadsAcross(fn(&Given<'_, D>, &D::View, OtherDesigns<'_, D>) -> Answer),
    /// A tool of `hub` that writes, in this design alone, handed the finder.
    WritesAcross(fn(&Given<'_, D>, &mut D::Batch, OtherDesigns<'_, D>) -> Answer),
    /// `import_graph`: handed the design and the writer's facts, because only `exchange` opens an import batch
    /// (interface 7, rule 4). `Err` is the design being busy or failing before the import began, which `callpath`
    /// answers as it answers a write whose batch could not be opened. The stop signal is the call's (interface 9,
    /// rule 7), which `exchange` puts around the import batch it opens.
    Imports(Imports<D>),
}

impl<D: Opened> Clone for Handler<D> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D: Opened> Copy for Handler<D> {}

/// One served tool.
#[derive(Debug)]
pub struct Tool<D: Opened = Assembled> {
    /// Its entry, as reflow2 0.105.0 served it.
    pub entry: &'static Entry,
    /// Its handler.
    pub handler: Handler<D>,
}

impl<D: Opened> Tool<D> {
    /// Reads or writes, as its entry says.
    pub fn access(&self) -> Access {
        self.entry.access()
    }
}

/// Every served tool, in the order reflow2 listed them, each over the modules below that `B` answers for.
pub fn every_tool<B: Below>() -> Vec<Tool<Assembled<B>>> {
    let handlers: [(&str, Handler<Assembled<B>>); 73] = [
        (
            "add_capability",
            Handler::Writes(crate::on_kinds::capability::add_capability::<B>),
        ),
        (
            "add_constraint",
            Handler::Writes(crate::on_kinds::constraint::add_constraint::<B>),
        ),
        (
            "add_requirement",
            Handler::Writes(crate::on_kinds::requirement::add_requirement::<B>),
        ),
        (
            "add_inference",
            Handler::Writes(crate::on_kinds::inference::add_inference::<B>),
        ),
        (
            "add_epoch",
            Handler::Writes(crate::on_kinds::epoch::add_epoch::<B>),
        ),
        (
            "add_release",
            Handler::Writes(crate::on_kinds::epoch::add_release::<B>),
        ),
        (
            "release_includes_all",
            Handler::Writes(crate::on_kinds::epoch::release_includes_all::<B>),
        ),
        (
            "create_edge",
            Handler::Writes(crate::on_links::create_edge::<B>),
        ),
        (
            "create_node",
            Handler::Writes(crate::on_graph::records::create_node::<B>),
        ),
        (
            "create_nodes",
            Handler::Writes(crate::on_graph::records::create_nodes::<B>),
        ),
        (
            "create_edges",
            Handler::Writes(crate::on_graph::links::create_edges::<B>),
        ),
        (
            "delete_edge",
            Handler::Writes(crate::on_graph::links::delete_edge::<B>),
        ),
        (
            "delete_node",
            Handler::Writes(crate::on_graph::records::delete_node::<B>),
        ),
        (
            "replace_text",
            Handler::Writes(crate::on_graph::text::replace_text::<B>),
        ),
        (
            "design_identity",
            Handler::Writes(crate::on_graph::identity::design_identity::<B>),
        ),
        (
            "receive_from_design",
            Handler::WritesAcross(crate::on_hub::receive_from_design::<B>),
        ),
        (
            "send_to_design",
            Handler::WritesAcross(crate::on_hub::send_to_design::<B>),
        ),
        (
            "external_dependency",
            Handler::WritesAcross(crate::on_hub::external_dependency::<B>),
        ),
        (
            "upstream_status",
            Handler::ReadsAcross(crate::on_hub::upstream_status::<B>),
        ),
        (
            "describe_schema",
            Handler::Reads(crate::on_the_rest::describe_schema::<B>),
        ),
        (
            "export_graph",
            Handler::Reads(crate::on_exchange::export_graph::<B>),
        ),
        ("get_node", Handler::Reads(crate::on_graph::get_node::<B>)),
        (
            "import_graph",
            Handler::Imports(crate::on_exchange::import_graph::<B>),
        ),
        (
            "scan_nodes",
            Handler::Reads(crate::on_graph::scan_nodes::<B>),
        ),
        (
            "search_design",
            Handler::Reads(crate::on_the_rest::search_design::search_design::<B>),
        ),
        (
            "propagate_from",
            Handler::ReadsCarried(crate::on_checks::propagate::propagate_from::<B>),
        ),
        (
            "detect_gaps",
            Handler::Reads(crate::on_checks::gaps::detect_gaps::<B>),
        ),
        (
            "acknowledge_gaps",
            Handler::Writes(crate::on_checks::gaps::acknowledge_gaps::<B>),
        ),
        (
            "gap_to_prompt",
            Handler::Writes(crate::on_checks::gaps::gap_to_prompt::<B>),
        ),
        (
            "what_next",
            Handler::Reads(crate::on_checks::what_next::what_next::<B>),
        ),
        (
            "unclaimed_findings",
            Handler::Reads(crate::on_checks::unclaimed::unclaimed_findings::<B>),
        ),
        (
            "loop_status",
            Handler::ReadsPlaced(crate::on_checks::loop_status::loop_status::<B>),
        ),
        (
            "open_questions",
            Handler::ReadsPlaced(crate::on_checks::loop_status::open_questions::<B>),
        ),
        (
            "graph_report",
            Handler::ReadsPictured(crate::on_checks::graph_report::graph_report::<B>),
        ),
        (
            "closure_report",
            Handler::Reads(crate::on_checks::closure::closure_report::<B>),
        ),
        (
            "snapshot_before_change",
            Handler::Writes(crate::on_kinds::change_event::snapshot_before_change::<B>),
        ),
        (
            "add_change_event",
            Handler::Writes(crate::on_kinds::change_event::add_change_event::<B>),
        ),
        (
            "add_artifact",
            Handler::Writes(crate::on_kinds::artifact::add_artifact::<B>),
        ),
        (
            "link_artifact",
            Handler::Writes(crate::on_kinds::artifact::link_artifact::<B>),
        ),
        (
            "set_artifact_checksums",
            Handler::Writes(crate::on_kinds::artifact::set_artifact_checksums::<B>),
        ),
        (
            "realizes",
            Handler::Writes(crate::on_kinds::artifact::realizes::<B>),
        ),
        (
            "reconcile_artifacts",
            Handler::Writes(crate::on_reconcile::reconcile_artifacts::<B>),
        ),
        (
            "reconcile_verification",
            Handler::Writes(crate::on_reconcile::reconcile_verification::<B>),
        ),
        (
            "coverage_report",
            Handler::Reads(crate::on_reconcile::coverage_report::<B>),
        ),
        (
            "choices_in_doubt",
            Handler::Reads(crate::on_checks::doubt::choices_in_doubt::<B>),
        ),
        (
            "repair_report",
            Handler::Reads(crate::on_checks::repair::repair_report::<B>),
        ),
        (
            "reasoning_report",
            Handler::Reads(crate::on_checks::reasoning_report::reasoning_report::<B>),
        ),
        (
            "add_component",
            Handler::Writes(crate::on_kinds::component::add_component::<B>),
        ),
        (
            "add_interface",
            Handler::Writes(crate::on_kinds::interface::add_interface::<B>),
        ),
        (
            "set_interface_spec",
            Handler::Writes(crate::on_kinds::interface::set_interface_spec::<B>),
        ),
        (
            "get_skill",
            Handler::Reads(crate::on_the_rest::skill_texts::get_skill::<B>),
        ),
        (
            "get_instructions",
            Handler::Reads(crate::on_the_rest::skill_texts::get_instructions::<B>),
        ),
        (
            "set_capability_status",
            Handler::Writes(crate::on_kinds::capability::set_capability_status::<B>),
        ),
        (
            "add_decision",
            Handler::Writes(crate::on_kinds::decision::add_decision::<B>),
        ),
        (
            "set_decision_status",
            Handler::Writes(crate::on_kinds::decision::set_decision_status::<B>),
        ),
        (
            "governed_by",
            Handler::Writes(crate::on_kinds::typed_links::governed_by::<B>),
        ),
        (
            "authored_by",
            Handler::Writes(crate::on_kinds::typed_links::authored_by::<B>),
        ),
        (
            "review_relations",
            Handler::Writes(crate::on_kinds::typed_links::review_relations::<B>),
        ),
        (
            "draw_edges",
            Handler::Writes(crate::on_kinds::typed_links::draw_edges::<B>),
        ),
        (
            "set_quality_target",
            Handler::Writes(crate::on_kinds::decision::set_quality_target::<B>),
        ),
        (
            "set_requirement_lineage",
            Handler::Writes(crate::on_kinds::requirement::set_requirement_lineage::<B>),
        ),
        (
            "set_requirement_status",
            Handler::Writes(crate::on_kinds::requirement::set_requirement_status::<B>),
        ),
        (
            "add_verification",
            Handler::Writes(crate::on_kinds::verification::add_verification::<B>),
        ),
        (
            "set_verification_status",
            Handler::Writes(crate::on_kinds::verification::set_verification_status::<B>),
        ),
        (
            "record_finding",
            Handler::Writes(crate::on_kinds::finding::record_finding::<B>),
        ),
        (
            "ask_question",
            Handler::Writes(crate::on_kinds::question::ask_question::<B>),
        ),
        (
            "answer_question",
            Handler::Writes(crate::on_kinds::question::answer_question::<B>),
        ),
        (
            "genesis",
            Handler::Writes(crate::on_kinds::project_start::genesis::<B>),
        ),
        (
            "set_closure_criterion",
            Handler::Writes(crate::on_kinds::project_start::set_closure_criterion::<B>),
        ),
        (
            "find_tools",
            Handler::Reads(crate::find_tools::find_tools::<B>),
        ),
        (
            "mint_seat",
            Handler::Reads(crate::on_kinds::claims::mint_seat::<B>),
        ),
        (
            "claim_region",
            Handler::Writes(crate::on_kinds::claims::claim_region::<B>),
        ),
        (
            "release_claim",
            Handler::Writes(crate::on_kinds::claims::release_claim::<B>),
        ),
    ];
    let mut tools: Vec<Tool<Assembled<B>>> = handlers
        .into_iter()
        .chain(crate::on_planning::tools::<B>())
        .map(|(name, handler)| Tool {
            entry: captured_entry(name).expect("a served tool is one of the 76"),
            handler,
        })
        .collect();
    let order = |name: &str| crate::list::captured().iter().position(|e| e.name == name);
    tools.sort_by_key(|t| order(&t.entry.name));
    tools
}

/// One tool of `tools`, by name.
pub fn named<'a, D: Opened>(tools: &'a [Tool<D>], name: &str) -> Option<&'a Tool<D>> {
    tools.iter().find(|t| t.entry.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::served_tools as served;

    #[test]
    fn the_served_tools_are_named_and_each_handler_reads_or_writes_as_its_entry_says() {
        let names: Vec<&str> = served().iter().map(|t| t.entry.name.as_str()).collect();
        for name in [
            "add_capability",
            "add_constraint",
            "add_requirement",
            "create_edge",
            "describe_schema",
            "export_graph",
            "get_node",
            "import_graph",
            "scan_nodes",
            "search_design",
            "set_capability_status",
            "set_decision_status",
            "set_quality_target",
            "set_requirement_lineage",
            "set_requirement_status",
            "add_epoch",
            "plan_epoch",
            "add_release",
            "release_includes_all",
            "snapshot_before_change",
            "add_artifact",
            "link_artifact",
            "set_artifact_checksums",
            "realizes",
            "add_change_event",
            "add_decision",
            "governed_by",
            "authored_by",
            "review_relations",
            "draw_edges",
            "add_verification",
            "set_verification_status",
            "record_finding",
            "ask_question",
            "answer_question",
            "genesis",
            "set_closure_criterion",
            "create_node",
            "create_nodes",
            "create_edges",
            "delete_edge",
            "delete_node",
            "replace_text",
            "design_identity",
            "receive_from_design",
            "send_to_design",
            "propagate_from",
            "detect_gaps",
            "acknowledge_gaps",
            "gap_to_prompt",
            "what_next",
            "unclaimed_findings",
            "loop_status",
            "open_questions",
            "graph_report",
            "closure_report",
            "arrival_delta",
            "reconcile_artifacts",
            "reconcile_verification",
            "coverage_report",
            "choices_in_doubt",
            "repair_report",
            "add_component",
            "add_interface",
            "set_interface_spec",
            "close_increment",
            "get_skill",
            "get_instructions",
            "find_tools",
            "mint_seat",
            "claim_region",
            "release_claim",
            "external_dependency",
            "upstream_status",
            "reasoning_report",
            "add_inference",
        ] {
            assert!(names.contains(&name), "{name} is served");
        }
        assert_eq!(names.len(), 76);
        for tool in served() {
            let handler_access = match tool.handler {
                Handler::Reads(_)
                | Handler::ReadsCarried(_)
                | Handler::ReadsPlaced(_)
                | Handler::ReadsPictured(_)
                | Handler::ReadsAcross(_) => Access::Reads,
                Handler::Writes(_) | Handler::WritesAcross(_) | Handler::Imports(_) => {
                    Access::Writes
                }
            };
            assert_eq!(handler_access, tool.access(), "{}", tool.entry.name);
        }
    }

    /// Interface 7, section 9: only the handler of `import_graph` is handed an open design (rule 4). The types hold
    /// the rest: a read is handed a view and a write a batch, and `Given` carries no design, only its identity.
    #[test]
    fn only_import_graph_is_handed_an_open_design() {
        let handed: Vec<&str> = served()
            .iter()
            .filter(|tool| matches!(tool.handler, Handler::Imports(_)))
            .map(|tool| tool.entry.name.as_str())
            .collect();
        assert_eq!(handed, ["import_graph"]);
    }
}
