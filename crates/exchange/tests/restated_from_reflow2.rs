//! reflow2 0.105.0's `crates/reflow2-core/tests/export.rs`, restated on flo2-core, with reflow2's fault words.
//!
//! Each expected refusal below is reflow2 0.105.0's own, captured with its binary on 2026-12-06 from the same
//! document. Not restated: the parts that ask `detect_gaps` (a later build) and `mirror_surface` (not served).

mod common;

use common::*;
use exchange::{ExportDocument, ExportedNode, ImportOptions};
use graph::{Expect, Reader as _, Value, Writer as _, WriterFacts, props};

/// The property the whole item rests on: a design survives the round trip.
#[test]
fn a_design_survives_export_and_import() {
    let doc = export(&a_design());
    assert!(doc.nodes.len() >= 5 && !doc.edges.is_empty());

    let restored = empty();
    let report = import(&restored, &doc).unwrap();
    assert_eq!(report.nodes_written, doc.nodes.len());
    assert_eq!(report.edges_written, doc.edges.len());
    assert!(
        report.skipped_edges.is_empty(),
        "{:?}",
        report.skipped_edges
    );

    let again = export(&restored);
    assert_eq!(again.nodes, doc.nodes, "nodes must round-trip exactly");
    assert_eq!(again.edges, doc.edges, "edges must round-trip exactly");
    let req = restored
        .view()
        .record("Requirement", "req:offline")
        .unwrap()
        .unwrap();
    assert_eq!(req.properties["status"].as_str(), Some("accepted"));
    assert_eq!(
        req.properties["statement"].as_str(),
        Some("Must work without a network.")
    );
}

#[test]
fn two_exports_of_an_unchanged_graph_are_byte_identical() {
    let g = a_design();
    let a = export(&g).to_file_text().unwrap();
    let b = export(&g).to_file_text().unwrap();
    assert_eq!(a, b);
    let c = export(&a_design()).to_file_text().unwrap();
    // The same design written again differs only in its id, which reflow2's test design shares.
    assert_eq!(a, c, "an identical design must serialize identically");

    let doc = export(&g);
    let req = doc
        .nodes
        .iter()
        .find(|n| n.node_id == "req:offline")
        .unwrap();
    let keys: Vec<&String> = req.properties.keys().collect();
    let mut sorted = keys.clone();
    sorted.sort();
    assert_eq!(keys, sorted);
}

#[test]
fn the_export_records_which_reflow2_wrote_it() {
    let doc = export(&a_design());
    let stamp = doc.stamp.as_ref().expect("an export is stamped");
    assert!(stamp.node_types >= 27, "{stamp:?}");
    assert_eq!(stamp.reflow2_version, "0.105.0");
}

#[test]
fn a_stampless_document_imports_and_is_reported_unstamped() {
    let doc = export(&a_design());
    let mut value = doc.to_value().unwrap();
    value.as_object_mut().unwrap().remove("stamp");
    let stampless = ExportDocument::from_text(&value.to_string()).unwrap();
    assert!(stampless.is_unstamped());

    let report = import(&empty(), &stampless).unwrap();
    assert_eq!(report.nodes_written, doc.nodes.len());
    let note = report
        .provenance_note
        .expect("an unstamped import is reported");
    assert_eq!(
        note,
        "the document had no stamp — imported as unstamped (a hand-authored or third-party document, not one \
         flo2-core or reflow2 exported); provenance and the upgrade-direction check cannot be run on it"
    );
    assert!(import(&empty(), &doc).unwrap().provenance_note.is_none());
}

#[test]
fn an_edge_with_a_missing_endpoint_is_reported() {
    let mut doc = export(&a_design());
    doc.nodes.retain(|n| n.node_id != "cmp:node");
    let report = import(&empty(), &doc).unwrap();
    assert_eq!(
        report.skipped_edges,
        ["ALLOCATED_TO cap:read -> cmp:node (endpoint not in the document or the graph)"]
    );
}

