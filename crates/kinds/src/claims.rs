//! The claims and seats unit (detailed design 6, section 7; the module list, `kinds`): the work of `mint_seat` from
//! build 6 of 8; `claim_region` and `release_claim` come here with build 7.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/identity.rs` (`mint_seat`, `serving_many_sessions`) and
//! `crates/reflow2-mcp/src/tools/claims_tools.rs` (`mint_seat`). A seat is `<machine>:<process>:<mint>`, the mint
//! eight hexadecimal characters of a hash, as reflow2 makes it. The handler hands in the machine's name, the
//! process's number and what the mint is made from, so this unit reads no clock and asks nothing of the system.
//!
//! Whether a seat it hands out can be followed is read from the caller's facts, as reflow2 reads a seat minted on a
//! shared server: a process that serves other sessions too (the holder of build 6, which every session on a
//! person's own machine goes through, and a hosted program) cannot tell from its own process that one session has
//! gone, so the seat is not followed. A call from the shell that opened the design itself is the one process that
//! serves exactly its own call.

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

#[cfg(test)]
mod tests {
    use super::*;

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
}
