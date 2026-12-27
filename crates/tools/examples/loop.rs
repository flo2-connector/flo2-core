//! Import a reflow2 export into a design held in memory and print, as JSON, what flo2-core's `loop_status` answers
//! for the whole design and for each contributor, given all the time and room it asks for, each with the hints stage
//! 9 of the call path puts on it (`tools::hints`), and the size of each skill's text, which a hint to a skill says.
//! `tools/compare-loop.py` sets them beside reflow2 0.105.0's answers on the same file.
//!
//! `cargo run --release -p tools --example loop -- <export.json>`

use std::time::Duration;

use exchange::{ExportDocument, ImportOptions};
use graph::{Reader as _, WriterFacts};
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::Transport;
use tools::served::{Files, Given, Session};
use tools::{key_spaces, put_together};

/// All the time a design of any size takes, in milliseconds.
const TIME_MS: u64 = 600_000;

/// Room for every row whole.
const ROOM: u64 = 100_000_000;

/// The served tool `loop_status`, on a call that reaches no other design: its handler as the served list holds it, which is
/// the one way in.
fn loop_status(given: &Given<'_>, view: &graph::View) -> Answer {
    match tools::served_tool("loop_status").map(|tool| tool.handler) {
        Some(tools::served::Handler::ReadsPlaced(handler)) => handler(given, view, None),
        _ => panic!("`loop_status` is not served as a tool that is told of the other designs"),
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
        Some(("5555555555555555".into(), "loop".into())),
    )
    .expect("a design in memory");
    exchange::import(
        open_design.design(),
        &doc,
        ImportOptions::default(),
        &tools::on_exchange::settling(),
        &mut tools::on_exchange::keeping_earlier::<tools::AsItRuns>(),
        WriterFacts::nobody("loop"),
        Duration::from_secs(600),
    )
    .expect("the export imports");
    let view = open_design.design().view();
    let identity = open_design.design().identity();
    let ask = |contributor: Option<&str>| -> Value {
        let mut args = Map::new();
        args.insert("time_budget_ms".into(), json!(TIME_MS));
        if let Some(who) = contributor {
            args.insert("contributor_id".into(), json!(who));
        }
        let given = Given {
            args,
            design: &identity,
            views: open_design.views(),
            search: open_design.search(),
            budget_chars: Some(ROOM),
            files: Files::Served,
            today: graph::dates::today_utc(),
            transport: Transport::Session,
            session: Session::default(),
        };
        match loop_status(&given, &view) {
            Answer::Reply(Reply::Data(mut map)) => {
                // Stage 9, as the call path runs it.
                let offers = tools::hints::offers(&map, "loop_status");
                tools::hints::put_block(&mut map, &offers, ROOM as usize);
                Value::Object(map)
            }
            other => json!({ "refused": format!("{other:?}") }),
        }
    };
    let mut by_contributor = Map::new();
    for c in view
        .records_of_type("Contributor")
        .expect("the contributors read")
    {
        let id = c.expect("a contributor reads").id;
        by_contributor.insert(id.clone(), ask(Some(&id)));
    }
    let steps = view
        .records_of_type("Inference")
        .expect("the steps read")
        .count();
    println!(
        "{}",
        json!({
            "whole": ask(None),
            "by_contributor": Value::Object(by_contributor),
            "time_ms": TIME_MS,
            "room": ROOM,
            "steps_of_reasoning": steps,
            "skill_sizes": skills::NAMES
                .iter()
                .filter_map(|name| skills::find(name))
                .map(|skill| (skill.name.to_string(), json!(skill.body.chars().count())))
                .collect::<Map<String, Value>>(),
        })
    );
}
