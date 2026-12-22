//! Record an acknowledgement (interface 13, section 2, "Asked by `checks`"): what reflow2 writes for each finding
//! `acknowledge_gaps` accepts, by the decision unit (detailed design 7, choice C3).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/detect.rs` (`acknowledge_gap_by`, `ack_decision_id`): the
//! approver is checked before anything is written; the accepted decision `decision:ack:<hex>` is written whole, with
//! fixed words, at a fixed id made from the finding's, and with no near-match check, so an acknowledgement made in
//! reflow2 and imported still closes its finding; each affected record that exists is governed by it, keeping what
//! the link held; and the approver signs it. Acknowledging a finding again rewrites its reason.
//!
//! reflow2 also asks, on a server served for others, that the approver be the caller the server established, and
//! that nobody approve where nothing establishes the caller: asked before anything is written, by the rule the batch
//! applies where the approval is written (`crate::typed_links::signature`; since build 7 of 8, step 4). An
//! acknowledgement that names no approver is accepted intent, so where nothing establishes the caller it is refused
//! by the same unit's rule on a settle, as reflow2 refuses it there (the owner's word of 2026-12-13).

use graph::{Batch, Expect, Properties, Reader as _, Value};
use schema::names;

use crate::Refused;
use crate::common::owners_word::{contributor_name_hint, sign_as_approver};
use crate::common::resolve::first_type_holding;

/// One finding accepted, with why (reflow2's `GapAck`).
#[derive(Debug, Clone, Default)]
pub struct Acknowledge {
    /// The finding's id, `gap:` and 16 hex digits; any id is taken (detailed design 7, choice C6).
    pub gap_id: String,
    /// The records it is about, so the acknowledgement is reached from them.
    pub affected_ids: Vec<String>,
    /// Why it is fine.
    pub reason: String,
    /// The contributor whose judgement it is, when named.
    pub approver: Option<String>,
    /// When the judgement was made.
    pub acted_at: Option<String>,
}

/// The id of the accepted decision that acknowledges the finding `gap_id` (reflow2's `ack_decision_id`).
pub(crate) fn acknowledgement_id(gap_id: &str) -> String {
    format!(
        "decision:ack:{}",
        gap_id.strip_prefix("gap:").unwrap_or(gap_id)
    )
}

/// The refusal of an approver the design does not hold, as reflow2 words it, without its pointer to
/// `add_contributor`, which flo2-core does not keep (interface 10, rule 7 and section 8).
fn no_such_approver(batch: &Batch, who: &str) -> Result<String, Refused> {
    let message = match contributor_name_hint(batch, who)? {
        Some(hint) => format!(
            "no Contributor has the id `{who}` in this design, so the acknowledgement was NOT recorded. {hint}"
        ),
        None => format!(
            "no Contributor `{who}` in this design, so the acknowledgement was NOT recorded. An approver who does \
             not exist attaches the owner's authority to a name nobody can check, which is worse than recording \
             none. Record them as a Contributor first, or omit `approver` and the reply will say the judgement \
             carries nobody's name."
        ),
    };
    Ok(format!(
        "Validation error on {}.approver: {message}",
        names::record::DECISION
    ))
}

/// Accept one finding: the decision that records why, its governing links and the approver's signature. Answers the
/// decision's id.
pub fn record_acknowledgement(batch: &mut Batch, ack: &Acknowledge) -> Result<String, Refused> {
    if let Some(who) = ack.approver.as_deref()
        && batch.record(names::record::CONTRIBUTOR, who)?.is_none()
    {
        return Err(Refused::Refusal(no_such_approver(batch, who)?));
    }
    // And the signature is the caller's own, asked before the decision is made, by the rule the batch applies where
    // the approval is written, so a refusal leaves no accepted, unsigned acknowledgement behind (reflow2's
    // `may_sign` in `acknowledge_gap_by`).
    if let Some(who) = ack.approver.as_deref() {
        crate::typed_links::signature::may_sign(batch, who, "approver")
            .map_err(Refused::Refusal)?;
    }
    let id = acknowledgement_id(&ack.gap_id);
    let mut set = Properties::new();
    set.insert(
        "name".into(),
        Value::String(format!("Reviewed: {}", ack.gap_id)),
    );
    set.insert(
        "decision".into(),
        Value::String(format!("Accepted the gap {}.", ack.gap_id)),
    );
    set.insert("rationale".into(), Value::String(ack.reason.clone()));
    set.insert("status".into(), Value::String("accepted".into()));
    batch.put_record(names::record::DECISION, &id, set, Expect::Either)?;
    for target in &ack.affected_ids {
        // The finding outlived the record: there is nothing to attach to.
        let Some(target_type) = first_type_holding(&*batch, target)? else {
            continue;
        };
        let kept = batch
            .link(names::link::GOVERNED_BY, target, &id)?
            .map(|l| l.properties)
            .unwrap_or_default();
        batch.put_link(
            names::link::GOVERNED_BY,
            &target_type,
            target,
            names::record::DECISION,
            &id,
            kept,
        )?;
    }
    if let Err(words) = sign_as_approver(
        batch,
        names::record::DECISION,
        &id,
        ack.approver.as_deref(),
        ack.acted_at.as_deref(),
    )? {
        return Err(Refused::Refusal(words));
    }
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_decision_is_named_from_the_finding() {
        assert_eq!(
            acknowledgement_id("gap:0a77650b58242054"),
            "decision:ack:0a77650b58242054"
        );
    }
}
