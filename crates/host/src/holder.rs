//! The holder: one design held for every session on a person's own machine (detailed design 13, file `holder.rs`;
//! choice R7).
//!
//! The store lets one process open it. So the first program started on a design that has no holder starts one,
//! `flo2-core --graph-path P --hold`, detached, and every session's program passes its input and output through it.
//! The holder serves each connection as a session of its own (interface 9, rule 8).
//!
//! Where it is met: a folder only this account can open, `<runtime folder>/flo2-core-<account number>`, where the
//! runtime folder is `XDG_RUNTIME_DIR`, or the temporary folder. In it, for each design, a socket and a log named by
//! the store's place, `<place key>.sock` and `<place key>.log`, and the file by which programs take turns at opening the
//! design, `<place key>.turn`. The place and not the design's id names them, because
//! a design not yet made has no id, and a folder copied whole holds the same id as the one it was copied from.
//!
//! Who holds it: a holder takes a lock on its log for as long as it runs, and the one that gets it is the holder. The
//! others end at once, as does one that finds another holder of the same design running. A program waits up to 30
//! seconds for a holder to answer.
//!
//! What it keeps: its folder, its log and its socket, which a cleaner of the temporary folder, or a person, may
//! remove while it runs. It holds a shared lock on its folder, which keeps a cleaner that honours such locks away,
//! and every second, and before it waits for a connection, it looks that its socket and its log are still the files
//! it made. One removed or replaced is made again at the same path, in the folder made again if that went too, and
//! its log says so.
//!
//! When it holds the store: from the moment a session joins until the last one leaves. Then it lets the store go
//! before it closes that session's connection, so a program that ends has left the store free, as a program that
//! opened it itself does. The holder itself stays 60 seconds more (`FLO2_CORE_HOLDER_IDLE`, in seconds, says
//! otherwise), so a session started in that time does not start a program again.
//!
//! What a program says first, on one line: how it was started (`Hello`); and what the holder answers, on one line
//! (`Said`). A session's messages then pass as they are. A call from the shell is answered on the one line.

use std::os::unix::fs::{
    DirBuilderExt as _, MetadataExt as _, OpenOptionsExt as _, PermissionsExt as _,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use callpath::session::Counts;
use rmcp::ErrorData;
use rmcp::model::CallToolResult;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};
use tokio::net::UnixStream;
use tokio::sync::{Mutex, Notify, watch};

use crate::below::Below;
use crate::local::{Asking, Local, NotOpened, OwnDesign, call};

/// How long the holder stays after its last session leaves (choice R7).
pub const IDLE: Duration = Duration::from_secs(60);

/// The setting that changes it, in seconds: a test shortens it, so that a holder it starts does not outlive it.
pub const IDLE_SETTING: &str = "FLO2_CORE_HOLDER_IDLE";

/// How long a program waits for a holder to answer, and a holder, a call from the shell or a first write for the
/// store's lock (choice R7).
pub const WAIT: Duration = Duration::from_secs(30);

/// The longest a socket's path may be: macOS's 104 bytes, less the zero that ends it (Linux allows 108).
const LONGEST_SOCKET_PATH: usize = 103;

/// The version of what a program and its holder say to each other.
const PROTOCOL: u32 = 1;

/// How often a call from the shell, or a first write, asks again for a store another process holds.
pub const ASK_AGAIN: Duration = Duration::from_millis(25);

/// How often a program knocks again while it waits for a holder.
const KNOCK_AGAIN: Duration = Duration::from_millis(10);

/// The least time between two holders a program starts, while it waits.
const START_AGAIN: Duration = Duration::from_millis(200);

/// How often a holder looks that its socket and its log are still the files it made.
const LOOK_AGAIN: Duration = Duration::from_secs(1);

/// Where a design's holder is met.
#[derive(Debug, Clone)]
pub struct Meeting {
    /// The store's place, absolute, with every link resolved: what the holder is started on.
    pub place: PathBuf,
    /// The holder's socket.
    pub socket: PathBuf,
    /// The holder's log.
    pub log: PathBuf,
    /// The file a program locks while it opens the design, so that one opens it at a time (`local.rs`, `turn`).
    pub turn: PathBuf,
    /// This account's number.
    account: u32,
}

impl Meeting {
    /// The meeting place of the design at `place`, for the account numbered `account`, with its folder made, or
    /// checked to be this account's alone.
    pub fn for_place(place: &Path, account: u32) -> Result<Self, String> {
        let place = crate::making::store_real_path(place);
        let key = crate::making::place_key(&place);
        let base = match std::env::var_os("XDG_RUNTIME_DIR") {
            Some(dir) if Path::new(&dir).is_absolute() => PathBuf::from(dir),
            _ => std::env::temp_dir(),
        };
        let folder = base.join(format!("flo2-core-{account}"));
        let socket = folder.join(format!("{key}.sock"));
        let log = folder.join(format!("{key}.log"));
        let turn = folder.join(format!("{key}.turn"));
        if socket.as_os_str().len() > LONGEST_SOCKET_PATH {
            return Err(format!(
                "the holder's socket for the design at {} would be {}, which is longer than a socket's path may be \
                 ({LONGEST_SOCKET_PATH} bytes). Set XDG_RUNTIME_DIR, or TMPDIR, to a shorter folder of this \
                 account's own.",
                place.display(),
                socket.display()
            ));
        }
        this_accounts_alone(&folder, account)?;
        Ok(Self {
            place,
            socket,
            log,
            turn,
            account,
        })
    }

