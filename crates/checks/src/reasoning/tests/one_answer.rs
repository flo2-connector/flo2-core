//! What a whole design owes on its reasoning is what every other read says of the same records: the premises that cite no
//! source and the bridges are those `reasoning_report` lists, and the claims shown and not proven are those whose own
//! record reads `shown`, as `get_node` serves it.
//!
//! The debt works each out in a quicker way, over all of the steps at once. A rule changed in one of the two and not in
//! the other gives two answers to one question, as both did until 2027-01-02, so they are compared here on designs made
//! for where they parted and on every design reflow2 was captured on.

use std::collections::BTreeSet;

use graph::stand_in::StandInReader;
use graph::{Properties, props};
use schema::names::record;
use serde_json::Value as Json;
use views::stand_in::StandInKept;

use super::super::Reasoning;
use super::super::debt::{LIST_CAP, ReasoningDebt};
use super::super::outside::TheDesign;
use super::super::proof::ProofStatus;
use super::super::says;
use super::Design;
use super::captured::{captured, design};
use crate::reports::reasoning_report::{Asked, MAX_LIMIT, reasoning_report};

fn by_a_checker() -> Properties {
    props! { "rule" => "all", "confirmed_how" => "checker", "confirmed_by" => "a checker" }
}

/// What the reads of one design say, each list whole and in order of id.
///
/// Two kinds of premise that cite no source are listed by one of the two and not by the other, as in reflow2: a piece of
/// evidence no source documents is an unverified citation in the debt and uncited in the report, and a step that is
/// itself a premise is uncited in the debt and is a claim, and no premise, in the report.
#[derive(Debug)]
struct Said {
    debt: ReasoningDebt,
    /// As the debt would list them: the report's, without the evidence and with the steps.
    uncited: Vec<String>,
    evidence_the_report_lists: usize,
    steps_the_debt_lists: usize,
    bridges: Vec<String>,
    /// The claims whose own record reads `shown`.
    shown: Vec<String>,
    /// The claims the report reads `shown`.
    shown_in_the_report: Vec<String>,
}

/// What they say of it; none for a design that holds no step that stands.
fn said_of(design: &StandInReader) -> Option<Said> {
    let withdrawn_by = kinds::common::definitions::withdrawn_definition();
    let kept = StandInKept::over(design).with_withdrawn_by(withdrawn_by);
    let outside = TheDesign::of(design, Some(&kept));
    let r = Reasoning::of(design, Some(&kept), &outside).unwrap();
    let debt = r.debt().unwrap()?.clone();
    let mut shown = Vec::new();
    for claim in &r.steps().unwrap().conclusions {
        let proof = r.proof(claim, &r.truth(claim).unwrap()).unwrap();
        if proof.is_some_and(|p| p.status == ProofStatus::Shown) {
            shown.push(claim.clone());
        }
    }
    let asked = Asked {
        limit: Some(MAX_LIMIT),
        ..Asked::default()
    };
    let report = reasoning_report(design, &kept, asked).unwrap().unwrap();
    let report = serde_json::to_value(report).unwrap();
    assert_eq!(report["capped"], false);
    let ids = |of: &Json| -> Vec<String> {
        let listed = of.as_array().into_iter().flatten();
        listed.map(|id| id.as_str().unwrap().to_string()).collect()
    };
    let claims = report["claims"].as_array().unwrap().iter();
    let read_shown = claims.filter(|c| c["proof_status"] == "shown");
    let shown_in_the_report: BTreeSet<String> = read_shown
        .map(|c| c["id"].as_str().unwrap().to_string())
        .collect();
    let mut uncited: BTreeSet<String> = ids(&report["uncited_premises"]).into_iter().collect();
    let in_the_report = uncited.len();
    uncited.retain(|id| !says::is_evidence(&r.held(id).unwrap().unwrap().properties));
    let evidence_the_report_lists = in_the_report - uncited.len();
    let steps = r.steps().unwrap();
    let relied_on = steps.all.iter().flat_map(|s| &s.premises);
    for premise in relied_on.filter(|p| !p.assumed) {
        let id = &premise.id;
        if r.get(record::INFERENCE, id).unwrap().is_some()
            && steps.concluding(id).is_empty()
            && !r.counts_nowhere(id).unwrap()
            && !r.cites_a_source(id).unwrap()
        {
            uncited.insert(id.clone());
        }
    }
    Some(Said {
        debt,
        steps_the_debt_lists: uncited.len() + evidence_the_report_lists - in_the_report,
        evidence_the_report_lists,
        uncited: uncited.into_iter().collect(),
        bridges: ids(&report["bridges"]),
        shown,
        shown_in_the_report: shown_in_the_report.into_iter().collect(),
    })
}

