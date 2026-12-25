//! What a change does to the lines of reasoning that rest on it: which steps lose their support and which claims with
//! them, what holds on another line, which objections, checks and rulings turn on it, and what it costs the structure
//! that reasoning justifies.

use graph::{Properties, props};
use schema::names::{link, record};
use serde_json::{Value as Json, json};

use super::Design;

impl Design {
    /// What it does when these no longer hold, as a reply would serve it.
    fn change(&self, seeds: &[&str]) -> Json {
        self.ask(|r| serde_json::to_value(r.change(seeds).unwrap()).unwrap())
    }

    fn equivalent(self, from: &str, to: &str, by: Option<&str>) -> Self {
        let says = by.map_or_else(Properties::new, |by| props! { "by" => by });
        self.link(link::EQUIVALENT_TO, from, to, says)
    }

    fn governed(self, requirement: &str, decision: &str, ruling: Option<&str>) -> Self {
        let says = ruling.map_or_else(Properties::new, |r| props! { "ruling" => r });
        self.link(link::GOVERNED_BY, requirement, decision, says)
    }

    fn argued(self, from: &str, to: &str, claim: &str) -> Self {
        self.link(
            link::SATISFIES,
            from,
            to,
            props! { "argued_by" => claim, "coverage" => "full" },
        )
    }
}

/// The row of one step.
fn row<'a>(change: &'a Json, step: &str) -> &'a Json {
    let rows = change["inferences"].as_array().expect("steps are reached");
    let found = rows.iter().find(|r| r["inference"] == step);
    found.unwrap_or_else(|| panic!("{step} is not reached: {change:#}"))
}

/// What each step reached does and what its claim is left with, in the order served.
fn told(change: &Json) -> Vec<(&str, &str, &str, u64)> {
    let rows = change["inferences"].as_array();
    rows.into_iter()
        .flatten()
        .map(|r| {
            (
                r["inference"].as_str().unwrap(),
                r["impact"].as_str().unwrap(),
                r["conclusion_reads"].as_str().unwrap(),
                r["distance"].as_u64().unwrap(),
            )
        })
        .collect()
}

#[test]
fn a_lost_premise_costs_what_rests_on_it_alone_and_the_walk_stops_where_a_claim_stands() {
    let design = Design::new()
        .given("req:a", "proposition")
        .given("req:b", "proposition")
        .statement("req:c", "proposition")
        .statement("req:d", "proposition")
        .statement("req:e", "proposition")
        .statement("req:f", "proposition")
        .step("inf:c", "all", &["req:a", "req:b"], "req:c")
        .step("inf:d", "all", &["req:c"], "req:d")
        .step("inf:d-too", "all", &["req:b"], "req:d")
        .step("inf:e", "any", &["req:a", "req:b"], "req:e")
        .step("inf:f", "all", &["req:d"], "req:f");
    let change = design.change(&["req:a"]);
    assert_eq!(
        told(&change),
        [
            ("inf:c", "unsupported", "unsupported", 1),
            ("inf:e", "weakened", "still_supported", 1),
            ("inf:d", "unsupported", "still_supported", 2),
        ]
    );
    assert_eq!(row(&change, "inf:c")["lost_premises"], json!(["req:a"]));
    let d = row(&change, "inf:d");
    assert_eq!(d["still_supported_by"], json!(["inf:d-too"]));
    assert_eq!(d["untouched_routes"], json!(["inf:d-too"]));
    // Both lost, the claim falls and the walk goes on.
    let change = design.change(&["req:a", "req:b"]);
    assert_eq!(row(&change, "inf:f")["conclusion_reads"], "unsupported");
    // A step that is lost costs what it concludes, and reads as lost over what it still rests on.
    let change = design.change(&["inf:d", "inf:d-too"]);
    assert_eq!(row(&change, "inf:d")["after"], "unknown");
    assert_eq!(row(&change, "inf:d")["premises"][0]["truth"], "holds");
    assert_eq!(row(&change, "inf:f")["distance"], 2);
}

