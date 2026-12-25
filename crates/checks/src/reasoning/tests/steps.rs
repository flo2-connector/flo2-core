//! What a step yields beside its rule: its lines, its cases, its generalization, its independence, its periods.

use graph::{Properties, props};
use schema::names::{link, record};

use super::super::rules::Truth::{Fails, Holds, Unknown};
use super::{Design, list, premise};

#[test]
fn a_step_reads_by_its_rule() {
    let design = |rule: &str| {
        Design::new()
            .given("req:yes", "proposition")
            .statement("req:open", "proposition")
            .statement("req:c", "proposition")
            .step("inf:s", rule, &["req:yes", "req:open"], "req:c")
    };
    assert_eq!(design("all").reads("inf:s").verdict, Unknown);
    assert_eq!(design("any").reads("inf:s").verdict, Holds);
    let odd = design("some").reads("inf:s");
    assert_eq!(odd.verdict, Unknown);
    assert!(odd.note.unwrap().contains("`some` is not one of"));
    let step = design("all").reads("inf:s");
    assert_eq!((step.holding, step.failing, step.unknown), (1, 0, 1));
    assert!(design("all").ask(|r| r.step("req:c").unwrap().is_none()));
}

/// reflow2: `a_step_can_say_it_is_not_an_inference`.
#[test]
fn an_immediate_grasp_holds_on_no_premise() {
    let design = Design::new().statement("req:i-exist", "proposition").step(
        "inf:grasped",
        "immediate",
        &[],
        "req:i-exist",
    );
    assert_eq!(design.truth("req:i-exist"), Holds);
    assert!(design.why("inf:grasped").contains("not an inference"));
    let doubted = design
        .statement("req:doubt", "objection")
        .objects("req:doubt", "inf:grasped");
    assert_eq!(doubted.reads("inf:grasped").objected, Some("contested"));
    let empty = Design::new()
        .statement("req:c", "proposition")
        .step("inf:s", "all", &[], "req:c");
    assert_eq!(empty.reads("inf:s").verdict, Unknown);
}

#[test]
fn a_claim_on_several_lines_holds_under_any_one_of_them() {
    let design = Design::new()
        .statement("req:h1", "hypothesis")
        .statement("req:h2", "hypothesis")
        .statement("req:c", "proposition")
        .step("inf:one", "all", &["req:h1"], "req:c")
        .step("inf:two", "all", &["req:h2"], "req:c");
    let read = design.ask(|r| r.truth("req:c").unwrap());
    assert_eq!(read.served_lines().len(), 2);
    assert!(read.why.contains("it holds on 2 lines"));
    // A line that needs nothing is the only minimal one.
    let outright = design
        .given("req:a", "axiom")
        .step("inf:three", "all", &["req:a"], "req:c");
    assert!(outright.under("req:c").is_empty());
    assert!(outright.ask(|r| r.truth("req:c").unwrap().served_lines().is_empty()));
}

#[test]
fn a_case_split_holds_only_while_its_cases_are_declared_exhaustive() {
    let split = |says: Properties| {
        Design::new()
            .given("req:a", "axiom")
            .statement("req:odd", "hypothesis")
            .statement("req:even", "hypothesis")
            .given("req:covers", "proposition")
            .statement("req:perhaps", "proposition")
            .statement("req:c", "theorem")
            .step_saying("inf:s", says, &["req:a"], "req:c")
            .assumes("inf:s", "req:odd")
            .assumes("inf:s", "req:even")
    };
    let cases = || props! { "cases" => list(&["req:odd", "req:even"]) };
    let bare = split(cases()).reads("inf:s");
    assert_eq!(bare.verdict, Unknown);
    assert!(!bare.cases.unwrap().declared);
    let by = |id: &str| {
        let mut says = cases();
        says.insert("cases_exhaustive".to_string(), id.into());
        split(says)
    };
    let declared = by("req:covers");
    assert_eq!(declared.truth("req:c"), Holds);
    assert!(declared.under("req:c").is_empty());
    let step = by("req:perhaps").reads("inf:s");
    assert_eq!(step.verdict, Unknown);
    assert!(
        step.note
            .unwrap()
            .contains("only while its cases are exhaustive")
    );
}

