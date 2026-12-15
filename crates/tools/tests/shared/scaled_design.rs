//! A made-up design of a chosen size that holds every type the checks read, for the reads checks of build 5, step
//! 11 (`reads_of_the_checks.rs`) and for the timing of the tools at the everyday size (`crates/host/tests/
//! tool_timing.rs`, which includes this file by its path).
//!
//! It is the made-up designs reflow2's answers were captured on for the gap checks and the defect checks
//! (`captured/findings_*.json`, `captured/defects.json`), with one block more for kept versions and a reference,
//! set side by side under one project record and copied, each copy under ids of its own, until the size is reached.
//! One pass of the blocks is a little over 1,000 records; a copy's ids end `-b<block>c<copy>`.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value, json};

const CAPTURES: [&str; 5] = [
    include_str!("../captured/findings_phase_coverage.json"),
    include_str!("../captured/findings_unsatisfied_to_unit_sweep.json"),
    include_str!("../captured/findings_quantity_provenance_to_interface_pairing.json"),
    include_str!("../captured/findings_undeclared_seams_to_incomplete_published_contracts.json"),
    include_str!("../captured/defects.json"),
];

/// One made-up design: its records and its links.
type Block = (Vec<Value>, Vec<Value>);

/// The made-up designs of the captures, each a block of records and links.
fn blocks() -> (Value, Vec<Block>) {
    let mut stamp = Value::Null;
    // First, so that the smaller design holds it too.
    let mut blocks = vec![kept_versions_and_a_reference()];
    for text in CAPTURES {
        let captured: Value = serde_json::from_str(text).expect("a capture");
        stamp = captured["stamp"].clone();
        for design in captured["designs"].as_array().expect("designs") {
            let nodes = design["export"]["nodes"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            let edges = design["export"]["edges"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            if !nodes.is_empty() {
                blocks.push((nodes, edges));
            }
        }
    }
    (stamp, blocks)
}

/// One more block, for the questions the checks ask of a kind: a requirement with two earlier versions kept, each
/// pinned to an epoch, and a reference to a record of another design.
fn kept_versions_and_a_reference() -> Block {
    let nodes = vec![
        json!({"node_type": "Requirement", "node_id": "req:revised",
               "properties": {"name": "Revised twice", "statement": "The valve shuts when the tank is full."}}),
        json!({"node_type": "DesignEpoch", "node_id": "epoch:kept",
               "properties": {"name": "Where earlier versions are kept", "sequence": 1}}),
        json!({"node_type": "Snapshot", "node_id": "snap:req:revised:r1",
               "properties": {"target_id": "req:revised", "target_type": "Requirement"}}),
        json!({"node_type": "Snapshot", "node_id": "snap:req:revised:r2",
               "properties": {"target_id": "req:revised", "target_type": "Requirement"}}),
        json!({"node_type": "Resource", "node_id": "xref:the-other-design",
               "properties": {"name": "A record of another design", "resource_type": "design-node-reference",
                              "design_graph_id": "7777777777777777", "design_node_id": "req:over-there"}}),
    ];
    let edges = vec![
        json!({"edge_type": "HAS_SNAPSHOT", "from_id": "req:revised", "to_id": "snap:req:revised:r1"}),
        json!({"edge_type": "HAS_SNAPSHOT", "from_id": "req:revised", "to_id": "snap:req:revised:r2"}),
        json!({"edge_type": "AT_EPOCH", "from_id": "snap:req:revised:r1", "to_id": "epoch:kept"}),
        json!({"edge_type": "AT_EPOCH", "from_id": "snap:req:revised:r2", "to_id": "epoch:kept"}),
    ];
    (nodes, edges)
}

/// `value` with every id of the block given its copy's id, wherever a property holds one whole.
fn renamed(value: &Value, ids: &BTreeMap<String, String>) -> Value {
    match value {
        Value::String(s) => Value::String(ids.get(s).cloned().unwrap_or_else(|| s.clone())),
        Value::Array(items) => Value::Array(items.iter().map(|v| renamed(v, ids)).collect()),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(k, v)| (k.clone(), renamed(v, ids)))
                .collect::<Map<String, Value>>(),
        ),
        other => other.clone(),
    }
}

