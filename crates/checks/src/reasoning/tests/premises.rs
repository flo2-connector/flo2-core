//! What a record of each kind reads as a premise.

use graph::{Properties, props};
use schema::names::{link, record};

use super::super::rules::Truth::{Fails, Holds, Unknown};
use super::{Design, list, premise};

/// reflow2: `a_measured_standing_finding_holds_and_a_superseded_invalidated_or_forecast_one_does_not`.
#[test]
fn a_finding_holds_while_it_was_measured_and_stands() {
    let fact = |says: Properties| Design::new().with(record::TEMPORAL_FACT, "fact:f", says);
    for (says, reads, words) in [
        (props! { "basis" => "measured" }, Holds, "still stands"),
        (props! { "name" => "f" }, Holds, "its basis is unstated"),
        (props! { "basis" => "forecast" }, Unknown, "a forecast"),
        (props! { "basis" => "guessed" }, Unknown, "neither measured"),
        (props! { "valid_to" => "2026" }, Unknown, "valid_to 2026"),
    ] {
        let design = fact(says);
        assert_eq!(design.truth("fact:f"), reads, "{words}");
        assert!(design.why("fact:f").contains(words), "{words}");
    }
    let stale = fact(Properties::new())
        .with(record::CHANGE_EVENT, "chg:c", Properties::new())
        .link(link::INVALIDATES, "chg:c", "fact:f", Properties::new());
    assert_eq!(stale.truth("fact:f"), Unknown);
    assert!(stale.why("fact:f").starts_with("invalidated by chg:c"));
}

/// reflow2: `no_change_event_reads_false`.
#[test]
fn history_never_reads_false() {
    let design = Design::new()
        .with(record::CHANGE_EVENT, "chg:c", Properties::new())
        .given("req:reply", "reply")
        .objects("req:reply", "chg:c");
    assert_eq!(design.truth("chg:c"), Unknown);
    assert!(design.why("chg:c").contains("flo2-core computes no truth"));
}

/// reflow2: `an_accepted_decision_reads_its_acceptance_and_its_chain_side_by_side` and
/// `a_first_incomplete_chain_never_reads_as_the_decision_being_unsupported`.
#[test]
fn an_accepted_decision_holds_on_its_owners_word_beside_its_chain() {
    let design = Design::new()
        .decision("dec:d", "accepted")
        .with(
            record::TEMPORAL_FACT,
            "fact:f",
            props! { "basis" => "forecast" },
        )
        .step("inf:s", "all", &["fact:f"], "dec:d");
    assert_eq!(design.truth("dec:d"), Holds);
    let why = design.why("dec:d");
    assert!(why.contains("accepted") && why.contains("its chain unknown"));
    let chain = design.ask(|r| r.chain("dec:d").unwrap().unwrap());
    assert_eq!(chain.truth, Unknown);
    assert!(design.ask(|r| r.is_accepted_decision("dec:d").unwrap()));
    // Not accepted, it is its chain.
    assert_eq!(design.decision("dec:d", "proposed").truth("dec:d"), Unknown);
}

#[test]
fn a_decision_no_step_concludes_reads_by_its_status() {
    for (status, reads) in [
        ("accepted", Holds),
        ("rejected", Fails),
        ("superseded", Fails),
        ("proposed", Unknown),
        ("contested", Unknown),
    ] {
        let design = Design::new().decision("dec:d", status);
        assert_eq!(design.truth("dec:d"), reads, "{status}");
    }
    let open = Design::new().decision("dec:d", "contested");
    let by = open.ask(|r| r.truth("dec:d").unwrap().contested_by);
    assert_eq!(by.into_iter().collect::<Vec<_>>(), ["dec:d"]);
}

