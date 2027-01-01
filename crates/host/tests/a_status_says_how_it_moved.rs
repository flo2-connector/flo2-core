//! A record says how its status moved: when, for whom and through which agent, whichever tool moved it (interface 10, section 11,
//! "How a record's status moved"), and who it and each of its links was last written for, whatever was changed (the same
//! section, "`get_node`: the argument `last_written`"), through the program's own stages: a garden's water pump.

use callpath::session::{
    Allows, CallFacts, Connection, Counts, Established, Increments, Named, Stop, WayOfRunning,
};
use callpath::{OpenDesign, Program, Stage, Trace};
use rmcp::ErrorData;
use rmcp::model::CallToolResult;
use serde_json::{Map, Value, json};
use store::{OpenMode, Place, Store};

fn connection() -> Connection {
    Connection {
        way: WayOfRunning::OwnMachine,
        allows: Allows {
            open_files: true,
            reach_out: true,
            read_only: false,
        },
        protocol_version: None,
        client: None,
        program_version: callpath::VERSION,
        program_stale: Some(false),
        through_shell: false,
        working_folder: None,
        design_folder: None,
        export_note: None,
        serves_many: false,
        machine: "this-machine".into(),
    }
}

/// The facts of a call the tester makes, through `agent` where one is named.
fn facts(agent: Option<&str>) -> CallFacts {
    CallFacts {
        writes_for: Named {
            id: Some("who:tester".into()),
            established: Established::CallerSaid,
        },
        acting_agent: Named {
            id: agent.map(str::to_string),
            established: match agent {
                Some(_) => Established::CallerSaid,
                None => Established::Nobody("no agent was named on this call"),
            },
        },
        seat: None,
        design_owners: Vec::new(),
        increments: Increments::default(),
        stop: Stop::default(),
        ..CallFacts::nobody_named()
    }
}

fn args(v: Value) -> Option<Map<String, Value>> {
    match v {
        Value::Object(m) => Some(m),
        _ => None,
    }
}

/// An empty design in memory, put together as the program puts one together.
fn empty_design(id: &str) -> OpenDesign {
    let store =
        Store::open(&Place::Memory, &callpath::key_spaces(), OpenMode::MakeNew).expect("a store");
    callpath::put_together(
        &Place::Memory,
        store,
        Some((id.into(), "the increment".into())),
    )
    .expect("a design")
}

/// One call through the stages, with the text index caught up after it.
fn traced(
    program: &Program,
    design: &OpenDesign,
    name: &str,
    a: Value,
    facts: &CallFacts,
) -> (Result<CallToolResult, ErrorData>, Trace) {
    let mut trace = Trace::default();
    // The text index's worker is held back from the design while the call runs, and what the call wrote is taken in on
    // this thread once it has answered. The trace counts a stage by what the store read while it ran, whoever read it,
    // and `import_graph` commits inside its handler, so the worker, woken by that commit, could read inside the
    // handler's count: on a loaded machine the same import counted 241, 243 or 245 reads, and 241 in each of 300 with
    // the worker held (2026-12-23). Let in on purpose, by a pause after that commit, it fails the reading of the
    // increment below; held, it does not.
    design.search().hold(true);
    let result = match program.prepare_traced(
        name,
        args(a),
        &connection(),
        facts,
        &Counts::default(),
        &mut trace,
    ) {
        Stage::Ready(ready) => program.run_traced(design, ready, facts, &mut trace),
        Stage::Answered(answer) => answer,
    };
    design
        .search()
        .wait_confirmed()
        .expect("the index confirmed");
    design.search().hold(false);
    (result, trace)
}

fn call(
    program: &Program,
    design: &OpenDesign,
    name: &str,
    a: Value,
    facts: &CallFacts,
) -> Result<CallToolResult, ErrorData> {
    traced(program, design, name, a, facts).0
}

/// A reply's data.
fn data(result: &Result<CallToolResult, ErrorData>) -> Value {
    let result = result
        .as_ref()
        .unwrap_or_else(|e| panic!("refused: {}", e.message));
    assert_ne!(
        result.is_error,
        Some(true),
        "refused: {}",
        bytes(&Ok(result.clone()))
    );
    serde_json::to_value(result).unwrap()["structuredContent"].clone()
}

/// A reply or a refusal as the client is sent it, byte for byte.
fn bytes(result: &Result<CallToolResult, ErrorData>) -> String {
    match result {
        Ok(r) => serde_json::to_string(r).unwrap(),
        Err(e) => serde_json::to_string(e).unwrap(),
    }
}

struct Garden {
    program: Program,
    design: OpenDesign,
}

