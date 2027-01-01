//! `export_graph` with `format` `sysml` (interface 20; interface 10, section 11), through the program's own stages and over
//! the real modules: a greenhouse. What becomes what is held by the module's own tests.
#![cfg(feature = "sysml")]

use serde_json::json;

#[path = "shared/a_greenhouse.rs"]
mod a_greenhouse;
use a_greenhouse::Session;

#[test]
fn a_design_written_with_the_tools_goes_out_as_sysml() {
    let made = Session::greenhouse();
    made.ok(
        "create_node",
        json!({"node_type": "Contributor", "id": "who:rosa", "props": {"name": "Rosa Glass", "kind": "person"}}),
    );
    made.ok(
        "add_component",
        json!({"id": "cmp:pipe", "name": "Pipe under the beds", "description": "Carries the warm water."}),
    );
    made.ok(
        "draw_edges",
        json!({"edges": [{"tool": "allocate", "arguments": {"capability_id": "cap:heat", "component_id": "cmp:pipe"}}]}),
    );
    made.ok(
        "add_requirement",
        json!({"id": "req:dry", "name": "Dry", "statement": "No pool stands on the floor.", "status": "dropped",
            "approver": "who:rosa"}),
    );
    let before = made.ok("export_graph", json!({}))["content_hash"].clone();
    assert!(before.is_string(), "{before}");
    let reply = made.ok("export_graph", json!({"format": "sysml"}));
    let text = reply["sysml"].as_str().expect("a text");
    for line in [
        "package 'the greenhouse' {",
        "requirement <'req:warm'> 'Warm in winter' {",
        "allocate 'Functions'::'cap:heat' to 'Structure'::'cmp:pipe';",
    ] {
        assert!(text.contains(line), "{line}\n{text}");
    }
    assert!(
        !text.contains("Rosa") && !text.contains("req:dry"),
        "{text}"
    );
    let records = &reply["report"]["records"];
    assert_eq!(
        (&records["held"], &records["written"]),
        (&json!(5), &json!(3)),
        "{records}"
    );
    let after = made.ok("export_graph", json!({}))["content_hash"].clone();
    assert_eq!(after, before, "nothing was written into the design");
}
