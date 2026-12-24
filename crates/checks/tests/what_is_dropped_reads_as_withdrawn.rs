//! A requirement marked `dropped` reads as one an accepted decision has withdrawn, in every report and check alike
//! (the owner's word of 2026-12-23; interface 10, section 8; detailed design 7, "What a link covers"): it is not
//! among those to be delivered, a dropped piece of a split is not needed for the whole, and one scheduled for an
//! increment no longer holds it open. Where a report says why, it says `dropped`, and that no decision withdrew it.
//! Marked back to another status it counts again. Each case is asked of every report that says what is delivered,
//! on stand-ins, and the answers are held to each other; `what_is_withdrawn_no_longer_counts.rs` asks the same of
//! what was withdrawn.

#[path = "shared/one_thread.rs"]
mod one_thread;

use checks::defects::{self, Category, Defect, run_defects};
use checks::reports::arrival::unfinished_items;
use checks::reports::behind::{Allowance, Unanswered, unanswered_behind, unanswered_in_design};
use checks::reports::closure::closure_report;
use checks::reports::graph_report::markdown;
use checks::reports::increment::Open;
use checks::reports::loop_status::open_increments;
use checks::reports::unscheduled::{accepted_unscheduled, unscheduled_among};
use checks::{Finding, FindingName, Until};
use graph::stand_in::StandInReader;
use graph::{StampOrigin, Stamps, props};
use kinds::common::definitions::{DIRECT_THREAD, view_definitions};
use one_thread::*;
use schema::names::{link, record};

/// Every status a requirement may have but `dropped` and `met`, which no split and no report of what waits needs.
const OTHERS: [&str; 3] = ["proposed", "accepted", "deferred"];

fn none() -> (Vec<Gone>, Vec<Gone>) {
    (Vec::new(), Vec::new())
}

/// The requirement itself: it is in no count, nothing is asked of it, and its increment is owed nothing for it. It
/// reads as it does withdrawn but for the word, and marked back it is what it was.
#[test]
fn a_dropped_requirement_is_not_among_those_to_be_delivered() {
    for built in [true, false] {
        let at = format!("built: {built}");
        let thread = || match built {
            true => delivered(design(), "a", REQ),
            false => design(),
        };
        let d = marked(thread(), &[REQ], "dropped");
        assert_eq!(item(&d, &at), Reads::Dropped, "{at}");
        assert_eq!(counted(&d, &at), (0, 0), "{at}");
        assert!(awaited(&d).is_empty(), "{at}");
        assert_eq!(said(&d), none(), "{at}");
        let certainty = report(&d).requirement_certainty.unwrap();
        assert_eq!((certainty.settled_out, certainty.withdrawn), (1, 0));
        assert_eq!(report(&d).maturity.bands[0].population, 0, "{at}");

        // Withdrawn as well, the withdrawal is what is said.
        let both = without(marked(thread(), &[REQ], "dropped"), &[REQ]);
        assert_eq!(item(&both, &at), Reads::Withdrawn, "{at}");
        assert_eq!(counted(&both, &at), (0, 0), "{at}");

        // Brought back, it is what it was.
        for status in OTHERS {
            let back = marked(marked(thread(), &[REQ], "dropped"), &[REQ], status);
            let how = if built { Delivered } else { Outstanding };
            assert_eq!(item(&back, &at), how, "{at}, {status}");
            assert_eq!(counted(&back, &at), (usize::from(built), 1), "{status}");
        }
    }
    // What it waited on when it was withdrawn or dropped is not asked after: nothing is owed for it.
    let d = without(delivered(design(), "a", REQ), &["ver:a"]);
    assert_eq!(said(&d), (row(REQ, &["ver:a"]), Vec::new()));
    assert_eq!(said(&marked(d, &[REQ], "dropped")), none());
}

