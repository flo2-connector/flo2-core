//! A person's own machine: one design over the program's input and output (detailed design 13, file `local.rs`).
//!
//! The design is found at its place, or made there (choice R2): at start when the command line names the place
//! and nothing is there; at the first write on the default place, so the plugin, started in any folder, makes
//! nothing there until the person writes a design (choice R9). A read before that is answered with a reply marked
//! as an error. The shell uses the same design, and never makes one for a read.
//!
//! Since build 6 of 8 every session goes through the holder (choice R7, `holder.rs`), so two sessions on one
//! machine share one design: the program passes its input and output through, and the holder serves each
//! connection as a session of its own, with the facts the program would have had serving it itself (interface 9,
//! section 2). A call from the shell goes through the holder when one is running, and opens the design itself
//! otherwise, waiting its turn when another process has the store.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use callpath::session::{CallFacts, Connection, Counts, Increments};
use callpath::{Folders, Stage};
use rmcp::ErrorData;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, InitializeRequestParams,
    InitializeResult, ListToolsResult, PaginatedRequestParams,
};
use rmcp::service::{RequestContext, RoleServer};
use serde_json::{Map, Value};
use store::{Found, OpenMode, Place, StoreError};

use crate::below::{Below, Design as _};
use crate::exports::{Exports, Finder};
use crate::holder::{ASK_AGAIN, WAIT};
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
pub struct OwnDesign<B: Below> {
    /// The modules below, which open the design, run each call on it and close it.
    below: B,
    place: PathBuf,
    making: Making,
    read_only: bool,
    open: Mutex<Option<Arc<B::Design>>>,
    /// The file by which programs on this machine take turns at opening the design; without one, none is taken.
    turn: Option<PathBuf>,
    /// The export files read of the designs it pins.
    exports: Arc<Exports<B>>,
}

/// Why a design was not opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotOpened {
    /// Another process holds the store: it may let it go.
    Held(String),
    /// Anything else, with why.
    Failed(String),
}

impl NotOpened {
    /// What the caller is told.
    pub fn words(self) -> String {
        match self {
            NotOpened::Held(words) | NotOpened::Failed(words) => words,
        }
    }
}

/// What asking to close found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Closing {
    /// Closed: everything committed is on disk.
    Closed,
    /// Nothing was open.
    NothingOpen,
    /// A call still holds the design: ask again when it is done.
    Busy,
    /// Closing failed, with why.
    Failed(String),
}

impl<B: Below> OwnDesign<B> {
    /// Find the design at `place`, or make it now when `making` says so: what the tests open one with.
    #[cfg(test)]
    pub fn at_start(
        below: B,
        place: PathBuf,
        making: Making,
        read_only: bool,
    ) -> Result<Self, String> {
        let own = Self::waiting(below, place, making, read_only);
        own.open_now(making == Making::AtStart)
            .map_err(NotOpened::words)?;
        Ok(own)
    }

    /// The design at `place`, not opened yet: the holder opens it when a session joins (`open_now`).
    pub fn waiting(below: B, place: PathBuf, making: Making, read_only: bool) -> Self {
        Self {
            exports: Arc::new(Exports::of(below.clone())),
            below,
            place,
            making,
            read_only,
            open: Mutex::new(None),
            turn: None,
        }
    }

    /// The same design, opened only in turn with every other program that names `file`.
    pub fn in_turn(mut self, file: PathBuf) -> Self {
        self.turn = Some(file);
        self
    }