/// reflow2: `a_what_if_on_an_assumed_principle_reads_every_position_on_it`, its shape made by hand.
#[test]
fn dropping_a_principle_costs_what_holds_only_under_it() {
    let design = Design::new()
        .statement("con:results-count", "proposition")
        .statement("con:never-use-anyone", "proposition")
        .statement("req:push", "proposition")
        .statement("req:turn", "proposition")
        .statement("req:so-turn", "proposition")
        .step("inf:push", "all", &[], "req:push")
        .assumes("inf:push", "con:results-count")
        .step("inf:turn-one", "all", &[], "req:turn")
        .assumes("inf:turn-one", "con:results-count")
        .step("inf:turn-two", "all", &[], "req:turn")
        .assumes("inf:turn-two", "con:never-use-anyone")
        .step("inf:so-turn", "all", &["req:turn"], "req:so-turn");
    let change = design.change(&["con:results-count"]);
    let push = row(&change, "inf:push");
    assert_eq!(push["conclusion_was"], "conditional");
    assert_eq!(push["conclusion_reads"], "unsupported");
    let turn = row(&change, "inf:turn-one");
    assert_eq!(turn["conclusion_reads"], "still_supported");
    assert_eq!(turn["still_supported_by"], json!(["inf:turn-two"]));
    let under = json!([{ "assumes": ["con:never-use-anyone"] }]);
    assert_eq!(turn["still_holds_under"], under);
    assert_eq!(told(&change).len(), 2, "what rests on a claim that stands");
}

/// A proof by contradiction: from the supposition and a lemma a falsum, and from the falsum the theorem.
fn reductio() -> Design {
    Design::new()
        .statement("req:suppose", "hypothesis")
        .given("req:lemma", "proposition")
        .statement("req:falsum", "falsum")
        .statement("req:theorem", "theorem")
        .statement("req:corollary", "corollary")
        .step("inf:falsum", "all", &["req:lemma"], "req:falsum")
        .assumes("inf:falsum", "req:suppose")
        .step_saying(
            "inf:theorem",
            props! { "rule" => "all", "discharges" => "req:suppose" },
            &["req:falsum"],
            "req:theorem",
        )
        .step("inf:corollary", "all", &["req:theorem"], "req:corollary")
}

/// reflow2: `a_what_if_walks_through_a_falsum_to_the_reductio_and_its_conclusion`.
#[test]
fn a_change_goes_through_a_contradiction_to_what_was_shown_by_it() {
    let change = reductio().change(&["req:lemma"]);
    let falsum = row(&change, "inf:falsum");
    assert_eq!(falsum["conclusion_was"], "conditional");
    assert_eq!(falsum["conclusion_reads"], "unsupported", "never refuted");
    for step in ["inf:theorem", "inf:corollary"] {
        assert_eq!(row(&change, step)["impact"], "unsupported");
        assert_eq!(row(&change, step)["conclusion_reads"], "unsupported");
    }
}

/// reflow2: `losing_a_discharged_assumption_costs_the_theorem_nothing_in_the_what_if`.
#[test]
fn dropping_a_supposition_costs_the_step_that_discharges_it_nothing() {
    let change = reductio().change(&["req:suppose"]);
    assert_eq!(
        told(&change),
        [
            ("inf:falsum", "unsupported", "unsupported", 1),
            ("inf:theorem", "weakened", "still_supported", 2),
        ]
    );
}

/// reflow2: `a_steps_rule_is_a_node_of_its_own_never_a_premise`: the same is lost with a rule as with a premise.
#[test]
fn a_lost_rule_costs_every_step_it_is_the_rule_of() {
    let ruled = props! { "rule" => "all", "rule_node" => "con:rule" };
    let design = Design::new()
        .given("con:rule", "method_rule")
        .given("req:a", "axiom")
        .statement("req:b", "lemma")
        .statement("req:c", "lemma")
        .step_saying("inf:b", ruled, &["req:a"], "req:b")
        .step("inf:c", "all", &["req:b"], "req:c");
    let change = design.change(&["con:rule"]);
    assert_eq!(
        told(&change),
        [
            ("inf:b", "unsupported", "unsupported", 1),
            ("inf:c", "unsupported", "unsupported", 2),
        ]
    );
    assert_eq!(row(&change, "inf:b")["lost_premises"], json!([]));
}