impl Garden {
    fn new() -> Self {
        let garden = Self {
            program: Program::new(callpath::VERSION).expect("the call path"),
            design: empty_design("a-garden"),
        };
        for (id, name, kind) in [
            ("who:tester", "Tester", "person"),
            ("who:bot", "The helper", "automated_agent"),
        ] {
            let props = json!({"name": name, "kind": kind});
            let who = json!({"node_type": "Contributor", "id": id, "props": props});
            let nobody = CallFacts::nobody_named();
            data(&call(
                &garden.program,
                &garden.design,
                "create_node",
                who,
                &nobody,
            ));
        }
        garden
    }

    fn says(&self, tool: &str, a: Value, agent: Option<&str>) -> Value {
        data(&call(&self.program, &self.design, tool, a, &facts(agent)))
    }

    /// The moves kept on the record, each as what it names in the order of a line, the day it was written left out once it is
    /// seen to be a day.
    fn moves(&self, id: &str) -> Vec<String> {
        let node = self.says("get_node", json!({"id": id}), None);
        let Some(moves) = node["node"]["properties"].get("status_moves") else {
            return Vec::new();
        };
        let lines = moves.as_array().expect("a list");
        lines
            .iter()
            .map(|line| {
                let day = line["written"].as_str().expect("the day it was written");
                assert!(day.len() == 10 && day.starts_with("20"), "{line}");
                let said = ["from", "to", "took_effect", "for", "through"];
                let said = said.map(|name| line.get(name).map_or("-", |v| v.as_str().unwrap()));
                said.join(" ")
            })
            .collect()
    }
}

#[test]
fn whichever_tool_moves_a_status_the_record_says_who_and_when() {
    let garden = Garden::new();
    let need = json!({"id": "req:water", "name": "The beds are watered",
        "statement": "Every bed gets water each dry day."});
    garden.says("add_requirement", need, None);
    assert_eq!(garden.moves("req:water"), Vec::<String>::new());
    let accepted = json!({"requirement_id": "req:water", "status": "accepted", "approver": "who:tester",
        "acted_at": "2026-12-08"});
    garden.says("set_requirement_status", accepted.clone(), Some("who:bot"));
    let first = "proposed accepted 2026-12-08 who:tester who:bot";
    assert_eq!(garden.moves("req:water"), [first]);
    // Said again as it stands, and changed in its words: no move.
    garden.says("set_requirement_status", accepted, None);
    let words = json!({"node_id": "req:water", "field": "statement", "old": "each dry day", "new": "on each dry day"});
    garden.says("replace_text", words, None);
    assert_eq!(garden.moves("req:water"), [first]);
    // Moved by the tool that makes it, and by the general writers; a list of the caller's own is not taken.
    let met = json!({"id": "req:water", "status": "met", "approver": "who:tester"});
    let revised = garden.says("add_requirement", met, None);
    let named = revised["revision"]["replaced"].as_array().unwrap();
    let fields: Vec<&str> = named.iter().map(|r| r["field"].as_str().unwrap()).collect();
    assert_eq!(
        fields,
        ["status"],
        "the list is added to, and nothing of it is replaced"
    );
    let second = "accepted met - who:tester unknown";
    let dropped = json!({"node_type": "Requirement", "id": "req:water", "approver": "who:tester",
        "acted_at": "2026-12-10", "props": {"status": "dropped", "status_moves": []}});
    let reply = garden.says("create_node", dropped, None);
    let third = "met dropped 2026-12-10 who:tester unknown";
    assert_eq!(garden.moves("req:water"), [first, second, third]);
    let shown = &reply["node"]["properties"]["status_moves"];
    assert!(
        shown.is_null() || shown[2]["took_effect"] == "2026-12-10",
        "{reply}"
    );
}

