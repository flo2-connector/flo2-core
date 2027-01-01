//! Who a record and a link was last written for, in a file (interface 11, section 3, rule 4, and section 4, rule 9): said only
//! when it is asked for, outside the content hash, kept by an import as the file's word, and by a merge with what it took.

mod common;

use std::collections::BTreeMap;

use common::*;
use exchange::{ExportDocument, Side, WrittenFor, merge};
use graph::{
    Established, Expect, LastWriter, Reader as _, StampOrigin, Writer as _, WriterFacts, props,
};
use serde_json::{Value, json};

/// The export of `design`, saying who wrote each thing last.
fn with_writers(design: &Design) -> ExportDocument {
    let mut document = export(design);
    exchange::name_last_writers(&*design.view(), &mut document).unwrap();
    document
}

/// `a_design`, whose need `who:mia` has changed since through `who:bot`, and drawn a link from.
fn a_design_mia_changed() -> Design {
    let design = a_design();
    let facts = WriterFacts {
        writes_for: Some("who:mia".into()),
        acting_agent: Some("who:bot".into()),
        ..WriterFacts::nobody("a test")
    };
    let mut batch = design.batch(WAIT, facts).unwrap();
    let words = props! {"name" => "Offline", "statement" => "Works with no network.", "status" => "accepted"};
    batch
        .put_record("Requirement", "req:offline", words, Expect::Existing)
        .unwrap();
    batch
        .put_link(
            "DEPENDS_ON",
            "Requirement",
            "req:offline",
            "Component",
            "cmp:node",
            props! {},
        )
        .unwrap();
    batch.commit().unwrap();
    design
}

fn mia() -> WrittenFor {
    WrittenFor {
        writes_for: Some("who:mia".into()),
        through: Some("who:bot".into()),
    }
}

/// What of `document` names a writer, by id or type.
fn named(document: &ExportDocument) -> Vec<(&str, &WrittenFor)> {
    let nodes = document.nodes.iter();
    let nodes = nodes.filter_map(|n| Some((n.node_id.as_str(), n.last_written.as_ref()?)));
    let edges = document.edges.iter();
    let edges = edges.filter_map(|e| Some((e.edge_type.as_str(), e.last_written.as_ref()?)));
    nodes.chain(edges).collect()
}

#[test]
fn a_file_says_who_wrote_each_thing_last_only_when_it_is_asked_to() {
    let design = a_design_mia_changed();
    let (plain, said) = (export(&design), with_writers(&design));
    assert_eq!(named(&plain), []);
    assert!(!plain.to_file_text().unwrap().contains("last_written"));
    assert_eq!(
        named(&said),
        [("req:offline", &mia()), ("DEPENDS_ON", &mia())]
    );
    // A member of its own, beside the properties and not among them, and there only where somebody is known.
    let value = said.to_value().unwrap();
    let node = |id: &str| {
        let mut nodes = value["nodes"].as_array().unwrap().iter();
        nodes.find(|n| n["node_id"] == id).unwrap().clone()
    };
    let as_said = json!({"for": "who:mia", "through": "who:bot"});
    assert_eq!(node("req:offline")["last_written"], as_said);
    assert!(node("cap:read").get("last_written").is_none());
    assert!(
        node("req:offline")["properties"]
            .get("last_written")
            .is_none()
    );
    // Outside the hash, which a program that leaves the member out finds right as well.
    assert_eq!(said.content_hash, plain.content_hash);
    let text = said.to_file_text().unwrap();
    let read = ExportDocument::from_text(&text).unwrap();
    assert_eq!(read, said);
    assert_eq!(read.verify_content_hash(), Some(true));
}