/// Where the debt says something else than the other reads do.
fn disagreements(said: &Said) -> Vec<String> {
    let first = |ids: &[String]| ids.iter().take(LIST_CAP).cloned().collect::<Vec<_>>();
    let mut apart = Vec::new();
    let debt = &said.debt;
    for (what, count, named, whole) in [
        (
            "uncited",
            debt.uncited_premises,
            &debt.uncited_premise_ids,
            &said.uncited,
        ),
        ("bridges", debt.bridges, &debt.bridge_ids, &said.bridges),
        (
            "shown",
            debt.shown_not_proven,
            &debt.shown_not_proven_ids,
            &said.shown,
        ),
        (
            "shown in the report",
            debt.shown_not_proven,
            &debt.shown_not_proven_ids,
            &said.shown_in_the_report,
        ),
    ] {
        if count != whole.len() || *named != first(whole) {
            apart.push(format!(
                "{what}: the debt has {count} {named:?}, the other read {whole:?}"
            ));
        }
    }
    apart
}

/// A theorem by a confirmed step over a lemma with two proofs, one of which nobody confirmed, and a claim of another field
/// that rests on it through a bridge that cites no source.
fn two_proofs_and_a_bridge() -> Design {
    Design::new()
        .given("req:axiom", "axiom")
        .statement("req:lemma", "lemma")
        .statement("req:theorem", "theorem")
        .statement("req:models", "bridge")
        .statement("req:of-the-world", "proposition")
        .step("inf:from-the-source", "all", &["req:axiom"], "req:lemma")
        .step_saying("inf:checked", by_a_checker(), &["req:axiom"], "req:lemma")
        .step_saying("inf:theorem", by_a_checker(), &["req:lemma"], "req:theorem")
        .step_saying(
            "inf:through-the-bridge",
            by_a_checker(),
            &["req:theorem", "req:models"],
            "req:of-the-world",
        )
}

#[test]
fn a_bridge_is_counted_apart_and_a_proven_claim_is_not_counted_as_shown() {
    let said = said_of(&two_proofs_and_a_bridge().0).unwrap();
    assert!(disagreements(&said).is_empty(), "{said:#?}");
    let debt = &said.debt;
    assert_eq!((debt.uncited_premises, debt.shown_not_proven), (0, 0));
    assert_eq!(debt.bridge_ids, ["req:models"]);
    assert!(debt.bridges_mean.is_some());
    // The older proof is still one nobody confirmed, and it is what is owed.
    assert_eq!(debt.unconfirmed_step_ids, ["inf:from-the-source"]);
    assert!(
        debt.next()[0].contains(
            "1 unconfirmed step(s) of 4, 0 uncited premise(s), 0 claim(s) shown but not proven"
        ),
        "{:?}",
        debt.next()
    );
    // A bridge taken as given, or documented by a file, is one as before, and no stated foundation.
    let given = two_proofs_and_a_bridge().given("req:models", "bridge");
    let documented = two_proofs_and_a_bridge().documented("req:models", "art:paper");
    for design in [given, documented] {
        let said = said_of(&design.0).unwrap();
        assert!(disagreements(&said).is_empty(), "{said:#?}");
        assert_eq!((said.debt.bridges, said.debt.stated_foundations), (1, 1));
    }
}

