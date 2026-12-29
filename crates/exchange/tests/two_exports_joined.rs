//! Two exports of one design joined, rule by rule (interface 11, section 6a). Nothing is opened: three documents in, one out.

use std::collections::BTreeMap;

use exchange::{ExportDocument, Merged, Side, merge};
use serde_json::{Value, json};

/// A document of records `(id, statement)` and links `(from, to, note)`.
fn document(records: &[(&str, &str)], links: &[(&str, &str, &str)]) -> ExportDocument {
    let nodes: Vec<Value> = records
        .iter()
        .map(|(id, says)| json!({"node_type": "Requirement", "node_id": id, "properties": {"name": id, "statement": says}}))
        .collect();
    let edges: Vec<Value> = links
        .iter()
        .map(|(from, to, note)| json!({"edge_type": "DEPENDS_ON", "from_id": from, "to_id": to, "properties": {"note": note}}))
        .collect();
    of(json!({"graph_id": "abcdabcdabcdabcd", "nodes": nodes, "edges": edges}))
}

fn of(value: Value) -> ExportDocument {
    ExportDocument::from_text(&value.to_string()).unwrap()
}

fn joined(three: [&ExportDocument; 3]) -> Merged {
    merge(three[0], three[1], three[2], &BTreeMap::new()).unwrap()
}

fn decided(three: [&ExportDocument; 3], side: Side) -> Merged {
    let answers = joined(three)
        .conflicts
        .into_iter()
        .map(|c| (c.id, side))
        .collect();
    merge(three[0], three[1], three[2], &answers).unwrap()
}

fn holds(merged: &Merged) -> Vec<(String, Value)> {
    let nodes = &merged.document.as_ref().unwrap().nodes;
    nodes
        .iter()
        .map(|n| (n.node_id.clone(), json!(n.properties["statement"])))
        .collect()
}

const BASE: &[(&str, &str)] = &[("req:a", "A"), ("req:b", "B")];

#[test]
fn what_one_side_changed_is_taken_whichever_side_it_is() {
    let base = document(BASE, &[("req:a", "req:b", "x")]);
    let one = document(
        &[("req:a", "A2"), ("req:b", "B"), ("req:c", "C")],
        &[("req:a", "req:b", "y")],
    );
    let other = document(
        &[("req:a", "A"), ("req:b", "B2")],
        &[("req:a", "req:b", "x"), ("req:b", "req:a", "z")],
    );
    let there = joined([&base, &one, &other]);
    let back = joined([&base, &other, &one]);
    assert_eq!(
        holds(&there),
        [
            ("req:a".into(), json!("A2")),
            ("req:b".into(), json!("B2")),
            ("req:c".into(), json!("C"))
        ]
    );
    let (there, back) = (there.document.unwrap(), back.document.unwrap());
    assert_eq!((&there.nodes, &there.edges), (&back.nodes, &back.edges));
    assert_eq!(there.edges.len(), 2);
    assert_eq!(json!(there.edges[0].properties["note"]), json!("y"));
    assert_eq!(there.verify_content_hash(), Some(true));
    assert_eq!(there.prev_content_hash, Some(one.effective_content_hash()));
}

#[test]
fn a_document_joined_with_itself_or_an_unchanged_one_is_the_other() {
    let (base, ours) = (document(BASE, &[]), document(&[("req:a", "A2")], &[]));
    for three in [
        [&base, &ours, &ours],
        [&base, &ours, &base],
        [&base, &base, &ours],
    ] {
        assert_eq!(holds(&joined(three)), [("req:a".into(), json!("A2"))]);
    }
}

#[test]
fn what_both_changed_is_asked_with_both_values_and_the_answer_is_taken() {
    let base = document(BASE, &[]);
    let (ours, theirs) = (
        document(&[("req:a", "O"), ("req:b", "B")], &[]),
        document(&[("req:a", "T"), ("req:b", "B")], &[]),
    );
    let asked = joined([&base, &ours, &theirs]);
    assert!(asked.document.is_none());
    assert_eq!(asked.conflicts.len(), 1);
    let question = &asked.conflicts[0].question;
    assert!(
        ["req:a", "statement", "\"A\"", "\"O\"", "\"T\""]
            .iter()
            .all(|w| question.contains(w)),
        "{question}"
    );
    for (side, says) in [(Side::Base, "A"), (Side::Ours, "O"), (Side::Theirs, "T")] {
        assert_eq!(holds(&decided([&base, &ours, &theirs], side))[0].1, says);
    }
    let unknown = BTreeMap::from([("merge:0".to_string(), Side::Ours)]);
    assert!(
        merge(&base, &ours, &theirs, &unknown)
            .unwrap_err()
            .contains("merge:0")
    );
    assert_eq!(
        (Side::named("theirs"), Side::named("mine")),
        (Some(Side::Theirs), None)
    );
}

