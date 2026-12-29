//! A thing is written once in a hub (interface 10, section 11, "Every write: the reply field `held_elsewhere`"): a made-up
//! hub of three designs, a mill, its dam and the whole they are parts of, on the program's own call path, its text indexes
//! and all. A need the dam holds already, written again on the hub or in the mill, is named in the reply of the write; what
//! only shares its field with it is not; and once the two are linked nothing more is said.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use callpath::Program;
use callpath::session::{Counts, WayOfRunning};
use serde_json::{Value, json};

#[path = "shared/on_a_hub.rs"]
#[allow(dead_code)]
mod on_a_hub;
use on_a_hub::{Folder, HUB, called, connection, facts};

const MILL: &str = "bbbbbbbbbbbbbbbb";
const DAM: &str = "cccccccccccccccc";

const SPILL: &str = "The dam lets a flood past without a person at the gate: water above the mark on the post runs over the \
                     spillway by itself, day and night";
const SPILL_AGAIN: &str = "A flood runs past the dam by itself over the spillway, day and night, with no person at the gate, \
                           once the water is above the mark on the post";
const OF_THE_DAM: [&str; 6] = [
    "The wall of the dam is of dressed stone from the quarry on the ridge, laid in lime",
    "The gate of the dam is opened by one person with a hand wheel",
    "The pond behind the dam is dredged each autumn before the rain",
    "Fish go up past the dam in spring by a ladder of nine steps",
    "The path over the dam carries a loaded cart",
    "The post beside the gate shows how high the water stands",
];

fn need(id: &str, name: &str, statement: &str) -> Value {
    json!({"node_type": "Requirement", "node_id": id, "properties": {"name": name, "statement": statement}})
}

/// The three designs, and one call on the hub's address.
struct Hub {
    program: Program,
    folder: Arc<Folder>,
}

impl Hub {
    fn new() -> Self {
        let program = Program::new("0.1.0").unwrap();
        let mut dam: Vec<Value> = OF_THE_DAM
            .iter()
            .enumerate()
            .map(|(n, says)| need(&format!("req:dam-{n}"), &format!("Dam {n}"), says))
            .collect();
        dam.push(need("req:flood", "A flood passes by itself", SPILL));
        let of = |id: &str, nodes: Value| json!({"graph_id": id, "nodes": nodes, "edges": []});
        let grain = need(
            "req:grain",
            "Grain stays dry",
            "The grain of the mill stays dry through the wettest autumn there has been",
        );
        let whole = need(
            "req:whole",
            "One river, one season",
            "The works on the river are finished within one dry season",
        );
        let exports = json!({"hub": of(HUB, json!([whole])), "mill": of(MILL, json!([grain])), "dam": of(DAM, json!(dam))});
        let folder = Folder::of(&program, &exports, &json!(null));
        Self { program, folder }
    }

    fn call(&self, tool: &str, sent: Value) -> Value {
        let meta = json!({"reflow2/view_graph_ids": [MILL, DAM], "reflow2/readable_graph_ids": [HUB, MILL, DAM]});
        let facts = facts(&self.folder, "gateway", &meta);
        let connection = connection(WayOfRunning::Hosted {
            gateway: Some("flo2.io".into()),
        });
        let counts = Counts::default();
        let (answer, _) = called(
            &self.program,
            &self.folder,
            tool,
            &sent,
            &connection,
            &facts,
            &counts,
        );
        let answer = answer.unwrap();
        assert_ne!(answer.is_error, Some(true), "{answer:?}");
        answer.structured_content.unwrap()
    }
}

#[test]
fn a_need_another_design_holds_is_named_on_the_hub_and_in_a_member_and_nothing_else_is() {
    let hub = Hub::new();
    let again = json!({"id": "req:spill", "name": "Floods pass without a person", "statement": SPILL_AGAIN});
    let on_the_hub = hub.call("add_requirement", again.clone());
    let field = &on_the_hub["held_elsewhere"];
    assert_eq!(field["count"], 1, "{on_the_hub}");
    let named = &field["records"][0];
    assert_eq!(
        (&named["other_design"], &named["other_id"]),
        (&json!(DAM), &json!("req:flood"))
    );
    assert_eq!(named["written"], "req:spill");
    assert_eq!(named["name"], "A flood passes by itself");

    // In the mill the same words now stand in two other designs, and the mill's own id has its mark.
    let mut in_the_mill = again;
    in_the_mill["member"] = json!(MILL);
    in_the_mill["id"] = json!("req:no-flood-at-the-mill");
    let field = hub.call("add_requirement", in_the_mill)["held_elsewhere"].clone();
    let mut designs: Vec<&str> = field["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["other_design"].as_str().unwrap())
        .collect();
    designs.sort_unstable();
    assert_eq!(designs, [HUB, DAM], "{field}");
    assert_eq!(
        field["records"][0]["written"],
        format!("{MILL}:req:no-flood-at-the-mill")
    );

    for (member, id, says) in [
        (
            HUB,
            "req:road",
            "The road to the dam is wide enough for the cart that brings the stone from the quarry",
        ),
        (
            MILL,
            "req:wheel",
            "The wheel of the mill turns with the water the gate of the dam lets through in a dry summer",
        ),
    ] {
        let sent = json!({"id": id, "name": id, "statement": says, "member": member});
        let reply = hub.call("add_requirement", sent);
        assert_eq!(reply.get("held_elsewhere"), None, "{reply}");
    }
    // The one the call came to is held by the program; of the others one at a time.
    assert_eq!(hub.folder.most_held.load(Ordering::SeqCst), 1);
}

/// A decision drawn to the one there says whoever wrote it knows, so nothing is said; and what is handed down keeps a
/// reference of its own.
#[test]
fn what_refers_to_the_record_there_is_not_asked_about() {
    let hub = Hub::new();
    let sent = json!({"id": "dec:spill", "name": "Floods pass without a person", "decision": SPILL_AGAIN,
        "related_to": [{"other_design": DAM, "other_id": "req:flood", "relation": "DUPLICATES", "evidence": "one need"}]});
    let reply = hub.call("add_decision", sent);
    assert_eq!(reply.get("held_elsewhere"), None, "{reply}");
}
