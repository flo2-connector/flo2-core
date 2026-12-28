//! `add_component`, `add_interface` and `set_interface_spec`, beside reflow2 0.105.0's, on the same designs
//! (build 5 step 16).
//!
//! `captured/parts_and_interfaces.json` holds five designs reflow2 made in memory on 2026-12-15, each exported
//! before any call, and its reply or refusal to every call made on it, in order, with what was written read back:
//!
//! - parts: what a new one needs; every field, and a value outside each list; each level; a revise of one field,
//!   of none and of the same values; a null for each field; and an argument it does not take;
//! - parts close to one another: the same words under a new id, refused until the writer chooses; judged distinct
//!   from the right one, from the wrong one and from one that is not there; a part that takes another's place,
//!   with the function allocated to the old one moving over, twice, and on a revise; what a part may not replace;
//!   words a little apart, far apart and too few to judge; and the words of a capability, which is a note;
//! - interfaces: what a new one needs; both sides named, each kind of side that is not there or is not a part, a
//!   consumer of another type, the same side twice, and a side added on a revise; and a null for each field and
//!   for a side;
//! - what a consumer must agree with: an interface that is not there; each field alone, all at once, and one
//!   changed with the rest kept; the id by each of its names; units trimmed, empty, and beside a refused field; a
//!   value outside each list; and a null, which leaves a field alone;
//! - interface names that read alike: a long name said again under a new id, which is a note and never a refusal,
//!   one unlike any other, and one with its sides. Every record of this design is written once before the calls:
//!   reflow2's scores on an index that has seen revisions differ from a fresh one's (interface 15, "Decided by the owner"), and
//!   after 17 interface writes it named no near record where, with the same records written once, it named one
//!   (measured 2026-12-15), so the comparison is made where its index holds no earlier copy.
//!
//! Here each export is imported and each call made in the same order. Every reply, every refusal and every read
//! back must be reflow2's, field for field, but for the differences named in interface 10, section 8, which the
//! shared rules (`shared/as_here.rs`) apply to reflow2's side: reflow2's hint after a part or an interface is written
//! goes on to `detect_defects`, which flo2-core does not keep, so a part's hint is not given and an interface's ends
//! before it, and the hints that clause offered (`detect_defects` and the check-health skill) are not in the reply's
//! block of hints; where a refusal says to draw `provides` or `consumes` later, it names the `draw_edges` item; and the
//! retire-from-design and establish-taxonomy skills, which are not served, are not named. Each reply here is given
//! the hints stage 9 of the call path gives it (`shared/replay.rs`, `with_the_hints`).
//!
//! Three of the made-up parts are in the same words, so they score the same. reflow2 lists records of equal score
//! in the order its index holds them, and gave two orders in this one capture; flo2-core lists them by id
//! (interface 15, "Decided by the owner", decided 2026-12-07). The two calls that list all three, and the one that lists two
//! interfaces of the same name, are rows of `shared/answered_otherwise.json`. So are the two refusals of a part with no
//! description, which name `description` here and `purpose` there.

use serde_json::{Value, json};
use tools::list::Access;
use tools::served::Handler;
use tools::served_tool;

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{
    AsHere, Compared as Answer, SoFar, call, captured, design_named, imported, with_the_hints,
};

const CAPTURED: &str = include_str!("captured/parts_and_interfaces.json");
const TOOLS: [&str; 3] = ["add_component", "add_interface", "set_interface_spec"];

