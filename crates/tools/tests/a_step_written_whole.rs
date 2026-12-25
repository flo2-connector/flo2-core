//! `add_inference` beside the ways a step was written before it, and beside what a read says of the step it wrote (interface
//! 10; detailed design 6). What it answers and refuses, word for word, is reflow2 0.105.0's, and held by the acceptance pass
//! on `captured/steps_written.json` (`tools/reflow2-tests/steps_written.py`); the same calls are made here for what a
//! comparison of replies does not show: that a refused call leaves the design as it was, and that the reading in the reply is
//! the one `get_node` gives.

use serde_json::{Value, json};
use tools::assemble::Assembled;
use tools::list::Access;

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{call, captured, imported};

const LOOP_STATUS: &str = include_str!("captured/loop_status.json");
const STEPS: &str = include_str!("captured/steps_written.json");
const TOOL: &str = "add_inference";

fn design(nodes: &[Value]) -> Assembled {
    let like = captured(LOOP_STATUS);
    let mut export = like["designs"][0]["export"].clone();
    export["nodes"] = nodes.into();
    export["edges"] = json!([]);
    export.as_object_mut().unwrap().remove("content_hash");
    imported(&like["stamp"], &export)
}

fn statement(id: &str, given: bool) -> Value {
    json!({"node_type": "Requirement", "node_id": id, "properties": {
        "name": id, "statement": format!("{id}."), "statement_kind": "proposition", "taken_as_given": given}})
}

fn ok(open: &Assembled, tool: &str, args: Value) -> Value {
    let said = call(open, tool, &args).answer;
    said.unwrap_or_else(|why| panic!("{tool} {args}: {why}"))
}

/// Everything the design holds: its records and its links.
fn all(open: &Assembled) -> (Value, Value) {
    let mut whole = ok(open, "export_graph", json!({}));
    (whole["nodes"].take(), whole["edges"].take())
}

/// A captured value, with each part that is said once put in its place.
fn whole(value: &Value, parts: &[Value]) -> Value {
    match value {
        Value::Object(o) => match o.get("#").and_then(Value::as_u64) {
            Some(n) if o.len() == 1 => whole(&parts[n as usize], parts),
            _ => o
                .iter()
                .map(|(k, v)| (k.clone(), whole(v, parts)))
                .collect(),
        },
        Value::Array(items) => items.iter().map(|v| whole(v, parts)).collect(),
        _ => value.clone(),
    }
}

/// Every captured write of a step: one that is taken says of the step what `get_node` says right after, and one that is
/// refused leaves the design as it was.
#[test]
fn a_reply_reads_the_step_as_get_node_does_and_a_refused_one_writes_nothing() {
    let kept = captured(STEPS);
    let parts = kept["parts"].as_array().unwrap();
    let (mut taken, mut refused) = (0, 0);
    for d in kept["designs"].as_array().unwrap() {
        let open = match whole(&d["export"], parts) {
            Value::Null => design(&[]),
            export => imported(&kept["stamp"], &export),
        };
        for asked in d["calls"].as_array().unwrap() {
            let asked = whole(asked, parts);
            let (tool, args) = (asked["tool"].as_str().unwrap(), asked["args"].clone());
            if tool != TOOL {
                let writes =
                    tools::served::find(tool).is_some_and(|t| t.access() == Access::Writes);
                if writes && asked.get("meta").is_none() {
                    let _ = call(&open, tool, &args);
                }
                continue;
            }
            let before = all(&open);
            match call(&open, TOOL, &args).answer {
                Ok(reply) => {
                    taken += 1;
                    let read = ok(&open, "get_node", json!({"id": args["id"]}));
                    assert_eq!(
                        reply["inference_reading"], read["node"]["inference_reading"],
                        "{args}"
                    );
                }
                Err(_) => {
                    refused += 1;
                    assert_eq!(all(&open), before, "{args}");
                }
            }
        }
    }
    assert!(
        taken >= 200 && refused >= 90,
        "{taken} taken, {refused} refused"
    );
}