#[test]
fn a_bad_document_imports_nothing() {
    let mut doc = export(&a_design());
    doc.nodes.push(ExportedNode {
        node_type: "NotAType".into(),
        node_id: "x:1".into(),
        properties: Default::default(),
        stamps: Default::default(),
        last_written: None,
    });
    let g = empty();
    let err = import(&g, &doc).expect_err("an unknown type fails loud");
    assert!(
        err.to_string()
            .ends_with("  - nodes[5] x:1: Unknown node type: NotAType"),
        "{err}"
    );
    assert_eq!(
        export(&g).nodes.len(),
        0,
        "a failed import leaves nothing behind"
    );
}

#[test]
fn importing_an_old_document_backfills_new_defaults() {
    let mut doc = export(&a_design());
    for n in &mut doc.nodes {
        if n.node_id == "req:offline" {
            n.properties.remove("status");
            n.properties.remove("priority");
        }
    }
    let g = empty();
    import(&g, &doc).unwrap();
    let req = g
        .view()
        .record("Requirement", "req:offline")
        .unwrap()
        .unwrap();
    assert_eq!(req.properties["status"].as_str(), Some("proposed"));
    assert_eq!(req.properties["priority"].as_str(), Some("medium"));
    assert_eq!(
        req.properties["statement"].as_str(),
        Some("Must work without a network.")
    );
}

#[test]
fn the_export_carries_a_verifiable_content_hash() {
    let g = a_design();
    let doc = export(&g);
    let hash = doc.content_hash.clone().unwrap();
    assert!(
        hash.starts_with("sha256:") && hash.len() == 7 + 64,
        "{hash}"
    );
    assert_eq!(doc.verify_content_hash(), Some(true));
    assert_eq!(export(&g).content_hash.unwrap(), hash);

    let g2 = empty();
    import(&g2, &doc).unwrap();
    put(
        &g2,
        &[(
            "Capability",
            "cap:log",
            props! {"name" => "Log readings", "description" => "writes them down"},
        )],
        &[],
    );
    assert_ne!(export(&g2).content_hash.unwrap(), hash);
}

#[test]
fn the_content_hash_excludes_stamp_and_chain() {
    let doc = export(&a_design());
    let mut relabelled = doc.clone();
    relabelled.stamp.as_mut().unwrap().reflow2_version = "9.9.9".into();
    relabelled.prev_content_hash = Some("sha256:0000".into());
    assert_eq!(
        doc.compute_content_hash(),
        relabelled.compute_content_hash()
    );
}

#[test]
fn tampering_and_prehash_documents_are_distinguished() {
    let mut doc = export(&a_design());
    doc.nodes[0]
        .properties
        .insert("name".into(), Value::from("edited by hand"));
    assert_eq!(doc.verify_content_hash(), Some(false));
    let note = import(&empty(), &doc).unwrap().integrity_note.unwrap();
    assert_eq!(
        note,
        "the document's content_hash does not match its content — it was edited outside flo2-core or reflow2 or \
         corrupted since it was exported"
    );
    doc.content_hash = None;
    assert_eq!(doc.verify_content_hash(), None);
    assert!(import(&empty(), &doc).unwrap().integrity_note.is_none());
}

#[test]
fn the_chain_advances_on_change_and_holds_still_otherwise() {
    let g = a_design();
    let mut first = export(&g);
    first.prev_content_hash = Some("sha256:ancestor".into());
    let mut same = export(&g);
    same.chain_after(&first);
    assert_eq!(same.prev_content_hash.as_deref(), Some("sha256:ancestor"));

    let g2 = empty();
    import(&g2, &first).unwrap();
    put(
        &g2,
        &[(
            "Capability",
            "cap:log",
            props! {"name" => "Log readings", "description" => "writes them down"},
        )],
        &[],
    );
    let mut changed = export(&g2);
    changed.chain_after(&first);
    assert_eq!(
        changed.prev_content_hash,
        Some(first.compute_content_hash())
    );
}

