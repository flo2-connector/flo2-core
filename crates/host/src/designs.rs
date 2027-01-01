//! Hosted, the designs open at once (detailed design 13, file `designs.rs`, choices R4 and R5).
//!
//! Drawn from reflow2 0.105.0's `registry_http.rs` (`GraphRouter`: its table of slots, `service_for`, `take_idle`,
//! the idle sweep, and the refusals with their words), with three changes the design makes:
//!
//! - **A design is held until each reply it is giving has been handed back** (R4). A request is handed a [`Hold`];
//!   the door carries it in the request, a call carries it until `callpath` has handed back its reply, and a design
//!   with a hold is never closed. In reflow2 a design counts as in use only until its answer's first bytes leave,
//!   which with replies as event streams is as soon as the call is queued.
//! - **Closing a design ends no session** (R3): a session belongs to the design address it was opened at, not to the
//!   design while it is open, and its next call reopens the design. reflow2 ends every session on a design it
//!   closes.
//! - **Closing closes the store**, on the blocking pool, and an open of the same design waits for that close to
//!   end, up to reflow2's 30 seconds, so the store is never opened twice in this process. reflow2 drops its hold
//!   and waits on the store's last holder instead.
//!
//! Kept from reflow2: each design is opened at most once, however many requests ask for it at the same moment; an
//! open runs on the blocking pool; a failed open is remembered for 30 seconds, then tried again; at the limit of
//! designs open at once the least recently used one with no hold is closed to make room, and when every one is held
//! the answer is 503 with a wait of 5 seconds; a design unused past the idle time is closed by a sweep, and by any
//! request that needs room; a request naming no design never takes a place, so it can push no real one out.
//!
//! **The stop** (choice R6, build 7 of 8, step 8; reflow2's `close_all`): every design is taken out of the table and
//! closed once the requests holding it have let it go, within the bound the stop gives, and from then on nothing is
//! opened: a request for any design is answered 503 with a wait of 5 seconds, "this server is stopping", in
//! reflow2's words.
//!
//! **A copy of every design** (build 8 of 8, step 5; reflow2's `checkpoint_one` and `copy_unheld`; `backup.rs`
//! asks): a design open here is held for its copy as for a request, though a copy is not a use, and one that is not
//! is [`Claim`]ed, so an open of it waits until its copy has ended. A design claimed counts against the limit of
//! designs open at once, since its store is open while it is copied.
//!
//! **What a design closed here says of others is kept** (2026-12-27; [`Kept`]). `loop_status` asks it of every design the
//! caller may read, which can be more than are open at once; opened for it, each would push out one the next call needs. It
//! is read as the design is closed, and held good only while the design stays closed and its store's files are the same ones,
//! so what another program writes there is never missed.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use hub::place::Says;
use store::{Found, OpenMode, Place, StoreError};
use tokio::sync::{Mutex, watch};

use crate::below::{Below, Design as _};
use crate::folder::{Folder, NotFound};
use crate::making;

/// How long a failed open is remembered before the next request tries again (reflow2's `FAILED_OPEN_RETRY`), and
/// the wait a 503 after one asks for.
pub const FAILED_OPEN_RETRY: Duration = Duration::from_secs(30);

/// How long an open waits for a close of the same design to end before it answers "busy" (reflow2's
/// `RELEASE_WAIT`).
const RELEASE_WAIT: Duration = Duration::from_secs(30);

/// What any other 503 asks a client to wait, in seconds (reflow2's `RETRY_AFTER_SECS`).
pub const RETRY_AFTER_SECS: u64 = 5;

/// Why a stopping program serves no design, in reflow2's words (`registry_http.rs`, `service_for`).
const STOPPING: &str =
    "this server is stopping. Try again in a few seconds, when it or its replacement is up.";

/// How often the stop looks again whether a design it is closing is still held (reflow2's `released_by`).
const RELEASE_LOOK: Duration = Duration::from_millis(25);

/// Why a request was not handed a design. Each has one status, because the status is what a client acts on and the
/// words are what a person reads (reflow2's `Refusal`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// No design by that id under the folder, or the id is not an id: 404.
    NotADesign(String),
    /// Every open design is held at the limit, or a close of this design has not ended: 503, wait 5 seconds.
    Busy(String),
    /// The store would not open: 503, wait 30 seconds; remembered for as long.
    CouldNotOpen(String),
}

impl Refusal {
    /// The HTTP status.
    pub fn status(&self) -> u16 {
        match self {
            Refusal::NotADesign(_) => 404,
            Refusal::Busy(_) | Refusal::CouldNotOpen(_) => 503,
        }
    }

    /// The seconds a 503 asks the client to wait (`Retry-After`), none for a 404.
    pub fn retry_after(&self) -> Option<u64> {
        match self {
            Refusal::NotADesign(_) => None,
            Refusal::Busy(_) => Some(RETRY_AFTER_SECS),
            Refusal::CouldNotOpen(_) => Some(FAILED_OPEN_RETRY.as_secs()),
        }
    }

    /// The answer's text for a request to the design `id`, in reflow2's words (`registry_http.rs`, `refused`).
    pub fn text(&self, id: &str) -> String {
        match self {
            Refusal::NotADesign(why) => {
                format!("flo2-core could not attach to design '{id}': {why}\n")
            }
            Refusal::Busy(why) | Refusal::CouldNotOpen(why) => {
                format!("flo2-core could not serve design '{id}' right now: {why}\n")
            }
        }
    }
}

/// How the designs are held, from the command line.
#[derive(Debug, Clone, Copy)]
pub struct Settings {
    /// Every design served for reading only (`--read-only`).
    pub read_only: bool,
    /// The designs open at once (`--registry-max-open`).
    pub max_open: usize,
    /// How long an unused design stays open (`--registry-idle`); `None` never closes one for it.
    pub idle: Option<Duration>,
}

/// One design, open.
#[derive(Debug)]
struct Opened<B: Below> {
    id: String,
    store: PathBuf,
    design: B::Design,
}

/// What a design's place in the table holds.
#[derive(Debug)]
enum State<B: Below> {
    /// Not opened yet.
    NotYet,
    /// Open.
    Open(Arc<Opened<B>>),
    /// The open failed, with the refusal it gave: remembered until the slot is swept, 30 seconds after.
    Failed(Refusal),
}

/// How a design is being used: what is measured to say it is idle, least recently used, or held.
#[derive(Debug, Default)]
struct Usage {
    /// Holds alive on it. A design with any is never closed.
    holds: AtomicUsize,
    /// When a hold was last taken or let go, in milliseconds since the table was made.
    last_used_ms: AtomicU64,
    /// When the open failed, in milliseconds since the table was made; 0 when it has not.
    failed_ms: AtomicU64,
}

/// A design's place in the table.
#[derive(Debug)]
struct Slot<B: Below> {
    /// The store, as the folder found it.
    store: PathBuf,
    /// One lock for the design's open, so requests for it that come at once wait on one open, and requests for
    /// other designs wait on none of it.
    state: Mutex<State<B>>,
    usage: Arc<Usage>,
}

/// A design held for one request, or for one call until its reply has been handed back (choice R4). Clones share
/// the one hold, which is let go when the last of them is dropped. The door carries it in the request, where rmcp
/// hands it to the call with the request's other parts.
#[derive(Debug, Clone)]
pub struct Hold<B: Below>(Arc<Held<B>>);

#[derive(Debug)]
struct Held<B: Below> {
    /// `None` only once dropped, or while the design is being opened.
    opened: Option<Arc<Opened<B>>>,
    usage: Arc<Usage>,
    epoch: Instant,
    /// Whether letting it go counts as the design's last use. Not for a copy, as in reflow2: a design nobody uses is
    /// closed after the idle time however often it is copied.
    a_use: bool,
}

impl<B: Below> Drop for Held<B> {
    fn drop(&mut self) {
        // The design first, so a hold counted as gone holds nothing a close needs.
        self.opened = None;
        if self.a_use {
            self.usage
                .last_used_ms
                .store(ms_since(self.epoch), Ordering::SeqCst);
        }
        self.usage.holds.fetch_sub(1, Ordering::SeqCst);
    }
}

