//! The two addresses that say whether the program is alive and ready (detailed design 13, file `probes.rs`; the
//! first layer of interface 12, section 5).
//!
//! Drawn from reflow2 0.105.0's `readiness.rs` and `file_handles.rs`, with their words and their headers:
//!
//! - `GET /healthz` answers 200 `alive` while the program serves HTTP at all;
//! - `GET /readyz` answers 200 `ready: the design is served`, as reflow2 answers it for a folder of designs, which
//!   is ready when it is up; then a second line, the files open now against the open-file limit (`files.rs`), and
//!   the same two numbers in the headers `x-reflow2-open-files` and `x-reflow2-open-file-limit`, for a monitor to
//!   alarm on. The container's health check asks `/readyz`, so its first line and its status are reflow2's;
//! - only GET and HEAD are probes. Any other method at these paths goes on through the door's layers, as in
//!   reflow2, so the exemption is exactly as wide as the two read-only answers;
//! - they are answered first, in front of the host gate: an orchestrator probes by an address no allowlist names,
//!   and neither answer says anything of a design.
//!
//! Two lines are added to `/readyz` (interface 1, section 7; detailed design 13, section 3), so that the limits can be
//! set, and watched, from what is seen: the third, the views held on every open design and how long the oldest has
//! been held; and the fourth, the designs open, the calls being answered and the requests waiting for room, each
//! against its limit, and the memory the stores share against its own.

use std::convert::Infallible;
use std::time::Duration;

use bytes::Bytes;
use http::{HeaderValue, Method, Response, StatusCode};
use http_body_util::{BodyExt as _, Full, combinators::BoxBody};

use crate::below::Below;
use crate::designs::Designs;

/// The readiness address: 200 while the designs are served.
pub const READY_PATH: &str = "/readyz";
/// The liveness address: 200 while the program serves HTTP.
pub const LIVE_PATH: &str = "/healthz";

/// The header `/readyz` carries the count of open files in: a number, or `unknown` where it cannot be counted.
pub const OPEN_FILES_HEADER: &str = "x-reflow2-open-files";
/// The header `/readyz` carries the soft open-file limit in: a number, `unlimited`, or `unknown`.
pub const OPEN_FILE_LIMIT_HEADER: &str = "x-reflow2-open-file-limit";

/// What every answer of the door is.
type Answer = Response<BoxBody<Bytes, Infallible>>;

/// Whether a request of `method` to `path` is a probe.
pub fn is_a_probe(method: &Method, path: &str) -> bool {
    matches!(*method, Method::GET | Method::HEAD) && (path == READY_PATH || path == LIVE_PATH)
}

/// What the fourth line of `/readyz` says of the limits a hosted program is started with: each count now, and its
/// limit.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// The designs with a place in the table.
    pub designs: (usize, usize),
    /// The requests given room and not yet answered.
    pub calls: (usize, usize),
    /// The requests waiting for room.
    pub waiting: usize,
    /// The bytes every open store shares.
    pub stores: (usize, usize),
}

/// The answer to a probe at `path`, which [`is_a_probe`] said is one. `calls` is the requests given room now, how many
/// may be, and how many wait for it.
pub async fn answer<B: Below>(
    path: &str,
    designs: &Designs<B>,
    calls: (usize, usize, usize),
) -> Answer {
    if path == LIVE_PATH {
        return plain(StatusCode::OK, "alive\n".to_string());
    }
    let (open, limit) = crate::files::headroom();
    let (views, oldest) = designs.views().await;
    let memory = designs.below().memory_in_use();
    let limits = Limits {
        designs: designs.places().await,
        calls: (calls.0, calls.1),
        waiting: calls.2,
        stores: (memory.in_use, memory.limit),
    };
    ready(open, limit, views, oldest, limits)
}

/// What `/readyz` answers: its first line as reflow2 says it, the open-file headroom as a second line and as two
/// headers, the views held as a third, and what is used of each limit as a fourth.
fn ready(
    open: Option<u64>,
    limit: Option<u64>,
    views: usize,
    oldest: Option<Duration>,
    limits: Limits,
) -> Answer {
    let body = format!(
        "ready: the design is served\n{}\n{}\n{}\n",
        crate::files::headroom_line(open, limit),
        views_line(views, oldest),
        limits_line(limits)
    );
    let number = |n: Option<u64>| match n {
        Some(u64::MAX) => "unlimited".to_string(),
        Some(n) => n.to_string(),
        None => "unknown".to_string(),
    };
    let mut answer = plain(StatusCode::OK, body);
    for (name, value) in [
        (OPEN_FILES_HEADER, number(open)),
        (OPEN_FILE_LIMIT_HEADER, number(limit)),
    ] {
        if let Ok(value) = HeaderValue::from_str(&value) {
            answer.headers_mut().insert(name, value);
        }
    }
    answer
}