#[test]
fn a_record_taken_out_goes_only_when_the_other_side_did_nothing_with_it() {
    let base = document(BASE, &[]);
    let out = document(&[("req:a", "A")], &[]);
    assert_eq!(holds(&joined([&base, &out, &base])).len(), 1);

    let changed = document(&[("req:a", "A"), ("req:b", "B2")], &[]);
    assert_eq!(joined([&base, &out, &changed]).conflicts.len(), 1);
    assert_eq!(
        holds(&decided([&base, &out, &changed], Side::Theirs))[1].1,
        "B2"
    );
    assert_eq!(
        holds(&decided([&base, &out, &changed], Side::Ours)).len(),
        1
    );

    // A link drawn to it is work on it too: joined without asking, the link would be left with no end.
    let linked = document(BASE, &[("req:a", "req:b", "new")]);
    for (three, keeps, takes_out) in [
        ([&base, &out, &linked], Side::Theirs, Side::Ours),
        ([&base, &linked, &out], Side::Ours, Side::Theirs),
    ] {
        let asked = joined(three);
        assert_eq!(asked.conflicts.len(), 1, "{asked:?}");
        let kept = decided(three, keeps);
        assert_eq!(
            (holds(&kept).len(), kept.document.unwrap().edges.len()),
            (2, 1)
        );
        let gone = decided(three, takes_out);
        assert_eq!(gone.links_left_out, ["DEPENDS_ON req:a -> req:b"]);
        assert_eq!(
            (holds(&gone).len(), gone.document.unwrap().edges.len()),
            (1, 0)
        );
    }
}

#[test]
fn a_link_taken_out_on_one_side_and_changed_on_the_other_is_asked() {
    let with = |note| document(BASE, &[("req:a", "req:b", note)]);
    let (base, out, changed) = (with("x"), document(BASE, &[]), with("y"));
    assert!(
        joined([&base, &out, &base])
            .document
            .unwrap()
            .edges
            .is_empty()
    );
    assert_eq!(joined([&base, &out, &changed]).conflicts.len(), 1);
    assert_eq!(
        decided([&base, &out, &changed], Side::Theirs)
            .document
            .unwrap()
            .edges,
        changed.edges
    );
    assert!(
        decided([&base, &out, &changed], Side::Ours)
            .document
            .unwrap()
            .edges
            .is_empty()
    );
    assert_eq!(
        decided([&base, &out, &changed], Side::Base)
            .document
            .unwrap()
            .edges,
        base.edges
    );
}

#[test]
fn one_id_of_two_types_is_asked_whole() {
    let typed = |t: &str| {
        of(
            json!({"graph_id": "abcdabcdabcdabcd", "nodes": [{"node_type": t, "node_id": "x:a", "properties": {"name": t}}]}),
        )
    };
    let (none, ours, theirs) = (document(&[], &[]), typed("Component"), typed("Capability"));
    assert_eq!(joined([&none, &ours, &theirs]).conflicts.len(), 1);
    assert_eq!(
        decided([&none, &ours, &theirs], Side::Theirs)
            .document
            .unwrap()
            .nodes,
        theirs.nodes
    );
    assert!(
        decided([&none, &ours, &theirs], Side::Base)
            .document
            .unwrap()
            .nodes
            .is_empty()
    );
}

#[test]
fn a_record_that_comes_out_as_one_side_had_it_keeps_that_sides_times() {
    let at = |says: &str, name: &str, time: &str| {
        of(
            json!({"graph_id": "abcdabcdabcdabcd", "nodes": [{"node_type": "Requirement", "node_id": "req:a",
            "properties": {"name": name, "statement": says, "server_changed_at": time}}]}),
        )
    };
    let base = at("A", "n", "2026-01-01T00:00:00Z");
    let ours = at("A", "n", "2026-01-02T00:00:00Z");
    let theirs = at("T", "n", "2026-01-03T00:00:00Z");
    let taken = joined([&base, &ours, &theirs]).document.unwrap();
    assert_eq!(taken.nodes[0].stamps, theirs.nodes[0].stamps);
    let ours = at("A", "other", "2026-01-02T00:00:00Z");
    let both = joined([&base, &ours, &theirs]).document.unwrap();
    assert!(
        both.nodes[0].stamps.is_empty(),
        "a record made of both is as new"
    );
}

#[test]
fn exports_of_two_designs_are_refused() {
    let (base, ours) = (document(BASE, &[]), document(BASE, &[]));
    let mut theirs = document(BASE, &[]);
    theirs.graph_id = "bbbbbbbbbbbbbbbb".into();
    assert!(
        merge(&base, &ours, &theirs, &BTreeMap::new())
            .unwrap_err()
            .contains("two designs")
    );
}
