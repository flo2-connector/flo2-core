//! What a write turned refuted, on the reply of the seven tools that say it, and what asking costs (interface 10; detailed
//! design 7, section 3, "How a line of reasoning reads"). reflow2 0.105.0's own words are held by the captured replies
//! (`reflow2s_own_tests.json`, for four of the seven); here each of the seven says it, none says it of what did not turn,
//! and a write that no contradiction meets reads no more on a long line of reasoning than on a short one. The eighth,
//! `add_inference`, says it since 2026-12-25 and is held by `a_step_written_whole.rs`.

use serde_json::{Value, json};
use tools::assemble::Assembled;

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{call, captured, imported};

const LOOP_STATUS: &str = include_str!("captured/loop_status.json");

fn statement(id: &str, given: bool) -> Value {
    let mut props = json!({
        "name": id, "statement": format!("{id}."), "statement_kind": "proposition", "status": "proposed",
        "lineage": "original", "priority": "medium", "provenance": "authored",
    });
    if given {
        props["taken_as_given"] = json!(true);
    }
    json!({"node_type": "Requirement", "node_id": id, "properties": props})
}

fn link(edge_type: &str, from: (&str, &str), to: (&str, &str), properties: Value) -> Value {
    json!({"edge_type": edge_type, "from_type": from.0, "from_id": from.1, "to_type": to.0, "to_id": to.1,
           "properties": properties})
}

fn design(nodes: Vec<Value>, edges: Vec<Value>) -> Assembled {
    let like = captured(LOOP_STATUS);
    let mut export = like["designs"][0]["export"].clone();
    export["nodes"] = nodes.into();
    export["edges"] = edges.into();
    export.as_object_mut().unwrap().remove("content_hash");
    imported(&like["stamp"], &export)
}

fn reply(open: &Assembled, tool: &str, args: Value) -> Value {
    call(open, tool, &args)
        .answer
        .unwrap_or_else(|w| panic!("{tool}: {w}"))
}

const CLAIM: (&str, &str) = ("Requirement", "req:claim");
const OBJECTION: (&str, &str) = ("Requirement", "req:objection");

/// Two statements: one that holds, and one it may be drawn against.
fn two(objection_holds: bool, drawn: Option<Value>) -> Assembled {
    let edges = drawn.map(|properties| link("CONTRADICTS", OBJECTION, CLAIM, properties));
    design(
        vec![
            statement(CLAIM.1, true),
            statement(OBJECTION.1, objection_holds),
        ],
        edges.into_iter().collect(),
    )
}

fn refuted(reply: &Value) -> Vec<(&str, &str)> {
    let said = reply["now_refuted"].as_array().into_iter().flatten();
    said.map(|r| (r["id"].as_str().unwrap(), r["reads"].as_str().unwrap()))
        .collect()
}

#[test]
fn each_of_the_seven_writes_names_the_claim_it_turned_refuted() {
    let evidence = json!({"evidence": "a counterexample"});
    let drawn = || Some(evidence.clone());
    let says = |open: &Assembled, tool: &str, args: Value| {
        let reply = reply(open, tool, args);
        assert_eq!(refuted(&reply), [(CLAIM.1, "refuted")], "{tool}: {reply:#}");
        assert_eq!(reply["now_refuted"][0]["by"][0], OBJECTION.1, "{tool}");
        // The claim itself then reads so, in the words of the write.
        let read = call(open, "get_node", &json!({"id": CLAIM.1}))
            .answer
            .unwrap();
        assert_eq!(
            read["node"]["statement_reading"]["reads"], "refuted",
            "{read:#}"
        );
    };
    let relation =
        json!({"relation": "CONTRADICTS", "other_id": CLAIM.1, "evidence": "a counterexample"});

    // The objection stood already, and what is written makes it hold.
    says(
        &two(false, drawn()),
        "add_requirement",
        json!({"id": OBJECTION.1, "name": "o", "statement": "o.", "statement_kind": "proposition",
               "taken_as_given": true}),
    );
    let mut constraint = statement("con:objection", false);
    constraint["node_type"] = json!("Constraint");
    constraint["properties"] =
        json!({"name": "o", "statement": "o.", "statement_kind": "hypothesis"});
    let open = design(
        vec![statement(CLAIM.1, true), constraint],
        vec![link(
            "CONTRADICTS",
            ("Constraint", "con:objection"),
            CLAIM,
            evidence.clone(),
        )],
    );
    let said = reply(
        &open,
        "add_constraint",
        json!({"id": "con:objection", "name": "o", "statement": "o.", "statement_kind": "axiom", "taken_as_given": true}),
    );
    assert_eq!(refuted(&said), [(CLAIM.1, "refuted")], "{said:#}");

    // What is written draws it.
    says(
        &two(true, None),
        "review_relations",
        json!({"node_id": OBJECTION.1, "links": [relation]}),
    );
    says(
        &two(true, None),
        "create_edge",
        json!({"edge_type": "CONTRADICTS", "from_type": OBJECTION.0, "from_id": OBJECTION.1,
               "to_type": CLAIM.0, "to_id": CLAIM.1, "props": evidence}),
    );
    says(
        &two(true, None),
        "create_edges",
        json!({"edges": [{"edge_type": "CONTRADICTS", "from_id": OBJECTION.1, "to_id": CLAIM.1, "props": evidence}]}),
    );
    let said = reply(
        &two(true, None),
        "add_decision",
        json!({"id": "dec:idea", "name": "An idea", "decision": "Do it.", "kind": "choice",
               "related_to": [{"relation": "CONTRADICTS", "other_id": OBJECTION.1, "incoming": true,
                               "evidence": "the objection holds against it"}]}),
    );
    assert_eq!(refuted(&said), [("dec:idea", "refuted")], "{said:#}");

    // A theorem that rests on its citation holds once its source is there to read.
    let mut cited = statement(OBJECTION.1, true);
    cited["properties"]["statement_kind"] = json!("theorem");
    let paper = json!({"node_type": "Artifact", "node_id": "art:paper", "properties": {
        "name": "the paper", "artifact_type": "document", "location": "papers/counterexample.pdf",
        "status": "realized", "checksum": format!("sha256:{}3", "0".repeat(63)), "provenance": "authored"}});
    let open = design(
        vec![statement(CLAIM.1, true), cited, paper],
        vec![link("CONTRADICTS", OBJECTION, CLAIM, evidence.clone())],
    );
    let item = json!([{"tool": "documents", "arguments": {"artifact_id": "art:paper", "target_id": OBJECTION.1}}]);
    let checked = reply(
        &open,
        "draw_edges",
        json!({"edges": item, "check_only": true}),
    );
    assert!(
        checked.get("now_refuted").is_none(),
        "nothing was drawn: {checked:#}"
    );
    says(&open, "draw_edges", json!({"edges": item}));
}