/// A split: the whole stands as the pieces that stand do. With none left it is a requirement that was never split:
/// what its own functions deliver, or nothing.
#[test]
fn a_dropped_piece_is_not_needed_and_a_whole_with_none_left_is_not_delivered_by_them() {
    let two = |second: bool| split(&[("one", true), ("two", second)]);
    let drop = |second: bool, ids: &[&str]| marked(two(second), ids, "dropped");
    let the_split = |d: &StandInReader| {
        let found = findings(d, FindingName::DecompositionCoverage).into_iter();
        found.map(|f| (f.title, f.evidence, f.id)).next()
    };
    // Both delivered: the whole is delivered by the other, as it would have been with both.
    let d = drop(true, &["req:two"]);
    assert_eq!(item(&d, "two of two"), Delivered);
    assert_eq!(counted(&d, "two of two"), (2, 2));
    assert_eq!(said(&d), none());

    // The second was never built: the whole waited on it, and now reads delivered without it, which is said.
    assert_eq!(item(&two(false), "before"), Outstanding);
    let d = drop(false, &["req:two"]);
    assert_eq!(item(&d, "one of two"), Delivered);
    assert_eq!(counted(&d, "one of two"), (2, 2));
    assert_eq!(said(&d), (Vec::new(), row(REQ, &["dropped req:two"])));
    assert_eq!(awaited(&d), ["req:one", REQ]);
    // What the pieces that stand leave out is asked again, and the finding names the one that went, by its own
    // word.
    let (title, evidence, id) = the_split(&d).unwrap();
    assert!(title.contains("was split into 1"), "{title}");
    assert!(
        evidence.contains("was marked `dropped`") && evidence.contains("req:two"),
        "{evidence}"
    );
    assert!(!evidence.contains("withdr"), "{evidence}");
    assert_ne!(id, the_split(&two(false)).unwrap().2);
    // Marked back, the whole waits on it again.
    for status in OTHERS {
        let back = marked(drop(false, &["req:two"]), &["req:two"], status);
        assert_eq!(item(&back, status), Outstanding, "{status}");
        assert_eq!(
            the_split(&back).unwrap().2,
            the_split(&two(false)).unwrap().2
        );
    }

    // The piece that stands is not delivered: neither is the whole, and the dropped one is no reason.
    let d = drop(false, &["req:one"]);
    assert_eq!(item(&d, "the other"), Outstanding);
    assert_eq!(counted(&d, "the other"), (0, 2));
    assert_eq!(said(&d), none());

    // Every piece dropped, delivered or not, or one dropped and one withdrawn: the need stands and nothing delivers
    // it.
    for second in [true, false] {
        let at = format!("no piece left, {second}");
        let d = drop(second, &["req:one", "req:two"]);
        assert_eq!(item(&d, &at), Outstanding, "{at}");
        assert_eq!(counted(&d, &at), (0, 1), "{at}");
        let gone = row(REQ, &["dropped req:one", "dropped req:two"]);
        assert_eq!(said(&d), (gone, Vec::new()), "{at}");
        assert_eq!(report(&d).delivery.unwrap().satisfied, 0, "{at}");
        assert_eq!(the_split(&d), None, "{at}");
        let why = |d: &StandInReader| {
            let closure = closure_report(d, &kept(d)).unwrap();
            closure.legs[0].worst.clone().unwrap().why
        };
        assert!(
            why(&d).ends_with(
                "currently checked: it was split into what was marked `dropped` (req:one, req:two)"
            ),
            "{}",
            why(&d)
        );
        let mixed = without(drop(second, &["req:one"]), &["req:two"]);
        assert_eq!(item(&mixed, &at), Outstanding, "{at}");
        let gone = row(REQ, &["req:two", "dropped req:one"]);
        assert_eq!(said(&mixed), (gone, Vec::new()), "{at}");
        assert!(
            why(&mixed).ends_with(
                "an accepted decision withdrew req:two, and it was split into what was marked `dropped` (req:one)"
            ),
            "{}",
            why(&mixed)
        );
        // A function of its own delivers it, as it would have before it was split.
        let d = delivered(d, "own", REQ);
        assert_eq!(item(&d, &at), Delivered, "{at}, and a function");
        assert_eq!(said(&d), none(), "{at}, and a function");
    }

    // The whole dropped: nothing is asked about its split, whose pieces are counted for themselves.
    let d = marked(two(false), &[REQ], "dropped");
    assert_eq!(item(&d, "the whole"), Reads::Dropped);
    assert_eq!(counted(&d, "the whole"), (1, 2));
    assert_eq!(the_split(&d), None);
}

