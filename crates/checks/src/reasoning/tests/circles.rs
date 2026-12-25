//! Circles and long chains: a circle has no verdict, every claim reads the same whatever was asked first, a circle is
//! worked out once and not once for each path into it, and a chain past the bound reads unknown.

use graph::stand_in::StandInReader;
use graph::{Properties, StopSignal, props};
use schema::names::{link, record};
use views::stand_in::StandInKept;

use super::super::Reasoning;
use super::super::circles::WALKS_FIRST;
use super::super::outside::TheDesign;
use super::super::rules::DEPTH;
use super::super::rules::Truth::{Fails, Holds, Unknown};
use super::Design;
use crate::check::ChecksError;

/// Everything the reading of a claim says, for comparing two.
fn read(r: &Reasoning<'_>, id: &str) -> super::super::Read {
    r.truth(id).unwrap()
}

/// Read every claim of the design in this order, each reading kept for the next.
fn read_in_order(design: &StandInReader, order: &[&str]) -> Vec<(String, super::super::Read)> {
    let kept = StandInKept::over(design);
    let outside = TheDesign::of(design, Some(&kept));
    let r = Reasoning::of(design, Some(&kept), &outside).unwrap();
    let mut all: Vec<_> = order
        .iter()
        .map(|id| (id.to_string(), read(&r, id)))
        .collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    all
}

/// Two claims that rest on each other, one of them with a line of its own; three objections in a circle; and two that
/// object to each other.
fn circles() -> Design {
    Design::new()
        .statement("req:a", "proposition")
        .statement("req:b", "proposition")
        .statement("req:c", "proposition")
        .given("req:ground", "axiom")
        .step("inf:a", "all", &["req:b"], "req:a")
        .step("inf:b", "all", &["req:a"], "req:b")
        .step("inf:b2", "all", &["req:ground"], "req:b")
        .step("inf:c", "all", &["req:a", "req:b"], "req:c")
        .given("req:x", "proposition")
        .given("req:y", "proposition")
        .given("req:z", "proposition")
        .objects("req:x", "req:y")
        .objects("req:y", "req:z")
        .objects("req:z", "req:x")
        .given("req:p", "proposition")
        .given("req:q", "proposition")
        .objects("req:p", "req:q")
        .objects("req:q", "req:p")
}

const CLAIMS: [&str; 9] = [
    "req:a", "req:b", "req:c", "req:p", "req:q", "req:x", "req:y", "req:z", "inf:a",
];

#[test]
fn a_circle_has_no_verdict_and_a_line_outside_it_still_counts() {
    let design = circles();
    for (id, reads) in [
        ("req:a", Holds),
        ("req:b", Holds),
        ("req:c", Holds),
        ("req:x", Unknown),
        ("req:y", Unknown),
        ("req:z", Unknown),
        ("req:p", Unknown),
        ("req:q", Unknown),
    ] {
        assert_eq!(design.truth(id), reads, "{id}");
    }
    let alone = Design::new()
        .statement("req:a", "proposition")
        .statement("req:b", "proposition")
        .step("inf:a", "all", &["req:b"], "req:a")
        .step("inf:b", "all", &["req:a"], "req:b");
    assert_eq!(alone.truth("req:a"), Unknown);
    assert_eq!(alone.reads("inf:a").verdict, Unknown);
}

/// reflow2: `reasoning_is_evaluated_once_per_report`, "every reading is as it was": what is kept changes no answer.
#[test]
fn a_claim_reads_the_same_whatever_is_asked_first() {
    let design = circles();
    // Alone, with nothing kept from another question.
    let mut alone: Vec<_> = CLAIMS
        .iter()
        .map(|id| (id.to_string(), design.ask(|r| read(r, id))))
        .collect();
    alone.sort_by(|a, b| a.0.cmp(&b.0));
    for first in 0..CLAIMS.len() {
        let mut order = CLAIMS;
        order.rotate_left(first);
        assert_eq!(read_in_order(&design.0, &order), alone, "{order:?}");
        order.reverse();
        assert_eq!(read_in_order(&design.0, &order), alone, "{order:?}");
    }
}

