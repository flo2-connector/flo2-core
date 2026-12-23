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

/// The content hash of `a_design`'s export without `stamps`, as main wrote it before the two newer times were kept
/// (commit 1c0b0ad6b69b, 2026-12-17).
const PLAIN_HASH_BEFORE: &str =
    "sha256:118c22f6adbaa9bb736ae884251f4db2cb246363f4e66edba0c5bf3201e6787a";

/// The content hash of the export with `stamps` of `a_design` written with the clock standing at
/// [`A_FIXED_TIME`], as main wrote it before the two newer times were kept (the same commit).
const STAMPED_HASH_BEFORE: &str =
    "sha256:3d906b6c089b6513e9a1893fcceb1f276726d168927ac1ef0ae930591d23b000";
const A_FIXED_TIME: &str = "2026-12-17T09:00:00.000000Z";

/// The two times `graph` keeps since 2026-12-17 (interface 3, rule 9) ride only when they are asked for by name
/// (interface 11, section 3, rule 4). Without that, an export is what main writes of the same records, whether
/// or not they hold the two times: without `stamps` byte for byte and with the content hash main gave, and with
/// `stamps` byte for byte the export of the same records, with the same older times, in a design that holds
/// neither newer time. That file is the one handed to reflow2 0.105.0, which would keep the two as properties.
#[test]
fn an_export_without_the_new_argument_is_byte_for_byte_what_it_was_whatever_times_the_records_hold()
{
    // Without `stamps`.
    let g = a_design();
    let mut b = g.batch(WAIT, WriterFacts::nobody("a test")).unwrap();
    b.mark_answered("Artifact", "art:read").unwrap();
    b.commit().unwrap();
    let held = g.view().stamps("Artifact", "art:read").unwrap().unwrap();
    assert!(held.words.is_some() && held.answered.is_some());
    let plain = export(&g);
    let text = plain.to_file_text().unwrap();
    for name in [graph::STAMP_WORDS, graph::STAMP_ANSWERED] {
        assert!(!text.contains(name), "{name}");
    }
    assert_eq!(plain.content_hash.as_deref(), Some(PLAIN_HASH_BEFORE));
    // The same records in a design that holds neither time: brought in from that export, which carries none.
    let neither = empty();
    import(&neither, &plain).unwrap();
    let view = neither.view();
    for node in &plain.nodes {
        let stamps = view
            .stamps(&node.node_type, &node.node_id)
            .unwrap()
            .unwrap();
        assert_eq!(
            (stamps.words, stamps.answered),
            (None, None),
            "{}",
            node.node_id
        );
    }
    assert_eq!(export(&neither).to_file_text().unwrap(), text);

    // With `stamps`. The clock stands still, so every created and changed time is the one main wrote. A record's
    // words are changed and put back, and a file is marked as having answered: the records are main's, and two
    // of them hold newer times.
    let g = a_design_at(A_FIXED_TIME);
    let mut b = g.batch(WAIT, WriterFacts::nobody("a test")).unwrap();
    b.change_record(
        "Requirement",
        "req:offline",
        props! {"name" => "Offline, always"},
        &[],
    )
    .unwrap();
    b.commit().unwrap();
    let mut b = g.batch(WAIT, WriterFacts::nobody("a test")).unwrap();
    b.change_record(
        "Requirement",
        "req:offline",
        props! {"name" => "Offline"},
        &[],
    )
    .unwrap();
    b.mark_answered("Artifact", "art:read").unwrap();
    b.commit().unwrap();
    let req = g
        .view()
        .stamps("Requirement", "req:offline")
        .unwrap()
        .unwrap();
    assert!(
        req.words.as_deref() > Some(A_FIXED_TIME),
        "its words time moved: {req:?}"
    );
    assert_eq!(req.changed.as_deref(), Some(A_FIXED_TIME));
    let art = g.view().stamps("Artifact", "art:read").unwrap().unwrap();
    assert!(art.words.is_some() && art.answered > req.words);

    let stamped = exchange::export(&g.view(), &g.identity().id, true).unwrap();
    let file = stamped.to_file_text().unwrap();
    assert!(file.contains(graph::STAMP_CREATED) && file.contains(graph::STAMP_CHANGED));
    for name in [graph::STAMP_WORDS, graph::STAMP_ANSWERED] {
        assert!(!file.contains(name), "{name}");
    }
    assert_eq!(stamped.content_hash.as_deref(), Some(STAMPED_HASH_BEFORE));
    // And byte for byte the export of the same records, with the same older times, in a design that holds
    // neither newer time: one brought in from this file.
    let neither = empty();
    import(&neither, &stamped).unwrap();
    let view = neither.view();
    for node in &stamped.nodes {
        let stamps = view
            .stamps(&node.node_type, &node.node_id)
            .unwrap()
            .unwrap();
        assert_eq!(
            (stamps.words, stamps.answered),
            (None, None),
            "{}",
            node.node_id
        );
        assert_eq!(
            stamps.created.as_deref(),
            Some(A_FIXED_TIME),
            "{}",
            node.node_id
        );
    }
    let again = exchange::export(&neither.view(), &neither.identity().id, true).unwrap();
    assert_eq!(again.to_file_text().unwrap(), file);
}

