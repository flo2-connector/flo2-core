//! The decision unit (detailed design 6, section 2): the read mark of whether an accepted decision has withdrawn a
//! record, and the work of `add_decision` ([`add`], which draws the typed links' review relations),
//! `set_decision_status` and `set_quality_target`.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/detect.rs` (`is_discontinued`, `discontinued_ids`): a record
//! is discontinued when an ACCEPTED Decision OBSOLETES it. The definition `views` is handed is written in
//! `common/definitions.rs` (choice V1), and `views` keeps the withdrawn set current. The status move and the quality
//! target are drawn from `crates/reflow2-mcp/src/tools/exchange.rs` (`set_decision_status`, `set_quality_target`),
//! `service.rs` (`SetDecisionStatusReq`, `SetQualityTargetReq`) and reflow2-core `alternatives.rs`
//! (`DECISION_STATUSES`, `QUALITY_TARGETS`, `set_decision_status`, `set_quality_target`). The sending design's
//! side of a decision handed to another design, `send_to_design` with `derived` ([`send`]), shares the requirement
//! unit's hand-off ([`crate::requirement::handoff`]).

use graph::{CommitView, Properties, Record, Value, Writer};
use schema::names;
use serde::Deserialize;
use views::{Results, ViewsError};

use crate::common::fields::not_found;
use crate::common::owners_word::{
    Unsigned, approver_must_exist, gate, settling_property, sign_as_approver,
};
use crate::common::prose::{
    NameStillReadsOpen, SettledQuestionProse, governed_open_prose, name_still_reads_open,
    open_prose, prior_status, settled_question_block,
};
use crate::{Refused, checked};

/// In the sending design: record that a decision was sent as the requirements it forces there (reflow2's
/// `send_to_design` with `derived`): the reference here for the requirement there, governed by the decision. Any
/// other hand-off is the requirement unit's.
pub fn send(
    batch: &mut dyn Writer,
    this_design: &str,
    args: crate::requirement::handoff::SendToDesign,
) -> Result<crate::requirement::handoff::Sent, Refused> {
    use crate::requirement::handoff::{
        Handoff, may_send, record_sent, record_where_it_went, sent_reply,
    };
    if args.kind != Handoff::Derived {
        return crate::requirement::handoff::send(batch, this_design, args);
    }
    may_send(batch, &args)?;
    let sent = record_sent(batch, &args)?;
    let reference = record_where_it_went(batch, this_design, &args, &sent)?;
    batch.put_link(
        names::link::GOVERNED_BY,
        names::record::RESOURCE,
        &reference,
        names::record::DECISION,
        &args.node_id,
        Properties::new(),
    )?;
    Ok(sent_reply(&args, reference))
}

pub mod acknowledge;
pub(crate) mod add;
pub use add::{AddDecision, DecisionAdded, add, landing_hint};

/// Whether an accepted decision has withdrawn the record `id`, as of `view`'s commit.
pub fn discontinued(
    views: &dyn Results,
    view: &dyn CommitView,
    id: &str,
) -> Result<bool, ViewsError> {
    views.kept_of(view).is_withdrawn(id)
}

/// The statuses a decision may hold (reflow2-core's `DECISION_STATUSES`).
pub(crate) const DECISION_STATUSES: [&str; 6] = [
    "proposed",
    "accepted",
    "deferred",
    "contested",
    "superseded",
    "rejected",
];

/// The quality axes a design can declare itself built for (reflow2-core's `QUALITY_TARGETS`).
pub(crate) const QUALITY_TARGETS: [&str; 9] = [
    "reliability",
    "performance",
    "maintainability",
    "security",
    "scalability",
    "observability",
    "testability",
    "coupling",
    "maturity",
];

/// `set_decision_status`'s arguments (reflow2's `SetDecisionStatusReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetDecisionStatus {
    #[serde(alias = "id", alias = "node_id")]
    pub decision_id: String,
    pub status: String,
    pub approver: Option<String>,
    pub acted_at: Option<String>,
    pub chose: Option<String>,
    pub name: Option<String>,
}

/// A decision's status moved: the record as stored, and the reply's notes.
#[derive(Debug, Clone, PartialEq)]
pub struct StatusMoved {
    pub record: Record,
    /// reflow2's `carries_nobodys_name`: the move settles intent and names no approver.
    pub carries_nobodys_name: Option<&'static str>,
    /// reflow2's `name_still_reads_open`.
    pub name_still_reads_open: Option<NameStillReadsOpen>,
    /// reflow2's `settled_question_prose`, when the decision has just been accepted.
    pub settled_question_prose: Option<SettledQuestionProse>,
}

