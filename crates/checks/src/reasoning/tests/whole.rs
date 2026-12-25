//! What a whole design owes on its reasoning, on made-up designs: what is in no list, what each list holds whole, the
//! single points, and what a step delivers. That every value is reflow2's is held by `reflow2s_whole.rs`, and here two
//! quicker ways to an answer are held to the slower one that a single record is read by.

use std::collections::BTreeSet;

use graph::stand_in::StandInReader;
use graph::{Properties, Reader, props};
use schema::names::{link, record};
use views::stand_in::StandInKept;

use super::super::Reasoning;
use super::super::debt::{LIST_CAP, ReasoningDebt};
use super::super::delivered::{ComesDownTo, Delivered, Through};
use super::super::outside::TheDesign;
use super::super::proof::ProofStatus;
use super::Design;
use super::captured::{captured, design};
use super::delivery::built;
use crate::gaps::delivery::Deliveries;

fn debt(design: &Design) -> ReasoningDebt {
    design.ask(|r| r.debt().unwrap().expect("a step stands").clone())
}

/// Every id the debt, its lines and the three findings name.
fn all_said(design: &Design) -> String {
    design.ask(|r| {
        let mut said = serde_json::to_string(&r.debt().unwrap()).unwrap();
        said += &r.debt().unwrap().unwrap().next().join("\n");
        let mut findings = r.reasoning_not_as_stated().unwrap();
        findings.extend(r.conclusion_does_not_follow().unwrap());
        findings.extend(r.unconfirmed_reasoning().unwrap());
        said + &format!("{findings:?}{:?}", r.single_points().unwrap())
    })
}

#[test]
fn nothing_is_said_where_no_step_stands() {
    let none = Design::new()
        .given("req:a", "axiom")
        .decision("dec:a", "accepted");
    let withdrawn = none
        .clone()
        .statement("req:c", "theorem")
        .step("inf:s", "all", &["req:a"], "req:c")
        .withdrawn("inf:s");
    for design in [none, withdrawn] {
        design.ask(|r| {
            assert!(r.debt().unwrap().is_none());
            assert!(r.reasoning_not_as_stated().unwrap().is_empty());
            assert!(r.conclusion_does_not_follow().unwrap().is_none());
            assert!(r.unconfirmed_reasoning().unwrap().is_none());
            assert!(r.single_points().unwrap().is_empty());
        });
    }
}

/// A design in which everything there is to list is listed once, by a name of its own.
fn owes_everything() -> Design {
    let confirmed = || props! { "rule" => "all", "confirmed_how" => "person" };
    let cited = props! { "statement_kind" => "theorem", "taken_as_given" => true };
    Design::new()
        .given("req:given", "axiom")
        .statement("req:uncited", "proposition")
        .with(record::REQUIREMENT, "req:cited", cited)
        .statement("req:shown", "theorem")
        .step("inf:unconfirmed", "all", &["req:given"], "req:shown")
        .statement("req:conditional", "theorem")
        .step_saying("inf:over-a-citation", confirmed(), &["req:cited"], "req:conditional")
        .statement("req:hypothesis", "hypothesis")
        .statement("req:under", "theorem")
        .step_saying("inf:assuming", confirmed(), &["req:given"], "req:under")
        .assumes("inf:assuming", "req:hypothesis")
        .statement("req:by-cases", "theorem")
        .step_saying(
            "inf:cases",
            props! { "rule" => "all", "confirmed_how" => "person", "cases" => super::list(&["one", "other"]) },
            &["req:given"],
            "req:by-cases",
        )
        .statement("req:falsum", "falsum")
        .step_saying("inf:falsum", confirmed(), &["req:given"], "req:falsum")
        .decision("dec:kept", "accepted")
        .step_saying("inf:kept", confirmed(), &["req:uncited"], "dec:kept")
}

#[test]
fn each_thing_owed_is_in_its_own_list() {
    let owed = debt(&owes_everything());
    assert_eq!(owed.steps, 6);
    assert_eq!(owed.unconfirmed_step_ids, ["inf:unconfirmed"]);
    assert_eq!(owed.uncited_premise_ids, ["req:uncited"]);
    assert_eq!(owed.shown_not_proven_ids, ["req:shown"]);
    assert_eq!(owed.stated_foundations, 2);
    assert_eq!(owed.unverified_citation_ids, ["req:cited"]);
    assert_eq!(owed.undischarged_assumption_ids, ["req:hypothesis"]);
    assert_eq!(owed.cases_not_declared_exhaustive_ids, ["inf:cases"]);
    assert_eq!(owed.inconsistency_ids, ["req:falsum"]);
    assert_eq!(owed.decision_without_a_holding_chain_ids, ["dec:kept"]);
    assert_eq!(owed.next().len(), 3);
    assert!(owed.is_owed());
    // The one accepted decision no line holds is the one conclusion that claims too much.
    let finding = owes_everything().ask(|r| r.conclusion_does_not_follow().unwrap().unwrap());
    assert_eq!(finding.affected_ids, ["dec:kept", "inf:kept"]);
}