/// A design with no bridge has no field for one.
#[test]
fn nothing_is_said_of_bridges_where_there_is_none() {
    let none = Design::new()
        .given("req:axiom", "axiom")
        .statement("req:lemma", "lemma")
        .step("inf:s", "all", &["req:axiom"], "req:lemma");
    let debt = serde_json::to_value(said_of(&none.0).unwrap().debt).unwrap();
    let fields = debt.as_object().unwrap().keys();
    let of_bridges: Vec<_> = fields.filter(|f| f.contains("bridge")).collect();
    assert!(of_bridges.is_empty(), "{of_bridges:?}");
}

/// Where a confirmed line stands beside an unconfirmed one, and the claim is shown all the same or is proven all the same.
#[test]
fn the_debt_reads_each_claim_as_its_own_record_does() {
    let lemma = || {
        Design::new()
            .given("req:axiom", "axiom")
            .statement("req:lemma", "lemma")
            .statement("req:theorem", "theorem")
            .step("inf:from-the-source", "all", &["req:axiom"], "req:lemma")
            .step_saying("inf:theorem", by_a_checker(), &["req:lemma"], "req:theorem")
    };
    let under_a_bridge = lemma().statement("req:models", "bridge").step_saying(
        "inf:through-the-bridge",
        by_a_checker(),
        &["req:axiom", "req:models"],
        "req:lemma",
    );
    let in_a_circle = lemma()
        .statement("req:other", "lemma")
        .step_saying("inf:round", by_a_checker(), &["req:other"], "req:lemma")
        .step_saying("inf:and-round", by_a_checker(), &["req:lemma"], "req:other");
    let over_an_unconfirmed_one = lemma()
        .statement("req:between", "lemma")
        .step("inf:between", "all", &["req:axiom"], "req:between")
        .step_saying("inf:checked", by_a_checker(), &["req:between"], "req:lemma");
    let confirmed_twice = lemma()
        .step_saying("inf:checked", by_a_checker(), &["req:axiom"], "req:lemma")
        .step("inf:theorem-too", "all", &["req:axiom"], "req:theorem");
    for (name, design, shown) in [
        (
            "nothing beside it",
            lemma(),
            &["req:lemma", "req:theorem"][..],
        ),
        (
            "under a bridge",
            under_a_bridge,
            &["req:lemma", "req:theorem"],
        ),
        (
            "in a circle",
            in_a_circle,
            &["req:lemma", "req:other", "req:theorem"],
        ),
        (
            "over an unconfirmed one",
            over_an_unconfirmed_one,
            &["req:between", "req:lemma", "req:theorem"],
        ),
        ("confirmed twice", confirmed_twice, &[]),
    ] {
        let said = said_of(&design.0).unwrap();
        assert!(disagreements(&said).is_empty(), "{name}: {said:#?}");
        assert_eq!(said.debt.shown_not_proven_ids, shown, "{name}");
    }
}

#[test]
fn the_debt_and_the_report_agree_on_every_design_reflow2_was_captured_on() {
    let (mut compared, mut uncited, mut bridges, mut shown) = (0, 0, 0, 0);
    let (mut evidence, mut steps) = (0, 0);
    let mut apart = Vec::new();
    for captured in captured() {
        let name = captured["name"].as_str().unwrap();
        let Some(said) = said_of(&design(&captured["export"]).0) else {
            continue;
        };
        compared += 1;
        uncited += said.uncited.len();
        bridges += said.bridges.len();
        shown += said.shown.len();
        evidence += said.evidence_the_report_lists;
        steps += said.steps_the_debt_lists;
        apart.extend(disagreements(&said).iter().map(|d| format!("{name} | {d}")));
    }
    assert!(
        apart.is_empty(),
        "{} apart:\n{}",
        apart.len(),
        apart.join("\n")
    );
    assert!(
        compared > 120 && uncited > 50 && bridges > 3 && shown > 100,
        "{compared} designs, {uncited} uncited, {bridges} bridges, {shown} shown"
    );
    // The two kinds that are still told apart: where neither is met any more, this test need not name them.
    assert!(evidence > 0 && steps > 0, "{evidence} and {steps}");
}
