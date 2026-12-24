//! The claims and seats unit (detailed design 6, section 7; the module list, `kinds`): the work of `mint_seat` from
//! build 6 of 8, and of `claim_region` and `release_claim` from build 7 of 8, step 6.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/identity.rs` (`mint_seat`, `serving_many_sessions`,
//! `Liveness`, `seat_liveness`), `crates/reflow2-core/src/claims.rs` (`Claim`, `claim_region`, `release_claim`) and
//! `crates/reflow2-mcp/src/tools/claims_tools.rs` (`mint_seat`, `claim_region`, `release_claim`). A seat is
//! `<machine>:<process>:<mint>`, the mint eight hexadecimal characters of a hash, as reflow2 makes it. The handler
//! hands in the machine's name, the process's number and what the mint is made from, so this unit reads no clock
//! and asks nothing of the system.
//!
//! Whether a seat it hands out can be followed is read from the caller's facts, as reflow2 reads a seat minted on a
//! shared server: a process that serves other sessions too (the holder of build 6, which every session on a
//! person's own machine goes through, and a hosted program) cannot tell from its own process that one session has
//! gone, so the seat is not followed. A call from the shell that opened the design itself is the one process that
//! serves exactly its own call.
//!
//! A claim is a CLAIMS link from a Contributor to the record its region is computed from, its seed, with the depth,
//! the seat and, when given, the time and a note on the link, as reflow2 stores it. Claiming the same seed again
//! replaces the link's properties. A claim never blocks a write, and no write reads one. Whether the session that
//! made a claim is still running is worked out from its seat and the facts the handler hands in
//! ([`seat_liveness`]), never stored.

use graph::{Value, Writer};
use schema::names;
use serde::Serialize;

use crate::Refused;
use crate::common::fields::not_found;
use crate::common::owners_word::contributor_name_hint;
use crate::common::resolve::first_type_holding;

/// A seat handed out, and whether the process that handed it out can follow it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seat {
    /// The seat: `<machine>:<process>:<mint>`.
    pub seat: String,
    /// The process that minted it serves only this session, so a claim carrying it reads `live` while that process
    /// runs and `gone` once it does not. `false` where the process serves other sessions too.
    pub followed: bool,
}

/// A fresh seat, minted from `machine`, `process` and `made_from`, which differs between two mints (reflow2's
/// `mint_seat`: the hash of the time and of a place in memory, cut to its low 32 bits). `serves_many` is the caller's
/// fact that the process serving the call serves other sessions too.
pub fn mint_seat(machine: &str, process: u32, made_from: &str, serves_many: bool) -> Seat {
    let mint = schema::fnv1a(made_from) & 0xffff_ffff;
    Seat {
        seat: format!("{machine}:{process}:{mint:08x}"),
        followed: !serves_many,
    }
}

/// Whether the session that made a claim is still running (reflow2's `Liveness`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Liveness {
    /// The process is still there.
    Live,
    /// The session that made the claim has exited.
    Gone,
    /// Made on another machine, by a seat that names no process, or where it cannot be seen.
    Unknown,
}

/// Where the call is served, as the handler hands it in: what a seat's liveness is read against.
#[derive(Debug, Clone, Copy)]
pub struct Here<'a> {
    /// This machine's name.
    pub machine: &'a str,
    /// The serving process's number.
    pub process: u32,
    /// The serving process serves other sessions too.
    pub serves_many: bool,
    /// The seat of the session making the call, which this process holds while the session lasts (reflow2's seat
    /// lease): `None` where a call stands alone.
    pub session_seat: Option<&'a str>,
    /// Whether a seat this process made for a session is held still: `Some(true)` while the session lasts,
    /// `Some(false)` once it has gone, `None` for a seat it never made (reflow2's register of the seats it holds).
    pub held: fn(&str) -> Option<bool>,
}

/// Whether the session a seat names is still running (reflow2's `seat_liveness`). A seat of another machine, or one
/// that names no process, is `Unknown`. A seat of this process is read from the register of the seats it holds: the
/// session making the call is `Live`, another session's `Live` while it lasts and `Gone` after. Any other seat of
/// this process is `Unknown` where the process serves other sessions too, since it cannot see the session it was
/// handed to; else the process is asked of `running`, which answers whether a process of that number runs on this
/// machine, `None` when it cannot tell.
pub fn seat_liveness(
    seat: &str,
    here: Here<'_>,
    running: impl Fn(u32) -> Option<bool>,
) -> Liveness {
    let parts: Vec<&str> = seat.split(':').collect();
    let [machine, process, ..] = parts.as_slice() else {
        return Liveness::Unknown;
    };
    if *machine != here.machine || *machine == "unknown-machine" {
        return Liveness::Unknown;
    }
    let Ok(process) = process.parse::<u32>() else {
        return Liveness::Unknown;
    };
    if process == here.process {
        if here.session_seat == Some(seat) {
            return Liveness::Live;
        }
        match (here.held)(seat) {
            Some(true) => return Liveness::Live,
            Some(false) => return Liveness::Gone,
            None if here.serves_many => return Liveness::Unknown,
            None => {}
        }
    }
    match running(process) {
        Some(true) => Liveness::Live,
        Some(false) => Liveness::Gone,
        None => Liveness::Unknown,
    }
}