#[test]
fn a_step_holds_only_while_the_record_of_its_rule_does() {
    let ruled = |kind: &str| {
        Design::new()
            .given("req:a", "axiom")
            .statement("req:rule", kind)
            .statement("req:c", "theorem")
            .step_saying(
                "inf:s",
                props! { "rule_node" => "req:rule" },
                &["req:a"],
                "req:c",
            )
    };
    assert_eq!(ruled("method_rule").reads("inf:s").verdict, Holds);
    let step = ruled("proposition").reads("inf:s");
    assert_eq!(step.verdict, Unknown);
    assert_eq!(step.rule_node.unwrap().truth, Unknown);
    assert!(step.contested_by.is_empty());
}

#[test]
fn a_generalization_fails_over_a_variable_something_beneath_it_fixes() {
    let over = |premise: Properties| {
        Design::new()
            .with(record::REQUIREMENT, "req:p", premise)
            .statement("req:c", "theorem")
            .step_saying(
                "inf:s",
                props! { "generalizes_over" => "n" },
                &["req:p"],
                "req:c",
            )
    };
    let given = || props! { "statement_kind" => "axiom", "variables" => "n" };
    let step = over(given()).reads("inf:s");
    assert_eq!(step.verdict, Holds);
    assert_eq!(step.generalization.unwrap().mentioned_by, ["req:p"]);
    let fixed = props! { "statement_kind" => "axiom", "fixes" => "n = 40" };
    let step = over(fixed).reads("inf:s");
    assert_eq!(step.verdict, Unknown);
    assert!(step.note.unwrap().contains("req:p fixes n = 40"));
    // An open assumption that does not say its variables leaves it untold.
    let open = over(given())
        .statement("req:h", "proposition")
        .assumes("inf:s", "req:h");
    let g = open.reads("inf:s").generalization.unwrap();
    assert_eq!(g.undeclared_open_assumptions, ["req:h"]);
    assert!(!g.holds);
}

/// What is derived under a supposition that reads refuted outside the argument is no live support, and an objection
/// derived under one no longer counts.
#[test]
fn a_refuted_supposition_holds_nothing_up() {
    let design = Design::new()
        .statement("req:s", "proposition")
        .given("req:against", "proposition")
        .objects("req:against", "req:s")
        .statement("req:c", "proposition")
        .step("inf:s", "all", &[], "req:c")
        .assumes("inf:s", "req:s")
        .given("req:target", "proposition")
        .objects("req:c", "req:target");
    let step = design.reads("inf:s");
    assert_eq!(step.rests_on_refuted_suppositions, ["req:s"]);
    assert!(design.why("req:c").contains("refuted supposition(s) req:s"));
    assert_eq!(design.against("req:target")[0].standing, "answered");
    assert_eq!(design.truth("req:target"), Holds);
}

/// reflow2: `two_gettier_cases_resting_on_both_of_gettiers_points_are_not_independent` and
/// `the_heat_proofs_share_only_the_theorems_own_setting`.
#[test]
fn two_lines_that_share_a_premise_are_not_independent() {
    let lines = |except: &[&str]| {
        Design::new()
            .given("req:setting", "proposition")
            .given("req:shared", "proposition")
            .given("req:own", "proposition")
            .statement("req:l1", "lemma")
            .statement("req:l2", "lemma")
            .statement("req:c", "theorem")
            .step("inf:l1", "all", &["req:shared"], "req:l1")
            .step("inf:l2", "all", &["req:shared", "req:own"], "req:l2")
            .step("inf:one", "all", &["req:l1", "req:setting"], "req:c")
            .step_saying(
                "inf:two",
                props! {
                    "independent_of" => list(&["inf:one", "inf:none"]),
                    "independent_except" => list(except),
                },
                &["req:l2", "req:setting"],
                "req:c",
            )
    };
    let read = lines(&[]).reads("inf:two").independence;
    assert_eq!(read[0].of, "inf:none");
    assert!(!read[0].holds && read[0].why.contains("no second line"));
    assert!(!read[1].holds);
    assert_eq!(read[1].shared_premises, ["req:shared"]);
    assert_eq!(read[1].shared_setting, ["req:setting"]);
    assert!(read[1].shared_steps.is_empty());
    let read = lines(&["req:shared"]).reads("inf:two").independence;
    assert!(read[1].holds, "{}", read[1].why);
    assert_eq!(read[1].shares_named, ["req:shared"]);
}

