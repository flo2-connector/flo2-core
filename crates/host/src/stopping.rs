//! The stop (detailed design 13, choice R6, file `stopping.rs`).
//!
//! On a person's own machine, as build 1 of 8 carries it: the first stop signal (SIGTERM or SIGINT), or the input
//! closing, ends the session and the design is closed. rmcp lets a call still running answer for up to 5 seconds
//! once the session's input has ended, then cancels it, which raises its stop signal (`local.rs`, since 2026-12-20).
//!
//! Hosted, since build 7 of 8, step 8, drawn from reflow2 0.105.0's `drain.rs` (`serve_until_stopped`) and the
//! second signal of its `main.rs` (`serve_http`, lines 3636-3642), with their order, their bounds and their words,
//! `flo2-core` where reflow2 names itself. The door runs it (`door.rs`, `serve`):
//!
//! 1. **No new connection is taken.** The listener is dropped, so a new connection is refused at once.
//! 2. **Each open connection finishes the exchange it is in, then closes**: an idle one now, one mid-request after
//!    its answer.
//! 3. **Requests in progress get up to the grace to finish** (`--shutdown-grace`, 5 seconds unless set). Every
//!    request that is not a GET is counted from its arrival until its answer's body has been sent ([`Work`]). A GET
//!    opens the event stream a session keeps open for as long as it lasts, so it is not waited for.
//! 4. **Every session and stream ends**: rmcp's cancellation of the whole service, which cancels each call still
//!    running, and so raises its stop signal, as a client's cancellation raises it (`door.rs`, `call_tool`). A read
//!    stops reading, and a write not committed writes nothing.
//! 5. **Every open design is closed**, once the requests still holding it have let it go, within [`CLOSE_BOUND`]
//!    (`designs.rs`, `close_all`). From then on a request that reaches a design is answered 503, "this server is
//!    stopping", in reflow2's words.
//! 6. **The program says what it did, and ends with 0** ([`Report`]).
//!
//! A second signal, at any point of this, ends the program at once with 1, saying so, without draining.
//!
//! The grace plus [`CLOSE_BOUND`] stays below the time a supervisor gives a program to stop: Docker's 10 seconds
//! unless set, Kubernetes' 30, systemd's 90.

use std::convert::Infallible;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use bytes::Bytes;
use http::Response;
use http_body_util::{BodyExt as _, combinators::BoxBody};
use tokio::sync::Notify;
use tokio::time::Instant;

/// How long closing may take once the grace is over: ending the sessions, and closing every design (reflow2's
/// `CLOSE_BOUND`).
pub const CLOSE_BOUND: Duration = Duration::from_secs(2);

/// End the program with `code`, now, running nothing of what a C++ library registered for a program's end.
///
/// A thread may still be opening or closing a store: the stop's own close, when a second signal comes or the time for
/// closing has run out. An ordinary exit takes RocksDB's own statics down under that thread, and the program then
/// ends by an abort ("pthread lock: Invalid argument") and not with its code. By itself that is rare, 3 of 529 ends
/// by a second signal under use; with the process held for a second after its exit handlers, 121 of 123, and 0 of 126
/// ended this way (root cause of 2026-12-28, in the design). Everything committed is on the disk before it is
/// answered, and the system lets the files' locks go.
pub fn end_now(code: u8) -> ! {
    use std::io::Write as _;
    let _ = std::io::stdout().flush();
    #[cfg(unix)]
    signal_hook::low_level::exit(i32::from(code));
    #[cfg(not(unix))]
    std::process::exit(i32::from(code));
}

