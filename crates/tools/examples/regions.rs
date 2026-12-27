//! Import a reflow2 export into a design held in memory and, for every Project and Component, print the region
//! `detect_gaps` would read from it at the depth given and the open findings in that region, as JSON.
//! `tools/compare-regions.py` sets it beside reflow2 0.105.0's `detect_gaps` with `scope` on the same file.
//!
//! `cargo run --release -p tools --example regions -- <export.json> <depth>`

use std::time::Duration;

use checks::reports::gaps::{in_scope, region};
use exchange::{ExportDocument, ImportOptions};
use graph::{Reader as _, WriterFacts};
use serde_json::json;
use tools::on_checks::{findings, names_raised};
use tools::{key_spaces, put_together};

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("the path of a reflow2 export");
    let depth: usize = args
        .next()
        .map(|d| d.parse().expect("a depth"))
        .unwrap_or(checks::reports::gaps::DEFAULT_SCOPE_DEPTH);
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
        Some(("5555555555555555".into(), "regions".into())),
    )
    .expect("a design in memory");
    exchange::import(
        open.design(),
        &doc,
        ImportOptions::default(),
        &tools::on_exchange::settling(),
        &mut tools::on_exchange::keeping_earlier::<tools::AsItRuns>(),
        WriterFacts::nobody("regions"),
        Duration::from_secs(600),
    )
    .expect("the export imports");
    let view = open.design().view();
    let found = findings::<tools::AsItRuns>(&view, open.views()).expect("the checks run");
    let mut seeds = Vec::new();
    for record_type in ["Project", "Component"] {
        for record in view.records_of_type(record_type).expect("the records read") {
            let id = record.expect("a record").id;
            let held = region(&view, &id, depth).expect("the region is worked out");
            let scoped = in_scope(found.open.clone(), &id, depth, &held, usize::MAX);
            seeds.push(json!({
                "seed": id,
                "region_size": scoped.region_size,
                "in_scope": scoped.items.iter().map(|r| r.finding.id.clone()).collect::<Vec<_>>(),
                "project_level": scoped.project_level,
            }));
        }
    }
    println!(
        "{}",
        json!({ "seeds": seeds, "not_computed": found.not_computed, "names_raised": names_raised() })
    );
}
