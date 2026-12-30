//! The modules below as the program runs on them: what `host` asks of them ([`Below`]), asked of the real ones. Each
//! function here is one ask handed on, and this file decides nothing: `crates/host/tests/tested_alone.rs` holds it to
//! that, and holds the module's other files to naming nothing real.

use std::path::Path;
use std::sync::Arc;

use callpath::session::{CallFacts, Connection, Counts, Stop};
use callpath::{Export, ExportFiles, Joined, OpenDesign, Program, Ready, SkillOffer, Stage};
use hub::far::AnswersForOthers as _;
use hub::finder::Exported;
use hub::pins::Pins;
use hub::place::Says;
use rmcp::ErrorData;
use rmcp::model::{CallToolResult, InitializeResult, ListToolsResult};
use serde_json::{Map, Value};
use store::{MemoryUse, OpenMode, Place, Store, StoreError, StoreStats};

use crate::below::{Below, Design};

/// The real modules below, with the call path made once at start.
#[derive(Debug, Clone)]
pub struct AsItRuns(Arc<Program>);

impl AsItRuns {
    /// Make the call path for the tools that are served. Fails when the tool list cannot be made.
    pub fn new() -> Result<Self, String> {
        Program::new(callpath::VERSION).map(|program| Self(Arc::new(program)))
    }
}

impl Design for OpenDesign {
    fn id(&self) -> String {
        OpenDesign::id(self)
    }

    fn name(&self) -> String {
        OpenDesign::name(self)
    }

    fn pins(&self) -> Result<Pins, String> {
        OpenDesign::pins(self)
            .map(|pins| Pins::of(OpenDesign::id(self), pins))
            .map_err(|e| e.to_string())
    }

    fn says_of_others(&self, id: &str) -> Result<Says, String> {
        hub::place::says_as_it_closes(self, &self.view(Stop::default().signal(), None), id)
            .map_err(|e| e.to_string())
    }

    fn stats(&self) -> StoreStats {
        self.design().store_stats()
    }

    fn copy_while_open(&self, into: &Path) -> Result<(), String> {
        self.design()
            .copy_while_open(into)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

impl Below for AsItRuns {
    type Store = Store;
    type Design = OpenDesign;
    type Ready = Ready;
    type Export = Export;
    type ExportFiles = ExportFiles;

    fn look_first(&self, place: &Place) -> Result<(), String> {
        callpath::look_first(place)
    }

    fn open(&self, place: &Place, mode: OpenMode) -> Result<Store, StoreError> {
        Store::open(place, &callpath::key_spaces(), mode)
    }

    fn never_written(&self, store: &Store) -> bool {
        store.last_commit_number().get() == 0
    }

    fn copy_store(&self, store: &Store, into: &Path) -> Result<(), StoreError> {
        store.copy_while_open(into).map(|_| ())
    }

    fn close(&self, store: Store) -> Result<(), StoreError> {
        store.close()
    }

    fn set_memory_limit(&self, bytes: usize) -> Result<(), StoreError> {
        store::set_memory_limit(bytes)
    }

    fn memory_in_use(&self) -> MemoryUse {
        store::memory_in_use()
    }

    fn put_together(
        &self,
        place: &Place,
        store: Store,
        new: Option<(String, String)>,
    ) -> Result<OpenDesign, String> {
        callpath::put_together(place, store, new)
    }

    fn take_apart(&self, design: OpenDesign) -> Result<Store, String> {
        design.take_apart()
    }

    fn read_export(&self, text: &str) -> Result<Export, String> {
        Export::read(text)
    }

    fn name_export(&self, files: &mut ExportFiles, stamp: &[u8]) -> Result<(), String> {
        files.name(stamp)
    }

    fn add_to_export(
        &self,
        files: &mut ExportFiles,
        place: &str,
        content: &[u8],
    ) -> Result<(), String> {
        files.add(place, content)
    }

    fn export_of(&self, files: ExportFiles) -> Result<Export, String> {
        files.together()
    }

    fn join_exports(
        &self,
        [base, ours, theirs]: [&str; 3],
        decided: &[(String, String)],
    ) -> Result<Joined, String> {
        callpath::join(base, ours, theirs, decided)
    }

    fn says(&self, export: &Export) -> Exported {
        export.says()
    }

    fn put_into(&self, export: &Export, design: &OpenDesign, stop: &Stop) -> Result<(), String> {
        export.put_into(design, stop.signal())
    }

    fn skills(&self) -> Vec<SkillOffer> {
        callpath::skill_offers()
    }

    fn opening(&self, connection: &Connection) -> InitializeResult {
        self.0.opening(connection, false)
    }

    fn list_tools(&self) -> ListToolsResult {
        self.0.list_tools()
    }

    fn list_tools_on_a_hub(&self) -> ListToolsResult {
        self.0.list_tools_on_a_hub()
    }

    fn writes(&self, name: &str) -> Option<bool> {
        self.0.writes(name)
    }

    fn not_served(&self, name: &str) -> String {
        self.0.not_served(name)
    }

    fn where_to_look(&self) -> String {
        self.0.where_to_look()
    }

    fn prepare(
        &self,
        name: &str,
        args: Option<Map<String, Value>>,
        connection: &Connection,
        facts: &CallFacts,
        counts: &Counts,
    ) -> Stage {
        self.0.prepare(name, args, connection, facts, counts)
    }

    fn ready_writes(&self, ready: &Ready) -> bool {
        ready.writes()
    }

    fn run(
        &self,
        design: &OpenDesign,
        ready: Box<Ready>,
        facts: &CallFacts,
    ) -> Result<CallToolResult, ErrorData> {
        self.0.run(design, ready, facts)
    }
}