#[test]
fn a_constraint_holds_until_something_violates_it_or_its_budget_is_exceeded() {
    let limit = |spent: f64| {
        Design::new()
            .with(
                record::CONSTRAINT,
                "con:c",
                props! { "limit" => 10.0, "unit" => "kg", "direction" => "max" },
            )
            .with(record::COMPONENT, "comp:a", Properties::new())
            .link(
                link::CONSTRAINS,
                "con:c",
                "comp:a",
                props! { "contribution" => spent },
            )
    };
    assert_eq!(limit(4.0).truth("con:c"), Holds);
    assert_eq!(limit(14.0).truth("con:c"), Fails);
    assert_eq!(limit(14.0).why("con:c"), "its budget is exceeded");
    let broken = Design::new()
        .with(record::CONSTRAINT, "con:c", Properties::new())
        .with(record::COMPONENT, "comp:a", Properties::new());
    assert_eq!(broken.why("con:c"), "nothing records it violated");
    let broken = broken.link(link::VIOLATES, "comp:a", "con:c", Properties::new());
    assert_eq!(broken.truth("con:c"), Fails);
}

#[test]
fn a_cited_result_is_carried_as_unverified_until_a_pinned_source_documents_it() {
    let design = Design::new()
        .given("req:t", "theorem")
        .statement("req:c", "proposition")
        .step("inf:s", "all", &["req:t"], "req:c");
    let read = design.ask(|r| r.truth("req:c").unwrap());
    assert_eq!(read.truth, Holds);
    assert!(read.lightest().unverified.contains("req:t"));
    assert_eq!(design.reads("inf:s").holds_as, Some("conditional"));
    let read = design.documented("req:t", "art:paper");
    let step = read.reads("inf:s");
    assert_eq!((step.verdict, step.holds_as), (Holds, None));
    assert!(read.why("req:t").contains("art:paper"));
}

#[test]
fn evidence_supports_and_never_proves() {
    let design = Design::new()
        .with(
            record::REQUIREMENT,
            "req:e",
            props! { "statement_kind" => "evidence", "source_reliability" => "B" },
        )
        .documented("req:e", "art:report")
        .statement("req:c", "judgement")
        .step("inf:s", "all", &["req:e"], "req:c");
    let step = design.reads("inf:s");
    assert_eq!((step.verdict, step.holds_as), (Holds, Some("supported")));
    assert_eq!(step.rests_on_tests, ["req:e"]);
    assert!(design.why("req:c").contains("source reliability B"));
}

#[test]
fn a_bridge_and_a_hypothesis_are_carried_by_what_rests_on_them() {
    let design = Design::new()
        .statement("req:b", "bridge")
        .statement("req:h", "hypothesis")
        .statement("req:c", "proposition")
        .step("inf:s", "all", &["req:b", "req:h"], "req:c");
    let step = design.reads("inf:s");
    assert_eq!(step.rests_on_bridges, ["req:b"]);
    assert_eq!(step.assumes, ["req:h"]);
    assert_eq!(step.holds_as, Some("conditional"));
    assert_eq!(design.under("req:c"), ["req:h"]);
}

/// A reductio: the contradiction is false, and the step that rests on its following from the supposition holds.
#[test]
fn a_reductio_rests_on_the_contradiction_being_derived() {
    let design = Design::new()
        .given("req:axiom", "axiom")
        .statement("req:suppose", "proposition")
        .statement("req:falsum", "falsum")
        .statement("req:claim", "theorem")
        .step("inf:derive", "all", &["req:axiom"], "req:falsum")
        .assumes("inf:derive", "req:suppose")
        .step_saying(
            "inf:reductio",
            props! { "rule" => "all", "discharges" => "req:suppose" },
            &["req:falsum"],
            "req:claim",
        );
    assert_eq!(design.truth("req:falsum"), Fails);
    assert!(design.why("req:falsum").contains("req:suppose"));
    assert_eq!(design.truth("req:claim"), Holds);
    assert!(design.under("req:claim").is_empty());
    // Nothing derives it: there is no contradiction to rest on.
    let bare = Design::new()
        .statement("req:falsum", "falsum")
        .statement("req:claim", "theorem")
        .step("inf:reductio", "all", &["req:falsum"], "req:claim");
    assert_eq!(bare.truth("req:claim"), Unknown);
    // Derived under nothing, the foundations are inconsistent, and it says so.
    let bad =
        bare.given("req:axiom", "axiom")
            .step("inf:derive", "all", &["req:axiom"], "req:falsum");
    assert!(bad.why("req:falsum").contains("INCONSISTENT"));
}

