//! `design_identity`: which design this is, and its name, which the call may change (detailed design 11, choice L6).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/skills_tools.rs` (`design_identity`,
//! `DesignIdentityReq`) and `crates/reflow2-core/src/identity.rs` (`set_label`).
//!
//! The id never changes. With `label`, the design's name is set in the call's batch, written into the store's own
//! record with the commit (interface 3, "Set the design's name"), so the next call reads it; without it, nothing is
//! written. An empty name is taken as reflow2 takes it.
//!
//! Where flo2-core answers differently, decided: the reply is the design's id and name, read from the store's own
//! record, without the identity file's `origin` and `minted_by`, which reflow2 answers from that file (owner's word
//! of 2026-12-11; interface 10, section 8). A design held in memory only, for which reflow2 answers a note, is not
//! carried (detailed design 13).

use crate::below::Below;
use serde_json::{Value, json};

use crate::answer::Answer;
use crate::served::GivenOf;

/// The handler of `design_identity`.
pub(crate) fn design_identity<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let label = match given.args.get("label") {
        Some(Value::String(label)) => {
            B::set_name(batch, label);
            label.clone()
        }
        // `null` reads, as reflow2's `Option` does.
        _ => given.design.name.clone(),
    };
    Answer::data(json!({ "graph_id": given.design.id, "label": label }))
}