#[test]
fn the_three_tools_answer_as_reflow2_does() {
    let captured = captured(CAPTURED);
    let mut here = AsHere::new();
    let (mut answered, mut refusals, mut read_back) = (0, 0, 0);
    for d in captured["designs"].as_array().unwrap() {
        let name = d["design"].as_str().unwrap();
        let open = imported(&captured["stamp"], &d["export"]);
        let mut so_far = SoFar::default();
        for (i, c) in d["calls"].as_array().unwrap().iter().enumerate() {
            let label = c["label"].as_str().unwrap();
            let tool = c["tool"].as_str().unwrap();
            let at = format!("{name}, call {i} ({label})");
            let called = call(&open, tool, &c["args"]);
            // The sizes of a replaced value are added by the call path's receipt (`callpath::receipt`, whose own tests
            // hold them), and this test calls the handler directly.
            let mut c = c.clone();
            let replaced = c.pointer_mut("/reply/revision/replaced");
            let replaced = replaced.and_then(Value::as_array_mut).into_iter().flatten();
            for entry in replaced.filter_map(Value::as_object_mut) {
                entry.remove("prior_chars");
                entry.remove("after_chars");
            }
            let ours = match called.answer {
                Ok(reply) => Answer::Reply {
                    data: with_the_hints(tool, &c["args"], reply),
                    notes: Value::Null,
                },
                Err(words) => {
                    assert!(!called.committed, "{at}: a refused call writes nothing");
                    refusals += 1;
                    Answer::Refused { words, code: None }
                }
            };
            let theirs = Answer::captured(&c);
            let place = ("parts_and_interfaces", name, label);
            let differ = here.differences(place, &c, &theirs, &ours, &mut so_far);
            assert!(differ.is_empty(), "{at}: {}", differ.join("\n"));
            match ours {
                Answer::Refused { .. } => {}
                Answer::Reply { .. } if TOOLS.contains(&tool) => answered += 1,
                Answer::Reply { .. } => read_back += 1,
            }
        }
    }
    assert_eq!((answered, refusals, read_back), (62, 44, 28));
}

/// The modules of a design and the interface specification between them, stated with these three tools alone and
/// read back: what the step is for.
#[test]
fn two_modules_and_the_contract_between_them_are_stated_and_read_back() {
    let captured = captured(CAPTURED);
    let open = design_named(&captured, "parts");
    for args in [
        json!({"id": "cmp:store", "name": "Store", "description": "Keeps every record on disk and gives it back by its key.",
               "kind": "module", "status": "realized"}),
        json!({"id": "cmp:graph", "name": "Graph", "description": "Reads and writes records and links through the store, a batch at a time.",
               "kind": "module"}),
    ] {
        let called = call(&open, "add_component", &args);
        assert!(called.answer.is_ok(), "{:?}", called.answer);
    }
    let made = call(
        &open,
        "add_interface",
        &json!({"id": "ifc:storage", "name": "Storage", "description": "Get, put and scan by key, all or nothing.",
                "provided_by": ["cmp:store"], "consumed_by": ["cmp:graph"]}),
    )
    .answer
    .unwrap();
    assert_eq!(
        made["edges_drawn"],
        json!([
            "cmp:store PROVIDES ifc:storage",
            "cmp:graph CONSUMES ifc:storage"
        ])
    );
    let spec = call(
        &open,
        "set_interface_spec",
        &json!({"interface_id": "ifc:storage", "medium": "library", "paradigm": "synchronous",
                "payload_format": "binary", "auth": "none", "transport_security": "none",
                "error_model": "A failure names the key and nothing is half written.", "units": ["none"]}),
    )
    .answer
    .unwrap();
    assert_eq!(spec["properties"]["medium"], "library");
    assert_eq!(
        spec["properties"]["description"],
        "Get, put and scan by key, all or nothing."
    );

    let read = call(
        &open,
        "get_node",
        &json!({"id": "ifc:storage", "include_edges": true}),
    )
    .answer
    .unwrap();
    assert_eq!(
        read["node"]["properties"]["error_model"],
        spec["properties"]["error_model"]
    );
    let sides: Vec<(&str, &str)> = read["edges"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            (
                e["edge_type"].as_str().unwrap(),
                e["from_id"].as_str().unwrap(),
            )
        })
        .collect();
    assert!(sides.contains(&("PROVIDES", "cmp:store")), "{sides:?}");
    assert!(sides.contains(&("CONSUMES", "cmp:graph")), "{sides:?}");
}

#[test]
fn all_three_are_writing_tools() {
    for name in TOOLS {
        let tool = served_tool(name).unwrap();
        assert_eq!(tool.access(), Access::Writes, "{name}");
        assert!(matches!(tool.handler, Handler::Writes(_)), "{name}");
    }
}
