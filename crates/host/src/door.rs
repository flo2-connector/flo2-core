//! The door (detailed design 13, file `door.rs`): hosted, the program listens over HTTP, passes each request through
//! the layers of interface 12, section 5, in order, and hands it to the protocol service, rmcp's streamable HTTP
//! service, one service and one table of sessions for the whole program (choice R3).
//!
//! Build 7 of 8, step 1, built the listener and the service; step 2 the folder of designs; step 3 the layers, each
//! with reflow2 0.105.0's status and words, `flo2-core` where reflow2 names itself:
//!
//! 1. **the probes**, `GET` or `HEAD` at `/healthz` and `/readyz`, answered first, whatever else is wrong
//!    (`probes.rs`, reflow2's `readiness.rs`);
//! 2. **the host gate**: a host name not listed is answered 403, naming the host, the hosts allowed and the flag
//!    that would admit it; a request naming no host, or one that is not a host name, 400 (reflow2's `host_gate.rs`,
//!    its rule kept in meaning). rmcp's own check is off, as reflow2 has it, so the gate is the one owner of the
//!    rule;
//! 3. **the size**: a request whose stated length is over `--http-max-request-bytes` is refused at once, and one
//!    whose body grows past it as it is read is refused at the limit, both 413 in reflow2's words
//!    (`request_size.rs`). It is read before any design is found or opened, where reflow2 checks it inside each
//!    design's protocol service, after the design is open (detailed design 13, section 3);
//! 4. **the address**: `/g/<id>/`, `/g/<id>` or a path below it names the design `<id>`, which is looked for in the
//!    folder by its identity file only when it keeps the gateway's rule, 1 to 128 letters, digits, `-` or `_`
//!    (`folder.rs`); any other path is answered 404, saying how a design is addressed and listing no design
//!    (interface 12, decided on 2026-12-02), and an id the folder does not hold 404, in reflow2's words;
//! 5. **room for a call**: at most `--calls-at-once` requests are answered at once. One past it waits up to 5
//!    seconds for room, then is answered 503 with `Retry-After: 5`, in the words of reflow2's busy answer (choice
//!    R5; reflow2 has no such limit). A call keeps its room until its reply has been handed back, as it keeps its
//!    design;
//! 6. **the open and the hold** (`designs.rs`, step 2): the design opened once, held for the request, its hold
//!    carried in the request's extensions, where rmcp hands each message the HTTP request it came in, so a call
//!    keeps it until `callpath` has handed back its reply (choice R4).
//!
//! **An answer given before the request's body was read** says that the connection closes, and its connection is closed
//! as `read_the_rest` closes one, so that the answer reaches a client that is still sending.
//!
//! Then rmcp answers, with `callpath` behind it. Since step 4, each call's facts are read from its metadata as
//! interface 12 says, with the caller the trusted gateway names (`session.rs`, `facts_hosted`), and its finder is
//! narrowed to the designs the gateway listed on it; nothing of either is kept after the call. A call's time,
//! `--call-time`, 300 seconds unless set, runs from when its request reached the door, and at its end the call's
//! stop signal is raised, as a client's cancellation raises it (choice R5).
//!
//! **The stop** (choice R6, build 7 of 8, step 8; `stopping.rs`, reflow2's `drain.rs`): at the first stop signal the
//! listener is let go, so no new connection is taken; each connection finishes the exchange it is in; the requests
//! in progress are let finish for up to `--shutdown-grace`; then every session and stream ends, which raises the
//! stop signal of each call still running; every design is closed within 2 seconds, and a request that reaches the
//! door after that is answered 503, "this server is stopping"; and what was done is said. A second signal ends the
//! program at once with 1.
//!
//! **SIGUSR1** copies every design while the program goes on serving (build 8 of 8, step 5; `backup.rs`, reflow2's
//! `checkpoint.rs`), or is logged when `--checkpoint-dir` names no place for the copies. It ends the program no
//! longer. A stop ends a copy under way, and leaves it under a name that says it is not whole.
//!
//! **A session belongs to the design address it was opened at** (settled on 2026-12-21): the table of sessions is
//! wrapped so that a session id sent to another address is not known there, and rmcp answers it 404 in its own words,
//! as reflow2, which keeps a table of sessions for each design, answers it. Closing a design still
//! ends no session (choice R3).

use std::collections::{HashMap, HashSet};
use std::convert::Infallible;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use bytes::{BufMut as _, Bytes, BytesMut};
use callpath::Stage;
use callpath::session::{Connection, Counts, Increments};
use futures_core::Stream;
use http::{HeaderMap, HeaderValue, Method, Request, Response, StatusCode, Uri};
use http_body_util::{BodyExt as _, Full, combinators::BoxBody};
use rmcp::ErrorData;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, ClientJsonRpcMessage, InitializeRequestParams,
    InitializeResult, ListToolsResult, PaginatedRequestParams, ServerJsonRpcMessage,
};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::session::{ServerSseMessage, SessionId};
use rmcp::transport::streamable_http_server::{
    RestoreOutcome, SessionManager, StreamableHttpServerConfig, StreamableHttpService,
};
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use crate::backup::{Asked, Backup};
use crate::below::{Below, Design as _};
use crate::command::DEFAULT_MAX_REQUEST_BYTES;
use crate::designs::{Designs, Hold, Refusal, Settings};
use crate::session::{CallerRule, Finder};
use crate::stopping::{CLOSE_BOUND, Closed, Report, Signals, Work};

/// The host names a request may always be sent to: the loopback names, which rmcp and reflow2 allow by default.
const LOOPBACK: [&str; 3] = ["localhost", "127.0.0.1", "::1"];

/// What every answer of the door and of rmcp is.
pub(crate) type Answer = Response<BoxBody<Bytes, Infallible>>;

/// What a hosted program was started with.
#[derive(Debug)]
pub struct Hosted<'a> {
    /// The folder of designs (`--registry-root`).
    pub root: &'a Path,
    /// The address to listen on, as the command line gave it (`--http`).
    pub http: &'a str,
    /// The host names a request may be sent to beside the loopback names (`--http-allow-host`).
    pub allow_hosts: &'a [String],
    /// How the caller is established.
    pub caller: CallerRule,
    /// The largest request (`--http-max-request-bytes`).
    pub max_request_bytes: usize,
    /// Every design served for reading only (`--read-only`).
    pub read_only: bool,
    /// The designs open at once (`--registry-max-open`).
    pub max_open: usize,
    /// How long an unused design stays open (`--registry-idle`); zero is never closed for it.
    pub idle: Duration,
    /// The requests answered at once (`--calls-at-once`).
    pub calls_at_once: usize,
    /// How long one call may run (`--call-time`).
    pub call_time: Duration,
    /// How long an answer is kept once it has been sent (`--replies-kept`).
    pub replies_kept: Duration,
    /// How long a stop lets requests finish (`--shutdown-grace`).
    pub grace: Duration,
    /// Where SIGUSR1 puts a copy of every design (`--checkpoint-dir`).
    pub checkpoint_dir: Option<&'a Path>,
}

/// The listener on `http`, bound exactly as given, as reflow2 binds it; a failure in reflow2's shape, the address
/// and then what the system said (`main.rs`, `serve_http`, through `anyhow`'s report). So a port alone, which names
/// no host, is refused, as in reflow2: loopback is listened on when the operator names it.
pub async fn bind(http: &str) -> Result<tokio::net::TcpListener, String> {
    tokio::net::TcpListener::bind(http)
        .await
        .map_err(|e| format!("could not bind {http}\n\nCaused by:\n    {e}"))
}

/// Have what is written on a connection sent as it is written. An answer is written in two parts, the head with the
/// stream's first event and then the event that holds the reply, and unless told otherwise the system keeps a second
/// small part back until the client has acknowledged the first, which a client puts off for up to 40 milliseconds. On
/// a connection used again, as the gateway uses its own, answers that take 1 to 3 milliseconds then took 41
/// (docs/checks.md, section 5). A connection that cannot be told is served all the same.
fn sent_at_once(stream: &tokio::net::TcpStream) {
    let _ = stream.set_nodelay(true);
}

/// Carried by an answer given while some of its request's body was still unread, for the task of its connection.
#[derive(Debug, Clone, Copy)]
struct BodyLeft;

/// How long the rest of a request already answered is read and dropped, in all and with nothing arriving: nginx's
/// two times for the same (`lingering_time`, `lingering_timeout`).
const REST_FOR: Duration = Duration::from_secs(30);
const REST_SILENT_FOR: Duration = Duration::from_secs(5);

/// End a connection whose last request was answered before its body was read: this side closed, so a client that
/// reads to the end has its answer whole, and then what the client still sends read and dropped until it closes too,
/// sends nothing for `silent`, or `most` has passed. Closed with bytes unread, a connection is reset by the system,
/// and a client that sends its request whole before it reads met the reset and lost the answer: 149 of 160 requests
/// of 2 and 8 MiB sent by Node's fetch, and none of 160 with the rest read (detailed design 13, section 3).
async fn read_the_rest<S>(mut stream: S, most: Duration, silent: Duration)
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let _ = stream.shutdown().await;
    let mut dropped = vec![0; 64 * 1024];
    let _ = tokio::time::timeout(most, async {
        while let Ok(Ok(1..)) = tokio::time::timeout(silent, stream.read(&mut dropped)).await {}
    })
    .await;
}

