//! A person's own machine: one design over the program's input and output (detailed design 13, file `local.rs`).
//!
//! The design is found at its place, or made there (choice R2): at start when the command line names the place
//! and nothing is there; at the first write on the default place, so the plugin, started in any folder, makes
//! nothing there until the person writes a design (choice R9). A read before that is answered with a reply marked
//! as an error. The shell uses the same design, and never makes one for a read.
//!
//! Build 1 of 8 serves one session over the input and output. A second session on the same design, through the
//! holder (choice R7), comes with build 2.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use callpath::session::{CallFacts, Connection, Counts, Increments};
use callpath::{OpenDesign, Program, Stage};
use rmcp::ErrorData;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, InitializeRequestParams,
    InitializeResult, ListToolsResult, PaginatedRequestParams,
};
use rmcp::service::{RequestContext, RoleServer};
use serde_json::{Map, Value};
use store::{Found, OpenMode, Place, Store, StoreError};

use crate::making;

/// When a design may be made where there is none (choice R2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Making {
    /// At start: a session on a place the command line names.
    AtStart,
    /// At the first write: a session on the default place, and the shell.
    AtFirstWrite,
    /// Never: the design is served for reading only.
    Never,
}

/// The one design of a person's own machine, open or not yet made.
#[derive(Debug)]
pub struct OwnDesign {
    place: PathBuf,
    making: Making,
    read_only: bool,
    open: Mutex<Option<Arc<OpenDesign>>>,
}

impl OwnDesign {
    /// Find the design at `place`, or make it now when `making` says so.
    pub fn at_start(place: PathBuf, making: Making, read_only: bool) -> Result<Self, String> {
        let own = Self {
            place,
            making,
            read_only,
            open: Mutex::new(None),
        };
        if let Some(found) = own.open_existing()? {
            *own.lock() = Some(Arc::new(found));
        } else if making == Making::AtStart {
            let made = own.make()?;
            *own.lock() = Some(Arc::new(made));
        }
        Ok(own)
    }

    /// The open design, made now for a write when there is none yet and making is allowed. `None` when there is
    /// no design and this call may not make one.
    pub fn for_call(&self, writes: bool) -> Result<Option<Arc<OpenDesign>>, String> {
        let mut open = self.lock();
        if let Some(design) = open.as_ref() {
            return Ok(Some(Arc::clone(design)));
        }
        if !writes || self.making == Making::Never {
            return Ok(None);
        }
        let made = Arc::new(self.make()?);
        *open = Some(Arc::clone(&made));
        Ok(Some(made))
    }