    /// The last lines of the log, for a program to say why its holder ended.
    fn last_words(&self) -> String {
        let text = std::fs::read_to_string(&self.log).unwrap_or_default();
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        lines[lines.len().saturating_sub(3)..].join(" | ")
    }
}

/// This account's number, as the system states it for a socket: no other way to ask it needs code this program
/// does not allow itself.
pub async fn this_account() -> Result<u32, String> {
    let asked = || -> std::io::Result<u32> {
        let (one, _other) = UnixStream::pair()?;
        Ok(one.peer_cred()?.uid())
    };
    asked().map_err(|e| format!("this account's number could not be read: {e}"))
}

/// Make the folder with rights for this account alone, or check that the one there is a folder of this account's
/// that no other account can open. Nothing is changed in a folder that is not: the program ends, saying why.
fn this_accounts_alone(folder: &Path, account: u32) -> Result<(), String> {
    match std::fs::DirBuilder::new().mode(0o700).create(folder) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => {
            return Err(format!(
                "the folder {} for the holder's socket could not be made: {e}",
                folder.display()
            ));
        }
    }
    let found = std::fs::symlink_metadata(folder)
        .map_err(|e| format!("the folder {} could not be read: {e}", folder.display()))?;
    let why = if !found.file_type().is_dir() {
        Some("it is not a folder".to_string())
    } else if found.uid() != account {
        Some(format!(
            "it belongs to another account (number {})",
            found.uid()
        ))
    } else if found.mode() & 0o077 != 0 {
        Some(format!(
            "other accounts may open it (its rights are {:o})",
            found.mode() & 0o777
        ))
    } else {
        None
    };
    match why {
        None => Ok(()),
        Some(why) => Err(format!(
            "the holder's socket is kept only in a folder this account alone can open, and {} cannot be used: \
             {why}. Nothing was opened. Remove it, or set XDG_RUNTIME_DIR to a folder of this account's own.",
            folder.display()
        )),
    }
}

/// What the program running now is, as a holder compares it: the size and the time of change of its file. `None`
/// when it cannot be read, which is never taken as the same.
pub fn this_program() -> Option<String> {
    let file = std::env::current_exe().ok()?;
    let found = std::fs::metadata(file).ok()?;
    let changed = found
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?;
    Some(format!("{}:{}", found.len(), changed.as_nanos()))
}

/// How a program came to the holder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    /// A session: its messages pass through until its input ends.
    Session,
    /// One call from the shell, answered on one line.
    Call,
}

/// What a program says first, on one line.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hello {
    /// The version of what the two say.
    pub protocol: u32,
    /// A session, or one call from the shell.
    pub way: Way,
    /// The place as the program was given it: what a reply names.
    pub place: PathBuf,
    /// The program serves for reading only (`--read-only`).
    pub read_only: bool,
    /// The program was started on a place the command line names, to serve a session, so the design is made now if
    /// there is none (choice R2).
    pub make_at_start: bool,
    /// The program's working folder: what a relative path a tool is sent is read against (interface 9, section 2).
    pub working_folder: PathBuf,
    /// What the program is (`this_program`).
    pub program: Option<String>,
    /// The tool, for one call from the shell.
    pub tool: Option<String>,
    /// Its arguments.
    pub args: Option<Map<String, Value>>,
}

impl Hello {
    /// What a program started as `place`, `read_only` and `make_at_start` says, for `way`.
    pub fn new(way: Way, place: &Path, read_only: bool, make_at_start: bool) -> Self {
        Self {
            protocol: PROTOCOL,
            way,
            place: place.to_path_buf(),
            read_only,
            make_at_start: make_at_start && !read_only,
            working_folder: std::env::current_dir().unwrap_or_default(),
            program: this_program(),
            tool: None,
            args: None,
        }
    }
}

/// What the holder answers, on one line.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Said {
    /// The session is joined: its messages pass from here on.
    Joined,
    /// Refused, with why: the program ends, saying it.
    Refused(String),
    /// This holder runs another program than the one that knocked, and had no session: it ends, so that one of the
    /// program's own takes its place.
    Replaced,
    /// This holder is stopping: a program knocks again.
    Stopping,
    /// The reply to one call from the shell.
    Reply(Value),
    /// The call's error, as the protocol would carry it.
    Error(Value),
}

/// What a knock found.
#[derive(Debug)]
enum Knock {
    /// No holder answered.
    NoHolder,
    /// A holder answered.
    Answered(
        Said,
        BufReader<tokio::net::unix::OwnedReadHalf>,
        tokio::net::unix::OwnedWriteHalf,
    ),
}