/// Asked for by name, with `stamps`, a record that holds either newer time carries it beside the two reflow2
/// writes, inside the content hash, and one that holds neither carries neither. An import stores them as the
/// record's times again, never as properties, and raises the design's newest to them: the next time written there
/// is later than any the file brought, though that design's clock is far behind the file's.
#[test]
fn an_export_asked_for_both_newer_times_carries_them_and_an_import_brings_them_back_and_raises_the_newest()
 {
    let g = a_design();
    // The exporting design's clock runs far ahead of the importing one's, which is the machine's.
    g.set_clock(Arc::new(|| "2099-01-01T00:00:00.000000Z".to_string()));
    let mut b = g.batch(WAIT, WriterFacts::nobody("a test")).unwrap();
    b.mark_answered("Artifact", "art:read").unwrap();
    b.commit().unwrap();
    let held = g.view().stamps("Artifact", "art:read").unwrap().unwrap();
    assert_eq!(
        held.answered.as_deref(),
        Some("2099-01-01T00:00:00.000000Z")
    );

    let carried = exchange::export_with_words_and_answers(&g.view(), &g.identity().id).unwrap();
    let file = carried.to_file_text().unwrap();
    let read = ExportDocument::from_text(&file).unwrap();
    assert_eq!(read.verify_content_hash(), Some(true));
    let node = |id: &str| read.nodes.iter().find(|n| n.node_id == id).unwrap();
    let time = |id: &str, name: &str| {
        node(id)
            .stamps
            .get(name)
            .and_then(|v| v.as_str().map(str::to_string))
    };
    assert_eq!(time("art:read", graph::STAMP_WORDS), held.words);
    assert_eq!(time("art:read", graph::STAMP_ANSWERED), held.answered);
    assert!(time("req:offline", graph::STAMP_WORDS).is_some());
    assert_eq!(
        time("req:offline", graph::STAMP_ANSWERED),
        None,
        "it never answered"
    );
    // In the file they are inside the record, where the two older times are, and inside the hash: the export
    // with `stamps` alone is this one with the two names taken out of every record.
    let on_disk: serde_json::Value = serde_json::from_str(&file).unwrap();
    let art = on_disk["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["node_id"] == "art:read")
        .unwrap();
    assert_eq!(
        art["properties"][graph::STAMP_ANSWERED],
        "2099-01-01T00:00:00.000000Z"
    );
    assert!(art["properties"][graph::STAMP_CREATED].is_string());
    let mut without = read.clone();
    for n in &mut without.nodes {
        n.stamps.remove(graph::STAMP_WORDS);
        n.stamps.remove(graph::STAMP_ANSWERED);
    }
    let stamps_alone = exchange::export(&g.view(), &g.identity().id, true).unwrap();
    assert_eq!(
        without.compute_content_hash(),
        stamps_alone.compute_content_hash()
    );
    assert_ne!(stamps_alone.content_hash, carried.content_hash);

    let h = empty();
    import(&h, &read).unwrap();
    let brought = h.view().stamps("Artifact", "art:read").unwrap().unwrap();
    assert_eq!(
        (&brought.words, &brought.answered),
        (&held.words, &held.answered)
    );
    let record = h.view().record("Artifact", "art:read").unwrap().unwrap();
    for name in [graph::STAMP_WORDS, graph::STAMP_ANSWERED] {
        assert!(
            !record.properties.contains_key(name),
            "{name} is no property"
        );
    }
    // Exported again the same way, the design is the file it came from.
    let again = exchange::export_with_words_and_answers(&h.view(), &h.identity().id).unwrap();
    assert_eq!(again.content_hash, carried.content_hash);

    // The importing design's clock is the machine's, decades behind the file's: its next answer is still later.
    let mut b = h.batch(WAIT, WriterFacts::nobody("a test")).unwrap();
    b.mark_answered("Requirement", "req:offline").unwrap();
    b.commit().unwrap();
    let next = h
        .view()
        .stamps("Requirement", "req:offline")
        .unwrap()
        .unwrap()
        .answered;
    assert_eq!(next.as_deref(), Some("2099-01-01T00:00:00.000001Z"));

    // A file made with `stamps` alone brings neither.
    let h = empty();
    import(&h, &stamps_alone).unwrap();
    let brought = h.view().stamps("Artifact", "art:read").unwrap().unwrap();
    assert_eq!((brought.words, brought.answered), (None, None));
    assert_eq!(brought.created, held.created);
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
        established: Established::Gateway {
            name: "flo2.io".into(),
            owners: Vec::new(),
        },
        acting_agent: Some("who:an-agent".into()),
    };
    exchange::import(
        &g,
        &export(&a_design()),
        ImportOptions::default(),
        common::NO_SETTLING,
        &mut common::kept_by_a_stand_in,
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

/// A character a person does not see and a machine reads.
const HIDDEN: &str = "\u{200B}";

/// A document that holds one in a text, in a list and a map of texts, and on a link, and nowhere in an id. Its content
/// hash is its own, and the text of its address reads like an id and is none.
fn with_hidden_characters() -> ExportDocument {
    let text = format!(
        r#"{{"graph_id": "3333333333333333", "nodes": [
            {{"node_type": "Requirement", "node_id": "req:lid", "properties":
                {{"name": "The{HIDDEN} lid", "statement": "The \u202elid\u202c shuts.",
                  "notes": ["one", "t{HIDDEN}wo"], "seen": {{"at": "no{HIDDEN}on"}}}}}},
            {{"node_type": "Artifact", "node_id": "art:lid", "properties":
                {{"name": "lid.dwg", "location": "https://example.org/lid{HIDDEN}.dwg"}}}},
            {{"node_type": "Contributor", "node_id": "who:ann", "properties": {{"name": "Ann"}}}}],
            "edges": [{{"edge_type": "AUTHORED_BY", "from_id": "req:lid", "to_id": "who:ann", "properties":
                {{"roles": ["author"], "note": "said{HIDDEN} aloud"}}}}]}}"#
    );
    let mut document = doc(&text);
    document.content_hash = Some(document.compute_content_hash());
    document
}