/// Wait for the first stop signal, on a person's own machine.
pub async fn signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut term) => {
                tokio::select! {
                    _ = term.recv() => {}
                    _ = tokio::signal::ctrl_c() => {}
                }
            }
            Err(_) => {
                let _ = tokio::signal::ctrl_c().await;
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

/// The stop signals, hosted: SIGTERM and SIGINT, each taken from the moment this is made, so neither the first
/// nor a second is missed between one wait and the next. Once made, a stop signal no longer ends the process by
/// itself: whoever waits on this decides what a stop means.
#[derive(Debug)]
pub struct Signals {
    #[cfg(unix)]
    taken: Option<(tokio::signal::unix::Signal, tokio::signal::unix::Signal)>,
}

impl Signals {
    /// Take SIGTERM and SIGINT now. When they cannot be taken, the operator is told, in reflow2's words, that a
    /// stop signal ends the program without draining.
    pub fn take() -> Self {
        #[cfg(unix)]
        {
            use tokio::signal::unix::{SignalKind, signal};
            let taken = match (
                signal(SignalKind::terminate()),
                signal(SignalKind::interrupt()),
            ) {
                (Ok(term), Ok(int)) => Some((term, int)),
                _ => {
                    eprintln!(
                        "flo2-core: WARNING — could not install the stop handlers, so a stop signal ends this server \
                         without draining."
                    );
                    None
                }
            };
            Self { taken }
        }
        #[cfg(not(unix))]
        {
            Self {}
        }
    }

    /// The next stop signal, by its name.
    pub async fn next(&mut self) -> &'static str {
        #[cfg(unix)]
        {
            match &mut self.taken {
                Some((term, int)) => tokio::select! {
                    _ = term.recv() => "SIGTERM",
                    _ = int.recv() => "SIGINT",
                },
                None => std::future::pending().await,
            }
        }
        #[cfg(not(unix))]
        {
            let _ = tokio::signal::ctrl_c().await;
            "Ctrl-C"
        }
    }

    /// Once the stop has begun: the next signal ends the program at once with 1, saying so (reflow2's `main.rs`,
    /// lines 3636-3642). The person at the terminal pressing Ctrl-C twice, or a supervisor that has decided.
    pub fn second_ends_at_once(mut self) {
        tokio::spawn(async move {
            let again = self.next().await;
            eprintln!("flo2-core: {again} while stopping — exiting now, without draining.");
            end_now(1);
        });
    }
}

/// What every answer of the door is.
type Answer = Response<BoxBody<Bytes, Infallible>>;

/// Work in progress, hosted: requests being answered and connections open (reflow2's `Work`). Clones share the
/// counts.
#[derive(Debug, Clone, Default)]
pub struct Work {
    counts: Arc<Counts>,
}

#[derive(Debug, Default)]
struct Counts {
    requests: AtomicUsize,
    connections: AtomicUsize,
    changed: Notify,
}

#[derive(Debug, Clone, Copy)]
enum Kind {
    Request,
    Connection,
}

impl Counts {
    fn of(&self, kind: Kind) -> &AtomicUsize {
        match kind {
            Kind::Request => &self.requests,
            Kind::Connection => &self.connections,
        }
    }
}

/// One unit of work, counted for as long as this is held.
#[derive(Debug)]
pub struct Held {
    counts: Arc<Counts>,
    kind: Kind,
}

impl Drop for Held {
    fn drop(&mut self) {
        self.counts.of(self.kind).fetch_sub(1, Ordering::SeqCst);
        self.counts.changed.notify_waiters();
    }
}

impl Work {
    fn hold(&self, kind: Kind) -> Held {
        self.counts.of(kind).fetch_add(1, Ordering::SeqCst);
        Held {
            counts: Arc::clone(&self.counts),
            kind,
        }
    }

    /// Count a request until what this returns is dropped.
    pub fn request(&self) -> Held {
        self.hold(Kind::Request)
    }

    /// Count a connection until what this returns is dropped.
    pub fn connection(&self) -> Held {
        self.hold(Kind::Connection)
    }

    /// Requests in progress now.
    pub fn requests(&self) -> usize {
        self.counts.requests.load(Ordering::SeqCst)
    }

    /// Connections open now.
    pub fn connections(&self) -> usize {
        self.counts.connections.load(Ordering::SeqCst)
    }

    /// Wait until no request is in progress, or the deadline passes. True when they all finished.
    pub async fn requests_done_by(&self, deadline: Instant) -> bool {
        self.none_by(Kind::Request, deadline).await
    }

    /// Wait until every connection has closed, or the deadline passes. True when they all closed.
    pub async fn connections_done_by(&self, deadline: Instant) -> bool {
        self.none_by(Kind::Connection, deadline).await
    }

    async fn none_by(&self, kind: Kind, deadline: Instant) -> bool {
        loop {
            // Listened for before the count is read, so a drop between the read and the wait is never missed.
            let changed = self.counts.changed.notified();
            tokio::pin!(changed);
            changed.as_mut().enable();
            if self.counts.of(kind).load(Ordering::SeqCst) == 0 {
                return true;
            }
            if tokio::time::timeout_at(deadline, changed).await.is_err() {
                return self.counts.of(kind).load(Ordering::SeqCst) == 0;
            }
        }
    }
}

