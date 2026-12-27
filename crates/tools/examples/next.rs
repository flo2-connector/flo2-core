//! Import a reflow2 export into a design held in memory and print, as JSON, what flo2-core's `what_next` answers
//! (with no limit given, and with a limit past every band), what `unclaimed_findings` answers for every recorded
//! change, the open questions whole and for each contributor, and the decisions an accepted decision has withdrawn,
//! which `what_next` leaves out where reflow2 does not (choice C6). `tools/compare-next.py` sets them beside reflow2
//! 0.105.0's answers on the same file.
//!
//! `cargo run --release -p tools --example next -- <export.json>`

use std::time::Duration;

use checks::reports::questions::open_questions_for;
use checks::reports::unclaimed::unclaimed_findings_near;
use checks::reports::what_next::{DEFAULT_LIMIT, what_next};
use exchange::{ExportDocument, ImportOptions};
use graph::{Reader as _, WriterFacts};
use serde_json::{Map, Value, json};
use tools::{key_spaces, put_together};

/// A limit no band reaches.
const NO_LIMIT: usize = 1_000_000;

fn ids_of(view: &graph::View, record_type: &str) -> Vec<String> {
    view.records_of_type(record_type)
        .expect("the records read")
        .map(|r| r.expect("a record reads").id)
        .collect()
}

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
        Some(("5555555555555555".into(), "next".into())),
    )
    .expect("a design in memory");
    exchange::import(
        open_design.design(),
        &doc,
        ImportOptions::default(),
        &tools::on_exchange::settling(),
        &mut tools::on_exchange::keeping_earlier::<tools::AsItRuns>(),
        WriterFacts::nobody("next"),
        Duration::from_secs(600),
    )
    .expect("the export imports");
    let view = open_design.design().view();
    let views = open_design.views();
    let changes = ids_of(&view, "ChangeEvent");
    let change_refs: Vec<&str> = changes.iter().map(String::as_str).collect();
    let mut withdrawn = Vec::new();
    for id in ids_of(&view, "Decision") {
        if views.is_withdrawn(&view, &id).expect("withdrawn reads") {
            withdrawn.push(id);
        }
    }
    let mut by_contributor = Map::new();
    for who in ids_of(&view, "Contributor") {
        let asked =
            open_questions_for(&view, &views.of(&view), Some(&who)).expect("the questions read");
        by_contributor.insert(who, serde_json::to_value(asked).expect("JSON"));
    }
    let unclaimed = unclaimed_findings_near(&view, &change_refs).expect("the findings read");
    println!(
        "{}",
        json!({
            "what_next": what_next(&view, &views.of(&view), DEFAULT_LIMIT).expect("what_next reads"),
            "what_next_whole": what_next(&view, &views.of(&view), NO_LIMIT).expect("what_next reads"),
            "no_limit": NO_LIMIT,
            "change_events": changes,
            "unclaimed_findings": {
                "count": unclaimed.candidates.len(),
                "candidates": unclaimed.candidates,
                "subjects_examined": unclaimed.subjects_examined,
                "unknown_events": unclaimed.unknown_events,
            },
            "open_questions": open_questions_for(&view, &views.of(&view), None).expect("the questions read"),
            "open_questions_by_contributor": Value::Object(by_contributor),
            "withdrawn_decisions": withdrawn,
        })
    );
}
