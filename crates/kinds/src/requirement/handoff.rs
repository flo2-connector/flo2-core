//! Intent handed from one design to another (detailed design 9, section 3; interface 13, section 2): the receiving
//! design's side, `receive_from_design`, and the sending design's side of a requirement, `send_to_design` with
//! `moved` or `piece`. The sending design's side of a decision, `derived`, is the decision unit's
//! ([`crate::decision::send`]); both sides of a send share [`record_where_it_went`]. And what was received and what
//! was sent, read back for `upstream_status` ([`received`], [`sent`]; 2026-12-22).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/flowdown.rs` (`SEND_KINDS`, `ReceivedIntent`, `SentIntent`,
//! `receive_from_design`, `send_to_design`, `received_intents`, `sent_intents`), `crates/reflow2-mcp/src/tools/capture.rs` (the two handlers: the gate
//! on a move and the contributor who must exist) and `service.rs` (`SendToDesignReq`, `ReceiveFromDesignReq`,
//! `SendKindReq`), in reflow2's words and order.
//!
//! Nothing is copied. `moved`: a requirement wholly the receiver's leaves the sender, its reference here obsoleting
//! it, and its ending kept. `piece`: the requirement stays, the receiver's part decomposing it across designs.
//! `derived`: a decision stays, what the receiver must do because of it governed by it. Neither side reads the other
//! design: the two are called in the two designs, one after the other (interface 8, rule 4). What is received lands
//! `proposed`, so it settles nothing, and runs no near-match check (choice H1): it carries the sender's words.
//! Every registered rule runs on what is written, as on every write.

use graph::{Expect, GraphError, Properties, Reader, Record, Value, Writer};
use schema::names;
use serde::{Deserialize, Serialize};

use super::LANDING_STATUS;
use crate::common::design_reference::{ensure_reference, reference_records};
use crate::common::fields::not_found;
use crate::common::owners_word::{
    Unsigned, approver_must_exist, authored_by, gate, sign_as_approver,
};
use crate::{Refused, checked};

/// How intent travels (reflow2's `SEND_KINDS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Handoff {
    /// A requirement wholly the receiver's, which leaves the sender.
    Moved,
    /// The receiver's part of a requirement that stays with the sender.
    Piece,
    /// What the receiver must do because of a decision that stays with the sender.
    Derived,
}

impl Handoff {
    /// Its name, as the tools take it.
    pub fn as_str(self) -> &'static str {
        match self {
            Handoff::Moved => "moved",
            Handoff::Piece => "piece",
            Handoff::Derived => "derived",
        }
    }

    /// The type of the record the sending design hands over: a decision for `derived`, else a requirement.
    pub(crate) fn sent_type(self) -> &'static str {
        match self {
            Handoff::Derived => names::record::DECISION,
            Handoff::Moved | Handoff::Piece => names::record::REQUIREMENT,
        }
    }

    /// The lineage of the requirement received.
    fn lineage(self) -> &'static str {
        match self {
            Handoff::Piece => "decomposed",
            Handoff::Derived => "derived",
            Handoff::Moved => "original",
        }
    }
}

/// `receive_from_design`'s arguments (reflow2's `ReceiveFromDesignReq`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReceiveFromDesign {
    /// The requirement's id here, in the receiving design.
    pub id: String,
    pub name: String,
    pub statement: String,
    /// The sending design's id.
    pub from_design: String,
    /// The record's id there: the requirement or the decision it comes from.
    pub from_node_id: String,
    pub from_name: Option<String>,
    pub kind: Handoff,
    /// Who sent it, credited as its author here.
    pub sender: Option<String>,
}

/// What was received (reflow2's `ReceivedIntent`), the reply.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Received {
    pub requirement_id: String,
    pub name: String,
    /// `proposed` until this design's owner rules on it.
    pub status: String,
    pub kind: String,
    pub from_design: String,
    pub from_node_id: String,
}

/// `send_to_design`'s arguments (reflow2's `SendToDesignReq`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SendToDesign {
    /// The record here that is sent: a requirement, or a decision for `derived`.
    pub node_id: String,
    /// The receiving design's id.
    pub to_design: String,
    /// The requirement's id there, which `receive_from_design` made.
    pub to_node_id: String,
    pub to_name: Option<String>,
    pub kind: Handoff,
    /// This design owner's word, which `moved` needs.
    pub approver: Option<String>,
}

/// What was sent (reflow2's `SentIntent`), the reply.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Sent {
    /// The record here it came from (for a move, the record it replaced).
    pub node_id: String,
    pub kind: String,
    pub to_design: String,
    pub to_node_id: String,
    /// The reference here that stands in for the record there.
    pub reference: String,
}

fn validation(property: &str, message: impl std::fmt::Display) -> Refused {
    Refused::Refusal(format!(
        "Validation error on {}.{property}: {message}",
        names::record::REQUIREMENT
    ))
}

fn text(properties: &Properties, key: &str) -> Option<String> {
    match properties.get(key) {
        Some(Value::String(s)) if !s.trim().is_empty() => Some(s.clone()),
        _ => None,
    }
}

