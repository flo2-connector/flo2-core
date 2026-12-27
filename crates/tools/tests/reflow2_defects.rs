//! The defect checks against reflow2 0.105.0 (build 5 step 7): on the same designs, the open defects flo2-core finds
//! are the ones reflow2's `detect_defects` lists, field for field, for each kind brought over so far
//! (`checks::defects::ALL`).
//!
//! Each design was written through reflow2's own tools, its export edited for what reflow2's writes refuse but an
//! older store or an import holds (a broken reference, a record contradicting itself, an accepted decision with its
//! approval gone, an acknowledgement), imported into a fresh reflow2 and asked; what that reflow2 then held was
//! exported again, and is what is imported here (captured/defects.json). `detect_defects` is not one of the 76, so
//! the checks are run directly, as `loop_status` and `graph_report` run them.
//!
//! reflow2 sends a kind's repair once, at the top, and leaves it off each row whose repair is the same; it is put
//! back on each row before comparing. The repair of an orphan carries the parking sentence, which flo2-core gives as
//! the gap checks give it (the list `parks_held` of `shared/said_otherwise.json`), and a file with no purpose is told of
//! in flo2-core's words, which name its author's link (the list `a file and its author`). Two defects can share an id (a contradiction drawn both ways), and
//! reflow2 gives them in the order of its hash map, so rows are compared in the order of their id and then their
//! words.

use std::collections::BTreeSet;
use std::time::Duration;

use checks::Until;
use checks::defects::run_defects;
use checks::defects::{ALL, open};
use exchange::{ExportDocument, ImportOptions};
use graph::WriterFacts;
use serde_json::Value;
use tools::{assemble::Assembled, key_spaces, put_together};

#[path = "shared/said_otherwise.rs"]
#[allow(dead_code)]
mod said_otherwise;
use said_otherwise::said_otherwise;

const CAPTURED: &str = include_str!("captured/defects.json");

fn imported(stamp: &Value, export: &Value) -> Assembled {
    let mut doc = export.clone();
    doc["stamp"] = stamp.clone();
    let doc: ExportDocument = serde_json::from_value(doc).unwrap();
    let store = store::Store::open(
        &store::Place::Memory,
        &key_spaces(),
        store::OpenMode::MakeNew,
    )
    .unwrap();
    let open = put_together(
        &store::Place::Memory,
        store,
        Some(("5555555555555555".into(), "defects".into())),
    )
    .unwrap();
    exchange::import(
        open.design(),
        &doc,
        ImportOptions::default(),
        &tools::on_exchange::settling(),
        &mut tools::on_exchange::keeping_earlier::<tools::AsItRuns>(),
        WriterFacts::nobody("defects"),
        Duration::from_secs(10),
    )
    .unwrap();
    open
}

/// reflow2's rows of the kinds brought over, each with its kind's repair put back, as flo2-core words them. Put back
/// only on a row that offers no fix: no row of reflow2's has both, and a kind can mix rows with a repair and rows with
/// a fix (a single point of a line of reasoning, and one of the network of parts), which reflow2's one text per kind
/// cannot tell apart.
fn theirs(reply: &Value, carried: &BTreeSet<&str>) -> Vec<Value> {
    let by_kind = &reply["repair_is_a_judgement"];
    let mut rows = Vec::new();
    for row in reply["defects"].as_array().unwrap() {
        let kind = row["category"].as_str().unwrap();
        if !carried.contains(kind) {
            continue;
        }
        let mut row = row.clone();
        if row.get("repair_is_a_judgement").is_none()
            && row["suggested_fix_type"].is_null()
            && let Some(r) = by_kind.get(kind)
        {
            row["repair_is_a_judgement"] = r.clone();
        }
        if let Some(Value::String(r)) = row.get_mut("repair_is_a_judgement") {
            for (reflow2s, ours) in said_otherwise("parks_held") {
                *r = r.replace(reflow2s, ours);
            }
        }
        if let Some(Value::String(message)) = row.get_mut("message") {
            for (reflow2s, ours) in said_otherwise("a file and its author") {
                *message = message.replace(reflow2s, ours);
            }
        }
        rows.push(row);
    }
    in_order(rows)
}