/// A claim over layers of two claims, each resting on both of the next, and the last layer on the first claim or, with
/// `both`, on both claims of the first layer: two to the power of the layers paths lead round it.
pub(super) fn fan(layers: usize, both: bool) -> StandInReader {
    let claim = |layer: usize, side: &str| format!("req:{layer:02}{side}");
    let mut design = Design::new().statement("req:top", "proposition").step(
        "inf:top",
        "any",
        &["req:00a", "req:00b"],
        "req:top",
    );
    for layer in 0..layers {
        for side in ["a", "b"] {
            let id = claim(layer, side);
            let premises = if layer + 1 < layers {
                vec![claim(layer + 1, "a"), claim(layer + 1, "b")]
            } else if both {
                vec![claim(0, "a"), claim(0, "b")]
            } else {
                vec!["req:top".to_string()]
            };
            let premises: Vec<&str> = premises.iter().map(String::as_str).collect();
            design = design.statement(&id, "proposition").step(
                &format!("inf:{layer:02}{side}"),
                "any",
                &premises,
                &id,
            );
        }
    }
    design.0
}

/// Counted in reads, never timed. Without the memory a fan of 24 layers is read some sixteen million times over.
#[test]
fn a_fan_of_circles_is_worked_out_once() {
    let reads = |layers: usize| {
        let design = fan(layers, false);
        let outside = TheDesign::of(&design, None);
        let r = Reasoning::of(&design, None, &outside).unwrap();
        assert_eq!(read(&r, "req:top").truth, Unknown);
        design.counter().total()
    };
    let (small, large) = (reads(12), reads(24));
    assert!(large < 1_000, "{large} reads for 24 layers");
    assert!(
        large < small * 4,
        "{small} reads for 12 layers, {large} for 24"
    );
}

/// Claims that each go against every other, as the first letters of what is made of them say: some with a step of their
/// own under a supposition, some refuted from outside, all but one of them so, or granted by a reply that rests on
/// another.
fn rivals(many: usize, made: &str) -> Design {
    let id = |i: usize| format!("req:rival-{i:03}");
    let mut design = Design::new();
    for i in 0..many {
        design = design.given(&id(i), "proposition");
        let others = (0..many).filter(|j| *j != i);
        design = others.fold(design, |design, j| design.objects(&id(i), &id(j)));
        let (step, by) = (format!("inf:{i:03}"), format!("req:by-{i:03}"));
        design = match made {
            "argued" => {
                let supposed = format!("req:supposed-{i:03}");
                design
                    .statement(&supposed, "hypothesis")
                    .given(&by, "axiom")
                    .step(&step, "all", &[&by], &id(i))
                    .assumes(&step, &supposed)
            }
            "refuted" if i % 3 == 0 => design.given(&by, "proposition").objects(&by, &id(i)),
            "one left" if i > 0 => design.given(&by, "proposition").objects(&by, &id(i)),
            "granted" => design
                .statement(&by, "proposition")
                .step(&step, "any", &[&id((i + 1) % many)], &by)
                .concedes(&by, &id(i), None),
            _ => design,
        };
    }
    design
}