/// Say what is under the folder, listen, say where, and answer every request until the first stop signal; then
/// stop as choice R6 and reflow2's `drain.rs` stop (`stopping.rs`): no new connection, the requests in progress let
/// finish within the grace, every session and stream ended with each call still running stopped, every design
/// closed within 2 seconds, and what was done said. A second signal ends the program at once with 1. SIGUSR1, at any
/// time before the stop, copies every design (`backup.rs`).
pub async fn serve<B: Below>(hosted: Hosted<'_>, below: B) -> Result<(), String> {
    // Before anything that takes time, since until it is taken the signal ends the program.
    let copy_asked = Asked::take();
    if let Some(why) = hosted
        .checkpoint_dir
        .and_then(|dir| crate::backup::refused(dir, hosted.root))
    {
        return Err(why);
    }
    // reflow2's order: the open-file limit raised and checked, what is under the folder, how it is served, the
    // caller rule, then the listener's lines.
    for line in crate::files::at_start(hosted.max_open) {
        eprintln!("{line}");
    }
    for line in crate::folder::startup_lines(hosted.root) {
        eprintln!("{line}");
    }
    eprintln!("{}", how_designs_are_held(&hosted));
    eprintln!("{}", hosted.caller.banner());
    let listener = bind(hosted.http).await?;
    let bound = listener
        .local_addr()
        .map_or_else(|_| hosted.http.to_string(), |a| a.to_string());
    let door = Door::new(
        Designs::new(
            below,
            hosted.root.to_path_buf(),
            Settings {
                read_only: hosted.read_only,
                max_open: hosted.max_open,
                idle: (!hosted.idle.is_zero()).then_some(hosted.idle),
            },
        ),
        &hosted,
    );
    // Taken before the line that says where it listens, so a signal sent once that line is read is never missed.
    let mut signals = Signals::take();
    let (ask_to_stop, stop_asked) = tokio::sync::watch::channel(false);
    let backup = Backup {
        designs: door.designs.clone(),
        root: hosted.root.to_path_buf(),
        read_only: hosted.read_only,
        dir: hosted.checkpoint_dir.map(Path::to_path_buf),
        free: crate::backup::free_at,
        stop: stop_asked.clone(),
    };
    eprintln!("{}", backup.at_start());
    let copies = tokio::spawn(backup.answer(copy_asked));
    for line in operator_lines(&hosted, &bound) {
        eprintln!("{line}");
    }
    let work = Work::default();
    let why = loop {
        tokio::select! {
            why = signals.next() => break why,
            accepted = listener.accept() => {
                let (stream, _) =
                    accepted.map_err(|e| format!("failed to accept an HTTP connection: {e}"))?;
                sent_at_once(&stream);
                let (door, counted) = (door.clone(), work.clone());
                let body_left = Arc::new(AtomicBool::new(false));
                let left = body_left.clone();
                let service = hyper::service::service_fn(move |request: Request<hyper::body::Incoming>| {
                    let (door, work, left) = (door.clone(), counted.clone(), left.clone());
                    async move {
                        // Every request but a GET is work a stop waits for, until its answer has been sent.
                        let held = (request.method() != Method::GET).then(|| work.request());
                        let answer = door.answer(request).await;
                        if answer.extensions().get::<BodyLeft>().is_some() {
                            left.store(true, Ordering::Relaxed);
                        }
                        Ok::<_, Infallible>(match held {
                            Some(held) => crate::stopping::counted_until_sent(answer, held),
                            None => answer,
                        })
                    }
                });
                let open = work.connection();
                let mut stop_asked = stop_asked.clone();
                // One task for each connection, so a slow client holds up no other, as in reflow2.
                tokio::spawn(async move {
                    let mut connection = hyper::server::conn::http1::Builder::new()
                        .serve_connection(hyper_util::rt::TokioIo::new(stream), service);
                    // The watch's borrow is let go inside, so it is never held across a wait of this task.
                    let asked = async move {
                        let _ = stop_asked.wait_for(|asked| *asked).await;
                    };
                    let ended = tokio::select! {
                        ended = &mut connection => ended,
                        () = asked => {
                            // The exchange in progress is finished, then the connection closes.
                            std::pin::Pin::new(&mut connection).graceful_shutdown();
                            (&mut connection).await
                        }
                    };
                    // Its last exchange is done, so a stop waits no longer for it.
                    drop(open);
                    // A head hyper cannot read it answers itself, and ends with the error.
                    if ended.is_err() || body_left.load(Ordering::Relaxed) {
                        let stream = connection.into_parts().io.into_inner();
                        read_the_rest(stream, REST_FOR, REST_SILENT_FOR).await;
                    }
                });
            }
        }
    };
    // 1. No new connection is taken, and from here a second signal ends the program at once.
    drop(listener);
    signals.second_ends_at_once();
    let in_flight = work.requests();
    eprintln!(
        "{}",
        crate::stopping::stopping_line(why, in_flight, hosted.grace)
    );
    // 2. Each connection finishes the exchange it is in, then closes. A copy of every design goes no further.
    let _ = ask_to_stop.send(true);
    // 3. The requests in progress are let finish, for up to the grace.
    let cut_off = if work
        .requests_done_by(tokio::time::Instant::now() + hosted.grace)
        .await
    {
        0
    } else {
        work.requests()
    };
    // 4. Every session and stream ends, and each call still running has its stop signal raised.
    let ended = door.end_sessions().await;
    // 5. Every design is closed, within 2 seconds.
    let deadline = tokio::time::Instant::now() + CLOSE_BOUND;
    let all = door.designs.close_all(deadline, &ended.by_address).await;
    // A copy that had begun holds a store the table does not when its design was not open: let go in the same time.
    let _ = tokio::time::timeout_at(deadline, copies).await;
    let connections_left = if work.connections_done_by(deadline).await {
        0
    } else {
        work.connections()
    };
    // 6. What was done is said.
    let report = Report {
        why: why.to_string(),
        grace: hosted.grace,
        in_flight,
        cut_off,
        closed: Closed {
            sessions: ended.total,
            designs: all.designs,
            still_held: all.still_held,
            not_finished: all.not_finished,
            failed: all.failed,
            connections_left,
        },
    };
    eprintln!("{}", report.sentence());
    Ok(())
}

/// reflow2's line on how the designs of the folder are served (`main.rs`, the `--registry-root` way), as reflow2
/// says it with no check of signed tokens, which is not carried.
fn how_designs_are_held(hosted: &Hosted<'_>) -> String {
    let closes = if hosted.idle.is_zero() {
        "designs are never closed for idleness (--registry-idle 0)".to_string()
    } else {
        format!(
            "a design nobody uses for {} is closed",
            describe(hosted.idle)
        )
    };
    format!(
        "flo2-core: address a design as http://<addr>/g/<graph_id>/ . Designs open ON DEMAND, {closes} \
         (--registry-idle), and at most {} are held at once — past that the least recently used idle one is closed \
         to make room (--registry-max-open). THE ROOT IS THE TENANT BOUNDARY: this server routes within {} and has \
         no operation that crosses it. There is NO authentication — reach it over loopback or a private network \
         only.",
        hosted.max_open,
        hosted.root.display()
    )
}

/// What the operator is told once the program listens at `bound`, in reflow2's order and words where reflow2 says
/// it, and then what this build serves.
fn operator_lines(hosted: &Hosted<'_>, bound: &str) -> Vec<String> {
    let mut lines = Vec::new();
    if hosted.max_request_bytes != DEFAULT_MAX_REQUEST_BYTES {
        lines.push(format!(
            "flo2-core: this server takes at most {} bytes ({}) in one request (--http-max-request-bytes; the \
             default is 4 MiB).",
            hosted.max_request_bytes,
            mib(hosted.max_request_bytes)
        ));
    }
    let off_the_machine = !bound.starts_with("127.") && !bound.starts_with("[::1]");
    if off_the_machine && hosted.allow_hosts.is_empty() {
        lines.push(format!(
            "flo2-core: WARNING — bound to {bound}, which is reachable off this machine, but no --http-allow-host \
             was given. Requests from another machine will be REFUSED with 403 (the Host allowlist is \
             loopback-only by default). Pass --http-allow-host <the name or address those sessions will use> to \
             let them in."
        ));
    }
    // The line flo2.io's gateway reads the port from (its test fixture `ports.ts`).
    lines.push(format!(
        "flo2-core: serving over HTTP at http://{bound}/ — address a design as /g/<graph_id>/."
    ));
    lines.push(format!(
        "flo2-core: this is build 7 of 8, step 8: each request passes the probes, the host names, the size, the \
         address and the room for {} calls at once, in that order; each design under {} is found by its identity \
         file, opened when a request names it{}, and held until each reply it is giving has been handed back; each \
         call's metadata is read with {}, and a call's time is {}. A stop lets the requests in progress finish \
         within a grace of {}, then stops the calls still running and closes every design within 2s.",
        hosted.calls_at_once,
        hosted.root.display(),
        if hosted.read_only {
            ", served for reading only"
        } else {
            ""
        },
        match hosted.caller.gateway() {
            Some(name) => format!("the caller the trusted gateway `{name}` names"),
            None => "nobody able to sign or settle, since no gateway was named".to_string(),
        },
        describe(hosted.call_time),
        crate::stopping::describe(hosted.grace)
    ));
    lines
}

/// A duration as the flags take it back: in hours, minutes or seconds, whichever is whole (reflow2's
/// `describe_idle`).
fn describe(d: Duration) -> String {
    let s = d.as_secs();
    if s != 0 && s.is_multiple_of(3600) {
        format!("{}h", s / 3600)
    } else if s != 0 && s.is_multiple_of(60) {
        format!("{}m", s / 60)
    } else {
        format!("{s}s")
    }
}

/// A size in MiB for a sentence, to two places when it is not whole (reflow2's `request_size::mib`).
fn mib(bytes: usize) -> String {
    let m = bytes as f64 / (1024.0 * 1024.0);
    if m.fract().abs() < f64::EPSILON {
        format!("{m:.0} MiB")
    } else {
        format!("{m:.2} MiB")
    }
}

// ---- layer 2: the host gate ----------------------------------------------------------------------------------

