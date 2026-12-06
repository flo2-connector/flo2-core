//! The stop (detailed design 13, choice R6), as build 1 of 8 carries it on a person's own machine: the first stop
//! signal (SIGTERM or SIGINT), or the input closing, ends the session and the design is closed. The grace for calls
//! still running, the stop signal raised on each and the second signal come with hosting, in build 7.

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
