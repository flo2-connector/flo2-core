//! What a write's reply says of how a record reads is what the next call reads of it (the owner's word of 2026-12-25;
//! detailed design 7, section 3, "What a write says is what the next read says"), on the program itself: over its input
//! and output, and hosted behind the trusted gateway. The designs and the calls are the captured ones of the steps and the
//! statistical tests, and a hub whose steps rest on what its other designs hold. `tools`' own test of the name holds the
//! same after every write of every capture.

#![cfg(feature = "rocksdb")]

use serde_json::{Value, json};

#[path = "shared/a_client.rs"]
#[allow(dead_code)]
mod a_client;
use a_client::{Folder, GATEWAY, Hosted, Session, make};

#[path = "../../tools/tests/shared/captures.rs"]
#[allow(dead_code)]
mod captures;
use captures::Captured;

#[path = "../../tools/tests/shared/next_read.rs"]
#[allow(dead_code)]
mod next_read;
use next_read::Held;

const LOOP_STATUS: &str = include_str!("../../tools/tests/captured/loop_status.json");
const ELSEWHERE: &str = include_str!("captured/premises_elsewhere.json");

/// How a call is sent, whichever way the program is reached; the answer, as a capture keeps one.
type Send<'a> = Box<dyn FnMut(&str, &Value) -> Value + 'a>;

/// The captured designs whose calls write steps and tests.
fn designs() -> Vec<Captured> {
    let of = ["statistical_tests", "steps_written"];
    let mut all = captures::all();
    all.retain(|design| of.contains(&design.capture.as_str()));
    all
}

/// The document of a design that holds nothing yet.
fn empty() -> Value {
    let like: Value = serde_json::from_str(LOOP_STATUS).unwrap();
    let mut export = like["designs"][0]["export"].clone();
    export["nodes"] = json!([]);
    export["edges"] = json!([]);
    export.as_object_mut().unwrap().remove("content_hash");
    export["stamp"] = like["stamp"].clone();
    export
}

/// The reply's data; none when the call was refused.
fn data(answer: &Value) -> Option<&Value> {
    let result = answer.get("result")?;
    (result["isError"] != json!(true)).then(|| &result["structuredContent"])
}

/// One call, and what its reply says of a record held to the next read; whether it was taken.
fn one(held: &mut Held, tool: &str, args: &Value, send: &mut Send<'_>) -> bool {
    let answer = send(tool, args);
    let Some(reply) = data(&answer) else {
        return false;
    };
    let member = args.get("member");
    held.one(tool, args, reply, &mut |tool, mut args| {
        if let Some(member) = member {
            args["member"] = member.clone();
        }
        let answer = send(tool, &args);
        let read = data(&answer);
        read.unwrap_or_else(|| panic!("{tool} {args}: {answer}"))
            .clone()
    });
    true
}

fn writes_of(design: &Captured, held: &mut Held, send: &mut Send<'_>) {
    for asked in &design.calls {
        for (tool, args) in &asked.before {
            one(held, tool, args, send);
        }
        let (tool, args) = (asked.call["tool"].as_str().unwrap(), &asked.call["args"]);
        if !["get_node", "reasoning_report", "import_graph"].contains(&tool) {
            one(held, tool, args, send);
        }
    }
}

#[test]
fn over_input_and_output_what_a_write_says_the_next_read_says() {
    let mut held = Held::default();
    let folder = Folder::new("next read");
    for (n, design) in designs().iter().enumerate() {
        let place = folder.0.join(n.to_string());
        std::fs::create_dir_all(&place).unwrap();
        let mut session = Session::start(&place, &["--graph-path", ".flo2/graph"]);
        if let Some(export) = &design.export {
            std::fs::write(place.join("in.json"), export.to_string()).unwrap();
            let taken = session.call("import_graph", &json!({"path": "in.json"}), None);
            assert!(data(&taken).is_some(), "{}: {taken}", design.name);
        }
        let mut send: Send = Box::new(move |tool, args| session.call(tool, args, None));
        writes_of(design, &mut held, &mut send);
    }
    held.end(STEPS, TESTS, REFUTED, 0);
}

const STEPS: usize = 221;
const TESTS: usize = 53;
const REFUTED: usize = 10;

/// The person a call signs for, whom the gateway names as the caller; nobody when it signs nothing.
fn who(args: &Value) -> Option<&str> {
    let named = ["approver", "contributor_id"];
    let mut named = named.iter().filter_map(|name| args[*name].as_str());
    named.next()
}

#[test]
fn hosted_what_a_write_says_the_next_read_says() {
    let mut held = Held::default();
    let folder = Folder::new("next read hosted");
    let empty = empty();
    let designs = designs();
    let id = |n: usize| format!("{:016x}", 0x1000 + n);
    for (n, design) in designs.iter().enumerate() {
        let mut document = design.export.as_ref().unwrap_or(&empty).clone();
        document["graph_id"] = json!(id(n));
        make(&folder.0, &id(n), &document);
    }
    let hosted = Hosted::start(&folder.0, Some(GATEWAY));
    for (n, design) in designs.iter().enumerate() {
        let mut session = hosted.open(&id(n));
        let mut send: Send = Box::new(move |tool, args| {
            let mut meta = json!({"reflow2/seat": "s-1", "reflow2/readable_graph_ids": [id(n)]});
            if let Some(who) = who(args) {
                meta["reflow2/writes_for"] = json!(who);
            }
            session.call(tool, args, Some(&meta))
        });
        writes_of(design, &mut held, &mut send);
    }
    held.end(STEPS, TESTS, REFUTED, 0);
}

