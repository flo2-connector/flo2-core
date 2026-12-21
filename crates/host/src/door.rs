//! The door (detailed design 13, file `door.rs`): hosted, the program listens over HTTP, finds the design each
//! request's address names, holds it for the request, and hands the request to the protocol service, rmcp's
//! streamable HTTP service, one service and one table of sessions for the whole program (choice R3).
//!
//! Build 7 of 8, step 1, built the listener and the service. Step 2 finds and holds the designs:
//!
//! - it listens on the address `--http` names, bound as given, as reflow2 binds it, and says so in reflow2's line,
//!   `serving over HTTP at http://<address>/`, with the port it took. Loopback is what the operator names, as flo2.io
//!   names `127.0.0.1:8900`; a port alone is refused, as reflow2 refuses it;
//! - a request at `/g/<graph_id>/` (or `/g/<graph_id>`, or a path below it) is a request to that design. The design
//!   is found in the folder by its identity file (`folder.rs`), opened if it is not open, and held for the request
//!   (`designs.rs`); one it cannot be handed is answered 404 or 503, in reflow2's words, without reaching rmcp;
//! - the hold travels in the request's extensions. rmcp 3.12.1 hands each message the HTTP request it came in, the
//!   extensions a layer in front of it added included, so a call reads its design from there, and keeps the hold
//!   until `callpath` has handed back its reply (choice R4). Anything else lets it go when rmcp has answered;
//! - any other path is answered 404, saying how a design is addressed and listing no design (interface 12, decided
//!   on 2026-12-02);
//! - until the door's own layers come (step 3), rmcp's own checks stand in for two of them, set from the same
//!   flags: the host names (the loopback names and each `--http-allow-host`), and the size
//!   (`--http-max-request-bytes`). They run in rmcp, after the design is held. The probes, `/healthz` and
//!   `/readyz`, are refused naming step 3.

use std::convert::Infallible;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use bytes::Bytes;
use callpath::session::{Connection, Counts, Increments};
use callpath::{Program, Stage};
use http::{Request, Response, StatusCode};
use http_body_util::{BodyExt as _, Full, combinators::BoxBody};
use rmcp::ErrorData;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, InitializeRequestParams, InitializeResult,
    ListToolsResult, PaginatedRequestParams,
};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};

use crate::command::DEFAULT_MAX_REQUEST_BYTES;
use crate::designs::{Designs, Hold, Settings};
use crate::session::CallerRule;

/// The host names a request may always be sent to: the loopback names, which rmcp and reflow2 allow by default.
const LOOPBACK: [&str; 3] = ["localhost", "127.0.0.1", "::1"];

/// What every answer of the door and of rmcp is.
type Answer = Response<BoxBody<Bytes, Infallible>>;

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
    /// How long a stop lets requests finish (`--shutdown-grace`).
    pub grace: Duration,
}

/// The listener on `http`, bound exactly as given, as reflow2 binds it; a failure in reflow2's shape, the address
/// and then what the system said (`main.rs`, `serve_http`, through `anyhow`'s report). So a port alone, which names
/// no host, is refused, as in reflow2: loopback is listened on when the operator names it.
pub async fn bind(http: &str) -> Result<tokio::net::TcpListener, String> {
    tokio::net::TcpListener::bind(http)
        .await
        .map_err(|e| format!("could not bind {http}\n\nCaused by:\n    {e}"))
}

