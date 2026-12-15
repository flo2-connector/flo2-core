//! Interface 11's checks that need no hosting (section 9), on designs held in memory. The two that need the file
//! side (`export_graph` with a path while hosted, and over an existing file) are in `tools`' tests; the round trip on
//! real files, and reflow2 reading a flo2-core export, are `#[ignore]`d here and read their paths from the
//! environment.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use common::*;
use exchange::{ExportDocument, ImportOptions};
use graph::{Design, Established, Expect, Reader as _, WriterFacts, props};

#[test]
fn two_exports_of_an_unchanged_design_are_byte_equal() {
    let g = a_design();
    let first = export(&g).to_file_text().unwrap();
    let second = export(&g).to_file_text().unwrap();
    // flo2-core never makes `taken_at` (it only keeps one a replaced file held), so nothing differs at all.
    assert_eq!(first, second);
    assert!(first.ends_with("}\n"));
}

#[test]
fn stamped_and_unstamped_exports_have_different_hashes_each_worked_out_again() {
    let g = a_design();
    let plain = exchange::export(&g.view(), &g.identity().id, false).unwrap();
    let stamped = exchange::export(&g.view(), &g.identity().id, true).unwrap();
    assert_ne!(plain.content_hash, stamped.content_hash);
    for d in [&plain, &stamped] {
        let read = ExportDocument::from_text(&d.to_file_text().unwrap()).unwrap();
        assert_eq!(
            read.content_hash.as_deref(),
            Some(read.compute_content_hash().as_str())
        );
        assert_eq!(read.verify_content_hash(), Some(true));
    }
    assert!(
        stamped
            .nodes
            .iter()
            .all(|n| n.stamps.contains_key(graph::STAMP_CREATED))
    );
    assert!(plain.nodes.iter().all(|n| n.stamps.is_empty()));
}

/// The stamp says which file format it is (reflow2 0.105.0's, the version reflow2 compares when it reads one) and
/// which program wrote it (flo2-core, at its own version), and the writer is outside the content hash. Decided on the
/// owner's word of 2026-12-06, after reflow2 0.105.0 was seen to read a file whose stamp names its writer.
#[test]
fn the_stamp_names_the_format_version_and_flo2_core_as_the_writer_outside_the_hash() {
    let doc = export(&a_design());
    let stamp = doc.stamp.as_ref().expect("an export is stamped");
    assert_eq!(stamp.reflow2_version, exchange::READS_AND_WRITES_AS);
    let writer = stamp.written_by.as_ref().expect("the writer is named");
    assert_eq!(writer.program, "flo2-core");
    assert_eq!(writer.version, env!("CARGO_PKG_VERSION"));

    let text = doc.to_file_text().unwrap();
    let read = ExportDocument::from_text(&text).unwrap();
    assert_eq!(read.stamp, doc.stamp, "the writer reads back");
    let mut without = read.clone();
    without.stamp.as_mut().unwrap().written_by = None;
    assert_eq!(without.compute_content_hash(), read.compute_content_hash());
    assert_eq!(read.verify_content_hash(), Some(true));
}

#[test]
fn an_import_with_one_faulty_record_writes_nothing_and_lists_that_record() {
    let g = a_design();
    let before = commit_number(&g);
    let mut d = export(&a_design());
    for n in &mut d.nodes {
        n.node_id = format!("{}-copy", n.node_id);
    }
    for e in &mut d.edges {
        e.from_id = format!("{}-copy", e.from_id);
        e.to_id = format!("{}-copy", e.to_id);
    }
    d.nodes.push(exchange::ExportedNode {
        node_type: "Requirement".into(),
        node_id: "req:faulty".into(),
        properties: props! {"name" => "Faulty", "statement" => "S", "status" => "nonsense"},
        stamps: Default::default(),
    });
    let refused = import(&g, &d)
        .expect_err("one record is faulty")
        .to_string();
    assert!(
        refused.contains("1 item(s) in this document are invalid"),
        "{refused}"
    );
    assert!(
        refused.ends_with(&format!(
            "  - nodes[{}] req:faulty: Validation error on Requirement.status: invalid enum value 'nonsense', \
             expected one of [\"proposed\", \"accepted\", \"deferred\", \"dropped\", \"met\"]",
            d.nodes.len() - 1
        )),
        "{refused}"
    );
    assert_eq!(commit_number(&g), before, "nothing was committed");
    assert!(!holds(&g, &d.nodes[0].node_type, &d.nodes[0].node_id));
}

