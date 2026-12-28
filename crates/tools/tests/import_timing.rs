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
use serde_json::{Value, json};
use store::{OpenMode, Place, Store};

#[path = "shared/scaled_design.rs"]
#[allow(dead_code)]
mod scaled_design;

const WAIT: Duration = Duration::from_secs(10);

fn facts() -> WriterFacts {
    WriterFacts::nobody("timing")
}

/// A new design as `host` puts one together: the store, `graph`, and `views` registered.
fn new_design(place: &Place) -> tools::assemble::Assembled {
    let store = Store::open(place, &tools::key_spaces(), OpenMode::MakeNew).unwrap();
    tools::put_together(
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
            &mut tools::on_exchange::keeping_earlier::<tools::AsItRuns>(),
            facts(),
            WAIT,
        );
        println!(
            "  exchange::import, views registered: {:?} (design made in {made:?})",
            started.elapsed()
        );
        report
    } else {
        let design = Design::in_memory(
            graph::settings(schema::the_schema()),
            "0000000000000000",
            "timing",
        )
        .unwrap();
        let started = Instant::now();
        let report = exchange::import(
            &design,
            doc,
            ImportOptions::default(),
            &tools::on_exchange::settling(),
            &mut tools::on_exchange::keeping_earlier::<tools::AsItRuns>(),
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
        let store = Store::open(&place, &tools::key_spaces(), OpenMode::OpenExisting).unwrap();
        let assembled = tools::put_together(&place, store, None).unwrap();
        println!(
            "  reopened in {:?}, {} records",
            started.elapsed(),
            assembled.design().view().count_records(None).unwrap()
        );
    }
}

/// How long an import takes over a design that already holds the document's records: a made-up design of the everyday
/// size, brought into an empty design, brought in again unchanged, and brought in with one name in ten and then every
/// name replaced. In memory, and on disk where `store` is built with its `rocksdb` feature.
#[test]
#[ignore = "a timing, run by hand in release"]
fn an_import_over_a_design_that_holds_its_records() {
    let (_, document, records, links) = scaled_design::document_linked_as_the_everyday(9_880);
    println!("records: {records}, links: {links}");
    let with_names = |every: usize, word: &str| {
        let mut document = document.clone();
        for node in document["nodes"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .step_by(every)
        {
            if let Some(Value::String(name)) = node["properties"].get_mut("name") {
                name.push_str(word);
            }
        }
        read(&document)
    };
    let as_made = read(&document);
    let folder = std::env::temp_dir().join(format!("flo2-core-import-over-{}", std::process::id()));
    for (at, place) in [
        ("in memory", Place::Memory),
        ("on disk", Place::Folder(folder.clone())),
    ] {
        let Ok(store) = Store::open(&place, &tools::key_spaces(), OpenMode::MakeNew) else {
            println!("TIME {at}: not built");
            continue;
        };
        let named = Some(("0000000000000000".into(), "timing".into()));
        let design = tools::put_together(&place, store, named).unwrap();
        for (what, doc) in [
            ("into an empty design", &as_made),
            ("again, unchanged", &as_made),
            ("one name in ten replaced", &with_names(10, " (one)")),
            ("every name replaced", &with_names(1, " (all)")),
            (
                "every name replaced, a second time",
                &with_names(1, " (more)"),
            ),
        ] {
            let started = Instant::now();
            let report = exchange::import(
                design.design(),
                doc,
                ImportOptions::default(),
                &tools::on_exchange::settling(),
                &mut tools::on_exchange::keeping_earlier::<tools::AsItRuns>(),
                facts(),
                WAIT,
            )
            .unwrap_or_else(|e| panic!("{e}"));
            println!(
                "TIME {at}, {what}: {:?}, {} changed; {} records now",
                started.elapsed(),
                json!(report.properties_changed.values().sum::<usize>()),
                design.design().view().count_records(None).unwrap()
            );
        }
    }
    let _ = std::fs::remove_dir_all(folder);
}

fn read(document: &Value) -> ExportDocument {
    ExportDocument::from_text(&document.to_string()).unwrap()
}
