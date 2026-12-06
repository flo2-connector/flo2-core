//! Where an import's time goes, step by step: for the 10,000-record limit (flo2-core's import of a file takes no
//! longer than reflow2 0.105.0's), when the whole program is measured and found slower.
//!
//! The file is named by `FLO2_CORE_IMPORT_FILE` and is never in the repository. With `FLO2_CORE_IMPORT_FOLDER`
//! naming an empty folder, the same steps run on a store on disk too (built with store's `rocksdb` feature:
//! `cargo test -p tools --release --features store/rocksdb --test import_timing -- --ignored --nocapture`).
//! Counts and times only are printed.

use std::path::Path;
use std::time::{Duration, Instant};

use exchange::{ExportDocument, ImportOptions};
use graph::{Design, Reader as _, WriterFacts};
use store::{OpenMode, Place, Store};

const WAIT: Duration = Duration::from_secs(10);

fn facts() -> WriterFacts {
    WriterFacts::nobody("timing")
}

/// A new design as `host` puts one together: the store, `graph`, and `views` registered.
fn new_design(place: &Place) -> tools::assemble::Assembled {
    let store = Store::open(place, &tools::assemble::key_spaces(), OpenMode::MakeNew).unwrap();
    tools::assemble::put_together(store, Some(("0000000000000000".into(), "timing".into())))
        .unwrap()
}

/// `graph`'s part alone: every record, then every link, put through one import batch, and the commit.
fn graph_alone(place: &Place, doc: &ExportDocument) {
    let assembled = new_design(place);
    let design = assembled.design();
    let started = Instant::now();
    let mut batch = design.import_batch(WAIT, facts(), false).unwrap();
    for n in &doc.nodes {
        batch
            .put_imported_record(&n.node_type, &n.node_id, n.properties.clone(), None)
            .unwrap();
    }
    let records = started.elapsed();
    let started = Instant::now();
    for e in &doc.edges {
        batch
            .put_imported_link(&e.edge_type, &e.from_id, &e.to_id, e.properties.clone())
            .unwrap();
    }
    let links = started.elapsed();
    let started = Instant::now();
    for n in &doc.nodes {
        batch.record(&n.node_type, &n.node_id).unwrap();
    }
    for e in &doc.edges {
        batch.link(&e.edge_type, &e.from_id, &e.to_id).unwrap();
    }
    let read_back = started.elapsed();
    // A link's put finds the type of each end by its id twice, as `record_by_id` does once.
    let started = Instant::now();
    for e in &doc.edges {
        for _ in 0..2 {
            batch.record_by_id(&e.from_id).unwrap();
            batch.record_by_id(&e.to_id).unwrap();
        }
    }
    let ends_found = started.elapsed();
    let started = Instant::now();
    batch.commit().unwrap();
    let commit = started.elapsed();
    println!(
        "  graph alone: records {records:?}, links {links:?}, reading each back once {read_back:?}, each link's \
         ends found by id four times {ends_found:?}, commit {commit:?}"
    );
}

/// The whole import, as the `import_graph` handler runs it.
fn exchange_import(place: &Place, doc: &ExportDocument, with_views: bool) {
    let started = Instant::now();
    let report = if with_views {
        let assembled = new_design(place);
        let made = started.elapsed();
        let started = Instant::now();
        let report = exchange::import(
            assembled.design(),
            doc,
            ImportOptions::default(),
            facts(),
            WAIT,
        );
        println!(
            "  exchange::import, views registered: {:?} (design made in {made:?})",
            started.elapsed()
        );
        report
    } else {
        let design = Design::in_memory("0000000000000000", "timing").unwrap();
        let started = Instant::now();
        let report = exchange::import(&design, doc, ImportOptions::default(), facts(), WAIT);
        println!("  exchange::import, no views: {:?}", started.elapsed());
        report
    };
    // A refusal's words may quote the file, so only their length is said.
    let report = report.unwrap_or_else(|e| {
        panic!(
            "the import was refused ({} characters, not printed)",
            e.to_string().len()
        )
    });
    assert_eq!(report.nodes_written, doc.nodes.len());
}

#[test]
#[ignore = "reads the file named by FLO2_CORE_IMPORT_FILE"]
fn an_import_by_step() {
    let path = std::env::var("FLO2_CORE_IMPORT_FILE").expect("FLO2_CORE_IMPORT_FILE");
    let started = Instant::now();
    let text = std::fs::read_to_string(path).unwrap();
    let read = started.elapsed();
    let started = Instant::now();
    let doc = ExportDocument::from_text(&text).unwrap();
    let parsed = started.elapsed();
    drop(text);
    println!(
        "{} records, {} links: file read {read:?}, parsed {parsed:?}",
        doc.nodes.len(),
        doc.edges.len()
    );

    println!("in memory:");
    graph_alone(&Place::Memory, &doc);
    exchange_import(&Place::Memory, &doc, false);
    exchange_import(&Place::Memory, &doc, true);

    if let Ok(folder) = std::env::var("FLO2_CORE_IMPORT_FOLDER") {
        println!("on disk:");
        let folder = Path::new(&folder);
        graph_alone(&Place::Folder(folder.join("graph-alone")), &doc);
        exchange_import(&Place::Folder(folder.join("exchange")), &doc, true);
        let started = Instant::now();
        let store = Store::open(
            &Place::Folder(folder.join("exchange")),
            &tools::assemble::key_spaces(),
            OpenMode::OpenExisting,
        )
        .unwrap();
        let assembled = tools::assemble::put_together(store, None).unwrap();
        println!(
            "  reopened in {:?}, {} records",
            started.elapsed(),
            assembled.design().view().count_records(None).unwrap()
        );
    }
}