#[test]
fn the_chain_grows_from_an_unhashed_predecessor() {
    let mut old = export(&a_design());
    old.content_hash = None;
    let g2 = empty();
    import(&g2, &old).unwrap();
    put(
        &g2,
        &[(
            "Capability",
            "cap:log",
            props! {"name" => "Log readings", "description" => "writes them down"},
        )],
        &[],
    );
    let mut new = export(&g2);
    new.chain_after(&old);
    assert_eq!(new.prev_content_hash, Some(old.compute_content_hash()));
}

#[test]
fn a_hand_authored_document_needs_no_graph_id_or_stamp() {
    let d = doc(
        r#"{"nodes":[{"node_type":"Requirement","node_id":"req:hand",
             "properties":{"name":"Hand-authored","statement":"Written by an agent"}}],
            "edges":[]}"#,
    );
    assert!(d.graph_id.is_empty());
    assert!(d.is_unstamped());
    let g = empty();
    assert_eq!(import(&g, &d).unwrap().nodes_written, 1);
    assert!(holds(&g, "Requirement", "req:hand"));
}

#[test]
fn a_document_may_omit_the_edge_list_entirely() {
    let d = doc(
        r#"{"nodes":[{"node_type":"Requirement","node_id":"req:only",
             "properties":{"name":"Only","statement":"No edges yet"}}]}"#,
    );
    assert_eq!(import(&empty(), &d).unwrap().nodes_written, 1);
}

#[test]
fn every_fault_in_the_document_is_reported_in_one_response() {
    let d = doc(r#"{"nodes":[
             {"node_type":"Requirement","node_id":"req:ok","properties":{"name":"Fine","statement":"Valid"}},
             {"node_type":"Requirement","node_id":"req:bad-status","properties":{"name":"Bad","statement":"S","status":"not-a-status"}},
             {"node_type":"NoSuchType","node_id":"x:1","properties":{}},
             {"node_type":"Requirement","node_id":"req:missing-statement","properties":{"name":"No statement"}}
           ],"edges":[]}"#);
    let g = empty();
    let msg = import(&g, &d)
        .expect_err("the document is invalid")
        .to_string();
    assert_eq!(
        msg,
        "Validation error on GraphExport.nodes/edges: 3 item(s) in this document are invalid, and NOTHING was \
         written — the import is all-or-nothing. Every one is listed so you can fix them in one edit rather than \
         learning them one import at a time:\n  - nodes[1] req:bad-status: Validation error on \
         Requirement.status: invalid enum value 'not-a-status', expected one of [\"proposed\", \"accepted\", \
         \"deferred\", \"dropped\", \"met\"]\n  - nodes[2] x:1: Unknown node type: NoSuchType\n  - nodes[3] \
         req:missing-statement: Validation error on Requirement.statement: required property is missing"
    );
    assert!(
        !holds(&g, "Requirement", "req:ok"),
        "a rejected import writes nothing at all"
    );
}

#[test]
fn edge_faults_are_collected_beside_node_faults() {
    let d = doc(r#"{"nodes":[
             {"node_type":"Requirement","node_id":"req:a","properties":{"name":"A","statement":"S"}},
             {"node_type":"Requirement","node_id":"req:b","properties":{"name":"B","statement":"S"}}
           ],
           "edges":[{"edge_type":"NO_SUCH_EDGE","from_id":"req:a","to_id":"req:b"}]}"#);
    let g = empty();
    let msg = import(&g, &d).expect_err("bad edge type").to_string();
    assert_eq!(
        msg,
        "Validation error on GraphExport.nodes/edges: 1 item(s) in this document are invalid, and NOTHING was \
         written — the import is all-or-nothing. Every one is listed so you can fix them in one edit rather than \
         learning them one import at a time:\n  - edges[0] NO_SUCH_EDGE req:a -> req:b: Unknown edge type: \
         NO_SUCH_EDGE"
    );
    assert!(!holds(&g, "Requirement", "req:a"), "still all-or-nothing");
}

