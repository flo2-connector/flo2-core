//! The done test of the increment "In a hub a thing is written once, in the design it is about, and each design says how far
//! behind its source it is": on a made-up hub of three designs, a repeated need, a need that belongs lower and a design behind
//! its source are each named, and nothing else is. The hub is the works on a river; the mill and the dam are parts of it, each
//! told in a design of its own. Everything runs on the program's own call path.

use std::sync::Arc;

use callpath::Program;
use callpath::session::{Counts, WayOfRunning};
use serde_json::{Value, json};

#[path = "shared/on_a_hub.rs"]
#[allow(dead_code)]
mod on_a_hub;
use on_a_hub::{Folder, HUB, called, connection, facts};

const MILL: &str = "bbbbbbbbbbbbbbbb";
const DAM: &str = "cccccccccccccccc";

fn node(node_type: &str, id: &str, properties: Value) -> Value {
    json!({"node_type": node_type, "node_id": id, "properties": properties})
}

fn need(id: &str, name: &str, statement: &str) -> Value {
    node(
        "Requirement",
        id,
        json!({"name": name, "statement": statement, "status": "accepted"}),
    )
}

fn part(id: &str, name: &str, of: &str) -> Value {
    node(
        "Resource",
        id,
        json!({"name": name, "provider": "beside it", "version": "v1", "resource_type": "design-dependency",
               "member_relation": "part_of", "dependency_graph_id": of}),
    )
}

/// Who the gateway names on each call.
fn the_miller() -> Value {
    node(
        "Contributor",
        "who:miller",
        json!({"name": "The miller", "kind": "person"}),
    )
}

fn link(edge_type: &str, from: (&str, &str), to: (&str, &str)) -> Value {
    json!({"edge_type": edge_type, "from_type": from.0, "from_id": from.1, "to_type": to.0, "to_id": to.1, "properties": {}})
}

/// The hub: two parts told in designs of their own, tied to them, a need of the whole, one the wall of the dam delivers alone,
/// and one that names the dam alone.
fn the_hub() -> Value {
    json!({"graph_id": HUB, "nodes": [
        the_miller(),
        node("Component", "cmp:grinding", json!({"name": "Grinding", "purpose": "Grinds."})),
        node("Component", "cmp:wall", json!({"name": "Holding water", "purpose": "Holds water."})),
        part("dep:mill", "the mill", MILL),
        part("dep:dam", "the dam", DAM),
        need("req:season", "One dry season", "The works on the river are finished within one dry season"),
        need("req:both", "The dam feeds the mill", "The dam lets the mill have its water from spring to autumn"),
        need("req:held", "Summer water", "Enough water is held back in spring to last the summer"),
        need("req:fish", "Fish go up past the dam", "Fish go up in spring by a ladder of nine steps"),
        node("Capability", "cap:hold", json!({"name": "Hold water back", "description": "Keeps the spring water for the summer."})),
    ], "edges": [
        link("CONTAINS", ("Component", "cmp:grinding"), ("Resource", "dep:mill")),
        link("CONTAINS", ("Component", "cmp:wall"), ("Resource", "dep:dam")),
        link("SATISFIES", ("Capability", "cap:hold"), ("Requirement", "req:held")),
        link("ALLOCATED_TO", ("Capability", "cap:hold"), ("Component", "cmp:wall")),
    ]})
}

/// The dam: what it must do, and the three sheets it is drawn on, one of them of nothing the design holds.
fn the_dam() -> Value {
    json!({"graph_id": DAM, "nodes": [
        the_miller(),
        need("req:flood", "A flood passes by itself",
             "Water above the mark on the post runs over the spillway by itself, day and night, with nobody at the gate"),
        need("req:cart", "The path carries a cart", "The path over the wall carries a loaded cart"),
        need("req:dredged", "The pond is dredged", "The pond is dredged each autumn before the rain"),
        need("req:lime", "Dressed stone", "The wall is of dressed stone from the quarry on the ridge, laid in lime"),
        node("Component", "cmp:spillway", json!({"name": "The spillway", "purpose": "Lets a flood by."})),
        node("Component", "cmp:wall", json!({"name": "The wall", "purpose": "Holds the river."})),
        node("Artifact", "art:spillway", json!({"name": "Spillway", "artifact_type": "drawing", "location": "sheets/spillway"})),
        node("Artifact", "art:wall", json!({"name": "Wall", "artifact_type": "drawing", "location": "sheets/wall"})),
        node("Resource", "source:the-drawings",
             json!({"name": "The drawings", "resource_type": "described-source", "version": "issue 3"})),
    ], "edges": [
        link("REALIZES", ("Artifact", "art:spillway"), ("Component", "cmp:spillway")),
        link("REALIZES", ("Artifact", "art:wall"), ("Component", "cmp:wall")),
    ]})
}

fn the_mill() -> Value {
    json!({"graph_id": MILL, "nodes": [
        the_miller(),
        need("req:grain", "Grain stays dry", "The grain stays dry through the wettest autumn there has been"),
        node("Resource", "source:the-millwrights-book",
             json!({"name": "The millwright's book", "resource_type": "described-source", "version": "1784"})),
    ], "edges": []})
}

struct Hub {
    program: Program,
    folder: Arc<Folder>,
}

impl Hub {
    fn new() -> Self {
        let program = Program::new("0.1.0").unwrap();
        let exports = json!({"hub": the_hub(), "mill": the_mill(), "dam": the_dam()});
        let folder = Folder::of(&program, &exports, &json!(null));
        Self { program, folder }
    }

