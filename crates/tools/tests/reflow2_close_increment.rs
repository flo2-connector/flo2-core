//! `close_increment`, beside reflow2 0.105.0's, on the same designs (after build 5, increment B, step 1).
//!
//! `captured/close_increment.json` holds five designs reflow2 made in memory on 2026-12-16, each exported before
//! any call, and its reply or refusal to every call made on it, in order, with what was written read back (the
//! increment and the close's record with their links, the changes, the snapshots and the increments listed, and
//! `arrival_delta` on what closed):
//!
//! - what a close needs: an id and a way of closing, by each name the id has; the owner's word, from a contributor
//!   of the design; an increment that is there and open; a reason to drop one; a successor to supersede one, which
//!   is there, is another and is not itself closed; an arrived epoch to record the close in; each way of closing
//!   an increment with nothing unfinished; a reason and a day kept as given; a null for each argument; and an
//!   argument it does not take;
//! - every unfinished item answered: none, one missing, one twice, one that is not scheduled there, one delivered,
//!   a question answered and one withdrawn; staying on a deferral only; moving to no increment, to the one being
//!   closed, to one that is not there and to one that is closed or arrived; dropped with no reason; every problem
//!   named in one refusal; and an increment reopened and closed again, three times, each close with a record of
//!   its own;
//! - dropped and superseded with items: each item moved or dropped, and where each then reads;
//! - the plan on the record: items that leave with no snapshot, which asks for an arrived epoch; with one filed by
//!   the close; with one already filed, which needs none; with the plan moved since its snapshot; with an older
//!   snapshot holding the plan and the latest not; and an item already scheduled where it moves to;
//! - several increments folded into one: three superseded by a fourth, their items moved to it, one dropped, one
//!   going elsewhere, one held by two of them; then the fourth deferred with everything kept.
//!
//! Here each export is imported and each call made in the same order. Every reply, every refusal and every read
//! back must be reflow2's, field for field, but for the differences named in interface 10, section 8, which are
//! applied to reflow2's side from the one place they are kept (`shared/said_otherwise.json`, the lists
//! `close_increment` and `closure_report`): a refusal names `add_epoch` where reflow2 names `set_epoch_status`,
//! a `draw_edges` item `schedule_for` where reflow2 names the tool, and no `add_contributor`; and
//! `arrival_delta`'s note on a capability checked and not built names `create_node`. A member flo2-core puts beside
//! a writer shown, `who_acted`, is taken off our side by name (interface 10, section 11).
//!
//! reflow2 reopens a closed increment with `set_epoch_status`, which flo2-core does not keep: the three reopenings
//! of the capture are made with `add_epoch` and `status: planned` (the owner's word of 2026-12-09), and what the
//! increment then holds is compared.

use serde_json::{Value, json};
use tools::list::Access;
use tools::served::{Handler, find};

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{
    call, captured, design_named, difference, hints_as_given_here, imported, masked, said_as_here,
    with_the_hints,
};

#[path = "shared/added.rs"]
#[allow(dead_code)]
mod added;
use added::without_added;

#[path = "shared/said_otherwise.rs"]
#[allow(dead_code)]
mod said_otherwise;
use said_otherwise::said_otherwise;

const CAPTURED: &str = include_str!("captured/close_increment.json");
const TOOL: &str = "close_increment";

/// One of reflow2's strings as flo2-core says it.
fn words_as_said_here(text: &str) -> String {
    let mut text = said_as_here(text);
    for (theirs, ours) in said_otherwise("close_increment")
        .iter()
        .chain(said_otherwise("closure_report").iter())
    {
        text = text.replace(theirs, ours);
    }
    text
}

