//! What a write's reply says of how a record reads is what the next call reads of it (the owner's word of 2026-12-25;
//! detailed design 7, section 3, "What a write says is what the next read says"): after every write of every captured
//! design, whichever tool made it, and on made-up designs for what no capture holds. Over the program's own protocol, and
//! hosted, the same is held by `crates/host/tests/a_reply_is_the_next_read.rs`.

use serde_json::{Value, json};
use tools::assemble::Assembled;
use tools::list::Access;
use tools::served::Handler;
use tools::served_tool;

#[path = "shared/captures.rs"]
#[allow(dead_code)]
mod captures;
#[path = "shared/next_read.rs"]
mod next_read;
#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use next_read::{Held, says_a_reading};
use replay::{call, captured, imported};

const LOOP_STATUS: &str = include_str!("captured/loop_status.json");

fn empty() -> Value {
    let like = captured(LOOP_STATUS);
    let mut export = like["designs"][0]["export"].clone();
    export["nodes"] = json!([]);
    export["edges"] = json!([]);
    export.as_object_mut().unwrap().remove("content_hash");
    export["stamp"] = like["stamp"].clone();
    export
}

fn open(export: &Value) -> Assembled {
    imported(&export["stamp"], export)
}

fn ask(open: &Assembled) -> impl FnMut(&str, Value) -> Value {
    |tool, args| {
        let said = call(open, tool, &args).answer;
        said.unwrap_or_else(|why| panic!("{tool} {args}: {why}"))
    }
}

/// Every captured write, made in its place on its design.
#[test]
fn what_every_captured_write_says_the_next_read_says() {
    let mut held = Held::default();
    let empty = empty();
    for design in captures::all() {
        let calls = design.calls.iter().map(|call| call.call.clone()).collect();
        if !says_a_reading(&calls) {
            continue;
        }
        let open = open(design.export.as_ref().unwrap_or(&empty));
        for asked in &design.calls {
            let before = asked.before.iter();
            let calls = before.map(|(tool, args)| (tool.as_str(), args));
            let itself = (asked.call["tool"].as_str().unwrap(), &asked.call["args"]);
            for (tool, args) in calls.chain([itself]) {
                let writes = served_tool(tool).is_some_and(|t| {
                    t.access() == Access::Writes && !matches!(t.handler, Handler::Imports(_))
                });
                if !writes || !args.is_object() {
                    continue;
                }
                if let Ok(reply) = call(&open, tool, args).answer {
                    held.one(tool, args, &reply, &mut ask(&open));
                }
            }
        }
    }
    held.end(221, 53, 14, 4);
}