fn in_order(mut rows: Vec<Value>) -> Vec<Value> {
    rows.sort_by_key(|r| (r["id"].as_str().unwrap().to_string(), r.to_string()));
    rows
}

#[test]
fn the_defect_checks_find_what_reflow2_finds() {
    let captured: Value = serde_json::from_str(CAPTURED).unwrap();
    let carried: BTreeSet<&str> = ALL.iter().map(|c| c.category().as_str()).collect();
    let mut compared = 0;
    for d in captured["designs"].as_array().unwrap() {
        let name = d["design"].as_str().unwrap();
        let open_design = imported(&captured["stamp"], &d["export"]);
        let view = open_design.design().view();
        let found = run_defects(
            &view,
            &open_design.views().of(&view),
            ALL,
            Until::none(),
            "loop_status",
        )
        .unwrap();
        assert!(
            found.not_computed.is_empty(),
            "{name}: {:?}",
            found.not_computed
        );
        let ours = in_order(
            open(&view, found.defects)
                .unwrap()
                .iter()
                .map(|x| serde_json::to_value(x).unwrap())
                .collect(),
        );
        let mut theirs = theirs(&d["detect_defects"]["reply"], &carried);
        // Two that cover the same ground, one of them a requirement marked `dropped`: nobody wants that one, so there is
        // nothing to merge (the owner's word of 2026-12-23; interface 10, section 8).
        if name == "relations" {
            let before = theirs.len();
            theirs.retain(|row| row["id"] != "heal:53412d4d38b1c19f");
            assert_eq!(before - theirs.len(), 1, "{name}: the pair is reflow2's");
            let mut held = d["export"]["nodes"].as_array().unwrap().iter();
            let one = held.find(|n| n["node_id"] == "req:w1").unwrap();
            assert_eq!(one["properties"]["status"], "dropped");
        }
        for (i, (o, t)) in ours.iter().zip(&theirs).enumerate() {
            assert_eq!(o, t, "{name}: row {i}");
        }
        assert_eq!(
            ours.len(),
            theirs.len(),
            "{name}: ours {ours:#?}\ntheirs {theirs:#?}"
        );
        compared += theirs.len();
    }
    assert!(compared >= 75, "compared only {compared} rows");
}

#[test]
fn an_acknowledged_defect_is_found_and_set_apart() {
    let captured: Value = serde_json::from_str(CAPTURED).unwrap();
    let d = captured["designs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["design"] == "acknowledged")
        .unwrap();
    let open_design = imported(&captured["stamp"], &d["export"]);
    let view = open_design.design().view();
    let found = run_defects(
        &view,
        &open_design.views().of(&view),
        ALL,
        Until::none(),
        "loop_status",
    )
    .unwrap();
    let all = found.defects.len();
    let still_open = open(&view, found.defects).unwrap().len();
    assert_eq!((all, still_open), (3, 2));
}

#[test]
fn a_run_with_no_time_left_names_every_check_as_not_computed() {
    let captured: Value = serde_json::from_str(CAPTURED).unwrap();
    let d = &captured["designs"][0];
    let open_design = imported(&captured["stamp"], &d["export"]);
    let view = open_design.design().view();
    let past = Until(Some(std::time::Instant::now()));
    let found = run_defects(
        &view,
        &open_design.views().of(&view),
        ALL,
        past,
        "loop_status",
    )
    .unwrap();
    assert!(found.defects.is_empty());
    assert_eq!(found.not_computed.len(), ALL.len());
    assert!(
        found
            .not_computed
            .iter()
            .all(|n| n.section == "defects" && n.why == "budget" && !n.started)
    );
}