/// Knock once: connect, check that the holder is this account's, say `hello`, and read the answer.
async fn knock(meeting: &Meeting, hello: &Hello) -> Result<Knock, String> {
    let Ok(stream) = UnixStream::connect(&meeting.socket).await else {
        return Ok(Knock::NoHolder);
    };
    match stream.peer_cred() {
        Ok(peer) if peer.uid() == meeting.account => {}
        Ok(peer) => {
            return Err(format!(
                "the socket {} is served by another account (number {}), so nothing was sent to it",
                meeting.socket.display(),
                peer.uid()
            ));
        }
        Err(_) => return Ok(Knock::NoHolder),
    }
    let (read, mut write) = stream.into_split();
    let mut line = serde_json::to_string(hello).map_err(|e| e.to_string())?;
    line.push('\n');
    if write.write_all(line.as_bytes()).await.is_err() {
        return Ok(Knock::NoHolder);
    }
    let mut read = BufReader::new(read);
    let mut answer = String::new();
    // A holder that waits for the store's lock answers within its own wait.
    match tokio::time::timeout(WAIT + WAIT, read.read_line(&mut answer)).await {
        Ok(Ok(n)) if n > 0 => {}
        _ => return Ok(Knock::NoHolder),
    }
    match serde_json::from_str::<Said>(&answer) {
        Ok(said) => Ok(Knock::Answered(said, read, write)),
        Err(e) => Err(format!(
            "the holder on {} answered what this program cannot read ({e}); its log is {}",
            meeting.socket.display(),
            meeting.log.display()
        )),
    }
}

/// Start a holder for the meeting's design, detached: its own process group, no input or output, what it says in its
/// log, and the root folder as its working folder, so it keeps no folder of the person's in use.
fn start_a_holder(meeting: &Meeting) -> Result<std::process::Child, String> {
    use std::os::unix::process::CommandExt as _;
    let program = std::env::current_exe()
        .map_err(|e| format!("the running program's file could not be found: {e}"))?;
    let log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(&meeting.log)
        .map_err(|e| {
            format!(
                "the holder's log {} could not be opened: {e}",
                meeting.log.display()
            )
        })?;
    std::process::Command::new(program)
        .arg("--graph-path")
        .arg(&meeting.place)
        .arg("--hold")
        .current_dir("/")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(log)
        .process_group(0)
        .spawn()
        .map_err(|e| format!("a holder could not be started: {e}"))
}

/// A session joined to the holder: what it reads from, and writes to.
#[derive(Debug)]
pub struct Joined {
    /// From the holder.
    pub from: BufReader<tokio::net::unix::OwnedReadHalf>,
    /// To the holder.
    pub to: tokio::net::unix::OwnedWriteHalf,
    /// Where it was met, for what a program says when the holder ends first.
    pub meeting: Meeting,
}

/// Join a session to the holder of the design at `place`, starting one when none answers, and waiting up to 30
/// seconds for one to (choice R7).
pub async fn join(place: &Path, hello: &Hello) -> Result<Joined, String> {
    let meeting = Meeting::for_place(place, this_account().await?)?;
    let deadline = Instant::now() + WAIT;
    let mut started: Option<(std::process::Child, Instant)> = None;
    loop {
        match knock(&meeting, hello).await? {
            Knock::Answered(Said::Joined, from, to) => return Ok(Joined { from, to, meeting }),
            Knock::Answered(Said::Refused(words), ..) => return Err(words),
            Knock::Answered(Said::Reply(_) | Said::Error(_), ..) => {
                return Err("the holder answered a session as a call".to_string());
            }
            Knock::Answered(Said::Replaced | Said::Stopping, ..) | Knock::NoHolder => {}
        }
        // A holder of ours that ended: with 0, another took the lock first, and that one is waited for; otherwise it
        // could not start, and its log says why.
        if let Some((child, _)) = started.as_mut()
            && let Ok(Some(status)) = child.try_wait()
            && !status.success()
        {
            return Err(format!(
                "the holder of the design at {} did not start ({status}): {}. Its socket would be {}; its log is {}.",
                hello.place.display(),
                meeting.last_words(),
                meeting.socket.display(),
                meeting.log.display()
            ));
        }
        let running = started
            .as_mut()
            .is_some_and(|(child, _)| matches!(child.try_wait(), Ok(None)));
        let may_start = started
            .as_ref()
            .is_none_or(|(_, at)| at.elapsed() >= START_AGAIN);
        if !running && may_start {
            started = Some((start_a_holder(&meeting)?, Instant::now()));
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "no holder of the design at {} answered within {} seconds on its socket {}. Its log is {}.",
                hello.place.display(),
                WAIT.as_secs(),
                meeting.socket.display(),
                meeting.log.display()
            ));
        }
        tokio::time::sleep(KNOCK_AGAIN).await;
    }
}

/// What one call from the shell found.
#[derive(Debug)]
pub enum OneCall {
    /// No holder holds the design: the shell opens it itself, taking its turn by this file.
    NoHolder(PathBuf),
    /// The holder answered the call.
    Answered(Result<CallToolResult, ErrorData>),
    /// Refused before the call ran, with why.
    Refused(String),
}