/// The second named difference: what was withdrawn, or is a requirement marked dropped, is named by nothing here.
#[test]
fn what_is_withdrawn_or_dropped_is_owed_nothing() {
    let whole = owes_everything();
    let lost = [
        "req:uncited",
        "req:cited",
        "req:hypothesis",
        "inf:cases",
        "req:falsum",
        "inf:unconfirmed",
        "dec:kept",
    ];
    for id in lost {
        assert!(all_said(&whole).contains(&format!("{id}\"")), "{id}");
        let without = whole.clone().withdrawn(id);
        assert!(!all_said(&without).contains(&format!("{id}\"")), "{id}");
    }
    let dropped = whole.with(
        record::REQUIREMENT,
        "req:uncited",
        props! { "statement_kind" => "proposition", "status" => "dropped" },
    );
    assert_eq!(debt(&dropped).uncited_premises, 0, "{:?}", debt(&dropped));
}

#[test]
fn a_list_names_the_first_twenty_and_the_count_is_whole() {
    let mut design = Design::new().given("req:g", "axiom");
    for i in 0..LIST_CAP + 5 {
        let claim = format!("req:c{i:02}");
        design = design.statement(&claim, "theorem").step(
            &format!("inf:s{i:02}"),
            "all",
            &["req:g"],
            &claim,
        );
    }
    let owed = debt(&design);
    assert_eq!(owed.unconfirmed_steps, LIST_CAP + 5);
    assert_eq!(owed.shown_not_proven, LIST_CAP + 5);
    assert_eq!(owed.unconfirmed_step_ids.len(), LIST_CAP);
    assert_eq!(owed.unconfirmed_step_ids[LIST_CAP - 1], "inf:s19");
}

/// The debt finds what is shown, and the findings what only restates its conclusion, by passes over all of the steps.
/// Each is what the record says when it is read alone, on every design reflow2 was captured on.
#[test]
fn a_pass_over_all_the_steps_finds_what_each_record_says_of_itself() {
    let (mut shown_in_all, mut circular_in_all) = (0, 0);
    for captured in captured() {
        let name = captured["name"].as_str().unwrap();
        let design = design(&captured["export"]).0;
        let withdrawn_by = kinds::common::definitions::view_definitions().withdrawn;
        let kept = StandInKept::over(&design).with_withdrawn_by(withdrawn_by);
        let outside = TheDesign::of(&design, Some(&kept));
        let r = Reasoning::of(&design, Some(&kept), &outside).unwrap();
        let steps = r.steps().unwrap();
        let mut shown = Vec::new();
        for claim in &steps.conclusions {
            let proof = r.proof(claim, &r.truth(claim).unwrap()).unwrap();
            if proof.is_some_and(|p| p.status == ProofStatus::Shown) {
                shown.push(claim.clone());
            }
        }
        if let Some(debt) = r.debt().unwrap() {
            assert_eq!(debt.shown_not_proven, shown.len(), "{name}");
            shown.truncate(LIST_CAP);
            assert_eq!(debt.shown_not_proven_ids, shown, "{name}");
        }
        shown_in_all += shown.len();
        let mut one_by_one = Vec::new();
        for step in &steps.all {
            let why = r.circularity_of(&step.id).unwrap();
            one_by_one.extend(why.map(|why| (step.id.clone(), why)));
        }
        let circular = r.circular_steps().unwrap().into_iter();
        let circular: Vec<_> = circular.map(|c| (c.step, c.why)).collect();
        assert_eq!(circular, one_by_one, "{name}");
        circular_in_all += circular.len();
    }
    assert!(shown_in_all > 100, "{shown_in_all}");
    assert!(circular_in_all > 3, "{circular_in_all}");
}

/// The record named and the claim that falls with it, for each single point.
fn points(design: &Design) -> Vec<Vec<String>> {
    let found = design.ask(|r| r.single_points().unwrap());
    found.into_iter().map(|d| d.affected_ids).collect()
}

/// Two lines to `req:top`, both resting on `req:shared`, which rests on `req:under`.
fn two_lines_on_one() -> Design {
    Design::new()
        .given("req:g", "axiom")
        .statement("req:under", "lemma")
        .statement("req:shared", "lemma")
        .statement("req:one", "lemma")
        .statement("req:top", "theorem")
        .step("inf:under", "all", &["req:g"], "req:under")
        .step("inf:shared", "all", &["req:under"], "req:shared")
        .step("inf:one", "all", &["req:shared"], "req:one")
        .step("inf:a", "all", &["req:one"], "req:top")
        .step("inf:b", "all", &["req:shared", "req:g"], "req:top")
}