/// Move a decision's status (reflow2's `set_decision_status`), in its order: the approver must exist; a settle
/// with nobody's name is recorded with a note; an empty `name` is refused; the status is checked, then the record
/// is read (absent is refused); the status is written, the approver signed whatever the status, then `chose` and
/// the trimmed `name`. A decision accepted from another status has the prose it governs, and its own, read for a
/// question still open.
pub fn set_status(batch: &mut dyn Writer, args: SetDecisionStatus) -> Result<StatusMoved, Refused> {
    let tool = "set_decision_status";
    let id = args.decision_id;
    checked(approver_must_exist(&*batch, args.approver.as_deref(), tool))?;
    let settles = settling_property(names::record::DECISION)
        .is_some_and(|s| s.when.settles(Some(&Value::String(args.status.clone()))));
    let note = gate(
        tool,
        settles,
        args.approver.as_deref(),
        "a Decision status",
        Unsigned::RecordedWithNote,
    )
    .map_err(Refused::Refusal)?;
    if let Some(n) = args.name.as_deref()
        && n.trim().is_empty()
    {
        return Err(Refused::Refusal(
            "`set_decision_status`: `name` was passed empty. Pass the decision's new heading, or leave `name` out \
             to keep the one it has. The status was NOT moved — nothing about this call was written."
                .into(),
        ));
    }
    let was_accepted =
        prior_status(&*batch, names::record::DECISION, &id)?.as_deref() == Some("accepted");
    if !DECISION_STATUSES.contains(&args.status.as_str()) {
        return Err(Refused::Refusal(format!(
            "Validation error on Decision.status: '{}' is not a Decision status (one of {})",
            args.status,
            DECISION_STATUSES.join(", ")
        )));
    }
    if batch.record(names::record::DECISION, &id)?.is_none() {
        return Err(Refused::Refusal(not_found(names::record::DECISION, &id)));
    }
    let accepted = args.status == "accepted";
    let mut set = Properties::from_iter([("status".to_string(), Value::String(args.status))]);
    batch.change_record(names::record::DECISION, &id, set.clone(), &[])?;
    checked(sign_as_approver(
        batch,
        names::record::DECISION,
        &id,
        args.approver.as_deref(),
        args.acted_at.as_deref(),
    ))?;
    set.clear();
    if let Some(chose) = args.chose {
        set.insert("chose".into(), Value::String(chose));
    }
    if let Some(name) = args.name {
        set.insert("name".into(), Value::String(name.trim().to_string()));
    }
    if !set.is_empty() {
        batch.change_record(names::record::DECISION, &id, set, &[])?;
    }
    let record = batch.record(names::record::DECISION, &id)?.ok_or_else(|| {
        Refused::Failure(format!("the Decision '{id}' was written and is not there"))
    })?;
    let settled_question_prose = if accepted && !was_accepted {
        let mut hits = governed_open_prose(&*batch, &id)?;
        if let Some(own) = open_prose(&id, names::record::DECISION, &record.properties) {
            hits.push(own);
        }
        settled_question_block(&id, hits)
    } else {
        None
    };
    let text = |k: &str| record.properties.get(k).and_then(Value::as_str);
    let name_still_reads_open = name_still_reads_open(text("name"), text("status"));
    Ok(StatusMoved {
        record,
        carries_nobodys_name: note,
        name_still_reads_open,
        settled_question_prose,
    })
}

/// `set_quality_target`'s arguments (reflow2's `SetQualityTargetReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetQualityTarget {
    #[serde(alias = "id", alias = "node_id")]
    pub decision_id: String,
    pub quality_target: String,
}