#[test]
fn a_check_leaves_the_commit_number_unchanged() {
    let g = empty();
    let before = commit_number(&g);
    let report = import_with(
        &g,
        &export(&a_design()),
        ImportOptions {
            check_only: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(report.checked_only);
    assert_eq!(report.would_write.unwrap().nodes, 5);
    assert_eq!(
        report.would_adopt_identity.as_deref(),
        Some("2222222222222222")
    );
    assert_eq!(commit_number(&g), before);
    assert_eq!(g.identity().id, "1111111111111111", "a check takes no id");
    assert_eq!(export(&g).nodes.len(), 0);
}

#[test]
fn an_empty_design_takes_the_documents_id_with_the_import() {
    let g = empty();
    let report = import(&g, &export(&a_design())).unwrap();
    assert_eq!(report.adopted_identity.as_deref(), Some("2222222222222222"));
    assert_eq!(g.identity().id, "2222222222222222");
    // A design that holds records keeps its own.
    let held = a_design();
    let mut other = export(&a_design());
    other.graph_id = "3333333333333333".into();
    assert!(import(&held, &other).unwrap().adopted_identity.is_none());
    assert_eq!(held.identity().id, "2222222222222222");
}

#[test]
fn a_failed_import_leaves_the_id_as_it_was() {
    let g = empty();
    let mut d = export(&a_design());
    d.nodes[0].properties.remove("name");
    assert!(import(&g, &d).is_err());
    assert_eq!(g.identity().id, "1111111111111111");
}

#[test]
fn after_an_import_opening_the_design_reads_no_record_and_the_conversions_leave_nothing() {
    // Opening costs the same for a design of 5 records as for one of 505: no record is read.
    let mut copied = Vec::new();
    for extra in [0usize, 500] {
        let mut d = export(&a_design());
        // An older file: an author link in the older shape and a link that became another (both converted as
        // the file is read).
        d.nodes.push(exchange::ExportedNode {
            node_type: "Contributor".into(),
            node_id: "who:someone".into(),
            properties: props! {"name" => "Someone"},
            stamps: Default::default(),
        });
        d.edges.push(exchange::ExportedEdge {
            edge_type: "AUTHORED_BY".into(),
            from_id: "req:offline".into(),
            properties: props! {"role" => "author"},
            to_id: "who:someone".into(),
        });
        for i in 0..extra {
            d.nodes.push(exchange::ExportedNode {
                node_type: "Requirement".into(),
                node_id: format!("req:more-{i:04}"),
                properties: props! {"name" => "More", "statement" => "One more"},
                stamps: Default::default(),
            });
        }
        let g = empty();
        import(&g, &d).unwrap();
        let after_import = export(&g);
        let store = g.into_store().expect("nothing else holds it");
        let before = store.stats().values_copied_out;
        let read_at_open = {
            let reopened = Design::from_store(schema::the_schema(), store, None).unwrap();
            let opened = reopened.store_stats().values_copied_out - before;
            let again = export(&reopened);
            assert_eq!(
                again.content_hash, after_import.content_hash,
                "opening changed nothing"
            );
            // Nothing is left to convert: the author link is in the set shape, read back as it was written.
            let link = reopened
                .view()
                .link("AUTHORED_BY", "req:offline", "who:someone")
                .unwrap()
                .unwrap();
            assert!(link.properties.contains_key("roles") && !link.properties.contains_key("role"));
            opened
        };
        copied.push(read_at_open);
    }
    assert_eq!(
        copied[0], copied[1],
        "opening read the same values whatever the design holds: {copied:?}"
    );
}

#[test]
fn an_export_taken_while_batches_commit_holds_all_or_none_of_each() {
    const EACH: usize = 7;
    let g = Arc::new(empty());
    let done = Arc::new(AtomicBool::new(false));
    let writer = {
        let g = Arc::clone(&g);
        let done = Arc::clone(&done);
        std::thread::spawn(move || {
            for round in 0..40 {
                let mut batch = g.batch(WAIT, WriterFacts::nobody("a test")).unwrap();
                for i in 0..EACH {
                    batch
                        .put_record(
                            "Requirement",
                            &format!("req:r{round:02}-{i}"),
                            props! {"name" => "R", "statement" => "S"},
                            Expect::New,
                        )
                        .unwrap();
                }
                batch.commit().unwrap();
            }
            done.store(true, Ordering::SeqCst);
        })
    };
    let mut seen = 0;
    while !done.load(Ordering::SeqCst) {
        let d = export(&g);
        assert_eq!(
            d.nodes.len() % EACH,
            0,
            "an export held part of a batch: {}",
            d.nodes.len()
        );
        seen += 1;
    }
    writer.join().unwrap();
    assert_eq!(export(&g).nodes.len(), 40 * EACH);
    assert!(seen > 0);
}

#[test]
fn an_imported_record_carries_no_author_link_the_document_did_not_hold() {
    let g = empty();
    let someone = WriterFacts {
        writes_for: Some("who:the-caller".into()),
        established: Established::Gateway,
        acting_agent: Some("who:an-agent".into()),
    };
    exchange::import(
        &g,
        &export(&a_design()),
        ImportOptions::default(),
        common::NO_SETTLING,
        someone,
        WAIT,
    )
    .unwrap();
    let view = g.view();
    let authored: Vec<_> = view.links_of_type("AUTHORED_BY").unwrap().collect();
    assert!(authored.is_empty(), "no author link was drawn");
    assert!(
        view.record("Contributor", "who:the-caller")
            .unwrap()
            .is_none()
    );
}

/// A flo2-core export is imported by reflow2 0.105.0 with no fault, and reflow2's own export of it has the same
/// content hash. `FLO2_CORE_REFLOW2_BIN` names reflow2 0.105.0's program; `FLO2_CORE_SCRATCH` an empty folder to
/// work in.
#[test]
#[ignore = "runs reflow2 0.105.0, named by FLO2_CORE_REFLOW2_BIN"]
fn reflow2_imports_a_flo2_core_export_with_no_fault() {
    let program = std::env::var("FLO2_CORE_REFLOW2_BIN").expect("FLO2_CORE_REFLOW2_BIN");
    let scratch =
        std::path::PathBuf::from(std::env::var("FLO2_CORE_SCRATCH").expect("FLO2_CORE_SCRATCH"));
    let g = a_design();
    let mut b = g.batch(WAIT, WriterFacts::nobody("a test")).unwrap();
    b.put_record(
        "Contributor",
        "who:someone",
        props! {"name" => "Someone"},
        Expect::New,
    )
    .unwrap();
    b.put_link(
        "AUTHORED_BY",
        "Requirement",
        "req:offline",
        "Contributor",
        "who:someone",
        props! {"roles" => graph::Value::List(vec!["author".into()])},
    )
    .unwrap();
    b.commit().unwrap();
    for stamps in [false, true] {
        let folder = scratch.join(format!("reflow2-reads-flo2-core-{stamps}"));
        std::fs::create_dir_all(&folder).unwrap();
        let ours = exchange::export(&g.view(), &g.identity().id, stamps).unwrap();
        let file = folder.join("ours.json");
        std::fs::write(&file, ours.to_file_text().unwrap()).unwrap();
        let run = |tool: &str, args: serde_json::Value| {
            let out = std::process::Command::new(&program)
                .current_dir(&folder)
                .args([
                    "--graph-path",
                    folder.join(".reflow2/graph").to_str().unwrap(),
                ])
                .args(["--call", tool, "--args", &args.to_string()])
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "{tool}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap()
        };
        let imported = run("import_graph", serde_json::json!({"path": file}));
        assert_eq!(imported["nodes_written"], ours.nodes.len(), "{imported}");
        assert_eq!(imported["edges_written"], ours.edges.len(), "{imported}");
        assert!(
            imported
                .get("faults")
                .is_none_or(|f| f.as_array().unwrap().is_empty())
        );
        let back = folder.join("theirs.json");
        run(
            "export_graph",
            serde_json::json!({"path": back, "stamps": stamps}),
        );
        let theirs = ExportDocument::from_text(&std::fs::read_to_string(&back).unwrap()).unwrap();
        assert_eq!(theirs.content_hash, ours.content_hash, "stamps: {stamps}");
        println!(
            "stamps {stamps}: reflow2 imported {} records and {} links; hashes equal",
            ours.nodes.len(),
            ours.edges.len()
        );
    }
}