impl<B: Below> Hold<B> {
    fn opened(&self) -> &Opened<B> {
        match &self.0.opened {
            Some(opened) => opened,
            // A hold is handed out only once its design is open, and loses it only when dropped.
            None => unreachable!("a hold handed out holds an open design"),
        }
    }

    /// The design held.
    pub fn design(&self) -> &B::Design {
        &self.opened().design
    }

    /// The design's id, as its address named it.
    pub fn id(&self) -> &str {
        &self.opened().id
    }

    /// Where the design's store is.
    pub fn store(&self) -> &Path {
        &self.opened().store
    }
}

fn ms_since(epoch: Instant) -> u64 {
    u64::try_from(epoch.elapsed().as_millis()).unwrap_or(u64::MAX)
}

fn millis(d: Duration) -> u64 {
    u64::try_from(d.as_millis()).unwrap_or(u64::MAX)
}

/// A design taken out of the table to be closed, and the gate an open of the same design waits on until it is.
#[derive(Debug)]
struct Leaving<B: Below> {
    id: String,
    slot: Arc<Slot<B>>,
    closed: watch::Sender<()>,
}

/// A close under way: the store being closed, and the gate an open or a copy of it waits on.
#[derive(Debug)]
struct Closing {
    store: PathBuf,
    ended: watch::Receiver<()>,
}

/// A design made ready to be copied (`Designs::for_a_copy`).
#[derive(Debug)]
pub enum ForACopy<B: Below> {
    /// It is open: held until its copy has been taken through the store it holds.
    Open(Hold<B>),
    /// It is not open: its store is claimed until its copy has been taken from the disk.
    Closed(Claim<B>),
}

/// The store of a design that is not open, claimed for a copy: until this is dropped, an open of the design waits,
/// and the store counts as one of the designs open at once. One at a time, since one copy of every design runs at a
/// time.
#[derive(Debug)]
pub struct Claim<B: Below> {
    designs: Designs<B>,
    store: PathBuf,
    /// The design as it was kept when the claim was made, when that still held good: a copy may change the store's files
    /// and changes nothing the design says, so it is kept again after it.
    kept: Option<(String, Says)>,
    /// Dropped with the claim, which ends the wait of every open of the design.
    _gate: watch::Sender<()>,
}

impl<B: Below> Claim<B> {
    /// Where the design's store is.
    pub fn store(&self) -> &Path {
        &self.store
    }
}

impl<B: Below> Drop for Claim<B> {
    fn drop(&mut self) {
        if let Some((id, says)) = self.kept.take() {
            self.designs.keep(&id, self.store.clone(), Some(says));
        }
        // The claim first, then the gate, so an open that stops waiting finds the store free.
        *self.designs.copying() = None;
    }
}

/// The files of a store that is closed: each one's name, size and time. A store opened to be written makes new files,
/// whatever is then written, so while these are the same nothing was.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Files(Vec<(OsString, u64, SystemTime)>);

impl Files {
    /// Of the store at `place` now; `None` when they cannot be read, which holds nothing good.
    fn of(place: &Path) -> Option<Self> {
        let mut files = Vec::new();
        for entry in std::fs::read_dir(place).ok()? {
            let entry = entry.ok()?;
            let about = entry.metadata().ok()?;
            files.push((entry.file_name(), about.len(), about.modified().ok()?));
        }
        files.sort();
        Some(Self(files))
    }
}

/// What a design said of the others when it was closed here, and its store's files as the close left them.
#[derive(Debug, Clone)]
struct Kept {
    store: PathBuf,
    files: Files,
    says: Says,
}

impl Kept {
    /// What it said, when the store's files are still the ones the close left.
    fn if_untouched(&self) -> Option<&Says> {
        (Files::of(&self.store).as_ref() == Some(&self.files)).then_some(&self.says)
    }
}

#[derive(Debug)]
struct Inner<B: Below> {
    /// The modules below, which open and close each design.
    below: B,
    folder: Folder,
    settings: Settings,
    epoch: Instant,
    /// Each design open, being opened or whose open failed, by its id. Held only for bookkeeping, never across an
    /// open or a close.
    table: Mutex<HashMap<String, Arc<Slot<B>>>>,
    /// The designs being closed, by id: an open of one waits until its close has ended.
    closing: std::sync::Mutex<HashMap<String, Closing>>,
    /// What each design closed here said of the others, by its id, until it is opened again.
    kept: std::sync::Mutex<HashMap<String, Kept>>,
    /// The design whose store is claimed for a copy, if any ([`Claim`]). Claimed under the table's lock.
    copying: std::sync::Mutex<Option<Closing>>,
    /// Set once the program has begun to close every design for a stop: nothing is opened after that. Set and read
    /// under the lock of `closing`, so an open either begins before it or sees it.
    stopping: AtomicBool,
    /// How many opens were tried, for the tests.
    #[cfg(test)]
    opens: AtomicUsize,
}

/// The designs of one folder, each opened when a request names it and closed when unused or when room is needed.
#[derive(Debug, Clone)]
pub struct Designs<B: Below> {
    inner: Arc<Inner<B>>,
}

impl<B: Below> Designs<B> {
    /// The designs under `root`. Inside a runtime, the idle sweep starts too, every quarter of the idle time,
    /// between 1 second and 1 minute, as reflow2's; it holds the table only weakly, and ends with it.
    pub fn new(below: B, root: PathBuf, settings: Settings) -> Self {
        let designs = Self::without_the_sweep(below, root, settings);
        designs.start_the_sweep();
        designs
    }

    /// The designs under `root`, with no idle sweep of their own: a test that calls `sweep` itself, so the sweep
    /// in the background never closes a design first when the test runs past its period on a loaded machine.
    pub(crate) fn without_the_sweep(below: B, root: PathBuf, settings: Settings) -> Self {
        Self {
            inner: Arc::new(Inner {
                below,
                folder: Folder::new(root),
                settings,
                epoch: Instant::now(),
                table: Mutex::new(HashMap::new()),
                closing: std::sync::Mutex::new(HashMap::new()),
                kept: std::sync::Mutex::new(HashMap::new()),
                copying: std::sync::Mutex::new(None),
                stopping: AtomicBool::new(false),
                #[cfg(test)]
                opens: AtomicUsize::new(0),
            }),
        }
    }

    /// The modules below, which run each call on a design held here.
    pub fn below(&self) -> &B {
        &self.inner.below
    }