/// `answer`, with `held` kept until its body has been sent or dropped: a call's reply travels in the body, after
/// the headers (reflow2's `Tracked`).
pub fn counted_until_sent(answer: Answer, held: Held) -> Answer {
    answer.map(|body| {
        body.map_frame(move |frame| {
            let _counted = &held;
            frame
        })
        .boxed()
    })
}

/// A duration as the flags take it (reflow2's `drain::describe`).
pub fn describe(d: Duration) -> String {
    let ms = d.as_millis();
    if !ms.is_multiple_of(1000) {
        format!("{ms}ms")
    } else if ms.is_multiple_of(60_000) && ms > 0 {
        format!("{}m", ms / 60_000)
    } else {
        format!("{}s", ms / 1000)
    }
}

/// The line said when the stop begins (reflow2's `serve_until_stopped`).
pub fn stopping_line(why: &str, in_flight: usize, grace: Duration) -> String {
    format!(
        "flo2-core: stopping ({why}) — no new connections; {in_flight} request(s) in progress get up to {} to finish.",
        describe(grace)
    )
}

/// What closing did (reflow2's `Closed`, with no export to write: flo2-core writes none).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Closed {
    /// Sessions ended.
    pub sessions: usize,
    /// Designs closed.
    pub designs: usize,
    /// Designs a request still held when closing ran out of time: they close as the process ends, with everything
    /// committed on disk (interface 1), not cleanly.
    pub still_held: Vec<String>,
    /// Designs no request held, whose close had begun and had not ended when the time ran out. They end the same way.
    pub not_finished: Vec<String>,
    /// Designs whose close failed; why was said when it did.
    pub failed: Vec<String>,
    /// Connections still open when closing ran out of time.
    pub connections_left: usize,
}

/// What a stop did, from the signal to the last design (reflow2's `Report`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// The signal.
    pub why: String,
    /// The grace work in progress was given.
    pub grace: Duration,
    /// Requests in progress when the stop began.
    pub in_flight: usize,
    /// Requests still running when the grace ran out, whose stop signals were raised.
    pub cut_off: usize,
    pub closed: Closed,
}