#[test]
fn a_valid_document_still_imports_whole() {
    let d = doc(r#"{"nodes":[
             {"node_type":"Requirement","node_id":"req:a","properties":{"name":"A","statement":"S"}},
             {"node_type":"Capability","node_id":"cap:a","properties":{"name":"CapA","description":"D"}}
           ],
           "edges":[{"edge_type":"SATISFIES","from_id":"cap:a","to_id":"req:a"}]}"#);
    let r = import(&empty(), &d).expect("valid");
    assert_eq!((r.nodes_written, r.edges_written), (2, 1));
    assert!(r.skipped_edges.is_empty());
}

#[test]
fn a_document_written_by_a_newer_reflow2_is_refused_unless_accepted() {
    let mut d = export(&a_design());
    d.stamp.as_mut().unwrap().reflow2_version = "99.0.0".into();
    let g = empty();
    let msg = import(&g, &d)
        .expect_err("a document from the future is refused")
        .to_string();
    assert!(
        msg.starts_with(
            "Validation error on GraphExport.stamp.reflow2_version: REFUSED: this document was written by \
             reflow2 99.0.0, and you are running 0.105.0, which is BEHIND it. Nothing was written."
        ),
        "{msg}"
    );
    assert!(msg.contains("accept_newer"), "{msg}");
    assert_eq!(export(&g).nodes.len(), 0, "nothing is written on a refusal");
    let report = import_with(
        &g,
        &d,
        ImportOptions {
            accept_newer: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(report.nodes_written, d.nodes.len());
}

#[test]
fn a_document_from_this_or_an_older_reflow2_imports_without_ceremony() {
    let mut d = export(&a_design());
    import(&empty(), &d).expect("same version");
    d.stamp.as_mut().unwrap().reflow2_version = "0.1.0".into();
    import(&empty(), &d).expect("older writer");
}

/// The schema version a file is stamped with is compared with nothing, as in reflow2 0.105.0, whose import of one file
/// compares the format's version alone. What the file brings is checked against the schema here (interface 11,
/// section 4, rule 10).
#[test]
fn a_file_stamped_with_another_schema_version_imports_as_any_other() {
    let design = a_design();
    let own = export(&design).stamp.unwrap().schema_version;
    for stamped in [own - 1, own + 1] {
        let mut d = export(&design);
        d.stamp.as_mut().unwrap().schema_version = stamped;
        let g = empty();
        let report = import(&g, &d).expect("imported as any other");
        assert_eq!(report.nodes_written, d.nodes.len());
        assert_eq!(export(&g).content_hash, d.content_hash);
    }
}

#[test]
fn an_import_reports_the_values_it_materialised() {
    let mut d = export(&a_design());
    let schema = schema::the_schema();
    let mut removed = None;
    'outer: for n in d.nodes.iter_mut() {
        let def = schema.record_type(&n.node_type).unwrap();
        for (property, p) in &def.properties {
            if let Some(default) = &p.default
                && n.properties.get(property) == Some(default)
            {
                n.properties.remove(property);
                removed = Some((
                    n.node_type.clone(),
                    property.clone(),
                    n.node_id.clone(),
                    default.clone(),
                ));
                break 'outer;
            }
        }
    }
    let (node_type, property, node_id, value) = removed.expect("a property equal to its default");
    let key = format!("{node_type}.{property}");
    let g = empty();
    let report = import(&g, &d).unwrap();
    assert_eq!(
        report.materialized.get(&key).copied(),
        Some(1),
        "{:?}",
        report.materialized
    );
    assert_eq!(report.materialized.len(), 1, "{:?}", report.materialized);
    let stored = g.view().record(&node_type, &node_id).unwrap().unwrap();
    assert_eq!(stored.properties.get(&property), Some(&value));

    let full = import(&empty(), &export(&a_design())).unwrap();
    assert!(full.materialized.is_empty(), "{:?}", full.materialized);
}

/// Not in reflow2's file: the artifact's checksum is left out while it equals the acceptance a change records,
/// with reflow2's note, and put back on import.
#[test]
fn an_accepted_checksum_is_left_out_and_put_back() {
    let g = a_design();
    let mut batch = g.batch(WAIT, WriterFacts::nobody("a test")).unwrap();
    batch
        .put_record(
            "ChangeEvent",
            "chg:accept",
            props! {"name" => "Accept the file", "change_type" => "baseline_established"},
            Expect::New,
        )
        .unwrap();
    batch
        .put_link(
            "CHANGED",
            "ChangeEvent",
            "chg:accept",
            "Artifact",
            "art:read",
            props! {"accepted_baseline" => true, "checksum_after" => "sha256:abc", "accepted_seq" => 1},
        )
        .unwrap();
    batch.commit().unwrap();
    let d = export(&g);
    let art = d.nodes.iter().find(|n| n.node_id == "art:read").unwrap();
    assert!(!art.properties.contains_key("checksum"));
    assert!(
        d.reading_notes.contains_key("artifact_checksums"),
        "{:?}",
        d.reading_notes.keys()
    );
    let back = empty();
    import(&back, &d).unwrap();
    let stored = back.view().record("Artifact", "art:read").unwrap().unwrap();
    assert_eq!(stored.properties["checksum"].as_str(), Some("sha256:abc"));
    assert_eq!(export(&back).content_hash, d.content_hash);
}

/// Checked against reflow2 0.105.0 on 2026-12-06: a link to a record the import refused is a fault of its own.
#[test]
fn a_link_to_a_refused_record_is_a_fault_of_its_own() {
    let d = doc(r#"{"nodes":[
             {"node_type":"Capability","node_id":"cap:a","properties":{"name":"A","description":"D"}},
             {"node_type":"Component","node_id":"cmp:b","properties":{"name":"B","purpose":"P","status":"nonsense"}}
           ],"edges":[{"edge_type":"ALLOCATED_TO","from_id":"cap:a","to_id":"cmp:b"}]}"#);
    let msg = import(&empty(), &d).unwrap_err().to_string();
    assert!(
        msg.ends_with(
            ":\n  - nodes[1] cmp:b: Validation error on Component.status: invalid enum value 'nonsense', expected \
             one of [\"planned\", \"in_progress\", \"realized\", \"verified\"]\n  - edges[0] ALLOCATED_TO cap:a -> \
             cmp:b: Node not found: Component cmp:b"
        ),
        "{msg}"
    );
}

