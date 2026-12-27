//! Import a reflow2 export into a design held in memory and print, as JSON, what flo2-core's `closure_report`
//! answers, and what its `arrival_delta` answers for every increment and every release the design holds, in order
//! of id, for an id that names nothing and for a record that is neither. `tools/compare-closure.py` sets them beside
//! reflow2 0.105.0's answers on the same file.
//!
//! `cargo run --release -p tools --example closure -- <export.json>`

use std::time::Duration;

use exchange::{ExportDocument, ImportOptions};
use graph::{Reader as _, WriterFacts};
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::Transport;
use tools::served::{Files, Given, Session};
use tools::{key_spaces, put_together};

/// An id no design holds.
const NAMES_NOTHING: &str = "epoch:names-nothing-compare-closure";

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
        Some(("5555555555555555".into(), "closure".into())),
    )
    .expect("a design in memory");
    exchange::import(
        open_design.design(),
        &doc,
        ImportOptions::default(),
        &tools::on_exchange::settling(),
        &mut tools::on_exchange::keeping_earlier::<tools::AsItRuns>(),
        WriterFacts::nobody("closure"),
        Duration::from_secs(600),
    )
    .expect("the export imports");
    let view = open_design.design().view();
    let identity = open_design.design().identity();
    let given = |args: Value| Given {
        args: args.as_object().cloned().unwrap_or_default(),
        design: &identity,
        views: open_design.views(),
        search: open_design.search(),
        budget_chars: None,
        files: Files::Served,
        today: graph::dates::today_utc(),
        transport: Transport::Session,
        session: Session::default(),
    };
    let said = |answer: Answer| -> Value {
        match answer {
            Answer::Reply(Reply::Data(map)) => Value::Object(map),
            Answer::Reply(Reply::Prose(text)) => json!({ "text": text }),
            Answer::Refusal(w)
            | Answer::BadArguments(w)
            | Answer::BadArgumentsWithData(w, _)
            | Answer::NotAllowed(w)
            | Answer::Failure(w) => json!({ "refused": w }),
        }
    };
    let ids_of = |record_type: &str| -> Vec<String> {
        let mut ids: Vec<String> = view
            .records_of_type(record_type)
            .expect("the records read")
            .map(|r| r.expect("a record reads").id)
            .collect();
        ids.sort();
        ids
    };
    let arrival = |id: &str| {
        said(reads("arrival_delta")(
            &given(json!({ "target_id": id })),
            &view,
        ))
    };
    let mut moments = ids_of("DesignEpoch");
    moments.extend(ids_of("Release"));
    let mut arrivals = Map::new();
    for id in &moments {
        arrivals.insert(id.clone(), arrival(id));
    }
    let neither = ids_of("Requirement")
        .into_iter()
        .chain(ids_of("Capability"))
        .next();
    let steps = view
        .records_of_type("Inference")
        .expect("the steps read")
        .count();
    let mut out = Map::new();
    out.insert(
        "closure".into(),
        said(reads("closure_report")(&given(json!({})), &view)),
    );
    out.insert("arrival".into(), Value::Object(arrivals));
    out.insert("names_nothing".into(), arrival(NAMES_NOTHING));
    out.insert(
        "neither".into(),
        match &neither {
            Some(id) => json!({ "id": id, "answer": arrival(id) }),
            None => Value::Null,
        },
    );
    out.insert("steps_of_reasoning".into(), json!(steps));
    println!("{}", Value::Object(out));
}