/// Claims that all go against each other read each other round in as many ways as there are orders of them, and what one
/// of them reads could depend on which of the others are being read. It is worked out in a number of readings that
/// grows no faster than the cube of theirs, and where nothing decides one of them, than the square: counted, never
/// timed. Walked, 30 of them take more than the age of the universe.
#[test]
fn rivals_are_read_in_time() {
    let worked_out = |many: usize, made: &str| {
        let design = rivals(many, made).0;
        let outside = TheDesign::of(&design, None);
        let r = Reasoning::of(&design, None, &outside).unwrap();
        for i in 0..many {
            let id = format!("req:rival-{i:03}");
            let reads = match made {
                "refuted" if i % 3 == 0 => Fails,
                "one left" if i > 0 => Fails,
                "one left" => Holds,
                _ => Unknown,
            };
            assert_eq!(read(&r, &id).truth, reads, "{made} {id}");
            r.objections_to(&id).unwrap();
        }
        (r.worked_out.get(), design.counter().total())
    };
    for (made, power) in [
        ("plain", 2),
        ("argued", 2),
        ("granted", 2),
        ("refuted", 3),
        ("one left", 3),
    ] {
        let (few, reads_for_few) = worked_out(10, made);
        let (many, reads_for_many) = worked_out(40, made);
        assert!(many < few * 4_usize.pow(power), "{made}: {few}, {many}");
        assert!(
            reads_for_many <= reads_for_few * 5,
            "{made}: {reads_for_few}, {reads_for_many}"
        );
    }
}

/// Circles beneath circles, each found and gone over while the one above it is, as deep as the bound lets it, on the two
/// megabytes of stack a thread is given.
#[test]
fn circles_beneath_circles_fit_a_threads_stack() {
    on_a_threads_stack(|| {
        for first in [0, WALKS_FIRST] {
            let (one, other) = (|i| format!("req:{i:03}a"), |i| format!("req:{i:03}b"));
            let mut design = Design::new();
            for i in 0..DEPTH + 10 {
                design = design
                    .given(&one(i), "proposition")
                    .given(&other(i), "proposition")
                    .objects(&one(i), &other(i))
                    .objects(&other(i), &one(i))
                    .objects(&one(i + 1), &one(i));
            }
            let outside = TheDesign::of(&design.0, None);
            let mut r = Reasoning::of(&design.0, None, &outside).unwrap();
            r.walks_first = Some(first);
            for id in [one(0), other(30)] {
                assert_eq!(read(&r, &id).truth, Unknown, "{id}");
            }
        }
    });
}

/// Where the fan closes on every claim of a layer, what a claim reads depends on the whole way it was reached, by the
/// rule for circles itself, and no memory of readings shortens it. Such a question goes on until it is stopped, and then
/// it is an error and never a value.
#[test]
fn a_question_too_long_for_its_time_is_stopped() {
    let ends = std::time::Instant::now() + std::time::Duration::from_millis(200);
    let stop = StopSignal::new().with_time(ends);
    let design = fan(40, true).with_stop(stop);
    let outside = TheDesign::of(&design, None);
    let r = Reasoning::of(&design, None, &outside).unwrap();
    assert!(matches!(r.truth("req:top"), Err(ChecksError::Stopped)));
    // It reads each link and record once, however long it goes on.
    assert!(design.counter().total() < 2_000);
}