/// A design of at least `size` records: the blocks in turn, copy after copy, each under ids of its own, with one
/// project record for them all (a design holds one).
pub fn document(size: usize) -> (Value, Value, usize) {
    let (stamp, blocks) = blocks();
    let mut nodes: Vec<Value> = Vec::new();
    let mut edges: Vec<Value> = Vec::new();
    let mut links_seen: BTreeSet<(String, String, String)> = BTreeSet::new();
    let mut project: Option<String> = None;
    let mut copy = 0;
    'filling: loop {
        for (b, (block_nodes, block_edges)) in blocks.iter().enumerate() {
            if nodes.len() >= size {
                break 'filling;
            }
            let mut ids = BTreeMap::new();
            for node in block_nodes {
                let id = node["node_id"].as_str().expect("an id").to_string();
                let new = if node["node_type"] == "Project" {
                    project
                        .get_or_insert_with(|| format!("{id}-b{b}c{copy}"))
                        .clone()
                } else {
                    format!("{id}-b{b}c{copy}")
                };
                ids.insert(id, new);
            }
            for node in block_nodes {
                let id = &ids[node["node_id"].as_str().expect("an id")];
                if node["node_type"] == "Project" && nodes.iter().any(|n| n["node_id"] == **id) {
                    continue;
                }
                let mut copied = node.clone();
                copied["node_id"] = json!(id);
                copied["properties"] = renamed(&node["properties"], &ids);
                nodes.push(copied);
            }
            for edge in block_edges {
                let from = edge["from_id"].as_str().expect("a from end");
                let to = edge["to_id"].as_str().expect("a to end");
                let from = ids.get(from).cloned().unwrap_or_else(|| from.to_string());
                let to = ids.get(to).cloned().unwrap_or_else(|| to.to_string());
                let ty = edge["edge_type"].as_str().expect("a link type").to_string();
                if !links_seen.insert((ty, from.clone(), to.clone())) {
                    continue;
                }
                let mut copied = edge.clone();
                copied["from_id"] = json!(from);
                copied["to_id"] = json!(to);
                if let Some(p) = edge.get("properties") {
                    copied["properties"] = renamed(p, &ids);
                }
                edges.push(copied);
            }
        }
        copy += 1;
    }
    let count = nodes.len();
    (
        stamp,
        json!({"graph_id": "6666666666666666", "nodes": nodes, "edges": edges}),
        count,
    )
}

/// The links a design of the everyday size has for each record: reflow2's own design held 9,498 records and 83,086
/// links on 2026-12-15, and about two thirds of the links were a release's to what it ships.
#[allow(dead_code)] // each test that includes this file uses its own part of it
pub const EVERYDAY_LINKS_PER_RECORD: f64 = 8.75;

/// [`document`], linked as much as a design of the everyday size is (build 5, step 11): 120 releases added, each
/// shipping its share of the design's files and parts, until the links are [`EVERYDAY_LINKS_PER_RECORD`] times the
/// records. Answers the stamp, the document, and its counts of records and links.
///
/// What a tool costs depends on the links as much as on the records: the centrality measure's cost is records
/// times links, and the first made-up design of 9,500 records held a tenth of the everyday links, so the measure
/// took 0.2 s on it and 9 s on the real design.
#[allow(dead_code)]
pub fn document_linked_as_the_everyday(size: usize) -> (Value, Value, usize, usize) {
    const RELEASES: usize = 120;
    let (stamp, mut doc, _) = document(size);
    let shipped: Vec<String> = doc["nodes"]
        .as_array()
        .expect("records")
        .iter()
        .filter(|n| n["node_type"] == "Artifact" || n["node_type"] == "Component")
        .map(|n| n["node_id"].as_str().expect("an id").to_string())
        .collect();
    let records = doc["nodes"].as_array().expect("records").len() + RELEASES;
    let links = doc["edges"].as_array().expect("links").len();
    let wanted = (records as f64 * EVERYDAY_LINKS_PER_RECORD) as usize;
    let each = (wanted.saturating_sub(links) / RELEASES).min(shipped.len());
    let nodes = doc["nodes"].as_array_mut().expect("records");
    for r in 0..RELEASES {
        nodes.push(json!({"node_id": format!("release:made-up-{r:03}"), "node_type": "Release",
            "properties": {"name": format!("Made-up release {r}"), "status": "deployed", "version": format!("0.{r}.0")}}));
    }
    let edges = doc["edges"].as_array_mut().expect("links");
    for r in 0..RELEASES {
        // Each release ships a run of the files and parts that starts a little further on than the last one's.
        let start = r * shipped.len() / RELEASES;
        for j in 0..each {
            edges.push(
                json!({"edge_type": "INCLUDES", "from_id": format!("release:made-up-{r:03}"),
                "to_id": shipped[(start + j) % shipped.len()], "properties": {}}),
            );
        }
    }
    let links = edges.len();
    (stamp, doc, records, links)
}