/// What is not worked out here is unknown and says so; it is never a value that looks like an answer.
#[test]
fn what_is_not_worked_out_is_unknown_and_says_why() {
    let design = Design::new().statement("req:f", "failed_route").with(
        record::ACTOR,
        "act:a",
        Properties::new(),
    );
    assert_eq!(design.truth("req:f"), Unknown);
    assert!(design.why("req:f").starts_with("a failed route"));
    assert_eq!(design.truth("act:a"), Unknown);
    assert!(design.why("act:a").contains("computes no truth for a"));
    assert_eq!(design.truth("req:nowhere"), Unknown);
    assert!(design.why("req:nowhere").contains("no single node"));
}

/// reflow2: `an_unmarked_requirement_premise_of_a_decisions_step_reads_by_its_owners_acceptance`.
#[test]
fn a_premise_of_a_choice_reads_by_its_owners_acceptance() {
    for (status, reads) in [
        ("accepted", Holds),
        ("met", Holds),
        ("proposed", Unknown),
        ("deferred", Unknown),
        ("dropped", Fails),
    ] {
        let design = Design::new()
            .need("req:need", status)
            .decision("dec:choice", "accepted")
            .step("inf:why", "all", &["req:need"], "dec:choice");
        let step = design.reads("inf:why");
        let p = premise(&step, "req:need");
        assert_eq!((p.truth, p.reads_as), (reads, Some("intent")), "{status}");
        assert_eq!(step.verdict, reads, "{status}");
        let chain = design.ask(|r| r.chain("dec:choice").unwrap().unwrap().truth);
        let unsupported = if reads == Fails { Unknown } else { reads };
        assert_eq!(chain, unsupported, "{status}");
    }
}

/// reflow2: `a_premise_marked_delivery_reads_as_it_always_has` and
/// `a_step_concluding_a_claim_keeps_delivery_unless_a_premise_says_intent`.
#[test]
fn a_premise_reads_as_its_link_says() {
    let marked = |mark: &str, conclusion: &str| {
        Design::new()
            .need("req:need", "accepted")
            .need("req:claim", "proposed")
            .decision("dec:ship", "accepted")
            .step("inf:s", "all", &[], conclusion)
            .link(
                link::PREMISE_OF,
                "req:need",
                "inf:s",
                props! { "reads_as" => mark },
            )
    };
    for (mark, conclusion, reads, says) in [
        ("delivery", "dec:ship", Unknown, Some("delivery")),
        ("intent", "req:claim", Holds, Some("intent")),
        ("", "req:claim", Unknown, None),
    ] {
        let design = marked(mark, conclusion);
        let step = design.reads("inf:s");
        let p = premise(&step, "req:need");
        assert_eq!((p.truth, p.reads_as), (reads, says), "{mark} {conclusion}");
        let (read, as_what) =
            design.ask(|r| r.premise_in_step("inf:s", "req:need").unwrap().unwrap());
        assert_eq!((read.truth, as_what), (reads, says), "{mark} {conclusion}");
    }
    let none = marked("intent", "dec:ship");
    assert!(none.ask(|r| r.premise_in_step("inf:s", "dec:ship").unwrap().is_none()));
}

/// reflow2: `a_capability_premise_as_intent_reads_by_the_acceptance_of_the_need_it_serves`.
#[test]
fn a_function_is_wanted_as_the_need_it_serves_is() {
    for (status, reads) in [
        (Some("accepted"), Holds),
        (Some("met"), Holds),
        (Some("proposed"), Unknown),
        (Some("dropped"), Fails),
        (None, Unknown),
    ] {
        let mut design = Design::new()
            .with(
                record::CAPABILITY,
                "cap:c",
                props! { "status" => "planned" },
            )
            .decision("dec:choice", "accepted")
            .step("inf:why", "all", &["cap:c"], "dec:choice");
        if let Some(status) = status {
            design = design.need("req:need", status).link(
                link::SATISFIES,
                "cap:c",
                "req:need",
                Properties::new(),
            );
        }
        let step = design.reads("inf:why");
        assert_eq!(premise(&step, "cap:c").truth, reads, "{status:?}");
    }
}

