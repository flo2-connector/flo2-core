//! A line of reasoning read back, beside what is said of each record in it: one reading of a claim, whichever reply asks.
//!
//! What the report says of the captured designs as a whole is held to reflow2's replies in `crates/tools/tests/`
//! (`reflow2_reasoning.rs`, `reasoning_read_back.rs`).

use graph::props;
use serde_json::{Value as Json, json};

use super::Design;
use super::captured::{apart, captured, design};
use crate::reasoning::claim::ClaimReading;
use crate::reasoning::prediction_order::{Order, order};

/// The claim as the report reads it, set beside all that is said of the record by itself: every part the two share must be
/// one and the same.
fn beside_the_record(claim: &ClaimReading, says: &Json, at: &str, out: &mut Vec<String>) {
    let claim = json!(claim);
    let mut same =
        |part: &str, there: &Json| apart(&claim[part], there, &format!("{at}.{part}"), out);
    same("statement", &says["statement_reading"]);
    same("reason_to_exist", &says["reason_to_exist"]);
    same("check_conditions", &says["check_conditions"]);
    let of_the_proof = &says["proof_status"];
    if !of_the_proof.is_null() {
        same("proof_status", &of_the_proof["status"]);
        if !of_the_proof["given"].is_null() {
            same("given", &of_the_proof["given"]);
        }
    }
}

#[test]
fn every_claim_reads_as_its_own_record_does_and_as_every_step_that_takes_it_up() {
    let (mut claims, mut steps, mut premises, mut out) = (0, 0, 0, Vec::new());
    let mut asked_otherwise = 0;
    for captured in captured() {
        let name = captured["name"].as_str().unwrap();
        design(&captured["export"]).ask(|r| {
            let walked = r.walked(None, usize::MAX).unwrap().unwrap();
            assert!(walked.not_walked.is_empty());
            for id in &walked.order {
                claims += 1;
                let claim = r.claim(id).unwrap();
                let record = r.held(id).unwrap().unwrap();
                let says = json!(r.record_reading(&record).unwrap());
                let at = format!("{name} | {id}");
                beside_the_record(&claim, &says, &at, &mut out);
                for step in &claim.support {
                    steps += 1;
                    let id = &step.reading.inference;
                    let record = r.held(id).unwrap().unwrap();
                    let says = json!(r.record_reading(&record).unwrap());
                    let at = format!("{at} | {id}");
                    apart(
                        &json!(step.reading),
                        &says["inference_reading"],
                        &at,
                        &mut out,
                    );
                    for premise in &step.reading.premises {
                        // What is asked of these is another question than whether they hold by themselves: a premise read as
                        // its owner's intent or as delivered; one assumed, which is held inside the step; a falsum, which
                        // is asked for the contradiction it shows; and one on the 64th step, past which nothing is read.
                        // The step's own record says the same words of each, as was compared above.
                        let why = json!(premise.why).to_string();
                        if premise.reads_as.is_some()
                            || premise.role.is_some()
                            || why.contains("a falsum (⊥)")
                            || (name == "a_chain_past_the_depth" && premise.id == "req:link-063")
                        {
                            asked_otherwise += 1;
                            continue;
                        }
                        premises += 1;
                        let read = r.truth(&premise.id).unwrap();
                        let (here, there) = (json!(premise.truth), json!(read.truth));
                        apart(&here, &there, &format!("{at} | {}", premise.id), &mut out);
                        apart(&json!(premise.why), &json!(read.why), &at, &mut out);
                    }
                }
            }
        });
    }
    assert!(out.is_empty(), "{} differ:\n{}", out.len(), out.join("\n"));
    assert!(
        asked_otherwise < premises / 5,
        "{asked_otherwise} of {premises}"
    );
    assert!(
        claims > 1_500 && steps > 700 && premises > 700,
        "{claims}, {steps}, {premises}"
    );
}

