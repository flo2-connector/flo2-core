//! The two addresses that say whether the program is alive and ready (detailed design 13, file `probes.rs`; the
//! first layer of interface 12, section 5).
//!
//! Drawn from reflow2 0.105.0's `readiness.rs` and `file_handles.rs`, with their words and their headers:
//!
//! - `GET /healthz` answers 200 `alive` while the program serves HTTP at all;
//! - `GET /readyz` answers 200 `ready: the design is served`, as reflow2 answers it for a folder of designs, which
//!   is ready when it is up; then a second line, the files open now against the open-file limit, and the same two
//!   numbers in the headers `x-reflow2-open-files` and `x-reflow2-open-file-limit`, for a monitor to alarm on. The
//!   container's health check asks `/readyz`, so its first line and its status are reflow2's;
//! - only GET and HEAD are probes. Any other method at these paths goes on through the door's layers, as in
//!   reflow2, so the exemption is exactly as wide as the two read-only answers;
//! - they are answered first, in front of the host gate: an orchestrator probes by an address no allowlist names,
//!   and neither answer says anything of a design.
//!
//! One line is added, the third of `/readyz`: the views held on every open design and how long the oldest has been
//! held (interface 1, section 7; detailed design 13, section 3), so the limit on how long a view may be held can be
//! set from what is seen.

use std::convert::Infallible;
use std::time::Duration;

use bytes::Bytes;
use http::{HeaderValue, Method, Response, StatusCode};
use http_body_util::{BodyExt as _, Full, combinators::BoxBody};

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

/// The answer to a probe at `path`, which [`is_a_probe`] said is one.
pub async fn answer(path: &str, designs: &Designs) -> Answer {
    if path == LIVE_PATH {
        return plain(StatusCode::OK, "alive\n".to_string());
    }
    let (open, limit) = headroom();
    let (views, oldest) = designs.views().await;
    ready(open, limit, views, oldest)
}

/// What `/readyz` answers: its first line as reflow2 says it, the open-file headroom as a second line and as two
/// headers, and the views held as a third.
fn ready(open: Option<u64>, limit: Option<u64>, views: usize, oldest: Option<Duration>) -> Answer {
    let body = format!(
        "ready: the design is served\n{}\n{}\n",
        headroom_line(open, limit),
        views_line(views, oldest)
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

/// The files this process has open now, and its soft open-file limit, each `None` where it is not known here.
fn headroom() -> (Option<u64>, Option<u64>) {
    (open_file_count(), file_limit())
}

/// How many files this process has open now, or `None` where that cannot be counted without guessing (anywhere
/// but Linux), as reflow2 counts them.
fn open_file_count() -> Option<u64> {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        // The listing holds one handle of its own while it is read; it is not one the program keeps.
        let n = std::fs::read_dir("/proc/self/fd").ok()?.count() as u64;
        Some(n.saturating_sub(1))
    }
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    {
        None
    }
}

/// The process's soft open-file limit, `u64::MAX` for unlimited, as reflow2 reads it (`getrlimit`).
fn file_limit() -> Option<u64> {
    #[cfg(unix)]
    {
        let limit = rustix::process::getrlimit(rustix::process::Resource::Nofile);
        Some(limit.current.unwrap_or(u64::MAX))
    }
    #[cfg(not(unix))]
    {
        None
    }
}

/// A limit as a person reads it.
fn count(n: u64) -> String {
    if n == u64::MAX {
        "unlimited".to_string()
    } else {
        n.to_string()
    }
}

/// The line `/readyz` adds: the files open now against the limit (reflow2's `headroom_line`).
fn headroom_line(open: Option<u64>, limit: Option<u64>) -> String {
    match (open, limit) {
        (Some(open), Some(limit)) if limit != u64::MAX => format!(
            "open files: {open} of {limit} allowed ({} left)",
            limit.saturating_sub(open)
        ),
        (Some(open), _) => format!("open files: {open}, with no open-file limit"),
        (None, Some(limit)) => format!(
            "open files: unknown on this platform (the open-file limit is {})",
            count(limit)
        ),
        (None, None) => {
            "open files: unknown on this platform, and there is no open-file limit to read"
                .to_string()
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;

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
    fn readyz_says_ready_then_the_open_file_headroom_in_reflow2s_words_and_headers_then_the_views()
    {
        let answer = ready(Some(1013), Some(1024), 0, None);
        assert_eq!(answer.status(), StatusCode::OK);
        assert_eq!(answer.headers()[OPEN_FILES_HEADER], "1013");
        assert_eq!(answer.headers()[OPEN_FILE_LIMIT_HEADER], "1024");
        assert_eq!(answer.headers()[http::header::CACHE_CONTROL], "no-store");
        assert_eq!(answer.headers()["x-content-type-options"], "nosniff");
        assert_eq!(
            body_of(answer),
            "ready: the design is served\nopen files: 1013 of 1024 allowed (11 left)\nviews held: 0\n"
        );
        let answer = ready(None, Some(u64::MAX), 3, Some(Duration::from_millis(1500)));
        assert_eq!(answer.headers()[OPEN_FILES_HEADER], "unknown");
        assert_eq!(answer.headers()[OPEN_FILE_LIMIT_HEADER], "unlimited");
        assert_eq!(
            body_of(answer),
            "ready: the design is served\nopen files: unknown on this platform (the open-file limit is \
             unlimited)\nviews held: 3, the oldest for 1.5 s\n"
        );
        assert_eq!(
            headroom_line(Some(7), Some(u64::MAX)),
            "open files: 7, with no open-file limit"
        );
        assert_eq!(
            headroom_line(None, None),
            "open files: unknown on this platform, and there is no open-file limit to read"
        );
    }

    #[cfg(any(target_os = "linux", target_os = "android"))]
    #[test]
    fn on_linux_the_files_this_process_holds_are_counted_against_its_limit() {
        let (open, limit) = headroom();
        let open = open.expect("Linux counts /proc/self/fd");
        let limit = limit.expect("Linux has an open-file limit");
        assert!(open > 0 && open <= limit, "{open} of {limit}");
    }
}
