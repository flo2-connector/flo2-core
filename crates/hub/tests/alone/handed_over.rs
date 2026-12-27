//! `receive_from_design` and `send_to_design`: which unit writes a hand-off, with a list in the place of a batch.

use hub::flowdown::{
    Handoff, ReceiveFromDesign, Received, SendToDesign, Sent, SentFrom, receive_from_design,
    send_to_design,
};
use kinds::Refused;

/// What the units were asked to write.
type Written = Vec<String>;

const HERE: &str = "aaaaaaaaaaaaaaaa";

fn held(batch: &mut Written, here: &str, args: ReceiveFromDesign) -> Result<Received, Refused> {
    batch.push(format!(
        "{here} holds {} from {}",
        args.id, args.from_design
    ));
    Ok(Received {
        requirement_id: args.id,
        name: args.name,
        status: "proposed".into(),
        kind: args.kind.as_str().into(),
        from_design: args.from_design,
        from_node_id: args.from_node_id,
    })
}

fn sent(unit: &str, batch: &mut Written, here: &str, args: SendToDesign) -> Result<Sent, Refused> {
    if args.approver.is_none() && args.kind == Handoff::Moved {
        return Err(Refused::Refusal("the unit's own words".into()));
    }
    batch.push(format!("{here}: {unit} sends {} on", args.node_id));
    Ok(Sent {
        node_id: args.node_id,
        kind: args.kind.as_str().into(),
        to_design: args.to_design,
        to_node_id: args.to_node_id,
        reference: "xref:there".into(),
    })
}

#[test]
fn a_hand_off_received_is_held_by_the_unit_as_it_was_given() {
    let mut batch = Written::new();
    let args = ReceiveFromDesign {
        id: "req:in".into(),
        name: "Brought".into(),
        statement: "It was asked there.".into(),
        from_design: "bbbbbbbbbbbbbbbb".into(),
        from_node_id: "req:origin".into(),
        from_name: None,
        kind: Handoff::Piece,
        sender: None,
    };
    let received = receive_from_design(&mut batch, HERE, held, args).unwrap();
    assert_eq!(
        (received.requirement_id.as_str(), received.kind.as_str()),
        ("req:in", "piece")
    );
    assert_eq!(
        batch,
        ["aaaaaaaaaaaaaaaa holds req:in from bbbbbbbbbbbbbbbb"]
    );
}

/// A decision's unit writes what a decision makes the receiver do, and a requirement's the rest; a unit's refusal is
/// passed on as it is.
#[test]
fn a_hand_off_is_sent_by_the_unit_of_the_record_it_hands_over() {
    let units = SentFrom {
        requirement: |batch: &mut Written, here, args| sent("a requirement", batch, here, args),
        decision: |batch: &mut Written, here, args| sent("a decision", batch, here, args),
    };
    let args = |kind, approver: Option<&str>| SendToDesign {
        node_id: "a:record".into(),
        to_design: "bbbbbbbbbbbbbbbb".into(),
        to_node_id: "req:there".into(),
        to_name: None,
        kind,
        approver: approver.map(Into::into),
    };
    for (kind, unit) in [
        (Handoff::Moved, "a requirement"),
        (Handoff::Piece, "a requirement"),
        (Handoff::Derived, "a decision"),
    ] {
        let mut batch = Written::new();
        let sent = send_to_design(&mut batch, HERE, &units, args(kind, Some("who:owner")));
        assert_eq!(sent.unwrap().kind, kind.as_str());
        assert_eq!(batch, [format!("{HERE}: {unit} sends a:record on")]);
    }
    let mut batch = Written::new();
    let refused = send_to_design(&mut batch, HERE, &units, args(Handoff::Moved, None));
    assert_eq!(
        refused,
        Err(Refused::Refusal("the unit's own words".into()))
    );
    assert!(batch.is_empty());
}
