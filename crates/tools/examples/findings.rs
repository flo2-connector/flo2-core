//! Import a reflow2 export into a design held in memory, run the gap checks brought over so far, and print what they
//! found as JSON: the open findings, the ids of the acknowledged ones, what was not computed, and the names the
//! checks here can raise. `tools/compare-findings.py` sets it beside reflow2 0.105.0's `detect_gaps` on the same
//! file.
//!
//! `cargo run --release -p tools --example findings -- <export.json>`

use std::time::Duration;

use exchange::{ExportDocument, ImportOptions};
use graph::WriterFacts;
use serde_json::json;
use tools::on_checks::{findings, names_raised};
use tools::{key_spaces, put_together};

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("the path of a reflow2 export");
    let text = std::fs::read_to_string(&path).expect("the export can be read");
    let doc: ExportDocument = serde_json::from_str(&text).expect("the export is a design");
    let store = store::Store::open(
        &store::Place::Memory,
        &key_spaces(),
        store::OpenMode::MakeNew,
    )
    .expect("a store in memory");
    let open = put_together(
        &store::Place::Memory,
        store,
        Some(("5555555555555555".into(), "findings".into())),
    )
    .expect("a design in memory");
    exchange::import(
        open.design(),
        &doc,
        ImportOptions::default(),
        &tools::on_exchange::settling(),
        &mut tools::on_exchange::keeping_earlier::<tools::AsItRuns>(),
        WriterFacts::nobody("findings"),
        Duration::from_secs(600),
    )
    .expect("the export imports");
    let view = open.design().view();
    let found = findings::<tools::AsItRuns>(&view, open.views()).expect("the checks run");
    let out = json!({
        "open": found.open,
        "acknowledged": found.acknowledged.iter().map(|(f, _)| f.id.clone()).collect::<Vec<_>>(),
        "not_computed": found.not_computed,
        "names_raised": names_raised(),
    });
    println!("{out}");
}
