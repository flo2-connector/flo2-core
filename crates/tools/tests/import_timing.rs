//! Where an import's time goes, step by step: for the 10,000-record limit (flo2-core's import of a file takes no
//! longer than reflow2 0.105.0's), when the whole program is measured and found slower.
//!
//! The file is named by `FLO2_CORE_IMPORT_FILE` and is never in the repository. With `FLO2_CORE_IMPORT_FOLDER`
//! naming an empty folder, the same steps run on a store on disk too (built with store's `rocksdb` feature:
//! `cargo test -p tools --release --features store/rocksdb --test import_timing -- --ignored --nocapture`).
//! Counts and times only are printed. It times the import through `exchange` only: opening an import batch
//! here would break the promise that only `exchange` does (interface 3), so `graph`'s own share is timed
//! in `graph`'s tests.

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
    tools::assemble::put_together(
        place,
        store,
        Some(("0000000000000000".into(), "timing".into())),
    )
    .unwrap()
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
            &tools::on_exchange::settling(),
            facts(),
            WAIT,
        );
        println!(
            "  exchange::import, views registered: {:?} (design made in {made:?})",
            started.elapsed()
        );
        report
    } else {
        let design = Design::in_memory(schema::the_schema(), "0000000000000000", "timing").unwrap();
        let started = Instant::now();
        let report = exchange::import(
            &design,
            doc,
            ImportOptions::default(),
            &tools::on_exchange::settling(),
            facts(),
            WAIT,
        );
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
    exchange_import(&Place::Memory, &doc, false);
    exchange_import(&Place::Memory, &doc, true);

    if let Ok(folder) = std::env::var("FLO2_CORE_IMPORT_FOLDER") {
        println!("on disk:");
        let folder = Path::new(&folder);
        exchange_import(&Place::Folder(folder.join("exchange")), &doc, true);
        let started = Instant::now();
        let place = Place::Folder(folder.join("exchange"));
        let store = Store::open(
            &place,
            &tools::assemble::key_spaces(),
            OpenMode::OpenExisting,
        )
        .unwrap();
        let assembled = tools::assemble::put_together(&place, store, None).unwrap();
        println!(
            "  reopened in {:?}, {} records",
            started.elapsed(),
            assembled.design().view().count_records(None).unwrap()
        );
    }
}
