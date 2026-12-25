//! What a write turns refuted, asked before it and after it. The writes are those of reflow2 0.105.0's server tests
//! (`an_argument_reads_as_it_is_written_on_the_wire.rs`, `evidence_and_steps_are_written_on_the_wire.rs`): no captured
//! answer holds any.

use graph::Properties;
use schema::names::link;

use super::super::refuted::NowRefuted;
use super::Design;
use super::rulings::missed;

/// What the write from `before` to `after` turned refuted among these.
fn turned(before: &Design, after: &Design, watched: &[&str]) -> Vec<NowRefuted> {
    let ids = watched.iter().map(|id| id.to_string());
    let watch = before.ask(|r| r.watch_refutations(ids).unwrap());
    after.ask(|r| r.refuted_since(&watch).unwrap())
}

/// reflow2: `a_write_that_refutes_a_claim_says_so_and_how_to_keep_a_dispute`.
#[test]
fn a_write_that_refutes_a_claim_says_so_and_how_to_keep_a_dispute() {
    let rivals = Design::new()
        .given("req:one", "proposition")
        .given("req:other", "proposition");
    let one_way = rivals.clone().objects("req:one", "req:other");
    let now = turned(&rivals, &one_way, &["req:other", "req:one"]);
    assert_eq!(now.len(), 1);
    assert_eq!((now[0].id.as_str(), now[0].reads), ("req:other", "refuted"));
    assert_eq!(now[0].by, ["req:one"]);
    assert_eq!(
        now[0].keep_as_dispute.as_deref(),
        Some(
            "If req:other and req:one are rival positions in an open dispute rather than a refutation, draw a \
             CONTRADICTS back from req:other to req:one as well: both then read contested and neither refuted. Or keep \
             both under a Decision the owner sets `contested`."
        )
    );
    let both = one_way.clone().objects("req:other", "req:one");
    assert!(turned(&one_way, &both, &["req:one", "req:other"]).is_empty());
    // What was refuted before the write is not said again.
    assert!(turned(&one_way, &one_way, &["req:other"]).is_empty());
}

/// reflow2: `an_objection_that_defeats_a_step_is_named_in_the_write`.
#[test]
fn an_objection_that_defeats_a_step_is_named() {
    let before = Design::new()
        .given("req:thinking", "proposition")
        .statement("req:exists", "proposition")
        .step("inf:s", "all", &["req:thinking"], "req:exists")
        .given("req:o", "objection")
        .documented("req:o", "art:source");
    let after = before.clone().objects("req:o", "inf:s");
    let now = turned(&before, &after, &["inf:s"]);
    assert_eq!((now[0].id.as_str(), now[0].reads), ("inf:s", "defeated"));
    assert_eq!(now[0].by, ["req:o"]);
    assert_eq!(now[0].keep_as_dispute, None);
    assert!(!now[0].why.is_empty());
}

/// reflow2: `add_decisions_related_to_says_what_it_turns_refuted`. The record is not there before the write.
#[test]
fn a_record_written_refuted_is_named() {
    let before = Design::new()
        .given("req:o", "objection")
        .documented("req:o", "art:source");
    let after = before
        .clone()
        .decision("dec:push", "proposed")
        .objects("req:o", "dec:push");
    let now = turned(&before, &after, &["dec:push"]);
    assert_eq!((now[0].id.as_str(), now[0].reads), ("dec:push", "refuted"));
}

/// reflow2: `draw_edges_says_what_it_turns_refuted`. The write touches the counterexample and not the claim, which is
/// found by what the counterexample attacks.
#[test]
fn documenting_a_counterexample_refutes_what_it_attacks() {
    let before = Design::new()
        .given("req:claim", "proposition")
        .given("req:counterexample", "theorem")
        .objects("req:counterexample", "req:claim");
    let reached = before.ask(|r| r.attack_targets_of("req:counterexample").unwrap());
    assert_eq!(reached.iter().collect::<Vec<_>>(), ["req:claim"]);
    let after = before.clone().documented("req:counterexample", "art:paper");
    let now = turned(&before, &after, &["req:claim"]);
    assert_eq!((now[0].id.as_str(), now[0].reads), ("req:claim", "refuted"));
}

/// A reply that grants an objection turns what the objection attacks conceded: found through the objection.
#[test]
fn a_concession_reaches_what_the_objection_attacks() {
    let before = Design::new()
        .given("req:claim", "proposition")
        .statement("req:o", "objection")
        .objects("req:o", "req:claim")
        .given("req:reply", "reply");
    let after = before.clone().concedes("req:reply", "req:o", None);
    let reached = after.ask(|r| r.attack_targets_of("req:reply").unwrap());
    assert_eq!(reached.iter().collect::<Vec<_>>(), ["req:claim"]);
    let of = after.ask(|r| r.attack_targets_of_objection("req:o").unwrap());
    assert_eq!(of, reached);
    let now = turned(&before, &after, &["req:claim"]);
    assert_eq!(
        (now[0].id.as_str(), now[0].reads),
        ("req:claim", "conceded")
    );
    // Support attacks nothing.
    let support = graph::props! { "alignment" => "supporting" };
    let supports = before.link(link::CONTRADICTS, "req:reply", "req:claim", support);
    let reached = supports.ask(|r| r.attack_targets_of("req:reply").unwrap());
    assert!(reached.is_empty());
}

/// A ruling is its owner's settling: what it turns refuted carries no advice to draw it as a dispute.
#[test]
fn a_ruling_gives_no_advice_to_keep_a_dispute() {
    let now = turned(
        &missed("proposed", true),
        &missed("accepted", true),
        &["req:prediction"],
    );
    assert_eq!(
        (now[0].id.as_str(), now[0].reads),
        ("req:prediction", "refuted")
    );
    assert_eq!(now[0].keep_as_dispute, None);
}

/// A claim that fails for a reason other than an objection is not said to be refuted by one.
#[test]
fn a_claim_that_fails_without_an_objection_is_not_named() {
    let before = Design::new().decision("dec:d", "accepted");
    let after = before.clone().withdrawn("dec:d");
    assert!(turned(&before, &after, &["dec:d"]).is_empty());
    let nothing = Design::new().with("Requirement", "req:r", Properties::new());
    assert!(turned(&nothing, &nothing, &["req:r", "req:not-there"]).is_empty());
}