/// How many different refused hosts are logged one by one; past this, one line says the rest are not (reflow2's
/// `LOGGED_HOSTS_CAP`). A flood of forged names must not fill the log, and each reply still names the fix.
const LOGGED_HOSTS_CAP: usize = 32;

/// A refused host is echoed back, in the reply and the log, cut to this many characters (reflow2's `ECHO_CAP`).
const ECHO_CAP: usize = 200;

/// The host names a request may be sent to, and what has been logged of those refused: reflow2's `HostRule`, its
/// matching kept in meaning. The host is compared without regard to case, its brackets trimmed; an allowed entry
/// without a port admits any port, one with a port that port only; a missing `Host` falls back to the request's
/// own authority; a `Host` that is not text or not a host name is answered 400.
#[derive(Debug)]
struct HostRule {
    allowed: Vec<String>,
    logged: Mutex<Logged>,
}

#[derive(Debug, Default)]
struct Logged {
    hosts: HashSet<String>,
    overflow_said: bool,
}

/// A `Host` reduced to what the rule compares.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Authority {
    host: String,
    port: Option<u16>,
}

impl Authority {
    fn new(host: &str, port: Option<u16>) -> Self {
        Self {
            host: host
                .trim_matches('[')
                .trim_matches(']')
                .to_ascii_lowercase(),
            port,
        }
    }

    /// As a person writes it: `host` or `host:port`, an IPv6 address in brackets when a port follows.
    fn display(&self) -> String {
        match (self.port, self.host.contains(':')) {
            (Some(p), true) => format!("[{}]:{p}", self.host),
            (Some(p), false) => format!("{}:{p}", self.host),
            (None, _) => self.host.clone(),
        }
    }
}

impl HostRule {
    /// The loopback names and `extra`, extended and never replaced, so naming a host cannot lock out the loopback
    /// names, as in reflow2.
    fn new(extra: &[String]) -> Self {
        let mut allowed: Vec<String> = LOOPBACK.iter().map(|h| (*h).to_string()).collect();
        for h in extra {
            if !allowed.contains(h) {
                allowed.push(h.clone());
            }
        }
        Self {
            allowed,
            logged: Mutex::new(Logged::default()),
        }
    }

    /// `Ok` when the request may pass; otherwise the answer that refuses it.
    fn check(&self, uri: &Uri, headers: &HeaderMap) -> Result<(), Box<Answer>> {
        let host = parse_host(uri, headers)?;
        if self.admits(&host) {
            return Ok(());
        }
        self.log_refusal(&host);
        Err(Box::new(self.refusal(&host)))
    }

    fn admits(&self, host: &Authority) -> bool {
        self.allowed
            .iter()
            .filter_map(|a| parse_allowed(a))
            .any(|a| a.host == host.host && a.port.is_none_or(|p| host.port == Some(p)))
    }

    /// What was refused, what is allowed, and the flag that would admit it, in reflow2's words.
    fn refusal(&self, host: &Authority) -> Answer {
        let seen = echo(&host.display());
        let admit = echo(&host.host);
        let body = format!(
            "flo2-core refused this request: it is addressed to Host \"{seen}\", and this server answers only the \
             hosts it was told to: {allowed}.\n\nTo let requests addressed to that name in, restart the server \
             with:\n\n\x20   --http-allow-host {admit}\n\nThe flag is repeatable, one per name clients use, and it \
             EXTENDS the list, so local sessions keep working. (`--http-allow-host {admit}:<port>` admits that port \
             only.)\n\nWhy the check exists: anything that can reach this port can use the design, and without it \
             a web page could reach a server on this machine through a DNS name rebound to it.\n",
            allowed = self.allowed.join(", "),
        );
        guarded(StatusCode::FORBIDDEN, body)
    }

    /// One line for each different refused host, then one line saying the rest are not logged one by one.
    fn log_refusal(&self, host: &Authority) {
        let mut logged = self.logged.lock().unwrap_or_else(PoisonError::into_inner);
        if logged.hosts.contains(&host.display()) {
            return;
        }
        if logged.hosts.len() >= LOGGED_HOSTS_CAP {
            if !logged.overflow_said {
                logged.overflow_said = true;
                eprintln!(
                    "flo2-core: {LOGGED_HOSTS_CAP} different Host headers have now been refused; further ones are \
                     not logged one by one. Each refused request's reply still names the host it used and the \
                     --http-allow-host flag that would admit it."
                );
            }
            return;
        }
        logged.hosts.insert(host.display());
        eprintln!(
            "flo2-core: refused a request addressed to Host \"{seen}\" (403) — this server answers only {allowed}. \
             If clients reach it by that name, restart with --http-allow-host {admit}. Further requests to the \
             same host are refused without logging this again.",
            seen = echo(&host.display()),
            admit = echo(&host.host),
            allowed = self.allowed.join(", "),
        );
    }
}

/// An allowed entry as an authority: `host` or `host:port`.
fn parse_allowed(allowed: &str) -> Option<Authority> {
    let allowed = allowed.trim();
    if allowed.is_empty() {
        return None;
    }
    if let Ok(a) = http::uri::Authority::try_from(allowed) {
        return Some(Authority::new(a.host(), a.port_u16()));
    }
    Some(Authority::new(allowed, None))
}

/// The request's host, or the 400 a missing or malformed one gets, in reflow2's words.
fn parse_host(uri: &Uri, headers: &HeaderMap) -> Result<Authority, Box<Answer>> {
    if let Some(raw) = headers.get(http::header::HOST) {
        let text = raw.to_str().map_err(|_| {
            Box::new(guarded(
                StatusCode::BAD_REQUEST,
                "flo2-core refused this request: its Host header is not valid text.\n".to_string(),
            ))
        })?;
        let a = http::uri::Authority::try_from(text).map_err(|_| {
            Box::new(guarded(
                StatusCode::BAD_REQUEST,
                format!(
                    "flo2-core refused this request: its Host header \"{}\" is not a host name or host:port.\n",
                    echo(text)
                ),
            ))
        })?;
        return Ok(Authority::new(a.host(), a.port_u16()));
    }
    // A request may carry its host in its own address, with no `Host` header.
    let a = uri.authority().ok_or_else(|| {
        Box::new(guarded(
            StatusCode::BAD_REQUEST,
            "flo2-core refused this request: it carries no Host header.\n".to_string(),
        ))
    })?;
    Ok(Authority::new(a.host(), a.port_u16()))
}

/// A value the caller sent, cut to a length that keeps answers and logs small.
fn echo(s: &str) -> String {
    let cut: String = s.chars().take(ECHO_CAP).collect();
    if cut.len() < s.len() {
        format!("{cut}…")
    } else {
        cut
    }
}

/// A text answer that echoes what the caller sent, which no client may sniff into anything but text.
fn guarded(status: StatusCode, body: String) -> Answer {
    let mut answer = text(status, body);
    answer.headers_mut().insert(
        "x-content-type-options",
        http::HeaderValue::from_static("nosniff"),
    );
    answer
}

// ---- layer 3: the size ----------------------------------------------------------------------------------------

/// What a request over `limit` is answered with, in reflow2's words (`request_size.rs`, `refusal_text`).
fn too_large_text(limit: usize) -> String {
    format!(
        "Request too large: this server takes at most {limit} bytes ({}) in one request, and this one was larger, \
         so nothing in it was read. An operator raises the limit with --http-max-request-bytes <SIZE> or \
         REFLOW2_HTTP_MAX_REQUEST_BYTES=<SIZE> (for example 16MiB, up to 512MiB). A caller sends less at once: a \
         smaller document, or the same records in parts.",
        mib(limit)
    )
}

/// The answer to a request over `limit`: 413, in reflow2's words.
fn too_large(limit: usize) -> Answer {
    text(StatusCode::PAYLOAD_TOO_LARGE, too_large_text(limit))
}

/// The body of a request, read whole, with at most `limit` bytes: a stated length over the limit is refused before
/// anything is read, and a body that grows past it is refused as soon as it does, as rmcp counts it. A body that
/// cannot be read is answered as rmcp answers it, 500, with what failed.
async fn read_whole<B>(headers: &HeaderMap, body: B, limit: usize) -> Result<Bytes, Box<Answer>>
where
    B: hyper::body::Body,
    B::Error: std::fmt::Display,
{
    let stated = headers
        .get(http::header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse::<u64>().ok());
    if stated.is_some_and(|n| n > limit as u64) {
        return Err(Box::new(too_large(limit)));
    }
    let mut collected = BytesMut::new();
    let mut body = std::pin::pin!(body);
    while let Some(frame) = body.frame().await {
        match frame {
            Ok(frame) => {
                let Ok(data) = frame.into_data() else {
                    continue;
                };
                if bytes::Buf::remaining(&data) > limit.saturating_sub(collected.len()) {
                    return Err(Box::new(too_large(limit)));
                }
                collected.put(data);
            }
            Err(e) => {
                let mut answer = Response::new(
                    Full::new(Bytes::from(format!("Failed to read request body: {e}"))).boxed(),
                );
                *answer.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
                return Err(Box::new(answer));
            }
        }
    }
    Ok(collected.freeze())
}

// ---- layer 5: room for a call ---------------------------------------------------------------------------------

/// How long a request waits for room before it is told to wait (choice R5).
const ROOM_WAIT: Duration = Duration::from_secs(5);

/// The requests answered at once (`--calls-at-once`).
#[derive(Debug, Clone)]
struct Room {
    slots: Arc<Semaphore>,
    limit: usize,
    /// The requests waiting for room now.
    waiting: Arc<AtomicUsize>,
    wait: Duration,
}

/// A request's room, which a call keeps until its reply has been handed back. Clones share the one room, which is
/// let go when the last of them is dropped.
#[derive(Debug, Clone)]
struct Taken {
    _permit: Arc<OwnedSemaphorePermit>,
}