#[test]
fn a_step_whose_premise_is_equivalent_to_its_conclusion_is_flagged_and_still_reads_by_its_rule() {
    let design = Design::new()
        .given("req:a", "proposition")
        .statement("req:b", "proposition")
        .statement("req:c", "proposition")
        .step("inf:s", "all", &["req:a"], "req:c")
        .link(
            link::EQUIVALENT_TO,
            "req:a",
            "req:b",
            props! { "by" => "req:iff" },
        )
        .link(link::EQUIVALENT_TO, "req:c", "req:b", Properties::new());
    let step = design.reads("inf:s");
    assert_eq!(step.verdict, Holds);
    assert!(step.circular.unwrap().contains("recorded equivalent"));
    let formula = Design::new()
        .with(
            record::REQUIREMENT,
            "req:a",
            props! { "taken_as_given" => true, "same_formula_as" => "req:c" },
        )
        .statement("req:c", "proposition")
        .step("inf:s", "all", &["req:a"], "req:c");
    assert!(
        formula
            .reads("inf:s")
            .circular
            .unwrap()
            .contains("same formula")
    );
}

/// reflow2: `kempes_proof_reads_withdrawn_with_its_period_and_what_withdrew_it`.
#[test]
fn a_proof_accepted_for_a_period_reads_withdrawn_with_what_withdrew_it() {
    let design = Design::new()
        .given("req:a", "axiom")
        .statement("req:c", "theorem")
        .step("inf:s", "all", &["req:a"], "req:c")
        .given("req:against", "proposition")
        .objects("req:against", "inf:s")
        .with(
            record::TEMPORAL_FACT,
            "fact:accepted",
            props! { "fact_type" => "status", "name" => "accepted",
            "valid_from" => "1879", "valid_to" => "1890" },
        )
        .link(
            link::HAS_TEMPORAL_FACT,
            "inf:s",
            "fact:accepted",
            Properties::new(),
        );
    let step = design.reads("inf:s");
    assert_eq!(step.verdict, Fails);
    assert_eq!(step.status_over_time.len(), 1);
    let withdrawn = step.withdrawn.unwrap();
    assert_eq!(withdrawn.held, "1879–1890");
    assert_eq!(withdrawn.withdrawn_by, ["req:against"]);
    assert!(
        withdrawn
            .why
            .starts_with("withdrawn: it held 1879–1890 (accepted)")
    );
}

/// How often a step uses a premise, and who claims the step, are read back.
#[test]
fn a_step_reads_back_its_uses_and_who_claims_it() {
    let design = Design::new()
        .given("req:a", "axiom")
        .statement("req:c", "theorem")
        .step_saying(
            "inf:s",
            props! { "claimed_by" => " A party " },
            &[],
            "req:c",
        )
        .link(link::PREMISE_OF, "req:a", "inf:s", props! { "uses" => 3 });
    let step = design.reads("inf:s");
    assert_eq!(step.claimed_by.as_deref(), Some("A party"));
    assert_eq!(premise(&step, "req:a").uses, Some(3));
}

/// What a record that is lost holds up reads unsupported, never false, and the design itself reads as before.
#[test]
fn a_lost_premise_leaves_its_claim_unsupported() {
    let design = Design::new()
        .given("req:a", "axiom")
        .statement("req:c", "theorem")
        .step("inf:s", "all", &["req:a"], "req:c");
    let lost = ["req:a".to_string()].into();
    design.ask(|r| {
        assert_eq!(r.truth("req:c").unwrap().truth, Holds);
        assert_eq!(r.truth_losing("req:c", &lost).unwrap().truth, Unknown);
        assert_eq!(r.truth("req:c").unwrap().truth, Holds);
        let steps = r.steps_under("inf:s").unwrap();
        assert_eq!(steps.into_iter().collect::<Vec<_>>(), ["inf:s"]);
    });
}