/// `claim_region`'s arguments, as the handler read them (reflow2's `ClaimReq`), the seat already settled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimRegion<'a> {
    /// The Contributor taking the region in hand.
    pub contributor_id: &'a str,
    /// The record the region is computed from.
    pub seed_id: &'a str,
    /// How far from the seed the region reaches, in hops.
    pub depth: u64,
    /// Why it is held.
    pub note: Option<&'a str>,
    /// When, as the caller says it.
    pub at: Option<&'a str>,
    /// The session claiming.
    pub seat: &'a str,
}

/// A claim as `claim_region` answers it (reflow2's `Claim`), in reflow2's order of fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Claim {
    /// The Contributor holding it.
    pub contributor_id: String,
    /// The record the region is computed from.
    pub seed_id: String,
    /// How far from the seed the region reaches, in hops.
    pub depth: u64,
    /// When, as the caller said it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claimed_at: Option<String>,
    /// Why it is held.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The session that made it.
    pub seat: String,
    /// Whether that session is still running, worked out when the claim is answered.
    pub liveness: Liveness,
}

/// Take a region in hand (reflow2's `claim_region`): `contributor_id` claims everything within `depth` hops of
/// `seed_id`. A Contributor that is not there is refused in reflow2's words, but for the pointer to
/// `add_contributor`, which flo2-core does not keep (interface 10, rule 7): the words say to record the
/// Contributor. A seed that is not there under any type is refused in reflow2's words. Whether anyone else holds
/// the region is not asked: an overlap is allowed. The claim is answered with the liveness `liveness` gives its
/// seat.
pub fn claim_region(
    batch: &mut dyn Writer,
    claim: &ClaimRegion<'_>,
    liveness: impl FnOnce(&str) -> Liveness,
) -> Result<Claim, Refused> {
    let who = claim.contributor_id;
    if batch.record(names::record::CONTRIBUTOR, who)?.is_none() {
        let message = match contributor_name_hint(&*batch, who)? {
            Some(hint) => {
                format!(
                    "no Contributor has the id '{who}', so there is nobody to hold this claim. {hint}"
                )
            }
            None => format!(
                "no Contributor '{who}' exists yet, so there is nobody to hold this claim. RECORD the Contributor \
                 '{who}' FIRST, then claim again. (A claim is advisory and names a person; flo2-core will not \
                 invent one, because a region held by a contributor nobody declared is a claim no colleague can \
                 ask about.)"
            ),
        };
        return Err(Refused::Refusal(format!(
            "Validation error on Contributor.contributor_id: {message}"
        )));
    }
    let Some(seed_type) = first_type_holding(&*batch, claim.seed_id)? else {
        return Err(Refused::Refusal(not_found("any", claim.seed_id)));
    };
    let mut properties = graph::Properties::new();
    properties.insert(
        "depth".into(),
        Value::Int(i64::try_from(claim.depth).unwrap_or(i64::MAX)),
    );
    if let Some(at) = claim.at {
        properties.insert("claimed_at".into(), Value::String(at.into()));
    }
    if let Some(note) = claim.note {
        properties.insert("note".into(), Value::String(note.into()));
    }
    properties.insert("seat".into(), Value::String(claim.seat.into()));
    batch.put_link(
        names::link::CLAIMS,
        names::record::CONTRIBUTOR,
        who,
        &seed_type,
        claim.seed_id,
        properties,
    )?;
    Ok(Claim {
        contributor_id: who.to_string(),
        seed_id: claim.seed_id.to_string(),
        depth: claim.depth,
        claimed_at: claim.at.map(str::to_string),
        note: claim.note.map(str::to_string),
        seat: claim.seat.to_string(),
        liveness: liveness(claim.seat),
    })
}

