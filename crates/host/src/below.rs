//! What `host` asks of the modules below it, said once ([`Below`]): `store`, for a store opened, copied and closed and
//! for the memory every store shares; and `callpath`, for a design put together over a store, a call run on one, and an
//! export read. `as_it_runs.rs` answers it with the real ones, and the tests of `host` alone with a stand-in
//! (`alone/stand_ins.rs`). Every other file of this module is written over the trait and names nothing real
//! (`crates/host/tests/tested_alone.rs` holds them to it).
//!
//! The values handed across are the modules' own: a session's facts, a place, a refusal, what an export says. What
//! `hub` asks of `host`, the finder of a call, is `hub`'s trait and not here (interface 8).

use std::fmt::Debug;
use std::path::Path;

use callpath::session::{CallFacts, Connection, Counts, Stop};
use callpath::{Joined, SkillOffer, Stage};
use hub::finder::Exported;
use hub::pins::Pins;
use hub::place::Says;
use rmcp::ErrorData;
use rmcp::model::{CallToolResult, InitializeResult, ListToolsResult};
use serde_json::{Map, Value};
use store::{MemoryUse, OpenMode, Place, StoreError, StoreStats};

/// An open design, as far as `host` looks at one.
pub trait Design: Debug + Send + Sync + 'static {
    /// Its id, as its own record says it now: an import into an empty design changes it.
    fn id(&self) -> String;

    /// Its name.
    fn name(&self) -> String;

    /// What it says of other designs, as the design `id`: which are a part of it, and which it uses.
    fn says_of_others(&self, id: &str) -> Result<Says, String>;

    /// The other designs it pins.
    fn pins(&self) -> Result<Pins, String>;

    /// What its store counts, of which `host` says the views held.
    fn stats(&self) -> StoreStats;

    /// Copy its store into `into` while it stays open.
    fn copy_while_open(&self, into: &Path) -> Result<(), String>;
}

/// The modules below. A copy is the same ones.
pub trait Below: Debug + Clone + Send + Sync + 'static {
    /// An open store with no design put together over it.
    type Store: Debug + Send + 'static;
    /// An open design, which holds its store.
    type Design: Design;
    /// A call through the stages that need no design.
    type Ready: Debug + Send + 'static;
    /// The document of an export.
    type Export: Debug;
    /// The files of an export that is a folder, taken in one by one.
    type ExportFiles: Debug + Default;

    /// Whether this program may open the store at `place` for writing; an error says why not, and nothing was changed.
    fn look_first(&self, place: &Place) -> Result<(), String>;

    /// Open the store at `place`.
    fn open(&self, place: &Place, mode: OpenMode) -> Result<Self::Store, StoreError>;

    /// Whether nothing was ever committed to a store: it holds no design, not even one's id.
    fn never_written(&self, store: &Self::Store) -> bool;

    /// Copy a store into `into` while it stays open.
    fn copy_store(&self, store: &Self::Store, into: &Path) -> Result<(), StoreError>;

    /// Close a store: everything committed is on disk when this returns.
    fn close(&self, store: Self::Store) -> Result<(), StoreError>;

    /// Set the memory every store shares, before any is opened.
    fn set_memory_limit(&self, bytes: usize) -> Result<(), StoreError>;

    /// The memory every store shares, and what of it is used.
    fn memory_in_use(&self) -> MemoryUse;

    /// Put the design in `store` together; with `new`, make one there with that id and name.
    fn put_together(
        &self,
        place: &Place,
        store: Self::Store,
        new: Option<(String, String)>,
    ) -> Result<Self::Design, String>;

    /// Take a design apart: its store, ready to close.
    fn take_apart(&self, design: Self::Design) -> Result<Self::Store, String>;

    /// The export whose one file says `text`; an error says where it stops being one.
    fn read_export(&self, text: &str) -> Result<Self::Export, String>;

    /// Take the design's id from what the file that names it holds.
    fn name_export(&self, files: &mut Self::ExportFiles, stamp: &[u8]) -> Result<(), String>;

    /// Take in what the file at `place` in the folder holds.
    fn add_to_export(
        &self,
        files: &mut Self::ExportFiles,
        place: &str,
        content: &[u8],
    ) -> Result<(), String>;

    /// The export those files make together.
    fn export_of(&self, files: Self::ExportFiles) -> Result<Self::Export, String>;

    /// The exports of one design with these texts joined: the one both come from, ours and theirs; `decided` says which
    /// side each conflict takes, by its id.
    fn join_exports(
        &self,
        texts: [&str; 3],
        decided: &[(String, String)],
    ) -> Result<Joined, String>;

    /// What a watch or a link needs of an export.
    fn says(&self, export: &Self::Export) -> Exported;

    /// Import an export into `design`, a new one in memory, whole or not at all.
    fn put_into(
        &self,
        export: &Self::Export,
        design: &Self::Design,
        stop: &Stop,
    ) -> Result<(), String>;

    /// The served skills, as a set-up of an agent lists them.
    fn skills(&self) -> Vec<SkillOffer>;

    /// The answer to a new connection.
    fn opening(&self, connection: &Connection) -> InitializeResult;

    /// The tool list.
    fn list_tools(&self) -> ListToolsResult;

    /// The tool list in a hub's form.
    fn list_tools_on_a_hub(&self) -> ListToolsResult;

    /// Whether the tool of this name writes, when it is served.
    fn writes(&self, name: &str) -> Option<bool>;

    /// That no tool has this name, and what the name was near.
    fn not_served(&self, name: &str) -> String;

    /// What a refusal of an unknown tool says to do next.
    fn where_to_look(&self) -> String;

    /// The stages of a call that need no design.
    fn prepare(
        &self,
        name: &str,
        args: Option<Map<String, Value>>,
        connection: &Connection,
        facts: &CallFacts<Self::Design>,
        counts: &Counts,
    ) -> Stage<Self::Ready>;

    /// Whether a call that is ready writes.
    fn ready_writes(&self, ready: &Self::Ready) -> bool;

    /// The other stages, on an open design.
    fn run(
        &self,
        design: &Self::Design,
        ready: Box<Self::Ready>,
        facts: &CallFacts<Self::Design>,
    ) -> Result<CallToolResult, ErrorData>;
}