/// reflow2: `an_interface_premise_as_intent_reads_by_the_decision_that_governs_it` and
/// `a_requirement_governed_by_the_decision_its_step_concludes_is_no_reason_for_it`.
#[test]
fn what_exists_because_of_a_choice_is_no_reason_for_it() {
    for (status, reads) in [
        ("accepted", Holds),
        ("rejected", Fails),
        ("superseded", Fails),
        ("proposed", Unknown),
    ] {
        let design = Design::new()
            .with(record::INTERFACE, "ifc:i", Properties::new())
            .decision("dec:governs", status)
            .link(link::GOVERNED_BY, "ifc:i", "dec:governs", Properties::new())
            .decision("dec:choice", "accepted")
            .step("inf:why", "all", &["ifc:i"], "dec:choice");
        assert_eq!(premise(&design.reads("inf:why"), "ifc:i").truth, reads);
    }
    let design = Design::new()
        .with(record::INTERFACE, "ifc:i", Properties::new())
        .need("req:r", "accepted")
        .decision("dec:choice", "accepted")
        .link(link::GOVERNED_BY, "ifc:i", "dec:choice", Properties::new())
        .link(link::GOVERNED_BY, "req:r", "dec:choice", Properties::new())
        .step("inf:why", "all", &["ifc:i", "req:r"], "dec:choice");
    let step = design.reads("inf:why");
    for id in ["ifc:i", "req:r"] {
        let p = premise(&step, id);
        assert_eq!(p.truth, Unknown, "{id}");
        assert!(p.why.contains("circular"), "{}", p.why);
    }
}

/// reflow2: `a_statement_premise_of_a_decisions_step_reads_as_itself`.
#[test]
fn a_statement_reads_as_itself_whatever_the_step_concludes() {
    let accepted = |kind: &str| props! { "statement_kind" => kind, "status" => "accepted" };
    let design = Design::new()
        .with(record::REQUIREMENT, "req:p", accepted("proposition"))
        .with(record::REQUIREMENT, "req:d", accepted("definition"))
        .with(record::REQUIREMENT, "req:e", accepted("evidence"))
        .decision("dec:choice", "accepted")
        .step("inf:why", "all", &["req:p", "req:d", "req:e"], "dec:choice");
    let step = design.reads("inf:why");
    for (id, reads) in [("req:p", Unknown), ("req:d", Holds), ("req:e", Holds)] {
        let p = premise(&step, id);
        assert_eq!((p.truth, p.reads_as), (reads, None), "{id}");
        assert_eq!(p.why, design.why(id), "{id}");
    }
}

// ─── Checks ───────────────────────────────────────────────────────────────────────────────────────────────────────

fn check(says: Properties) -> Design {
    Design::new().with(record::VERIFICATION, "ver:v", says)
}

#[test]
fn a_check_reads_by_its_status_and_a_computed_one_by_its_kept_record() {
    assert_eq!(
        check(props! { "status" => "passing" }).truth("ver:v"),
        Holds
    );
    assert_eq!(
        check(props! { "status" => "failing" }).truth("ver:v"),
        Fails
    );
    let planned = check(props! { "status" => "planned" });
    assert_eq!(planned.truth("ver:v"), Unknown);

    let computed = || check(props! { "status" => "passing", "location" => "runs/x.calc.json" });
    assert_eq!(computed().truth("ver:v"), Unknown);
    assert!(computed().why("ver:v").starts_with("asserted, not passing"));
    let record = |checksum: &str, outcome: &str| {
        computed()
            .with(
                record::ARTIFACT,
                "art:x",
                props! { "location" => "runs/x.calc.json", "checksum" => checksum },
            )
            .link(
                link::PRODUCES,
                "ver:v",
                "art:x",
                props! { "outcome" => outcome },
            )
    };
    assert!(record("", "pass").why("ver:v").contains("no checksum"));
    assert_eq!(record("sha256:1", "pass").truth("ver:v"), Holds);
    assert_eq!(record("sha256:1", "fail").truth("ver:v"), Fails);
    assert_eq!(record("sha256:1", "partial").truth("ver:v"), Unknown);
}