#[test]
fn a_write_names_nothing_that_did_not_turn() {
    let edge = |properties: Value| {
        json!({"edge_type": "CONTRADICTS", "from_type": OBJECTION.0, "from_id": OBJECTION.1,
               "to_type": CLAIM.0, "to_id": CLAIM.1, "props": properties})
    };
    let silent = |open: &Assembled, args: Value, why: &str| {
        let said = reply(open, "create_edge", args);
        assert!(said.get("now_refuted").is_none(), "{why}: {said:#}");
    };
    let against = json!({"evidence": "a counterexample"});
    silent(
        &two(false, None),
        edge(against.clone()),
        "an objection that is not established only contests",
    );
    silent(
        &two(true, None),
        edge(json!({"evidence": "it agrees", "alignment": "supporting"})),
        "a supporting one objects to nothing",
    );
    silent(
        &two(true, Some(against.clone())),
        edge(against),
        "the claim read refuted before the write",
    );
}

/// A line of reasoning of `steps` steps, one resting on the other, with a lone statement beside it.
fn a_line(steps: usize) -> Assembled {
    let mut nodes = vec![statement("req:000", true), statement("req:alone", true)];
    let mut edges = Vec::new();
    for n in 1..=steps {
        let (from, to) = (format!("req:{:03}", n - 1), format!("req:{n:03}"));
        let step = format!("inf:{n:03}");
        nodes.push(statement(&to, false));
        nodes.push(json!({"node_type": "Inference", "node_id": step,
                          "properties": {"name": step, "rule": "all", "warrant": "it follows"}}));
        edges.push(link(
            "PREMISE_OF",
            ("Requirement", &from),
            ("Inference", &step),
            json!({}),
        ));
        edges.push(link(
            "CONCLUDES",
            ("Inference", &step),
            ("Requirement", &to),
            json!({}),
        ));
    }
    design(nodes, edges)
}

#[test]
fn a_write_no_contradiction_meets_does_not_read_the_reasoning() {
    let writes = |open: &Assembled| -> Vec<(&str, u64)> {
        let related = json!([{"relation": "DEPENDS_ON", "other_id": "req:alone", "evidence": "they go together"}]);
        [
            ("add_requirement", json!({"id": "req:010", "name": "ten", "statement": "Ten."})),
            ("add_constraint", json!({"id": "con:new", "name": "new", "statement": "New."})),
            ("add_decision", json!({"id": "dec:new", "name": "An idea", "decision": "Do it.", "kind": "choice",
                                    "related_to": related})),
            ("review_relations", json!({"node_id": "req:010", "links": related})),
            ("create_edge", json!({"edge_type": "DEPENDS_ON", "from_type": "Requirement", "from_id": "req:009",
                                   "to_type": "Requirement", "to_id": "req:alone",
                                   "props": {"evidence": "they go together"}})),
            ("create_edges", json!({"edges": [{"edge_type": "DEPENDS_ON", "from_id": "req:008",
                                               "to_id": "req:alone", "props": {"evidence": "they go together"}}]})),
            ("draw_edges", json!({"edges": [{"tool": "depends_on",
                                             "arguments": {"from_id": "req:007", "to_id": "req:alone"}}]})),
        ]
        .into_iter()
        .map(|(tool, args)| {
            let called = call(open, tool, &args);
            let said = called.answer.unwrap_or_else(|w| panic!("{tool}: {w}"));
            assert!(said.get("now_refuted").is_none(), "{tool}");
            (tool, called.reads)
        })
        .collect()
    };
    assert_eq!(writes(&a_line(20)), writes(&a_line(80)));
}
