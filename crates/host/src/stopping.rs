//! The stop (detailed design 13, choice R6), as build 1 of 8 carries it on a person's own machine: the first stop
//! signal (SIGTERM or SIGINT), or the input closing, ends the session and the design is closed. rmcp lets a call
//! still running answer for up to 5 seconds once the session's input has ended, then cancels it, which raises its
//! stop signal (`local.rs`, since 2026-12-20). The second signal comes with hosting, in build 7.

/// Wait for the first stop signal.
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