/// One scheduled for an increment is still listed, holds nothing open, and the rest decides whether the increment
/// is done.
#[test]
fn a_dropped_item_leaves_the_rest_of_the_increment_to_decide() {
    for (done, signals) in [(true, &["done_but_not_closed"][..]), (false, &[])] {
        let d = scheduled(requirement(design(), "req:other"), "req:other");
        let d = match done {
            true => delivered(d, "other", "req:other"),
            false => d,
        };
        let d = marked(d, &[REQ], "dropped");
        let open = open_increments(&d, &kept(&d)).unwrap();
        let one = &open.increments[0];
        assert_eq!((one.scheduled, one.withdrawn, one.dropped), (2, 0, 1));
        assert!(one.line().contains(", 1 dropped"), "{}", one.line());
        assert_eq!(one.signals, signals, "{done}");
        let delta = arrival(&d);
        assert_eq!(delta.ready_to_cut, done);
        assert_eq!(delta.items.len(), 2, "the dropped one does not vanish");
        let close = unfinished_items(&d, "epoch:one").unwrap();
        assert_eq!(close.items.is_empty(), done);
        assert!(close.dropped.contains(REQ) && close.by_a_decision.is_empty());
        // What is to be decided about is said without it.
        let closure = closure_report(&d, &kept(&d)).unwrap();
        let notes: Vec<String> = closure.legs.iter().map(|l| l.swept_note.clone()).collect();
        assert!(
            notes
                .iter()
                .any(|n| n
                    .contains("1 item(s) scheduled into 1 planned increment(s), and 1 dropped")),
            "{notes:?}"
        );
    }
    // Everything required is gone: nothing is missed, nothing is ready, and the note says which it is.
    let beside = scheduled(requirement(design(), "req:other"), "req:other");
    let both = marked(beside, &["req:other"], "dropped");
    for (d, how) in [
        (marked(design(), &[REQ], "dropped"), "dropped"),
        (without(both, &[REQ]), "withdrawn or dropped"),
    ] {
        let notes = arrival(&d).notes.join("\n");
        assert!(
            notes.contains(&format!(
                "everything scheduled `required` for 'epoch:one' was {how}, so"
            )),
            "{notes}"
        );
        assert!(!notes.contains("has not been scoped"), "{notes}");
    }
}

/// The gap checks ask nothing about a dropped requirement, as they ask nothing about a withdrawn one.
#[test]
fn no_check_asks_about_a_dropped_requirement() {
    let of = |d: &StandInReader| -> Vec<(FindingName, Vec<String>)> {
        let run = checks::run_checks(d, &kept(d), checks::gaps::ALL, Until::none(), "detect_gaps");
        let about = |f: &Finding| f.affected_ids.iter().any(|id| id == "req:gone");
        let found = run.unwrap().findings.into_iter().filter(about);
        found.map(|f| (f.gap_source, f.affected_ids)).collect()
    };
    // Prose that prohibits, nothing that satisfies it, and an increment to be done.
    let asked = |status: &str| {
        let d = delivered(design(), "a", REQ);
        let d = scheduled(d, "req:gone");
        d.with_record(
            record::REQUIREMENT,
            "req:gone",
            props! {"name" => "Gone", "status" => status,
            "description" => "The pump must never be opened while it runs."},
        )
    };
    assert!(!of(&asked("accepted")).is_empty());
    assert_eq!(of(&asked("dropped")), []);

    // Six needs that touch no other: with one dropped five are left, and the sixth is no part of the question.
    let unlinked = |many: usize| {
        let ids: Vec<String> = (0..many).map(|n| format!("req:{n}")).collect();
        let alone = ids
            .iter()
            .fold(StandInReader::new(), |d, id| requirement(d, id));
        let found = findings(
            &marked(alone, &["req:0"], "dropped"),
            FindingName::UnlinkedIntent,
        );
        let ids: Vec<Vec<String>> = found.into_iter().map(|f| f.affected_ids).collect();
        ids
    };
    assert!(unlinked(6).is_empty());
    assert_eq!(
        unlinked(7),
        [["req:1", "req:2", "req:3", "req:4", "req:5", "req:6"]]
    );

    // A requirement a record looked forward to: nothing is to follow once it is dropped.
    let waits = |status: &str| {
        let d = marked(delivered(design(), "a", REQ), &["req:ahead"], status);
        let d = with(d, link::ANTICIPATES, REQ, "req:ahead");
        let run = run_defects(&d, &kept(&d), defects::ALL, Until::none(), "loop_status").unwrap();
        let of = |defect: &&Defect| defect.category == Category::UnresolvedSetup;
        run.defects.iter().filter(of).count()
    };
    assert_eq!(waits("accepted"), 1);
    assert_eq!(waits("dropped"), 0);
}