/// One call from the shell through the holder of the design at `place`, when one is running. None is started: a
/// call from the shell opens the design itself when no holder holds it, as reflow2's does.
pub fn one_call(place: &Path, tool: &str, args: &Map<String, Value>, read_only: bool) -> OneCall {
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(e) => return OneCall::Refused(format!("the runtime could not start: {e}")),
    };
    let mut hello = Hello::new(Way::Call, place, read_only, false);
    hello.tool = Some(tool.to_string());
    hello.args = Some(args.clone());
    runtime.block_on(async {
        let account = match this_account().await {
            Ok(account) => account,
            Err(words) => return OneCall::Refused(words),
        };
        let meeting = match Meeting::for_place(place, account) {
            Ok(meeting) => meeting,
            Err(words) => return OneCall::Refused(words),
        };
        let deadline = Instant::now() + WAIT;
        loop {
            let said = match knock(&meeting, &hello).await {
                Ok(Knock::NoHolder) => return OneCall::NoHolder(meeting.turn),
                Ok(Knock::Answered(said, from, _to)) => {
                    left(&meeting, from).await;
                    said
                }
                Err(words) => return OneCall::Refused(words),
            };
            return match said {
                Said::Reply(reply) => match serde_json::from_value(reply) {
                    Ok(result) => OneCall::Answered(Ok(result)),
                    Err(e) => {
                        OneCall::Refused(format!("the holder's reply could not be read: {e}"))
                    }
                },
                Said::Error(error) => match serde_json::from_value(error) {
                    Ok(error) => OneCall::Answered(Err(error)),
                    Err(e) => {
                        OneCall::Refused(format!("the holder's error could not be read: {e}"))
                    }
                },
                Said::Refused(words) => OneCall::Refused(words),
                // A holder that had no session and ran another program lets the store go and ends: the shell then
                // opens the design itself.
                Said::Replaced => OneCall::NoHolder(meeting.turn),
                // A holder that is stopping may still have the store open: knock again until it is gone.
                Said::Stopping if Instant::now() < deadline => {
                    tokio::time::sleep(KNOCK_AGAIN).await;
                    continue;
                }
                Said::Stopping | Said::Joined => OneCall::Refused(format!(
                    "the holder on {} did not take the call; its log is {}",
                    meeting.socket.display(),
                    meeting.log.display()
                )),
            };
        }
    })
}

/// Wait until the holder has closed the connection a call was answered on, for up to 30 seconds. It closes it once the
/// call has left, and so, when that was the last session, once the store is free: a call from the shell ends with the
/// store free, as a session's program does. A holder that takes longer is named in the error output, and the call's
/// answer stands.
async fn left<R: tokio::io::AsyncRead + Unpin>(meeting: &Meeting, mut from: R) {
    let mut nowhere = tokio::io::sink();
    let closed = tokio::io::copy(&mut from, &mut nowhere);
    if tokio::time::timeout(WAIT, closed).await.is_err() {
        eprintln!(
            "flo2-core: the call was answered, and the holder of the design at {} has not let it go after {} \
             seconds, so the design may still be open. Its log is {}.",
            meeting.place.display(),
            WAIT.as_secs(),
            meeting.log.display()
        );
    }
}

/// What a line of the log starts with: the time, in seconds since 1970.
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// The log a holder writes to, once it holds the design: the file it locked, or the one it made again in its place.
/// Before, and in a program, lines go to the error stream, which for a holder a program started is the log.
static LOG: std::sync::Mutex<Option<std::fs::File>> = std::sync::Mutex::new(None);

/// Say a line in the log.
fn say(words: &str) {
    use std::io::Write as _;
    let line = format!("[{}] {words}", now());
    let mut log = LOG
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    match log.as_mut() {
        Some(file) => {
            let _ = writeln!(file, "{line}");
        }
        None => eprintln!("{line}"),
    }
}

/// What a file is on disk: its device and its number there. `None` when nothing is at the path.
fn identity(path: &Path) -> Option<(u64, u64)> {
    std::fs::symlink_metadata(path)
        .ok()
        .map(|found| (found.dev(), found.ino()))
}

/// Another holder of the design at `place` that this account runs, by its process number: read from the system's
/// list of processes where it has one (`/proc`), and `None` where it has not. A holder that took the lock on a log
/// made again while an earlier holder still ran finds that one here, and leaves the design to it.
fn another_holder(place: &Path, account: u32) -> Option<u32> {
    use std::os::unix::ffi::OsStrExt as _;
    let wanted = place.as_os_str();
    let me = std::process::id();
    std::fs::read_dir("/proc")
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|entry| {
            entry
                .file_name()
                .to_str()?
                .parse::<u32>()
                .ok()
                .map(|pid| (pid, entry.path()))
        })
        .filter(|(pid, at)| {
            *pid != me && std::fs::metadata(at).is_ok_and(|found| found.uid() == account)
        })
        .find(|(_, at)| {
            let Ok(raw) = std::fs::read(at.join("cmdline")) else {
                return false;
            };
            let args: Vec<&[u8]> = raw.split(|b| *b == 0).collect();
            args.iter().any(|a| *a == b"--hold")
                && args
                    .windows(2)
                    .any(|pair| pair[0] == b"--graph-path" && pair[1] == wanted.as_bytes())
        })
        .map(|(pid, _)| pid)
}