/// Every string in `v` as flo2-core says it.
fn strings_as_said_here(v: Value) -> Value {
    match v {
        Value::String(s) => Value::String(words_as_said_here(&s)),
        Value::Object(o) => Value::Object(
            o.into_iter()
                .map(|(k, v)| (k, strings_as_said_here(v)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.into_iter().map(strings_as_said_here).collect()),
        other => other,
    }
}

/// reflow2's reply as flo2-core gives it (interface 10, section 8).
fn as_said_here(mut reply: Value) -> Value {
    hints_as_given_here(&mut reply);
    strings_as_said_here(reply)
}

#[test]
fn close_increment_answers_as_reflow2_does() {
    let captured = captured(CAPTURED);
    let (mut answered, mut refusals, mut read_back, mut reopened, mut rebuilt) = (0, 0, 0, 0, 0);
    for d in captured["designs"].as_array().unwrap() {
        let name = d["design"].as_str().unwrap();
        let open = imported(&captured["stamp"], &d["export"]);
        for (i, c) in d["calls"].as_array().unwrap().iter().enumerate() {
            let label = c["label"].as_str().unwrap();
            let tool = c["tool"].as_str().unwrap();
            let at = format!("{name}, call {i} ({label})");
            if tool == "set_epoch_status" {
                // reflow2's reopening, made here with `add_epoch`. Its reply is the increment as it then stands;
                // `add_epoch`'s says the same of it.
                assert_eq!(c["args"]["status"], "planned", "{at}");
                let called = call(
                    &open,
                    "add_epoch",
                    &json!({"id": c["args"]["epoch_id"], "status": "planned"}),
                );
                let ours = called
                    .answer
                    .unwrap_or_else(|w| panic!("{at} refused: {w}"));
                assert!(called.committed, "{at}");
                assert_eq!(ours["node_id"], c["reply"]["node_id"], "{at}");
                assert_eq!(ours["properties"], c["reply"]["properties"], "{at}");
                reopened += 1;
                continue;
            }
            let called = call(&open, tool, &c["args"]);
            if let Some(words) = c.get("refused").and_then(Value::as_str) {
                assert_eq!(called.answer, Err(words_as_said_here(words)), "{at}");
                assert!(!called.committed, "{at}: a refused call writes nothing");
                assert_eq!(tool, TOOL, "{at}: only a close is refused here");
                refusals += 1;
                continue;
            }
            // A member flo2-core puts beside a writer shown is taken off by name (interface 10, section 11).
            let mut ours = masked(without_added(
                tool,
                with_the_hints(
                    tool,
                    &c["args"],
                    called
                        .answer
                        .unwrap_or_else(|w| panic!("{at} refused: {w}")),
                ),
            ));
            // An import leaves the text index to be built by the first answer that needs it, and that answer says
            // so here (interface 10, section 8, decided 2026-12-07). reflow2 builds its index at open and says
            // nothing.
            if let Some(o) = ours.as_object_mut()
                && o.remove("index_rebuilt").is_some()
            {
                rebuilt += 1;
            }
            let theirs = masked(as_said_here(c["reply"].clone()));
            assert!(ours == theirs, "{at}: {:?}", difference(&ours, &theirs, ""));
            if tool == TOOL {
                assert!(called.committed, "{at}: a close is written");
                answered += 1;
            } else {
                read_back += 1;
            }
        }
    }
    assert_eq!((answered, refusals, read_back, reopened), (30, 104, 100, 3));
    assert!(
        rebuilt <= 5,
        "at most one rebuild for each design: {rebuilt}"
    );
}

/// Several increments folded into one with this tool alone, and read back: what the step is for. Two planned
/// increments are superseded by a third, their items moved to it in one call each, and the plan each had is read
/// from its snapshot afterwards.
#[test]
fn two_increments_are_folded_into_a_third_and_each_item_reads_deferred_to_it() {
    let captured = captured(CAPTURED);
    let open = design_named(&captured, "several increments folded into one");
    let whole = "epoch:whole";
    for (epoch, items) in [
        ("epoch:north", vec!["req:n1", "req:n2", "req:shared"]),
        ("epoch:east", vec!["q:e1", "req:e2"]),
    ] {
        let leftovers: Vec<Value> = items
            .iter()
            .map(|item| json!({"item_id": item, "fate": "moves", "to": whole}))
            .collect();
        let closed = call(
            &open,
            TOOL,
            &json!({"epoch_id": epoch, "how": "superseded", "superseded_by": whole, "approver": "who:owner",
                    "recorded_in": "epoch:now", "leftovers": leftovers}),
        )
        .answer
        .unwrap_or_else(|w| panic!("{epoch} refused: {w}"));
        assert_eq!(closed["status"], "superseded");
        assert_eq!(closed["leftovers"].as_array().unwrap().len(), items.len());
        assert_eq!(
            closed["snapshot_id"],
            format!("snap:epoch:now:{epoch}"),
            "the plan is filed before its items leave"
        );

        let read = call(
            &open,
            "get_node",
            &json!({"id": epoch, "include_edges": true}),
        )
        .answer
        .unwrap();
        assert_eq!(read["node"]["properties"]["status"], "superseded");
        assert_eq!(read["node"]["properties"]["superseded_by"], whole);
        let still_scheduled = read["edges"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["edge_type"] == "SCHEDULED_FOR")
            .count();
        assert_eq!(still_scheduled, 0, "{epoch} keeps no item");

        let delta = call(&open, "arrival_delta", &json!({"target_id": epoch}))
            .answer
            .unwrap();
        let planned = delta["items"].as_array().unwrap();
        assert_eq!(planned.len(), items.len(), "{delta:#}");
        for item in planned {
            assert_eq!(item["outcome"], "deferred", "{item:#}");
            let due = item["now_due_at"].as_array().unwrap();
            assert!(due.contains(&json!(whole)), "{item:#}");
        }
    }
    // The one they fold into holds its own item and the five that moved.
    let delta = call(&open, "arrival_delta", &json!({"target_id": whole}))
        .answer
        .unwrap();
    assert_eq!(delta["items"].as_array().unwrap().len(), 6, "{delta:#}");
}

#[test]
fn it_is_a_writing_tool() {
    let tool = find(TOOL).unwrap();
    assert_eq!(tool.access(), Access::Writes);
    assert!(matches!(tool.handler, Handler::Writes(_)));
}