#[test]
fn an_import_takes_out_hidden_characters_and_says_which_and_from_where() {
    let document = with_hidden_characters();
    let g = empty();
    let asked = ImportOptions {
        check_only: true,
        ..ImportOptions::default()
    };
    let before = commit_number(&g);
    let checked = import_with(&g, &document, asked).unwrap();
    assert_eq!(commit_number(&g), before, "a check writes nothing");
    let report = import(&g, &document).unwrap();
    let fields = [
        "node req:lid.name",
        "node req:lid.notes[1]",
        "node req:lid.seen.at",
        "node req:lid.statement",
        "node art:lid.location",
        "edge req:lid AUTHORED_BY who:ann.note",
    ];
    for (hidden, says) in [
        (
            checked.hidden_characters,
            "The import would take the hidden characters out before anything is stored: ",
        ),
        (
            report.hidden_characters,
            "Hidden characters were removed before this was stored: ",
        ),
    ] {
        let hidden = hidden.expect("it says so");
        assert_eq!(hidden.fields, fields);
        assert_eq!(hidden.fields_not_shown, None);
        assert_eq!(
            (hidden.found.hidden_formatting, hidden.found.bidi_control),
            (5, 2)
        );
        let whole = format!("{says}2 bidi control character(s), 5 hidden formatting character(s).");
        assert!(hidden.note.starts_with(&whole), "{}", hidden.note);
        assert!(
            hidden.note.contains("its content hash is another"),
            "{}",
            hidden.note
        );
    }
    // The file is judged as it came: it matches its own hash, and what is stored is not what it was taken over.
    assert_eq!(report.integrity_note, None);
    let stored = export(&g);
    let text = stored.to_file_text().unwrap();
    for hidden in [HIDDEN, "\u{202e}", "\u{202c}"] {
        assert!(!text.contains(hidden));
    }
    let lid = g.view().record("Requirement", "req:lid").unwrap().unwrap();
    assert_eq!(
        lid.properties["statement"],
        graph::Value::from("The lid shuts.")
    );
    let address = g.view().record("Artifact", "art:lid").unwrap().unwrap();
    assert_eq!(
        address.properties["location"],
        graph::Value::from("https://example.org/lid.dwg")
    );
    assert_ne!(stored.content_hash, document.content_hash);

    // Once more it settles: the same document changes nothing, and says again what it holds.
    let again = import(&g, &document).unwrap();
    assert_eq!(
        (
            again.properties_changed.len(),
            again.properties_removed.len()
        ),
        (0, 0)
    );
    assert_eq!(again.prior_state_preserved, None);
    assert!(again.hidden_characters.is_some());
    assert_eq!(export(&g), stored);
    // And what the design now writes out comes back as it is.
    let h = empty();
    assert_eq!(import(&h, &stored).unwrap().hidden_characters, None);
    assert_eq!(export(&h), stored);
}