/// A file that holds a record of a type nobody declares, and links at it, is refused with every fault listed, in the
/// words of reflow2 0.105.0's own refusal of this document (captured with its program on 2026-12-26). Until then the
/// import ended at the first such link with the type alone, and listed nothing.
#[test]
fn links_at_a_record_of_an_unknown_type_are_faults_beside_every_other() {
    let document = doc(r#"{"nodes": [
            {"node_type": "Gizmo", "node_id": "giz:1", "properties": {"name": "g"}},
            {"node_type": "Requirement", "node_id": "req:1",
             "properties": {"name": "r", "statement": "s", "status": "nonsense"}},
            {"node_type": "Requirement", "node_id": "req:2", "properties": {"name": "r", "statement": "s"}}],
        "edges": [
            {"edge_type": "DEPENDS_ON", "from_id": "giz:1", "to_id": "req:2", "properties": {}},
            {"edge_type": "DEPENDS_ON", "from_id": "req:2", "to_id": "giz:1", "properties": {}},
            {"edge_type": "DEPENDS_ON", "from_id": "req:2", "to_id": "req:1", "properties": {}},
            {"edge_type": "DEPENDS_ON", "from_id": "req:1", "to_id": "giz:1", "properties": {}}]}"#);
    let refused = import(&empty(), &document).unwrap_err().to_string();
    let listed: Vec<&str> = refused.split("\n  - ").skip(1).collect();
    assert_eq!(
        listed,
        [
            "nodes[0] giz:1: Unknown node type: Gizmo",
            "nodes[1] req:1: Validation error on Requirement.status: invalid enum value 'nonsense', expected one of \
             [\"proposed\", \"accepted\", \"deferred\", \"dropped\", \"met\"]",
            "edges[0] DEPENDS_ON giz:1 -> req:2: Node not found: Gizmo giz:1",
            "edges[1] DEPENDS_ON req:2 -> giz:1: Node not found: Gizmo giz:1",
            "edges[2] DEPENDS_ON req:2 -> req:1: Node not found: Requirement req:1",
            "edges[3] DEPENDS_ON req:1 -> giz:1: Node not found: Requirement req:1",
        ]
    );
}

