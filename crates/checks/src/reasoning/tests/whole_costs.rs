//! What it costs to say what a whole design owes on its reasoning, counted in reads and never timed, and that it comes
//! to an end: stopped, or with a read that fails, it is an error and never a shorter list.

use graph::stand_in::StandInReader;
use graph::{Properties, ReadKind, StopSignal, props};
use schema::names::{link, record};
use views::stand_in::StandInKept;

use super::super::Reasoning;
use super::super::outside::TheDesign;
use super::super::rules::DEPTH;
use super::Design;
use super::circles::{chain, fan, on_a_threads_stack};
use crate::check::ChecksError;

/// Everything asked of a whole design, the debt first, and how many conclusions claim too much.
fn all(r: &Reasoning<'_>) -> Result<usize, ChecksError> {
    r.debt()?;
    r.reasoning_not_as_stated()?;
    r.unconfirmed_reasoning()?;
    r.single_points()?;
    each_delivered(r)?;
    let claims_too_much = r.conclusion_does_not_follow()?;
    Ok(claims_too_much.map_or(0, |f| f.affected_ids.len() / 2))
}

/// Whether each requirement is delivered, as the reports ask it.
fn each_delivered(r: &Reasoning<'_>) -> Result<(), ChecksError> {
    for need in r.view.records_of_type(record::REQUIREMENT)? {
        r.delivered(&need?.id)?;
    }
    Ok(())
}

/// The reads of asking it all of one commit, and of asking it again.
fn reads(design: &StandInReader) -> (u64, u64) {
    let kept = StandInKept::over(design);
    let outside = TheDesign::of(design, Some(&kept));
    let ask = || {
        let before = design.counter().total();
        let r = Reasoning::of(design, Some(&kept), &outside).unwrap();
        all(&r).unwrap();
        design.counter().total() - before
    };
    (ask(), ask())
}

/// A long chain: as it is; with every claim marked met, which past the bound says more than its steps do; with a second
/// line to every claim, which each is asked for a single point; and with every step resting on an assumption of its own.
#[test]
fn what_a_long_chain_owes_costs_reads_that_grow_with_its_length() {
    let plain = |steps: usize| chain(steps);
    let claimed = |steps: usize| {
        let mut design = Design(chain(steps));
        for i in 0..steps {
            design = design.need(&format!("req:{i:03}"), "met");
        }
        design.0
    };
    let two_lines = |steps: usize| {
        let mut design = Design(chain(steps));
        for i in 0..steps {
            let (id, next) = (format!("req:{i:03}"), format!("req:{:03}", i + 1));
            design = design.step(&format!("inf:o{i:03}"), "all", &[&next], &id);
        }
        design.0
    };
    let assuming = |steps: usize| {
        let mut design = Design(chain(steps));
        for i in 0..steps {
            let assumed = format!("req:h{i:03}");
            design = design
                .statement(&assumed, "hypothesis")
                .assumes(&format!("inf:{i:03}"), &assumed);
        }
        design.0
    };
    for design in [
        &plain as &dyn Fn(usize) -> StandInReader,
        &claimed,
        &two_lines,
        &assuming,
    ] {
        let (fewer, more) = (80, 400);
        let ((short, _), (long, again)) = (reads(&design(fewer)), reads(&design(more)));
        assert!(long < short * 6, "{short} for {fewer}, {long} for {more}");
        assert!(long < 30 * more as u64, "{long} reads for {more} steps");
        assert!(again < 10 * more as u64, "{again} reads the second time");
    }
}

/// A design with no step and no statement is asked for no step, no contradiction and no equivalence.
#[test]
fn a_design_with_no_step_costs_next_to_nothing() {
    let mut design = StandInReader::new();
    for i in 0..200 {
        design = design
            .with_record(record::CAPABILITY, &format!("cap:{i}"), Properties::new())
            .with_record(
                record::DECISION,
                &format!("dec:{i}"),
                props! { "status" => "accepted" },
            )
            .with_link(
                link::GOVERNED_BY,
                &format!("cap:{i}"),
                &format!("dec:{i}"),
                Properties::new(),
            );
    }
    // The design keeps count of its steps, as an open one does.
    let kept = StandInKept::over(&design);
    let outside = TheDesign::of(&design, Some(&kept));
    let r = Reasoning::of(&design, Some(&kept), &outside).unwrap();
    let before = design.counter().total();
    r.debt().unwrap();
    r.reasoning_not_as_stated().unwrap();
    r.unconfirmed_reasoning().unwrap();
    r.conclusion_does_not_follow().unwrap();
    r.single_points().unwrap();
    assert_eq!(design.counter().total() - before, 0);
}

/// A design in which every part of it has something to read.
fn a_little_of_everything() -> StandInReader {
    Design(chain(12))
        .need("req:000", "met")
        .step("inf:o000", "all", &["req:001"], "req:000")
        .statement("req:h", "hypothesis")
        .assumes("inf:005", "req:h")
        .decision("dec:a", "accepted")
        .step("inf:a", "all", &["req:003"], "dec:a")
        .link(link::GOVERNED_BY, "req:000", "dec:a", Properties::new())
        .objects("req:h", "req:004")
        .link(link::EQUIVALENT_TO, "req:002", "req:003", Properties::new())
        .0
}

#[test]
fn stopped_or_with_a_read_that_fails_it_is_an_error() {
    let ask = |design: &StandInReader| {
        let outside = TheDesign::of(design, None);
        Reasoning::of(design, None, &outside).and_then(|r| all(&r))
    };
    let design = a_little_of_everything();
    ask(&design).unwrap();
    let whole = design.counter().total();
    assert!(whole > 50, "{whole}");
    for asks in 1..=whole {
        let stopped = a_little_of_everything().stopped_from_read(asks);
        let read = ask(&stopped);
        assert!(matches!(read, Err(ChecksError::Stopped)), "at read {asks}");
    }
    for kind in [
        ReadKind::RecordsOfType,
        ReadKind::LinksIn,
        ReadKind::LinksOut,
        ReadKind::LinksOfType,
    ] {
        let failing = a_little_of_everything().failing(kind, None, "the disk is gone");
        assert!(ask(&failing).is_err(), "{kind:?}");
    }
}

type Ask = fn(&Reasoning<'_>) -> Result<(), ChecksError>;

/// Where circles make a claim's reading go on without end, so does what is asked of the whole design, until it is
/// stopped: never a debt with that claim left out.
#[test]
fn circles_with_no_end_to_them_are_stopped_and_give_no_value() {
    let asks: [Ask; 5] = [
        |r| r.debt().map(|_| ()),
        |r| r.reasoning_not_as_stated().map(|_| ()),
        |r| r.unconfirmed_reasoning().map(|_| ()),
        |r| r.conclusion_does_not_follow().map(|_| ()),
        each_delivered,
    ];
    for ask in asks {
        // One claim that says it holds, and one nobody has accepted, for the last two to ask about.
        let met = Design(fan(40, true))
            .need("req:top", "met")
            .need("req:00a", "proposed");
        let ends = std::time::Instant::now() + std::time::Duration::from_millis(100);
        let design = met.0.with_stop(StopSignal::new().with_time(ends));
        let outside = TheDesign::of(&design, None);
        let r = Reasoning::of(&design, None, &outside).unwrap();
        assert!(matches!(ask(&r), Err(ChecksError::Stopped)));
    }
}

/// The longest walk there is, on the two megabytes of stack a thread is given.
#[test]
fn a_chain_past_the_bound_fits_a_threads_stack() {
    on_a_threads_stack(|| {
        reads(&chain(DEPTH + 20));
    });
}
