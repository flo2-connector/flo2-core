//! What the reading of a line of reasoning costs a design that holds none: no step, no statement, no contradiction
//! (interface 10; detailed design 7, section 3, "How a line of reasoning reads"). Each tool that says something of the
//! reasoning is asked here, with its reads counted, and each is held to what it read before the reasoning was read at all,
//! measured on the same design on 2026-12-24, and to the few asks that find there is none.
//!
//! What such a design answers is held by every other comparison with reflow2: their captured replies did not move.

use std::collections::BTreeMap;

use serde_json::{Value, json};

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{call, imported};

#[path = "shared/scaled_design.rs"]
#[allow(dead_code)]
mod scaled_design;
use scaled_design::document;

/// The design of the reads checks at about 1,000 records, with every step, statement and contradiction taken out.
fn without_reasoning() -> (Value, Value) {
    let (stamp, mut doc, _) = document(1_000);
    let nodes = doc["nodes"].as_array_mut().unwrap();
    nodes.retain(|n| {
        n["node_type"] != "Inference" && n["properties"].get("statement_kind").is_none()
    });
    let left: Vec<Value> = nodes.iter().map(|n| n["node_id"].clone()).collect();
    let left: std::collections::BTreeSet<&str> = left.iter().filter_map(Value::as_str).collect();
    let edges = doc["edges"].as_array_mut().unwrap();
    edges.retain(|e| {
        e["edge_type"] != "CONTRADICTS"
            && ["from_id", "to_id"]
                .iter()
                .all(|end| left.contains(e[end].as_str().unwrap()))
    });
    doc.as_object_mut().unwrap().remove("content_hash");
    (stamp, doc)
}

/// Each call, how often it is made, what all of them read before the reasoning was read, and what they read now. A report
/// asks once whether there is a step, a contradiction or a statement, for each part that reads them. `get_node` asks the
/// count of the steps, which is kept, and of a requirement what governs it, which gives its reason to exist; it no longer
/// asks for the links that told whether to say its note, nor does a scan. A walk asks of what it sets out from the few links
/// a loss could be carried over. A write asks once whether the design holds a contradiction.
/// `loop_status` asks for the designs this one pins, which has nothing to do with reasoning: once for how each stands to it,
/// and since 2026-12-28 twice more, on both sides of the table, for which part here each is and for what may belong to one.
/// Since 2026-12-28 three reports read each function's status and what it shows itself, to ask of one marked `planned`: 10 more
/// stored items for `closure_report`, 286 for `graph_report` and 536 for `loop_status`, on both sides of the table. And `loop_status` asks once for the findings
/// whose cause nobody has looked for, 1 more. What is open now, since the same day, is 395 more of `loop_status`, on both
/// sides too: the steps of the current increment, and when each open one last moved. Since 2026-12-30 `detect_gaps` and
/// `loop_status` read which functions each part is given, to ask of one box given many: 354 more of each, on both sides. And a walk
/// reads what each record it starts from REALIZES, to hand on the part the change belongs to: 3 more of each, on both sides.
/// And the gap list and the loop read what carries each function out and which parts that sits in: 506 more, on both sides.
/// Since 2026-12-31 `closure_report` says how each budget stands: 300 more, on both sides. And
/// `loop_status` asks once for the decisions, to name a number with no origin: 1 more, on both sides. The same day both it and
/// `graph_report` came to read what each check shows and which functions and files it is about: 680 more of each, on both sides;
/// and `loop_status` what the accepted requirements do not say and what rests on a belief that ended: 223 more, on both sides.
/// And the ids a record's text names are read, on both sides: 1,974 more of `loop_status`, which reads every text, and about
/// 115 more for each record read with its links, for up to 50 records the text index finds close to its id.
/// And with a record type more, the risk, a report that counts or asks each type asks once more of each time it does: 1 more of
/// `graph_report` and of a walk, and 5 of `loop_status`, which also asks once whether there is a risk; on both sides.
/// And `graph_report` and `loop_status` ask the run of the gap checks once more which of them looked, which the commit keeps: 1
/// more of each, on both sides. And `loop_status`, which reads first what stands behind each requirement, reads whether that is
/// a part: 21 more, on both sides.
const READS: &[(&str, usize, u64, u64)] = &[
    ("add_constraint", 1, 4, 5),
    ("add_decision", 1, 8, 9),
    ("add_requirement", 1, 4, 5),
    ("closure_report", 1, 3_472, 3_473),
    ("create_edge", 1, 1, 2),
    ("create_edges", 1, 3, 4),
    ("detect_gaps", 1, 1_592, 1_592),
    ("draw_edges", 1, 4, 5),
    ("get_node", 984, 5_557, 6_897),
    ("get_node with its links", 984, 121_478, 122_786),
    ("graph_report", 1, 8_383, 8_384),
    ("loop_status", 1, 33_703, 33_713),
    ("propagate_from", 155, 18_804, 20_214),
    ("review_relations", 1, 5, 6),
    ("scan_nodes", 3, 1_047, 762),
];