/// reflow2: `a_what_if_says_what_a_contested_claim_loses_and_which_objections_come_back`.
#[test]
fn a_contested_claim_says_what_it_loses_and_an_objection_whose_reply_is_lost_comes_back() {
    let design = Design::new()
        .given("req:thought", "proposition")
        .statement("req:i-am-thinking", "proposition")
        .step("inf:thinking", "all", &["req:thought"], "req:i-am-thinking")
        .statement("req:i-exist", "proposition")
        .step("inf:route-a", "all", &["req:i-am-thinking"], "req:i-exist")
        .statement("req:doubt", "objection")
        .objects("req:doubt", "inf:route-a")
        .statement("req:evidence", "proposition")
        .step("inf:route-b", "all", &["req:evidence"], "req:i-exist");
    let change = design.change(&["req:thought"]);
    let route = row(&change, "inf:route-a");
    assert_eq!(route["conclusion_was"], "contested");
    assert_eq!(route["conclusion_reads"], "unsupported");
    assert_eq!(route["untouched_routes"], json!(["inf:route-b"]));

    let objected = Design::new()
        .given("req:walking", "objection")
        .given("req:sensation", "proposition")
        .statement("req:reply", "reply")
        .step("inf:reply", "all", &["req:sensation"], "req:reply")
        .objects("req:walking", "req:claim")
        .objects("req:reply", "req:walking")
        .given("req:claim", "proposition")
        .statement("req:above", "proposition")
        .step("inf:above", "all", &["req:claim"], "req:above");
    // The reply that is lost shows the objection false no more, and disputes it still.
    let change = objected.change(&["req:sensation"]);
    assert_eq!(
        change["objections_returning"],
        json!([{
            "objection": "req:walking",
            "answered_by": "req:reply",
            "against": ["req:claim"],
            "now": "stands",
            "why": "req:reply answered it, and the change takes req:reply away: it stands again against req:claim",
            "distance": 3,
        }])
    );
    // What rests on the claim it attacks is reached in turn.
    let above = row(&change, "inf:above");
    assert_eq!(
        (&above["distance"], &above["before"]),
        (&json!(3), &json!("holds"))
    );
    assert_ne!(above["conclusion_reads"], "still_supported");
}

/// reflow2: `a_check_resting_on_claims_that_lose_support_reads_stale`, the shape made by hand.
#[test]
fn a_check_goes_stale_with_the_setting_it_was_run_against() {
    let design = Design::new()
        .given("req:assessment", "proposition")
        .with(
            record::CONSTRAINT,
            "con:setting",
            props! { "statement_kind" => "proposition" },
        )
        .step("inf:setting", "all", &["req:assessment"], "con:setting")
        .with(
            record::VERIFICATION,
            "ver:test",
            props! { "status" => "passing" },
        )
        .link(
            link::CONSTRAINS,
            "con:setting",
            "ver:test",
            Properties::new(),
        );
    let stale = json!([{
        "check": "ver:test",
        "conditions": [{
            "id": "con:setting",
            "reads": "unsupported",
            "why": "unsupported: counted as no longer holding by this change",
        }],
    }]);
    assert_eq!(
        design.change(&["req:assessment"])["checks_gone_stale"],
        stale
    );
    // The setting itself, which no step takes up.
    assert_eq!(design.change(&["con:setting"])["checks_gone_stale"], stale);
    let withdrawn = design.withdrawn("ver:test").change(&["req:assessment"]);
    assert!(withdrawn.get("checks_gone_stale").is_none());
}

/// reflow2: `a_what_if_on_the_held_model_or_the_ruling_names_the_ruling_lost`.
#[test]
fn a_ruling_is_lost_with_itself_its_result_or_what_it_holds_under() {
    let held = |role: &str| props! { "role" => "assumed", "held_as" => role };
    let design = Design::new()
        .statement("req:h", "hypothesis")
        .given("con:model", "proposition")
        .given("con:unused-model", "proposition")
        .statement("req:prediction", "proposition")
        .statement("req:other", "proposition")
        .step("inf:predict", "all", &[], "req:prediction")
        .assumes("inf:predict", "req:h")
        .link(link::PREMISE_OF, "con:model", "inf:predict", held("model"))
        .step("inf:other", "all", &[], "req:other")
        .link(
            link::PREMISE_OF,
            "con:unused-model",
            "inf:other",
            held("model"),
        )
        .statement("req:result", "evidence")
        .documented("req:result", "art:report")
        .objects("req:result", "req:prediction")
        .decision("dec:ruling", "accepted")
        .concedes("dec:ruling", "req:result", None)
        .with(record::CONTRIBUTOR, "who:owner", Properties::new())
        .link(
            link::AUTHORED_BY,
            "dec:ruling",
            "who:owner",
            props! { "role" => "approver" },
        );
    for seed in ["con:model", "dec:ruling", "req:result"] {
        let change = design.change(&[seed]);
        let lost = &change["rulings_lost"][0];
        assert_eq!(lost["ruling"], "dec:ruling", "{seed}: {change:#}");
        assert_eq!(lost["result"], "req:result");
        assert_eq!(lost["against"], json!(["req:prediction"]));
        assert_eq!(lost["hypotheses"], json!(["req:h"]));
        assert_eq!(lost["taken"], json!([seed]));
    }
    let both = design.change(&["con:model", "dec:ruling"]);
    let taken = json!(["dec:ruling", "con:model"]);
    assert_eq!(both["rulings_lost"][0]["taken"], taken);
    let other = design.change(&["con:unused-model"]);
    assert!(other.get("rulings_lost").is_none(), "{other:#}");
    let withdrawn = design.withdrawn("dec:ruling").change(&["con:model"]);
    assert!(withdrawn.get("rulings_lost").is_none(), "{withdrawn:#}");
}