/// What a holder keeps at its meeting place, each with what it is on disk: its log, locked; its socket; and its
/// folder, under a shared lock.
#[derive(Debug)]
struct Kept {
    log: std::fs::File,
    log_is: Option<(u64, u64)>,
    listener: tokio::net::UnixListener,
    socket_is: Option<(u64, u64)>,
    folder: Option<std::fs::File>,
    folder_is: Option<(u64, u64)>,
    /// How many looks in a row found the log made again locked by another process.
    refused: u32,
}

/// Whether a holder still holds its design, once it has looked after what it keeps.
#[derive(Debug, PartialEq, Eq)]
enum Still {
    Holds,
    /// Another holder took the lock on the log made again, before this one did: this one takes no new session.
    LeftToAnother,
}

/// A shared lock on the holder's folder, which a cleaner of the temporary folder that honours such locks passes by.
/// `None` when the folder cannot be opened or locked: the holder looks after its files all the same.
fn lock_the_folder(folder: &Path) -> Option<std::fs::File> {
    let opened = std::fs::File::open(folder).ok()?;
    opened.try_lock_shared().ok()?;
    Some(opened)
}

/// Bind the holder's socket, for this account alone.
fn bind(socket: &Path) -> Result<tokio::net::UnixListener, String> {
    let listener = tokio::net::UnixListener::bind(socket)
        .map_err(|e| format!("the socket {} could not be made: {e}", socket.display()))?;
    std::fs::set_permissions(socket, std::fs::Permissions::from_mode(0o600)).map_err(|e| {
        format!(
            "the socket {}'s rights could not be set: {e}",
            socket.display()
        )
    })?;
    Ok(listener)
}

/// How long this holder stays after its last session leaves: the setting, or 60 seconds.
fn idle_time() -> Duration {
    match std::env::var(IDLE_SETTING) {
        Err(_) => IDLE,
        Ok(text) => match text.trim().parse::<f64>() {
            Ok(seconds) if seconds.is_finite() && seconds >= 0.0 => {
                Duration::from_secs_f64(seconds)
            }
            _ => {
                say(&format!(
                    "{IDLE_SETTING} is {text:?}, not a number of seconds; the holder stays {} seconds",
                    IDLE.as_secs()
                ));
                IDLE
            }
        },
    }
}

/// The holder's count of its sessions.
#[derive(Debug)]
struct State {
    /// Connections taken and not yet gone: a connection counts from the moment it is taken.
    sessions: usize,
    /// When the last one left.
    last_left: Instant,
    /// No new session is taken.
    stopping: bool,
}

/// The holder of one design.
#[derive(Debug)]
struct Holder<B: Below> {
    own: Arc<OwnDesign<B>>,
    meeting: Meeting,
    /// What this program is (`this_program`), as it was when the holder started.
    this_program: Option<String>,
    idle: Duration,
    state: Mutex<State>,
    /// A session came or went, or a stop was asked.
    changed: Notify,
    /// Raised when the holder stops on a signal: every session is ended.
    stop: watch::Sender<bool>,
}

