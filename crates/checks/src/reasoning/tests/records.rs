//! What one record says of its line of reasoning, where no captured answer of reflow2's holds it: what this program's two
//! differences come to, and what the readings cost.

use std::collections::BTreeSet;

use graph::stand_in::StandInReader;
use graph::{ById, Properties, ReadCounter, Record, props};
use schema::names::{link, record};
use views::stand_in::StandInKept;

use super::super::argued::LinkArgument;
use super::super::one_record::RecordReading;
use super::super::outside::TheDesign;
use super::super::proof::ProofStatus;
use super::super::{Reasoning, rules::DEPTH};
use super::circles::{chain, on_a_threads_stack};
use super::delivery::built;
use super::{Design, list};
use crate::finding::acknowledgement_id;
use crate::gaps::delivery::together_id;

fn record_of(r: &Reasoning<'_>, id: &str) -> Record {
    match r.view.record_by_id(id).unwrap() {
        ById::One(of) => of,
        _ => panic!("{id} is one record"),
    }
}

fn says(design: &Design, id: &str) -> RecordReading {
    design.ask(|r| r.record_reading(&record_of(r, id)).unwrap())
}

/// How the statement reads, and why.
fn states(design: &Design, id: &str) -> (&'static str, String) {
    let reading = says(design, id).statement_reading.expect("a statement");
    (reading.reads, reading.why)
}

/// Each function in `with` is built, checked and said to cover this much of the need, and the need's delivery is the
/// ground of the claim that the link of `cap:a` is argued by.
fn argued_from_delivery(with: &[(&str, &str)]) -> Design {
    let mut design = Design::new()
        .need("req:need", "accepted")
        .statement("req:claim", "proposition")
        .with(record::INFERENCE, "inf:s", props! { "rule" => "all" })
        .link(link::CONCLUDES, "inf:s", "req:claim", Properties::new())
        .link(
            link::PREMISE_OF,
            "req:need",
            "inf:s",
            props! { "reads_as" => "delivery" },
        );
    for (function, coverage) in with {
        design = built(design, function, "req:need", coverage);
    }
    design
}

fn argument(design: &Design, from: &str, coverage: &str) -> LinkArgument {
    let of = graph::Link {
        link_type: link::SATISFIES.to_string(),
        from: from.to_string(),
        to: "req:need".to_string(),
        properties: props! { "argued_by" => "req:claim", "coverage" => coverage },
    };
    design.ask(|r| r.argument_for(&of).unwrap().expect("an argument"))
}

#[test]
fn an_argument_that_rests_on_its_own_link_is_circular() {
    let alone = argued_from_delivery(&[("cap:a", "full")]);
    let read = argument(&alone, "cap:a", "full");
    assert_eq!(read.reads, "circular");
    assert!(
        read.circular
            .unwrap()
            .contains("only because cap:a delivers it along")
    );
    // A second function that is said to cover all of it is another ground.
    let twice = argued_from_delivery(&[("cap:a", "full"), ("cap:b", "full")]);
    let read = argument(&twice, "cap:a", "full");
    assert_eq!((read.reads, read.circular), ("argued", None));
    // One the design holds no claim for, and one that names none.
    let link = |properties| graph::Link {
        link_type: link::SATISFIES.to_string(),
        from: "cap:a".to_string(),
        to: "req:need".to_string(),
        properties,
    };
    alone.ask(|r| {
        let missing = link(props! { "argued_by" => "req:nowhere" });
        assert_eq!(r.argument_for(&missing).unwrap().unwrap().reads, "missing");
        assert!(r.argument_for(&link(Properties::new())).unwrap().is_none());
    });
}

/// Two functions that a person has said are together all of the need each deliver it only as long as the other does, so
/// neither is another ground for the other's link. reflow2 has no such saying and reads the second as one.
#[test]
fn an_argument_for_a_part_that_is_needed_is_circular_too() {
    let parts = argued_from_delivery(&[("cap:a", "partial"), ("cap:b", "partial")]);
    assert_eq!(argument(&parts, "cap:a", "partial").reads, "unsupported");
    let both = ["cap:a".to_string(), "cap:b".to_string()];
    let said = acknowledgement_id(&together_id("req:need", &both));
    let whole = parts.decision(&said, "accepted");
    let read = argument(&whole, "cap:a", "partial");
    assert_eq!(read.reads, "circular");
    let why = read.circular.unwrap();
    assert!(
        why.contains("only because cap:a delivers a part of it that is needed along"),
        "{why}"
    );
    // With a third that covers all of it, the parts are not what delivers it.
    let third = built(whole, "cap:c", "req:need", "full");
    assert_eq!(argument(&third, "cap:a", "partial").reads, "argued");
}

