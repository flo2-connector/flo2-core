//! What `one_box`, `works_within` and `work_elsewhere` tell an agent to call does what they say, step by step on a design in
//! memory (interface 10, section 11). `names_only_served.rs` holds that every name in them is there to be called; it cannot
//! tell a call that takes a part inside a part from one that takes a part into a project, and the first words named the
//! second (2026-12-30).

use serde_json::{Value, json};
use tools::{assemble::Assembled, key_spaces, put_together};

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;

fn ask(open: &Assembled, tool: &str, args: Value) -> Value {
    let answer = replay::call(open, tool, &args).answer;
    answer.unwrap_or_else(|words| panic!("{tool} {args}: {words}"))
}

/// `draw_edges` with these items, every one drawn.
fn draw(open: &Assembled, items: &[(&str, Value)]) {
    let edges: Vec<Value> = items
        .iter()
        .map(|(tool, arguments)| json!({"tool": tool, "arguments": arguments}))
        .collect();
    let reply = ask(open, "draw_edges", json!({"edges": edges}));
    assert_eq!(reply["applied"], true, "{reply}");
}

/// That the words of a field name each of these.
fn says(field: &Value, names: &[&str]) {
    let how = field["how"].as_str().unwrap_or_default();
    for name in names {
        assert!(how.contains(&format!("`{name}`")), "{name}: {how}");
    }
}

/// A bicycle trailer: one part given eleven functions.
fn trailer() -> Assembled {
    let store = store::Store::open(
        &store::Place::Memory,
        &key_spaces(),
        store::OpenMode::MakeNew,
    )
    .unwrap();
    let open = put_together(
        &store::Place::Memory,
        store,
        Some(("0123456789abcdef".into(), "a trailer".into())),
    )
    .unwrap();
    part(&open, "cmp:trailer", "The trailer");
    for i in 0..11 {
        let name = format!("Does its job number {i}");
        ask(
            &open,
            "create_node",
            json!({"node_type": "Capability", "id": format!("cap:{i}"), "props": {"name": name, "description": name}}),
        );
        let given = json!({"capability_id": format!("cap:{i}"), "component_id": "cmp:trailer"});
        draw(&open, &[("allocate", given)]);
    }
    open
}

fn part(open: &Assembled, id: &str, name: &str) {
    ask(
        open,
        "create_node",
        json!({"node_type": "Component", "id": id, "props": {"name": name, "purpose": name}}),
    );
}

#[test]
fn a_split_a_drift_and_an_answer_are_made_as_the_replies_say() {
    let open = trailer();
    let asked = ask(&open, "detect_gaps", json!({}));
    says(
        &asked["one_box"],
        &[
            "add_component",
            "draw_edges",
            "contain_component",
            "allocate",
            "delete_edge",
            "add_interface",
        ],
    );
    part(&open, "cmp:hitch", "The hitch");
    part(&open, "cmp:frame", "The frame");
    let above = json!({"id": "cmp:trailer", "level": "subsystem"});
    ask(&open, "add_component", above);
    draw(
        &open,
        &[
            (
                "contain_component",
                json!({"from_id": "cmp:trailer", "to_id": "cmp:hitch"}),
            ),
            (
                "contain_component",
                json!({"from_id": "cmp:trailer", "to_id": "cmp:frame"}),
            ),
        ],
    );
    for i in 0..11 {
        let to = if i < 5 { "cmp:hitch" } else { "cmp:frame" };
        draw(
            &open,
            &[(
                "allocate",
                json!({"capability_id": format!("cap:{i}"), "component_id": to}),
            )],
        );
        let left = json!({"edge_type": "ALLOCATED_TO", "from_id": format!("cap:{i}"), "to_id": "cmp:trailer"});
        ask(&open, "delete_edge", left);
    }
    let asked = ask(&open, "detect_gaps", json!({}));
    assert!(asked.get("one_box").is_none(), "{asked}");
    let levels = &asked["by_source"]["level_mismatch"];
    assert!(levels.is_null(), "the split owes nothing: {asked}");

    // Before work on a function, its part alone is handed over.
    let reached = ask(&open, "propagate_from", json!({"seed_ids": ["cap:0"]}));
    let parts = reached["works_within"]["parts"].as_array().unwrap();
    assert_eq!(parts.len(), 1, "{reached}");
    assert_eq!(parts[0]["node_id"], "cmp:hitch");

    // A drawing that carries it out and sits in the frame is asked about, and each answer the reply names settles it.
    let drawing = json!({"node_type": "Artifact", "id": "art:weld", "props": {"name": "The weld", "location": "weld.dxf"}});
    ask(&open, "create_node", drawing);
    for to in ["cap:0", "cmp:frame"] {
        let made = json!({"artifact_id": "art:weld", "target_id": to, "completeness": "partial"});
        draw(&open, &[("realizes", made)]);
    }
    let asked = ask(&open, "loop_status", json!({}));
    let field = &asked["work_elsewhere"];
    says(field, &["draw_edges", "allocate", "acknowledge_gaps"]);
    let there = &field["functions"][0]["elsewhere"][0];
    assert_eq!(there["node_id"], "cmp:frame", "{asked}");
    let given = json!({"capability_id": "cap:0", "component_id": "cmp:frame"});
    draw(&open, &[("allocate", given)]);
    let status = ask(&open, "loop_status", json!({}));
    assert!(status.get("work_elsewhere").is_none(), "{status}");
    let back = json!({"edge_type": "ALLOCATED_TO", "from_id": "cap:0", "to_id": "cmp:frame"});
    ask(&open, "delete_edge", back);
    let person = json!({"node_type": "Contributor", "id": "who:a", "props": {"name": "Whoever was asked", "kind": "person"}});
    ask(&open, "create_node", person);
    let answer = json!({"gap_id": there["answer_under"], "affected_ids": ["cap:0", "cmp:frame"],
        "approver": "who:a", "reason": "The weld holds the pin."});
    ask(&open, "acknowledge_gaps", json!({"gaps": [answer]}));
    let status = ask(&open, "loop_status", json!({}));
    assert!(status.get("work_elsewhere").is_none(), "{status}");
}