    fn start_the_sweep(&self) {
        let Some(idle) = self.inner.settings.idle else {
            return;
        };
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let weak = Arc::downgrade(&self.inner);
        let period = (idle / 4).clamp(Duration::from_secs(1), Duration::from_secs(60));
        runtime.spawn(async move {
            let mut tick = tokio::time::interval(period);
            tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                tick.tick().await;
                let Some(inner) = weak.upgrade() else { break };
                Designs { inner }.sweep().await;
            }
        });
    }

    fn now_ms(&self) -> u64 {
        ms_since(self.inner.epoch)
    }

    /// Close every design unused past the idle time, and forget every failed open older than 30 seconds. The ids
    /// closed.
    pub async fn sweep(&self) -> Vec<String> {
        let now = self.now_ms();
        let leaving = {
            let mut table = self.inner.table.lock().await;
            self.take_idle(&mut table, now)
        };
        self.close(leaving, "idle").await
    }

    /// Take out of the table, for closing, every design with no hold that has been unused past the idle time, or
    /// whose failed open is old enough to be tried again (reflow2's `take_idle`).
    fn take_idle(&self, table: &mut HashMap<String, Arc<Slot<B>>>, now: u64) -> Vec<Leaving<B>> {
        let idle = self.inner.settings.idle.map(millis);
        let retry = millis(FAILED_OPEN_RETRY);
        let due: Vec<String> = table
            .iter()
            .filter(|(_, s)| s.usage.holds.load(Ordering::SeqCst) == 0)
            .filter(|(_, s)| {
                let failed = s.usage.failed_ms.load(Ordering::SeqCst);
                if failed > 0 {
                    return now.saturating_sub(failed) >= retry;
                }
                idle.is_some_and(|limit| {
                    now.saturating_sub(s.usage.last_used_ms.load(Ordering::SeqCst)) >= limit
                })
            })
            .map(|(id, _)| id.clone())
            .collect();
        due.into_iter()
            .filter_map(|id| self.take_out(table, &id))
            .collect()
    }

    /// Take `id` out of the table, with its gate set up before the table is let go, so an open of it that comes
    /// after waits for its close.
    fn take_out(&self, table: &mut HashMap<String, Arc<Slot<B>>>, id: &str) -> Option<Leaving<B>> {
        let slot = table.remove(id)?;
        let (closed, waiting) = watch::channel(());
        self.inner
            .closing
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(
                id.to_string(),
                Closing {
                    store: slot.store.clone(),
                    ended: waiting,
                },
            );
        Some(Leaving {
            id: id.to_string(),
            slot,
            closed,
        })
    }

    /// Close each design taken out, on the blocking pool: the store returns when everything committed is on disk
    /// (interface 1). No session is ended (choice R3). The ids closed.
    async fn close(&self, leaving: Vec<Leaving<B>>, why: &str) -> Vec<String> {
        let mut closed = Vec::new();
        for Leaving {
            id,
            slot,
            closed: gate,
        } in leaving
        {
            let store = slot.store.clone();
            match closed_store(&self.inner.below, slot, Some(&id)).await {
                Ok(Closed::WasOpen(says)) => {
                    self.keep(&id, store, says);
                    // reflow2's line, which flo2.io's logs are read by. Closing a design ends no session here.
                    eprintln!("flo2-core: closed design {id} ({why}); 0 session(s) ended.");
                    closed.push(id.clone());
                }
                Ok(Closed::NotOpen) => {}
                Err(e) => eprintln!("flo2-core: design {id} could not be closed ({why}): {e}"),
            }
            self.let_the_gate_go(&id, gate);
        }
        closed
    }

    fn kept(&self) -> std::sync::MutexGuard<'_, HashMap<String, Kept>> {
        self.inner
            .kept
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Keep what the design `id`, closed a moment ago, said of the others. Before its gate is let go, so no open of it
    /// has begun.
    fn keep(&self, id: &str, store: PathBuf, says: Option<Says>) {
        if let (Some(says), Some(files)) = (says, Files::of(&store)) {
            let kept = Kept { store, files, says };
            self.kept().insert(id.to_string(), kept);
        }
    }

    /// The design kept whose store is `store`, by its id, when what it said still holds good.
    fn kept_of(&self, store: &Path) -> Option<(String, Says)> {
        let kept = self.kept();
        let (id, kept) = kept.iter().find(|(_, kept)| kept.store == store)?;
        Some((id.clone(), kept.if_untouched()?.clone()))
    }

    /// What the design `id` said of the others when it was last closed here, when it is still closed and its store was not
    /// written since. Nothing is opened for it, and it is no use of the design.
    pub async fn said_when_closed(&self, id: &str) -> Option<Says> {
        if self.inner.table.lock().await.contains_key(id) {
            return None;
        }
        // An open that begins after the look above changes the files, or comes too late to be missed: what is answered is
        // what the design said when it was asked.
        let kept = self.kept().get(id).cloned()?;
        kept.if_untouched().cloned()
    }

    /// The close of `id` has ended: an open of it waits no longer.
    fn let_the_gate_go(&self, id: &str, gate: watch::Sender<()>) {
        self.inner
            .closing
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(id);
        drop(gate);
    }

    /// Whether the program has begun to close every design for a stop.
    pub fn stopping(&self) -> bool {
        self.inner.stopping.load(Ordering::SeqCst)
    }

    /// For a stop (choice R6; reflow2's `close_all`): open nothing more, take every design out of the table, and
    /// close each once the requests holding it have let it go, by `deadline`. `sessions` is how many sessions the
    /// stop ended at each design's address, said on its line, as reflow2 says them. A design still held at the
    /// deadline, or whose close has not ended by then, has its store let go as the process ends, with everything
    /// committed on disk (interface 1), and it is named with which of the two it was.
    pub async fn close_all(
        &self,
        deadline: tokio::time::Instant,
        sessions: &HashMap<String, usize>,
    ) -> AllClosed {
        let leaving: Vec<Leaving<B>> = {
            let mut table = self.inner.table.lock().await;
            {
                let _closing = self
                    .inner
                    .closing
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner);
                self.inner.stopping.store(true, Ordering::SeqCst);
            }
            let ids: Vec<String> = table.keys().cloned().collect();
            ids.iter()
                .filter_map(|id| self.take_out(&mut table, id))
                .collect()
        };
        // Each design is waited for and closed on its own, so one still held takes none of the others' time.
        let mut closing = tokio::task::JoinSet::new();
        for leaving in leaving {
            let this = self.clone();
            closing.spawn(async move { this.closed_for_the_stop(leaving, deadline).await });
        }
        let mut all = AllClosed::default();
        while let Some(done) = closing.join_next().await {
            let Ok((id, outcome)) = done else { continue };
            match outcome {
                Outcome::NotOpen => continue,
                Outcome::Closed => {}
                Outcome::StillHeld => all.still_held.push(id.clone()),
                Outcome::NotFinished => all.not_finished.push(id.clone()),
                Outcome::Failed => all.failed.push(id.clone()),
            }
            let ended = sessions.get(&id).copied().unwrap_or(0);
            eprintln!(
                "flo2-core: closed design {id} (the server is stopping); {ended} session(s) ended."
            );
            all.designs += 1;
        }
        for ids in [&mut all.still_held, &mut all.not_finished, &mut all.failed] {
            ids.sort();
        }
        all
    }

    /// One design taken out for the stop: waited for until no request holds it, then closed, both by `deadline`.
    async fn closed_for_the_stop(
        &self,
        leaving: Leaving<B>,
        deadline: tokio::time::Instant,
    ) -> (String, Outcome) {
        let Leaving {
            id,
            slot,
            closed: gate,
        } = leaving;
        let released = released_by(&slot.usage, deadline).await;
        let was_open = match slot.state.try_lock() {
            Ok(state) => matches!(*state, State::Open(_)),
            // Being opened by a request placed before the stop.
            Err(_) => true,
        };
        // What it says when it did not close, if it was open at all.
        let mut why = Outcome::StillHeld;
        let closed = if released {
            match tokio::time::timeout_at(
                deadline,
                closed_store(&self.inner.below, Arc::clone(&slot), None),
            )
            .await
            {
                Ok(Ok(closed)) => Some(closed),
                Ok(Err(e)) => {
                    eprintln!(
                        "flo2-core: design {id} could not be closed (the server is stopping): {e}"
                    );
                    why = Outcome::Failed;
                    None
                }
                Err(_) => {
                    why = Outcome::NotFinished;
                    None
                }
            }
        } else {
            None
        };
        self.let_the_gate_go(&id, gate);
        let outcome = match closed {
            Some(Closed::WasOpen(_)) => Outcome::Closed,
            Some(Closed::NotOpen) => Outcome::NotOpen,
            None if was_open => why,
            None => Outcome::NotOpen,
        };
        (id, outcome)
    }

    /// How many designs have a place in the table now: open, or whose open failed.
    #[cfg(test)]
    pub async fn open_count(&self) -> usize {
        self.inner.table.lock().await.len()
    }

    /// Whether `id` names a design here, without opening it or taking a place (layer 4 of the door): a design with
    /// a place in the table is one, as in reflow2, whose table answers an open design by the id it was opened
    /// under, even after an import gave it another; any other is looked for in the folder by its identity file.
    pub async fn address(&self, id: &str) -> Result<(), Refusal> {
        // As reflow2's `service_for`: an id shaped as a path is refused as one, and every other is told the program
        // is stopping, whether the folder holds it or not.
        if self.stopping() && !crate::folder::is_a_path(id) {
            return Err(Refusal::Busy(STOPPING.to_string()));
        }
        if self.inner.table.lock().await.contains_key(id) {
            return Ok(());
        }
        self.inner
            .folder
            .find(id)
            .map(|_| ())
            .map_err(|e| Refusal::NotADesign(e.words()))
    }

    /// The views held now on every open design, and how long the oldest has been held (interface 1, section 7),
    /// for the readiness address. A design being opened or closed at this moment is passed over.
    pub async fn views(&self) -> (usize, Option<Duration>) {
        let slots: Vec<Arc<Slot<B>>> = self.inner.table.lock().await.values().cloned().collect();
        let mut held = 0;
        let mut oldest: Option<Duration> = None;
        for slot in slots {
            let Ok(state) = slot.state.try_lock() else {
                continue;
            };
            if let State::Open(opened) = &*state {
                let stats = opened.design.stats();
                held += stats.views_held;
                oldest = oldest.max(stats.oldest_view_age);
            }
        }
        (held, oldest)
    }

    /// The designs with a place in the table now, opened, being opened or closing, and how many may have one at once,
    /// for the readiness address.
    pub async fn places(&self) -> (usize, usize) {
        let held = self.inner.table.lock().await.len();
        (held, self.inner.settings.max_open)
    }

    /// The place of `id` in the table, made when it has none, and a hold counted on it, not yet holding the design.
    /// A design that needs room takes it from the least recently used with no hold, which is added to `leaving`.
    fn place(
        &self,
        table: &mut HashMap<String, Arc<Slot<B>>>,
        id: &str,
        now: u64,
        leaving: &mut Vec<Leaving<B>>,
    ) -> Result<(Arc<Slot<B>>, Held<B>), Refusal> {
        let slot = match table.get(id) {
            Some(slot) => Arc::clone(slot),
            None => {
                // Found before a place is taken, so a request naming no design never pushes a real one out.
                let store = self
                    .inner
                    .folder
                    .find(id)
                    .map_err(|e| Refusal::NotADesign(e.words()))?;
                let copied = usize::from(self.copying().is_some());
                if table.len() + copied >= self.inner.settings.max_open {
                    let Some(oldest) = least_recently_used(table) else {
                        return Err(Refusal::Busy(format!(
                            "this server holds its limit of {} open design(s) and every one is serving a request \
                             right now — '{id}' was not opened. Try again in a few seconds; if this keeps happening, \
                             raise --registry-max-open or run a second server.",
                            self.inner.settings.max_open
                        )));
                    };
                    leaving.extend(self.take_out(table, &oldest));
                }
                let slot = Arc::new(Slot {
                    store,
                    state: Mutex::new(State::NotYet),
                    usage: Arc::new(Usage::default()),
                });
                table.insert(id.to_string(), Arc::clone(&slot));
                slot
            }
        };
        // Counted under the table's lock, so a design is never taken out with a hold coming, and let go by the
        // guard however the request ends.
        slot.usage.holds.fetch_add(1, Ordering::SeqCst);
        slot.usage.last_used_ms.store(now, Ordering::SeqCst);
        let held = Held {
            opened: None,
            usage: Arc::clone(&slot.usage),
            epoch: self.inner.epoch,
            a_use: true,
        };
        Ok((slot, held))
    }

    /// The claim for a copy, looked at or changed.
    fn copying(&self) -> std::sync::MutexGuard<'_, Option<Closing>> {
        self.inner
            .copying
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// The end of the copy that has a store claimed now, if one has: of `store`, or of any.
    fn copy_ends(&self, store: Option<&Path>) -> Option<watch::Receiver<()>> {
        self.copying()
            .as_ref()
            .filter(|c| store.is_none_or(|s| c.store == s))
            .map(|c| c.ended.clone())
    }

    /// The design `id`, whose store is `store`, made ready to be copied (reflow2's `checkpoint_one`): held when it
    /// is open here, under whatever id it was opened, or being opened; otherwise its store is claimed, once any close
    /// of it has ended and there is room for one more open store, which is made as a request makes it, by closing the
    /// least recently used design with no hold. Waited for up to `within`. An error is whether it was open, and why
    /// it cannot be copied.
    pub async fn for_a_copy(
        &self,
        id: &str,
        store: &Path,
        within: Duration,
    ) -> Result<ForACopy<B>, (bool, String)> {
        let until = tokio::time::Instant::now() + within;
        loop {
            let closed_first = {
                let mut table = self.inner.table.lock().await;
                if self.stopping() {
                    return Err((false, STOPPING.to_string()));
                }
                // Under the table's lock, so no open can start between the look and the claim.
                let open = table
                    .iter()
                    .find(|(_, slot)| slot.store == store)
                    .map(|(id, slot)| (id.clone(), Arc::clone(slot)));
                if let Some((opened_as, slot)) = open {
                    slot.usage.holds.fetch_add(1, Ordering::SeqCst);
                    let mut held = Held {
                        opened: None,
                        usage: Arc::clone(&slot.usage),
                        epoch: self.inner.epoch,
                        a_use: false,
                    };
                    drop(table);
                    // A task of its own, as a request's open is: a copy given up at a stop leaves no open half done.
                    let this = self.clone();
                    let opened = tokio::spawn(async move { this.opened(&opened_as, &slot).await })
                        .await
                        .unwrap_or_else(|e| {
                            Err(Refusal::CouldNotOpen(format!("the open task failed: {e}")))
                        });
                    let opened = opened.map_err(|refusal| {
                        let (Refusal::NotADesign(why)
                        | Refusal::Busy(why)
                        | Refusal::CouldNotOpen(why)) = refusal;
                        (true, format!("it could not be opened: {why}"))
                    })?;
                    held.opened = Some(opened);
                    return Ok(ForACopy::Open(Hold(Arc::new(held))));
                }
                let being_closed = self
                    .inner
                    .closing
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .values()
                    .find(|c| c.store == store)
                    .map(|c| c.ended.clone());
                if being_closed.is_some() {
                    being_closed
                } else {
                    let make_room = table.len() >= self.inner.settings.max_open;
                    let leaving = make_room
                        .then(|| least_recently_used(&table))
                        .flatten()
                        .and_then(|oldest| self.take_out(&mut table, &oldest));
                    if make_room && leaving.is_none() {
                        None
                    } else {
                        let (gate, ended) = watch::channel(());
                        *self.copying() = Some(Closing {
                            store: store.to_path_buf(),
                            ended,
                        });
                        let claim = Claim {
                            designs: self.clone(),
                            store: store.to_path_buf(),
                            kept: self.kept_of(store),
                            _gate: gate,
                        };
                        drop(table);
                        if let Some(leaving) = leaving {
                            let this = self.clone();
                            let why = format!("to make room for a copy of {id}");
                            let _ =
                                tokio::spawn(async move { this.close(vec![leaving], &why).await })
                                    .await;
                        }
                        return Ok(ForACopy::Closed(claim));
                    }
                }
            };
            let why = match closed_first {
                Some(mut ended) => {
                    if tokio::time::timeout_at(until, ended.changed())
                        .await
                        .is_ok()
                    {
                        continue;
                    }
                    "it was closed a moment ago and a request was still finishing on it".to_string()
                }
                None => {
                    if tokio::time::Instant::now() < until {
                        tokio::time::sleep(RELEASE_LOOK).await;
                        continue;
                    }
                    format!(
                        "this server holds its limit of {} open design(s) and every one was serving a request for \
                         {}s, so there was no room to open this one's store for a copy (--registry-max-open)",
                        self.inner.settings.max_open,
                        within.as_secs()
                    )
                }
            };
            return Err((false, why));
        }
    }

    /// The design `id` names, opened if it is not, held for the one who asked until the hold is dropped.
    pub async fn hold(&self, id: &str) -> Result<Hold<B>, Refusal> {
        let until = tokio::time::Instant::now() + RELEASE_WAIT;
        let placed = loop {
            let now = self.now_ms();
            let (placed, leaving, room_after) = {
                let mut table = self.inner.table.lock().await;
                // Under the table's lock, so a request is either placed before the stop takes every design out, and
                // waited for, or refused.
                if self.stopping() {
                    return Err(Refusal::Busy(STOPPING.to_string()));
                }
                let mut leaving = self.take_idle(&mut table, now);
                let placed = self.place(&mut table, id, now, &mut leaving);
                // Room a copy has taken is given back in a moment: waited for, as an open of the design being copied
                // waits, so a copy makes no request be told to come again.
                let room_after = match &placed {
                    Err(Refusal::Busy(_)) => self.copy_ends(None),
                    _ => None,
                };
                (placed, leaving, room_after)
            };
            // What was taken out is closed whatever this request is answered, and the close and the open run as tasks
            // of their own: a request given up while it waits leaves neither half done.
            if !leaving.is_empty() {
                let this = self.clone();
                let why = format!("to make room for {id}");
                let _ = tokio::spawn(async move { this.close(leaving, &why).await }).await;
            }
            let Some(mut copied) = room_after else {
                break placed;
            };
            if tokio::time::timeout_at(until, copied.changed())
                .await
                .is_err()
            {
                break placed;
            }
        };
        let (slot, mut held) = placed?;
        let opened = {
            let (this, slot, asked) = (self.clone(), Arc::clone(&slot), id.to_string());
            tokio::spawn(async move { this.opened(&asked, &slot).await })
                .await
                .unwrap_or_else(|e| {
                    Err(Refusal::CouldNotOpen(format!("the open task failed: {e}")))
                })
        };
        // A passing refusal leaves the place not opened, with no hold: the next request opens afresh, and a design
        // that needs room may take it first.
        let opened = opened?;
        held.opened = Some(opened);
        Ok(Hold(Arc::new(held)))
    }

    /// The design in `slot`, opened now when it is not open, under the slot's own lock.
    async fn opened(&self, id: &str, slot: &Slot<B>) -> Result<Arc<Opened<B>>, Refusal> {
        let mut state = slot.state.lock().await;
        if matches!(*state, State::NotYet) {
            match self.open(id, &slot.store).await {
                Ok(opened) => *state = State::Open(Arc::new(opened)),
                // Passing: not remembered.
                Err(busy @ Refusal::Busy(_)) => return Err(busy),
                Err(refusal) => {
                    // Remembered from now, and swept 30 seconds after.
                    let _ = slot.usage.failed_ms.compare_exchange(
                        0,
                        self.now_ms().max(1),
                        Ordering::SeqCst,
                        Ordering::SeqCst,
                    );
                    *state = State::Failed(refusal);
                }
            }
        }
        match &*state {
            State::Open(opened) => Ok(Arc::clone(opened)),
            State::Failed(refusal) => Err(refusal.clone()),
            State::NotYet => Err(Refusal::Busy(format!(
                "design '{id}' was closed and a request is still finishing on it; it will reopen once that request \
                 ends. Try again in a few seconds."
            ))),
        }
    }

    /// Open the design `id` at `store`, once any close of it has ended.
    async fn open(&self, id: &str, store: &Path) -> Result<Opened<B>, Refusal> {
        let waiting = {
            let closing = self
                .inner
                .closing
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            // A request placed just before the stop opens nothing: the stop is waiting for it to let go.
            if self.inner.stopping.load(Ordering::SeqCst) {
                return Err(Refusal::Busy(STOPPING.to_string()));
            }
            closing.get(id).map(|c| c.ended.clone())
        };
        if let Some(mut waiting) = waiting {
            // The close drops its side of the gate when it has ended, which ends this wait.
            let ended = tokio::time::timeout(RELEASE_WAIT, waiting.changed()).await;
            if ended.is_err() {
                return Err(Refusal::Busy(format!(
                    "design '{id}' was closed and a request is still finishing on it; it will reopen once that \
                     request ends. Try again in a few seconds."
                )));
            }
        }
        // Nor while its store is open for a copy, which is over in a moment (reflow2's `open_design`).
        if let Some(mut copied) = self.copy_ends(Some(store)) {
            let ended = tokio::time::timeout(RELEASE_WAIT, copied.changed()).await;
            if ended.is_err() {
                return Err(Refusal::Busy(format!(
                    "design '{id}' is being copied for a backup and its copy has not finished; it opens as soon as it \
                     does. Try again in a few seconds."
                )));
            }
        }
        #[cfg(test)]
        self.inner.opens.fetch_add(1, Ordering::SeqCst);
        self.kept().remove(id);
        let read_only = self.inner.settings.read_only;
        let (below, asked, at) = (
            self.inner.below.clone(),
            id.to_string(),
            store.to_path_buf(),
        );
        let opened = tokio::task::spawn_blocking(move || open_at(&below, &asked, &at, read_only))
            .await
            .map_err(|e| Refusal::CouldNotOpen(format!("the open task failed: {e}")))?;
        // Each open is said, and each failed one with why and its folder, for the operator.
        match &opened {
            Ok(_) => eprintln!("flo2-core: opened design {id}."),
            Err(Refusal::NotADesign(why) | Refusal::Busy(why) | Refusal::CouldNotOpen(why)) => {
                eprintln!(
                    "flo2-core: could not open design {id} ({}): {why}",
                    store.display()
                )
            }
        }
        opened
    }

    /// How many opens were tried.
    #[cfg(test)]
    pub(crate) fn opens(&self) -> usize {
        self.inner.opens.load(Ordering::SeqCst)
    }
}