/// The paired properties and links brought into step, each of the four ways, as reflow2 0.105.0's own reply to this document
/// says it (captured with its program on 2026-12-26), and the one line of them for a person.
#[test]
fn a_pair_out_of_step_is_repaired_and_each_repair_is_said() {
    let document = doc(r#"{"nodes": [
            {"node_type": "Requirement", "node_id": "req:1", "properties": {"name": "r", "statement": "s"}},
            {"node_type": "Requirement", "node_id": "req:2", "properties": {"name": "r2", "statement": "s2"}},
            {"node_type": "TemporalFact", "node_id": "fact:1", "properties": {"name": "f", "subject_id": "req:1"}},
            {"node_type": "DimensionAssessment", "node_id": "dim:1",
             "properties": {"target_id": "req:1", "dimension": "performance"}},
            {"node_type": "Flow", "node_id": "flow:1", "properties": {"name": "f", "entry_point": "cap:a"}}],
        "edges": [
            {"edge_type": "HAS_TEMPORAL_FACT", "from_id": "req:2", "to_id": "fact:1", "properties": {}},
            {"edge_type": "ASSESSED_ON", "from_id": "dim:1", "to_id": "req:2", "properties": {}}]}"#);
    let g = empty();
    let repairs = import(&g, &document).unwrap().twin_repairs;
    assert_eq!(
        repairs.added,
        [
            "ASSESSED_ON dim:1 -> req:1 (the copy of DimensionAssessment.target_id)",
            "HAS_TEMPORAL_FACT req:1 -> fact:1 (the copy of TemporalFact.subject_id)",
        ]
    );
    assert_eq!(
        repairs.moved,
        [
            "HAS_TEMPORAL_FACT req:2 -> fact:1 became ABOUT_ENTITY fact:1 -> req:2 (TemporalFact.subject_id names 'req:1')"
        ]
    );
    assert_eq!(
        repairs.removed,
        ["ASSESSED_ON dim:1 -> req:2 removed (DimensionAssessment.target_id names 'req:1')"]
    );
    assert_eq!(
        repairs.retired_properties,
        ["Flow flow:1.entry_point = 'cap:a' removed \
             (dec:a-flows-order-is-its-step-order-and-entry-and-exit-are-computed)"]
    );
    let summary = repairs.summary().unwrap();
    assert!(
        summary.starts_with("repaired 5 relation(s) stored twice"),
        "{summary}"
    );
    assert!(
        summary.contains(
            "2 derived edge(s) added, 1 moved to the edge that means it, 1 removed, 1 retired"
        ),
        "{summary}"
    );
    // Imported again, nothing is left to repair, and nothing is said.
    let again = import(&g, &export(&g)).unwrap().twin_repairs;
    assert!(again.is_empty() && again.summary().is_none(), "{again:?}");
}
