//! A part is put inside another part by the words the tools give for it (interface 10, section 8; found on 2026-12-27,
//! when a chat that did what `add_component` says was refused, and left four parts beside the assembly they belong in).
//!
//! What `contain_component` does to the parents a part had is held in `kinds::typed_links::spine`. Here each word a chat
//! is given is followed as it stands: the part's own tool, the item's words, the refusal and the search over the tools.

use std::time::Duration;

use serde_json::{Value, json};
use tools::assemble::{Assembled, key_spaces, put_together};

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;

#[path = "shared/captures.rs"]
#[allow(dead_code)]
mod captures;

fn put(open: &Assembled, record_type: &str, id: &str, purpose: &str) {
    let field = if record_type == "Component" {
        "purpose"
    } else {
        "description"
    };
    let mut batch = open
        .design()
        .batch(
            Duration::from_secs(10),
            graph::WriterFacts::nobody("a test"),
        )
        .unwrap();
    batch
        .put_record(
            record_type,
            id,
            graph::props! {"name" => id, field => purpose},
            graph::Expect::New,
        )
        .unwrap();
    batch.commit().unwrap();
}

/// A greenhouse whose roof is an assembly, with a vent that stands under the whole design and not yet in the roof.
fn greenhouse() -> Assembled {
    let store = store::Store::open(
        &store::Place::Memory,
        &key_spaces(),
        store::OpenMode::MakeNew,
    )
    .unwrap();
    let open = put_together(
        &store::Place::Memory,
        store,
        Some(("0123456789abcdef".into(), "a part inside a part".into())),
    )
    .unwrap();
    put(
        &open,
        "Project",
        "proj:greenhouse",
        "A greenhouse for a school.",
    );
    put(&open, "Component", "cmp:roof", "Keeps the rain out.");
    put(&open, "Component", "cmp:vent", "Lets the heat out.");
    put(&open, "Capability", "cap:air", "The air is changed.");
    let reply = draw(
        &open,
        "contains",
        json!({"project_id": "proj:greenhouse", "child_id": "cmp:vent"}),
    );
    assert_eq!(reply["applied"], true, "{reply}");
    open
}

fn ask(open: &Assembled, tool: &str, args: Value) -> Value {
    replay::call(open, tool, &args)
        .answer
        .unwrap_or_else(|words| panic!("{tool} {args}: {words}"))
}

fn draw(open: &Assembled, tool: &str, arguments: Value) -> Value {
    ask(
        open,
        "draw_edges",
        json!({"edges": [{"tool": tool, "arguments": arguments}]}),
    )
}

/// Who holds the vent, by id.
fn holders(open: &Assembled) -> Vec<String> {
    let reply = ask(
        open,
        "get_node",
        json!({"id": "cmp:vent", "include_edges": {"direction": "in", "edge_types": ["CONTAINS"]}}),
    );
    reply["edges"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["from_id"].as_str().unwrap().to_string())
        .collect()
}

/// Each name a chat may send does the same, and leaves the part in one place: the roof, and no longer the whole too.
#[test]
fn a_part_is_put_inside_a_part_by_either_name() {
    for (tool, arguments) in [
        (
            "contain_component",
            json!({"parent_id": "cmp:roof", "child_id": "cmp:vent"}),
        ),
        (
            "contains",
            json!({"project_id": "cmp:roof", "child_id": "cmp:vent"}),
        ),
        (
            "contains",
            json!({"from_id": "cmp:roof", "to_id": "cmp:vent", "to_type": "Component"}),
        ),
    ] {
        let open = greenhouse();
        let reply = draw(&open, tool, arguments);
        assert_eq!(reply["applied"], true, "{tool}: {reply}");
        assert_eq!(holders(&open), ["cmp:roof"], "{tool}");
        let said = reply.to_string();
        assert!(
            said.contains("proj:greenhouse") && said.contains("detached"),
            "{tool} says which holder it took the part from: {said}"
        );
    }
}

/// What the part's own tool says to send is an item that puts a part inside a part.
#[test]
fn the_parts_own_tool_names_the_item_that_nests() {
    let entry = &tools::served::find("add_component").unwrap().entry;
    let words = &entry.description;
    assert!(
        words.contains("then nest it with a `contain_component` item of `draw_edges`"),
        "{words}"
    );
    let item = json!(
        tools::served::find("draw_edges")
            .unwrap()
            .entry
            .input_schema
    );
    let words = item["$defs"]["DrawEdgeItem"]["properties"]["tool"]["description"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(
        words.contains("`contain_component` puts a part inside a part"),
        "{words}"
    );
}

/// A part does not hold what is not a part through `contains`: the refusal says what to send, and nothing is written.
/// A holder that is not there is refused as before.
#[test]
fn a_part_holding_something_else_is_refused_in_words_that_say_what_to_send() {
    let open = greenhouse();
    let reply = draw(
        &open,
        "contains",
        json!({"project_id": "cmp:roof", "child_id": "cap:air"}),
    );
    assert_eq!(reply["applied"], false, "{reply}");
    let said = reply["failures"][0]["error"].as_str().unwrap();
    assert!(!said.contains("Node not found"), "{said}");
    for word in [
        "'cmp:roof' is a Component",
        "Capability",
        "`allocate`",
        "`create_edges`",
    ] {
        assert!(said.contains(word), "{word}: {said}");
    }

    let reply = draw(
        &open,
        "contains",
        json!({"project_id": "cmp:none", "child_id": "cmp:vent"}),
    );
    let said = reply["failures"][0]["error"].as_str().unwrap();
    assert!(
        said.starts_with("Node not found: Project cmp:none."),
        "{said}"
    );
    assert_eq!(holders(&open), ["proj:greenhouse"]);
}

/// Who asks the tools how it is done is told the items that draw it, not that no typed tool does.
#[test]
fn a_search_over_the_tools_names_the_items_that_draw_the_link() {
    let open = greenhouse();
    let reply = ask(
        &open,
        "find_tools",
        json!({"query": "parent component child component hierarchy contains"}),
    );
    let hit = reply["relations"]
        .as_array()
        .unwrap_or_else(|| panic!("{reply}"))
        .iter()
        .find(|r| r["relation"] == "CONTAINS")
        .expect("CONTAINS is returned")
        .clone();
    assert_eq!(
        hit["draw_with"]["how"],
        "a `draw_edges` item `contain_component`, `contains` or `move_component`, or create_edge with edge_type \"CONTAINS\"",
        "{hit}"
    );
}