/// A step written whole, and the same step written as a record and links with the tools there were before, leave the same
/// records.
#[test]
fn a_step_written_whole_leaves_the_records_its_parts_do() {
    let nodes =
        ["req:a", "req:b", "req:c", "req:suppose", "req:rule"].map(|id| statement(id, true));
    let whole = design(&nodes);
    ok(
        &whole,
        TOOL,
        json!({"id": "inf:s", "rule": "k_of_n", "k": 2, "premises": ["req:a", "req:b", "req:a"], "conclusion": "req:c",
            "assumed": ["req:suppose"], "held_as": "principle", "warrant": "Because.", "rule_name": "two of them",
            "rule_node": "req:rule", "generalizes_over": ["x", "n"], "claimed_by": "The Barn Society",
            "confirmed_how": "unconfirmed"}),
    );
    let by_parts = design(&nodes);
    ok(
        &by_parts,
        "create_node",
        json!({"node_type": "Inference", "id": "inf:s", "properties": {
            "name": "2 of 3 premise(s) support req:c", "rule": "k_of_n", "k": 2, "warrant": "Because.",
            "rule_name": "two of them", "rule_node": "req:rule", "generalizes_over": ["n", "x"],
            "claimed_by": "The Barn Society", "confirmed_how": "unconfirmed"}}),
    );
    let premise = |id: &str, props: Value| json!({"edge_type": "PREMISE_OF", "from_id": id, "to_id": "inf:s", "props": props});
    ok(
        &by_parts,
        "create_edges",
        json!({"edges": [
            premise("req:a", json!({"uses": 2})),
            premise("req:b", json!({})),
            premise("req:suppose", json!({"role": "assumed", "held_as": "principle"})),
            {"edge_type": "CONCLUDES", "from_id": "inf:s", "to_id": "req:c"},
        ]}),
    );
    assert_eq!(all(&whole), all(&by_parts));
}

/// reflow2's own silence, kept: a step that makes an objection hold turns the claim it stands against refuted, and the
/// reply of `add_inference` does not say so, where the seven writes of `now_refuted.rs` do. The claim itself reads so in the
/// next call.
#[test]
fn a_step_does_not_say_what_it_turned_refuted_and_the_claim_does() {
    let open = design(&[
        statement("req:ground", true),
        statement("req:objection", false),
        statement("req:claim", true),
    ]);
    ok(
        &open,
        "create_edge",
        json!({"edge_type": "CONTRADICTS", "from_type": "Requirement", "from_id": "req:objection",
            "to_type": "Requirement", "to_id": "req:claim", "props": {"evidence": "a counterexample"}}),
    );
    let step = json!({"id": "inf:s", "rule": "all", "premises": ["req:ground"], "conclusion": "req:objection"});
    let reply = ok(&open, TOOL, step);
    assert!(reply.get("now_refuted").is_none(), "{reply:#}");
    let claim = ok(&open, "get_node", json!({"id": "req:claim"}));
    assert_eq!(
        claim["node"]["statement_reading"]["reads"], "refuted",
        "{claim:#}"
    );
}

/// What writing a step costs on the made-up design of reasoning alone and on the largest of the load's designs, the first
/// time and again (docs/checks.md, section 5): `cargo test -p tools --release --test a_step_written_whole -- --ignored
/// --nocapture`
#[test]
#[ignore = "a timing, run by hand on a release build: see this test's note"]
fn what_writing_a_step_costs() {
    let folder = std::env::temp_dir().join(format!("steps-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/load/load.py");
    let made = |what: &str, at: &std::path::Path| {
        let mut asked = std::process::Command::new("python3");
        let asked = asked.args(["-I", script, what]).arg(at);
        assert!(
            asked
                .stdout(std::process::Stdio::null())
                .status()
                .unwrap()
                .success()
        );
    };
    made("reasoning", &folder.join("reasoning.json"));
    made("designs", &folder.join("designs"));
    for file in ["reasoning.json", "designs/00.json"] {
        let export: Value =
            serde_json::from_str(&std::fs::read_to_string(folder.join(file)).unwrap()).unwrap();
        let of = |list: &str, kind: &str, r#type: &str, id: &str| -> Vec<String> {
            let held = export[list].as_array().unwrap().iter();
            let held = held.filter(|one| one[kind] == r#type);
            held.map(|one| one[id].as_str().unwrap().to_string())
                .collect()
        };
        let needs = of("nodes", "node_type", "Requirement", "node_id");
        let concluded = of("edges", "edge_type", "CONCLUDES", "to_id");
        let count = |list: &str| export[list].as_array().unwrap().len();
        println!("{} records, {} links", count("nodes"), count("edges"));
        // On a record that rests on nothing, and on a claim in the middle of the steps and the last of them.
        let grounds = [
            needs.first(),
            concluded.get(concluded.len() / 2),
            concluded.last(),
        ];
        for ground in grounds.into_iter().flatten() {
            let open = imported(&json!(null), &export);
            let claim = json!({"id": "req:timed", "name": "Timed", "statement": "It is timed."});
            let of_one_record = std::time::Instant::now();
            ok(&open, "add_requirement", claim);
            let of_one_record = of_one_record.elapsed().as_secs_f64();
            let step = json!({"id": "inf:timed", "rule": "all", "premises": [ground], "conclusion": "req:timed"});
            let times = [(); 3].map(|()| {
                let from = std::time::Instant::now();
                ok(&open, TOOL, step.clone());
                from.elapsed().as_secs_f64()
            });
            println!(
                "on {ground}: {:.4} s, the same again {:.4} and {:.4} s; add_requirement before it {of_one_record:.4} s",
                times[0], times[1], times[2]
            );
        }
    }
    std::fs::remove_dir_all(&folder).unwrap();
}
