//! The handlers of `hub` (detailed design 11, `on_hub.rs`). Build 4 of 8 carries two of its four,
//! `receive_from_design` and `send_to_design`, plain writes that read no other design (decided 2026-12-08);
//! `external_dependency` and `upstream_status` come with build 8.
//!
//! Each is handed the call's finder (interface 7, section 3), by which another design of the same hub is reached
//! (build 8, step 1). The two here ask it nothing: a hand-off is recorded in this design alone (interface 8, rule 4).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/capture.rs` (`send_to_design`, `receive_from_design`).
//! Each replies with what the write recorded, as reflow2 does (`ok_json` of `ReceivedIntent` and `SentIntent`).

use hub::finder::Finder;
use serde_json::Value;

use crate::answer::Answer;
use crate::on_kinds::{decode, refused};
use crate::served::Given;

/// `receive_from_design`.
pub(crate) fn receive_from_design(
    given: &Given<'_>,
    batch: &mut graph::Batch,
    _others: &dyn Finder<graph::View>,
) -> Answer {
    let args: hub::flowdown::ReceiveFromDesign = match decode("receive_from_design", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match hub::flowdown::receive_from_design(batch, &given.design.id, args) {
        Ok(received) => Answer::data(serde_json::to_value(received).unwrap_or(Value::Null)),
        Err(r) => refused(r),
    }
}

/// `send_to_design`.
pub(crate) fn send_to_design(
    given: &Given<'_>,
    batch: &mut graph::Batch,
    _others: &dyn Finder<graph::View>,
) -> Answer {
    let args: hub::flowdown::SendToDesign = match decode("send_to_design", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match hub::flowdown::send_to_design(batch, &given.design.id, args) {
        Ok(sent) => Answer::data(serde_json::to_value(sent).unwrap_or(Value::Null)),
        Err(r) => refused(r),
    }
}
