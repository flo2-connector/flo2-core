//! Import a reflow2 export into a design held in memory and print the open defects flo2-core finds, as JSON, each
//! with whether a record it names is in a line of reasoning as reflow2's `is_in_a_line_of_reasoning` reads it (a step
//! concludes it, it is a premise of one, or it is a statement): there the owner's rules of 2026-12-23 and 24 read some of
//! it otherwise than reflow2 (interface 10, section 8). `tools/compare-defects.py` sets them beside reflow2 0.105.0's
//! `detect_defects` on the same file.
//!
//! `cargo run --release -p tools --example defects -- <export.json>`

use std::time::Duration;

use checks::defects::run_defects;
use checks::defects::{ALL, open};
use checks::{Until, is_a_statement, takes_part_in_reasoning};
use exchange::{ExportDocument, ImportOptions};
use graph::{Reader as _, WriterFacts};
use serde_json::json;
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
    let open_design = put_together(
        &store::Place::Memory,
        store,
        Some(("5555555555555555".into(), "defects".into())),
    )
    .expect("a design in memory");
    exchange::import(
        open_design.design(),
        &doc,
        ImportOptions::default(),
        &tools::on_exchange::settling(),
        &mut tools::on_exchange::keeping_earlier::<tools::AsItRuns>(),
        WriterFacts::nobody("defects"),
        Duration::from_secs(600),
    )
    .expect("the export imports");
    let view = open_design.design().view();
    let found = run_defects(
        &view,
        &open_design.views().of(&view),
        ALL,
        Until::none(),
        "loop_status",
    )
    .expect("the defect checks run");
    let mut rows = Vec::new();
    for d in open(&view, found.defects).expect("the acknowledgements read") {
        let mut reasoning = false;
        for id in &d.affected_ids {
            let statement = view
                .record_by_id(id)
                .expect("a record reads")
                .one()
                .is_some_and(|r| is_a_statement(&r.properties));
            if statement || takes_part_in_reasoning(&view, id).expect("a record reads") {
                reasoning = true;
                break;
            }
        }
        let mut row = serde_json::to_value(&d).expect("a defect is JSON");
        row["touches_reasoning"] = json!(reasoning);
        rows.push(row);
    }
    println!(
        "{}",
        json!({
            "defects": rows,
            "not_computed": found.not_computed,
            "categories": ALL.iter().map(|c| c.category().as_str()).collect::<Vec<_>>(),
        })
    );
}