/// The design used least recently that has no hold, if any.
fn least_recently_used<B: Below>(table: &HashMap<String, Arc<Slot<B>>>) -> Option<String> {
    table
        .iter()
        .filter(|(_, s)| s.usage.holds.load(Ordering::SeqCst) == 0)
        .min_by_key(|(_, s)| s.usage.last_used_ms.load(Ordering::SeqCst))
        .map(|(id, _)| id.clone())
}

/// What a close found.
#[derive(Debug)]
enum Closed {
    /// The design was open, and is closed; with what it said of the others, when that was asked and could be read.
    WasOpen(Option<Says>),
    /// It was not open.
    NotOpen,
}

/// Close the store of the design in `slot`, on the blocking pool. With `keep_as`, what the design says of the others is
/// read first, as the design of that id; one it cannot be read of is closed all the same. No hold is left on a design
/// taken out (`take_idle`, `hold`, `close_all`), and a hold lets its design go before it is counted as gone.
async fn closed_store<B: Below>(
    below: &B,
    slot: Arc<Slot<B>>,
    keep_as: Option<&str>,
) -> Result<Closed, String> {
    let (below, keep_as) = (below.clone(), keep_as.map(str::to_string));
    tokio::task::spawn_blocking(move || {
        let state = std::mem::replace(&mut *slot.state.blocking_lock(), State::NotYet);
        let State::Open(opened) = state else {
            return Ok(Closed::NotOpen);
        };
        let opened = Arc::try_unwrap(opened).map_err(|_| "a request still holds it".to_string())?;
        // One that took another id while it was open is no longer found under this one, so nothing is kept for it.
        let says = keep_as
            .filter(|id| opened.design.id() == *id)
            .and_then(|id| opened.design.says_of_others(&id).ok());
        let store = below.take_apart(opened.design)?;
        below.close(store).map_err(|e| e.to_string())?;
        Ok(Closed::WasOpen(says))
    })
    .await
    .unwrap_or_else(|e| Err(format!("the close stopped before it ended: {e}")))
}