/// A walk over the whole design comes to every claim of the reasoning, and one from a claim to nothing that has no part in it.
#[test]
fn a_read_of_the_whole_begins_at_the_top_of_each_line_and_one_of_a_claim_at_the_claim() {
    let design = Design::new()
        .given("req:ground", "axiom")
        .statement("req:middle", "lemma")
        .statement("req:top", "theorem")
        .statement("req:other", "theorem")
        .statement("req:against", "objection")
        .step("inf:1", "all", &["req:ground"], "req:middle")
        .step("inf:2", "all", &["req:middle"], "req:top")
        .objects("req:against", "inf:2");
    let walked = |claim: Option<&str>, most: usize| {
        design.ask(|r| {
            r.walked(claim, most)
                .unwrap()
                .map(|w| (w.roots, w.order, w.not_walked))
        })
    };
    let ids = |ids: &[&str]| -> Vec<String> { ids.iter().map(|id| (*id).to_string()).collect() };
    let (roots, order, left) = walked(None, 500).unwrap();
    assert_eq!(roots, ids(&["req:other", "req:top"]));
    let whole = [
        "req:other",
        "req:top",
        "req:against",
        "req:middle",
        "req:ground",
    ];
    assert_eq!((order, left), (ids(&whole), ids(&[])));
    // Held to two, it says what it came to and did not read.
    let (_, order, left) = walked(None, 2).unwrap();
    assert_eq!(order, ids(&whole[..2]));
    assert_eq!(left, ids(&["req:against", "req:middle"]));
    let (roots, order, _) = walked(Some("req:middle"), 500).unwrap();
    assert_eq!(roots, ids(&["req:middle"]));
    assert_eq!(order, ids(&["req:middle", "req:ground"]));
    assert!(walked(Some("req:nowhere"), 500).is_none());
}

/// The owner's rule: what an accepted decision has withdrawn, and a requirement marked dropped, begins no line.
#[test]
fn what_counts_nowhere_begins_no_line() {
    let design = Design::new()
        .given("req:ground", "axiom")
        .statement("req:gone", "theorem")
        .statement("req:stands", "theorem")
        .with(
            "Requirement",
            "req:dropped",
            props! { "statement_kind" => "theorem", "status" => "dropped" },
        )
        .step("inf:gone", "all", &["req:ground"], "req:gone")
        .step("inf:stands", "all", &["req:ground"], "req:stands")
        .withdrawn("req:gone");
    let roots = design.ask(|r| r.walked(None, 500).unwrap().unwrap().roots);
    assert_eq!(roots, ["req:stands"]);
}

#[test]
fn a_time_is_compared_only_where_it_was_recorded_here() {
    use graph::{StampOrigin, Stamps};
    let at = |created: Option<&str>, changed: Option<&str>, origin: StampOrigin| Stamps {
        created: created.map(str::to_string),
        changed: changed.map(str::to_string),
        words: None,
        answered: None,
        origin,
    };
    let here =
        |created: &str, changed: &str| at(Some(created), Some(changed), StampOrigin::Written);
    let result = here("2026-03-02T00:00:00Z", "2026-03-09T00:00:00Z");
    let of = |prediction: &Stamps| order(prediction, &result).0;
    let (before, after) = ("2026-03-01T00:00:00Z", "2026-03-03T00:00:00Z");
    assert_eq!(of(&here(before, before)), Order::StatedBeforeTheResult);
    assert_eq!(of(&here(before, after)), Order::RevisedAfterTheResult);
    assert_eq!(of(&here(after, after)), Order::StatedAfterTheResult);
    let never_said = at(None, Some(after), StampOrigin::Written);
    assert_eq!(of(&never_said), Order::ChangedAfterTheResult);
    let imported = at(Some(before), Some(before), StampOrigin::Imported);
    assert_eq!(of(&imported), Order::ImportedNotRecordedHere);
    let unstamped = at(None, None, StampOrigin::Written);
    assert_eq!(of(&unstamped), Order::NotRecorded);
}
