//! The door (detailed design 13, file `door.rs`): hosted, the program listens over HTTP and hands each request to the
//! protocol service, rmcp's streamable HTTP service, one service and one table of sessions for the whole program
//! (choice R3).
//!
//! Build 7 of 8, step 1, builds the listener and the service, and stops there:
//!
//! - it listens on the address `--http` names, bound as given, as reflow2 binds it, and says so in reflow2's line,
//!   `serving over HTTP at http://<address>/`, with the port it took. Loopback is what the operator names, as flo2.io
//!   names `127.0.0.1:8900`; a port alone is refused, as reflow2 refuses it;
//! - every request goes to the one protocol service, with rmcp's own settings as reflow2 has them. Until the door's
//!   layers come (step 3), rmcp's own checks stand in for two of them, set from the same flags: the host names
//!   (the loopback names and each `--http-allow-host`), and the size (`--http-max-request-bytes`);
//! - no design is found or opened: the folder of designs comes with step 2. So every opening, listing and call is
//!   refused, saying the address it came to and the step that brings it, and nothing is read or written. A request
//!   is never dropped, and nothing answers as if a design were there.
//!
//! The design for each call is to be the one its request's address names, carried to the call in the request
//! (section 3, "Sessions and the protocol library"). rmcp 3.12.1 hands each message the HTTP request it came in,
//! the extensions a layer in front of it added included; the refusal reads the address from there, which is how
//! step 2 reads the design's hold.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use rmcp::ErrorData;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, DiscoverResult, InitializeRequestParams,
    InitializeResult, ListToolsResult, PaginatedRequestParams,
};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};

use crate::command::DEFAULT_MAX_REQUEST_BYTES;
use crate::session::CallerRule;

/// The host names a request may always be sent to: the loopback names, which rmcp and reflow2 allow by default.
const LOOPBACK: [&str; 3] = ["localhost", "127.0.0.1", "::1"];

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

/// Listen, say where, and answer every request until the first stop signal. Nothing is open, so a stop has nothing
/// to let finish or to close: the grace and the second signal come with build 7's eighth step.
pub async fn serve(hosted: Hosted<'_>) -> Result<(), String> {
    eprintln!("{}", hosted.caller.banner());
    let listener = bind(hosted.http).await?;
    let bound = listener
        .local_addr()
        .map_or_else(|_| hosted.http.to_string(), |a| a.to_string());
    for line in operator_lines(&hosted, &bound) {
        eprintln!("{line}");
    }
    let service = protocol_service(hosted.allow_hosts, hosted.max_request_bytes);
    let stop = crate::stopping::signal();
    tokio::pin!(stop);
    loop {
        tokio::select! {
            () = &mut stop => return Ok(()),
            accepted = listener.accept() => {
                let (stream, _) =
                    accepted.map_err(|e| format!("failed to accept an HTTP connection: {e}"))?;
                let service = hyper_util::service::TowerToHyperService::new(service.clone());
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
        "flo2-core: the designs under {} are not served yet{}. This is build 7 of 8, step 1: the program listens \
         and meets every request with a refusal that names the step that brings it; finding a design in the \
         folder comes with step 2. Read now, for the steps to come: at most {} designs open at once, {}, {} \
         calls at once, a call's time of {}, and a stop's grace of {}.",
        hosted.root.display(),
        if hosted.read_only {
            ", and will be served for reading only"
        } else {
            ""
        },
        hosted.max_open,
        if hosted.idle.is_zero() {
            "never closed for idleness".to_string()
        } else {
            format!("each closed after {} unused", describe(hosted.idle))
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
/// sessions, and the host names and the size set from the flags.
fn protocol_service(
    allow_hosts: &[String],
    max_request_bytes: usize,
) -> StreamableHttpService<NotYet, LocalSessionManager> {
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
        || Ok(NotYet),
        Arc::new(LocalSessionManager::default()),
        config,
    )
}

/// The refusal of every request before a design can be found, naming the `address` it came to.
pub fn not_served_yet(address: &str) -> String {
    format!(
        "This server does not serve designs over HTTP yet. flo2-core's build 7 of 8 is under way: its first step \
         listens and replies, and finding the design that the address {address} names, in the folder \
         --registry-root names, comes with its second. Nothing was read and nothing was written."
    )
}

/// The address a request came to, read from the HTTP request rmcp hands the message.
fn address_of(context: &RequestContext<RoleServer>) -> String {
    context
        .extensions
        .get::<http::request::Parts>()
        .map_or_else(
            || "of this request".to_string(),
            |parts| parts.uri.path().to_string(),
        )
}

/// The protocol service's answer while no design can be found: every request that would reach a design refused.
#[derive(Debug, Clone, Copy)]
struct NotYet;

impl rmcp::ServerHandler for NotYet {
    async fn initialize(
        &self,
        _request: InitializeRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<InitializeResult, ErrorData> {
        Err(ErrorData::invalid_request(
            not_served_yet(&address_of(&context)),
            None,
        ))
    }

    async fn discover(
        &self,
        context: RequestContext<RoleServer>,
    ) -> Result<DiscoverResult, ErrorData> {
        Err(ErrorData::invalid_request(
            not_served_yet(&address_of(&context)),
            None,
        ))
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Err(ErrorData::invalid_request(
            not_served_yet(&address_of(&context)),
            None,
        ))
    }

    async fn call_tool(
        &self,
        _request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        Ok(CallToolResponse::from(
            callpath::reply::refused_before_running(not_served_yet(&address_of(&context))),
        ))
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
    fn the_operator_is_told_where_it_listens_and_what_it_serves_yet() {
        let lines = operator_lines(&hosted("127.0.0.1:0"), "127.0.0.1:41234");
        assert_eq!(
            lines,
            [
                "flo2-core: serving over HTTP at http://127.0.0.1:41234/ — address a design as /g/<graph_id>/."
                    .to_string(),
                "flo2-core: the designs under /srv/designs are not served yet. This is build 7 of 8, step 1: the \
                 program listens and meets every request with a refusal that names the step that brings it; \
                 finding a design in the folder comes with step 2. Read now, for the steps to come: at most 64 \
                 designs open at once, each closed after 15m unused, 128 calls at once, a call's time of 5m, and a \
                 stop's grace of 5s."
                    .to_string(),
            ]
        );

        let mut wide = hosted("0.0.0.0:0");
        wide.max_request_bytes = 16 * 1024 * 1024 + 512 * 1024;
        wide.idle = Duration::ZERO;
        wide.read_only = true;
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
        assert!(lines[3].contains("not served yet, and will be served for reading only."));
        assert!(lines[3].contains("never closed for idleness"));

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
    fn the_refusal_names_the_address_and_the_step() {
        assert_eq!(
            not_served_yet("/g/0123456789abcdef/"),
            "This server does not serve designs over HTTP yet. flo2-core's build 7 of 8 is under way: its first \
             step listens and replies, and finding the design that the address /g/0123456789abcdef/ names, in the \
             folder --registry-root names, comes with its second. Nothing was read and nothing was written."
        );
    }
}