/// Say what is under the folder, listen, say where, and answer every request until the first stop signal. The
/// grace and the second signal come with build 7's eighth step: until then the first signal ends the program, and
/// each store still open is let go as the process ends.
pub async fn serve(hosted: Hosted<'_>, program: Arc<Program>) -> Result<(), String> {
    // reflow2's order: what is under the folder, how it is served, the caller rule, then the listener's lines.
    for line in crate::folder::startup_lines(hosted.root) {
        eprintln!("{line}");
    }
    eprintln!("{}", how_designs_are_held(&hosted));
    eprintln!("{}", hosted.caller.banner());
    let listener = bind(hosted.http).await?;
    let bound = listener
        .local_addr()
        .map_or_else(|_| hosted.http.to_string(), |a| a.to_string());
    for line in operator_lines(&hosted, &bound) {
        eprintln!("{line}");
    }
    let door = Door {
        designs: Designs::new(
            hosted.root.to_path_buf(),
            Settings {
                read_only: hosted.read_only,
                max_open: hosted.max_open,
                idle: (!hosted.idle.is_zero()).then_some(hosted.idle),
            },
        ),
        protocol: protocol_service(
            program,
            hosted.read_only,
            hosted.allow_hosts,
            hosted.max_request_bytes,
        ),
    };
    let stop = crate::stopping::signal();
    tokio::pin!(stop);
    loop {
        tokio::select! {
            () = &mut stop => return Ok(()),
            accepted = listener.accept() => {
                let (stream, _) =
                    accepted.map_err(|e| format!("failed to accept an HTTP connection: {e}"))?;
                let door = door.clone();
                let service = hyper::service::service_fn(move |request| {
                    let door = door.clone();
                    async move { Ok::<_, Infallible>(door.answer(request).await) }
                });
                // One task for each connection, so a slow client holds up no other, as in reflow2.
                tokio::spawn(async move {
                    let _ = hyper::server::conn::http1::Builder::new()
                        .serve_connection(hyper_util::rt::TokioIo::new(stream), service)
                        .await;
                });
            }
        }
    }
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
        "flo2-core: this is build 7 of 8, step 2: each design under {} is found by its identity file, opened when \
         a request names it{}, and held until each reply it is giving has been handed back. The probes and the \
         door's own checks come with step 3, the gateway's metadata with step 4, and the stop with its grace with \
         step 8. Read now, for the steps to come: {} calls at once, a call's time of {}, and a stop's grace of {}.",
        hosted.root.display(),
        if hosted.read_only {
            ", served for reading only"
        } else {
            ""
        },
        hosted.calls_at_once,
        describe(hosted.call_time),
        describe(hosted.grace)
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

/// The one protocol service of the program: rmcp's streamable HTTP service with its own settings, its one table of
/// sessions, and the host names and the size set from the flags. Each session it opens is served by a handler of
/// its own, which reads each request's design from the request.
fn protocol_service(
    program: Arc<Program>,
    read_only: bool,
    allow_hosts: &[String],
    max_request_bytes: usize,
) -> StreamableHttpService<OnADesign, LocalSessionManager> {
    // Extended, never replaced, so naming a host cannot lock out the loopback names, as in reflow2.
    let hosts: Vec<String> = LOOPBACK
        .iter()
        .map(|h| (*h).to_string())
        .chain(allow_hosts.iter().cloned())
        .collect();
    let config = StreamableHttpServerConfig::default()
        .with_allowed_hosts(hosts)
        .with_max_request_body_bytes(max_request_bytes);
    StreamableHttpService::new(
        move || Ok(OnADesign::new(Arc::clone(&program), read_only)),
        Arc::new(LocalSessionManager::default()),
        config,
    )
}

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

/// The answer to a probe before the probes are built.
fn probe_not_yet(path: &str) -> String {
    format!(
        "flo2-core does not answer {path} yet. flo2-core's build 7 of 8 is under way: the probes that say whether \
         the program is alive and ready come with its third step. Nothing was read and nothing was written.\n"
    )
}

/// The program's answer to every HTTP request: the design held, then rmcp.
#[derive(Clone)]
struct Door {
    designs: Designs,
    protocol: StreamableHttpService<OnADesign, LocalSessionManager>,
}

impl std::fmt::Debug for Door {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Door")
            .field("designs", &self.designs)
            .finish_non_exhaustive()
    }
}

impl Door {
    async fn answer<B>(&self, mut request: Request<B>) -> Answer
    where
        B: hyper::body::Body + Send + 'static,
        B::Error: std::fmt::Display,
    {
        let path = request.uri().path().to_string();
        if path == "/healthz" || path == "/readyz" {
            return text(StatusCode::NOT_IMPLEMENTED, probe_not_yet(&path));
        }
        let Some(id) = design_named(&path) else {
            return text(StatusCode::NOT_FOUND, no_address(&path));
        };
        match self.designs.hold(id).await {
            Ok(hold) => {
                request.extensions_mut().insert(hold.clone());
                let answer = self.protocol.handle(request).await;
                // Anything but a call lets its design go when rmcp has answered; a call keeps the clone rmcp
                // handed it until its reply has been handed back.
                drop(hold);
                answer
            }
            Err(refusal) => {
                let status = StatusCode::from_u16(refusal.status())
                    .unwrap_or(StatusCode::SERVICE_UNAVAILABLE);
                let mut answer = text(status, refusal.text(id));
                if let Some(wait) = refusal.retry_after() {
                    answer
                        .headers_mut()
                        .insert(http::header::RETRY_AFTER, http::HeaderValue::from(wait));
                }
                answer
            }
        }
    }
}

