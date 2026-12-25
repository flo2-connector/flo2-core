//! What stands against a claim and against a step, and what grants it.

use graph::props;
use schema::names::{link, record};

use super::super::rules::Truth::{Fails, Holds, Unknown};
use super::Design;

fn claimed() -> Design {
    Design::new().given("req:claim", "proposition")
}

/// reflow2: `an_objection_a_reply_an_unstated_premise_and_a_method_rule_each_read_accordingly`, as far as truth goes,
/// and `a_counter_argument_recorded_as_its_own_statement_is_answered_there`.
#[test]
fn an_objection_counts_as_far_as_it_holds() {
    // Neither established nor answered: it contests.
    let open = claimed()
        .statement("req:o", "objection")
        .objects("req:o", "req:claim");
    assert_eq!(open.truth("req:claim"), Unknown);
    assert!(open.why("req:claim").starts_with("contested: req:o"));
    assert_eq!(open.against("req:claim")[0].standing, "stands");
    // It holds: it refutes.
    let holds = claimed()
        .given("req:o", "proposition")
        .objects("req:o", "req:claim");
    assert_eq!(holds.truth("req:claim"), Fails);
    assert_eq!(holds.against("req:claim")[0].standing, "refutes");
    holds.ask(|r| {
        assert!(r.is_a_standing_refutation("req:o", "req:claim").unwrap());
        let standing = r.attack_standing("req:o", "req:claim").unwrap();
        assert_eq!(standing, Some("refutes"));
    });
    // Answered by a reply that holds, it counts no more.
    let answered = open
        .given("req:reply", "reply")
        .objects("req:reply", "req:o");
    assert_eq!(answered.truth("req:claim"), Holds);
    assert_eq!(answered.against("req:claim")[0].standing, "answered");
}

#[test]
fn support_is_no_objection_and_a_plain_contradiction_no_attack() {
    let design = claimed().given("req:s", "proposition").link(
        link::CONTRADICTS,
        "req:s",
        "req:claim",
        props! { "alignment" => "supporting" },
    );
    assert_eq!(design.truth("req:claim"), Holds);
    assert!(design.against("req:claim").is_empty());
    let plain = Design::new()
        .need("req:a", "accepted")
        .need("req:b", "accepted")
        .objects("req:a", "req:b");
    plain.ask(|r| {
        assert_eq!(r.attack_standing("req:a", "req:b").unwrap(), None);
        assert!(!r.is_a_standing_refutation("req:a", "req:b").unwrap());
    });
}

/// One that is taken as given with no pinned source contests and never refutes.
#[test]
fn an_objection_nobody_has_sourced_only_contests() {
    let design = claimed()
        .given("req:o", "objection")
        .objects("req:o", "req:claim");
    assert_eq!(design.truth("req:claim"), Unknown);
    let read = &design.against("req:claim")[0];
    assert_eq!((read.truth, read.standing), (Holds, "stands"));
    assert!(read.why.contains("nobody has sourced"));
    let sourced = design.documented("req:o", "art:paper");
    assert_eq!(sourced.truth("req:claim"), Fails);
}

/// One that holds only under a supposition refutes inside its scope and contests outside it.
#[test]
fn an_objection_refutes_only_inside_its_scope() {
    let under = |target_assumes: bool| {
        let design = Design::new()
            .statement("req:s", "hypothesis")
            .statement("req:o", "proposition")
            .step("inf:o", "all", &["req:s"], "req:o")
            .given("req:axiom", "axiom")
            .statement("req:claim", "proposition")
            .objects("req:o", "req:claim");
        let rests_on = if target_assumes { "req:s" } else { "req:axiom" };
        design.step("inf:c", "all", &[rests_on], "req:claim")
    };
    assert_eq!(under(true).truth("req:claim"), Fails);
    let outside = under(false);
    assert_eq!(outside.truth("req:claim"), Unknown);
    let read = &outside.against("req:claim")[0];
    assert_eq!(read.holds_only_under, ["req:s"]);
    assert!(
        outside
            .why("req:claim")
            .contains("outside which it contests")
    );
}

#[test]
fn a_result_alone_only_contests() {
    let design = claimed()
        .statement("req:result", "evidence")
        .documented("req:result", "art:report")
        .objects("req:result", "req:claim");
    assert_eq!(design.truth("req:claim"), Unknown);
    let read = &design.against("req:claim")[0];
    assert!(
        read.why
            .contains("evidence against the claim, not a refutation")
    );
}

