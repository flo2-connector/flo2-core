//! The handlers of `hub` (detailed design 11, `on_hub.rs`): `receive_from_design` and `send_to_design`, served since
//! build 4 of 8, and `external_dependency` and `upstream_status`, since build 8, step 2.
//!
//! Each is handed the call's finder (interface 7, section 3), by which another design of the same hub is reached
//! (build 8, step 1). The first two ask it nothing: a hand-off is recorded in this design alone (interface 8, rule
//! 4). The other two read a pinned design through it, and no other way: a path a pin names is opened by what `host`
//! stands behind the finder on a person's own machine, and is refused where the program serves others, in reflow2's
//! words.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/capture.rs` (`send_to_design`, `receive_from_design`) and
//! `crates/reflow2-mcp/src/tools/built.rs` (`external_dependency`, `upstream_status`). Each replies with what the
//! write recorded or the read found, as reflow2 does.
//!
//! `hub` reads no view of this design and writes through no function of its own choosing: it is handed what the design
//! keeps of others, as `kinds` reads it, the functions of `kinds` that write, and `exchange`'s that works out a
//! fingerprint (since 2026-12-26), so that `hub` is tested with none of them.

use std::collections::BTreeMap;

use graph::{Batch, GraphError, View};
use hub::finder::Finder;
use hub::flowdown::SentFrom;
use hub::pins::KeptOfOthers;
use kinds::common::{design_reference, pin};
use kinds::requirement::handoff;
use serde_json::{Value, json};

use crate::answer::Answer;
use crate::on_exchange::path_not_served;
use crate::on_kinds::{decode, refused};
use crate::served::{Files, Given};

/// The route the refusal of `external_dependency`'s path names, in reflow2's words.
const PIN_ROUTE: &str = "declare the dependency with its `graph_id`, and watch its design at an address \
     (`design_address`) or from your own machine.";

/// `external_dependency`. The reply is the pin as stored, what a declaration made again moved, and whether the
/// fingerprint of the design it watches was taken.
pub(crate) fn external_dependency(
    given: &Given<'_>,
    batch: &mut graph::Batch,
    others: &dyn Finder<graph::View>,
) -> Answer {
    let args: hub::pins::ExternalDependency = match decode("external_dependency", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    if given.files == Files::NotServed
        && let Some(path) = args
            .design_export
            .as_deref()
            .filter(|p| !p.trim().is_empty())
    {
        return Answer::BadArguments(path_not_served("design_export", path, PIN_ROUTE));
    }
    let pins = match pin::pins(&*batch) {
        Ok(pins) => pins,
        Err(e) => return refused(e.into()),
    };
    let declared = hub::pins::external_dependency(
        batch,
        pins,
        others,
        exchange::fingerprint,
        |batch, pin| pin::declare(batch, pin),
        args,
    );
    match declared {
        Ok(declared) => {
            let mut reply = crate::record::shape(given.design, &declared.record);
            if let Some(revision) = declared.revision {
                reply.insert("revision".into(), json!(revision));
            }
            if let Some(baseline) = declared.address_baseline {
                reply.insert("address_baseline".into(), json!(baseline));
            }
            if let Some(baseline) = declared.export_baseline {
                reply.insert("export_baseline".into(), json!(baseline));
            }
            Answer::data(Value::Object(reply))
        }
        Err(r) => refused(r),
    }
}

/// What the design keeps of others, as `kinds` reads it: its pins, with the interfaces a `uses` names that are not
/// here, its references, and what was sent and received.
fn kept_of_others(view: &View) -> Result<KeptOfOthers, GraphError> {
    let pins = pin::pins(view)?;
    let mut interfaces_not_here = BTreeMap::new();
    for pin in pins.iter().filter(|pin| pin.is("uses")) {
        let missing = pin::interfaces_not_here(view, pin)?;
        if !missing.is_empty() {
            interfaces_not_here.insert(pin.id.clone(), missing);
        }
    }
    Ok(KeptOfOthers {
        pins,
        interfaces_not_here,
        references: design_reference::references(view)?,
        received: handoff::received(view)?,
        sent: handoff::sent(view)?,
    })
}

/// `upstream_status`.
pub(crate) fn upstream_status(
    given: &Given<'_>,
    view: &graph::View,
    others: &dyn Finder<graph::View>,
) -> Answer {
    let arrived = given.session.arrived;
    let report = kept_of_others(view)
        .and_then(|kept| hub::pins::upstream_status(kept, others, exchange::fingerprint, arrived));
    match report {
        Ok(report) => Answer::data(json!(report)),
        Err(e) => Answer::Failure(e.to_string()),
    }
}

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
    let receive = |batch: &mut Batch, here: &str, args| handoff::receive(batch, here, args);
    match hub::flowdown::receive_from_design(batch, &given.design.id, receive, args) {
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
    let units = SentFrom {
        requirement: |batch: &mut Batch, here, args| handoff::send(batch, here, args),
        decision: |batch: &mut Batch, here, args| kinds::decision::send(batch, here, args),
    };
    match hub::flowdown::send_to_design(batch, &given.design.id, &units, args) {
        Ok(sent) => Answer::data(serde_json::to_value(sent).unwrap_or(Value::Null)),
        Err(r) => refused(r),
    }
}