/// reflow2: `a_shop_sized_design_with_circles_reads_within_its_budget`, its generated design's reasoning, as a count of
/// reads in place of a time: 24 choices concluded by a step each, 32 requirements that rest on one another, and three
/// pairs of constraints that object to each other.
#[test]
fn a_design_of_fifty_six_steps_is_read_within_a_count_of_reads() {
    let (choices, chains) = (24, 32);
    let needs = 2 * choices + chains + 8;
    let choice = |i: usize| format!("dec:d{i:02}");
    let need = |j: usize| format!("req:r{j:02}");
    let limit = |c: usize| format!("con:c{:02}", c % 20);
    let mut design = Design::new();
    for i in 0..choices {
        let status = if i % 6 == 4 { "proposed" } else { "accepted" };
        design = design.decision(&choice(i), status);
    }
    for j in 0..needs {
        let status = if j % 9 == 5 { "proposed" } else { "accepted" };
        let by = choice(j % choices);
        design =
            design
                .need(&need(j), status)
                .link(link::GOVERNED_BY, &need(j), &by, Properties::new());
    }
    for c in 0..20 {
        design = design.with(record::CONSTRAINT, &limit(c), Properties::new());
    }
    for c in [0, 2, 4] {
        design = design
            .objects(&limit(c), &limit(c + 1))
            .objects(&limit(c + 1), &limit(c));
    }
    for i in 0..choices {
        let mut premises = vec![need(i), need(choices + i), limit(i)];
        let others = [i + 1, i + 5].into_iter().filter(|d| *d < choices);
        premises.extend(others.map(choice));
        let premises: Vec<&str> = premises.iter().map(String::as_str).collect();
        design = design.step(&format!("inf:d{i:02}"), "all", &premises, &choice(i));
    }
    let first = 2 * choices;
    for j in 0..chains {
        let premises = [
            choice(j % choices),
            limit(j + 3),
            need(first + j + 1),
            need(first + j + 7),
        ];
        let premises: Vec<&str> = premises.iter().map(String::as_str).collect();
        design = design.step(&format!("inf:r{j:02}"), "all", &premises, &need(first + j));
    }
    let design = design.0;
    let outside = TheDesign::of(&design, None);
    let r = Reasoning::of(&design, None, &outside).unwrap();
    for id in (0..choices).map(choice).chain((0..needs).map(need)) {
        read(&r, &id);
    }
    assert_eq!(read(&r, &limit(0)).truth, Unknown);
    let reads = design.counter().total();
    assert!(reads < 3_000, "{reads} reads");
}

/// A chain of `steps` steps from a given ground to `req:000`.
pub(super) fn chain(steps: usize) -> StandInReader {
    let mut design = Design::new().given(&format!("req:{steps:03}"), "axiom");
    for i in 0..steps {
        let (id, next) = (format!("req:{i:03}"), format!("req:{:03}", i + 1));
        design =
            design
                .statement(&id, "proposition")
                .step(&format!("inf:{i:03}"), "all", &[&next], &id);
    }
    design.0
}

/// Every claim of a chain far longer than the bound, read one after another, costs a number of reads that grows with
/// the chain and not with its square; asked again of the same commit it costs next to none. The claims nearer the
/// ground than the bound hold, and the rest are unknown. The same where every step generalizes over a variable, which
/// walks to the ground from each.
#[test]
fn every_claim_of_a_long_chain_is_read_in_reads_that_grow_with_its_length() {
    let reads = |steps: usize, generalizing: bool| {
        let mut design = Design(chain(steps));
        if generalizing {
            for i in 0..steps {
                let says = props! { "rule" => "all", "generalizes_over" => "n" };
                design = design.with(record::INFERENCE, &format!("inf:{i:03}"), says);
            }
        }
        let design = design.0;
        let kept = StandInKept::over(&design);
        let ask_all = || {
            let outside = TheDesign::of(&design, Some(&kept));
            let r = Reasoning::of(&design, Some(&kept), &outside).unwrap();
            for i in 0..=steps {
                let holds = steps - i < DEPTH;
                let reads = if holds { Holds } else { Unknown };
                assert_eq!(read(&r, &format!("req:{i:03}")).truth, reads, "{i}");
            }
        };
        let before = design.counter().total();
        ask_all();
        let first = design.counter().total() - before;
        ask_all();
        (first, design.counter().total() - before - first)
    };
    for (fewer, more, generalizing) in [(250, 2_000, false), (100, 800, true)] {
        let (short, _) = reads(fewer, generalizing);
        let (long, again) = reads(more, generalizing);
        assert!(long < 10 * more as u64, "{long} reads for {more} steps");
        assert!(long < short * 9, "{short} for {fewer}, {long} for {more}");
        assert!(again < 100, "{again} reads the second time");
    }
}