/// A request waiting for room, counted until it is dropped.
struct Waiting<'a>(&'a AtomicUsize);

impl<'a> Waiting<'a> {
    fn new(count: &'a AtomicUsize) -> Self {
        count.fetch_add(1, Ordering::Relaxed);
        Self(count)
    }
}

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

impl Room {
    fn new(limit: usize, wait: Duration) -> Self {
        Self {
            slots: Arc::new(Semaphore::new(limit)),
            limit,
            waiting: Arc::default(),
            wait,
        }
    }

    /// Room for one more request, waited for up to the set wait; `None` when none came.
    async fn take(&self) -> Option<Taken> {
        if let Ok(permit) = Arc::clone(&self.slots).try_acquire_owned() {
            return Some(Taken {
                _permit: Arc::new(permit),
            });
        }
        // Counted for as long as it waits, a request given up while it waits included.
        let _waiting = Waiting::new(&self.waiting);
        let waited = tokio::time::timeout(self.wait, Arc::clone(&self.slots).acquire_owned()).await;
        match waited {
            Ok(Ok(permit)) => Some(Taken {
                _permit: Arc::new(permit),
            }),
            _ => None,
        }
    }

    /// The requests given room now, how many may be at once, and how many wait for it, for the readiness address.
    fn now(&self) -> (usize, usize, usize) {
        let taken = self.limit.saturating_sub(self.slots.available_permits());
        (taken, self.limit, self.waiting.load(Ordering::Relaxed))
    }

    /// Why a request for the design `id` was not given room, in the words of reflow2's busy answer.
    fn full(&self, id: &str) -> Refusal {
        Refusal::Busy(format!(
            "this server is answering its limit of {} call(s) at once, and no room came within {} seconds — '{id}' \
             was not reached. Try again in a few seconds; if this keeps happening, raise --calls-at-once or run a \
             second server.",
            self.limit,
            self.wait.as_secs()
        ))
    }
}

// ---- a session belongs to the design address it was opened at -------------------------------------------------

tokio::task_local! {
    /// The design address the request rmcp is answering came to: the id its path names.
    static ADDRESS: String;
}

/// The program's one table of sessions, rmcp's own, with the design address each session was opened at. A session
/// is known only at that address: elsewhere rmcp is told it is not there, and answers 404 in its own words, as
/// reflow2's table of sessions for another design answers it; a close sent elsewhere is answered so too, and closes
/// nothing. Closing a design ends no session (choice R3).
#[derive(Debug, Default)]
struct ByAddress {
    sessions: LocalSessionManager,
    /// The address each session was opened at.
    opened_at: Mutex<HashMap<SessionId, String>>,
}

impl ByAddress {
    /// The address the request being answered came to, when rmcp asks inside the door.
    fn here() -> Option<String> {
        ADDRESS.try_with(Clone::clone).ok()
    }

    /// Whether the session `id` was opened at another address than the one being answered.
    fn elsewhere(&self, id: &SessionId) -> bool {
        let Some(here) = Self::here() else {
            return false;
        };
        self.opened_at
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(id)
            .is_some_and(|at| *at != here)
    }
}

impl SessionManager for ByAddress {
    type Error = <LocalSessionManager as SessionManager>::Error;
    type Transport = <LocalSessionManager as SessionManager>::Transport;

    async fn create_session(&self) -> Result<(SessionId, Self::Transport), Self::Error> {
        let (id, transport) = self.sessions.create_session().await?;
        // What rmcp has ended, after its time unused or on a close, is forgotten here as each session opens.
        let live: HashSet<SessionId> = self
            .sessions
            .sessions
            .read()
            .await
            .keys()
            .cloned()
            .collect();
        let mut opened_at = self
            .opened_at
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        opened_at.retain(|known, _| live.contains(known));
        if let Some(here) = Self::here() {
            opened_at.insert(id.clone(), here);
        }
        Ok((id, transport))
    }

    fn initialize_session(
        &self,
        id: &SessionId,
        message: ClientJsonRpcMessage,
    ) -> impl Future<Output = Result<ServerJsonRpcMessage, Self::Error>> + Send {
        self.sessions.initialize_session(id, message)
    }

    async fn has_session(&self, id: &SessionId) -> Result<bool, Self::Error> {
        if !self.sessions.has_session(id).await? {
            self.opened_at
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(id);
            return Ok(false);
        }
        Ok(!self.elsewhere(id))
    }

    async fn close_session(&self, id: &SessionId) -> Result<(), Self::Error> {
        if self.elsewhere(id) {
            return Ok(());
        }
        self.sessions.close_session(id).await?;
        self.opened_at
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(id);
        Ok(())
    }

    fn create_stream(
        &self,
        id: &SessionId,
        message: ClientJsonRpcMessage,
    ) -> impl Future<
        Output = Result<impl Stream<Item = ServerSseMessage> + Send + Sync + 'static, Self::Error>,
    > + Send {
        self.sessions.create_stream(id, message)
    }

    fn accept_message(
        &self,
        id: &SessionId,
        message: ClientJsonRpcMessage,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send {
        self.sessions.accept_message(id, message)
    }

    fn create_standalone_stream(
        &self,
        id: &SessionId,
    ) -> impl Future<
        Output = Result<impl Stream<Item = ServerSseMessage> + Send + Sync + 'static, Self::Error>,
    > + Send {
        self.sessions.create_standalone_stream(id)
    }

    fn resume(
        &self,
        id: &SessionId,
        last_event_id: String,
    ) -> impl Future<
        Output = Result<impl Stream<Item = ServerSseMessage> + Send + Sync + 'static, Self::Error>,
    > + Send {
        self.sessions.resume(id, last_event_id)
    }

    fn restore_session(
        &self,
        id: SessionId,
    ) -> impl Future<Output = Result<RestoreOutcome<Self::Transport>, Self::Error>> + Send {
        self.sessions.restore_session(id)
    }

    /// rmcp asks since 3.17.1, of a session that ended between its check and the request it is handed: such a request
    /// is answered 404, as one with any id not known, where it was answered 500.
    fn is_session_gone(&self, error: &Self::Error) -> bool {
        self.sessions.is_session_gone(error)
    }

    fn event_store(
        &self,
    ) -> Option<Arc<dyn rmcp::transport::streamable_http_server::session::EventStore>> {
        self.sessions.event_store()
    }
}

/// The one protocol service of the program: rmcp's streamable HTTP service with its own settings, but for how long an
/// answer is kept once sent, and its one table of sessions, each session known at the design address it was opened at.
/// rmcp's own check of the host names is off, as reflow2 has it, so the door's gate is the one owner of the rule; its
/// size limit is the door's. Each session it opens is served by a handler of its own, which reads each request's design
/// from the request.
///
/// Handed back beside it: the table of sessions, and what ends every session and stream at a stop, rmcp's
/// cancellation of the whole service, which cancels each call still running (reflow2's `end_streams`).
fn protocol_service<B: Below>(
    designs: Designs<B>,
    hosted: &Hosted<'_>,
) -> (
    StreamableHttpService<OnADesign<B>, ByAddress>,
    Arc<ByAddress>,
    EndStreams,
) {
    let config = StreamableHttpServerConfig::default()
        .disable_allowed_hosts()
        .with_max_request_body_bytes(hosted.max_request_bytes);
    let streams = config.cancellation_token.clone();
    let end_streams: EndStreams = Arc::new(move || streams.cancel());
    // rmcp keeps every finished answer for a client that lost its connection before it had read it, 60 seconds unless
    // told, and holds it as the message it was made as.
    let mut table = ByAddress::default();
    table.sessions.session_config.completed_cache_ttl = hosted.replies_kept;
    let sessions = Arc::new(table);
    let caller = Arc::new(hosted.caller.clone());
    let (read_only, call_time) = (hosted.read_only, hosted.call_time);
    let service = StreamableHttpService::new(
        move || {
            Ok(OnADesign::new(
                read_only,
                Arc::clone(&caller),
                designs.clone(),
                call_time,
            ))
        },
        Arc::clone(&sessions),
        config,
    );
    (service, sessions, end_streams)
}

/// What ends every session and stream of the protocol service at a stop.
type EndStreams = Arc<dyn Fn() + Send + Sync>;

/// The sessions a stop ended: how many were opened at each design's address, and in all.
#[derive(Debug, Default)]
pub(crate) struct Ended {
    pub(crate) by_address: HashMap<String, usize>,
    pub(crate) total: usize,
}

// ---- layer 4: the address -------------------------------------------------------------------------------------

/// The design a request's address names: `/g/<id>`, `/g/<id>/` or a path below it, as reflow2 splits it
/// (`registry_http.rs`, `split`). `None` for any other path, and for an empty id.
fn design_named(path: &str) -> Option<&str> {
    let rest = path.strip_prefix("/g/")?;
    let id = rest.split_once('/').map_or(rest, |(id, _)| id);
    (!id.is_empty()).then_some(id)
}

/// A text answer with `status`.
fn text(status: StatusCode, body: String) -> Answer {
    let mut answer = Response::new(Full::new(Bytes::from(body)).boxed());
    *answer.status_mut() = status;
    answer.headers_mut().insert(
        http::header::CONTENT_TYPE,
        http::HeaderValue::from_static("text/plain; charset=utf-8"),
    );
    answer
}

/// The answer to a path that names no design: how a design is addressed, in reflow2's words, with no list of the
/// designs (interface 12, decided on 2026-12-02).
fn no_address(path: &str) -> String {
    format!(
        "flo2-core is serving SEVERAL designs here, so a request must name which one: POST to /g/<graph_id>/ \
         rather than to {path}.\n\nA design is named by its graph_id, never by a filesystem path.\n"
    )
}

/// The answer to a request the door did not hand to the design `id`: the status a client acts on, a wait when
/// waiting will help, and a sentence a person can act on (reflow2's `refused`).
fn refused(id: &str, refusal: &Refusal) -> Answer {
    let status = StatusCode::from_u16(refusal.status()).unwrap_or(StatusCode::SERVICE_UNAVAILABLE);
    let mut answer = text(status, refusal.text(id));
    if let Some(wait) = refusal.retry_after() {
        answer
            .headers_mut()
            .insert(http::header::RETRY_AFTER, http::HeaderValue::from(wait));
    }
    answer
}

// ---- the door -------------------------------------------------------------------------------------------------

/// The program's answer to every HTTP request: the layers in order, then rmcp.
#[derive(Clone)]
pub(crate) struct Door<B: Below> {
    designs: Designs<B>,
    hosts: Arc<HostRule>,
    max_request_bytes: usize,
    room: Room,
    protocol: StreamableHttpService<OnADesign<B>, ByAddress>,
    /// The protocol service's table of sessions.
    sessions: Arc<ByAddress>,
    /// Ends every session and stream at a stop.
    end_streams: EndStreams,
}

impl<B: Below> std::fmt::Debug for Door<B> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Door")
            .field("designs", &self.designs)
            .field("hosts", &self.hosts)
            .field("max_request_bytes", &self.max_request_bytes)
            .field("room", &self.room)
            .finish_non_exhaustive()
    }
}