const HUB: &str = "aaaaaaaaaaaaaaaa";
const MILL: &str = "1111111111111111";
const FIELD: &str = "2222222222222222";
const APART: &str = "3333333333333333";
const STORE: &str = "7777777777777777";
const NOWHERE: &str = "8888888888888888";

/// The writes on the hub that are the first to rest a claim on a record elsewhere, each way there is: a reference it kept
/// that nothing rested on, one written just before, one the call itself makes, to a design that is served, to one the
/// caller may not read, and to one that is served to nobody.
fn first_to_rest_on_another_design() -> Vec<(&'static str, Value)> {
    let xref = |design: &str, record: &str| format!("xref:{design}:{record}");
    let reference = |design: &str, record: &str| {
        let id = xref(design, record);
        (
            "create_node",
            json!({"node_type": "Resource", "id": id, "props": {"name": record,
            "resource_type": "design-node-reference", "design_graph_id": design, "design_node_id": record}}),
        )
    };
    let claim = |id: &str| {
        let given = json!({"id": id, "name": id, "statement": format!("{id} holds."), "taken_as_given": true});
        ("add_requirement", given)
    };
    let step = |id: &str, premise: &str, conclusion: &str| {
        (
            "add_inference",
            json!({"id": id, "rule": "all", "premises": [premise], "conclusion": conclusion}),
        )
    };
    let mut calls = vec![
        step(
            "inf:gate",
            &xref(FIELD, "req:the-gate-is-shut"),
            "req:unsigned",
        ),
        reference(APART, "req:there-is-honey"),
        step(
            "inf:honey",
            &xref(APART, "req:there-is-honey"),
            "req:unsigned",
        ),
        reference(MILL, "req:no-flood"),
        step("inf:flood", &xref(MILL, "req:no-flood"), "req:unsigned"),
        reference(STORE, "req:a-second-secret"),
        step(
            "inf:secret",
            &xref(STORE, "req:a-second-secret"),
            "req:unsigned",
        ),
        reference(NOWHERE, "req:any"),
        step("inf:nowhere", &xref(NOWHERE, "req:any"), "req:unsigned"),
    ];
    // An objection that is another design's: drawn by its reference, in a batch, and by the call that makes the reference.
    let against = |from: String, to: &str| {
        json!({"edge_type": "CONTRADICTS", "from_type": "Resource", "from_id": from, "to_type": "Requirement",
            "to_id": to, "props": {"evidence": "It says otherwise."}})
    };
    let (hive, wheel) = (
        xref(APART, "req:the-hive-is-full"),
        xref(MILL, "req:the-wheel-turns"),
    );
    calls.extend([
        claim("req:no-honey"),
        reference(APART, "req:the-hive-is-full"),
        ("create_edge", against(hive, "req:no-honey")),
        claim("req:it-stands-still"),
        reference(MILL, "req:the-wheel-turns"),
        ("create_edges", json!({"edges": [against(wheel, "req:it-stands-still")]})),
        claim("req:it-is-wet"),
        (
            "review_relations",
            json!({"node_id": "req:it-is-wet", "links": [{"relation": "CONTRADICTS", "incoming": true,
                "other_design": MILL, "other_id": "req:the-grain-is-dry", "evidence": "It says otherwise."}]}),
        ),
    ]);
    for (_, args) in &mut calls {
        args["member"] = json!(HUB);
    }
    calls
}

/// The captured writes on a hub, and those above, hosted behind the gateway.
#[test]
fn hosted_the_first_claim_on_another_designs_record_reads_as_the_next_read_reads_it() {
    let file: Value = serde_json::from_str(ELSEWHERE).unwrap();
    let folder = Folder::new("next read hub");
    for (name, export) in file["designs"].as_object().unwrap() {
        let mut document = export.clone();
        document["stamp"] = file["stamp"].clone();
        make(&folder.0, name, &document);
    }
    let hosted = Hosted::start(&folder.0, Some(GATEWAY));
    let mut session = hosted.open(HUB);
    let mut send: Send = Box::new(move |tool, args| {
        let meta = json!({"reflow2/seat": "s-1", "reflow2/writes_for": "who:ann",
            "reflow2/readable_graph_ids": [HUB, MILL, FIELD, APART, NOWHERE],
            "reflow2/view_graph_ids": [MILL, FIELD, APART]});
        session.call(tool, args, Some(&meta))
    });
    let mut held = Held::default();
    for (tool, args) in first_to_rest_on_another_design() {
        assert!(one(&mut held, tool, &args, &mut send), "{tool} {args}");
    }
    held.end(5, 0, 3, 0);
    let calls = file["runs"][0]["calls"].as_array().unwrap().iter();
    for call in calls.filter(|call| call["tool"] == "add_inference") {
        assert!(one(&mut held, "add_inference", &call["args"], &mut send));
    }
    held.end(10, 0, 3, 0);
}