/// Hold the design at `place` for this account's sessions until 60 seconds after the last one leaves, or a stop
/// signal (choice R6). A holder that finds another holding the design ends at once, with 0.
pub async fn hold<B: Below>(below: B, place: PathBuf) -> Result<(), String> {
    let account = this_account().await?;
    let meeting = Meeting::for_place(&place, account)?;
    let log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(&meeting.log)
        .map_err(|e| format!("the log {} could not be opened: {e}", meeting.log.display()))?;
    match log.try_lock() {
        Ok(()) => {}
        Err(std::fs::TryLockError::WouldBlock) => {
            say(&format!(
                "another holder holds the design at {}; this one ends (pid {})",
                meeting.place.display(),
                std::process::id()
            ));
            return Ok(());
        }
        Err(std::fs::TryLockError::Error(e)) => {
            return Err(format!(
                "the log {} could not be locked: {e}",
                meeting.log.display()
            ));
        }
    }
    // A log made again while an earlier holder still runs: that one holds the design, and makes its socket again.
    if let Some(pid) = another_holder(&meeting.place, account) {
        say(&format!(
            "the holder with process number {pid} holds the design at {}; this one ends (pid {})",
            meeting.place.display(),
            std::process::id()
        ));
        return Ok(());
    }
    // The log holds this holder's lines: what an earlier one said is gone.
    let _ = log.set_len(0);
    if let Ok(file) = log.try_clone() {
        *LOG.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(file);
    }
    // A socket left by a holder that did not stop cleanly: no holder runs, since this one holds the lock.
    match std::fs::remove_file(&meeting.socket) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => {
            return Err(format!(
                "the socket {} left by an earlier holder could not be removed: {e}",
                meeting.socket.display()
            ));
        }
    }
    let listener = bind(&meeting.socket)?;
    let mut kept = Kept {
        log_is: identity(&meeting.log),
        log,
        socket_is: identity(&meeting.socket),
        listener,
        folder: meeting.socket.parent().and_then(lock_the_folder),
        folder_is: meeting.socket.parent().and_then(identity),
        refused: 0,
    };
    let idle = idle_time();
    say(&format!(
        "flo2-core {} holds the design at {} for this account's sessions, on {} (pid {}); it stops {} seconds after \
         its last session leaves",
        callpath::VERSION,
        meeting.place.display(),
        meeting.socket.display(),
        std::process::id(),
        idle.as_secs_f64()
    ));
    let holder = Arc::new(Holder {
        own: Arc::new(
            OwnDesign::waiting(
                below,
                meeting.place.clone(),
                crate::local::Making::AtFirstWrite,
                false,
            )
            .in_turn(meeting.turn.clone()),
        ),
        meeting,
        this_program: this_program(),
        idle,
        state: Mutex::new(State {
            sessions: 0,
            last_left: Instant::now(),
            stopping: false,
        }),
        changed: Notify::new(),
        stop: watch::channel(false).0,
    });
    let ended = holder.take_sessions(&mut kept).await;
    let signalled = ended == Ended::Signal;
    // No new session is taken. The socket is removed if it is still this holder's own.
    drop(kept.listener);
    if ended != Ended::LeftToAnother && identity(&holder.meeting.socket) == kept.socket_is {
        let _ = std::fs::remove_file(&holder.meeting.socket);
    }
    if signalled {
        holder.stop.send_replace(true);
    }
    // Every session gone, the store let go. On a signal, a call running is let finish for up to 5 seconds.
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        let sessions = holder.state.lock().await.sessions;
        if sessions == 0 || (signalled && Instant::now() >= until) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    holder.let_go(signalled.then_some(until)).await;
    say("the holder stopped");
    LOG.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take();
    drop(kept.log);
    drop(kept.folder);
    Ok(())
}

/// Why a holder took no more sessions.
#[derive(Debug, PartialEq, Eq)]
enum Ended {
    Idle,
    Signal,
    LeftToAnother,
}

