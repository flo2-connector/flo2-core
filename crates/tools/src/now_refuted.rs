//! What a write turned refuted, said on its reply under `now_refuted` (interface 10; detailed design 11): each claim or
//! step that reads refuted, defeated or conceded after the write and did not before it, with what holds against it and, for
//! a claim, how to keep the two as an open dispute instead.
//!
//! It is asked in one place, of every write: `callpath` hands over the answer of the tool's handler with the batch it
//! wrote in, before the commit. So no tool says it for itself, and a new one cannot leave it out. `import_graph` commits a
//! batch of its own and is not asked: what an import brings refuted was refuted where it came from.
//!
//! Drawn from reflow2 0.105.0's `crates/reflow2-mcp/src/service.rs` (`with_now_refuted`, `bulk_result_refuting`), where
//! seven tools ask it, each of what it draws an objection to itself; every write is asked since 2026-12-25, on the owner's
//! word. Both readings are of the write's own batch, so they are of one design and nobody else's write is between them.

use crate::below::Below;
use checks::ChecksError;
use checks::reports::reasoning::{TurnedRefuted, turned_refuted};
use serde_json::json;

use crate::answer::{Answer, Reply};

/// The field of the reply.
const FIELD: &str = "now_refuted";

/// The answer of a write with what it turned refuted, when it turned anything. A reading that fails is the answer: what
/// the write did is then not known, and nothing of it is kept.
pub fn said<B: Below>(batch: &B::Batch, answer: Answer) -> Answer {
    let Answer::Reply(Reply::Data(mut reply)) = answer else {
        return answer;
    };
    match turned::<B>(batch) {
        Ok(turned) => {
            if !turned.is_empty() {
                reply.insert(FIELD.into(), json!(turned));
            }
            Answer::Reply(Reply::Data(reply))
        }
        Err(e) => Answer::Failure(e.to_string()),
    }
}

fn turned<B: Below>(batch: &B::Batch) -> Result<Vec<TurnedRefuted>, ChecksError> {
    turned_refuted(B::before(batch), batch, &B::changes_so_far(batch)?)
}
