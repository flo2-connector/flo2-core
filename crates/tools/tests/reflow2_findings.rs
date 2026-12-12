//! The gap checks brought over so far find what reflow2 0.105.0 finds, with the same ids and words.
//!
//! `captured/findings_phase_coverage.json` holds, for ten designs made for the purpose, each design as reflow2
//! 0.105.0 exported it and its `detect_gaps` reply with room for everything, captured from its program on 2026-12-12
//! with the design in memory (one schema stamp is kept for all ten). Each design is imported here, the gap checks
//! run on it, the acknowledged findings set apart, and the open ones cut to the same size; reflow2's reply, kept to
//! the names the checks here can raise, must equal it row for row. Each later part of build 5 adds its checks and its
//! designs.

use std::time::Duration;

use exchange::{ExportDocument, ImportOptions};
use graph::WriterFacts;
use serde_json::Value;
use tools::assemble::{Assembled, key_spaces, put_together};
use tools::on_checks::{findings, names_raised};

const PHASE_COVERAGE: &str = include_str!("captured/findings_phase_coverage.json");

/// reflow2's words that flo2-core says otherwise in a finding, each a named difference (interface 10, section 8),
/// applied to reflow2's rows before they are compared.
const SAID_OTHERWISE: &[(&str, &str)] = &[(
    "One `allocate` call (this capability -> its component)",
    "One `draw_edges` item `allocate` (this capability -> its component)",
)];

fn as_flo2_core_says(mut row: Value) -> Value {
    for field in ["title", "description", "evidence"] {
        if let Some(text) = row[field].as_str() {
            let mut text = text.to_string();
            for (theirs, ours) in SAID_OTHERWISE {
                text = text.replace(theirs, ours);
            }
            row[field] = Value::from(text);
        }
    }
    row
}

fn imported(stamp: &Value, export: &Value) -> Assembled {
    let mut doc = export.clone();
    doc["stamp"] = stamp.clone();
    let doc: ExportDocument = serde_json::from_value(doc).unwrap();
    let store = store::Store::open(
        &store::Place::Memory,
        &key_spaces(),
        store::OpenMode::MakeNew,
    )
    .unwrap();
    let open = put_together(
        &store::Place::Memory,
        store,
        Some(("5555555555555555".into(), "findings".into())),
    )
    .unwrap();
    exchange::import(
        open.design(),
        &doc,
        ImportOptions::default(),
        &tools::on_exchange::settling(),
        WriterFacts::nobody("findings"),
        Duration::from_secs(10),
    )
    .unwrap();
    open
}

fn compare(captured: &str) -> usize {
    let captured: Value = serde_json::from_str(captured).unwrap();
    let raised: Vec<&str> = names_raised().iter().map(|n| n.as_str()).collect();
    let mut compared = 0;
    for d in captured["designs"].as_array().unwrap() {
        let name = d["design"].as_str().unwrap();
        let open = imported(&captured["stamp"], &d["export"]);
        let view = open.design().view();
        let found = findings(&view, open.views()).unwrap();
        assert!(found.not_computed.is_empty(), "{name}");
        let ours = checks::cut_to_size(found.open, 10_000_000, checks::size::NARROW_WITH_SCOPE);
        let ours: Vec<Value> = ours
            .items
            .iter()
            .map(|r| serde_json::to_value(r).unwrap())
            .collect();
        let theirs: Vec<Value> = d["detect_gaps"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|i| raised.contains(&i["gap_source"].as_str().unwrap()))
            .cloned()
            .map(as_flo2_core_says)
            .collect();
        assert_eq!(ours, theirs, "{name}");
        compared += theirs.len();
    }
    compared
}

#[test]
fn the_phase_coverage_check_finds_what_reflow2_finds() {
    // Ten designs: empty, structure only, concept only, built without conventions, every phase, a flow as the
    // structure, two lines of reasoning (by their steps, and by a project's domain), a reasoning domain beside a
    // capability, and a finding acknowledged in reflow2.
    assert_eq!(compare(PHASE_COVERAGE), 14);
}