/// The need holds on another ground than the link: its owner marked it met, a step that holds outright concludes it, or
/// every piece it was split into is delivered.
#[test]
fn an_argument_whose_need_has_another_ground_is_not_circular() {
    let alone = argued_from_delivery(&[("cap:a", "full")]);
    let met = alone.clone().need("req:need", "met");
    let by_a_step = alone.clone().given("req:given", "axiom").step(
        "inf:other",
        "all",
        &["req:given"],
        "req:need",
    );
    let split = alone.need("req:piece", "accepted").link(
        link::DECOMPOSES,
        "req:piece",
        "req:need",
        Properties::new(),
    );
    assert_eq!(argument(&split, "cap:a", "full").reads, "circular");
    let by_its_piece = built(split, "cap:p", "req:piece", "full");
    for design in [met, by_a_step, by_its_piece] {
        assert_eq!(argument(&design, "cap:a", "full").reads, "argued");
    }
}

/// What an accepted decision withdrew counts nowhere, in the readings of a record too.
#[test]
fn what_was_withdrawn_is_in_no_reading_of_a_record() {
    let design = Design::new()
        .statement("req:h", "hypothesis")
        .statement("req:c", "theorem")
        .statement("req:d", "theorem")
        .with(record::INFERENCE, "inf:uses", props! { "rule" => "all" })
        .link(link::CONCLUDES, "inf:uses", "req:c", Properties::new())
        .assumes("inf:uses", "req:h")
        .step_saying(
            "inf:discharges",
            props! { "rule" => "all", "discharges" => list(&["req:h"]) },
            &["req:c"],
            "req:d",
        );
    let (reads, why) = states(&design, "req:h");
    assert_eq!(reads, "discharged");
    assert!(why.contains("discharged by inf:discharges"), "{why}");
    let kept = design.clone().withdrawn("inf:discharges");
    assert_eq!(states(&kept, "req:h").0, "assumed");
    let gone = kept.withdrawn("inf:uses");
    assert_eq!(states(&gone, "req:h").0, "not_assumed");
    let concluded = says(&gone, "req:c");
    assert!(concluded.proof_status.is_none() && concluded.foundations.is_none());
}

/// A step that discharges a hypothesis no step beneath it takes up discharges nothing.
#[test]
fn a_withdrawn_budget_or_criterion_is_not_said_of_a_test() {
    let test = r#"{"test":"t_test","alpha":{"value":"0.05","source":{"design_node":"con:level"}},
        "p_value":{"value":"0.01"},"decision":"reject H0","reject_h0":true,"n":["12","12"]}"#;
    let of_a_test = Design::new()
        .with(
            record::CONSTRAINT,
            "con:level",
            props! { "name" => "level" },
        )
        .need("req:later", "accepted")
        .decision("dec:later", "accepted")
        .with(
            record::VERIFICATION,
            "ver:t",
            props! { "status" => "passing", "hypothesis_test" => test,
            "criteria_at_data" => r#"{"nodes":[]}"# },
        )
        .link(
            link::CONSTRAINS,
            "con:level",
            "ver:t",
            props! { "contribution" => 0.05 },
        )
        .link(link::VERIFIES, "ver:t", "req:later", Properties::new())
        .link(link::GOVERNED_BY, "ver:t", "dec:later", Properties::new());
    let read = |design: &Design| says(design, "ver:t").test_reading.expect("a test");

    let stands = read(&of_a_test);
    assert_eq!(stands.alpha_spent.unwrap().contribution, Some(0.05));
    assert_eq!(
        stands.criteria_unlocked,
        ["con:level", "dec:later", "req:later"]
    );

    let gone = read(
        &of_a_test
            .clone()
            .withdrawn("con:level")
            .withdrawn("req:later")
            .withdrawn("dec:later"),
    );
    assert!(gone.alpha_spent.is_none());
    assert!(gone.criteria_unlocked.is_empty());
}

#[test]
fn a_step_that_rests_on_no_use_of_the_hypothesis_discharges_nothing() {
    let design = Design::new()
        .statement("req:h", "hypothesis")
        .statement("req:c", "theorem")
        .statement("req:d", "theorem")
        .given("req:a", "axiom")
        .with(record::INFERENCE, "inf:uses", props! { "rule" => "all" })
        .link(link::CONCLUDES, "inf:uses", "req:c", Properties::new())
        .assumes("inf:uses", "req:h")
        .step_saying(
            "inf:elsewhere",
            props! { "rule" => "all", "discharges" => list(&["req:h"]) },
            &["req:a"],
            "req:d",
        );
    assert_eq!(states(&design, "req:h").0, "assumed");
}