/// The hold the door put in the request a message came in.
fn hold_of(context: &RequestContext<RoleServer>) -> Option<Hold> {
    context
        .extensions
        .get::<http::request::Parts>()
        .and_then(|parts| parts.extensions.get::<Hold>())
        .cloned()
}

/// Said when a message reaches a session without the hold the door gives every request it hands on.
const NO_HOLD: &str = "this request reached the protocol service without the design its address names, which the \
     door hands every request it lets through. Nothing was read and nothing was written. Send it again.";

/// One session on the program, hosted: the connection's facts, kept while it lasts, and each request's design read
/// from the request (interface 9, section 2). Made by rmcp for each session it opens, and, in the protocol version
/// where each call stands alone, for each request.
#[derive(Debug, Clone)]
struct OnADesign {
    program: Arc<Program>,
    connection: Arc<Mutex<Connection>>,
    counts: Arc<Counts>,
    /// The connection's memory of the increment: made empty here, handed with every call, dropped with the session.
    /// `host` does not look inside it.
    increments: Increments,
}

impl OnADesign {
    fn new(program: Arc<Program>, read_only: bool) -> Self {
        Self {
            program,
            connection: Arc::new(Mutex::new(crate::session::hosted(read_only))),
            counts: Arc::new(Counts::default()),
            increments: Increments::default(),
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

impl rmcp::ServerHandler for OnADesign {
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
        let Some(hold) = hold_of(&context) else {
            return Ok(CallToolResponse::from(
                callpath::reply::refused_before_running(NO_HOLD.to_string()),
            ));
        };
        let meta = request
            .meta
            .as_ref()
            .map_or_else(|| context.meta.0.0.clone(), |m| m.0.0.clone());
        // The caller's word, as on a person's own machine, until the gateway's metadata is read (step 4).
        let facts = crate::session::facts_on_own_machine(Some(&meta))
            .with_increments(self.increments.clone());
        // The call's stop signal is raised when rmcp cancels the call, as on a person's own machine (`local.rs`).
        let stop = facts.stop.clone();
        let cancelled = context.ct.clone();
        let watching = tokio::spawn(async move {
            cancelled.cancelled().await;
            stop.raise();
        });
        // The context carries the request, and with it a clone of the hold: let go here, so the call's own clone is
        // the one that keeps the design until the reply is handed back.
        drop(context);
        let connection = self.connection();
        let program = Arc::clone(&self.program);
        let counts = Arc::clone(&self.counts);
        let name = request.name.to_string();
        let args = request.arguments;
        // `graph` is synchronous: a call runs on the blocking pool, holding its design until it has answered.
        let answer = tokio::task::spawn_blocking(move || {
            #[cfg(debug_assertions)]
            held_longer_for_a_test(&name, &hold);
            let ready = match program.prepare(&name, args, &connection, &counts) {
                Stage::Ready(ready) => ready,
                Stage::Answered(answer) => return answer,
            };
            let id_before = hold.design().id();
            let answer = program.run(hold.design(), ready, &facts);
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
/// `REFLOW2_TEST_OPEN_DELAY`): `FLO2_CORE_TEST_CALL_DELAY=<tool>=<milliseconds>`. A release build has no such seam.
#[cfg(debug_assertions)]
fn held_longer_for_a_test(tool: &str, hold: &Hold) {
    let Ok(spec) = std::env::var("FLO2_CORE_TEST_CALL_DELAY") else {
        return;
    };
    let delay = spec.split(',').find_map(|one| {
        let (name, ms) = one.split_once('=')?;
        (name.trim() == tool)
            .then(|| ms.trim().parse::<u64>().ok())
            .flatten()
    });
    if let Some(ms) = delay {
        eprintln!(
            "flo2-core: a test holds `{tool}` on design {} for {ms} ms.",
            hold.id()
        );
        std::thread::sleep(Duration::from_millis(ms));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            grace: Duration::from_secs(5),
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
                "flo2-core: this is build 7 of 8, step 2: each design under /srv/designs is found by its identity \
                 file, opened when a request names it, and held until each reply it is giving has been handed \
                 back. The probes and the door's own checks come with step 3, the gateway's metadata with step 4, \
                 and the stop with its grace with step 8. Read now, for the steps to come: 128 calls at once, a \
                 call's time of 5m, and a stop's grace of 5s."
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
        assert!(probe_not_yet("/readyz").contains("come with its third step"));
    }
}
