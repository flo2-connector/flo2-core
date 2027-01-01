//! Which line of a claim is a confirmed one: a line takes one step for each statement on it, so a statement that two
//! steps conclude counts by the one that is confirmed. The owner's word of 2027-01-01; reflow2 0.105.0 counts every
//! step beneath, whichever proof of a premise it belongs to.

use graph::{Properties, props};

use super::super::proof::ProofReading;
use super::Design;

fn by_a_checker() -> Properties {
    props! { "rule" => "all", "confirmed_how" => "checker", "confirmed_by" => "a checker" }
}

impl Design {
    fn proof(&self, id: &str) -> ProofReading {
        self.ask(|r| r.proof(id, &r.truth(id).unwrap()).unwrap().unwrap())
    }

    fn reads_as(&self, id: &str) -> &'static str {
        self.proof(id).status.as_str()
    }
}

/// A lemma cited from a source, with a theorem over it by a confirmed step.
fn a_theorem_over_a_lemma_nobody_confirmed() -> Design {
    Design::new()
        .given("req:axiom", "axiom")
        .statement("req:lemma", "lemma")
        .statement("req:theorem", "theorem")
        .step("inf:from-the-source", "all", &["req:axiom"], "req:lemma")
        .step_saying("inf:theorem", by_a_checker(), &["req:lemma"], "req:theorem")
}

#[test]
fn a_second_proof_of_a_lemma_that_is_confirmed_lifts_what_rests_on_the_lemma() {
    let before = a_theorem_over_a_lemma_nobody_confirmed();
    assert_eq!(before.reads_as("req:lemma"), "shown");
    assert_eq!(before.reads_as("req:theorem"), "shown");
    let after = before.step_saying("inf:checked", by_a_checker(), &["req:axiom"], "req:lemma");
    assert_eq!(after.reads_as("req:lemma"), "proven");
    // The older step is kept, and still counted as one nobody confirmed.
    let theorem = after.proof("req:theorem");
    assert_eq!(theorem.status.as_str(), "proven");
    assert_eq!(
        theorem.why,
        "every step in at least one holding derivation is confirmed"
    );
    assert_eq!(
        (
            theorem.total_steps,
            theorem.confirmed_steps,
            theorem.unconfirmed_steps
        ),
        (3, 2, 1)
    );
    // And so does what rests on the theorem, however far above.
    let above = after.statement("req:corollary", "corollary").step_saying(
        "inf:corollary",
        by_a_checker(),
        &["req:theorem"],
        "req:corollary",
    );
    assert_eq!(above.reads_as("req:corollary"), "proven");
}

#[test]
fn a_premise_with_no_confirmed_proof_keeps_what_rests_on_it_shown() {
    let two_unconfirmed = a_theorem_over_a_lemma_nobody_confirmed().step(
        "inf:again",
        "all",
        &["req:axiom"],
        "req:lemma",
    );
    assert_eq!(two_unconfirmed.reads_as("req:theorem"), "shown");
    assert_eq!(
        two_unconfirmed.proof("req:theorem").why,
        "at least one derivation holds, but 2 step(s) are unconfirmed"
    );
    // The confirmed proof of the lemma must be confirmed all the way down itself.
    let over_an_unconfirmed_one = a_theorem_over_a_lemma_nobody_confirmed()
        .statement("req:between", "lemma")
        .step("inf:between", "all", &["req:axiom"], "req:between")
        .step_saying("inf:checked", by_a_checker(), &["req:between"], "req:lemma");
    assert_eq!(over_an_unconfirmed_one.reads_as("req:lemma"), "shown");
    assert_eq!(over_an_unconfirmed_one.reads_as("req:theorem"), "shown");
    // A claim's own step that nobody confirmed is not made up for by what is beneath it.
    let own_step_unconfirmed = Design::new()
        .given("req:axiom", "axiom")
        .statement("req:lemma", "lemma")
        .statement("req:theorem", "theorem")
        .step_saying("inf:checked", by_a_checker(), &["req:axiom"], "req:lemma")
        .step("inf:theorem", "all", &["req:lemma"], "req:theorem");
    assert_eq!(own_step_unconfirmed.reads_as("req:lemma"), "proven");
    assert_eq!(own_step_unconfirmed.reads_as("req:theorem"), "shown");
}

/// The confirmed proof of the lemma holds only under a bridge, and the one that holds outright is not confirmed: no one
/// line is both, so nothing above reads as a proof.
#[test]
fn a_confirmed_line_under_a_bridge_beside_an_unconfirmed_one_outright_is_no_proof() {
    let design = a_theorem_over_a_lemma_nobody_confirmed()
        .statement("req:models", "bridge")
        .step_saying(
            "inf:through-the-bridge",
            by_a_checker(),
            &["req:axiom", "req:models"],
            "req:lemma",
        );
    // The lemma holds outright, by the step nobody confirmed.
    assert!(design.under("req:lemma").is_empty());
    assert_eq!(design.reads_as("req:lemma"), "shown");
    assert_eq!(design.reads_as("req:theorem"), "shown");
    // With the step from the source confirmed, one line is both.
    let confirmed = Design::new()
        .given("req:axiom", "axiom")
        .statement("req:lemma", "lemma")
        .statement("req:theorem", "theorem")
        .statement("req:models", "bridge")
        .step_saying(
            "inf:from-the-source",
            by_a_checker(),
            &["req:axiom"],
            "req:lemma",
        )
        .step_saying(
            "inf:through-the-bridge",
            by_a_checker(),
            &["req:axiom", "req:models"],
            "req:lemma",
        )
        .step_saying("inf:theorem", by_a_checker(), &["req:lemma"], "req:theorem");
    assert_eq!(confirmed.reads_as("req:theorem"), "proven");
}

/// A supposition is discharged on the confirmed line, and the statements inside the argument hold only under it: the
/// line is still one that is confirmed all the way down.
#[test]
fn a_confirmed_line_through_a_discharged_supposition_is_a_proof_beside_an_unconfirmed_one() {
    let mut discharging = by_a_checker();
    discharging.extend(props! { "discharges" => "req:suppose" });
    let design = a_theorem_over_a_lemma_nobody_confirmed()
        .statement("req:suppose", "proposition")
        .statement("req:inside", "proposition")
        .step_saying("inf:inside", by_a_checker(), &["req:axiom"], "req:inside")
        .assumes("inf:inside", "req:suppose")
        .step_saying("inf:discharged", discharging, &["req:inside"], "req:lemma");
    assert_eq!(design.under("req:inside"), ["req:suppose"]);
    assert!(design.under("req:lemma").is_empty());
    assert_eq!(design.reads_as("req:lemma"), "proven");
    assert_eq!(design.reads_as("req:theorem"), "proven");
}

/// Steps that rest on one another and on nothing else are no line, however many of them are confirmed.
#[test]
fn a_circle_of_confirmed_steps_beside_an_unconfirmed_proof_lifts_nothing() {
    let design = a_theorem_over_a_lemma_nobody_confirmed()
        .statement("req:other", "lemma")
        .step_saying("inf:round", by_a_checker(), &["req:other"], "req:lemma")
        .step_saying("inf:and-round", by_a_checker(), &["req:lemma"], "req:other");
    assert_eq!(design.reads_as("req:theorem"), "shown");
}