/// The list is cut at a hundred in order of id and says how many there are.
#[test]
fn more_foundations_than_are_listed_are_counted() {
    let mut design = Design::new().statement("req:c", "theorem");
    let grounds: Vec<String> = (0..103).map(|i| format!("req:{i:03}")).collect();
    for id in &grounds {
        design = design.given(id, "axiom");
    }
    let taken: Vec<&str> = grounds.iter().rev().map(String::as_str).collect();
    let design = design.step("inf:s", "all", &taken, "req:c");
    let read = says(&design, "req:c").foundations.unwrap();
    assert_eq!(
        (read.total, read.capped, read.foundations.len()),
        (103, true, 100)
    );
    assert!(read.foundations.iter().map(|f| &f.id).eq(&grounds[..100]));
}

/// A record in no line of reasoning is asked what it takes to know that, and says nothing.
#[test]
fn a_record_outside_all_reasoning_says_nothing_and_costs_next_to_nothing() {
    let plain = StandInReader::new()
        .with_record(
            record::REQUIREMENT,
            "req:r",
            props! { "status" => "accepted" },
        )
        .with_record(
            record::CAPABILITY,
            "cap:c",
            props! { "status" => "realized" },
        )
        .with_record(
            record::VERIFICATION,
            "ver:v",
            props! { "status" => "passing" },
        );
    let with_a_step = plain
        .with_counter(ReadCounter::new())
        .with_record(record::REQUIREMENT, "req:c", Properties::new())
        .with_record(record::INFERENCE, "inf:s", Properties::new())
        .with_link(link::CONCLUDES, "inf:s", "req:c", Properties::new());
    for (design, most) in [(plain, 2), (with_a_step, 3)] {
        let kept = StandInKept::over(&design);
        for id in ["req:r", "cap:c", "ver:v"] {
            let outside = TheDesign::of(&design, Some(&kept));
            let r = Reasoning::of(&design, Some(&kept), &outside).unwrap();
            let of = record_of(&r, id);
            let before = design.counter().total();
            let reading = r.record_reading(&of).unwrap();
            let reads = design.counter().total() - before;
            assert_eq!(serde_json::to_string(&reading).unwrap(), "{}", "{id}");
            assert!(reads <= most, "{reads} reads for {id}");
        }
    }
}

/// Everything every claim and step of a long chain says, asked one after another, costs reads that grow with the chain.
#[test]
fn every_record_of_a_long_chain_says_all_in_reads_that_grow_with_its_length() {
    let reads = |steps: usize| {
        let design = chain(steps);
        let kept = StandInKept::over(&design);
        let outside = TheDesign::of(&design, Some(&kept));
        let r = Reasoning::of(&design, Some(&kept), &outside).unwrap();
        let before = design.counter().total();
        for i in 0..steps {
            let claim = r
                .record_reading(&record_of(&r, &format!("req:{i:03}")))
                .unwrap();
            let proof = claim.proof_status.unwrap();
            // The steps are counted beneath a line that holds, and none does past the bound.
            let holds = steps - i < DEPTH;
            let (status, counted) = if holds {
                (ProofStatus::Shown, steps - i)
            } else {
                (ProofStatus::Unproven, 0)
            };
            assert_eq!((proof.status, proof.total_steps), (status, counted), "{i}");
            assert_eq!(claim.foundations.unwrap().total, 1);
            r.record_reading(&record_of(&r, &format!("inf:{i:03}")))
                .unwrap();
        }
        design.counter().total() - before
    };
    let (short, long) = (reads(125), reads(1_000));
    assert!(long < short * 9, "{short} for 125, {long} for 1,000");
    assert!(long < 20 * 1_000, "{long} reads for 1,000 steps");
}

/// A party's claim on a statement carries to what rests on it, until the statement is withdrawn.
#[test]
fn a_withdrawn_statement_carries_no_partys_claim() {
    let says_so = props! { "statement_kind" => "proposition", "claimed_by" => "The mill" };
    let design = Design::new()
        .with(record::REQUIREMENT, "req:ground", says_so)
        .statement("req:claim", "proposition")
        .step("inf:s", "all", &["req:ground"], "req:claim");
    let status = |design: &Design| says(design, "req:claim").proof_status.unwrap().status;
    assert_eq!(status(&design), ProofStatus::Claimed);
    let gone = design.withdrawn("req:ground");
    assert_eq!(status(&gone), ProofStatus::Unproven);
}

/// A walk to the ground keeps its own list: a chain twenty times longer than the bound fits the two megabytes of stack
/// a thread is given.
#[test]
fn a_walk_far_past_the_bound_fits_a_threads_stack() {
    on_a_threads_stack(|| {
        let design = Design(chain(20 * DEPTH));
        let claim = says(&design, "req:000");
        assert_eq!(claim.foundations.unwrap().total, 1);
        design.ask(|r| r.claimants_of("req:000", &BTreeSet::new()).unwrap());
    });
}