impl Report {
    /// What the operator reads on the error output, in reflow2's words.
    pub fn sentence(&self) -> String {
        let grace = describe(self.grace);
        let mut parts = vec![format!("flo2-core: stopped ({}).", self.why)];
        parts.push(match (self.in_flight, self.cut_off) {
            (0, _) => "No request was in progress.".to_string(),
            (n, 0) => format!("{n} request(s) in progress finished within the {grace} grace."),
            (n, cut) => format!(
                "{n} request(s) were in progress; {cut} were still running when the {grace} grace ran out and were \
                 cut off. Raise --shutdown-grace if that is too short."
            ),
        });
        if self.closed.sessions > 0 {
            parts.push(format!("{} session(s) ended.", self.closed.sessions));
        }
        if self.closed.designs > 0 {
            let bound = describe(CLOSE_BOUND);
            // The first in reflow2's words. A close that was slow, or failed, is not put down to a request.
            let not_clean: Vec<String> = [
                (
                    &self.closed.still_held,
                    format!("still held after {bound}, so closed as the process exits rather than cleanly"),
                ),
                (
                    &self.closed.not_finished,
                    format!(
                        "not finished closing after {bound}, though no request held it, so closed as the process \
                         exits rather than cleanly"
                    ),
                ),
                (&self.closed.failed, "could not be closed".to_string()),
            ]
            .into_iter()
            .filter(|(ids, _)| !ids.is_empty())
            .map(|(ids, what)| format!("; {what}: {}", ids.join(", ")))
            .collect();
            parts.push(if not_clean.is_empty() {
                format!(
                    "{} design(s) closed, every store released cleanly.",
                    self.closed.designs
                )
            } else {
                format!(
                    "{} design(s) closed{}.",
                    self.closed.designs,
                    not_clean.concat()
                )
            });
        }
        if self.closed.connections_left > 0 {
            parts.push(format!(
                "{} connection(s) were still open and are dropped.",
                self.closed.connections_left
            ));
        }
        parts.join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use http_body_util::Full;

    fn answer() -> Answer {
        Response::new(Full::new(Bytes::from("done")).boxed())
    }

    #[tokio::test]
    async fn a_request_counts_as_work_until_its_body_is_sent_or_dropped() {
        let work = Work::default();
        let sent = counted_until_sent(answer(), work.request());
        assert_eq!(work.requests(), 1, "the body has not been sent yet");
        let _ = sent.into_body().collect().await.unwrap();
        assert_eq!(work.requests(), 0, "a body sent is no longer work");
        let dropped = counted_until_sent(answer(), work.request());
        drop(dropped);
        assert_eq!(work.requests(), 0, "a client that went away is not work");
        let open = work.connection();
        assert_eq!((work.requests(), work.connections()), (0, 1));
        drop(open);
        assert_eq!(work.connections(), 0);
    }

    /// Bounded by events, not by how fast the machine is: the wait that ends with the work is woken by the drop,
    /// and the wait that runs out is checked only for having waited at least its time.
    #[tokio::test]
    async fn waiting_ends_when_the_work_does_or_at_the_deadline() {
        let work = Work::default();
        let held = work.request();
        let waited = Instant::now();
        assert!(
            !work
                .requests_done_by(Instant::now() + Duration::from_millis(50))
                .await,
            "work still held is not done"
        );
        assert!(waited.elapsed() >= Duration::from_millis(50));
        let w = work.clone();
        let done = tokio::spawn(async move {
            w.requests_done_by(Instant::now() + Duration::from_secs(600))
                .await
        });
        drop(held);
        assert!(done.await.unwrap(), "done as soon as the work ends");
        assert!(
            work.connections_done_by(Instant::now()).await,
            "no connection was open"
        );
    }

    #[test]
    fn a_duration_reads_the_way_the_flag_takes_it() {
        assert_eq!(describe(Duration::from_secs(5)), "5s");
        assert_eq!(describe(Duration::from_secs(120)), "2m");
        assert_eq!(describe(Duration::from_secs(3600)), "60m");
        assert_eq!(describe(Duration::from_millis(250)), "250ms");
        assert_eq!(describe(Duration::ZERO), "0s");
    }

    #[test]
    fn the_stop_is_said_in_reflow2s_words() {
        assert_eq!(
            stopping_line("SIGTERM", 2, Duration::from_secs(5)),
            "flo2-core: stopping (SIGTERM) — no new connections; 2 request(s) in progress get up to 5s to finish."
        );
        let mut report = Report {
            why: "SIGTERM".to_string(),
            grace: Duration::from_secs(5),
            in_flight: 0,
            cut_off: 0,
            closed: Closed::default(),
        };
        assert_eq!(
            report.sentence(),
            "flo2-core: stopped (SIGTERM). No request was in progress."
        );
        report.in_flight = 1;
        report.closed = Closed {
            sessions: 2,
            designs: 1,
            ..Closed::default()
        };
        assert_eq!(
            report.sentence(),
            "flo2-core: stopped (SIGTERM). 1 request(s) in progress finished within the 5s grace. 2 session(s) \
             ended. 1 design(s) closed, every store released cleanly."
        );
        report.why = "SIGINT".to_string();
        report.in_flight = 3;
        report.cut_off = 1;
        report.closed = Closed {
            sessions: 0,
            designs: 2,
            still_held: vec!["0123456789abcdef".to_string()],
            connections_left: 1,
            ..Closed::default()
        };
        assert_eq!(
            report.sentence(),
            "flo2-core: stopped (SIGINT). 3 request(s) were in progress; 1 were still running when the 5s grace ran \
             out and were cut off. Raise --shutdown-grace if that is too short. 2 design(s) closed; still held \
             after 2s, so closed as the process exits rather than cleanly: 0123456789abcdef. 1 connection(s) were \
             still open and are dropped."
        );
        // A close that ran out of time, or failed, is not said to be a request's doing.
        report.closed = Closed {
            designs: 4,
            not_finished: vec![
                "00000000000000aa".to_string(),
                "00000000000000bb".to_string(),
            ],
            failed: vec!["00000000000000cc".to_string()],
            ..Closed::default()
        };
        assert!(report.sentence().ends_with(
            " 4 design(s) closed; not finished closing after 2s, though no request held it, so closed as the \
             process exits rather than cleanly: 00000000000000aa, 00000000000000bb; could not be closed: \
             00000000000000cc."
        ));
    }
}