impl<B: Below> Holder<B> {
    /// Take each connection, until the holder has had no session for its idle time, a stop signal comes, or another
    /// holder took the design's log while this one's was gone.
    async fn take_sessions(self: &Arc<Self>, kept: &mut Kept) -> Ended {
        let signal = crate::stopping::signal();
        tokio::pin!(signal);
        loop {
            if self.look_after(kept) == Still::LeftToAnother {
                self.state.lock().await.stopping = true;
                return Ended::LeftToAnother;
            }
            let ends_at = {
                let state = self.state.lock().await;
                if state.stopping {
                    return Ended::Idle;
                }
                (state.sessions == 0).then_some(state.last_left + self.idle)
            };
            let idle = async {
                match ends_at {
                    Some(at) => tokio::time::sleep_until(at.into()).await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                taken = kept.listener.accept() => match taken {
                    Ok((stream, _)) => {
                        // Counted at once, so the holder never stops between taking a connection and joining it.
                        self.state.lock().await.sessions += 1;
                        let holder = Arc::clone(self);
                        tokio::spawn(async move { holder.serve(stream).await });
                    }
                    Err(e) => {
                        say(&format!("a connection could not be taken: {e}"));
                        tokio::time::sleep(Duration::from_millis(100)).await;
                    }
                },
                () = idle => {
                    let mut state = self.state.lock().await;
                    if state.sessions == 0 && state.last_left.elapsed() >= self.idle {
                        state.stopping = true;
                        say(&format!("no session for {} seconds", self.idle.as_secs_f64()));
                        return Ended::Idle;
                    }
                }
                () = self.changed.notified() => {}
                () = tokio::time::sleep(LOOK_AGAIN) => {}
                () = &mut signal => {
                    self.state.lock().await.stopping = true;
                    say("a stop signal came");
                    return Ended::Signal;
                }
            }
        }
    }

    /// Look that the holder's log and socket are still the files it made, and make again one that was removed or
    /// replaced: in its folder, made again with the same checks if it went too. A log is taken again only with its
    /// lock; a holder that finds another holding the lock on the log made again leaves the design to that one.
    fn look_after(&self, kept: &mut Kept) -> Still {
        let log_is = identity(&self.meeting.log);
        let socket_is = identity(&self.meeting.socket);
        if log_is.is_some()
            && log_is == kept.log_is
            && socket_is.is_some()
            && socket_is == kept.socket_is
        {
            return Still::Holds;
        }
        let Some(folder) = self.meeting.socket.parent() else {
            return Still::Holds;
        };
        if let Err(why) = this_accounts_alone(folder, self.meeting.account) {
            say(&format!(
                "the holder's files are gone and cannot be made again: {why}"
            ));
            return Still::Holds;
        }
        if identity(folder) != kept.folder_is {
            kept.folder = lock_the_folder(folder);
            kept.folder_is = identity(folder);
        }
        if log_is.is_none() || log_is != kept.log_is {
            let opened = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .mode(0o600)
                .open(&self.meeting.log);
            match opened.map(|file| (file.try_lock(), file)) {
                Ok((Ok(()), file)) => {
                    kept.refused = 0;
                    if let Ok(writes) = file.try_clone() {
                        *LOG.lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(writes);
                    }
                    kept.log_is = identity(&self.meeting.log);
                    kept.log = file;
                    say(&format!(
                        "this holder's log at {} was removed or replaced; it was made again (pid {})",
                        self.meeting.log.display(),
                        std::process::id()
                    ));
                }
                Ok((Err(std::fs::TryLockError::WouldBlock), _)) => {
                    // A holder a program started in this moment holds it until it finds this one running, and ends;
                    // so the lock is asked again on the next looks, and the socket is left as it is meanwhile.
                    kept.refused += 1;
                    if kept.refused < 3 {
                        return Still::Holds;
                    }
                    say(&format!(
                        "another holder took the lock on the log made again at {}; this holder takes no new session, \
                         and ends when its sessions have left",
                        self.meeting.log.display()
                    ));
                    return Still::LeftToAnother;
                }
                Ok((Err(std::fs::TryLockError::Error(e)), _)) | Err(e) => {
                    say(&format!(
                        "the log {} could not be made again: {e}",
                        self.meeting.log.display()
                    ));
                }
            }
        }
        if socket_is.is_none() || socket_is != kept.socket_is {
            // This holder holds the lock, so whatever is at the socket's path is not another holder's.
            let _ = std::fs::remove_file(&self.meeting.socket);
            match bind(&self.meeting.socket) {
                Ok(listener) => {
                    kept.listener = listener;
                    kept.socket_is = identity(&self.meeting.socket);
                    say(&format!(
                        "this holder's socket at {} was removed or replaced; it was made again",
                        self.meeting.socket.display()
                    ));
                }
                Err(why) => say(&why),
            }
        }
        Still::Holds
    }

    /// Serve one connection: this account's only; a session, or one call.
    async fn serve(self: Arc<Self>, stream: UnixStream) {
        match stream.peer_cred() {
            Ok(peer) if peer.uid() == self.meeting.account => {}
            Ok(peer) => {
                say(&format!(
                    "a connection from another account (number {}) was refused",
                    peer.uid()
                ));
                return self.leave().await;
            }
            Err(e) => {
                say(&format!(
                    "a connection whose account could not be read was refused: {e}"
                ));
                return self.leave().await;
            }
        }
        // A second handle on the connection, so the program sees it close only once the session has left, and with
        // it, for the last, the store.
        let (stream, keeper) = match stream.into_std().and_then(|s| Ok((s.try_clone()?, s))) {
            Ok((one, keeper)) => match UnixStream::from_std(one) {
                Ok(stream) => (stream, keeper),
                Err(e) => {
                    say(&format!("a connection could not be served: {e}"));
                    return self.leave().await;
                }
            },
            Err(e) => {
                say(&format!("a connection could not be served: {e}"));
                return self.leave().await;
            }
        };
        let (read, mut write) = tokio::io::split(stream);
        let mut read = BufReader::new(read);
        let mut line = String::new();
        let hello = match tokio::time::timeout(WAIT, read.read_line(&mut line)).await {
            Ok(Ok(n)) if n > 0 => serde_json::from_str::<Hello>(&line).ok(),
            _ => None,
        };
        let Some(hello) = hello.filter(|h| h.protocol == PROTOCOL) else {
            let _ = answer(
                &mut write,
                &Said::Refused(format!(
                    "this holder speaks version {PROTOCOL} of what a program says to it, and was sent something \
                     else; start the session with the same flo2-core as the holder"
                )),
            )
            .await;
            return self.leave().await;
        };
        let stale = match self.join(&hello).await {
            Ok(stale) => stale,
            Err(said) => {
                let _ = answer(&mut write, &said).await;
                return self.leave().await;
            }
        };
        match hello.way {
            Way::Call => {
                let said = self.one_call(hello, stale).await;
                let _ = answer(&mut write, &said).await;
            }
            Way::Session => {
                if answer(&mut write, &Said::Joined).await.is_ok() {
                    self.session(hello, stale, read, write).await;
                }
            }
        }
        self.leave().await;
        drop(keeper);
    }

    /// Join a connection: the store opened if it is not (made, for a program started on a place the command line
    /// names), waiting up to 30 seconds for another process to let it go. `true` when the program that knocked is
    /// another than this holder's, and the holder has other sessions, so it goes on serving them and this one too.
    async fn join(&self, hello: &Hello) -> Result<bool, Said> {
        let mut state = self.state.lock().await;
        if state.stopping {
            return Err(Said::Stopping);
        }
        let another = matches!((&self.this_program, &hello.program), (Some(ours), Some(theirs)) if ours != theirs);
        if another && state.sessions == 1 && !self.own.is_open() {
            state.stopping = true;
            self.changed.notify_one();
            say(&format!(
                "a program other than this holder's knocked ({}, this holder {}), with no session here: this holder \
                 ends, so that one of that program's own takes its place",
                hello.program.as_deref().unwrap_or("unknown"),
                self.this_program.as_deref().unwrap_or("unknown")
            ));
            return Err(Said::Replaced);
        }
        let make = hello.make_at_start;
        let until = Instant::now() + WAIT;
        loop {
            let own = Arc::clone(&self.own);
            match tokio::task::spawn_blocking(move || own.open_now(make)).await {
                Ok(Ok(())) => return Ok(another),
                Ok(Err(NotOpened::Held(_))) if Instant::now() < until => {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
                Ok(Err(NotOpened::Held(words) | NotOpened::Failed(words))) => {
                    return Err(Said::Refused(words));
                }
                Err(e) => return Err(Said::Refused(format!("opening the design stopped: {e}"))),
            }
        }
    }

    /// A connection gone: when it was the last, the store is let go, before its connection closes.
    async fn leave(&self) {
        let last = {
            let mut state = self.state.lock().await;
            state.sessions = state.sessions.saturating_sub(1);
            if state.sessions == 0 {
                state.last_left = Instant::now();
            }
            state.sessions == 0
        };
        self.changed.notify_one();
        if last {
            self.let_go(None).await;
            // The idle time counts from when the store was let go: closing it takes a moment, and the program sees its
            // connection close only after that.
            let mut state = self.state.lock().await;
            if state.sessions == 0 {
                state.last_left = Instant::now();
            }
            drop(state);
            self.changed.notify_one();
        }
    }

    /// Close the store once no call holds it, unless a session joins first; with `until`, a call still running then
    /// keeps it, and the program's end closes it.
    async fn let_go(&self, until: Option<Instant>) {
        loop {
            let state = self.state.lock().await;
            if state.sessions > 0 && until.is_none() {
                return;
            }
            let own = Arc::clone(&self.own);
            match tokio::task::spawn_blocking(move || own.try_close()).await {
                Ok(crate::local::Closing::Closed | crate::local::Closing::NothingOpen) => return,
                Ok(crate::local::Closing::Busy) => {}
                Ok(crate::local::Closing::Failed(why)) => {
                    say(&format!("the design was not closed cleanly: {why}"));
                    return;
                }
                Err(e) => {
                    say(&format!("closing the design stopped: {e}"));
                    return;
                }
            }
            drop(state);
            if until.is_some_and(|at| Instant::now() >= at) {
                say("a call was still running when the holder stopped");
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    /// One call from the shell, as the shell runs it itself: a session of one call (interface 9, section 7).
    async fn one_call(&self, hello: Hello, stale: bool) -> Said {
        let (Some(tool), Some(args)) = (hello.tool, hello.args) else {
            return Said::Refused("a call came with no tool".to_string());
        };
        let mut connection = crate::session::own_machine(hello.read_only, true);
        connection.working_folder = Some(hello.working_folder);
        connection.serves_many = true;
        if stale {
            connection.program_stale = Some(true);
        }
        let own = Arc::clone(&self.own);
        let place = hello.place;
        let answered = tokio::task::spawn_blocking(move || {
            let facts = crate::session::facts_on_own_machine(None);
            let counts = Counts::default();
            let asking = Asking {
                place: &place,
                connection: &connection,
                facts: &facts,
                counts: &counts,
            };
            call(&own, &tool, Some(args), &asking)
        })
        .await;
        let as_value = |v: Result<Value, serde_json::Error>| {
            v.unwrap_or_else(|e| Value::String(e.to_string()))
        };
        match answered {
            Ok(Ok(result)) => Said::Reply(as_value(serde_json::to_value(result))),
            Ok(Err(error)) => Said::Error(as_value(serde_json::to_value(error))),
            Err(e) => Said::Refused(format!("the call stopped before it answered: {e}")),
        }
    }

    /// A session: its messages served until its input ends, or the holder stops.
    async fn session<R, W>(&self, hello: Hello, stale: bool, read: R, write: W)
    where
        R: tokio::io::AsyncRead + Send + Unpin + 'static,
        W: tokio::io::AsyncWrite + Send + Unpin + 'static,
    {
        use rmcp::ServiceExt as _;
        let local = Local::through_the_holder(
            Arc::clone(&self.own),
            hello.place,
            hello.read_only,
            hello.working_folder,
            stale,
        );
        let transport = rmcp::transport::async_rw::AsyncRwTransport::new_server(read, write)
            .with_max_line_length(usize::MAX);
        let running = match local.serve(transport).await {
            Ok(running) => running,
            Err(e) => {
                say(&format!("a session did not open: {e}"));
                return;
            }
        };
        let token = running.cancellation_token();
        let mut stop = self.stop.subscribe();
        let ending = tokio::spawn(async move {
            if stop.wait_for(|stop| *stop).await.is_ok() {
                token.cancel();
            }
        });
        let _ = running.waiting().await;
        ending.abort();
    }
}

/// Say `said` on one line.
async fn answer<W: tokio::io::AsyncWrite + Unpin>(
    write: &mut W,
    said: &Said,
) -> std::io::Result<()> {
    let mut line = serde_json::to_string(said).map_err(std::io::Error::other)?;
    line.push('\n');
    write.write_all(line.as_bytes()).await?;
    write.flush().await
}