#[test]
fn a_single_point_is_the_nearest_record_that_every_line_rests_on() {
    let design = two_lines_on_one();
    assert_eq!(points(&design), [["req:shared", "req:top"]]);
    // A third line that does not rest on it, and the claim no longer falls with it. What is taken as given is the
    // foundation of all three and is not named.
    let third = design.clone().step("inf:c", "all", &["req:g"], "req:top");
    assert!(points(&third).is_empty());
    // Where the shared record has another line of its own, what lies beneath one of them is no point either.
    let twice = design
        .clone()
        .step("inf:shared-too", "all", &["req:g"], "req:shared");
    assert_eq!(points(&twice), [["req:shared", "req:top"]]);
    // A line that was withdrawn is no line.
    assert!(points(&design.withdrawn("inf:a")).is_empty());
}

/// Two claims that rest on each other, each with a line of its own besides: neither lies nearer than the other, and the
/// walks come to an end.
#[test]
fn of_two_records_beneath_each_other_neither_is_the_nearest() {
    let design = Design::new()
        .given("req:g", "axiom")
        .statement("req:p", "lemma")
        .statement("req:q", "lemma")
        .statement("req:top", "theorem")
        .step("inf:p", "all", &["req:g"], "req:p")
        .step("inf:q", "all", &["req:p"], "req:q")
        .step("inf:p-too", "all", &["req:q"], "req:p")
        .step("inf:q-too", "all", &["req:g"], "req:q")
        .step("inf:a", "all", &["req:p", "req:q"], "req:top")
        .step("inf:b", "all", &["req:q", "req:p"], "req:top");
    let of_the_top: Vec<_> = points(&design)
        .into_iter()
        .filter(|p| p[1] == "req:top")
        .collect();
    assert!(of_the_top.is_empty(), "{of_the_top:?}");
}

/// What delivers a requirement is told apart by its way, and what it comes down to is read through every step and piece.
#[test]
fn what_a_step_delivers_comes_down_to_the_functions_and_checks_beneath_it() {
    let design = Design::new()
        .need("req:by-hand", "accepted")
        .need("req:reasoned", "proposed")
        .need("req:whole", "proposed")
        .need("req:open", "proposed")
        .with(
            record::VERIFICATION,
            "ver:measured",
            props! { "status" => "passing" },
        )
        .step(
            "inf:s",
            "all",
            &["req:by-hand", "ver:measured"],
            "req:reasoned",
        )
        .link(
            link::DECOMPOSES,
            "req:reasoned",
            "req:whole",
            Properties::new(),
        );
    let design = built(design, "cap:made", "req:by-hand", "full");
    let by = |by: &str, through| Delivered {
        by: vec![by.to_string()],
        through,
    };
    design.ask(|r| {
        let delivered = |id: &str| r.delivered(id).unwrap();
        assert_eq!(
            delivered("req:by-hand"),
            Some(by("cap:made", Through::Functions))
        );
        assert_eq!(delivered("req:reasoned"), Some(by("inf:s", Through::Steps)));
        assert_eq!(
            delivered("req:whole"),
            Some(by("req:reasoned", Through::Pieces))
        );
        assert_eq!(delivered("req:open"), None);
        assert!(r.is_concluded("req:reasoned").unwrap());
        assert!(!r.is_concluded("req:whole").unwrap());
        // The accepted one awaits no word, and the open one is not delivered.
        let awaiting = r.delivered_and_awaiting_word().unwrap();
        let awaiting: Vec<_> = awaiting.into_iter().map(|(id, _)| id).collect();
        assert_eq!(awaiting, ["req:reasoned", "req:whole"]);
        let down = ComesDownTo {
            functions: BTreeSet::from(["cap:made".to_string()]),
            checks: BTreeSet::from(["ver:measured".to_string()]),
        };
        assert_eq!(r.comes_down_to("req:whole").unwrap(), down);
        assert_eq!(r.comes_down_to("req:open").unwrap(), ComesDownTo::default());
    });
}

/// With its steps left out, every requirement of every design reflow2 was captured on is delivered or not as the reports
/// read it today.
#[test]
fn delivery_with_no_step_is_what_the_reports_read_now() {
    let (mut compared, mut delivered) = (0, 0);
    for mut captured in captured() {
        let nodes = captured["export"]["nodes"].as_array_mut().unwrap();
        nodes.retain(|n| n["node_type"] != record::INFERENCE);
        let of_a_step = [link::PREMISE_OF, link::CONCLUDES];
        let edges = captured["export"]["edges"].as_array_mut().unwrap();
        edges.retain(|e| !of_a_step.contains(&e["edge_type"].as_str().unwrap()));
        let design: StandInReader = design(&captured["export"]).0;
        let outside = TheDesign::of(&design, None);
        let r = Reasoning::of(&design, None, &outside).unwrap();
        let deliveries = Deliveries::of(&design, None);
        for need in design.records_of_type(record::REQUIREMENT).unwrap() {
            let id = need.unwrap().id;
            let ours = r.delivered(&id).unwrap();
            assert_eq!(
                ours.is_some(),
                deliveries.is_delivered(&id).unwrap(),
                "{id}"
            );
            compared += 1;
            delivered += usize::from(ours.is_some());
        }
    }
    assert!(
        compared > 1_000 && delivered > 0,
        "{delivered} of {compared}"
    );
}
