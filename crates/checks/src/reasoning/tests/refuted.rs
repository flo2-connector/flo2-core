//! What a write turns refuted, asked before it and after it. The writes are those of reflow2 0.105.0's server tests
//! (`an_argument_reads_as_it_is_written_on_the_wire.rs`, `evidence_and_steps_are_written_on_the_wire.rs`): no captured
//! answer holds any.

use graph::{Properties, props};
use schema::names::{link, record};

use super::super::refuted::{NowRefuted, turned_refuted};
use super::rulings::missed;
use super::{Design, changes, list};

/// What the write from `before` to `after` turned refuted.
fn turned(before: &Design, after: &Design) -> Vec<NowRefuted> {
    turned_refuted(&before.0, &after.0, &changes(before, after)).unwrap()
}

/// reflow2: `a_write_that_refutes_a_claim_says_so_and_how_to_keep_a_dispute`.
#[test]
fn a_write_that_refutes_a_claim_says_so_and_how_to_keep_a_dispute() {
    let rivals = Design::new()
        .given("req:one", "proposition")
        .given("req:other", "proposition");
    let one_way = rivals.clone().objects("req:one", "req:other");
    let now = turned(&rivals, &one_way);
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
    assert!(turned(&one_way, &both).is_empty());
    // What was refuted before the write is not said again.
    assert!(turned(&one_way, &one_way).is_empty());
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
    let now = turned(&before, &after);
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
    let now = turned(&before, &after);
    assert_eq!((now[0].id.as_str(), now[0].reads), ("dec:push", "refuted"));
}

/// reflow2: `draw_edges_says_what_it_turns_refuted`. The write touches the counterexample and not the claim.
#[test]
fn documenting_a_counterexample_refutes_what_it_attacks() {
    let before = Design::new()
        .given("req:claim", "proposition")
        .given("req:counterexample", "theorem")
        .objects("req:counterexample", "req:claim");
    let after = before.clone().documented("req:counterexample", "art:paper");
    let now = turned(&before, &after);
    assert_eq!((now[0].id.as_str(), now[0].reads), ("req:claim", "refuted"));
}

/// A reply that grants an objection turns what the objection attacks conceded, and support drawn attacks nothing.
#[test]
fn a_concession_reaches_what_the_objection_attacks() {
    let before = Design::new()
        .given("req:claim", "proposition")
        .statement("req:o", "objection")
        .objects("req:o", "req:claim")
        .given("req:reply", "reply");
    let after = before.clone().concedes("req:reply", "req:o", None);
    let now = turned(&before, &after);
    assert_eq!(
        (now[0].id.as_str(), now[0].reads),
        ("req:claim", "conceded")
    );
    let support = props! { "alignment" => "supporting" };
    let supports = before
        .clone()
        .link(link::CONTRADICTS, "req:reply", "req:claim", support);
    assert!(turned(&before, &supports).is_empty());
}

/// A ruling is its owner's settling: what it turns refuted carries no advice to draw it as a dispute.
#[test]
fn a_ruling_gives_no_advice_to_keep_a_dispute() {
    let now = turned(&missed("proposed", true), &missed("accepted", true));
    // The hypothesis the prediction was derived under is refuted with it, though the result does not go against it.
    let ids: Vec<(&str, &str)> = now.iter().map(|n| (n.id.as_str(), n.reads)).collect();
    assert_eq!(ids, [("req:h", "refuted"), ("req:prediction", "refuted")]);
    for one in &now {
        assert_eq!(one.by, ["req:result"]);
        assert_eq!(one.keep_as_dispute, None);
    }
}

/// A claim that fails for a reason other than an objection is not said to be refuted by one.
#[test]
fn a_claim_that_fails_without_an_objection_is_not_named() {
    let before = Design::new().decision("dec:d", "accepted");
    let after = before.clone().withdrawn("dec:d");
    assert!(turned(&before, &after).is_empty());
    let nothing = Design::new().with("Requirement", "req:r", Properties::new());
    assert!(turned(&nothing, &nothing).is_empty());
}