    fn call(&self, tool: &str, sent: Value) -> Value {
        let meta = json!({"reflow2/view_graph_ids": [MILL, DAM], "reflow2/readable_graph_ids": [HUB, MILL, DAM],
                          "reflow2/writes_for": "who:miller"});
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

    /// What `loop_status` of a design names as what may belong lower, by id.
    fn may_belong_lower(&self, member: &str) -> Vec<(String, String)> {
        let reply = self.call("loop_status", json!({"member": member}));
        let rows = reply["stands_to_others"]["may_belong_lower"]
            .as_array()
            .cloned();
        let text = |row: &Value, of: &str| row[of].as_str().unwrap().to_string();
        rows.unwrap_or_default()
            .iter()
            .map(|row| (text(row, "node_id"), text(row, "design")))
            .collect()
    }
}

fn pairs(of: &[(&str, &str)]) -> Vec<(String, String)> {
    of.iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
}

#[test]
fn a_repeated_need_is_named_where_it_is_written_and_no_other_write_says_anything() {
    let hub = Hub::new();
    let flood = "Water above the mark on the post runs over the spillway by itself, day and night, and nobody is at the gate";
    let again = json!({"id": "req:spill", "name": "Floods run off alone", "statement": flood});
    let reply = hub.call("add_requirement", again);
    assert_eq!(reply["held_elsewhere"]["count"], 1, "{reply}");
    let named = &reply["held_elsewhere"]["records"][0];
    assert_eq!(
        (&named["other_design"], &named["other_id"]),
        (&json!(DAM), &json!("req:flood"))
    );

    for (member, id, says) in [
        (
            HUB,
            "req:road",
            "A road wide enough for two carts runs along the river",
        ),
        (
            MILL,
            "req:sacks",
            "Forty sacks of flour are carried down in a day",
        ),
        (DAM, "req:rail", "A rail runs along both sides of the path"),
    ] {
        let reply = hub.call(
            "add_requirement",
            json!({"id": id, "name": id, "statement": says, "member": member}),
        );
        for field in ["held_elsewhere", "may_belong_lower"] {
            assert_eq!(reply.get(field), None, "{field} in {reply}");
        }
    }
}

#[test]
fn a_need_that_belongs_lower_is_named_with_its_design_until_a_person_says_it_stays() {
    let hub = Hub::new();
    let lower = [("req:fish", DAM), ("req:held", DAM)];
    assert_eq!(hub.may_belong_lower(HUB), pairs(&lower));
    for member in [MILL, DAM] {
        assert_eq!(
            hub.may_belong_lower(member),
            [],
            "{member} has no design below it"
        );
    }
    let reply = hub.call("loop_status", json!({"member": HUB}));
    let row = &reply["stands_to_others"]["may_belong_lower"][1];
    assert!(
        row["why"]
            .as_str()
            .unwrap()
            .contains("is allocated to the part"),
        "{row}"
    );
    let stays = json!({"gap_id": row["answer_under"], "affected_ids": ["req:held"], "approver": "who:miller",
                       "reason": "The mill rests on it too."});
    let answered = hub.call("acknowledge_gaps", json!({"gaps": [stays]}));
    assert_eq!(
        answered["recorded_answers"][0]["belongs_here"], true,
        "{answered}"
    );
    assert_eq!(hub.may_belong_lower(HUB), pairs(&lower[..1]));

    // A new decision or finding about the dam alone says so where it is written; one about both does not.
    let sent = |id: &str, name: &str, says: &str| json!({"id": id, "name": name, "decision": says});
    let of_the_dam = hub.call(
        "add_decision",
        sent(
            "dec:stone",
            "The dam is of stone",
            "Not of oak, which rots at the water line.",
        ),
    );
    let field = &of_the_dam["may_belong_lower"];
    assert_eq!(
        (&field["count"], &field["records"][0]["design"]),
        (&json!(1), &json!(DAM)),
        "{of_the_dam}"
    );
    let of_both = hub.call(
        "add_decision",
        sent(
            "dec:first",
            "The dam comes first",
            "The mill is begun once water stands.",
        ),
    );
    assert_eq!(of_both.get("may_belong_lower"), None, "{of_both}");
}

#[test]
fn a_design_behind_its_source_is_named_with_what_changed_behind_it_and_one_that_is_not_is_not() {
    let hub = Hub::new();
    let ask = |member: &str, source: Value| {
        hub.call(
            "reconcile_artifacts",
            json!({"member": member, "source": source}),
        )["source"]
            .clone()
    };
    let mill = ask(MILL, json!({"version": "1784"}));
    assert_eq!(
        (&mill["is_behind"], &mill["describes"]),
        (&json!(false), &json!("1784")),
        "{mill}"
    );
    let never_said = ask(HUB, json!({"version": "today"}));
    assert_eq!(never_said["is_behind"], Value::Null, "{never_said}");

    let dam = ask(DAM, json!({"version": "issue 5"}));
    assert_eq!(
        (&dam["is_behind"], &dam["describes"]),
        (&json!(true), &json!("issue 3")),
        "{dam}"
    );
    let changed = json!(["sheets/spillway", "sheets/fish-ladder"]);
    let dam = ask(DAM, json!({"version": "issue 5", "changed": changed}));
    let behind = &dam["stands_behind"];
    assert_eq!(dam["stands_behind_count"], 1, "{dam}");
    assert_eq!(behind[0]["location"], "sheets/spillway");
    assert!(
        behind[0]["records"][0]
            .as_str()
            .unwrap()
            .ends_with("cmp:spillway"),
        "{behind}"
    );
    assert_eq!(dam["unknown"], json!(["sheets/fish-ladder"]));

    // Brought up to date, it says so, and is behind no more.
    let _ = ask(
        DAM,
        json!({"version": "issue 5", "changed": changed, "describes": true}),
    );
    assert_eq!(ask(DAM, json!({"version": "issue 5"}))["is_behind"], false);
}
