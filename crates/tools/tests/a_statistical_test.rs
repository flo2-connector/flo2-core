//! `add_verification` with a statistical test in one block, where what is said is flo2-core's own: a budget an accepted
//! decision has withdrawn, and a field a `null` takes away in the same call. What reflow2 does with a block is held whole by
//! its own replies (`captured/statistical_tests.json`, asked again on the program by
//! `crates/host/tests/the_acceptance_pass.rs`).

use serde_json::{Value, json};
use tools::assemble::Assembled;

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{call, captured, imported};

const LOOP_STATUS: &str = include_str!("captured/loop_status.json");

/// A design whose level, `con:level`, an accepted decision has withdrawn.
fn with_a_withdrawn_level() -> Assembled {
    let like = captured(LOOP_STATUS);
    let mut export = like["designs"][0]["export"].clone();
    export["nodes"] = json!([
        {"node_type": "Constraint", "node_id": "con:level",
         "properties": {"name": "The level", "statement": "One in twenty.", "limit": 0.05}},
        {"node_type": "Decision", "node_id": "dec:no-level",
         "properties": {"name": "No level", "decision": "The level is given up.", "status": "accepted"}},
    ]);
    export["edges"] = json!([
        {"edge_type": "OBSOLETES", "from_type": "Decision", "from_id": "dec:no-level", "to_type": "Constraint",
         "to_id": "con:level", "properties": {}},
    ]);
    export.as_object_mut().unwrap().remove("content_hash");
    imported(&like["stamp"], &export)
}

fn reply(open: &Assembled, tool: &str, args: Value) -> Value {
    call(open, tool, &args)
        .answer
        .unwrap_or_else(|w| panic!("{tool}: {w}"))
}

fn block() -> Value {
    json!({
        "test": "t_test_two_sample", "alpha": {"value": "0.05", "source": {"design_node": "con:level"}},
        "n": ["10", "10"], "p_value": {"value": "0.01"}, "decision": "reject H0", "reject_h0": true,
        "assumptions": ["the pots are independent"],
    })
}

fn recorded(open: &Assembled, more: Value) -> Value {
    let mut sent =
        json!({"id": "ver:beds", "name": "The two beds compared", "hypothesis_block": block()});
    let more = more.as_object().unwrap().clone();
    sent.as_object_mut().unwrap().extend(more);
    reply(open, "add_verification", sent)["hypothesis_test_recorded"].take()
}

fn test_reading(open: &Assembled) -> Value {
    reply(open, "get_node", json!({"id": "ver:beds"}))["node"]["test_reading"].take()
}

/// The links from the budget to the test.
fn budgeted(open: &Assembled) -> usize {
    let asked = json!({"id": "ver:beds", "include_edges": {"direction": "in", "edge_types": ["CONSTRAINS"]}});
    let read = reply(open, "get_node", asked);
    let links = read["edges"]["items"].as_array().unwrap();
    let of_the_level = links.iter().filter(|link| link["from_id"] == "con:level");
    of_the_level.count()
}

/// The link to a withdrawn budget is drawn, as the record names it, and the reply says the budget is withdrawn, by which
/// decision, and that the test spends nothing of it: what the next read says. Taken back, the withdrawal leaves the link
/// counting again, with nothing written anew.
#[test]
fn a_test_on_a_withdrawn_budget_draws_the_link_and_says_it_spends_nothing_of_it() {
    let open = with_a_withdrawn_level();
    for link in ["was drawn", "was there already and is kept"] {
        let said = recorded(&open, json!({}));
        assert_eq!(said.get("alpha_spent"), None, "{said:#}");
        assert_eq!(
            said["alpha_note"],
            format!(
                "the record names con:level for α, which is withdrawn (by dec:no-level), so it counts for nothing and \
                 this test spends nothing of it. Its CONSTRAINS link to the test {link}, as the record names it, and \
                 counts again if the withdrawal is taken back"
            )
        );
        assert_eq!(budgeted(&open), 1);
        let reading = test_reading(&open);
        assert_eq!(reading["test"]["alpha_node"], "con:level", "{reading:#}");
        assert_eq!(reading.get("alpha_spent"), None, "{reading:#}");
        assert_eq!(reading["why"], said["reads"], "{reading:#}");
    }
    let taken_back = json!({"node_type": "Decision", "id": "dec:no-level", "props": {"name": "No level",
        "decision": "The level is given up.", "status": "rejected"}});
    reply(&open, "create_node", taken_back);
    let spent = json!({"constraint_id": "con:level", "contribution": 0.05, "edge": "kept"});
    assert_eq!(test_reading(&open)["alpha_spent"], spent);
    let said = recorded(&open, json!({}));
    assert_eq!(said["alpha_spent"], spent);
    assert_eq!(said.get("alpha_note"), None, "{said:#}");
}

/// A `null` beside the block takes a field away in the same call, and the reading is of the test as it is left: with the
/// place of its kept record gone, it no longer says that the claim is supported.
#[test]
fn a_test_is_read_after_a_null_in_the_same_call() {
    let open = with_a_withdrawn_level();
    let kept = json!({"status": "passing", "location": "beans.calc.json"});
    let said = recorded(&open, kept);
    assert_eq!(said["reads"], test_reading(&open)["why"]);
    let said = recorded(&open, json!({"location": null}));
    assert_eq!(said["reads"], test_reading(&open)["why"]);
    let reads = said["reads"].as_str().unwrap();
    assert!(reads.contains("no kept record behind it"), "{reads}");
}