/// In the receiving design: hold intent another design sent, at `proposed` (reflow2's `receive_from_design`).
/// Refused when the requirement is already here and no longer `proposed`: once this design's owner has ruled on it,
/// a sender cannot rewrite it. A requirement still `proposed` here takes the sender's words, keeping what they do
/// not name, as reflow2 writes it, with no earlier version kept.
pub fn receive(
    batch: &mut dyn Writer,
    this_design: &str,
    args: ReceiveFromDesign,
) -> Result<Received, Refused> {
    if let Some(who) = args.sender.as_deref() {
        checked(approver_must_exist(
            &*batch,
            Some(who),
            "receive_from_design",
        ))?;
    }
    let id = args.id;
    if let Some(existing) = batch.record(names::record::REQUIREMENT, &id)? {
        let status = text(&existing.properties, "status").unwrap_or_default();
        if !status.is_empty() && status != LANDING_STATUS {
            return Err(validation(
                "status",
                format!(
                    "'{id}' is already {status} here: this design's owner has ruled on it, so a sender cannot \
                     rewrite it. Send it as a new requirement, or ask the owner to reopen it"
                ),
            ));
        }
    }
    let reference = ensure_reference(
        batch,
        this_design,
        &args.from_design,
        &args.from_node_id,
        Some(args.kind.sent_type()),
        args.from_name.as_deref(),
    )?;
    let mut props = batch
        .record(names::record::REQUIREMENT, &id)?
        .map(|r| r.properties)
        .unwrap_or_default();
    let mut put = |k: &str, v: &str| props.insert(k.to_string(), Value::String(v.to_string()));
    put("name", &args.name);
    put("statement", &args.statement);
    put("status", LANDING_STATUS);
    put("provenance", "imported");
    put("lineage", args.kind.lineage());
    put("received_from_design", &args.from_design);
    put("received_from_node", &args.from_node_id);
    put("received_kind", args.kind.as_str());
    batch.put_record(names::record::REQUIREMENT, &id, props, Expect::Either)?;
    let link = match args.kind {
        Handoff::Piece => Some(names::link::DECOMPOSES),
        Handoff::Derived => Some(names::link::GOVERNED_BY),
        Handoff::Moved => None,
    };
    if let Some(link) = link {
        batch.put_link(
            link,
            names::record::REQUIREMENT,
            &id,
            names::record::RESOURCE,
            &reference,
            Properties::new(),
        )?;
    }
    if let Some(who) = args
        .sender
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        checked(authored_by(
            batch,
            names::record::REQUIREMENT,
            &id,
            who,
            "author",
            None,
        ))?;
    }
    Ok(Received {
        requirement_id: id,
        name: args.name,
        status: LANDING_STATUS.to_string(),
        kind: args.kind.as_str().to_string(),
        from_design: args.from_design,
        from_node_id: args.from_node_id,
    })
}

/// Every requirement another design sent here, in id order, with the status this design's owner has given it
/// (reflow2's `received_intents`). It reads every requirement: what marks one as received is no indexed property.
pub fn received<R: Reader + ?Sized>(reader: &R) -> Result<Vec<Received>, GraphError> {
    let mut out = Vec::new();
    for record in reader.records_of_type(names::record::REQUIREMENT)? {
        let record = record?;
        let get = |key: &str| text(&record.properties, key);
        let Some(from_design) = get("received_from_design") else {
            continue;
        };
        out.push(Received {
            name: get("name").unwrap_or_default(),
            status: get("status").unwrap_or_else(|| LANDING_STATUS.to_string()),
            kind: get("received_kind").unwrap_or_default(),
            from_node_id: get("received_from_node").unwrap_or_default(),
            from_design,
            requirement_id: record.id,
        });
    }
    out.sort_by(|a, b| a.requirement_id.cmp(&b.requirement_id));
    Ok(out)
}

/// Everything this design sent to another, in the order of its references here (reflow2's `sent_intents`).
pub fn sent<R: Reader + ?Sized>(reader: &R) -> Result<Vec<Sent>, GraphError> {
    let mut out = Vec::new();
    for record in reference_records(reader)? {
        let get = |key: &str| text(&record.properties, key);
        let Some(kind) = get("sent_kind") else {
            continue;
        };
        out.push(Sent {
            node_id: get("sent_from_node").unwrap_or_default(),
            kind,
            to_design: get("design_graph_id").unwrap_or_default(),
            to_node_id: get("design_node_id").unwrap_or_default(),
            reference: record.id,
        });
    }
    Ok(out)
}

/// The checks every send makes before it reads the record sent (reflow2's handler): a move settles the
/// requirement here, so it needs an approver; an approver named must be a contributor of this design.
pub(crate) fn may_send(batch: &dyn Writer, args: &SendToDesign) -> Result<(), Refused> {
    let tool = "send_to_design";
    gate(
        tool,
        args.kind == Handoff::Moved,
        args.approver.as_deref(),
        "a requirement moved out of this design",
        Unsigned::Refused,
    )
    .map_err(Refused::Refusal)?;
    checked(approver_must_exist(batch, args.approver.as_deref(), tool))
}