impl<B: Below> Door<B> {
    pub(crate) fn new(designs: Designs<B>, hosted: &Hosted<'_>) -> Self {
        let (protocol, sessions, end_streams) = protocol_service(designs.clone(), hosted);
        Self {
            protocol,
            sessions,
            end_streams,
            designs,
            hosts: Arc::new(HostRule::new(hosted.allow_hosts)),
            max_request_bytes: hosted.max_request_bytes,
            room: Room::new(hosted.calls_at_once, ROOM_WAIT),
        }
    }

    /// At a stop: end every session and stream, which cancels each call still running and so raises its stop
    /// signal, then close every session rmcp has not closed itself, as reflow2 ends each design's sessions. The
    /// sessions are counted by the design address each was opened at before any ends, since an ending session
    /// takes itself out of the table.
    pub(crate) async fn end_sessions(&self) -> Ended {
        let live: Vec<SessionId> = self
            .sessions
            .sessions
            .sessions
            .read()
            .await
            .keys()
            .cloned()
            .collect();
        let mut ended = Ended {
            total: live.len(),
            ..Ended::default()
        };
        {
            let opened_at = self
                .sessions
                .opened_at
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            for id in &live {
                if let Some(address) = opened_at.get(id) {
                    *ended.by_address.entry(address.clone()).or_default() += 1;
                }
            }
        }
        (self.end_streams)();
        let left: Vec<_> = self
            .sessions
            .sessions
            .sessions
            .write()
            .await
            .drain()
            .map(|(_, handle)| handle)
            .collect();
        for handle in &left {
            // A session whose worker has already ended has nothing left to end.
            let _ = handle.close().await;
        }
        self.sessions
            .opened_at
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
        ended
    }

    /// The answer to `request`. Given while some of the request's body is unread, it says that the connection closes
    /// (RFC 9112, section 9.6): what is left of the body stands before any next request on it. A client not told so
    /// sent its next request on it and met a closed connection.
    pub(crate) async fn answer<R>(&self, request: Request<R>) -> Answer
    where
        R: hyper::body::Body + Send + 'static,
        R::Error: std::fmt::Display,
    {
        let mut nothing_left = request.body().is_end_stream();
        let mut answer = self.through_the_layers(request, &mut nothing_left).await;
        if !nothing_left {
            answer
                .headers_mut()
                .insert(http::header::CONNECTION, HeaderValue::from_static("close"));
            answer.extensions_mut().insert(BodyLeft);
        }
        answer
    }

    /// `request` passed through the layers in order; `nothing_left` is made true once its body has been read whole.
    async fn through_the_layers<R>(&self, request: Request<R>, nothing_left: &mut bool) -> Answer
    where
        R: hyper::body::Body + Send + 'static,
        R::Error: std::fmt::Display,
    {
        // A call's time runs from here (choice R5).
        let arrived = Arrived(tokio::time::Instant::now());
        let path = request.uri().path().to_string();
        // 1. The probes, first, whatever else is wrong.
        if crate::probes::is_a_probe(request.method(), &path) {
            return crate::probes::answer(&path, &self.designs, self.room.now()).await;
        }
        // 2. The host name.
        if let Err(refusal) = self.hosts.check(request.uri(), request.headers()) {
            return *refusal;
        }
        // 3. The size. rmcp reads the body of a POST only, and nothing of another method's.
        let (parts, body) = request.into_parts();
        let body = if parts.method == Method::POST {
            match read_whole(&parts.headers, body, self.max_request_bytes).await {
                Ok(body) => {
                    *nothing_left = true;
                    body
                }
                Err(refusal) => return *refusal,
            }
        } else {
            drop(body);
            Bytes::new()
        };
        let mut request = Request::from_parts(parts, Full::new(body));
        // 4. The address.
        let Some(id) = design_named(&path) else {
            return text(StatusCode::NOT_FOUND, no_address(&path));
        };
        if let Err(refusal) = self.designs.address(id).await {
            return refused(id, &refusal);
        }
        // 5. Room for the call.
        let Some(room) = self.room.take().await else {
            return refused(id, &self.room.full(id));
        };
        // 6. The design, opened if it is not, and held.
        let hold = match self.designs.hold(id).await {
            Ok(hold) => hold,
            Err(refusal) => return refused(id, &refusal),
        };
        request.extensions_mut().insert(hold.clone());
        request.extensions_mut().insert(room.clone());
        request.extensions_mut().insert(arrived);
        // The session table reads the address while rmcp answers.
        let answer = ADDRESS
            .scope(id.to_string(), self.protocol.handle(request))
            .await;
        // Anything but a call lets its design and its room go when rmcp has answered; a call keeps the clones rmcp
        // handed it until its reply has been handed back.
        drop(hold);
        drop(room);
        // rmcp's own limit is the door's, so it never refuses first; were it to, its words are made reflow2's.
        if answer.status() == StatusCode::PAYLOAD_TOO_LARGE {
            return too_large(self.max_request_bytes);
        }
        answer
    }
}

/// When a request reached the door, from which its call's time runs.
#[derive(Debug, Clone, Copy)]
struct Arrived(tokio::time::Instant);

/// What the door put in the request a message came in: the hold, the room, or when it arrived.
fn put_by_the_door<T: Clone + Send + Sync + 'static>(
    context: &RequestContext<RoleServer>,
) -> Option<T> {
    context
        .extensions
        .get::<http::request::Parts>()
        .and_then(|parts| parts.extensions.get::<T>())
        .cloned()
}

/// Said when a message reaches a session without the hold the door gives every request it hands on.
const NO_HOLD: &str = "this request reached the protocol service without the design its address names, which the \
     door hands every request it lets through. Nothing was read and nothing was written. Send it again.";

/// How many threads that may block the runtime has room for, with this many calls at once. A call runs on one of
/// them, and may wait there for another design that is opened, or closed to make room, on one more (`Finder`), so
/// every call at once can wait and each open still finds a thread. Never fewer than the 512 tokio gives; a thread is
/// made only when it is needed.
pub fn blocking_threads(calls_at_once: usize) -> usize {
    calls_at_once.saturating_mul(2).clamp(512, usize::MAX / 4)
}

/// One session on the program, hosted: the connection's facts, kept while it lasts, and each request's design read
/// from the request (interface 9, section 2). Made by rmcp for each session it opens, and, in the protocol version
/// where each call stands alone, for each request.
#[derive(Debug, Clone)]
struct OnADesign<B: Below> {
    connection: Arc<Mutex<Connection>>,
    counts: Arc<Counts>,
    /// The connection's memory of the increment: made empty here, handed with every call, dropped with the session.
    /// `host` does not look inside it.
    increments: Increments,
    /// How the caller is established: by the trusted gateway named at start, or by nobody.
    caller: Arc<CallerRule>,
    /// The designs of the folder, which a call's finder reaches.
    designs: Designs<B>,
    /// How long one call may run (`--call-time`).
    call_time: Duration,
}

impl<B: Below> OnADesign<B> {
    fn new(
        read_only: bool,
        caller: Arc<CallerRule>,
        designs: Designs<B>,
        call_time: Duration,
    ) -> Self {
        Self {
            connection: Arc::new(Mutex::new(crate::session::hosted(read_only, &caller))),
            counts: Arc::new(Counts::default()),
            increments: Increments::default(),
            caller,
            designs,
            call_time,
        }
    }