/// A file behind a decision by way of the requirement it governs: a dropped requirement is not crossed, read over
/// the design or after a write, as a withdrawn one is not. With nothing dropped the reading reaches as far as it
/// did.
#[test]
fn a_dropped_requirement_is_not_crossed_on_the_way_to_a_decision() {
    let stamped = |d: StandInReader, t: &str, id: &str| {
        let stamps = Stamps {
            created: None,
            changed: None,
            words: Some("2026-12-17T09:00:10.000000Z".into()),
            answered: None,
            origin: StampOrigin::Written,
        };
        d.with_stamps(t, id, stamps)
    };
    let governed = |status: &str| {
        let d = delivered(requirement(StandInReader::new(), REQ), "a", REQ).with_record(
            record::DECISION,
            "dec:choice",
            props! {"name" => "The choice", "status" => "accepted"},
        );
        let d = with(d, link::GOVERNED_BY, REQ, "dec:choice");
        let d = marked(d, &[REQ], status);
        let d = stamped(d, record::DECISION, "dec:choice");
        let d = stamped(d, record::ARTIFACT, "art:a");
        stamped(d, record::VERIFICATION, "ver:a")
    };
    let behind = |d: &StandInReader| -> Vec<String> {
        let ids = |u: &Unanswered| u.items.iter().map(|i| i.id.clone()).collect();
        let whole = unanswered_in_design(d, &kept(d), &DIRECT_THREAD, Until::none()).unwrap();
        let of_it = whole.iter().find(|u| u.source == "dec:choice");
        let of_it: Vec<String> = of_it.map(ids).unwrap_or_default();
        let mut allowance = Allowance::of(100);
        let alone = unanswered_behind(
            d,
            &view_definitions().withdrawn,
            &DIRECT_THREAD,
            record::DECISION,
            "dec:choice",
            &mut allowance,
        );
        let alone = alone.unwrap();
        assert_eq!(of_it, alone.as_ref().map(ids).unwrap_or_default());
        of_it
    };
    assert_eq!(behind(&governed("accepted")), ["art:a", "ver:a"]);
    assert!(behind(&governed("dropped")).is_empty());
}

/// What is accepted and scheduled for nothing: a dropped requirement a record was split into carries nothing, and
/// one an idea became answers for nothing, read over the design and record by record.
#[test]
fn a_dropped_requirement_carries_nothing_and_answers_for_no_idea() {
    let listed = |status: &str| -> Vec<String> {
        let mut d = design()
            .with_record(
                record::DECISION,
                "dec:idea",
                props! {"name" => "The idea", "kind" => "exploratory", "status" => "accepted"},
            )
            .with_record(
                record::REQUIREMENT,
                "req:split",
                props! {"name" => "Split", "status" => "accepted"},
            );
        for id in ["req:piece", "req:heir"] {
            d = scheduled(marked(d, &[id], status), id);
        }
        d = with(d, link::DECOMPOSES, "req:piece", "req:split");
        d = with(d, link::EVOLVES_INTO, "dec:idea", "req:heir");
        let open = [Open {
            epoch_id: "epoch:one".into(),
            name: "One".into(),
            name_cut: false,
        }];
        let whole = accepted_unscheduled(&d, &kept(&d), 50, Until::none())
            .unwrap()
            .unwrap();
        let asked = ["dec:idea", "req:split"].map(|id| {
            let of = if id.starts_with("dec") {
                record::DECISION
            } else {
                record::REQUIREMENT
            };
            (of.to_string(), id.to_string())
        });
        assert_eq!(whole.items, unscheduled_among(&d, &asked, &open).unwrap());
        whole.items.into_iter().map(|i| i.item_id).collect()
    };
    assert!(listed("accepted").is_empty());
    assert_eq!(listed("dropped"), ["dec:idea", "req:split"]);
}

/// With nothing dropped no report says a word of it: the members this brought are absent. That each reply is then
/// what it was is held on every recorded reply of reflow2's, over the protocol
/// (`crates/host/tests/the_acceptance_pass.rs`).
#[test]
fn with_nothing_dropped_no_report_says_that_anything_was() {
    for d in [
        design(),
        delivered(design(), "a", REQ),
        split(&[("one", true), ("two", false)]),
        without(split(&[("one", true), ("two", false)]), &["req:two"]),
        marked(design(), &[REQ], "deferred"),
    ] {
        let kept = kept(&d);
        let whole = report(&d);
        for reply in [
            serde_json::to_string(&arrival(&d)),
            serde_json::to_string(&closure_report(&d, &kept).unwrap()),
            serde_json::to_string(&open_increments(&d, &kept).unwrap()),
            serde_json::to_string(&findings(&d, FindingName::DecompositionCoverage).len()),
        ] {
            let reply = reply.unwrap();
            assert!(!reply.contains("dropped"), "{reply}");
        }
        assert!(!markdown(&whole).contains(" dropped,"));
    }
}
