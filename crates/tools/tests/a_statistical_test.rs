//! `add_verification` with a statistical test in one block, where reflow2 0.105.0 has nothing to be compared with: a budget
//! an accepted decision has withdrawn, which is flo2-core's own rule. What reflow2 does with a block is held whole by its
//! own replies (`captured/statistical_tests.json`, asked again on the program by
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

/// The link to a withdrawn budget is drawn, and the reply that drew it says so, as reflow2's does; what the test reads
/// spends nothing of it, by the owner's rule that what is withdrawn counts nowhere.
#[test]
fn a_test_on_a_withdrawn_budget_draws_the_link_and_spends_nothing_of_it() {
    let open = with_a_withdrawn_level();
    let sent =
        json!({"id": "ver:beds", "name": "The two beds compared", "hypothesis_block": block()});
    let said = reply(&open, "add_verification", sent);
    let recorded = &said["hypothesis_test_recorded"];
    assert_eq!(
        recorded["alpha_spent"],
        json!({"constraint_id": "con:level", "contribution": 0.05, "edge": "drawn"})
    );
    let read = reply(&open, "get_node", json!({"id": "ver:beds"}));
    let reading = &read["node"]["test_reading"];
    assert_eq!(reading["test"]["alpha_node"], "con:level", "{read:#}");
    assert_eq!(reading.get("alpha_spent"), None, "{read:#}");
    assert_eq!(reading["why"], recorded["reads"], "{read:#}");
}