/// A probe's answer: plain text that no client may sniff into anything else, and that no cache may keep, since it
/// is about now (reflow2's `plain`).
fn plain(status: StatusCode, body: String) -> Answer {
    let mut answer = Response::new(Full::new(Bytes::from(body)).boxed());
    *answer.status_mut() = status;
    let headers = answer.headers_mut();
    headers.insert(
        http::header::CONTENT_TYPE,
        HeaderValue::from_static("text/plain; charset=utf-8"),
    );
    headers.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        http::header::CACHE_CONTROL,
        HeaderValue::from_static("no-store"),
    );
    answer
}

/// The line flo2-core adds: the views held on every open design, and how long the oldest has been held.
fn views_line(views: usize, oldest: Option<Duration>) -> String {
    match oldest {
        Some(age) if views > 0 => format!(
            "views held: {views}, the oldest for {:.1} s",
            age.as_secs_f64()
        ),
        _ => format!("views held: {views}"),
    }
}

/// The second line flo2-core adds: what is used now of each limit the program was started with.
fn limits_line(limits: Limits) -> String {
    const MIB: usize = 1024 * 1024;
    format!(
        "designs open: {} of {}; calls being answered: {} of {}, {} waiting for room; memory the stores share: {} of \
         {} MiB",
        limits.designs.0,
        limits.designs.1,
        limits.calls.0,
        limits.calls.1,
        limits.waiting,
        limits.stores.0.div_ceil(MIB),
        limits.stores.1 / MIB
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMITS: Limits = Limits {
        designs: (3, 64),
        calls: (12, 128),
        waiting: 1,
        stores: (5 * 1024 * 1024 + 1, 128 * 1024 * 1024),
    };
    const LIMITS_LINE: &str = "designs open: 3 of 64; calls being answered: 12 of 128, 1 waiting for room; memory the \
                               stores share: 6 of 128 MiB\n";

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
    fn only_get_and_head_at_the_two_addresses_are_probes() {
        assert!(is_a_probe(&Method::GET, "/healthz"));
        assert!(is_a_probe(&Method::HEAD, "/readyz"));
        assert!(!is_a_probe(&Method::POST, "/readyz"));
        assert!(!is_a_probe(&Method::GET, "/readyz/"));
        assert!(!is_a_probe(&Method::GET, "/g/healthz"));
    }

    #[test]
    fn readyz_says_ready_then_the_open_file_headroom_in_reflow2s_words_and_headers_then_what_is_held()
     {
        let answer = ready(Some(1013), Some(1024), 0, None, LIMITS);
        assert_eq!(answer.status(), StatusCode::OK);
        assert_eq!(answer.headers()[OPEN_FILES_HEADER], "1013");
        assert_eq!(answer.headers()[OPEN_FILE_LIMIT_HEADER], "1024");
        assert_eq!(answer.headers()[http::header::CACHE_CONTROL], "no-store");
        assert_eq!(answer.headers()["x-content-type-options"], "nosniff");
        assert_eq!(
            body_of(answer),
            "ready: the design is served\nopen files: 1013 of 1024 allowed (11 left)\nviews held: 0\n".to_string()
                + LIMITS_LINE
        );
        let answer = ready(
            None,
            Some(u64::MAX),
            3,
            Some(Duration::from_millis(1500)),
            LIMITS,
        );
        assert_eq!(answer.headers()[OPEN_FILES_HEADER], "unknown");
        assert_eq!(answer.headers()[OPEN_FILE_LIMIT_HEADER], "unlimited");
        assert_eq!(
            body_of(answer),
            "ready: the design is served\nopen files: unknown on this platform (the open-file limit is \
             unlimited)\nviews held: 3, the oldest for 1.5 s\n"
                .to_string()
                + LIMITS_LINE
        );
    }
}
