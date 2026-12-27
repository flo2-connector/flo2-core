//! Import a reflow2 export into a design held in memory and print, as JSON, what flo2-core's `graph_report` answers:
//! the report with every check and every increment, the report as it is given by default, and the report as a
//! document, each given all the room it asks for. `tools/compare-graph.py` sets them beside reflow2 0.105.0's answers
//! on the same file.
//!
//! `cargo run --release -p tools --example graph -- <export.json>`

use std::time::Duration;

use exchange::{ExportDocument, ImportOptions};
use graph::{Reader as _, WriterFacts};
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::Transport;
use tools::served::{Files, Given, Session};
use tools::{key_spaces, put_together};

/// Room for every row whole.
const ROOM: u64 = 100_000_000;

/// A served tool that reads, by its name: its handler as the served list holds it, which is the one way in.
fn reads(name: &str) -> fn(&Given<'_>, &graph::View) -> Answer {
    match tools::served_tool(name).map(|tool| tool.handler) {
        Some(tools::served::Handler::Reads(handler)) => handler,
        _ => panic!("`{name}` is not a served tool that reads"),
    }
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
        Some(("5555555555555555".into(), "graph".into())),
    )
    .expect("a design in memory");
    exchange::import(
        open_design.design(),
        &doc,
        ImportOptions::default(),
        &tools::on_exchange::settling(),
        &mut tools::on_exchange::keeping_earlier::<tools::AsItRuns>(),
        WriterFacts::nobody("graph"),
        Duration::from_secs(600),
    )
    .expect("the export imports");
    let view = open_design.design().view();
    let identity = open_design.design().identity();
    let ask = |args: Value, room: Option<u64>| -> Value {
        let given = Given {
            args: args.as_object().cloned().unwrap_or_default(),
            design: &identity,
            views: open_design.views(),
            search: open_design.search(),
            budget_chars: room,
            files: Files::Served,
            today: graph::dates::today_utc(),
            transport: Transport::Session,
            session: Session::default(),
        };
        match reads("graph_report")(&given, &view) {
            Answer::Reply(Reply::Data(map)) => Value::Object(map),
            Answer::Reply(Reply::Prose(text)) => json!({ "text": text }),
            other => json!({ "refused": format!("{other:?}") }),
        }
    };
    let steps = view
        .records_of_type("Inference")
        .expect("the steps read")
        .count();
    let mut out = Map::new();
    out.insert(
        "every".into(),
        ask(
            json!({"include_verifications": true, "include_open_increments": true}),
            Some(ROOM),
        ),
    );
    out.insert("default".into(), ask(json!({}), Some(ROOM)));
    out.insert("document".into(), ask(json!({"format": "markdown"}), None));
    out.insert("room".into(), json!(ROOM));
    out.insert("steps_of_reasoning".into(), json!(steps));
    println!("{}", Value::Object(out));
}