/// State the quality axis a decision says the design is built for (reflow2's `set_quality_target`): the axis is
/// checked before the record is read; one property is written on a decision of any status, every other kept; no
/// link, no signature.
pub fn set_quality_target(
    batch: &mut dyn Writer,
    args: SetQualityTarget,
) -> Result<Record, Refused> {
    let id = args.decision_id;
    if !QUALITY_TARGETS.contains(&args.quality_target.as_str()) {
        return Err(Refused::Refusal(format!(
            "Validation error on Decision.quality_target: '{}' is not a quality axis (one of {})",
            args.quality_target,
            QUALITY_TARGETS.join(", ")
        )));
    }
    if batch.record(names::record::DECISION, &id)?.is_none() {
        return Err(Refused::Refusal(not_found(names::record::DECISION, &id)));
    }
    let set = Properties::from_iter([(
        "quality_target".to_string(),
        Value::String(args.quality_target),
    )]);
    batch.change_record(names::record::DECISION, &id, set, &[])?;
    batch.record(names::record::DECISION, &id)?.ok_or_else(|| {
        Refused::Failure(format!("the Decision '{id}' was written and is not there"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::owners_word::NOBODYS_NAME;
    use crate::testing::{batch, design, put, refusal};
    use graph::Reader as _;
    use graph::stand_in::StandInDesign;

    fn a_decision(d: &StandInDesign) {
        put(
            d,
            names::record::DECISION,
            "dec:a",
            &[
                ("name", "One store holds every design"),
                ("decision", "Every design is kept in one store."),
            ],
        );
    }

    fn moving(status: &str) -> SetDecisionStatus {
        SetDecisionStatus {
            decision_id: "dec:a".into(),
            status: status.into(),
            ..Default::default()
        }
    }

    fn status(d: &StandInDesign) -> Option<String> {
        d.view()
            .record(names::record::DECISION, "dec:a")
            .unwrap()
            .and_then(|r| {
                r.properties
                    .get("status")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
    }

    #[test]
    fn accepting_with_an_approver_moves_the_status_and_signs_it() {
        let (d, _) = design();
        a_decision(&d);
        let mut b = batch(&d);
        let mut a = moving("accepted");
        a.approver = Some("who:owner".into());
        a.acted_at = Some("2026-12-08".into());
        let moved = set_status(&mut b, a).unwrap();
        b.commit().unwrap();
        assert_eq!(
            moved.record.properties["status"],
            Value::String("accepted".into())
        );
        assert_eq!(moved.carries_nobodys_name, None);
        let link = d
            .view()
            .link("AUTHORED_BY", "dec:a", "who:owner")
            .unwrap()
            .unwrap();
        assert_eq!(
            link.properties["roles"],
            Value::List(vec![Value::String("approver".into())])
        );
    }

    #[test]
    fn accepting_with_nobodys_name_is_written_with_the_note() {
        let (d, _) = design();
        a_decision(&d);
        let mut b = batch(&d);
        let moved = set_status(&mut b, moving("accepted")).unwrap();
        b.commit().unwrap();
        assert_eq!(moved.carries_nobodys_name, Some(NOBODYS_NAME));
        assert_eq!(status(&d).as_deref(), Some("accepted"));
        // `deferred` is the owner's word too (reflow2 0.105.0's reply, captured 2026-12-08); `proposed` is not.
        let mut b = batch(&d);
        assert_eq!(
            set_status(&mut b, moving("deferred"))
                .unwrap()
                .carries_nobodys_name,
            Some(NOBODYS_NAME)
        );
        assert_eq!(
            set_status(&mut b, moving("proposed"))
                .unwrap()
                .carries_nobodys_name,
            None
        );
    }

    #[test]
    fn an_approver_who_is_not_a_contributor_is_refused_and_nothing_is_written() {
        let (d, _) = design();
        a_decision(&d);
        let mut b = batch(&d);
        let mut a = moving("accepted");
        a.approver = Some("who:nobody".into());
        let words = refusal(set_status(&mut b, a));
        assert!(
            words.starts_with("`set_decision_status`: no Contributor"),
            "{words}"
        );
        assert_eq!(
            b.record(names::record::DECISION, "dec:a")
                .unwrap()
                .unwrap()
                .properties["status"],
            Value::String("proposed".into())
        );
    }

    #[test]
    fn an_empty_name_is_refused_and_nothing_is_written() {
        let (d, _) = design();
        a_decision(&d);
        let mut b = batch(&d);
        let mut a = moving("accepted");
        a.name = Some("  ".into());
        assert_eq!(
            refusal(set_status(&mut b, a)),
            "`set_decision_status`: `name` was passed empty. Pass the decision's new heading, or leave `name` out to \
             keep the one it has. The status was NOT moved — nothing about this call was written."
        );
        assert_eq!(
            b.record(names::record::DECISION, "dec:a")
                .unwrap()
                .unwrap()
                .properties["status"],
            Value::String("proposed".into())
        );
    }

    #[test]
    fn a_status_not_in_the_list_is_refused_in_reflow2s_words() {
        let (d, _) = design();
        a_decision(&d);
        let mut b = batch(&d);
        assert_eq!(
            refusal(set_status(&mut b, moving("settled"))),
            "Validation error on Decision.status: 'settled' is not a Decision status (one of proposed, accepted, \
             deferred, contested, superseded, rejected)"
        );
    }

    #[test]
    fn a_decision_that_is_not_there_is_refused_as_not_found() {
        let (d, _) = design();
        let mut b = batch(&d);
        let words = refusal(set_status(&mut b, moving("accepted")));
        assert!(
            words.starts_with("Node not found: Decision dec:a. IF YOU ISSUED THIS"),
            "{words}"
        );
    }

    #[test]
    fn chose_and_the_trimmed_name_are_written_and_the_rest_kept() {
        let (d, _) = design();
        a_decision(&d);
        let mut b = batch(&d);
        let mut a = moving("accepted");
        a.chose = Some("one store".into());
        a.name = Some("  Keep one store  ".into());
        let moved = set_status(&mut b, a).unwrap();
        let p = &moved.record.properties;
        assert_eq!(p["name"], Value::String("Keep one store".into()));
        assert_eq!(p["chose"], Value::String("one store".into()));
        assert_eq!(
            p["decision"],
            Value::String("Every design is kept in one store.".into())
        );
    }

    #[test]
    fn accepting_quotes_the_governed_prose_that_still_reads_open_once() {
        let (d, _) = design();
        a_decision(&d);
        put(
            &d,
            "Requirement",
            "req:a",
            &[
                ("name", "Designs are kept"),
                ("statement", "Where designs are kept is not yet decided."),
            ],
        );
        let mut b = batch(&d);
        b.put_link(
            "GOVERNED_BY",
            "Requirement",
            "req:a",
            names::record::DECISION,
            "dec:a",
            Properties::new(),
        )
        .unwrap();
        b.commit().unwrap();
        let mut b = batch(&d);
        let moved = set_status(&mut b, moving("accepted")).unwrap();
        b.commit().unwrap();
        let block = moved
            .settled_question_prose
            .expect("the governed prose still reads open");
        assert_eq!(block.decision_id, "dec:a");
        assert_eq!(block.governs.len(), 1);
        assert_eq!(block.governs[0].node_id, "req:a");
        assert_eq!(block.governs[0].markers, vec!["not yet decided"]);
        // Accepted again, from accepted: nothing is quoted.
        let mut b = batch(&d);
        assert_eq!(
            set_status(&mut b, moving("accepted"))
                .unwrap()
                .settled_question_prose,
            None
        );
    }

    #[test]
    fn an_accepted_decision_whose_name_still_reads_open_is_named() {
        let (d, _) = design();
        a_decision(&d);
        let mut b = batch(&d);
        let mut a = moving("accepted");
        a.name = Some("OPEN: which store holds every design".into());
        let block = set_status(&mut b, a)
            .unwrap()
            .name_still_reads_open
            .unwrap();
        assert_eq!(block.name, "OPEN: which store holds every design");
        assert_eq!(block.status, "accepted");
        b.commit().unwrap();
        let mut b = batch(&d);
        let mut a = moving("proposed");
        a.name = Some("OPEN: which store holds every design".into());
        assert_eq!(set_status(&mut b, a).unwrap().name_still_reads_open, None);
    }

    #[test]
    fn a_quality_target_is_written_on_its_own_and_checked_before_the_record_is_read() {
        let (d, _) = design();
        a_decision(&d);
        let mut b = batch(&d);
        let target = |id: &str, q: &str| SetQualityTarget {
            decision_id: id.into(),
            quality_target: q.into(),
        };
        let record = set_quality_target(&mut b, target("dec:a", "reliability")).unwrap();
        assert_eq!(
            record.properties["quality_target"],
            Value::String("reliability".into())
        );
        assert_eq!(
            record.properties["status"],
            Value::String("proposed".into())
        );
        assert_eq!(
            refusal(set_quality_target(&mut b, target("dec:none", "speed"))),
            "Validation error on Decision.quality_target: 'speed' is not a quality axis (one of reliability, \
             performance, maintainability, security, scalability, observability, testability, coupling, maturity)"
        );
        assert!(
            refusal(set_quality_target(&mut b, target("dec:none", "security")))
                .starts_with("Node not found: Decision dec:none.")
        );
    }
}