/// Wait until no request holds the design whose use is `usage`, or `deadline` passes; whether it was let go
/// (reflow2's `released_by`, which looks every 25 milliseconds).
async fn released_by(usage: &Usage, deadline: tokio::time::Instant) -> bool {
    loop {
        if usage.holds.load(Ordering::SeqCst) == 0 {
            return true;
        }
        if tokio::time::Instant::now() >= deadline {
            return false;
        }
        tokio::time::sleep(RELEASE_LOOK).await;
    }
}

/// What became of one design at the stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    /// Its store was closed.
    Closed,
    /// It was not open: its open had failed, or had not begun.
    NotOpen,
    /// A request still held it at the deadline.
    StillHeld,
    /// No request held it, and its close had begun and did not end by the deadline.
    NotFinished,
    /// Its close failed, which was said when it did.
    Failed,
}

/// What the stop's close did: the designs closed, and those whose store was not let go cleanly by its deadline, told
/// apart by why (`close_all`).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct AllClosed {
    /// Designs closed, or let go as the process ends.
    pub designs: usize,
    /// Designs a request still held at the deadline, by id.
    pub still_held: Vec<String>,
    /// Designs whose close had begun and had not ended at the deadline, by id: a slow disk, say.
    pub not_finished: Vec<String>,
    /// Designs whose close failed, by id.
    pub failed: Vec<String>,
}