/// A chain past the bound is unknown and says so, and a claim nearer its ground holds, whichever is asked first. In
/// the two megabytes of stack a thread is given, in a build made for tests.
#[test]
fn a_chain_past_the_bound_is_unknown_whatever_is_asked_first() {
    let read = || {
        let design = chain(DEPTH + 10);
        let ways = [
            read_in_order(&design, &["req:000", "req:040"]),
            read_in_order(&design, &["req:040", "req:000"]),
        ];
        assert_eq!(ways[0], ways[1]);
        let truths: Vec<_> = ways[0].iter().map(|(_, read)| read.truth).collect();
        assert_eq!(truths, [Unknown, Holds]);
        let design = chain(DEPTH - 1);
        assert_eq!(read_in_order(&design, &["req:000"])[0].1.truth, Holds);
        let design = chain(DEPTH);
        assert_eq!(read_in_order(&design, &["req:000"])[0].1.truth, Unknown);
    };
    on_a_threads_stack(read);
}

/// Run it on the two megabytes of stack a thread is given.
pub(super) fn on_a_threads_stack(run: impl FnOnce() + Send + 'static) {
    let thread = std::thread::Builder::new().stack_size(2 << 20);
    thread.spawn(run).unwrap().join().unwrap();
}

/// Each other way one reading leads to the next, followed as deep as the bound lets it: objections to objections, pieces
/// of pieces, a piece concluded by a step that rests on a need split again, checks run against claims that rest on
/// checks, and replies that concede.
#[test]
fn every_way_down_fits_a_threads_stack() {
    let id = |i: usize| format!("req:{i:03}");
    let deep = DEPTH + 10;
    let link_each = |link_type: &str, says: fn() -> Properties| {
        let mut design = Design::new();
        for i in 0..=deep {
            design = design.need(&id(i), "accepted");
        }
        for i in 0..deep {
            design = design.link(link_type, &id(i + 1), &id(i), says());
        }
        design
    };
    let objections = link_each(link::CONTRADICTS, || props! { "alignment" => "opposing" });
    let pieces = link_each(link::DECOMPOSES, Properties::new);
    let mut in_turn = Design::new().need(&id(deep), "accepted");
    let mut checks = Design::new().given(&id(deep), "axiom");
    let mut replies = Design::new().statement(&id(deep), "objection");
    for i in 0..deep {
        let (here, next, step) = (id(i), id(i + 1), format!("inf:{i:03}"));
        in_turn = in_turn.need(&here, "accepted");
        in_turn = if i % 2 == 0 {
            in_turn.link(link::DECOMPOSES, &next, &here, Properties::new())
        } else {
            in_turn.step(&step, "all", &[&next], &here)
        };
        let check = format!("ver:{i:03}");
        checks = checks
            .statement(&here, "proposition")
            .with(
                record::VERIFICATION,
                &check,
                props! { "status" => "passing" },
            )
            .link(link::CONSTRAINS, &next, &check, Properties::new())
            .step(&step, "all", &[&check], &here);
        let reply = format!("req:reply-{i:03}");
        replies = replies
            .statement(&here, "objection")
            .given(&reply, "proposition")
            .concedes(&reply, &here, None)
            .objects(&next, &reply);
        replies = replies.objects(&next, &here);
    }
    for design in [objections, pieces, in_turn, checks, replies] {
        on_a_threads_stack(move || {
            design.ask(|r| {
                read(r, "req:000");
                r.standing("req:000").unwrap();
                r.objections_to("req:000").unwrap();
            });
        });
    }
}

/// A design that keeps count of holding no step is asked for none: a requirement costs what its delivery does.
#[test]
fn a_design_with_no_step_is_asked_for_none() {
    let design = StandInReader::new().with_record(
        record::DECISION,
        "dec:d",
        props! { "status" => "accepted" },
    );
    let kept = StandInKept::over(&design);
    let outside = TheDesign::of(&design, Some(&kept));
    let r = Reasoning::of(&design, Some(&kept), &outside).unwrap();
    let before = design.counter().get(graph::ReadKind::LinksIn);
    assert_eq!(read(&r, "dec:d").truth, Holds);
    let asked = design.counter().get(graph::ReadKind::LinksIn) - before;
    // What takes its place, and what stands against it: never what concludes it.
    assert_eq!(asked, 2);
}