/// reflow2: `dropping_the_claimants_argument_returns_the_claim_to_open`.
#[test]
fn a_claim_is_open_again_once_its_claimants_argument_is_dropped() {
    let claimed = |design: Design, id: &str| {
        let says = props! { "statement_kind" => "proposition", "claimed_by" => "The mill" };
        design.with(record::REQUIREMENT, id, says)
    };
    let design = Design::new()
        .given("req:ground", "axiom")
        .statement("req:c", "conjecture");
    let design = claimed(claimed(design, "req:by-words"), "req:by-count")
        .step("inf:words", "all", &["req:by-words"], "req:c")
        .step("inf:count", "all", &["req:by-count", "req:ground"], "req:c");
    let both = design.change(&["req:by-words", "req:by-count"]);
    for step in ["inf:words", "inf:count"] {
        let row = row(&both, step);
        assert_eq!(row["conclusion_was"], "claimed");
        assert_eq!(row["conclusion_reads"], "open");
        assert!(row.get("claimed_by").is_none());
    }
    let one = design.change(&["req:by-count"]);
    let count = row(&one, "inf:count");
    assert_eq!(count["conclusion_reads"], "claimed");
    assert_eq!(count["claimed_by"], json!(["The mill"]));
}

/// reflow2: `a_broken_decision_names_every_requirement_it_governs` and
/// `losing_the_check_names_the_near_match_requirement`, their shapes made by hand.
#[test]
fn what_a_decision_governs_loses_its_reason_with_it() {
    let design = Design::new()
        .with(
            record::VERIFICATION,
            "ver:v",
            props! { "status" => "passing" },
        )
        .decision("dec:d", "accepted")
        .step("inf:d", "all", &["ver:v"], "dec:d")
        .need("req:governed", "accepted")
        .with(
            record::REQUIREMENT,
            "req:named",
            props! { "name" => "Named", "lineage" => "derived" },
        )
        .need("req:parked", "accepted")
        .need("req:dropped", "dropped")
        .need("req:gone", "accepted")
        .withdrawn("req:gone")
        .governed("req:governed", "dec:d", None)
        .governed("req:named", "dec:d", None)
        .governed("req:parked", "dec:d", Some("parks"))
        .governed("req:dropped", "dec:d", None)
        .governed("req:gone", "dec:d", None);
    let governed = json!([
        { "id": "req:governed", "lineage": "original" },
        { "id": "req:named", "name": "Named", "lineage": "derived" },
    ]);
    for (seed, reads) in [
        ("dec:d", "counted_lost"),
        ("ver:v", "accepted_without_a_holding_chain"),
    ] {
        let change = design.change(&[seed]);
        let lost = &change["reasons_to_exist_lost"];
        assert_eq!(lost.as_array().unwrap().len(), 1, "{change:#}");
        assert_eq!(lost[0]["decision_reads"], reads);
        assert_eq!(lost[0]["requirements"], governed);
    }
    let change = design.withdrawn("dec:d").change(&["ver:v"]);
    assert!(change.get("reasons_to_exist_lost").is_none(), "{change:#}");
}