/// Open the store at `store` and put the design together: the store's own record must name `id`, the id its
/// identity file named (choice R1). Hosted, nothing is written to make a design servable: a store with no store, or
/// with a record naming another id, is not served, and the log says which folder.
fn open_at<B: Below>(
    below: &B,
    id: &str,
    store: &Path,
    read_only: bool,
) -> Result<Opened<B>, Refusal> {
    let mode = if read_only {
        OpenMode::ReadOnly
    } else {
        OpenMode::OpenExisting
    };
    let place = Place::Folder(store.to_path_buf());
    if mode == OpenMode::OpenExisting {
        below.look_first(&place).map_err(Refusal::CouldNotOpen)?;
    }
    let opened = match below.open(&place, mode) {
        Ok(opened) => opened,
        Err(StoreError::PlaceMismatch {
            found: Found::NoStore,
            ..
        }) => {
            return Err(Refusal::NotADesign(
                NotFound::StoreMissing {
                    requested: id.to_string(),
                    store: store.display().to_string(),
                }
                .words(),
            ));
        }
        Err(e) => {
            return Err(Refusal::CouldNotOpen(format!(
                "the design at {} could not be opened: {e}",
                store.display()
            )));
        }
    };
    let design = below
        .put_together(&place, opened, None)
        .map_err(Refusal::CouldNotOpen)?;
    let recorded = design.id();
    if recorded != id {
        // Not served: the store is let go at once, so nothing holds it.
        let _ = below.take_apart(design).map(|store| below.close(store));
        return Err(Refusal::NotADesign(format!(
            "the identity file beside the design at {} names the id {id}, and the design's own record names \
             {recorded}. Nothing was served; the file is never rewritten.",
            store.display()
        )));
    }
    Ok(Opened {
        id: id.to_string(),
        store: store.to_path_buf(),
        design,
    })
}

/// After a call: when the design took another id under it (an import into an empty design, detailed design 8), the
/// identity file follows the design's own record, as on a person's own machine (`local.rs`), so the next open finds
/// the design under its new id.
pub fn follow_the_record<B: Below>(hold: &Hold<B>, id_before: &str) -> Result<(), String> {
    let design = hold.design();
    let id_after = design.id();
    if id_after == id_before {
        return Ok(());
    }
    making::adopted(hold.store(), &id_after, &design.name()).map_err(|e| {
        format!(
            "the design at {} took the id {id_after}, and the identity file beside it could not be written: {e}",
            hold.store().display()
        )
    })
}

#[cfg(all(test, feature = "rocksdb"))]
pub(crate) mod tests {
    use super::*;
    use crate::AsItRuns;
    use crate::folder::store_under;
    use crate::local::{Making, OwnDesign};
    use store::Store;

    /// The real modules below.
    pub(crate) fn real() -> AsItRuns {
        AsItRuns::new().unwrap()
    }

