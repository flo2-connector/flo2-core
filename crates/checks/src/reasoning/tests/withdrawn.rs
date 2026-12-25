//! What an accepted decision has withdrawn counts nowhere in a line of reasoning: the second named difference from
//! reflow2, which goes on reading a withdrawn step as one that fails.

use graph::Properties;
use schema::names::{link, record};

use super::super::rules::Truth::{Fails, Holds, Unknown};
use super::{Design, premise};

#[test]
fn a_withdrawn_step_concludes_nothing() {
    let design = Design::new()
        .given("req:a", "axiom")
        .statement("req:c", "theorem")
        .step("inf:s", "all", &["req:a"], "req:c")
        .withdrawn("inf:s");
    assert_eq!(design.truth("req:c"), Unknown);
    // Not "no step concluding it holds (inf:s fails)": no step concludes it.
    assert!(!design.why("req:c").contains("inf:s"));
    assert!(design.ask(|r| r.chain("req:c").unwrap().is_none()));
    // Asked for itself, it says that it is withdrawn.
    let step = design.reads("inf:s");
    assert_eq!(step.verdict, Fails);
    assert!(step.note.unwrap().contains("discontinued"));
}

#[test]
fn a_withdrawn_step_takes_nothing_up_and_discharges_nothing() {
    let design = Design::new()
        .given("req:a", "axiom")
        .statement("req:h", "proposition")
        .statement("req:c", "theorem")
        .step_saying(
            "inf:s",
            graph::props! { "discharges" => "req:h" },
            &["req:a"],
            "req:c",
        )
        .assumes("inf:s", "req:h");
    design.ask(|r| {
        assert!(r.is_supposition("req:h").unwrap());
        assert!(r.is_discharged_somewhere("req:h").unwrap());
        assert_eq!(r.resting_on("req:a").unwrap(), ["inf:s"]);
    });
    design.withdrawn("inf:s").ask(|r| {
        assert!(!r.is_supposition("req:h").unwrap());
        assert!(!r.is_discharged_somewhere("req:h").unwrap());
        assert!(r.resting_on("req:a").unwrap().is_empty());
    });
}

#[test]
fn a_withdrawn_objection_reply_or_ruling_is_not_counted_and_not_listed() {
    let design = Design::new()
        .given("req:claim", "proposition")
        .given("req:o", "proposition")
        .objects("req:o", "req:claim");
    assert_eq!(design.truth("req:claim"), Fails);
    let without = design.clone().withdrawn("req:o");
    assert_eq!(without.truth("req:claim"), Holds);
    assert!(without.against("req:claim").is_empty());
    let standing = without.ask(|r| r.attack_standing("req:o", "req:claim").unwrap());
    assert_eq!(standing, Some("answered"));

    let conceded = Design::new()
        .given("req:claim", "proposition")
        .statement("req:o", "objection")
        .objects("req:o", "req:claim")
        .given("req:reply", "reply")
        .concedes("req:reply", "req:o", None);
    assert_eq!(conceded.truth("req:claim"), Fails);
    let alone = conceded.withdrawn("req:reply");
    assert_eq!(alone.truth("req:claim"), Unknown);
    assert_eq!(alone.against("req:claim")[0].conceded_by, None);
}

/// A withdrawn premise fails, as in reflow2: what rested on it has lost it.
#[test]
fn a_withdrawn_premise_fails_its_step_and_never_refutes_the_claim() {
    let design = Design::new()
        .given("req:a", "axiom")
        .statement("req:c", "theorem")
        .step("inf:s", "all", &["req:a"], "req:c")
        .withdrawn("req:a");
    let step = design.reads("inf:s");
    assert_eq!(premise(&step, "req:a").truth, Fails);
    assert_eq!(step.verdict, Fails);
    assert_eq!(design.truth("req:c"), Unknown);
}

/// reflow2: what `claims_and_shared_premises` says of a judgement kept after its source withdrew it, and of a claim
/// another takes the place of: both feed no chain, and neither is refuted.
#[test]
fn what_its_source_withdrew_or_another_replaced_feeds_no_chain() {
    let copied = Design::new()
        .with(
            record::REQUIREMENT,
            "req:j",
            graph::props! {
                "statement_kind" => "judgement", "taken_as_given" => true,
                "superseded_by_surface" => "v2", "mirrored_from" => "the assessor",
            },
        )
        .statement("req:c", "judgement")
        .step("inf:s", "all", &["req:j"], "req:c");
    assert_eq!(copied.truth("req:j"), Unknown);
    let why = copied.why("req:j");
    assert!(
        why.contains("withdrawn by the assessor at surface v2"),
        "{why}"
    );
    assert_eq!(copied.truth("req:c"), Unknown);
    let replaced = Design::new()
        .given("req:old", "proposition")
        .given("req:new", "proposition")
        .link(link::OBSOLETES, "req:new", "req:old", Properties::new());
    assert_eq!(replaced.truth("req:old"), Unknown);
    assert!(replaced.why("req:old").starts_with("replaced by req:new"));
}
