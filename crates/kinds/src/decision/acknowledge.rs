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
//! by the same unit's rule on a settle, as reflow2 refuses it there (the owner's word of 2026-12-13); with the caller
//! established it is written unsigned, and the tool's reply says it carries nobody's name. Compared with reflow2
//! 0.105.0 served for others, behind a stand-in for the trusted gateway and with none named, in build 7 of 8, step 5
//! (`crates/host/tests/over_http.rs`, `an_acknowledgement_served_for_others_is_recorded_and_refused_as_reflow2_does`).

use graph::{Expect, Properties, Value, Writer};
use schema::names;

use crate::Refused;
use crate::common::near_match::withdrawing;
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
fn no_such_approver(batch: &dyn Writer, who: &str) -> Result<String, Refused> {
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

/// The refusal of an acknowledgement whose id accepted decisions have withdrawn. What is withdrawn counts in no check
/// (the owner's word of 2026-12-23), and a finding has one acknowledging id, so a second acknowledgement written there
/// would be reported as made and would answer nothing. It says what to take back, and takes nothing back itself.
fn would_not_stand(gap_id: &str, id: &str, by: &[String]) -> String {
    let by = by
        .iter()
        .map(|d| format!("`{d}`"))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "Validation error on {}.id: the finding {gap_id} has one acknowledgement, `{id}`, and it is withdrawn: accepted \
         decision(s) {by} OBSOLETES it, so a second one written there would answer nothing, and it was NOT recorded. If \
         the finding is fine after all, take the withdrawal back first, on the record: record in a new decision whatever \
         else {by} decided that still holds, move {by} to `superseded` with set_decision_status, and then acknowledge \
         the finding again.",
        names::record::DECISION
    )
}