#[test]
fn a_record_of_any_kind_keeps_its_moves_and_an_export_carries_them() {
    let garden = Garden::new();
    let person = json!({"approver": "who:tester", "acted_at": "2026-12-08"});
    let with = |mut a: Value, more: &Value| {
        a.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        a
    };
    // A decision made accepted has not moved.
    let made = json!({"id": "dec:pump", "name": "A pump waters the beds", "decision": "One electric pump.", "status": "accepted"});
    garden.says("add_decision", with(made, &person), None);
    assert_eq!(garden.moves("dec:pump"), Vec::<String>::new());
    let replaced = json!({"decision_id": "dec:pump", "status": "superseded"});
    garden.says("set_decision_status", with(replaced, &person), None);
    assert_eq!(
        garden.moves("dec:pump"),
        ["accepted superseded 2026-12-08 who:tester unknown"]
    );

    let pumps = json!({"id": "cap:pumps", "name": "It pumps", "description": "It lifts water from the butt to the beds."});
    garden.says("add_capability", pumps, None);
    let built = json!({"capability_id": "cap:pumps", "status": "realized"});
    garden.says("set_capability_status", built, Some("who:bot"));
    assert_eq!(
        garden.moves("cap:pumps"),
        ["planned realized - who:tester who:bot"]
    );

    let spring = json!({"id": "epoch:spring", "name": "Ready for spring", "epoch_type": "milestone", "sequence": 1});
    garden.says(
        "add_epoch",
        with(spring, &json!({"status": "planned"})),
        None,
    );
    garden.says(
        "add_epoch",
        json!({"id": "epoch:spring", "status": "arrived"}),
        None,
    );
    assert_eq!(
        garden.moves("epoch:spring"),
        ["planned arrived - who:tester unknown"]
    );

    let whole = garden.says("export_graph", json!({}), None);
    let pumps = whole["nodes"].as_array().unwrap();
    let pumps = pumps.iter().find(|n| n["node_id"] == "cap:pumps").unwrap();
    let kept = &pumps["properties"]["status_moves"];
    assert_eq!(kept[0]["through"], "who:bot");
    // Brought into another design, the list comes with the record, and the import adds no line of its own.
    let other = Garden {
        program: Program::new(callpath::VERSION).expect("the call path"),
        design: empty_design("another-garden"),
    };
    let document = json!({"document": whole});
    let nobody = CallFacts::nobody_named();
    data(&call(
        &other.program,
        &other.design,
        "import_graph",
        document,
        &nobody,
    ));
    assert_eq!(
        other.moves("cap:pumps"),
        ["planned realized - who:tester who:bot"]
    );
}

#[test]
fn whoever_changed_a_record_or_a_link_last_is_named_when_it_is_asked() {
    let garden = Garden::new();
    let need = json!({"id": "req:water", "name": "The beds are watered",
        "statement": "Every bed gets water each dry day."});
    garden.says("add_requirement", need, Some("who:bot"));
    let pumps = json!({"id": "cap:pumps", "name": "It pumps", "description": "It lifts water to the beds.",
        "satisfies": "req:water", "coverage": "full"});
    garden.says("add_capability", pumps, None);
    let read = |id: &str| {
        let asks = json!({"id": id, "include_edges": true, "last_written": true});
        garden.says("get_node", asks, None)
    };
    let said = |through: &str| json!({"for": "who:tester", "through": through});
    let of = |reply: &Value| reply["node"]["last_written"].clone();
    let link = |reply: &Value, link_type: &str| {
        let mut rows = reply["edges"]["items"].as_array().unwrap().iter();
        let row = rows.find(|row| row["edge_type"] == link_type).unwrap();
        row["last_written"].clone()
    };
    let water = read("req:water");
    assert_eq!(of(&water), said("who:bot"));
    assert_eq!(link(&water, "AUTHORED_BY"), said("who:bot"));
    // The link the other call drew is the other call's.
    assert_eq!(link(&water, "SATISFIES"), said("unknown"));
    // A change of its words is a write like any other, and one that changes nothing is none.
    let words = json!({"node_id": "req:water", "field": "statement", "old": "each dry day", "new": "on each dry day"});
    garden.says("replace_text", words, None);
    assert_eq!(of(&read("req:water")), said("unknown"));
    let same = json!({"id": "cap:pumps", "name": "It pumps", "description": "It lifts water to the beds."});
    garden.says("add_capability", same, Some("who:bot"));
    assert_eq!(of(&read("cap:pumps")), said("unknown"));
    // Made by the first write, before there was anybody to name.
    assert_eq!(
        of(&read("who:tester")),
        json!({"for": "unknown", "through": "unknown"})
    );

    // The whole design, moved with the argument, says the same of each, and says it was brought in.
    let moved = garden.says("export_graph", json!({"last_written": true}), None);
    let there = Garden {
        program: Program::new(callpath::VERSION).expect("the call path"),
        design: empty_design("a-garden"),
    };
    let import = json!({"document": moved});
    let nobody = CallFacts::nobody_named();
    data(&call(
        &there.program,
        &there.design,
        "import_graph",
        import,
        &nobody,
    ));
    let asks = json!({"id": "req:water", "include_edges": true, "last_written": true});
    let arrived = there.says("get_node", asks, None);
    let brought =
        |through: &str| json!({"for": "who:tester", "through": through, "brought_in": true});
    assert_eq!(of(&arrived), brought("unknown"));
    assert_eq!(link(&arrived, "AUTHORED_BY"), brought("who:bot"));
}