#[test]
fn many_fields_that_held_a_hidden_character_are_counted_and_the_first_are_named() {
    let node = |n: usize| {
        format!(
            r#"{{"node_type": "Requirement", "node_id": "req:{n:02}",
                "properties": {{"name": "The{HIDDEN} lid", "statement": "S"}}}}"#
        )
    };
    let nodes: Vec<String> = (0..25).map(node).collect();
    let report = import(
        &empty(),
        &doc(&format!(r#"{{"nodes": [{}]}}"#, nodes.join(","))),
    )
    .unwrap();
    let hidden = report.hidden_characters.unwrap();
    assert_eq!(hidden.fields.len(), 20);
    assert_eq!(hidden.fields_not_shown, Some(5));
    assert_eq!(hidden.found.total(), 25);
}

/// An id is never cleaned, since the cleaned one would name another record: a record's own, a link's ends, the design's
/// where an empty design would take it, and one a property holds to name a record. Each is listed beside every other
/// fault, and nothing is written.
#[test]
fn an_id_that_holds_a_hidden_character_is_a_fault_of_the_import() {
    let document = doc(&format!(
        r#"{{"graph_id": "33333333{HIDDEN}33333333", "nodes": [
            {{"node_type": "Requirement", "node_id": "req:l{HIDDEN}id", "properties": {{"name": "The lid"}}}},
            {{"node_type": "TemporalFact", "node_id": "fact:lid", "properties":
                {{"name": "Seen", "subject_id": "req:l{HIDDEN}id", "subject_type": "Requirement",
                  "statement": "It shuts."}}}}],
            "edges": [{{"edge_type": "DEPENDS_ON", "from_id": "req:l{HIDDEN}id", "to_id": "fact:l{HIDDEN}id"}}]}}"#
    ));
    let g = empty();
    let before = commit_number(&g);
    let asked = ImportOptions {
        check_only: true,
        ..ImportOptions::default()
    };
    let faults = import_with(&g, &document, asked).unwrap().faults;
    let refused = import(&g, &document).unwrap_err().to_string();
    for (place, what) in [
        (
            "graph_id 33333333",
            "the design's id holds 1 hidden formatting character(s)",
        ),
        (
            "nodes[0] req:l",
            "its id holds 1 hidden formatting character(s) (\"req:lid\" once they are removed)",
        ),
        (
            "nodes[1] fact:lid",
            "`subject_id`, which names a node, holds 1 hidden",
        ),
        ("edges[0] DEPENDS_ON", "its `from_id` holds 1 hidden"),
        ("edges[0] DEPENDS_ON", "its `to_id` holds 1 hidden"),
    ] {
        let listed = |line: &&str| line.contains(place) && line.contains(what);
        assert!(
            faults.iter().any(|f| listed(&f.as_str())),
            "{what}: {faults:#?}"
        );
        assert!(refused.lines().any(|l| listed(&l)), "{what}: {refused}");
    }
    // The record's own fault is listed beside it.
    assert!(
        faults.iter().any(|f| f.contains("statement")),
        "{faults:#?}"
    );
    assert_eq!(commit_number(&g), before);
    assert_eq!(g.view().count_records(None).unwrap(), 0);
}