/// The record sent, of the type its hand-off sends, or reflow2's refusal naming that type.
pub(crate) fn record_sent(batch: &dyn Writer, args: &SendToDesign) -> Result<Record, Refused> {
    let record_type = args.kind.sent_type();
    batch
        .record(record_type, &args.node_id)?
        .ok_or_else(|| Refused::Refusal(not_found(record_type, &args.node_id)))
}

/// Where the record went: the reference here for the requirement there, named by `to_name` or else by the record
/// sent, marked with the hand-off and the record it came from (reflow2's `send_to_design`, its common part); the
/// reference's id.
pub(crate) fn record_where_it_went(
    batch: &mut dyn Writer,
    this_design: &str,
    args: &SendToDesign,
    sent: &Record,
) -> Result<String, Refused> {
    let shown = args
        .to_name
        .clone()
        .or_else(|| text(&sent.properties, "name"));
    let reference = ensure_reference(
        batch,
        this_design,
        &args.to_design,
        &args.to_node_id,
        Some(names::record::REQUIREMENT),
        shown.as_deref(),
    )?;
    let mut props = batch
        .record(names::record::RESOURCE, &reference)?
        .map(|r| r.properties)
        .unwrap_or_default();
    props.insert("sent_kind".into(), Value::String(args.kind.as_str().into()));
    props.insert("sent_from_node".into(), Value::String(args.node_id.clone()));
    batch.put_record(names::record::RESOURCE, &reference, props, Expect::Existing)?;
    Ok(reference)
}

/// The reply of a send, alike for both units' sides.
pub(crate) fn sent_reply(args: &SendToDesign, reference: String) -> Sent {
    Sent {
        node_id: args.node_id.clone(),
        kind: args.kind.as_str().to_string(),
        to_design: args.to_design.clone(),
        to_node_id: args.to_node_id.clone(),
        reference,
    }
}

/// In the sending design: record where a requirement went, and for a move, hand it over (reflow2's
/// `send_to_design` with `moved` or `piece`). A move is refused while a capability here still satisfies the
/// requirement; it drops the requirement here, its reference obsoleting it, and carries the approver's signature.
/// An approver named with `piece` is checked and not drawn, as in reflow2.
pub fn send(
    batch: &mut dyn Writer,
    this_design: &str,
    args: SendToDesign,
) -> Result<Sent, Refused> {
    if args.kind == Handoff::Derived {
        return crate::decision::send(batch, this_design, args);
    }
    may_send(batch, &args)?;
    let sent_record = record_sent(batch, &args)?;
    let id = &args.node_id;
    if args.kind == Handoff::Moved {
        let mut satisfiers = Vec::new();
        for link in batch.links_in(id, Some(names::link::SATISFIES))? {
            satisfiers.push(link?.from);
        }
        if !satisfiers.is_empty() {
            return Err(validation(
                "kind",
                format!(
                    "'{id}' is still satisfied here by {}, so it is not wholly the receiver's. Re-home those \
                     capabilities first, or send it as a `piece` and keep it here",
                    satisfiers.join(", ")
                ),
            ));
        }
    }
    let reference = record_where_it_went(batch, this_design, &args, &sent_record)?;
    match args.kind {
        Handoff::Moved => {
            let evidence = Properties::from_iter([(
                "evidence".to_string(),
                Value::String(format!(
                    "moved to {} in design {}",
                    args.to_node_id, args.to_design
                )),
            )]);
            batch.put_link(
                names::link::OBSOLETES,
                names::record::RESOURCE,
                &reference,
                names::record::REQUIREMENT,
                id,
                evidence,
            )?;
            let mut props = sent_record.properties;
            props.insert("status".into(), Value::String("dropped".into()));
            props.insert(
                "moved_to_design".into(),
                Value::String(args.to_design.clone()),
            );
            props.insert(
                "moved_to_node".into(),
                Value::String(args.to_node_id.clone()),
            );
            batch.put_record(names::record::REQUIREMENT, id, props, Expect::Existing)?;
            let approver = args.approver.as_deref().map(str::trim);
            checked(sign_as_approver(
                batch,
                names::record::REQUIREMENT,
                id,
                approver,
                None,
            ))?;
        }
        Handoff::Piece | Handoff::Derived => {
            batch.put_link(
                names::link::DECOMPOSES,
                names::record::RESOURCE,
                &reference,
                names::record::REQUIREMENT,
                id,
                Properties::new(),
            )?;
        }
    }
    Ok(sent_reply(&args, reference))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_hand_off_sends_its_type_and_lands_its_lineage() {
        assert_eq!(Handoff::Derived.sent_type(), "Decision");
        assert_eq!(Handoff::Moved.sent_type(), "Requirement");
        assert_eq!(Handoff::Piece.lineage(), "decomposed");
        assert_eq!(Handoff::Derived.lineage(), "derived");
        assert_eq!(Handoff::Moved.lineage(), "original");
        let kind: Handoff = serde_json::from_str("\"piece\"").unwrap();
        assert_eq!(kind, Handoff::Piece);
        assert!(serde_json::from_str::<Handoff>("\"copied\"").is_err());
    }
}
