//! `receive_from_design` and `send_to_design` (detailed design 9, section 3): intent handed from one design to
//! another, written through the requirement and decision units of `kinds` (choice H1), which write what reflow2
//! 0.105.0 writes and meet the rules every write meets.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/flowdown.rs` and `crates/reflow2-mcp/src/tools/capture.rs`
//! (the two handlers).
//!
//! Neither reads the other design, as in reflow2: the two are called in the two designs, one after the other, and
//! are not one write (interface 8, rule 4). Neither leaves the design it is called on (rule 8). A send goes to the
//! unit of the record it hands over: a decision's, for `derived`; a requirement's otherwise.

use graph::Batch;
use kinds::Refused;
pub use kinds::requirement::handoff::{Handoff, ReceiveFromDesign, Received, SendToDesign, Sent};

/// In the receiving design, `this_design`: hold intent another design sent, at `proposed`.
pub fn receive_from_design(
    batch: &mut Batch,
    this_design: &str,
    args: ReceiveFromDesign,
) -> Result<Received, Refused> {
    kinds::requirement::handoff::receive(batch, this_design, args)
}

/// In the sending design, `this_design`: record where a requirement or decision went, and for a move, hand the
/// requirement over.
pub fn send_to_design(
    batch: &mut Batch,
    this_design: &str,
    args: SendToDesign,
) -> Result<Sent, Refused> {
    match args.kind {
        Handoff::Derived => kinds::decision::send(batch, this_design, args),
        Handoff::Moved | Handoff::Piece => {
            kinds::requirement::handoff::send(batch, this_design, args)
        }
    }
}