#[test]
fn an_import_keeps_whom_the_file_names_as_the_files_word() {
    let file = with_writers(&a_design_mia_changed());
    let design = empty();
    import(&design, &file).unwrap();
    let view = design.view();
    let brought = LastWriter {
        writes_for: Some("who:mia".into()),
        acting_agent: Some("who:bot".into()),
        origin: StampOrigin::Imported,
    };
    let of = |record_type: &str, id: &str| view.record_writer(record_type, id).unwrap().unwrap();
    assert_eq!(of("Requirement", "req:offline"), brought);
    let link = view.link_writer("DEPENDS_ON", "req:offline", "cmp:node");
    assert_eq!(link.unwrap(), Some(brought));
    // One the file names nobody for is unknown, and is not whoever ran the import.
    assert!(of("Capability", "cap:read").is_unknown());
    assert_eq!(named(&with_writers(&design)), named(&file));
    // It is no property, and the design is the one that was exported.
    assert_eq!(export(&design).content_hash, file.content_hash);
}

#[test]
fn a_writer_whose_id_hides_a_character_is_a_fault() {
    let mut file = with_writers(&a_design_mia_changed());
    for node in &mut file.nodes {
        if let Some(said) = &mut node.last_written {
            said.through = Some("who:bot\u{200B}".into());
        }
    }
    for edge in &mut file.edges {
        if let Some(said) = &mut edge.last_written {
            said.writes_for = Some("who:\u{200B}mia".into());
        }
    }
    let design = empty();
    let refused = import(&design, &file).expect_err("refused").to_string();
    assert!(
        refused.contains("req:offline: `last_written.through` holds"),
        "{refused}"
    );
    assert!(
        refused.contains("req:offline -> cmp:node: `last_written.for` holds"),
        "{refused}"
    );
    assert_eq!(export(&design).nodes.len(), 0);
}

/// A document of one record and one link, each with its words and who wrote it.
fn one(words: &str, writer: &str) -> ExportDocument {
    let by = json!({"for": writer});
    let record = |id: &str| -> Value {
        json!({"node_type": "Requirement", "node_id": id, "last_written": by,
            "properties": {"name": id, "statement": words}})
    };
    let value = json!({"graph_id": "abcdabcdabcdabcd", "nodes": [record("req:a"), record("req:b")],
        "edges": [{"edge_type": "DEPENDS_ON", "from_id": "req:a", "to_id": "req:b", "last_written": by,
            "properties": {"note": words}}]});
    ExportDocument::from_text(&value.to_string()).unwrap()
}

#[test]
fn a_merge_keeps_who_wrote_what_it_took() {
    let (base, ours, theirs) = (
        one("x", "who:base"),
        one("x", "who:ours"),
        one("y", "who:mia"),
    );
    let of = |three: [&ExportDocument; 3], decided: &BTreeMap<String, Side>| {
        let merged = merge(three[0], three[1], three[2], decided).unwrap();
        let document = merged.document.expect("no conflict");
        let names = |(_, said): (_, &WrittenFor)| said.writes_for.clone().unwrap();
        named(&document).into_iter().map(names).collect::<Vec<_>>()
    };
    let none = BTreeMap::new();
    // What one side changed is that side's, whichever it is; what neither changed is ours.
    assert_eq!(of([&base, &ours, &theirs], &none), ["who:mia"; 3]);
    assert_eq!(of([&base, &theirs, &ours], &none), ["who:mia"; 3]);
    assert_eq!(of([&base, &ours, &base], &none), ["who:ours"; 3]);
}

/// Somebody known for the call, so that the person who runs an import is seen not to be taken for the writer.
#[test]
fn whoever_runs_an_import_is_not_named_as_the_writer() {
    let design = a_design_mia_changed();
    let facts = WriterFacts {
        writes_for: Some("who:importer".into()),
        established: Established::CallerSaid,
        ..WriterFacts::nobody("a test")
    };
    let mut file = export(&design);
    for node in &mut file.nodes {
        node.properties.insert("name".into(), "Renamed".into());
    }
    let mut keep = kept_by_a_stand_in;
    import_by(
        &design,
        &file,
        Default::default(),
        NO_SETTLING,
        &mut keep,
        facts,
    )
    .unwrap();
    let writer = design.view().record_writer("Requirement", "req:offline");
    assert!(writer.unwrap().unwrap().is_unknown());
}