/// An import into a design that holds none of the document's records replaces nothing, so nothing is asked to be kept:
/// what a restore or a move stores is the document's records and links, and their times, and nothing beside them.
#[test]
fn an_import_into_an_empty_design_is_asked_to_keep_nothing_and_stores_the_document_alone() {
    let g = a_design_at(A_FIXED_TIME);
    let times =
        |g: &Design| exchange::export_with_words_and_answers(&g.view(), &g.identity().id).unwrap();
    let document = times(&g);
    let h = empty();
    let report = exchange::import(
        &h,
        &document,
        ImportOptions::default(),
        common::NO_SETTLING,
        &mut |_, record, _| panic!("asked to keep {}", record.id),
        WriterFacts::nobody("a restore"),
        WAIT,
    )
    .unwrap();
    assert_eq!(report.prior_state_preserved, None);
    assert_eq!(report.hidden_characters, None);
    assert_eq!(times(&h), document);
}

/// What an import replaced is counted whatever its size, and a few of the records are named, so the reply stays small.
#[test]
fn an_import_that_replaces_many_records_counts_them_all_and_names_a_few() {
    let with = |statement: &str| {
        let node = |n: usize| {
            format!(
                r#"{{"node_type": "Requirement", "node_id": "req:{n:04}",
                    "properties": {{"name": "Need {n}", "statement": "{statement}"}}}}"#
            )
        };
        let nodes: Vec<String> = (0..1500).map(node).collect();
        doc(&format!(r#"{{"nodes": [{}]}}"#, nodes.join(",")))
    };
    let g = empty();
    import(&g, &with("As it was.")).unwrap();
    let report = import(&g, &with("As it is.")).unwrap();
    let kept = report.prior_state_preserved.clone().unwrap();
    assert_eq!((kept.count, kept.nodes.len()), (1500, 10));
    assert_eq!(kept.nodes_not_shown, Some(1490));
    assert_eq!(kept.nodes[0].node_id, "req:0000");
    assert_eq!(kept.nodes[0].preserved_in, ["kept:req:0000"]);
    let size = serde_json::to_string(&report).unwrap().len();
    assert!(size < 4_000, "{size} characters");
}
