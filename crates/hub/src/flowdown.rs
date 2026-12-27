//! `receive_from_design` and `send_to_design` (detailed design 9, section 3): intent handed from one design to
//! another, written through the requirement and decision units of `kinds` (choice H1), which write what reflow2
//! 0.105.0 writes and meet the rules every write meets.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/flowdown.rs` and `crates/reflow2-mcp/src/tools/capture.rs`
//! (the two handlers).
//!
//! Neither reads the other design, as in reflow2: the two are called in the two designs, one after the other, and
//! are not one write (interface 8, rule 4). Neither leaves the design it is called on (rule 8). A send goes to the
//! unit of the record it hands over: a decision's, for `derived`; a requirement's otherwise. The functions of those
//! units are handed in by `tools` (since 2026-12-26), and what a batch is, is not known here: nothing here can write
//! through one itself, and which unit it goes to is tested with a stand-in for each.

use kinds::Refused;
pub use kinds::requirement::handoff::{Handoff, ReceiveFromDesign, Received, SendToDesign, Sent};

/// How the requirement unit of `kinds` holds what another design sent, written into a batch `B`.
pub type Receives<B> = fn(&mut B, &str, ReceiveFromDesign) -> Result<Received, Refused>;

/// How a unit of `kinds` records where one of its records went, written into a batch `B`.
pub type Sends<B> = fn(&mut B, &str, SendToDesign) -> Result<Sent, Refused>;

/// The units of `kinds` a record may be sent from, each by its function.
#[derive(Debug)]
pub struct SentFrom<B> {
    /// Of a requirement, moved or a piece of it.
    pub requirement: Sends<B>,
    /// Of a decision, for what it makes the receiver do.
    pub decision: Sends<B>,
}

/// In the receiving design, `this_design`: hold intent another design sent, at `proposed`, as `receive` writes it.
pub fn receive_from_design<B>(
    batch: &mut B,
    this_design: &str,
    receive: Receives<B>,
    args: ReceiveFromDesign,
) -> Result<Received, Refused> {
    receive(batch, this_design, args)
}

/// In the sending design, `this_design`: record where a requirement or decision went, and for a move, hand the
/// requirement over. The unit of the record sent writes it, one of `units`.
pub fn send_to_design<B>(
    batch: &mut B,
    this_design: &str,
    units: &SentFrom<B>,
    args: SendToDesign,
) -> Result<Sent, Refused> {
    let send = match args.kind {
        Handoff::Derived => units.decision,
        Handoff::Moved | Handoff::Piece => units.requirement,
    };
    send(batch, this_design, args)
}