    /// The connection's facts, with whether the program's file was replaced looked at again.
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

impl<B: Below> rmcp::ServerHandler for OnADesign<B> {
    fn get_info(&self) -> InitializeResult {
        self.designs.below().opening(&self.connection())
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
        request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        // The hub's form when the gateway sent a hub's members with the asking, as it does with each call to a hub
        // (interface 10, rule 3); no design is read to answer.
        let meta = request
            .and_then(|r| r.meta)
            .map_or_else(|| context.meta.0.0.clone(), |m| m.0.0);
        Ok(if crate::session::is_a_hub(&self.caller, Some(&meta)) {
            self.designs.below().list_tools_on_a_hub()
        } else {
            self.designs.below().list_tools()
        })
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let Some(hold) = put_by_the_door::<Hold<B>>(&context) else {
            return Ok(CallToolResponse::from(
                callpath::reply::refused_before_running(NO_HOLD.to_string()),
            ));
        };
        // Its room for a call, kept as its design is, until its reply has been handed back.
        let room = put_by_the_door::<Taken>(&context);
        // Its time runs from when its request reached the door.
        let deadline = put_by_the_door::<Arrived>(&context)
            .map_or_else(tokio::time::Instant::now, |a| a.0)
            + self.call_time;
        let meta = request
            .meta
            .as_ref()
            .map_or_else(|| context.meta.0.0.clone(), |m| m.0.0.clone());
        // What the gateway sent with this call, read for this call alone (interface 12, sections 3 and 4): the
        // caller, the seat and the owners, and the finder narrowed to the designs it listed.
        let facts = crate::session::facts_hosted(&self.caller, Some(&meta))
            .with_increments(self.increments.clone());
        let finder = Finder::for_call(
            &self.designs,
            hold.id(),
            &self.caller,
            Some(&meta),
            facts.stop.clone(),
        );
        let facts = facts.with_finder(Arc::new(finder));
        // The call's stop signal is raised when rmcp cancels the call, as on a person's own machine (`local.rs`), or
        // when its time is over.
        let stop = facts.stop.clone();
        let cancelled = context.ct.clone();
        // The test's seam ends a call it keeps running once the call's stop signal is raised (debug builds only).
        #[cfg(debug_assertions)]
        let raised = Arc::new(std::sync::atomic::AtomicBool::new(false));
        #[cfg(debug_assertions)]
        let raised_here = Arc::clone(&raised);
        let (tool, design, call_time) = (
            request.name.to_string(),
            hold.id().to_string(),
            self.call_time,
        );
        let watching = tokio::spawn(async move {
            tokio::select! {
                () = cancelled.cancelled() => {}
                () = tokio::time::sleep_until(deadline) => eprintln!(
                    "flo2-core: `{tool}` on design {design} ran past its call time of {}; its stop signal is raised, \
                     so it reads no further and writes nothing it has not committed.",
                    describe(call_time)
                ),
            }
            stop.raise();
            #[cfg(debug_assertions)]
            raised_here.store(true, std::sync::atomic::Ordering::SeqCst);
        });
        // The context carries the request, and with it a clone of the hold and of the room: let go here, so the
        // call's own clones are the ones that keep them until the reply is handed back.
        drop(context);
        let connection = self.connection();
        let below = self.designs.below().clone();
        let counts = Arc::clone(&self.counts);
        let name = request.name.to_string();
        let args = request.arguments;
        // `graph` is synchronous: a call runs on the blocking pool, holding its design until it has answered.
        let answer = tokio::task::spawn_blocking(move || {
            // Kept with the design, so a call whose client has gone keeps its room until it has ended. Its finder
            // is among its facts, and lasts as long as the call, and no longer.
            let _room = room;
            #[cfg(debug_assertions)]
            held_longer_for_a_test(&name, &hold, &raised);
            let ready = match below.prepare(&name, args, &connection, &facts, &counts) {
                Stage::Ready(ready) => ready,
                Stage::Answered(answer) => return answer,
            };
            let id_before = hold.design().id();
            let answer = below.run(hold.design(), ready, &facts);
            if let Err(why) = crate::designs::follow_the_record(&hold, &id_before) {
                return Err(ErrorData::internal_error(why, None));
            }
            answer
        })
        .await;
        watching.abort();
        let answer = answer.map_err(|e| {
            ErrorData::internal_error(format!("the call stopped before it answered: {e}"), None)
        })?;
        answer.map(CallToolResponse::from)
    }
}

/// A test's way to keep a call running, and its design held, for a set time (debug builds only, as reflow2's
/// `REFLOW2_TEST_OPEN_DELAY`): `FLO2_CORE_TEST_CALL_DELAY=<tool>=<milliseconds>`. The call is let go early once its
/// stop signal is raised (`raised`), as a call that reads or writes stops at its next look, so a test of the stop
/// waits on that event and not on a time. A release build has no such seam.
#[cfg(debug_assertions)]
fn held_longer_for_a_test<B: Below>(
    tool: &str,
    hold: &Hold<B>,
    raised: &std::sync::atomic::AtomicBool,
) {
    let Ok(spec) = std::env::var("FLO2_CORE_TEST_CALL_DELAY") else {
        return;
    };
    let delay = spec.split(',').find_map(|one| {
        let (name, ms) = one.split_once('=')?;
        (name.trim() == tool)
            .then(|| ms.trim().parse::<u64>().ok())
            .flatten()
    });
    let Some(ms) = delay else {
        return;
    };
    eprintln!(
        "flo2-core: a test holds `{tool}` on design {} for {ms} ms.",
        hold.id()
    );
    let until = std::time::Instant::now() + Duration::from_millis(ms);
    loop {
        if raised.load(std::sync::atomic::Ordering::SeqCst) {
            eprintln!("flo2-core: a test's hold on `{tool}` ends: its stop signal is raised.");
            return;
        }
        let left = until.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            return;
        }
        std::thread::sleep(left.min(Duration::from_millis(10)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every call at once can wait for a design that opens on a thread of its own, however many calls are allowed.
    #[test]
    fn there_is_a_thread_for_each_call_and_for_the_open_it_waits_for() {
        assert_eq!(blocking_threads(128), 512);
        assert_eq!(blocking_threads(1_000), 2_000);
        // The most a command line can ask is a number the runtime takes.
        tokio::runtime::Builder::new_multi_thread()
            .max_blocking_threads(blocking_threads(usize::MAX))
            .build()
            .unwrap()
            .shutdown_background();
    }

    #[tokio::test]
    async fn the_address_is_bound_as_given_and_a_port_alone_is_refused_as_reflow2_refuses_it() {
        let listener = bind("127.0.0.1:0")
            .await
            .expect("loopback, named, is bound");
        let bound = listener.local_addr().unwrap();
        assert!(bound.ip().is_loopback() && bound.port() != 0, "{bound}");
        // reflow2 binds `--http` as given: a port alone names no host, and the bind fails, saying the address and
        // then what the system said.
        assert_eq!(
            bind("8900").await.unwrap_err(),
            "could not bind 8900\n\nCaused by:\n    invalid socket address"
        );
        for alone in [":8900", "0"] {
            assert!(
                bind(alone)
                    .await
                    .unwrap_err()
                    .starts_with(&format!("could not bind {alone}\n\nCaused by:\n    ")),
                "{alone}"
            );
        }
    }

    fn hosted(bound_to: &str) -> Hosted<'_> {
        Hosted {
            root: Path::new("/srv/designs"),
            http: bound_to,
            allow_hosts: &[],
            caller: CallerRule::Undeclared,
            max_request_bytes: DEFAULT_MAX_REQUEST_BYTES,
            read_only: false,
            max_open: 64,
            idle: Duration::from_secs(900),
            calls_at_once: 128,
            call_time: Duration::from_secs(300),
            replies_kept: Duration::from_secs(60),
            grace: Duration::from_secs(5),
            checkpoint_dir: None,
        }
    }

    #[test]
    fn the_operator_is_told_how_designs_are_held_where_it_listens_and_what_it_serves_yet() {
        assert_eq!(
            how_designs_are_held(&hosted("127.0.0.1:0")),
            "flo2-core: address a design as http://<addr>/g/<graph_id>/ . Designs open ON DEMAND, a design nobody \
             uses for 15m is closed (--registry-idle), and at most 64 are held at once — past that the least \
             recently used idle one is closed to make room (--registry-max-open). THE ROOT IS THE TENANT BOUNDARY: \
             this server routes within /srv/designs and has no operation that crosses it. There is NO \
             authentication — reach it over loopback or a private network only."
        );
        let lines = operator_lines(&hosted("127.0.0.1:0"), "127.0.0.1:41234");
        assert_eq!(
            lines,
            [
                "flo2-core: serving over HTTP at http://127.0.0.1:41234/ — address a design as /g/<graph_id>/."
                    .to_string(),
                "flo2-core: this is build 7 of 8, step 8: each request passes the probes, the host names, the size, \
                 the address and the room for 128 calls at once, in that order; each design under /srv/designs is \
                 found by its identity file, opened when a request names it, and held until each reply it is giving \
                 has been handed back; each call's metadata is read with nobody able to sign or settle, since no \
                 gateway was named, and a call's time is 5m. A stop lets the requests in progress finish within a \
                 grace of 5s, then stops the calls still running and closes every design within 2s."
                    .to_string(),
            ]
        );

        let mut wide = hosted("0.0.0.0:0");
        wide.max_request_bytes = 16 * 1024 * 1024 + 512 * 1024;
        wide.idle = Duration::ZERO;
        wide.read_only = true;
        // reflow2's sentence, as reflow2 builds it when nothing is closed for idleness.
        assert!(how_designs_are_held(&wide).contains(
            "Designs open ON DEMAND, designs are never closed for idleness (--registry-idle 0) (--registry-idle)"
        ));
        let lines = operator_lines(&wide, "0.0.0.0:8080");
        assert_eq!(
            lines[0],
            "flo2-core: this server takes at most 17301504 bytes (16.50 MiB) in one request \
             (--http-max-request-bytes; the default is 4 MiB)."
        );
        assert!(lines[1].starts_with(
            "flo2-core: WARNING — bound to 0.0.0.0:8080, which is reachable off this machine, but no \
             --http-allow-host was given."
        ));
        assert!(lines[2].starts_with("flo2-core: serving over HTTP at http://0.0.0.0:8080/"));
        assert!(
            lines[3].contains("opened when a request names it, served for reading only, and held")
        );

        let allowed = [String::from("engine.example")];
        let mut named = hosted("0.0.0.0:0");
        named.allow_hosts = &allowed;
        assert!(
            !operator_lines(&named, "0.0.0.0:8080")
                .iter()
                .any(|l| l.contains("WARNING"))
        );
    }

    #[test]
    fn a_design_is_named_by_one_segment_as_reflow2_splits_the_path() {
        assert_eq!(
            design_named("/g/0123456789abcdef/"),
            Some("0123456789abcdef")
        );
        assert_eq!(
            design_named("/g/0123456789abcdef"),
            Some("0123456789abcdef")
        );
        assert_eq!(design_named("/g/flo2/message"), Some("flo2"));
        // `..` as a whole segment parses as an id, which the folder refuses by name.
        assert_eq!(design_named("/g/../etc/passwd"), Some(".."));
        for none in ["/", "/message", "/g/", "/g//x", "/gg/flo2/", "/healthz"] {
            assert_eq!(design_named(none), None, "{none}");
        }
    }

    #[test]
    fn a_path_that_names_no_design_is_told_how_one_is_named_and_given_no_list() {
        assert_eq!(
            no_address("/mcp"),
            "flo2-core is serving SEVERAL designs here, so a request must name which one: POST to /g/<graph_id>/ \
             rather than to /mcp.\n\nA design is named by its graph_id, never by a filesystem path.\n"
        );
    }

    // ---- layer 2, reflow2's `host_gate.rs` tests, kept ----

    fn host_headers(host: &str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert(http::header::HOST, host.parse().unwrap());
        h
    }

    fn admits(rule: &HostRule, host: &str) -> bool {
        rule.check(&Uri::from_static("/"), &host_headers(host))
            .is_ok()
    }

    /// An answer's text, read inside a test that already runs on a runtime.
    async fn read_text(answer: Answer) -> String {
        let bytes = answer.into_body().collect().await.unwrap().to_bytes();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    fn body_of(answer: Answer) -> String {
        let bytes = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(answer.into_body().collect())
            .unwrap()
            .to_bytes();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[test]
    fn the_host_gate_admits_loopback_on_any_port_and_a_named_host_extends_the_list() {
        let rule = HostRule::new(&[]);
        for h in [
            "localhost",
            "LOCALHOST:8080",
            "127.0.0.1:40233",
            "[::1]:9",
            "[::1]",
        ] {
            assert!(admits(&rule, h), "{h}");
        }
        assert!(!admits(&rule, "team.example.org"));
        let rule = HostRule::new(&["team.example.org".to_string()]);
        assert!(
            admits(&rule, "Team.Example.Org:443"),
            "any port when none was named"
        );
        assert!(admits(&rule, "localhost"), "loopback is kept");
        assert!(!admits(&rule, "other.example.org"));
        let rule = HostRule::new(&["team.example.org:8443".to_string()]);
        assert!(admits(&rule, "team.example.org:8443"));
        assert!(!admits(&rule, "team.example.org:443"));
        assert!(
            !admits(&rule, "team.example.org"),
            "no port is not that port"
        );
    }

    #[test]
    fn the_host_gate_refuses_in_reflow2s_words_with_403_and_a_missing_or_malformed_host_with_400() {
        let rule = HostRule::new(&["a.example".to_string()]);
        let refused = rule
            .check(
                &Uri::from_static("/"),
                &host_headers("team.example.org:9000"),
            )
            .unwrap_err();
        assert_eq!(refused.status(), StatusCode::FORBIDDEN);
        assert_eq!(refused.headers()["x-content-type-options"], "nosniff");
        assert_eq!(
            body_of(*refused),
            "flo2-core refused this request: it is addressed to Host \"team.example.org:9000\", and this server \
             answers only the hosts it was told to: localhost, 127.0.0.1, ::1, a.example.\n\nTo let requests \
             addressed to that name in, restart the server with:\n\n    --http-allow-host team.example.org\n\nThe \
             flag is repeatable, one per name clients use, and it EXTENDS the list, so local sessions keep working. \
             (`--http-allow-host team.example.org:<port>` admits that port only.)\n\nWhy the check exists: anything \
             that can reach this port can use the design, and without it a web page could reach a server on this \
             machine through a DNS name rebound to it.\n"
        );
        let bad = rule
            .check(&Uri::from_static("/"), &host_headers("bad host name"))
            .unwrap_err();
        assert_eq!(bad.status(), StatusCode::BAD_REQUEST);
        assert_eq!(
            body_of(*bad),
            "flo2-core refused this request: its Host header \"bad host name\" is not a host name or host:port.\n"
        );
        let none = rule
            .check(&Uri::from_static("/"), &HeaderMap::new())
            .unwrap_err();
        assert_eq!(none.status(), StatusCode::BAD_REQUEST);
        assert_eq!(
            body_of(*none),
            "flo2-core refused this request: it carries no Host header.\n"
        );
        // With no Host header, the request's own authority is what is checked.
        assert!(
            rule.check(&Uri::from_static("http://127.0.0.1:5/"), &HeaderMap::new())
                .is_ok()
        );
        // A caller cannot grow the reply.
        let long = format!("{}.example.org", "a".repeat(5000));
        let body = body_of(
            *rule
                .check(&Uri::from_static("/"), &host_headers(&long))
                .unwrap_err(),
        );
        assert!(body.len() < 2000, "{}", body.len());
    }

    #[test]
    fn each_refused_host_is_logged_once_and_the_log_is_capped() {
        let rule = HostRule::new(&[]);
        for i in 0..(LOGGED_HOSTS_CAP + 10) {
            let h = format!("h{i}.example.org");
            let _ = rule.check(&Uri::from_static("/"), &host_headers(&h));
            let _ = rule.check(&Uri::from_static("/"), &host_headers(&h));
        }
        let logged = rule.logged.lock().unwrap();
        assert_eq!(logged.hosts.len(), LOGGED_HOSTS_CAP);
        assert!(logged.overflow_said);
    }

    // ---- layer 3 ----

    /// A body that arrives in `frames`, with no stated length.
    struct Frames(std::collections::VecDeque<Result<Bytes, String>>);

    impl hyper::body::Body for Frames {
        type Data = Bytes;
        type Error = String;

        fn poll_frame(
            mut self: std::pin::Pin<&mut Self>,
            _cx: &mut std::task::Context<'_>,
        ) -> std::task::Poll<Option<Result<hyper::body::Frame<Bytes>, String>>> {
            std::task::Poll::Ready(self.0.pop_front().map(|f| f.map(hyper::body::Frame::data)))
        }
    }

    fn frames(sizes: &[usize]) -> Frames {
        Frames(
            sizes
                .iter()
                .map(|n| Ok(Bytes::from(vec![b'x'; *n])))
                .collect(),
        )
    }

    #[tokio::test]
    async fn a_body_over_the_size_is_refused_before_it_is_read_or_as_soon_as_it_grows_past_it() {
        let limit = 64 * 1024;
        let none = HeaderMap::new();
        // Up to the limit, read whole, however it arrives.
        let read = read_whole(&none, frames(&[limit / 2, limit / 2]), limit)
            .await
            .unwrap();
        assert_eq!(read.len(), limit);
        // One byte past it, as it grows: 413, in reflow2's words.
        let over = read_whole(&none, frames(&[limit / 2, limit / 2, 1]), limit)
            .await
            .unwrap_err();
        assert_eq!(over.status(), StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(
            read_text(*over).await,
            "Request too large: this server takes at most 65536 bytes (0.06 MiB) in one request, and this one was \
             larger, so nothing in it was read. An operator raises the limit with --http-max-request-bytes <SIZE> \
             or REFLOW2_HTTP_MAX_REQUEST_BYTES=<SIZE> (for example 16MiB, up to 512MiB). A caller sends less at \
             once: a smaller document, or the same records in parts."
        );
        // A stated length over the limit is refused before a byte is read: this body would fail if it were.
        let mut stated = HeaderMap::new();
        stated.insert(http::header::CONTENT_LENGTH, "65537".parse().unwrap());
        let unread = Frames([Err("read".to_string())].into_iter().collect());
        let over = read_whole(&stated, unread, limit).await.unwrap_err();
        assert_eq!(over.status(), StatusCode::PAYLOAD_TOO_LARGE);
        // A body that cannot be read is answered as rmcp answers it.
        let broken = Frames(
            [Err("the connection was reset".to_string())]
                .into_iter()
                .collect(),
        );
        let failed = read_whole(&none, broken, limit).await.unwrap_err();
        assert_eq!(failed.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(
            read_text(*failed).await,
            "Failed to read request body: the connection was reset"
        );
    }

    /// The rest of an answered request is read until its sender closes, and for no longer than told when the sender
    /// goes on or falls silent. Checked for having waited at least its time, not for how fast the machine is.
    #[tokio::test]
    async fn the_rest_of_an_answered_request_is_read_until_its_sender_closes_or_the_time_is_up() {
        let (long, short) = (Duration::from_secs(600), Duration::from_millis(50));
        // Far more than the pipe holds: sent whole only when it is read, and the end comes first.
        let (mut client, server) = tokio::io::duplex(1024);
        let rest = tokio::spawn(read_the_rest(server, long, long));
        assert_eq!(
            client.read(&mut [0; 1]).await.unwrap(),
            0,
            "the end is seen"
        );
        client.write_all(&[b'x'; 200 * 1024]).await.unwrap();
        drop(client);
        rest.await.unwrap();
        // A client that sends nothing and does not close.
        let (_silent, server) = tokio::io::duplex(1024);
        let began = std::time::Instant::now();
        read_the_rest(server, long, short).await;
        assert!(began.elapsed() >= short);
        // One that never stops sending.
        let (mut client, server) = tokio::io::duplex(1024);
        let sends =
            tokio::spawn(async move { while client.write_all(&[b'x'; 512]).await.is_ok() {} });
        let began = std::time::Instant::now();
        read_the_rest(server, short, long).await;
        assert!(began.elapsed() >= short);
        sends.await.unwrap();
    }

    // ---- the table of sessions ----

    /// The table answers for rmcp's own which refusals mean the session has ended: left to the default, no refusal
    /// does, and a request that came as its session closed would be answered 500.
    #[tokio::test]
    async fn a_request_for_a_session_that_has_just_ended_is_known_as_one_with_no_session() {
        let table = ByAddress::default();
        let told: ClientJsonRpcMessage = serde_json::from_value(
            serde_json::json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        )
        .unwrap();
        let ended = table
            .accept_message(&SessionId::from("ended"), told)
            .await
            .unwrap_err();
        assert!(table.is_session_gone(&ended), "{ended:?}");
    }

    // ---- a connection ----

    #[tokio::test]
    async fn what_is_written_on_a_connection_is_sent_at_once() {
        let listener = bind("127.0.0.1:0").await.unwrap();
        let client = tokio::net::TcpStream::connect(listener.local_addr().unwrap());
        let (client, accepted) = tokio::join!(client, listener.accept());
        let _client = client.unwrap();
        let (stream, _) = accepted.unwrap();
        assert!(
            !stream.nodelay().unwrap(),
            "the system keeps small parts back unless told"
        );
        sent_at_once(&stream);
        assert!(stream.nodelay().unwrap());
    }

    // ---- layer 5 ----

    #[tokio::test]
    async fn room_is_waited_for_and_a_request_with_none_after_the_wait_is_told_to_wait() {
        let room = Room::new(1, Duration::from_millis(300));
        let first = room.take().await.expect("room for the first");
        let clone = first.clone();
        drop(first);
        // A clone is the same room: let go only when the last is dropped.
        assert_eq!(room.now(), (1, 1, 0));
        let asks = room.clone();
        let waits = tokio::spawn(async move { asks.take().await.is_none() });
        while room.now().2 == 0 {
            tokio::task::yield_now().await;
        }
        assert_eq!(room.now(), (1, 1, 1), "one waits, and is counted");
        assert!(waits.await.unwrap(), "the clone still holds it");
        assert_eq!(room.now(), (1, 1, 0), "one that has given up is not");
        // Room that comes within the wait is taken.
        let later = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(100)).await;
            drop(clone);
        });
        assert!(room.take().await.is_some(), "room came within the wait");
        later.await.unwrap();
        let full = Room::new(128, ROOM_WAIT).full("0123456789abcdef");
        assert_eq!(full.status(), 503);
        assert_eq!(full.retry_after(), Some(5));
        assert_eq!(
            full.text("0123456789abcdef"),
            "flo2-core could not serve design '0123456789abcdef' right now: this server is answering its limit of \
             128 call(s) at once, and no room came within 5 seconds — '0123456789abcdef' was not reached. Try again \
             in a few seconds; if this keeps happening, raise --calls-at-once or run a second server.\n"
        );
    }

    // ---- the layers in order, before any design is opened ----

    #[cfg(feature = "rocksdb")]
    #[tokio::test(flavor = "multi_thread")]
    async fn each_layer_answers_in_order_and_nothing_is_opened_before_the_address_and_the_room() {
        use crate::designs::tests::real;
        use crate::local::{Making, OwnDesign};

        let root =
            std::env::temp_dir().join(format!("flo2-core-door-{}-order", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let store = crate::folder::store_under(&root.join("one"));
        OwnDesign::at_start(real(), store.clone(), Making::AtStart, false)
            .unwrap()
            .close()
            .unwrap();
        let id = crate::making::read(&store).unwrap().unwrap().graph_id;
        let designs = Designs::new(
            real(),
            root.clone(),
            Settings {
                read_only: false,
                max_open: 8,
                idle: None,
            },
        );
        let mut hosted = hosted("127.0.0.1:0");
        hosted.max_request_bytes = 64 * 1024;
        hosted.calls_at_once = 1;
        let door = Door::new(designs.clone(), &hosted);
        let address = format!("/g/{id}/");
        let ask = |method: &str, path: &str, host: Option<&str>, body: Vec<u8>| {
            let mut request = Request::builder().method(method).uri(path);
            if let Some(host) = host {
                request = request.header(http::header::HOST, host);
            }
            request
                .header(http::header::CONTENT_TYPE, "application/json")
                .header(http::header::ACCEPT, "application/json, text/event-stream")
                .body(Full::new(Bytes::from(body)))
                .unwrap()
        };
        let opening = br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"door","version":"0"}}}"#.to_vec();
        // The probes answer first, whatever else is wrong: no host at all.
        let probe = door.answer(ask("GET", "/readyz", None, Vec::new())).await;
        assert_eq!(probe.status(), StatusCode::OK);
        // Each refusal at the design's own address, with its status, opens nothing.
        let refusals = [
            (
                ask("POST", &address, Some("elsewhere.example"), opening.clone()),
                403,
            ),
            (ask("POST", &address, None, opening.clone()), 400),
            (
                ask(
                    "POST",
                    &address,
                    Some("localhost"),
                    vec![b' '; 64 * 1024 + 1],
                ),
                413,
            ),
            (
                ask(
                    "POST",
                    "/g/ffffffffffffffff/",
                    Some("localhost"),
                    opening.clone(),
                ),
                404,
            ),
            (
                ask("POST", "/g/has.a.dot/", Some("localhost"), opening.clone()),
                404,
            ),
            (ask("POST", "/mcp", Some("localhost"), opening.clone()), 404),
        ];
        for (request, status) in refusals {
            let what = format!("{} {}", request.method(), request.uri());
            assert_eq!(
                door.answer(request).await.status().as_u16(),
                status,
                "{what}"
            );
        }
        assert_eq!(designs.opens(), 0, "nothing was opened for any refusal");
        // With no room, the design is not opened either.
        let taken = door.room.take().await.unwrap();
        let mut waiting = door.clone();
        waiting.room.wait = Duration::from_millis(200);
        let full = waiting
            .answer(ask("POST", &address, Some("localhost"), opening.clone()))
            .await;
        assert_eq!(full.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(full.headers()[http::header::RETRY_AFTER], "5");
        assert_eq!(designs.opens(), 0, "nothing was opened without room");
        drop(taken);
        // Past every layer, the design is opened once and the opening is answered.
        let opened = door
            .answer(ask("POST", &address, Some("localhost"), opening))
            .await;
        assert_eq!(opened.status(), StatusCode::OK);
        assert_eq!(designs.opens(), 1);
        // The reply holds its design until it is let go.
        drop(opened);
        crate::designs::tests::closed_and_removed(&designs, &root).await;
    }

    // ---- the stop ----

    /// reflow2's `a_stopping_router_closes_every_design_and_opens_no_more`, through the door: once the stop has
    /// closed every design, a request for it, or for any id that is not a path, is answered 503 with a wait of 5
    /// seconds in reflow2's words, and nothing is opened again; an id shaped as a path is still not a design.
    #[cfg(feature = "rocksdb")]
    #[tokio::test(flavor = "multi_thread")]
    async fn once_the_stop_has_closed_every_design_a_request_is_told_the_server_is_stopping() {
        use crate::designs::tests::real;
        use crate::local::{Making, OwnDesign};

        let root = std::env::temp_dir().join(format!("flo2-core-door-{}-stop", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let store = crate::folder::store_under(&root.join("one"));
        OwnDesign::at_start(real(), store.clone(), Making::AtStart, false)
            .unwrap()
            .close()
            .unwrap();
        let id = crate::making::read(&store).unwrap().unwrap().graph_id;
        let designs = Designs::new(
            real(),
            root.clone(),
            Settings {
                read_only: false,
                max_open: 8,
                idle: None,
            },
        );
        let door = Door::new(designs.clone(), &hosted("127.0.0.1:0"));
        let ask = |path: &str| {
            Request::builder()
                .method("POST")
                .uri(path)
                .header(http::header::HOST, "localhost")
                .header(http::header::CONTENT_TYPE, "application/json")
                .header(http::header::ACCEPT, "application/json, text/event-stream")
                .body(Full::new(Bytes::from_static(br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"door","version":"0"}}}"#)))
                .unwrap()
        };
        let address = format!("/g/{id}/");
        assert_eq!(door.answer(ask(&address)).await.status(), StatusCode::OK);
        assert_eq!(designs.opens(), 1);
        let ended = door.end_sessions().await;
        assert_eq!(ended.total, 1, "the one session opened");
        assert_eq!(ended.by_address.get(&id), Some(&1));
        let all = designs
            .close_all(
                tokio::time::Instant::now() + crate::stopping::CLOSE_BOUND,
                &ended.by_address,
            )
            .await;
        assert_eq!(all.designs, 1);
        assert!(all.still_held.is_empty(), "{all:?}");
        for path in [address.as_str(), "/g/ffffffffffffffff/", "/g/has.a.dot/"] {
            let refused = door.answer(ask(path)).await;
            assert_eq!(refused.status(), StatusCode::SERVICE_UNAVAILABLE, "{path}");
            assert_eq!(refused.headers()[http::header::RETRY_AFTER], "5", "{path}");
            let named = design_named(path).unwrap().to_string();
            assert_eq!(
                read_text(refused).await,
                format!(
                    "flo2-core could not serve design '{named}' right now: this server is stopping. Try again in a \
                     few seconds, when it or its replacement is up.\n"
                )
            );
        }
        assert_eq!(
            door.answer(ask("/g/../")).await.status(),
            StatusCode::NOT_FOUND,
            "a path is not a design, stopping or not"
        );
        assert_eq!(designs.opens(), 1, "nothing was opened after the stop");
        // The store was closed: another process may take it.
        let taken = store::Store::open(
            &store::Place::Folder(store),
            &callpath::key_spaces(),
            store::OpenMode::OpenExisting,
        );
        assert!(taken.is_ok(), "the store was let go: {taken:?}");
        taken.unwrap().close().unwrap();
        std::fs::remove_dir_all(&root).unwrap();
    }
}