#[test]
fn a_design_that_holds_no_reasoning_is_asked_only_whether_it_does() {
    let (stamp, doc) = without_reasoning();
    let open = imported(&stamp, &doc);
    let of = |kind: &str| -> Vec<Value> {
        let nodes = doc["nodes"].as_array().unwrap().iter();
        nodes
            .filter(|n| kind.is_empty() || n["node_type"] == kind)
            .map(|n| n["node_id"].clone())
            .collect()
    };
    let needs = of("Requirement");
    let mut calls: Vec<(&str, Value)> = Vec::new();
    for id in of("") {
        calls.push(("get_node", json!({"id": id})));
        calls.push((
            "get_node with its links",
            json!({"id": id, "include_edges": {"limit": 500}}),
        ));
    }
    for kind in ["Requirement", "Decision", "Verification"] {
        calls.push(("scan_nodes", json!({"node_type": kind, "limit": 200})));
    }
    for id in &needs {
        calls.push(("propagate_from", json!({"seed_ids": [id]})));
    }
    for tool in [
        "loop_status",
        "detect_gaps",
        "graph_report",
        "closure_report",
    ] {
        calls.push((tool, json!({})));
    }
    let related = |to: &Value| json!([{"relation": "DEPENDS_ON", "other_id": to, "evidence": "they go together"}]);
    calls.extend([
        ("add_requirement", json!({"id": "req:new", "name": "new", "statement": "A new need stands."})),
        ("add_constraint", json!({"id": "con:new", "name": "new", "statement": "It keeps under a limit."})),
        ("add_decision", json!({"id": "dec:new", "name": "An idea", "decision": "Do it.", "kind": "choice",
                                "related_to": related(&needs[0])})),
        ("review_relations", json!({"node_id": "req:new", "links": related(&needs[1])})),
        ("create_edge", json!({"edge_type": "DEPENDS_ON", "from_type": "Requirement", "from_id": "req:new",
                               "to_type": "Requirement", "to_id": needs[2],
                               "props": {"evidence": "they go together"}})),
        ("create_edges", json!({"edges": [{"edge_type": "DEPENDS_ON", "from_id": "req:new",
                                           "to_id": needs[3], "props": {"evidence": "they go together"}}]})),
        ("draw_edges", json!({"edges": [{"tool": "depends_on",
                                         "arguments": {"from_id": "req:new", "to_id": needs[4]}}]})),
    ]);
    let mut read: BTreeMap<&str, (usize, u64)> = BTreeMap::new();
    for (name, args) in calls {
        let tool = name.split(' ').next().unwrap();
        let called = call(&open, tool, &args);
        called
            .answer
            .unwrap_or_else(|w| panic!("{name} {args}: {w}"));
        let row = read.entry(name).or_default();
        *row = (row.0 + 1, row.1 + called.reads);
    }
    for (name, (asked, reads)) in &read {
        println!("    (\"{name}\", {asked}, _, {reads}),");
    }
    let held: BTreeMap<&str, (usize, u64)> = READS
        .iter()
        .map(|(name, asked, _, now)| (*name, (*asked, *now)))
        .collect();
    assert_eq!(read, held);
    // What is asked to find that there is no reasoning is a few asks a call, and none that grows with the design.
    for (name, asked, before, now) in READS {
        assert!(*now <= before + 10 * *asked as u64, "{name}");
    }
}
