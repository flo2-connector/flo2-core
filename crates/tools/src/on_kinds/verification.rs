//! The verification unit's tools: `add_verification` and `set_verification_status` (detailed design 6 and 11).
//!
//! `add_verification`'s reply is the check, `unset` when a null unset a field, `verifies` naming what the call said it
//! checks, and the links drawn and found (reflow2's `assure.rs`, `add_verification`). `set_verification_status`'s is
//! the check, then `prose_currency` when the status moved past prose the call did not touch (reflow2's
//! `with_prose_currency`).
//!
//! Both take `does_not_show`, what the run did not show, and answer `still_does_not_show` when a passing run is recorded
//! that says nothing of what the check held to be not shown (interface 10, section 11; `crate::delivery_standing`).

use serde_json::{Value, json};

use super::{decode, nulled, put_drawn, refused};
use crate::answer::Answer;
use crate::on_kinds::typed_links::link_refused;
use crate::served::Given;
use kinds::verification::{AddVerification, SetVerificationStatus, add, set_status};

/// `add_verification`.
pub(crate) fn add_verification(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let args: AddVerification = match decode("add_verification", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    let nulled = nulled(&given.args);
    let added = match add(batch, args, &nulled) {
        Ok(added) => added,
        Err(r) => return link_refused(r),
    };
    let mut reply = crate::record::shape(given.design, &added.record);
    if !added.unset.is_empty() {
        reply.insert("unset".into(), json!(added.unset));
    }
    if !added.verifies.is_empty() {
        reply.insert("verifies".into(), json!(added.verifies));
    }
    put_drawn(&mut reply, &added.drawn);
    crate::delivery_standing::still(&mut reply, added.still_does_not_show.as_deref());
    Answer::data(Value::Object(reply))
}

/// `set_verification_status`.
pub(crate) fn set_verification_status(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let args: SetVerificationStatus = match decode("set_verification_status", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match set_status(batch, args) {
        Ok(moved) => {
            let mut reply = crate::record::shape(given.design, &moved.record);
            if let Some(note) = moved.prose_currency {
                reply.insert("prose_currency".into(), json!(note));
            }
            crate::delivery_standing::still(&mut reply, moved.still_does_not_show.as_deref());
            Answer::data(Value::Object(reply))
        }
        Err(r) => refused(r),
    }
}