    pub(crate) fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("flo2-core-designs-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A design made in `root/dir` with reflow2's hosted layout, closed; its id.
    pub(crate) fn made(root: &Path, dir: &str) -> String {
        let store = store_under(&root.join(dir));
        let own = OwnDesign::at_start(real(), store.clone(), Making::AtStart, false).unwrap();
        own.close().unwrap();
        making::read(&store).unwrap().unwrap().graph_id
    }

    /// The designs under `root`, with no sweep in the background: these tests call `sweep` themselves. The sweep
    /// in the background is checked over HTTP (`the_idle_sweep_closes_a_design_and_closing_it_ends_no_session`).
    pub(crate) fn designs(
        root: &Path,
        max_open: usize,
        idle: Option<Duration>,
    ) -> Designs<AsItRuns> {
        Designs::without_the_sweep(
            real(),
            root.to_path_buf(),
            Settings {
                read_only: false,
                max_open,
                idle,
            },
        )
    }

    /// Make every open of `id` wait, as one that comes while the design is being closed waits, until the gate is let
    /// go with [`open_again`]: how a test keeps a call waiting for a design without a time of its own.
    pub(crate) fn being_closed(d: &Designs<AsItRuns>, id: &str) -> watch::Sender<()> {
        let (gate, waiting) = watch::channel(());
        d.inner.closing.lock().unwrap().insert(
            id.to_string(),
            Closing {
                store: d.inner.folder.find(id).unwrap(),
                ended: waiting,
            },
        );
        gate
    }

    /// The close `being_closed` stood for has ended.
    pub(crate) fn open_again(d: &Designs<AsItRuns>, id: &str, gate: watch::Sender<()>) {
        d.let_the_gate_go(id, gate);
    }

    /// Close every design still open, then remove `root`: how a test here ends. A store just opened tidies its files
    /// in the background, which can write a new table file while the folder is being removed, and the removal then
    /// fails with "Directory not empty" (10 of 1,000 loaded runs on 2026-12-21, each leaving one new `.sst`). A hold
    /// let go by a reply is waited for.
    pub(crate) async fn closed_and_removed(d: &Designs<AsItRuns>, root: &Path) {
        let until = Instant::now() + Duration::from_secs(30);
        let leaving: Vec<Leaving<AsItRuns>> = {
            let mut table = d.inner.table.lock().await;
            for (id, slot) in table.iter() {
                while slot.usage.holds.load(Ordering::SeqCst) > 0 {
                    assert!(Instant::now() < until, "design {id} is still held");
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
            }
            let ids: Vec<String> = table.keys().cloned().collect();
            ids.iter()
                .filter_map(|id| d.take_out(&mut table, id))
                .collect()
        };
        let mut open = Vec::new();
        for one in &leaving {
            if matches!(*one.slot.state.lock().await, State::Open(_)) {
                open.push(one.id.clone());
            }
        }
        assert_eq!(d.close(leaving, "the test is over").await, open);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_design_is_opened_once_however_many_ask_at_once() {
        let root = scratch("once");
        let id = made(&root, "one");
        let d = designs(&root, 8, None);
        let asks: Vec<_> = (0..8)
            .map(|_| {
                let d = d.clone();
                let id = id.clone();
                tokio::spawn(async move { d.hold(&id).await })
            })
            .collect();
        let mut holds = Vec::new();
        for ask in asks {
            holds.push(ask.await.unwrap().expect("each is answered"));
        }
        assert_eq!(d.opens(), 1, "one open for eight requests");
        assert!(holds.iter().all(|h| h.id() == id && h.design().id() == id));
        drop(holds);
        assert_eq!(d.hold(&id).await.unwrap().id(), id);
        assert_eq!(d.opens(), 1, "reused while open");
        closed_and_removed(&d, &root).await;
    }

    /// The cause found on flo2.io on 2026-12-27: `loop_status` at a design's own address asks every design the caller may
    /// read what it says of the others. With more of them than are held open at once, each call closed the designs the next
    /// one needed, and opened every one again.
    #[tokio::test(flavor = "multi_thread")]
    async fn more_designs_than_places_are_asked_what_they_say_of_one_another_and_opened_once_for_it()
     {
        use crate::session::{CallerRule, Finder};
        let root = scratch("asked");
        let ids = ["one", "two", "three", "four", "five"].map(|name| made(&root, name));
        let d = designs(&root, 2, None);
        let ask = || {
            let meta = serde_json::json!({"reflow2/readable_graph_ids": ids});
            let gateway = CallerRule::hosted(Some("a gateway"));
            let stop = callpath::session::Stop::default();
            let finder = Finder::for_call(&d, &ids[0], &gateway, meta.as_object(), stop.clone());
            let (here, until) = (
                ids[0].clone(),
                hub::far::Until {
                    by: None,
                    stop: stop.signal(),
                },
            );
            tokio::task::spawn_blocking(move || {
                hub::place::places(&finder, &here, &until).expect("others are reached")
            })
        };
        let first = ask().await.unwrap();
        assert_eq!(
            (first.said.len(), first.not_read.len()),
            (4, 0),
            "{first:?}"
        );
        assert_eq!(d.opens(), 4);
        let second = ask().await.unwrap();
        assert_eq!(second, first);
        assert_eq!(d.opens(), 4, "nothing was opened for the second");
        // Another program opens one of them: its files are other ones, so it is opened and read here again.
        let own = OwnDesign::at_start(
            real(),
            store_under(&root.join("two")),
            Making::AtStart,
            false,
        );
        own.unwrap().close().unwrap();
        assert_eq!(ask().await.unwrap(), first);
        assert_eq!(d.opens(), 5);
        closed_and_removed(&d, &root).await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn at_the_limit_the_oldest_design_with_no_hold_is_closed_and_with_all_held_the_answer_is_busy()
     {
        let root = scratch("limit");
        let a = made(&root, "a");
        let b = made(&root, "b");
        let d = designs(&root, 1, None);
        let held_a = d.hold(&a).await.unwrap();
        let busy = d.hold(&b).await.unwrap_err();
        assert_eq!(busy.status(), 503);
        assert_eq!(busy.retry_after(), Some(5));
        assert_eq!(
            busy.text(&b),
            format!(
                "flo2-core could not serve design '{b}' right now: this server holds its limit of 1 open \
                 design(s) and every one is serving a request right now — '{b}' was not opened. Try again in a \
                 few seconds; if this keeps happening, raise --registry-max-open or run a second server.\n"
            )
        );
        // A clone of a hold is the same hold: let go only when the last is dropped.
        let clone = held_a.clone();
        drop(held_a);
        assert!(d.hold(&b).await.is_err(), "the clone still holds it");
        drop(clone);
        let held_b = d.hold(&b).await.expect("room is made by closing a");
        assert_eq!(d.open_count().await, 1);
        drop(held_b);
        // a's store was closed, so it opens again, closing b.
        assert_eq!(d.hold(&a).await.unwrap().design().id(), a);
        assert_eq!(d.opens(), 3);
        closed_and_removed(&d, &root).await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_failed_open_is_remembered_for_30_seconds_and_an_unknown_id_takes_no_place() {
        let root = scratch("failed");
        let good = made(&root, "good");
        let broken = made(&root, "broken");
        // The store is there and will not open: RocksDB reads a CURRENT file that names no manifest.
        let store = store_under(&root.join("broken"));
        std::fs::remove_dir_all(&store).unwrap();
        std::fs::create_dir_all(&store).unwrap();
        std::fs::write(store.join("CURRENT"), "MANIFEST-999999\n").unwrap();
        let d = designs(&root, 1, None);
        let first = d.hold(&broken).await.unwrap_err();
        assert!(matches!(first, Refusal::CouldNotOpen(_)), "{first:?}");
        assert_eq!(first.retry_after(), Some(30));
        let second = d.hold(&broken).await.unwrap_err();
        assert_eq!(second, first, "the same refusal, remembered");
        assert_eq!(d.opens(), 1, "no second open within 30 seconds");
        // An id that names nothing is 404, and pushes nothing out.
        let unknown = d.hold("0000000000000000").await.unwrap_err();
        assert_eq!(unknown.status(), 404);
        assert!(unknown.retry_after().is_none());
        assert!(unknown.text("0000000000000000").starts_with(
            "flo2-core could not attach to design '0000000000000000': no design named"
        ));
        assert_eq!(d.open_count().await, 1);
        // A failed open takes a place, and is the least recently used with no hold: it makes room.
        assert_eq!(d.hold(&good).await.unwrap().id(), good);
        closed_and_removed(&d, &root).await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn the_sweep_closes_a_design_unused_past_the_idle_time_and_not_one_held() {
        let root = scratch("idle");
        let a = made(&root, "a");
        let b = made(&root, "b");
        let d = designs(&root, 8, Some(Duration::from_millis(20)));
        drop(d.hold(&a).await.unwrap());
        let held_b = d.hold(&b).await.unwrap();
        tokio::time::sleep(Duration::from_millis(40)).await;
        assert_eq!(d.sweep().await, vec![a.clone()], "only the unused one");
        assert_eq!(d.open_count().await, 1);
        drop(held_b);
        tokio::time::sleep(Duration::from_millis(40)).await;
        assert_eq!(d.sweep().await, vec![b.clone()]);
        // A closed design opens again on the next request.
        assert_eq!(d.hold(&a).await.unwrap().design().id(), a);
        closed_and_removed(&d, &root).await;
    }

    /// The stop (choice R6, reflow2's `close_all`): a design whose last hold is let go while the stop waits is
    /// closed, one still held at the deadline is named and not closed, and the table opens nothing more. The hold
    /// on `a` is let go on the event that the stop has begun, not after a time.
    #[tokio::test(flavor = "multi_thread")]
    async fn the_stop_closes_each_design_once_let_go_names_one_still_held_and_opens_nothing_more() {
        let root = scratch("stop");
        let a = made(&root, "a");
        let b = made(&root, "b");
        let d = designs(&root, 8, None);
        let held_a = d.hold(&a).await.unwrap();
        let held_b = d.hold(&b).await.unwrap();
        let watching = d.clone();
        let letting_go = tokio::spawn(async move {
            while !watching.stopping() {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            drop(held_a);
        });
        let sessions = HashMap::from([(a.clone(), 2)]);
        let all = d
            .close_all(
                tokio::time::Instant::now() + crate::stopping::CLOSE_BOUND,
                &sessions,
            )
            .await;
        letting_go.await.unwrap();
        assert_eq!(all.designs, 2);
        assert_eq!(all.still_held, vec![b.clone()]);
        assert_eq!(d.open_count().await, 0, "every design was taken out");
        let stopping = d.hold(&a).await.unwrap_err();
        assert_eq!(stopping.status(), 503);
        assert_eq!(stopping.retry_after(), Some(5));
        assert_eq!(
            stopping.text(&a),
            format!(
                "flo2-core could not serve design '{a}' right now: this server is stopping. Try again in a few \
                 seconds, when it or its replacement is up.\n"
            )
        );
        assert_eq!(d.address(&b).await.unwrap_err(), stopping_refusal());
        assert_eq!(d.opens(), 2, "nothing opened after the stop");
        // a's store was closed; b's is let go when its hold is.
        drop(held_b);
        for dir in ["a", "b"] {
            let taken = Store::open(
                &Place::Folder(store_under(&root.join(dir))),
                &callpath::key_spaces(),
                OpenMode::OpenExisting,
            );
            assert!(taken.is_ok(), "{dir}: {taken:?}");
            taken.unwrap().close().unwrap();
        }
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// The claim of `id`, which is not open, for a copy.
    async fn claimed(
        d: &Designs<AsItRuns>,
        root: &Path,
        dir: &str,
        id: &str,
        within: Duration,
    ) -> Claim<AsItRuns> {
        let ready = d
            .for_a_copy(id, &store_under(&root.join(dir)), within)
            .await
            .unwrap();
        match ready {
            ForACopy::Closed(claim) => claim,
            ForACopy::Open(_) => panic!("{dir} is not open"),
        }
    }

    /// reflow2's `an_open_waits_for_a_copy_of_the_store_rather_than_failing`: a request for a design being copied from
    /// the disk is answered once the copy has ended, and one for another design is not held up.
    #[tokio::test(flavor = "multi_thread")]
    async fn an_open_waits_for_a_copy_of_the_design_rather_than_failing() {
        let root = scratch("copied");
        let a = made(&root, "a");
        let b = made(&root, "b");
        let d = designs(&root, 8, None);
        let claim = claimed(&d, &root, "a", &a, Duration::ZERO).await;
        // The copy holds the store itself, so an open that did not wait would be refused.
        let copying = Store::open(
            &Place::Folder(claim.store().to_path_buf()),
            &callpath::key_spaces(),
            OpenMode::OpenExisting,
        )
        .unwrap();
        let waiting = {
            let (d, a) = (d.clone(), a.clone());
            tokio::spawn(async move { d.hold(&a).await.map(|h| h.design().id()) })
        };
        assert_eq!(d.hold(&b).await.unwrap().id(), b, "another is served");
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert!(!waiting.is_finished(), "it waits while the copy runs");
        assert_eq!(d.opens(), 1, "and has not tried");
        copying.close().unwrap();
        drop(claim);
        assert_eq!(waiting.await.unwrap(), Ok(a));
        closed_and_removed(&d, &root).await;
    }

    /// No more stores are open at once than the limit allows, a copy's included. A copy waits for room while every
    /// design is held, and takes it as a request does; a request that finds the last of the room taken by a copy
    /// waits for the copy, and is not told to come again.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_copy_counts_against_the_limit_and_makes_no_request_come_again() {
        let root = scratch("copy-room");
        let a = made(&root, "a");
        let b = made(&root, "b");
        let d = designs(&root, 1, None);
        let store_b = store_under(&root.join("b"));
        let held = d.hold(&a).await.unwrap();
        let (was_open, why) = d
            .for_a_copy(&b, &store_b, Duration::from_millis(60))
            .await
            .unwrap_err();
        assert!(!was_open);
        assert!(
            why.starts_with(
                "this server holds its limit of 1 open design(s) and every one was serving"
            ),
            "{why}"
        );
        drop(held);
        let claim = claimed(&d, &root, "b", &b, Duration::from_secs(30)).await;
        assert_eq!(d.open_count().await, 0, "a was closed to make room");
        let waiting = {
            let (d, a) = (d.clone(), a.clone());
            tokio::spawn(async move { d.hold(&a).await.map(|h| h.design().id()) })
        };
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert!(!waiting.is_finished(), "the copy has the only room");
        assert_eq!(d.opens(), 1);
        drop(claim);
        assert_eq!(waiting.await.unwrap(), Ok(a));
        closed_and_removed(&d, &root).await;
    }

    /// An open design is held while it is copied, so it is not closed under its copy, and being copied is not a use
    /// of it, as in reflow2: the idle sweep closes it when it would have.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_design_being_copied_is_not_closed_and_a_copy_is_not_a_use() {
        let root = scratch("copy-idle");
        let a = made(&root, "a");
        let idle = Duration::from_millis(500);
        let d = designs(&root, 8, Some(idle));
        drop(d.hold(&a).await.unwrap());
        tokio::time::sleep(idle).await;
        let ready = d
            .for_a_copy(&a, &store_under(&root.join("a")), Duration::ZERO)
            .await
            .unwrap();
        assert!(matches!(ready, ForACopy::Open(_)));
        assert!(d.sweep().await.is_empty(), "not while it is copied");
        drop(ready);
        assert_eq!(d.sweep().await, vec![a], "at once when it is over");
        closed_and_removed(&d, &root).await;
    }

    fn stopping_refusal() -> Refusal {
        Refusal::Busy(STOPPING.to_string())
    }

    /// The design in the store at `folder` made to say it is written under schema version `to`, where it said `from`:
    /// the one number changed in the design's own record, as a program with that version would have written it.
    pub fn written_under(folder: &Path, from: u8, to: u8) {
        let store = Store::open(
            &Place::Folder(folder.to_path_buf()),
            &callpath::key_spaces(),
            OpenMode::OpenExisting,
        )
        .unwrap();
        let (space, key, name) = ("meta", b"design", b"schema_version");
        let mut record = store.view().unwrap().get(space, key).unwrap().unwrap();
        let at = record.windows(name.len()).position(|w| w == name).unwrap() + name.len();
        assert_eq!(
            record[at], from,
            "the version, a small number, follows its name"
        );
        record[at] = to;
        let mut change = store::Batch::new();
        change.put(space, key, record);
        store.commit(change).unwrap();
        store.close().unwrap();
    }

    /// Every file below `folder`, with its bytes.
    pub fn files_below(folder: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
        let mut found = std::collections::BTreeMap::new();
        let mut folders = vec![folder.to_path_buf()];
        while let Some(next) = folders.pop() {
            for entry in std::fs::read_dir(next).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                } else {
                    let bytes = std::fs::read(&path).unwrap();
                    found.insert(path, bytes);
                }
            }
        }
        found
    }

    /// The owner's decision of 2026-12-17: a design written under a schema version this program does not know is not
    /// opened, hosted, on a person's own machine or for reading only, and not one of its files is changed. Opening a
    /// store for writing changes its files, so the version is looked at before that.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_design_written_under_a_version_not_known_is_refused_with_every_file_as_it_was() {
        let root = scratch("version");
        let a = made(&root, "a");
        let store = store_under(&root.join("a"));
        written_under(&store, 2, 3);
        let before = files_below(&root);
        let words = "this design is written under schema version 3, and this program knows schema versions 1, 2. Read \
                     under a version it was not written under, it could show less than is there, so it was not \
                     opened, and nothing in it was changed. Open it with a newer flo2-core, one that knows schema \
                     version 3.";
        let refused = designs(&root, 8, None).hold(&a).await.unwrap_err();
        assert_eq!(refused.status(), 503);
        assert!(refused.text(&a).contains(words), "{}", refused.text(&a));
        for read_only in [false, true] {
            let own = OwnDesign::waiting(real(), store.clone(), Making::Never, read_only);
            assert_eq!(own.open_now(false).unwrap_err().words(), words);
        }
        let changed: Vec<_> = {
            let after = files_below(&root);
            let same = |path: &PathBuf| before.get(path) == after.get(path);
            before
                .keys()
                .chain(after.keys())
                .filter(|path| !same(path))
                .cloned()
                .collect()
        };
        assert!(changed.is_empty(), "changed by a refused open: {changed:?}");
        // Put back to the version it was written under, it is the design it was.
        written_under(&store, 3, 2);
        let d = designs(&root, 8, None);
        assert_eq!(d.hold(&a).await.unwrap().id(), a);
        closed_and_removed(&d, &root).await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_store_whose_record_names_another_id_is_not_served() {
        let root = scratch("another");
        let a = made(&root, "a");
        made(&root, "b");
        // The folder b's identity file now names an id its store does not hold.
        let store_b = store_under(&root.join("b"));
        std::fs::remove_file(making::identity_path(&store_b)).unwrap();
        making::write_once(&store_b, &making::from_record("ffffffffffffffff", "b")).unwrap();
        let d = designs(&root, 8, None);
        let refused = d.hold("ffffffffffffffff").await.unwrap_err();
        assert_eq!(refused.status(), 404);
        assert!(
            refused
                .text("ffffffffffffffff")
                .contains("names the id ffffffffffffffff, and the design's own record names"),
            "{refused:?}"
        );
        // Its store was let go: the other design is served, and b's store can be taken by another open.
        assert_eq!(d.hold(&a).await.unwrap().id(), a);
        let taken = Store::open(
            &Place::Folder(store_b),
            &callpath::key_spaces(),
            OpenMode::OpenExisting,
        );
        assert!(taken.is_ok(), "the refused store is not held: {taken:?}");
        taken.unwrap().close().unwrap();
        closed_and_removed(&d, &root).await;
    }
}