/// reflow2: `satisfies_names_its_claim_and_the_verdict_reads_beside_the_edge`, the part about a change.
#[test]
fn a_link_loses_its_argument_with_the_claim_that_argues_for_it() {
    let design = Design::new()
        .given("req:seen", "proposition")
        .statement("req:it-does", "proposition")
        .step("inf:it-does", "all", &["req:seen"], "req:it-does")
        .need("req:need", "accepted")
        .need("req:dropped", "dropped")
        .with(record::CAPABILITY, "cap:f", Properties::new())
        .with(record::CAPABILITY, "cap:gone", Properties::new())
        .withdrawn("cap:gone")
        .argued("cap:f", "req:need", "req:it-does")
        .argued("cap:f", "req:dropped", "req:it-does")
        .argued("cap:gone", "req:need", "req:it-does")
        .link(
            link::DEPENDS_ON,
            "cap:f",
            "cap:gone",
            props! { "argued_by" => "req:nobody-wrote" },
        );
    for (seed, reads) in [("req:seen", "unsupported"), ("req:it-does", "counted_lost")] {
        assert_eq!(
            design.change(&[seed])["arguments_lost"],
            json!([{
                "edge_type": "SATISFIES",
                "from_id": "cap:f",
                "to_id": "req:need",
                "claim": "req:it-does",
                "claim_reads": reads,
            }]),
            "{seed}"
        );
    }
}

/// reflow2: `a_what_if_on_one_side_reaches_the_other`.
#[test]
fn what_is_equivalent_to_something_touched_is_named_either_way_round() {
    let design = Design::new()
        .statement("req:one", "conjecture")
        .statement("req:two", "conjecture")
        .statement("req:three", "conjecture")
        .given("req:shown", "proposition")
        .equivalent("req:one", "req:two", Some("req:shown"))
        .equivalent("req:three", "req:one", None);
    let reached = |design: &Design, seed: &str| -> Vec<(String, String)> {
        let change = design.change(&[seed]);
        let all = change["equivalents_reached"].as_array().cloned();
        let text = |v: &Json| v.as_str().unwrap().to_string();
        all.into_iter()
            .flatten()
            .map(|e| (text(&e["to"]), text(&e["reads"])))
            .collect()
    };
    let pair = |to: &str, reads: &str| (to.to_string(), reads.to_string());
    let both = [pair("req:three", "asserted"), pair("req:two", "holds")];
    assert_eq!(reached(&design, "req:one"), both);
    assert_eq!(reached(&design, "req:two"), [pair("req:one", "holds")]);
    let withdrawn = design.withdrawn("req:three");
    assert_eq!(reached(&withdrawn, "req:one"), [pair("req:two", "holds")]);
}

/// The second named difference from reflow2, in a change.
#[test]
fn a_change_reaches_no_withdrawn_step_and_no_withdrawn_reply_had_answered() {
    let design = Design::new()
        .given("req:a", "axiom")
        .statement("req:b", "lemma")
        .statement("req:c", "lemma")
        .step("inf:b", "all", &["req:a"], "req:b")
        .step("inf:c", "all", &["req:a"], "req:c")
        .withdrawn("inf:b");
    let change = design.change(&["req:a"]);
    assert_eq!(told(&change), [("inf:c", "unsupported", "unsupported", 1)]);
    assert_eq!(design.change(&["inf:b"]), json!({}));

    // Two replies answer the objection. Both lost, it comes back, to the one that stands.
    let design = Design::new()
        .given("req:claim", "proposition")
        .given("req:o", "proposition")
        .given("req:reply-1", "proposition")
        .given("req:reply-2", "proposition")
        .objects("req:o", "req:claim")
        .objects("req:reply-1", "req:o")
        .objects("req:reply-2", "req:o");
    let by = |design: &Design| {
        let change = design.change(&["req:reply-1", "req:reply-2"]);
        change["objections_returning"][0]["answered_by"].clone()
    };
    assert_eq!(by(&design), "req:reply-1");
    assert_eq!(by(&design.withdrawn("req:reply-1")), "req:reply-2");
}

#[test]
fn a_change_that_touches_no_reasoning_answers_nothing() {
    let design = Design::new()
        .given("req:a", "axiom")
        .statement("req:b", "lemma")
        .step("inf:b", "all", &["req:a"], "req:b")
        .with(record::COMPONENT, "cmp:x", Properties::new());
    for seed in ["cmp:x", "req:b", "nobody"] {
        assert_eq!(design.change(&[seed]), json!({}), "{seed}");
    }
    assert_eq!(design.change(&[]), json!({}));
}