    /// This program's turn to open the design, held until what is returned is dropped; `Held` when another has it.
    ///
    /// The store reads a folder's format number before it asks for the folder's lock, so that a folder another program
    /// made is left as it was. A design being made has its files a moment before that number, and one that looked then
    /// took it for another program's. A turn covers the opening, or the making whole, and never the use of a design. A
    /// file that cannot be locked at all stops nothing: the design is opened as it would be with no turns.
    fn turn(&self) -> Result<Option<std::fs::File>, NotOpened> {
        use std::os::unix::fs::OpenOptionsExt as _;
        let Some(path) = &self.turn else {
            return Ok(None);
        };
        let Ok(file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .mode(0o600)
            .open(path)
        else {
            return Ok(None);
        };
        match file.try_lock() {
            Ok(()) => Ok(Some(file)),
            Err(std::fs::TryLockError::WouldBlock) => Err(NotOpened::Held(format!(
                "the design at {} could not be opened: another process is opening it",
                self.place.display()
            ))),
            Err(std::fs::TryLockError::Error(_)) => Ok(None),
        }
    }

    /// Open the design at the place if it is not open, or make it when `make` says so and there is none.
    pub fn open_now(&self, make: bool) -> Result<(), NotOpened> {
        let mut open = self.lock();
        if open.is_some() {
            return Ok(());
        }
        if let Some(found) = self.open_existing()? {
            *open = Some(Arc::new(found));
        } else if make {
            *open = Some(Arc::new(self.make()?));
        }
        Ok(())
    }

    /// Whether the design is open now.
    pub fn is_open(&self) -> bool {
        self.lock().is_some()
    }

    /// The open design, made now for a write when there is none yet and making is allowed. `None` when there is
    /// no design and this call may not make one.
    ///
    /// Another program may be making one at the same place: the write then waits, for as long as the holder waits for a
    /// store, and goes into the design that one made. The lock is let go between two tries, so nothing else that asks
    /// for the design waits with it.
    pub fn for_call(&self, writes: bool) -> Result<Option<Arc<B::Design>>, String> {
        let until = Instant::now() + WAIT;
        let mut met_another = false;
        loop {
            {
                let mut open = self.lock();
                if let Some(design) = open.as_ref() {
                    return Ok(Some(Arc::clone(design)));
                }
                if !writes || self.making == Making::Never {
                    return Ok(None);
                }
                let found = if met_another {
                    self.open_existing()
                } else {
                    Ok(None)
                };
                let design = match found {
                    Ok(Some(design)) => Ok(design),
                    Ok(None) => self.make(),
                    Err(why) => Err(why),
                };
                match design {
                    Ok(design) => {
                        let design = Arc::new(design);
                        *open = Some(Arc::clone(&design));
                        return Ok(Some(design));
                    }
                    Err(NotOpened::Held(_)) if Instant::now() < until => met_another = true,
                    Err(why) => return Err(why.words()),
                }
            }
            std::thread::sleep(ASK_AGAIN);
        }
    }

    /// Close the design, if one is open: everything committed is on disk when this returns (interface 1).
    pub fn close(&self) -> Result<(), String> {
        self.exports.let_go();
        let Some(design) = self.lock().take() else {
            return Ok(());
        };
        let design =
            Arc::try_unwrap(design).map_err(|_| "a call still holds the design".to_string())?;
        let store = self.below.take_apart(design)?;
        self.below.close(store).map_err(|e| e.to_string())
    }

    /// Close the design when no call holds it; a call that holds it keeps it open, and nothing is changed.
    pub fn try_close(&self) -> Closing {
        let mut open = self.lock();
        match open.as_ref() {
            None => return Closing::NothingOpen,
            // Only `for_call` hands the design to a call, and it does so under this lock: one holder here is this.
            Some(design) if Arc::strong_count(design) > 1 => return Closing::Busy,
            Some(_) => {}
        }
        let Some(design) = open.take() else {
            return Closing::NothingOpen;
        };
        self.exports.let_go();
        let design = match Arc::try_unwrap(design) {
            Ok(design) => design,
            Err(design) => {
                *open = Some(design);
                return Closing::Busy;
            }
        };
        match self.below.take_apart(design) {
            Ok(store) => match self.below.close(store) {
                Ok(()) => Closing::Closed,
                Err(e) => Closing::Failed(e.to_string()),
            },
            Err(why) => Closing::Failed(why),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<Arc<B::Design>>> {
        self.open.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The store at the place, put together, with its identity file checked; `None` when there is no store, or one in
    /// which nothing was ever written: its maker was stopped before the design's first record, and `make` goes on there.
    fn open_existing(&self) -> Result<Option<B::Design>, NotOpened> {
        let _turn = self.turn()?;
        let mode = if self.read_only {
            OpenMode::ReadOnly
        } else {
            OpenMode::OpenExisting
        };
        let place = Place::Folder(self.place.clone());
        if mode == OpenMode::OpenExisting {
            self.below.look_first(&place).map_err(NotOpened::Failed)?;
        }
        let store = match self.below.open(&place, mode) {
            Ok(store) => store,
            Err(StoreError::PlaceMismatch {
                found: Found::NoStore,
                ..
            }) => return Ok(None),
            Err(e @ StoreError::HeldByAnotherProcess { .. }) => {
                return Err(NotOpened::Held(format!(
                    "the design at {} could not be opened: {e}",
                    self.place.display()
                )));
            }
            Err(e) => {
                return Err(NotOpened::Failed(format!(
                    "the design at {} could not be opened: {e}",
                    self.place.display()
                )));
            }
        };
        if self.below.never_written(&store) {
            self.below
                .close(store)
                .map_err(|e| NotOpened::Failed(e.to_string()))?;
            return Ok(None);
        }
        let design = self
            .below
            .put_together(&place, store, None)
            .map_err(NotOpened::Failed)?;
        // The store's own record is the truth (choice R1): a file naming another id is refused, naming both;
        // a store with no file, left by a stop between the first commit and the file, has it written from it.
        match making::read(&self.place).map_err(|e| NotOpened::Failed(e.to_string()))? {
            Some(file) if file.graph_id != design.id() => {
                return Err(NotOpened::Failed(format!(
                    "the identity file beside the design at {} names the id {}, and the design's own record \
                     names {}. Nothing was served; the file is never rewritten.",
                    self.place.display(),
                    file.graph_id,
                    design.id()
                )));
            }
            Some(_) => {}
            None if self.read_only => {}
            None => making::write_once(
                &self.place,
                &making::from_record(&design.id(), &design.name()),
            )
            .map_err(|e| {
                NotOpened::Failed(format!(
                    "the identity file beside {} could not be written: {e}",
                    self.place.display()
                ))
            })?,
        }
        Ok(Some(design))
    }

    /// A new design at the place (choice R2): the id minted, the store made, the id and name written by `graph`
    /// in the store's first commit, and the identity file written last. A store another program is making, or has just
    /// made, is `Held`: asked again, it is found there.
    fn make(&self) -> Result<B::Design, NotOpened> {
        let _turn = self.turn()?;
        let identity = making::new_identity(&self.place);
        let place = Place::Folder(self.place.clone());
        let made = self
            .below
            .open(&place, OpenMode::MakeNew)
            .or_else(|e| self.left_with_nothing_written(&place, e));
        let store = made.map_err(|e| {
            let words = format!(
                "a design could not be made at {}: {e}",
                self.place.display()
            );
            match e {
                StoreError::HeldByAnotherProcess { .. }
                | StoreError::PlaceMismatch {
                    found: Found::AStore,
                    ..
                } => NotOpened::Held(words),
                _ => NotOpened::Failed(words),
            }
        })?;
        let design = self
            .below
            .put_together(
                &place,
                store,
                Some((identity.graph_id.clone(), identity.label.clone())),
            )
            .map_err(NotOpened::Failed)?;
        making::write_once(&self.place, &identity).map_err(|e| {
            NotOpened::Failed(format!(
                "the identity file beside {} could not be written: {e}",
                self.place.display()
            ))
        })?;
        Ok(design)
    }

    /// The store that was in the way of making a new one, when nothing was ever written in it: a program stopped between
    /// making the store and the design's first record leaves one, and until 2026-12-29 it was refused for good. A store
    /// that holds anything is let go, and `met`, what "make new" was told, stands.
    fn left_with_nothing_written(
        &self,
        place: &Place,
        met: StoreError,
    ) -> Result<B::Store, StoreError> {
        if !matches!(
            met,
            StoreError::PlaceMismatch {
                found: Found::AStore,
                ..
            }
        ) {
            return Err(met);
        }
        match self.below.open(place, OpenMode::OpenExisting) {
            Ok(store) if self.below.never_written(&store) => Ok(store),
            Ok(store) => {
                self.below.close(store)?;
                Err(met)
            }
            Err(held @ StoreError::HeldByAnotherProcess { .. }) => Err(held),
            Err(_) => Err(met),
        }
    }
}

/// Who asks a call, and of what: the place as the program was given it, which a reply names, and the session's facts.
#[derive(Debug, Clone, Copy)]
pub struct Asking<'a, D> {
    /// The design's place as the program the caller started was given it.
    pub place: &'a Path,
    /// The connection's facts.
    pub connection: &'a Connection,
    /// The call's facts.
    pub facts: &'a CallFacts<D>,
    /// The connection's counts.
    pub counts: &'a Counts,
}

/// One call, from a session or the shell: the stages that need no design, then the design (made at the first
/// write when allowed), then the rest.
pub fn call<B: Below>(
    own: &OwnDesign<B>,
    name: &str,
    args: Option<Map<String, Value>>,
    asking: &Asking<'_, B::Design>,
) -> Result<CallToolResult, ErrorData> {
    let Asking {
        place,
        connection,
        facts,
        counts,
    } = *asking;
    let connection = &Connection {
        design_folder: making::own_folder(&own.place),
        export_note: Some(making::export_note_path(&own.place)),
        ..connection.clone()
    };
    let folders = Folders {
        own: connection.design_folder.clone(),
        working: connection.working_folder.clone(),
    };
    // The finder of a person's own machine: one design is served here, and what it finds besides is the designs that
    // one pins, read from their exports (interface 8, section 2). With no design yet it is the empty one.
    let on = |design: &Arc<B::Design>| {
        facts.clone().with_finder(Arc::new(Finder::for_call(
            Arc::clone(design),
            Arc::clone(&own.exports),
            folders.clone(),
            facts.stop.clone(),
        )))
    };
    let known = match own.for_call(false) {
        Ok(Some(design)) => on(&design),
        Ok(None) => facts.clone(),
        Err(why) => return Err(ErrorData::internal_error(why, None)),
    };
    let ready = match own.below.prepare(name, args, connection, &known, counts) {
        Stage::Ready(ready) => ready,
        Stage::Answered(answer) => return answer,
    };
    match own.for_call(own.below.ready_writes(&ready)) {
        Ok(Some(design)) => {
            let id_before = design.id();
            let answer = own.below.run(&design, ready, &on(&design));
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
        // How to work with a design is asked before there is one: it is answered on an empty design in memory, which is
        // let go with the answer. Of the design itself nothing is said, for there is none.
        Ok(None) if BEFORE_A_DESIGN.contains(&name) => match in_memory(&own.below) {
            Ok(empty) => own.below.run(&empty, ready, facts),
            Err(why) => Err(ErrorData::internal_error(why, None)),
        },
        Ok(None) => Ok(callpath::reply::refused_before_running(no_design_yet(
            place,
            own.read_only || connection.allows.read_only,
        ))),
        Err(why) => Err(ErrorData::internal_error(why, None)),
    }
}

/// The tools whose answer is the same for every design but for the lessons it holds: how to work with one, a skill, a
/// tool found by its job, and how a tool is called. The skill that starts a design is read with them.
const BEFORE_A_DESIGN: [&str; 4] = [
    "get_instructions",
    "get_skill",
    "find_tools",
    "describe_schema",
];

/// An empty design in memory, which nothing keeps.
fn in_memory<B: Below>(below: &B) -> Result<B::Design, String> {
    let store = below
        .open(&store::Place::Memory, store::OpenMode::MakeNew)
        .map_err(|e| e.to_string())?;
    let new = (String::new(), String::new());
    below.put_together(&store::Place::Memory, store, Some(new))
}

/// The answer to any other read before the first write (detailed design 13, section 5).
fn no_design_yet(place: &Path, read_only: bool) -> String {
    let made_by = if read_only {
        "and this program serves for reading only, so nothing will make one"
    } else {
        "and the first write makes one at that place"
    };
    format!(
        "There is no design at {} yet, {made_by}. Nothing was read.",
        place.display()
    )
}

/// One session on the design: a connection to the holder.
#[derive(Debug, Clone)]
pub struct Local<B: Below> {
    own: Arc<OwnDesign<B>>,
    /// The design's place as the program the session started was given it.
    place: Arc<PathBuf>,
    connection: Arc<Mutex<Connection>>,
    counts: Arc<Counts>,
    /// The connection's memory of the increment: made empty here, handed with every call, dropped with the session
    /// (interface 9, section 2). `host` does not look inside it.
    increments: Increments,
    /// The program the session started is another than the holder's: the session is told the program serving it
    /// is not the one installed.
    another_program: bool,
}

impl<B: Below> Local<B> {
    /// A session on `own`, for a program started on `place`, for reading only or not, in `working_folder`; with
    /// `another_program`, a program other than the holder's.
    pub fn through_the_holder(
        own: Arc<OwnDesign<B>>,
        place: PathBuf,
        read_only: bool,
        working_folder: PathBuf,
        another_program: bool,
    ) -> Self {
        let mut connection = crate::session::own_machine(read_only, false);
        connection.working_folder = Some(working_folder);
        connection.serves_many = true;
        Self {
            own,
            place: Arc::new(place),
            connection: Arc::new(Mutex::new(connection)),
            counts: Arc::new(Counts::default()),
            increments: Increments::default(),
            another_program,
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
        connection.program_stale = if self.another_program {
            Some(true)
        } else {
            crate::session::program_replaced()
        };
        connection
    }
}

impl<B: Below> rmcp::ServerHandler for Local<B> {
    fn get_info(&self) -> InitializeResult {
        self.own.below.opening(&self.connection())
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
        Ok(self.own.below.list_tools())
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
        // The call's stop signal is raised when rmcp cancels the call: when the client sends a cancellation for it,
        // or when its connection closes, which rmcp does after letting the calls still running answer for up to 5
        // seconds (interface 9, section 2 and rule 7; detailed design 13, "The stop signal, and a call's time").
        let stop = facts.stop.clone();
        let cancelled = context.ct.clone();
        let watching = tokio::spawn(async move {
            cancelled.cancelled().await;
            stop.raise();
        });
        let connection = self.connection();
        let this = self.clone();
        let name = request.name.to_string();
        let args = request.arguments;
        // `graph` is synchronous: a call runs on the blocking pool, so the session goes on reading.
        let answer = tokio::task::spawn_blocking(move || {
            let asking = Asking {
                place: &this.place,
                connection: &connection,
                facts: &facts,
                counts: &this.counts,
            };
            call(&this.own, &name, args, &asking)
        })
        .await;
        // rmcp cancels the call's token once its answer is sent too: the call is over by then, and the watch ends
        // here.
        watching.abort();
        let answer = answer.map_err(|e| {
            ErrorData::internal_error(format!("the call stopped before it answered: {e}"), None)
        })?;
        answer.map(CallToolResponse::from)
    }
}

/// A session over the program's input and output, through the holder of the design at `place` (choice R7): the
/// input passed to the holder until it ends or a stop signal comes, and what the holder sends passed to the output
/// until the holder closes the connection, which it does once the session has left, and, when it was the last, the
/// store has been let go. A holder that ends the session first is said, with its log.
pub async fn through_the_holder(
    place: &Path,
    read_only: bool,
    make_at_start: bool,
) -> Result<(), String> {
    let hello =
        crate::holder::Hello::new(crate::holder::Way::Session, place, read_only, make_at_start);
    session_through_the_holder(hello, tokio::io::stdin(), Already::default()).await
}

/// [`through_the_holder`], for a program that says `hello`, whose input is `input`, and which may already have
/// spoken with its client (`already`).
pub async fn session_through_the_holder<I>(
    hello: crate::holder::Hello,
    input: I,
    already: Already,
) -> Result<(), String>
where
    I: tokio::io::AsyncRead + Send + Unpin + 'static,
{
    let place = hello.place.clone();
    let crate::holder::Joined { from, to, meeting } = crate::holder::join(&place, &hello).await?;
    if pass(input, from, to, already).await? {
        return Ok(());
    }
    Err(format!(
        "the holder of the design at {} ended this session before its input did; its log is {}",
        place.display(),
        meeting.log.display()
    ))
}

/// What a program already said with its client before it handed the session on (`roots.rs`): the client's messages,
/// one a line, to be sent on first, in the order they came; and the id of the `initialize` the program answered
/// itself, whose second answer is not passed on.
#[derive(Debug, Default)]
pub struct Already {
    /// The client's messages, as they came.
    pub lines: Vec<String>,
    /// The id of the `initialize` already answered.
    pub answered: Option<Value>,
}

/// Pass a session's messages: `already`'s lines first, then the input to `to` until it ends or a stop signal comes,
/// and what `from` sends to the program's output until `from` ends. Whether the input ended first.
pub async fn pass<I, R, W>(input: I, from: R, mut to: W, already: Already) -> Result<bool, String>
where
    I: tokio::io::AsyncRead + Send + Unpin + 'static,
    R: tokio::io::AsyncRead + Unpin,
    W: tokio::io::AsyncWrite + Send + Unpin + 'static,
{
    use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _};
    let mut stdout = tokio::io::stdout();
    let mut from = tokio::io::BufReader::new(from);
    for line in &already.lines {
        let line = format!("{}\n", line.trim_end());
        to.write_all(line.as_bytes())
            .await
            .map_err(|e| format!("the session could not be handed on: {e}"))?;
    }
    if let Some(id) = &already.answered {
        // The client has its answer to `initialize`: the second, to the same message sent on, is not passed.
        loop {
            let mut line = String::new();
            let read = from
                .read_line(&mut line)
                .await
                .map_err(|e| format!("the session could not be handed on: {e}"))?;
            if read == 0 {
                break;
            }
            let answered = serde_json::from_str::<Value>(&line).is_ok_and(|m| {
                m.get("id") == Some(id) && (m.get("result").is_some() || m.get("error").is_some())
            });
            if answered {
                break;
            }
            stdout
                .write_all(line.as_bytes())
                .await
                .map_err(|e| format!("what the session said could not be passed on: {e}"))?;
        }
    }
    let input_ended = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let ended = Arc::clone(&input_ended);
    let mut input = input;
    let passing = tokio::spawn(async move {
        tokio::select! {
            _ = tokio::io::copy(&mut input, &mut to) => {}
            () = crate::stopping::signal() => {}
        }
        ended.store(true, std::sync::atomic::Ordering::SeqCst);
        // The session ends: the holder lets its calls finish and replies to them first.
        let _ = to.shutdown().await;
    });
    let passed = tokio::io::copy(&mut from, &mut stdout).await;
    let _ = stdout.flush().await;
    if input_ended.load(std::sync::atomic::Ordering::SeqCst) {
        return passed
            .map(|_| true)
            .map_err(|e| format!("what the holder said could not be passed on: {e}"));
    }
    passing.abort();
    Ok(false)
}

#[cfg(all(test, feature = "rocksdb"))]
mod tests {
    use super::*;
    use crate::AsItRuns;
    use serde_json::json;

    fn real() -> AsItRuns {
        AsItRuns::new().unwrap()
    }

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

    /// A person's own machine serves no hub (interface 8, section 8): a call sent with a hub's members runs on the one
    /// design and says so, `member` may name that design, once there is one, and names no other.
    #[test]
    fn a_call_sent_with_a_hubs_members_runs_on_the_one_design_which_member_may_name() {
        let place = scratch("no-hub").join("graph");
        let connection = crate::session::own_machine(false, false);
        let sent = json!({"reflow2/view_graph_ids": ["aaaaaaaaaaaaaaaa"]});
        let facts = crate::session::facts_on_own_machine(sent.as_object());
        let own = OwnDesign::at_start(real(), place.clone(), Making::AtStart, false).unwrap();
        let here = own.for_call(false).unwrap().unwrap().id();
        let asking = Asking {
            place: &place,
            connection: &connection,
            facts: &facts,
            counts: &Counts::default(),
        };
        let ask = |a: Value| call(&own, "get_node", args(a), &asking);
        for a in [
            json!({"id": "req:a"}),
            json!({"id": "req:a", "member": here}),
        ] {
            let answer = ask(a).unwrap().structured_content.unwrap();
            let note = answer["view_note"].as_str().unwrap();
            assert!(
                note.contains("it holds one design") && note.contains(&here),
                "{answer}"
            );
        }
        let refused = ask(json!({"id": "req:a", "member": "aaaaaaaaaaaaaaaa"})).unwrap_err();
        assert!(
            refused
                .message
                .contains("names design aaaaaaaaaaaaaaaa, and this server serves no hub's view"),
            "{refused:?}"
        );
        own.close().unwrap();
        std::fs::remove_dir_all(place.parent().unwrap()).unwrap();
    }

    /// What was read of the designs one pins is kept with it between calls, and let go when it is closed, by a session's
    /// end or the holder's.
    #[test]
    fn the_exports_read_are_kept_with_the_design_and_let_go_when_it_is_closed() {
        let dir = scratch("exports");
        let mut connection = crate::session::own_machine(false, false);
        connection.working_folder = Some(dir.clone());
        let file = json!({"graph_id": "bbbbbbbbbbbbbbbb", "nodes": [], "edges": []});
        std::fs::write(dir.join("b.json"), file.to_string()).unwrap();
        type Close = fn(&OwnDesign<AsItRuns>);
        let ways: [(&str, Close); 2] = [
            ("one", |own| own.close().unwrap()),
            ("two", |own| assert_eq!(own.try_close(), Closing::Closed)),
        ];
        for (name, close) in ways {
            let place = dir.join(name);
            let own = OwnDesign::at_start(real(), place.clone(), Making::AtStart, false).unwrap();
            let pin = json!({"id": "dep:b", "name": "b", "source": "s", "version": "v1",
                "graph_id": "bbbbbbbbbbbbbbbb", "design_export": "b.json"});
            let facts = crate::session::facts_on_own_machine(None);
            let asking = Asking {
                place: &place,
                connection: &connection,
                facts: &facts,
                counts: &Counts::default(),
            };
            let declared = call(&own, "external_dependency", args(pin), &asking).unwrap();
            assert_ne!(declared.is_error, Some(true), "{declared:?}");
            assert_eq!(own.exports.remembered(), 1);
            close(&own);
            assert_eq!(own.exports.remembered(), 0);
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_read_makes_nothing_the_first_write_makes_the_design_and_it_is_found_after_a_restart() {
        let dir = scratch("restart");
        let place = dir.join(".flo2").join("graph");
        let connection = crate::session::own_machine(false, false);
        let facts = crate::session::facts_on_own_machine(None);
        let counts = Counts::default();

        let own = OwnDesign::at_start(real(), place.clone(), Making::AtFirstWrite, false).unwrap();
        let read = call(
            &own,
            "get_node",
            args(json!({"id": "req:a"})),
            &Asking {
                place: &place,
                connection: &connection,
                facts: &facts,
                counts: &counts,
            },
        )
        .unwrap();
        assert_eq!(read.is_error, Some(true));
        assert!(!place.exists(), "a read made nothing");

        let added = call(
            &own,
            "add_requirement",
            args(json!({"id": "req:a", "name": "Read back", "statement": "It is found again after a restart."})),
            &Asking { place: &place, connection: &connection, facts: &facts, counts: &counts },
        )
        .unwrap();
        assert_ne!(added.is_error, Some(true), "{added:?}");
        let file = making::read(&place)
            .unwrap()
            .expect("the identity file is written");
        own.close().unwrap();

        let own = OwnDesign::at_start(real(), place.clone(), Making::AtFirstWrite, false).unwrap();
        let read = call(
            &own,
            "get_node",
            args(json!({"id": "req:a"})),
            &Asking {
                place: &place,
                connection: &connection,
                facts: &facts,
                counts: &counts,
            },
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
        let own = OwnDesign::at_start(real(), place.clone(), Making::AtFirstWrite, false).unwrap();
        let answer = call(
            &own,
            "add_requirement",
            args(json!({"id": "req:a", "nmae": "a typo"})),
            &Asking {
                place: &place,
                connection: &crate::session::own_machine(false, false),
                facts: &crate::session::facts_on_own_machine(None),
                counts: &Counts::default(),
            },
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
        let own = OwnDesign::at_start(real(), place.clone(), Making::AtStart, false).unwrap();
        let file = making::read(&place).unwrap().expect("made at start");
        assert_eq!(file.label, "design");
        own.close().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
