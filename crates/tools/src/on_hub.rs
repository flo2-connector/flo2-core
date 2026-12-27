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

use crate::below::Below;
use graph::Reader;
use std::collections::BTreeMap;

use graph::GraphError;
use hub::finder::Finder;
use hub::pins::KeptOfOthers;
use kinds::common::pin::Pin;
use serde_json::{Value, json};

use crate::answer::Answer;
use crate::on_exchange::path_not_served;
use crate::on_kinds::{decode, refused};
use crate::served::{Files, GivenOf};

/// The route the refusal of `external_dependency`'s path names, in reflow2's words.
const PIN_ROUTE: &str = "declare the dependency with its `graph_id`, and watch its design at an address \
     (`design_address`) or from your own machine.";

/// `external_dependency`. The reply is the pin as stored, what a declaration made again moved, and whether the
/// fingerprint of the design it watches was taken.
pub(crate) fn external_dependency<B: Below>(
    given: &GivenOf<'_, B>,
    batch: &mut B::Batch,
    others: &dyn Finder<B::View>,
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
    let pins = match B::pins(&*batch) {
        Ok(pins) => pins,
        Err(e) => return refused(e.into()),
    };
    let declared = B::external_dependency(batch, pins, others, args);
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
fn kept_of_others<B: Below>(view: &dyn Reader) -> Result<KeptOfOthers, GraphError> {
    let (pins, interfaces_not_here) = pins_and_what_they_miss::<B>(view)?;
    Ok(KeptOfOthers {
        pins,
        interfaces_not_here,
        references: B::references(view)?,
        received: B::received(view)?,
        sent: B::sent(view)?,
    })
}

/// A design's pins, and by the pin's id the interfaces it names that the design does not hold.
pub(crate) type PinsAndWhatTheyMiss = (Vec<Pin>, BTreeMap<String, Vec<String>>);

/// The design's pins, and for each whose design it uses the interfaces the pin names that are not here.
pub(crate) fn pins_and_what_they_miss<B: Below>(
    view: &dyn Reader,
) -> Result<PinsAndWhatTheyMiss, GraphError> {
    let pins = B::pins(view)?;
    let mut interfaces_not_here = BTreeMap::new();
    for pin in pins.iter().filter(|pin| pin.is("uses")) {
        let missing = B::interfaces_not_here(view, pin)?;
        if !missing.is_empty() {
            interfaces_not_here.insert(pin.id.clone(), missing);
        }
    }
    Ok((pins, interfaces_not_here))
}

/// `upstream_status`.
pub(crate) fn upstream_status<B: Below>(
    given: &GivenOf<'_, B>,
    view: &B::View,
    others: &dyn Finder<B::View>,
) -> Answer {
    let arrived = given.session.arrived;
    let report =
        kept_of_others::<B>(view).and_then(|kept| B::upstream_status(kept, others, arrived));
    match report {
        Ok(report) => Answer::data(json!(report)),
        Err(e) => Answer::Failure(e.to_string()),
    }
}

/// `receive_from_design`.
pub(crate) fn receive_from_design<B: Below>(
    given: &GivenOf<'_, B>,
    batch: &mut B::Batch,
    _others: &dyn Finder<B::View>,
) -> Answer {
    let args: hub::flowdown::ReceiveFromDesign = match decode("receive_from_design", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match B::receive_from_design(batch, &given.design.id, args) {
        Ok(received) => Answer::data(serde_json::to_value(received).unwrap_or(Value::Null)),
        Err(r) => refused(r),
    }
}

/// `send_to_design`.
pub(crate) fn send_to_design<B: Below>(
    given: &GivenOf<'_, B>,
    batch: &mut B::Batch,
    _others: &dyn Finder<B::View>,
) -> Answer {
    let args: hub::flowdown::SendToDesign = match decode("send_to_design", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match B::send_to_design(batch, &given.design.id, args) {
        Ok(sent) => Answer::data(serde_json::to_value(sent).unwrap_or(Value::Null)),
        Err(r) => refused(r),
    }
}
