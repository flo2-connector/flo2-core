//! The real round trip (interface 11, section 9, first check), on files that are never in this repository.
//!
//! `FLO2_CORE_ROUND_TRIP_DIR` names a folder holding `in/<name>.json` (an export written by reflow2) and
//! `out/<name>.json` (reflow2 0.105.0's own import of it into an empty design, exported again). Each `in` file,
//! imported here into an empty design and exported, has the content hash of its `out` file; and so does each `out`
//! file. Nothing of a file's content is printed: counts, hashes, times and memory only.
//!
//! Run with `FLO2_CORE_ROUND_TRIP_DIR=… cargo test -p exchange --release --test real_round_trip -- --ignored
//! --nocapture` (one name at a time, with `FLO2_CORE_ROUND_TRIP_NAMES=a`, for each file's peak memory).

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use exchange::{EarlierContent, ExportDocument, ImportOptions};
use graph::{Design, WriterFacts};

fn peak_resident_kib() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    status
        .lines()
        .find_map(|l| l.strip_prefix("VmHWM:"))
        .and_then(|v| v.trim().trim_end_matches("kB").trim().parse().ok())
}

/// Import `path` into an empty design and export it: the export's hash, the counts, and the times taken.
fn import_then_export(path: &Path) -> (String, usize, usize, Duration, Duration, Duration) {
    let started = Instant::now();
    let text = std::fs::read_to_string(path).expect("the file reads");
    let doc = ExportDocument::from_text(&text).expect("an export document");
    drop(text);
    let read = started.elapsed();
    let design = Design::in_memory(
        graph::settings(schema::the_schema()),
        "0000000000000000",
        "round trip",
    )
    .unwrap();
    let started = Instant::now();
    let report = exchange::import(
        &design,
        &doc,
        ImportOptions::default(),
        // No settle table: this round trip reads no settle (the table is `kinds`', handed in by `tools`).
        &[],
        // Nor does it keep what it replaces, which is `kinds`' too: the design is empty.
        &mut |_, _, _| Ok(EarlierContent::NothingReplaced),
        WriterFacts::nobody("the round trip"),
        Duration::from_secs(10),
    )
    .unwrap_or_else(|e| {
        panic!(
            "the import was refused ({} characters of refusal; not printed)",
            e.to_string().len()
        )
    });
    let imported = started.elapsed();
    assert_eq!(report.nodes_written, doc.nodes.len());
    let started = Instant::now();
    let out = exchange::export(&design.view(), &design.identity().id, false).unwrap();
    let exported = started.elapsed();
    (
        out.content_hash.clone().unwrap(),
        out.nodes.len(),
        out.edges.len(),
        read,
        imported,
        exported,
    )
}

#[test]
#[ignore = "reads the owner's files from FLO2_CORE_ROUND_TRIP_DIR, which are never in the repository"]
fn each_real_file_comes_back_with_the_hash_reflow2_gives_it() {
    let dir = PathBuf::from(
        std::env::var("FLO2_CORE_ROUND_TRIP_DIR")
            .expect("FLO2_CORE_ROUND_TRIP_DIR names the folder"),
    );
    let names = std::env::var("FLO2_CORE_ROUND_TRIP_NAMES").unwrap_or_else(|_| "a,b".to_string());
    for name in names.split(',') {
        let expected = ExportDocument::from_text(
            &std::fs::read_to_string(dir.join("out").join(format!("{name}.json"))).unwrap(),
        )
        .unwrap();
        let want = expected.content_hash.clone().unwrap();
        assert_eq!(
            expected.verify_content_hash(),
            Some(true),
            "{name}: out's own hash"
        );
        for side in ["in", "out"] {
            let (hash, nodes, edges, read, imported, exported) =
                import_then_export(&dir.join(side).join(format!("{name}.json")));
            println!(
                "{name} {side}: {nodes} records, {edges} links; read {read:?}, import {imported:?}, export {exported:?}; \
                 hash {hash}; expected {want}; peak {:?} KiB",
                peak_resident_kib()
            );
            assert_eq!(hash, want, "{name} {side}: the content hash differs");
        }
    }
}