/// Every kind of change that lies away from the claim it refutes: beneath an objection, in a reply that answered one, in
/// what withdraws the reply, in the step or the assumption an objection rests on, in a budget it is read by, and in a
/// file or a condition of the check it is. Each is said, by the claim refuted.
#[test]
fn a_change_far_from_the_claim_it_refutes_is_found() {
    let claim = || Design::new().given("req:claim", "proposition");
    let by_a_step = |design: Design| {
        design
            .statement("req:o", "proposition")
            .step("inf:o", "all", &["req:ground"], "req:o")
            .objects("req:o", "req:claim")
    };
    let answered = || {
        claim()
            .given("req:o", "proposition")
            .given("req:reply", "proposition")
            .objects("req:o", "req:claim")
            .objects("req:reply", "req:o")
    };
    let budget = |part: f64| {
        let part = props! { "contribution" => part, "unit" => "g" };
        claim()
            .with(
                record::CONSTRAINT,
                "con:mass",
                props! { "statement" => "It is light enough.", "limit" => 10.0, "unit" => "g" },
            )
            .with(record::COMPONENT, "comp:part", Properties::new())
            .link(link::CONSTRAINS, "con:mass", "comp:part", part)
            .objects("con:mass", "req:claim")
    };
    let check = |design: Design| {
        let says = props! {
            "status" => "passing",
            "computed" => true,
            "location" => "runs/a.json",
            "findings" => "It came out as said.",
        };
        design
            .with(record::VERIFICATION, "ver:o", says)
            .objects("ver:o", "req:claim")
    };
    let file = |place: &str| {
        check(claim()).with(
            record::ARTIFACT,
            "art:run",
            props! { "location" => place, "checksum" => "sha256:1" },
        )
    };
    let drift = |resolved: bool| {
        file("runs/a.json")
            .with(
                record::DRIFT_EVENT,
                "drift:run",
                props! { "drift_type" => "checksum_change", "resolved" => resolved },
            )
            .link(link::DEPENDS_ON, "drift:run", "art:run", Properties::new())
    };
    let discharged = |says: Properties| {
        claim()
            .statement("req:h", "hypothesis")
            .statement("req:o", "proposition")
            .step_saying("inf:o", says, &[], "req:o")
            .assumes("inf:o", "req:h")
            .objects("req:o", "req:claim")
    };
    let cases = [
        (
            "what an objection rests on is given",
            by_a_step(claim().statement("req:ground", "proposition")),
            by_a_step(claim().given("req:ground", "proposition")),
        ),
        (
            "the answer to an objection is withdrawn",
            answered(),
            answered().withdrawn("req:reply"),
        ),
        (
            "an objection discharges what it assumed",
            discharged(props! { "rule" => "all" }),
            discharged(props! { "rule" => "all", "discharges" => list(&["req:h"]) }),
        ),
        ("a budget comes within its limit", budget(12.0), budget(8.0)),
        (
            "a file is where a check says",
            file("runs/b.json"),
            file("runs/a.json"),
        ),
        ("a file no longer reads as moved", drift(false), drift(true)),
    ];
    for (what, before, after) in cases {
        let now = turned(&before, &after);
        let ids: Vec<&str> = now.iter().map(|n| n.id.as_str()).collect();
        assert_eq!(ids, ["req:claim"], "{what}");
        // Back again it turns nothing of the claim.
        let back = turned(&after, &before);
        assert!(back.iter().all(|n| n.id != "req:claim"), "{what}");
    }
    // The one step that takes up a condition of a check is withdrawn: it is no condition of it any more, and what the check
    // found stands against the claim again.
    let conditional = || {
        check(claim())
            .with(
                record::CONSTRAINT,
                "con:lab",
                props! { "statement" => "It is dry." },
            )
            .with(
                record::TEMPORAL_FACT,
                "fact:wet",
                props! { "basis" => "measured" },
            )
            .link(link::VIOLATES, "fact:wet", "con:lab", Properties::new())
            .link(link::CONSTRAINS, "con:lab", "ver:o", Properties::new())
            .statement("req:other", "proposition")
            .step("inf:lab", "all", &["con:lab"], "req:other")
            .with(
                record::ARTIFACT,
                "art:run",
                props! { "location" => "runs/a.json", "checksum" => "sha256:1" },
            )
    };
    let now = turned(&conditional(), &conditional().withdrawn("inf:lab"));
    let ids: Vec<&str> = now.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["req:claim"]);
    // A reply that is itself answered is refuted with the claim it no longer holds up.
    let again = answered()
        .given("req:again", "proposition")
        .objects("req:again", "req:reply");
    let now = turned(&answered(), &again);
    let ids: Vec<&str> = now.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["req:claim", "req:reply"]);
}

/// A design that holds no contradiction is asked for one and for nothing else, and a write that changed nothing for
/// nothing.
#[test]
fn a_write_in_a_design_without_a_contradiction_costs_one_read() {
    let before = Design::new()
        .given("req:a", "proposition")
        .statement("req:b", "proposition")
        .step("inf:s", "all", &["req:a"], "req:b");
    let after = before.clone().given("req:b", "proposition");
    let changes = changes(&before, &after);
    let reads = |changes: &[graph::Change]| {
        let (from, to) = (before.0.counter().total(), after.0.counter().total());
        assert!(
            turned_refuted(&before.0, &after.0, changes)
                .unwrap()
                .is_empty()
        );
        (
            before.0.counter().total() - from,
            after.0.counter().total() - to,
        )
    };
    assert_eq!(reads(&changes), (0, 1));
    assert_eq!(reads(&[]), (0, 0));
}