/// An objection to a step itself leaves its conclusion unsupported, never refuted.
#[test]
fn an_objection_to_a_step_counts_against_the_step() {
    let aimed = |kind: &str, given: bool| {
        let design = Design::new()
            .given("req:a", "axiom")
            .statement("req:c", "proposition")
            .step("inf:s", "all", &["req:a"], "req:c");
        let design = if given {
            design.given("req:o", kind)
        } else {
            design.statement("req:o", kind)
        };
        design.objects("req:o", "inf:s")
    };
    let defeated = aimed("proposition", true);
    let step = defeated.reads("inf:s");
    assert_eq!((step.verdict, step.objected), (Fails, Some("defeated")));
    assert_eq!(defeated.truth("req:c"), Unknown);
    let contested = aimed("objection", false);
    let step = contested.reads("inf:s");
    assert_eq!((step.verdict, step.objected), (Unknown, Some("contested")));
    assert_eq!(step.contested_by, ["req:o"]);
    assert!(
        contested
            .why("req:c")
            .starts_with("contested: no route holds")
    );
    let answered = contested
        .given("req:reply", "reply")
        .objects("req:reply", "req:o")
        .reads("inf:s");
    assert_eq!(
        (answered.verdict, answered.objected),
        (Holds, Some("answered"))
    );
}

/// reflow2: `a_given_foundation_under_a_standing_objection_reads_contested_and_so_does_what_rests_on_it`.
#[test]
fn what_rests_on_a_contested_foundation_reads_contested() {
    let design = Design::new()
        .given("req:premise-8", "proposition")
        .statement("req:objection-to-8", "objection")
        .statement("req:reading", "proposition")
        .step("inf:from-8", "all", &["req:premise-8"], "req:reading")
        .objects("req:objection-to-8", "req:premise-8")
        .statement("req:bare", "proposition")
        .statement("req:unsupported", "proposition")
        .step("inf:bare", "all", &["req:unsupported"], "req:bare");
    let contested = |id: &str| design.ask(|r| r.truth(id).unwrap().contested_by);
    assert_eq!(
        design.reads("inf:from-8").contested_by,
        ["req:objection-to-8"]
    );
    assert!(contested("req:reading").contains("req:objection-to-8"));
    // A claim nothing supports is not contested: it is unsupported.
    assert!(contested("req:bare").is_empty());
}

/// reflow2: `a_reply_concedes_an_objection_against_one_reading_and_moves_to_another`.
#[test]
fn a_reply_grants_an_objection_and_moves_the_argument() {
    let design = Design::new()
        .given("req:i-think", "proposition")
        .given("req:thinkers-exist", "unstated_premise")
        .statement("req:i-exist", "proposition")
        .step(
            "inf:a",
            "all",
            &["req:i-think", "req:thinkers-exist"],
            "req:i-exist",
        )
        .step("inf:b", "immediate", &["req:i-think"], "req:i-exist")
        .statement("req:o", "objection")
        .objects("req:o", "inf:a")
        .given("req:reply", "reply")
        .concedes("req:reply", "req:o", Some("inf:b"));
    let a = design.reads("inf:a");
    assert_eq!((a.verdict, a.objected), (Fails, Some("conceded")));
    let o = &a.objections[0];
    assert_eq!(o.standing, "conceded");
    assert_eq!(o.moves_to.as_deref(), Some("inf:b"));
    assert_eq!(o.conceded_by.as_deref(), Some("req:reply"));
    assert_eq!(design.truth("req:i-exist"), Holds);
    // A reply that does not hold grants nothing.
    let weak = design.statement("req:reply", "reply").reads("inf:a");
    assert_eq!(weak.objected, Some("contested"));
}

/// An objection is served with its fields, and what it does not say is left out.
#[test]
fn an_objection_is_served_as_reflow2_serves_it() {
    let design = claimed()
        .statement("req:o", "objection")
        .objects("req:o", "req:claim");
    let served = serde_json::to_value(&design.against("req:claim")[0]).unwrap();
    let keys: Vec<&str> = served
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    for key in ["id", "node_type", "truth", "why", "standing", "evidence"] {
        assert!(keys.contains(&key), "{key}");
    }
    assert_eq!(keys.len(), 6, "{keys:?}");
    assert_eq!(served["node_type"], record::REQUIREMENT);
}
