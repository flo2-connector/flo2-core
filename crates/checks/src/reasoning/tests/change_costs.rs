//! What it costs to work out a change, counted in reads and never timed, and that it comes to an end.

use graph::stand_in::StandInReader;
use graph::{Properties, ReadKind, props};
use schema::names::{link, record};
use views::stand_in::StandInKept;

use super::super::Reasoning;
use super::super::outside::TheDesign;
use super::super::rules::DEPTH;
use super::Design;
use super::circles::{chain, on_a_threads_stack};
use crate::check::ChecksError;

fn claim(i: usize) -> String {
    format!("req:{i:03}")
}

/// Ask the change of each seed, one after another, of one commit: how many steps each reached, and the reads.
fn changes(design: &StandInReader, seeds: &[String]) -> (Vec<usize>, u64) {
    let kept = StandInKept::over(design);
    let outside = TheDesign::of(design, Some(&kept));
    let before = design.counter().total();
    let r = Reasoning::of(design, Some(&kept), &outside).unwrap();
    let reached = seeds
        .iter()
        .map(|seed| r.change(&[seed]).unwrap().inferences.len())
        .collect();
    (reached, design.counter().total() - before)
}

/// A change to each claim of a chain far longer than the bound costs, over all of them, a number of reads that grows
/// with the chain. So it does where every claim has a second route, resting on another long chain, which each row asks
/// about, and where somebody claims the ground, which each row walks down to.
#[test]
fn a_change_to_every_claim_of_a_long_chain_costs_reads_that_grow_with_its_length() {
    let plain = |steps: usize| Design(chain(steps));
    let with_more = |steps: usize| {
        let says = props! { "statement_kind" => "proposition", "claimed_by" => "The mill" };
        let mut design = Design(chain(steps)).with(record::REQUIREMENT, &claim(steps), says);
        for i in 0..steps {
            let (other, next) = (format!("req:o{i:03}"), format!("req:o{:03}", i + 1));
            design = design
                .statement(&other, "proposition")
                .step(&format!("inf:o{i:03}"), "all", &[&next], &other)
                .step(&format!("inf:to-{i:03}"), "all", &[&other], &claim(i));
        }
        design.statement(&format!("req:o{steps:03}"), "proposition")
    };
    let each = |steps: usize| (0..=steps).map(claim).collect::<Vec<_>>();
    for (design, fewer, more) in [
        (&plain as &dyn Fn(usize) -> Design, 100, 500),
        (&with_more, 40, 200),
    ] {
        let (_, short) = changes(&design(fewer).0, &each(fewer));
        let (reached, long) = changes(&design(more).0, &each(more));
        assert!(long < short * 6, "{short} for {fewer}, {long} for {more}");
        assert!(long < 40 * more as u64, "{long} reads for {more} steps");
        let most = reached.into_iter().max();
        assert!(most <= Some(DEPTH), "a claim past the bound never held");
    }
}

/// Every route to one claim is lost at once, and each names those that still hold it: the claim is worked out once.
#[test]
fn a_claim_with_many_routes_is_worked_out_once() {
    let design = |routes: usize| {
        let mut design = Design::new()
            .given("req:a", "axiom")
            .given("req:b", "axiom")
            .statement("req:c", "theorem");
        for i in 0..routes {
            design = design.step(&format!("inf:{i:03}"), "any", &["req:a", "req:b"], "req:c");
        }
        design.0
    };
    let (short, long) = (design(50), design(400));
    let seed = ["req:a".to_string()];
    let (few, many) = (changes(&short, &seed), changes(&long, &seed));
    assert_eq!((few.0, many.0), (vec![50], vec![400]));
    assert!(many.1 < few.1 * 9, "{} reads and {}", few.1, many.1);
}

/// A seed that takes no part costs a few reads and one pass over what the design says of its steps and its argued links,
/// made once for a commit. A design with no step is not asked for any.
#[test]
fn a_seed_that_takes_no_part_costs_next_to_nothing() {
    let with = |steps: usize| {
        let mut design = Design(chain(steps));
        for i in 0..20 {
            design = design
                .with(record::CAPABILITY, &format!("cap:{i}"), Properties::new())
                .need(&format!("req:n{i}"), "accepted")
                .link(
                    link::SATISFIES,
                    &format!("cap:{i}"),
                    &format!("req:n{i}"),
                    Properties::new(),
                );
        }
        design.0
    };
    let seeds: Vec<String> = (0..20).map(|i| format!("cap:{i}")).collect();
    let design = with(500);
    let (reached, reads) = changes(&design, &seeds);
    assert!(reached.iter().all(|n| *n == 0));
    assert!(reads < 200, "{reads} reads for twenty seeds");
    assert_eq!(design.counter().get(ReadKind::RecordsOfType), 1);
    let none = StandInReader::new().with_record(record::CAPABILITY, "cap:0", Properties::new());
    changes(&none, &seeds[..1]);
    assert_eq!(none.counter().get(ReadKind::RecordsOfType), 0);
}

/// Stopped at any read of it, or where a read fails, a change is an error and never a shorter answer.
#[test]
fn a_change_that_is_stopped_or_whose_read_fails_is_an_error() {
    let whole = changes(&chain(30), &[claim(30)]).1;
    assert!(whole > 50, "{whole}");
    for asks in (1..whole).step_by(7) {
        let design = chain(30).stopped_from_read(asks);
        let outside = TheDesign::of(&design, None);
        let read = Reasoning::of(&design, None, &outside).and_then(|r| r.change(&["req:030"]));
        assert!(matches!(read, Err(ChecksError::Stopped)), "at read {asks}");
    }
    let failing = chain(30).failing(ReadKind::LinksIn, None, "the disk is gone");
    let outside = TheDesign::of(&failing, None);
    let r = Reasoning::of(&failing, None, &outside).unwrap();
    assert!(r.change(&["req:030"]).is_err());
}

/// The longest walk there is, on the two megabytes of stack a thread is given: every step down to the bound.
#[test]
fn a_change_at_the_ground_of_a_chain_fits_a_threads_stack() {
    on_a_threads_stack(|| {
        let (reached, _) = changes(&chain(DEPTH + 20), &[claim(DEPTH + 20)]);
        assert_eq!(reached, [DEPTH]);
    });
}

/// What a change does is the same whatever was asked before it, with everything kept from one ask to the next.
#[test]
fn a_change_does_the_same_whatever_was_asked_first() {
    let design = chain(DEPTH + 6);
    let kept = StandInKept::over(&design);
    let outside = TheDesign::of(&design, Some(&kept));
    let r = Reasoning::of(&design, Some(&kept), &outside).unwrap();
    let ground = claim(DEPTH + 6);
    let told = || serde_json::to_value(r.change(&[&ground]).unwrap()).unwrap();
    let first = told();
    for i in (0..=DEPTH + 6).rev() {
        r.truth(&claim(i)).unwrap();
    }
    assert_eq!(told(), first);
}
