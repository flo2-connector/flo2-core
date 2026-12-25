//! `add_inference`: a step of a line of reasoning written whole (detailed design 6 and 11).
//!
//! The reply is the step's record, `unset` when a null unset a field, the links drawn and found, whether the step was
//! there before (`revised`), what it now reads (`inference_reading`, the evaluator's, as `get_node` gives it) and what asks
//! after it from now on (`loop`): reflow2's `tools/capture.rs`, `add_inference`. What the step turned refuted is said as the
//! other writes say it ([`crate::now_refuted`]; the owner's word of 2026-12-25), where reflow2 says nothing of it.

use checks::reports::reasoning::{Readings, says_both_intent_and_delivery};
use kinds::typed_links::step::{AddInference, write};
use serde_json::{Value, json};

use super::{decode, nulled, put_drawn, typed_links::link_refused};
use crate::answer::Answer;
use crate::now_refuted;
use crate::served::Given;

/// What asks after a step once it is written.
const LOOP: &str = "the step is checked from now on: propagate_from a changed premise says whether it is BROKEN or \
                    WEAKENED, and detect_gaps reports a conclusion whose status claims more than its steps support";

/// `add_inference`.
pub(crate) fn add_inference(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let args: AddInference = match decode("add_inference", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    // Every record the call names, as an item of `draw_edges` that drew the step's links would name it.
    let watched = match now_refuted::watch_links(batch, std::iter::once(&given.args)) {
        Ok(watched) => watched,
        Err(answer) => return answer,
    };
    let step = match write(
        batch,
        &args,
        &nulled(&given.args),
        &says_both_intent_and_delivery,
    ) {
        Ok(step) => step,
        Err(r) => return link_refused(r),
    };
    let reading = match Readings::of(&*batch, None).and_then(|r| r.of_a_step(&args.id)) {
        Ok(reading) => reading,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let mut reply = crate::record::shape(given.design, &step.record);
    if !step.unset.is_empty() {
        reply.insert("unset".into(), json!(step.unset));
    }
    put_drawn(&mut reply, &step.drawn);
    reply.insert("revised".into(), json!(step.revised));
    reply.insert("inference_reading".into(), json!(reading));
    reply.insert("loop".into(), json!(LOOP));
    if let Err(answer) = now_refuted::put(&*batch, &watched, &mut reply) {
        return answer;
    }
    Answer::data(Value::Object(reply))
}