/// Let a region go (reflow2's `release_claim`): `true` when a claim was there to release.
pub fn release_claim(
    batch: &mut dyn Writer,
    contributor_id: &str,
    seed_id: &str,
) -> Result<bool, Refused> {
    Ok(batch.delete_link(names::link::CLAIMS, contributor_id, seed_id)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use graph::Reader as _;

    #[test]
    fn a_seat_names_the_machine_and_the_process_and_eight_hexadecimal_characters() {
        let one = mint_seat("box", 4242, "first", true);
        let parts: Vec<&str> = one.seat.split(':').collect();
        assert_eq!(parts[..2], ["box", "4242"]);
        assert_eq!(parts[2].len(), 8);
        assert!(parts[2].chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(one.seat, mint_seat("box", 4242, "second", true).seat);
        assert!(!one.followed);
        assert!(mint_seat("box", 4242, "first", false).followed);
    }

    const HERE: Here<'static> = Here {
        machine: "box",
        process: 4242,
        serves_many: true,
        session_seat: Some("box:4242:0000abcd"),
        held: |seat| match seat {
            "box:4242:00000001" => Some(true),
            "box:4242:00000002" => Some(false),
            _ => None,
        },
    };

    /// reflow2's `seat_liveness`, case by case: the machine, the process, and the register of held seats.
    #[test]
    fn a_seats_liveness_is_read_as_reflow2_reads_it() {
        let never = |_: u32| -> Option<bool> { panic!("the process is not asked") };
        assert_eq!(seat_liveness("agent-7", HERE, never), Liveness::Unknown);
        assert_eq!(
            seat_liveness("other:4242:0000abcd", HERE, never),
            Liveness::Unknown
        );
        assert_eq!(
            seat_liveness("box:abc:0000abcd", HERE, never),
            Liveness::Unknown
        );
        assert_eq!(
            seat_liveness("box:4242:0000abcd", HERE, never),
            Liveness::Live
        );
        assert_eq!(
            seat_liveness("box:4242:ffffffff", HERE, never),
            Liveness::Unknown
        );
        assert_eq!(
            seat_liveness("box:4242:00000001", HERE, never),
            Liveness::Live
        );
        assert_eq!(
            seat_liveness("box:4242:00000002", HERE, never),
            Liveness::Gone
        );
        let alone = Here {
            serves_many: false,
            ..HERE
        };
        assert_eq!(
            seat_liveness("box:4242:ffffffff", alone, |_| Some(true)),
            Liveness::Live
        );
        assert_eq!(
            seat_liveness("box:77:ffffffff", HERE, |p| Some(p != 77)),
            Liveness::Gone
        );
        assert_eq!(seat_liveness("box:77", HERE, |_| None), Liveness::Unknown);
        let unnamed = Here {
            machine: "unknown-machine",
            ..HERE
        };
        assert_eq!(
            seat_liveness("unknown-machine:4242:0000abcd", unnamed, never),
            Liveness::Unknown
        );
    }

    fn claim<'a>(who: &'a str, seed: &'a str) -> ClaimRegion<'a> {
        ClaimRegion {
            contributor_id: who,
            seed_id: seed,
            depth: 2,
            note: None,
            at: None,
            seat: "agent-7",
        }
    }

    /// A claim is a CLAIMS link with its depth and seat; claimed again, its properties are the new ones; released,
    /// it is gone, and a second release finds nothing.
    #[test]
    fn a_claim_is_a_link_replaced_when_claimed_again_and_gone_when_released() {
        use crate::testing::{batch, design, put};
        let (d, _s) = design();
        put(
            &d,
            "Requirement",
            "req:a",
            &[("name", "A"), ("statement", "A.")],
        );
        let mut b = batch(&d);
        let first = ClaimRegion {
            note: Some("Why."),
            at: Some("2026-12-21"),
            ..claim("who:owner", "req:a")
        };
        let made = claim_region(&mut b, &first, |_| Liveness::Unknown).unwrap();
        assert_eq!(made.depth, 2);
        assert_eq!(
            serde_json::to_value(&made).unwrap(),
            serde_json::json!({"contributor_id": "who:owner", "seed_id": "req:a", "depth": 2,
                "claimed_at": "2026-12-21", "note": "Why.", "seat": "agent-7", "liveness": "unknown"})
        );
        let again = ClaimRegion {
            depth: 0,
            ..claim("who:owner", "req:a")
        };
        claim_region(&mut b, &again, |_| Liveness::Live).unwrap();
        let link = b.link("CLAIMS", "who:owner", "req:a").unwrap().unwrap();
        assert_eq!(
            serde_json::to_value(&link.properties).unwrap(),
            serde_json::json!({"depth": 0, "seat": "agent-7"})
        );
        assert!(release_claim(&mut b, "who:owner", "req:a").unwrap());
        assert!(!release_claim(&mut b, "who:owner", "req:a").unwrap());
        assert!(!release_claim(&mut b, "who:nobody", "req:none").unwrap());
    }

    /// A Contributor or a seed that is not there is refused, and nothing is written.
    #[test]
    fn a_claim_needs_a_contributor_and_a_seed() {
        use crate::testing::{batch, design, refusal};
        let (d, _s) = design();
        let mut b = batch(&d);
        let words = refusal(claim_region(
            &mut b,
            &claim("who:nobody", "who:owner"),
            |_| Liveness::Unknown,
        ));
        assert!(
            words.contains("RECORD the Contributor 'who:nobody' FIRST, then claim again."),
            "{words}"
        );
        assert!(!words.contains("add_contributor"), "{words}");
        let words = refusal(claim_region(
            &mut b,
            &claim("The Owner", "who:owner"),
            |_| Liveness::Unknown,
        ));
        assert!(
            words.contains("`The Owner` is the display name of Contributor `who:owner`"),
            "{words}"
        );
        let words = refusal(claim_region(
            &mut b,
            &claim("who:owner", "req:none"),
            |_| Liveness::Unknown,
        ));
        assert!(
            words.starts_with("Node not found: any req:none. "),
            "{words}"
        );
    }
}