#[test]
fn a_check_is_stale_once_a_claim_it_was_run_against_no_longer_holds() {
    let design = check(props! { "status" => "passing" })
        .given("req:model", "proposition")
        .link(link::CONSTRAINS, "req:model", "ver:v", Properties::new());
    assert_eq!(design.truth("ver:v"), Holds);
    let conditions = design.ask(|r| r.check_conditions("ver:v").unwrap().unwrap());
    assert!(!conditions.stale);
    let doubted = design
        .statement("req:doubt", "objection")
        .objects("req:doubt", "req:model");
    assert_eq!(doubted.truth("ver:v"), Unknown);
    assert!(doubted.why("ver:v").contains("req:model (contested)"));
    let conditions = doubted.ask(|r| r.check_conditions("ver:v").unwrap().unwrap());
    assert!(conditions.stale && conditions.why.starts_with("STALE"));
    // One nothing constrains has none to read, and a record that is no check has none at all.
    let plain = check(props! { "status" => "passing" });
    assert!(plain.ask(|r| r.check_conditions("ver:v").unwrap().is_none()));
    assert!(doubted.ask(|r| r.check_conditions("req:model").unwrap().is_none()));
}

fn tested(reject: bool) -> Design {
    let test = format!(
        r#"{{"test":"t_test","alpha":{{"value":"0.05"}},"p_value":{{"value":"0.012345"}},
            "decision":"as computed","reject_h0":{reject},"n":["12","14"],"h0":"no difference"}}"#
    );
    check(props! { "status" => "passing", "hypothesis_test" => test.as_str() })
        .documented("ver:v", "runs/t.calc.json")
}

#[test]
fn a_test_supports_as_evidence_and_only_when_it_rejected_its_null_hypothesis() {
    let design =
        tested(true)
            .statement("req:c", "judgement")
            .step("inf:s", "all", &["ver:v"], "req:c");
    let step = design.reads("inf:s");
    assert_eq!((step.verdict, step.holds_as), (Holds, Some("supported")));
    let why = design.why("ver:v");
    assert!(
        why.starts_with("supported at α = 0.05 (p = 0.0123, t_test, n = 12, 14)"),
        "{why}"
    );
    let not = tested(false);
    assert_eq!(not.truth("ver:v"), Unknown);
    assert!(
        not.why("ver:v")
            .contains("do not reject H0 (no difference)")
    );
    // An assumption of the test that does not hold takes its support away, and never refutes anything.
    let without = tested(true).statement("req:normal", "proposition").link(
        link::DEPENDS_ON,
        "ver:v",
        "req:normal",
        Properties::new(),
    );
    assert_eq!(without.truth("ver:v"), Unknown);
    assert!(
        without
            .why("ver:v")
            .contains("req:normal is not established")
    );
    // Run at more than it spends of a budget of error, it supports nothing.
    let over = tested(true)
        .with(record::CONSTRAINT, "con:family", props! { "limit" => 0.05 })
        .link(
            link::CONSTRAINS,
            "con:family",
            "ver:v",
            props! { "contribution" => 0.01 },
        );
    assert_eq!(over.truth("ver:v"), Unknown);
    assert!(over.why("ver:v").contains("more than the 0.01 it spends"));
}

/// A test whose record cannot be read supports nothing, and says what is wrong with it.
#[test]
fn a_test_that_cannot_be_read_is_unknown() {
    let design = check(props! { "status" => "passing", "hypothesis_test" => r#"{"test":"t"}"# })
        .documented("ver:v", "runs/t.calc.json");
    assert_eq!(design.truth("ver:v"), Unknown);
    let why = design.why("ver:v");
    assert!(
        why.contains("cannot be read: `hypothesis_test.alpha.value`"),
        "{why}"
    );
}

/// A list property may be one text, which counts as a list of one.
#[test]
fn a_step_reads_its_lists() {
    let design = Design::new()
        .given("req:a", "axiom")
        .statement("req:h", "proposition")
        .statement("req:c", "theorem")
        .step_saying(
            "inf:s",
            props! { "discharges" => list(&["req:h", "req:h"]) },
            &["req:a"],
            "req:c",
        )
        .assumes("inf:s", "req:h");
    assert_eq!(design.reads("inf:s").discharges, ["req:h"]);
    assert!(design.under("req:c").is_empty());
}
