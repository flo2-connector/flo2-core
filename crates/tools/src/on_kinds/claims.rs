//! The claims and seats unit's tool: `mint_seat` (detailed design 6, section 7, and 11; build 6 of 8, step 5).
//! `claim_region` and `release_claim` come here with build 7.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/claims_tools.rs` (`mint_seat`). The reply is
//! reflow2's: the seat, what to do with it (`carry_it`), and whether a claim carrying it can be followed
//! (`liveness_of_this_seat`), read from the caller's facts: the process serving the call serves other sessions too,
//! as the holder does for every session on a person's own machine and a hosted program does, or it serves only
//! this call, as a call from the shell that opened the design itself does (interface 9, section 2). The handler
//! hands the unit the machine's name and the process's number, and what the mint is made from: when the call
//! arrived, as the call path read it, and a count of this process's mints, where reflow2 hashes the time and a place
//! in memory. It reads no clock (interface 7, rule 7).
//!
//! Said otherwise: reflow2 names `claim_report`, which flo2-core does not keep, as the report that reads a minted
//! seat's claim `unknown`; here the claim is said to read so. `claim_region` and `release_claim` are kept and served
//! from build 7: until then a reply does not name them (interface 10, rule 7), and once each is served reflow2's
//! words name it again.

use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::json;

use crate::answer::Answer;
use crate::served::Given;
use crate::writers;

/// The handler of `mint_seat`. It writes nothing.
pub(crate) fn mint_seat(given: &Given<'_>, _view: &graph::View) -> Answer {
    static MINTED: AtomicU64 = AtomicU64::new(0);
    let count = MINTED.fetch_add(1, Ordering::Relaxed);
    let made_from = format!("{:?}|{count}", given.session.arrived);
    let seat = kinds::claims::mint_seat(
        &given.session.machine,
        std::process::id(),
        &made_from,
        given.session.serves_many,
    );
    Answer::data(json!({
        "seat": seat.seat,
        "carry_it": carry_it(writers::is_served),
        "liveness_of_this_seat": liveness(seat.followed, writers::is_served),
    }))
}

/// What to do with the seat (reflow2's `carry_it`), naming `claim_region` only once it is served.
fn carry_it(served: impl Fn(&str) -> bool) -> String {
    let on = if served("claim_region") {
        "on claim_region"
    } else {
        "on the tools that record who is working,"
    };
    format!(
        "Pass this as `seat` {on} for the rest of this session. Minting a fresh one per call is the failure mode \
         this prevents."
    )
}

/// Whether a claim carrying the seat can be followed (reflow2's `liveness_of_this_seat`), naming `release_claim`
/// only once it is served.
fn liveness(followed: bool, served: impl Fn(&str) -> bool) -> String {
    if followed {
        return "Tracked. This process serves exactly this session, so a claim carrying this seat reads `live` \
                while the session is running and `gone` once it is not — including if it crashes rather than \
                exits cleanly."
            .to_string();
    }
    let release = if served("release_claim") {
        " with release_claim"
    } else {
        ""
    };
    format!(
        "UNOBSERVABLE for this seat, and a claim carrying it will read `unknown` rather than `live`. This server \
         serves many sessions, and nothing ties a minted seat to your connection — so it cannot tell that you have \
         gone. `unknown` is never read as free, so a claim you leave behind still makes a colleague pause; it will \
         not clear itself. RELEASE IT YOURSELF{release} when you are done, because here that is the only thing \
         that clears a claim."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Once `claim_region` and `release_claim` are served (build 7), the words are reflow2's, but for `claim_report`,
    /// which is not kept.
    #[test]
    fn with_the_claim_tools_served_the_words_name_them_as_reflow2_does() {
        assert_eq!(
            carry_it(|_| true),
            "Pass this as `seat` on claim_region for the rest of this session. Minting a fresh one per call is the \
             failure mode this prevents."
        );
        assert!(
            liveness(false, |_| true)
                .contains("RELEASE IT YOURSELF with release_claim when you are done")
        );
        assert!(!liveness(false, |_| false).contains("release_claim"));
        assert!(!carry_it(|_| false).contains("claim_region"));
    }
}