    /// Close the design, if one is open: everything committed is on disk when this returns (interface 1).
    pub fn close(&self) -> Result<(), String> {
        let Some(design) = self.lock().take() else {
            return Ok(());
        };
        let design =
            Arc::try_unwrap(design).map_err(|_| "a call still holds the design".to_string())?;
        let store = design.take_apart()?;
        store.close().map_err(|e| e.to_string())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<Arc<OpenDesign>>> {
        self.open.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The store at the place, put together, with its identity file checked; `None` when there is no store.
    fn open_existing(&self) -> Result<Option<OpenDesign>, String> {
        let mode = if self.read_only {
            OpenMode::ReadOnly
        } else {
            OpenMode::OpenExisting
        };
        let place = Place::Folder(self.place.clone());
        let store = match Store::open(&place, &callpath::key_spaces(), mode) {
            Ok(store) => store,
            Err(StoreError::PlaceMismatch {
                found: Found::NoStore,
                ..
            }) => return Ok(None),
            Err(e) => {
                return Err(format!(
                    "the design at {} could not be opened: {e}",
                    self.place.display()
                ));
            }
        };
        let design = callpath::put_together(&place, store, None)?;
        // The store's own record is the truth (choice R1): a file naming another id is refused, naming both;
        // a store with no file, left by a stop between the first commit and the file, has it written from it.
        match making::read(&self.place).map_err(|e| e.to_string())? {
            Some(file) if file.graph_id != design.id() => {
                return Err(format!(
                    "the identity file beside the design at {} names the id {}, and the design's own record \
                     names {}. Nothing was served; the file is never rewritten.",
                    self.place.display(),
                    file.graph_id,
                    design.id()
                ));
            }
            Some(_) => {}
            None if self.read_only => {}
            None => making::write_once(
                &self.place,
                &making::from_record(&design.id(), &design.name()),
            )
            .map_err(|e| {
                format!(
                    "the identity file beside {} could not be written: {e}",
                    self.place.display()
                )
            })?,
        }
        Ok(Some(design))
    }

    /// A new design at the place (choice R2): the id minted, the store made, the id and name written by `graph`
    /// in the store's first commit, and the identity file written last.
    fn make(&self) -> Result<OpenDesign, String> {
        let identity = making::new_identity(&self.place);
        let place = Place::Folder(self.place.clone());
        let store =
            Store::open(&place, &callpath::key_spaces(), OpenMode::MakeNew).map_err(|e| {
                format!(
                    "a design could not be made at {}: {e}",
                    self.place.display()
                )
            })?;
        let design = callpath::put_together(
            &place,
            store,
            Some((identity.graph_id.clone(), identity.label.clone())),
        )?;
        making::write_once(&self.place, &identity).map_err(|e| {
            format!(
                "the identity file beside {} could not be written: {e}",
                self.place.display()
            )
        })?;
        Ok(design)
    }
}

/// One call, from a session or the shell: the stages that need no design, then the design (made at the first
/// write when allowed), then the rest.
pub fn call(
    program: &Program,
    own: &OwnDesign,
    name: &str,
    args: Option<Map<String, Value>>,
    connection: &Connection,
    facts: &CallFacts,
    counts: &Counts,
) -> Result<CallToolResult, ErrorData> {
    let ready = match program.prepare(name, args, connection, counts) {
        Stage::Ready(ready) => ready,
        Stage::Answered(answer) => return answer,
    };
    match own.for_call(ready.writes()) {
        Ok(Some(design)) => {
            let id_before = design.id();
            let answer = program.run(&design, ready, facts);
            // An import into an empty design gives it the file's id (detailed design 8): the identity file
            // follows the design's own record, as reflow2's does.
            let id_after = design.id();
            if id_after != id_before
                && let Err(e) = making::adopted(&own.place, &id_after, &design.name())
            {
                return Err(ErrorData::internal_error(
                    format!(
                        "the design at {} took the id {id_after}, and the identity file beside it could not be \
                         written: {e}",
                        own.place.display()
                    ),
                    None,
                ));
            }
            answer
        }
        Ok(None) => Ok(callpath::reply::refused_before_running(no_design_yet(own))),
        Err(why) => Err(ErrorData::internal_error(why, None)),
    }
}

/// The answer to a read before the first write (detailed design 13, section 5).
fn no_design_yet(own: &OwnDesign) -> String {
    let made_by = if own.read_only {
        "and this program serves for reading only, so nothing will make one"
    } else {
        "and the first write makes one at that place"
    };
    format!(
        "There is no design at {} yet, {made_by}. Nothing was read.",
        own.place.display()
    )
}

/// The session over the program's input and output.
#[derive(Debug, Clone)]
pub struct Local {
    program: Arc<Program>,
    own: Arc<OwnDesign>,
    connection: Arc<Mutex<Connection>>,
    counts: Arc<Counts>,
    /// The connection's memory of the increment: made empty here, handed with every call, dropped with the session
    /// (interface 9, section 2). `host` does not look inside it.
    increments: Increments,
}

impl Local {
    /// A session on `own`.
    pub fn new(program: Arc<Program>, own: Arc<OwnDesign>, read_only: bool) -> Self {
        Self {
            program,
            own,
            connection: Arc::new(Mutex::new(crate::session::own_machine(read_only, false))),
            counts: Arc::new(Counts::default()),
            increments: Increments::default(),
        }
    }

    /// The connection's facts, with whether the program's file was replaced looked at again: it can be replaced
    /// while the connection lasts.
    fn connection(&self) -> Connection {
        let mut connection = self
            .connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        connection.program_stale = crate::session::program_replaced();
        connection
    }
}

impl rmcp::ServerHandler for Local {
    fn get_info(&self) -> InitializeResult {
        self.program.opening(false)
    }

    async fn initialize(
        &self,
        request: InitializeRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<InitializeResult, ErrorData> {
        context.peer.set_peer_info(request.clone());
        let result = self.negotiate_initialize(&request)?;
        let mut connection = self
            .connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        connection.protocol_version = Some(result.protocol_version.to_string());
        connection.client = Some((
            request.client_info.name.clone(),
            request.client_info.version.clone(),
        ));
        Ok(result)
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(self.program.list_tools())
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let meta = request
            .meta
            .as_ref()
            .map_or_else(|| context.meta.0.0.clone(), |m| m.0.0.clone());
        let facts = crate::session::facts_on_own_machine(Some(&meta))
            .with_increments(self.increments.clone());
        let connection = self.connection();
        let this = self.clone();
        let name = request.name.to_string();
        let args = request.arguments;
        // `graph` is synchronous: a call runs on the blocking pool, so the session goes on reading.
        let answer = tokio::task::spawn_blocking(move || {
            call(
                &this.program,
                &this.own,
                &name,
                args,
                &connection,
                &facts,
                &this.counts,
            )
        })
        .await
        .map_err(|e| {
            ErrorData::internal_error(format!("the call stopped before it answered: {e}"), None)
        })?;
        answer.map(CallToolResponse::from)
    }
}

/// Serve `own` over the program's input and output until the input closes or a stop signal comes, then close the
/// design (choice R6).
pub async fn serve(
    program: Arc<Program>,
    own: Arc<OwnDesign>,
    read_only: bool,
) -> Result<(), String> {
    use rmcp::ServiceExt as _;
    let transport = rmcp::transport::async_rw::AsyncRwTransport::new_server(
        tokio::io::stdin(),
        tokio::io::stdout(),
    )
    .with_max_line_length(usize::MAX);
    let running = Local::new(program, Arc::clone(&own), read_only)
        .serve(transport)
        .await
        .map_err(|e| format!("the session did not open: {e}"))?;
    let stop = running.cancellation_token();
    tokio::spawn(async move {
        crate::stopping::signal().await;
        stop.cancel();
    });
    let _ = running.waiting().await;
    // A call still running holds the design; it finishes on its own, and its commit is whole or not at all.
    let closing = tokio::task::spawn_blocking(move || own.close());
    match closing.await {
        Ok(Ok(())) => Ok(()),
        Ok(Err(why)) => Err(format!("the design was not closed cleanly: {why}")),
        Err(e) => Err(format!("closing the design stopped: {e}")),
    }
}

#[cfg(all(test, feature = "rocksdb"))]
mod tests {
    use super::*;
    use serde_json::json;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("flo2-core-local-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn args(v: Value) -> Option<Map<String, Value>> {
        v.as_object().cloned()
    }

    #[test]
    fn a_read_makes_nothing_the_first_write_makes_the_design_and_it_is_found_after_a_restart() {
        let dir = scratch("restart");
        let place = dir.join(".flo2").join("graph");
        let program = Program::new(callpath::VERSION).unwrap();
        let connection = crate::session::own_machine(false, false);
        let facts = crate::session::facts_on_own_machine(None);
        let counts = Counts::default();

        let own = OwnDesign::at_start(place.clone(), Making::AtFirstWrite, false).unwrap();
        let read = call(
            &program,
            &own,
            "get_node",
            args(json!({"id": "req:a"})),
            &connection,
            &facts,
            &counts,
        )
        .unwrap();
        assert_eq!(read.is_error, Some(true));
        assert!(!place.exists(), "a read made nothing");

        let added = call(
            &program,
            &own,
            "add_requirement",
            args(json!({"id": "req:a", "name": "Read back", "statement": "It is found again after a restart."})),
            &connection,
            &facts,
            &counts,
        )
        .unwrap();
        assert_ne!(added.is_error, Some(true), "{added:?}");
        let file = making::read(&place)
            .unwrap()
            .expect("the identity file is written");
        own.close().unwrap();

        let own = OwnDesign::at_start(place.clone(), Making::AtFirstWrite, false).unwrap();
        let read = call(
            &program,
            &own,
            "get_node",
            args(json!({"id": "req:a"})),
            &connection,
            &facts,
            &counts,
        )
        .unwrap();
        let node = &read.structured_content.unwrap()["node"];
        assert_eq!(
            node["properties"]["statement"],
            "It is found again after a restart."
        );
        assert_eq!(node["graph_id"], Value::String(file.graph_id));
        own.close().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_refused_write_makes_no_design() {
        let dir = scratch("refused");
        let place = dir.join(".flo2").join("graph");
        let program = Program::new(callpath::VERSION).unwrap();
        let own = OwnDesign::at_start(place.clone(), Making::AtFirstWrite, false).unwrap();
        let answer = call(
            &program,
            &own,
            "add_requirement",
            args(json!({"id": "req:a", "nmae": "a typo"})),
            &crate::session::own_machine(false, false),
            &crate::session::facts_on_own_machine(None),
            &Counts::default(),
        )
        .unwrap();
        assert_eq!(answer.is_error, Some(true));
        assert!(!place.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_named_place_is_made_at_start() {
        let dir = scratch("named");
        let place = dir.join("design").join(".flo2").join("graph");
        let own = OwnDesign::at_start(place.clone(), Making::AtStart, false).unwrap();
        let file = making::read(&place).unwrap().expect("made at start");
        assert_eq!(file.label, "design");
        own.close().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
