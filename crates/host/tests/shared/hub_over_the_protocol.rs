//! A hub's captured calls made on the program itself, as a client makes them: the designs in a folder it serves over HTTP,
//! behind the trusted gateway or with none, and the hub alone over a program's input and output. For `reflow2_hub.rs` and
//! `reflow2_hub_walk.rs`, which hold each answer as they hold the call path's.

use rmcp::ErrorData;
use rmcp::model::{CallToolResult, ErrorCode};
use serde_json::{Value, json};

use super::a_client::{Folder, GATEWAY, Hosted, Session, make};
use super::on_a_hub::HUB;

/// How a call is sent, whichever way the program is reached.
type Send<'a> = Box<dyn FnMut(&str, &Value, Option<&Value>) -> Value + 'a>;

/// An answer as the call path gives one, from the protocol's message.
fn answer(message: &Value) -> Result<CallToolResult, ErrorData> {
    match message.get("error") {
        Some(error) => {
            let code = i32::try_from(error["code"].as_i64().unwrap()).unwrap();
            let words = error["message"].as_str().unwrap().to_string();
            Err(ErrorData::new(ErrorCode(code), words, None))
        }
        None => Ok(serde_json::from_value(message["result"].clone()).unwrap()),
    }
}

/// Every call of the runs given, in order, each run on designs of its own but the one named `counted`, which goes on from
/// the run before it on a session of its own, as reflow2's did: what `each` is given is the run's name, the captured call
/// and the answer.
pub fn each_call<'a>(
    file: &Value,
    runs: impl Iterator<Item = &'a Value>,
    mut each: impl FnMut(&str, &Value, Result<CallToolResult, ErrorData>),
) {
    let mut folder = Folder::new("hub");
    let mut hosted = None;
    for run in runs {
        let (name, way) = (run["run"].as_str().unwrap(), run["way"].as_str().unwrap());
        if name != "counted" {
            hosted = None;
            folder = Folder::new(&format!("hub {}", name.len()));
            for (design, export) in file["designs"].as_object().unwrap() {
                let mut document = export.clone();
                document["stamp"] = file["stamp"].clone();
                if way != "own" {
                    make(&folder.0, design, &document);
                } else if document["graph_id"] == json!(HUB) {
                    std::fs::write(folder.0.join("in.json"), document.to_string()).unwrap();
                }
            }
        }
        let mut send: Send = if way == "own" {
            let mut session = Session::start(&folder.0, &["--graph-path", ".flo2/graph"]);
            let taken = session.call("import_graph", &json!({"path": "in.json"}), None);
            assert_ne!(taken["result"]["isError"], json!(true), "{taken}");
            session.stop();
            // A session of its own, so that the import is not counted among the calls compared.
            let mut session = Session::start(&folder.0, &["--graph-path", ".flo2/graph"]);
            Box::new(move |tool, args, meta| session.call(tool, args, meta))
        } else {
            let gateway = (way == "gateway").then_some(GATEWAY);
            let hosted: &Hosted = hosted.get_or_insert_with(|| Hosted::start(&folder.0, gateway));
            let mut session = hosted.open(HUB);
            Box::new(move |tool, args, meta| session.call(tool, args, meta))
        };
        for call in run["calls"].as_array().unwrap() {
            // How many tools are listed, and with what, is `the_served_list.rs`'s to hold.
            if call["list"] == json!(true) {
                continue;
            }
            let tool = call["tool"].as_str().unwrap_or("propagate_from");
            let meta = Some(&call["meta"]).filter(|meta| meta.is_object());
            each(name, call, answer(&send(tool, &call["args"], meta)));
        }
    }
}
