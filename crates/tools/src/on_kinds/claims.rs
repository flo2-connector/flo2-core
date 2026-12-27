//! The claims and seats unit's tools: `mint_seat` (detailed design 6, section 7, and 11; build 6 of 8, step 5), and
//! `claim_region` and `release_claim` (build 7 of 8, step 6).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/claims_tools.rs` (`mint_seat`, `claim_region`,
//! `release_claim`) and `crates/reflow2-mcp/src/service.rs` (`seat_for_claim`). `mint_seat`'s reply is
//! reflow2's: the seat, what to do with it (`carry_it`), and whether a claim carrying it can be followed
//! (`liveness_of_this_seat`), read from the caller's facts: the process serving the call serves other sessions too,
//! as the holder does for every session on a person's own machine and a hosted program does, or it serves only
//! this call, as a call from the shell that opened the design itself does (interface 9, section 2). The handler
//! hands the unit the machine's name and the process's number, and what the mint is made from: when the call
//! arrived, as the call path read it, and a count of this process's mints, where reflow2 hashes the time and a place
//! in memory. It reads no clock (interface 7, rule 7).
//!
//! `claim_region` writes the claim through the unit and answers it as reflow2 does, with the liveness of its seat.
//! The seat is the one the call passes; else this session's own, which the call path makes once for each
//! connection, as reflow2 makes one for each session. The seat a gateway names for the caller names no claim's
//! owner, as in reflow2.
//! A call that passes an empty seat, and one that stands alone with no seat, are refused in reflow2's words. A seat
//! of this process is read from the call path's register of the seats it holds for its connections; the liveness of
//! a seat of this machine and of another process is asked of the system, as reflow2 asks it: whether that process
//! runs. `release_claim` answers whether a claim was there to release.
//!
//! Said otherwise: reflow2 names `claim_report`, which flo2-core does not keep, as the report that reads a minted
//! seat's claim `unknown`; here the claim is said to read so. reflow2's refusal of a Contributor that is not there
//! says to call `add_contributor`, which is not kept; here it says to record the Contributor (interface 10,
//! section 8).

use crate::below::Below;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

use crate::answer::Answer;
use crate::on_kinds::refused;
use crate::served::GivenOf;
use crate::writers;

/// The handler of `mint_seat`. It writes nothing.
pub(crate) fn mint_seat<B: Below>(given: &GivenOf<'_, B>, _view: &B::View) -> Answer {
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

/// reflow2's refusal of a seat passed empty (`seat_for_claim`).
const EMPTY_SEAT: &str = "`seat` was given but is empty. Omit it to use this session's seat, or pass the handle \
                          `mint_seat` returned. An empty owner is not a seat.";

/// reflow2's refusal of a call that stands alone and passes no seat (`seat_for_claim`): a protocol version where
/// each call stands alone, 2026-07-28 or later.
fn no_session_seat() -> String {
    "this request negotiated MCP 2026-07-28, where the transport has no sessions: rmcp builds a handler per \
     REQUEST, so a seat minted here would be a different string on your very next call and this claim's owner \
     would change under you. WHAT WORKS: call `mint_seat` once, keep the `seat` it returns for the life of your \
     session, and pass it as `seat` to `claim_region` (and to any tool that takes one). flo2-core will not mint one \
     for you here — a claim that looks held and is not is worse than being told to claim it properly \
     (req:seat-per-client, dec:stateless-seat-handle)."
        .to_string()
}

/// The seat a claim carries (reflow2's `seat_for_claim`): the one passed; else this session's own. The seat a
/// gateway names for the caller is not read: in reflow2 it names no claim's owner.
fn seat_for_claim<B: Below>(given: &GivenOf<'_, B>) -> Result<String, Answer> {
    match given.args.get("seat").and_then(Value::as_str) {
        Some(seat) if !seat.trim().is_empty() => Ok(seat.to_string()),
        Some(_) => Err(Answer::BadArguments(EMPTY_SEAT.to_string())),
        None => given
            .session
            .own_seat
            .clone()
            .ok_or_else(|| Answer::BadArguments(no_session_seat())),
    }
}

/// Whether a process of this number runs on this machine, as reflow2's `seat_liveness` asks it: its entry under
/// `/proc`, or where there is none, `ps`. `None` when neither can say.
fn running(process: u32) -> Option<bool> {
    if std::path::Path::new(&format!("/proc/{process}")).exists() {
        return Some(true);
    }
    if std::path::Path::new("/proc").exists() {
        return Some(false);
    }
    match std::process::Command::new("ps")
        .args(["-p", &process.to_string()])
        .output()
    {
        Ok(out) => Some(out.status.success()),
        Err(_) => None,
    }
}

/// The handler of `claim_region`.
pub(crate) fn claim_region<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let text = |name: &str| given.args.get(name).and_then(Value::as_str);
    let (Some(contributor_id), Some(seed_id)) = (text("contributor_id"), text("seed_id")) else {
        // The argument check refuses a call without these before the handler runs.
        return Answer::BadArguments("`claim_region` needs `contributor_id` and `seed_id`.".into());
    };
    let seat = match seat_for_claim(given) {
        Ok(seat) => seat,
        Err(answer) => return answer,
    };
    let claim = kinds::claims::ClaimRegion {
        contributor_id,
        seed_id,
        depth: given.args.get("depth").and_then(Value::as_u64).unwrap_or(2),
        note: text("note"),
        at: text("at"),
        seat: &seat,
    };
    let here = kinds::claims::Here {
        machine: &given.session.machine,
        process: std::process::id(),
        serves_many: given.session.serves_many,
        session_seat: given.session.own_seat.as_deref(),
        held: given.session.seat_held,
    };
    match kinds::claims::claim_region(batch, &claim, |seat| {
        kinds::claims::seat_liveness(seat, here, running)
    }) {
        Ok(made) => Answer::data(json!(made)),
        Err(r) => refused(r),
    }
}

/// The handler of `release_claim`.
pub(crate) fn release_claim<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let text = |name: &str| given.args.get(name).and_then(Value::as_str);
    let (Some(contributor_id), Some(seed_id)) = (text("contributor_id"), text("seed_id")) else {
        // The argument check refuses a call without these before the handler runs.
        return Answer::BadArguments(
            "`release_claim` needs `contributor_id` and `seed_id`.".into(),
        );
    };
    match kinds::claims::release_claim(batch, contributor_id, seed_id) {
        Ok(released) => Answer::data(json!({ "released": released })),
        Err(r) => refused(r),
    }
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