/// Accept one finding: the decision that records why, its governing links and the approver's signature. Answers the
/// decision's id.
pub fn record_acknowledgement(
    batch: &mut dyn Writer,
    ack: &Acknowledge,
) -> Result<String, Refused> {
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
    let by = withdrawing(&*batch, &id)?;
    if !by.is_empty() {
        return Err(Refused::Refusal(would_not_stand(&ack.gap_id, &id, &by)));
    }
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
    use std::time::Duration;

    use graph::{Established, WriterFacts};

    use super::*;
    use graph::Reader as _;
    use graph::stand_in::{StandInBatch, StandInDesign};

    /// A design in memory with every kind's rules registered, two people and a requirement.
    fn design() -> StandInDesign {
        let d = crate::testing::empty();
        crate::register_rules(&d, None).unwrap();
        let mut b = batch(&d, WriterFacts::nobody("a test"));
        for (id, name) in [("who:ann", "Ann"), ("who:bob", "Bob")] {
            let name = Properties::from_iter([("name".to_string(), Value::String(name.into()))]);
            b.put_record(names::record::CONTRIBUTOR, id, name, Expect::New)
                .unwrap();
        }
        let need = Properties::from_iter(
            [
                ("name", "A"),
                ("statement", "A holds."),
                ("status", "proposed"),
            ]
            .map(|(k, v)| (k.to_string(), Value::String(v.into()))),
        );
        b.put_record(names::record::REQUIREMENT, "req:a", need, Expect::New)
            .unwrap();
        b.commit().unwrap();
        d
    }

    fn batch(d: &StandInDesign, facts: WriterFacts) -> StandInBatch {
        d.batch(Duration::from_secs(10), facts).unwrap()
    }

    /// The writer's facts of a call made for `who` as `established`.
    fn for_whom(who: &str, established: Established) -> WriterFacts {
        WriterFacts {
            writes_for: Some(who.to_string()),
            established,
            acting_agent: None,
        }
    }

    fn acknowledgement(n: u8, approver: Option<&str>) -> Acknowledge {
        Acknowledge {
            gap_id: format!("gap:{n:016x}"),
            affected_ids: vec!["req:a".into()],
            reason: "Judged fine.".into(),
            approver: approver.map(str::to_string),
            acted_at: None,
        }
    }

    fn refusal(r: Result<String, Refused>) -> String {
        match r {
            Err(Refused::Refusal(words)) => words,
            other => panic!("not refused: {other:?}"),
        }
    }

    /// Served for others (build 7 of 8, step 5), as reflow2 0.105.0 records it: behind the trusted gateway, the
    /// caller signs as themself, an approver who is anyone else is refused before anything is written, and an
    /// acknowledgement that names no approver is written with no signature, for the reply to say so; where nothing
    /// establishes the caller, it is refused, signed or not, and nothing is written.
    #[test]
    fn served_for_others_an_acknowledgement_is_signed_by_the_caller_or_by_nobody() {
        let d = design();
        let gateway = Established::Gateway {
            name: "flo2.io".into(),
            owners: Vec::new(),
        };
        let mut b = batch(&d, for_whom("who:ann", gateway));
        let signed = record_acknowledgement(&mut b, &acknowledgement(1, Some("who:ann"))).unwrap();
        let unsigned = record_acknowledgement(&mut b, &acknowledgement(2, None)).unwrap();
        assert!(
            b.link(names::link::AUTHORED_BY, &signed, "who:ann")
                .unwrap()
                .is_some()
        );
        assert!(
            b.links_out(&unsigned, Some(names::link::AUTHORED_BY))
                .unwrap()
                .next()
                .is_none()
        );
        assert!(
            refusal(record_acknowledgement(
                &mut b,
                &acknowledgement(3, Some("who:bob"))
            ))
            .contains(
                "this call is who:ann's (the trusted gateway `flo2.io` named them on this call"
            )
        );
        assert!(
            b.record(
                names::record::DECISION,
                &acknowledgement_id("gap:0000000000000003")
            )
            .unwrap()
            .is_none()
        );
        b.commit().unwrap();

        let why =
            "this server is served for others and declares no way of establishing who is calling.";
        let mut b = batch(
            &d,
            for_whom("who:ann", Established::NotEstablished(why.into())),
        );
        assert_eq!(
            refusal(record_acknowledgement(&mut b, &acknowledgement(4, None))),
            format!(
                "Validation error on AUTHORED_BY.approver: REFUSED, and nothing was written: this call would settle \
                 intent (Decision decision:ack:0000000000000004 status=accepted), and {why}"
            )
        );
        assert_eq!(
            refusal(record_acknowledgement(
                &mut b,
                &acknowledgement(5, Some("who:ann"))
            )),
            format!(
                "Validation error on AUTHORED_BY.approver: REFUSED, and nothing was written: this call would record \
                 who:ann as the approver, and {why}"
            )
        );
        for n in [4u8, 5] {
            let id = acknowledgement_id(&format!("gap:{n:016x}"));
            assert!(b.record(names::record::DECISION, &id).unwrap().is_none());
            assert!(
                b.link(names::link::GOVERNED_BY, "req:a", &id)
                    .unwrap()
                    .is_none()
            );
        }
    }

    /// An acknowledgement that an accepted decision withdrew answers nothing, and a second one under the one id a
    /// finding has would answer nothing either: it is refused, says what to take back, and writes nothing. Once the
    /// withdrawal is taken back the finding is acknowledged again.
    #[test]
    fn a_second_acknowledgement_is_refused_while_the_first_is_withdrawn() {
        let d = design();
        let mut b = batch(&d, WriterFacts::nobody("a test"));
        let ack = acknowledgement(1, None);
        let id = record_acknowledgement(&mut b, &ack).unwrap();
        let words = |status: &str| {
            Properties::from_iter(
                [
                    ("name", "It is not fine"),
                    ("decision", "The review was wrong."),
                    ("status", status),
                ]
                .map(|(k, v)| (k.to_string(), Value::String(v.into()))),
            )
        };
        let decision = names::record::DECISION;
        let put = |b: &mut StandInBatch, status: &str| {
            b.put_record(decision, "dec:wrong", words(status), Expect::Either)
                .unwrap();
        };
        put(&mut b, "proposed");
        let obsoletes = names::link::OBSOLETES;
        b.put_link(
            obsoletes,
            decision,
            "dec:wrong",
            decision,
            &id,
            Properties::new(),
        )
        .unwrap();
        // A decision that is only proposed withdraws nothing.
        assert_eq!(record_acknowledgement(&mut b, &ack).unwrap(), id);

        put(&mut b, "accepted");
        let again = Acknowledge {
            reason: "Fine after all.".into(),
            ..acknowledgement(1, None)
        };
        let words = refusal(record_acknowledgement(&mut b, &again));
        for said in [
            id.as_str(),
            "`dec:wrong` OBSOLETES it",
            "set_decision_status",
        ] {
            assert!(words.contains(said), "{words}");
        }
        let kept = |b: &StandInBatch| {
            let of = b.record(decision, &id).unwrap().unwrap().properties;
            of.get("rationale")
                .and_then(Value::as_str)
                .map(str::to_string)
        };
        assert_eq!(
            kept(&b).as_deref(),
            Some("Judged fine."),
            "nothing is written over"
        );
        // Another finding is acknowledged as before.
        record_acknowledgement(&mut b, &acknowledgement(2, None)).unwrap();

        put(&mut b, "superseded");
        assert_eq!(record_acknowledgement(&mut b, &again).unwrap(), id);
        assert_eq!(kept(&b).as_deref(), Some("Fine after all."));
    }

    #[test]
    fn the_decision_is_named_from_the_finding() {
        assert_eq!(
            acknowledgement_id("gap:0a77650b58242054"),
            "decision:ack:0a77650b58242054"
        );
    }
}
