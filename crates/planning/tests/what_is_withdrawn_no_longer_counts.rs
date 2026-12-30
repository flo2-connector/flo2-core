//! What an accepted decision has withdrawn no longer counts, in every report and check alike (the owner's word of
//! 2026-12-23; interface 10, section 8; detailed design 7, "What a link covers"): a requirement is not among those to be
//! delivered, a piece of a split is not needed for the whole, a check does not count as passing, a file does not count as
//! built, and an item of an increment is owed nothing and does not vanish. Each case is asked of every report that says
//! what is delivered, on stand-ins, and the answers are held to each other. The withdrawn function has its own tests in
//! `a_part_is_never_read_as_the_whole.rs`.

#[path = "shared/as_it_runs.rs"]
mod as_it_runs;
#[path = "shared/one_thread.rs"]
mod one_thread;

use checks::FindingName;
use checks::reports::closure::closure_report;
use checks::reports::doubt::choices_in_doubt;
use checks::reports::graph_report::markdown;
use checks::reports::loop_status::digest;
use graph::props;
use graph::stand_in::StandInReader;
use one_thread::*;
use schema::names::{link, record};

use as_it_runs::{open_increments, unfinished_items};

/// The four kinds of record on one thread, each withdrawn in turn: every report reads the requirement the same way, and
/// says what was withdrawn where that is why.
#[test]
fn each_report_reads_what_was_withdrawn_the_same_way() {
    let thread = || delivered(design(), "a", REQ);
    let none = || (Vec::new(), Vec::new());
    assert_eq!(item(&thread(), "nothing"), Delivered);
    assert_eq!(counted(&thread(), "nothing"), (1, 1));
    assert_eq!(awaited(&thread()), [REQ]);
    assert_eq!(said(&thread()), none());

    // The requirement itself: it is in no count, and nothing is asked of it.
    let d = without(thread(), &[REQ]);
    assert_eq!(item(&d, REQ), Reads::Withdrawn);
    assert_eq!(counted(&d, REQ), (0, 0));
    assert!(awaited(&d).is_empty());
    assert_eq!(said(&d), none());
    let certainty = report(&d).requirement_certainty.unwrap();
    assert_eq!((certainty.settled_out, certainty.withdrawn), (1, 1));
    let document = markdown(&report(&d));
    assert!(
        document.contains("1 settled out (deferred/dropped/withdrawn)"),
        "{document}"
    );
    assert_eq!(report(&d).maturity.bands[0].population, 0);

    // What it rested on: the function, its check, its file, or all of them.
    for gone in [&["cap:a"][..], &["ver:a"], &["art:a"], &["ver:a", "art:a"]] {
        let at = format!("{gone:?}");
        let d = without(thread(), gone);
        assert_eq!(item(&d, &at), Outstanding, "{at}");
        assert_eq!(counted(&d, &at), (0, 1), "{at}");
        assert!(awaited(&d).is_empty(), "{at}");
        assert_eq!(said(&d), (row(REQ, gone), Vec::new()), "{at}");
        let hole = closure_report(&d, &kept(&d)).unwrap().legs[0].worst.clone();
        let why = hole.unwrap().why;
        assert!(
            why.ends_with(&format!(
                "an accepted decision withdrew {}",
                gone.join(", ")
            )),
            "{at}: {why}"
        );
    }
    // With the function and all that was made for it, the function is what is named.
    let d = without(thread(), &["cap:a", "ver:a", "art:a"]);
    assert_eq!(item(&d, "all of it"), Outstanding);
    assert_eq!(said(&d), (row(REQ, &["cap:a"]), Vec::new()));

    // A second check or file that stands is enough.
    let d = thread()
        .with_record(
            record::VERIFICATION,
            "ver:b",
            props! {"name" => "b", "status" => "passing"},
        )
        .with_record(record::ARTIFACT, "art:b", props! {"name" => "b"});
    let d = with(d, link::VERIFIES, "ver:b", "cap:a");
    let d = with(d, link::REALIZES, "art:b", "cap:a");
    let d = without(d, &["ver:a", "art:a"]);
    assert_eq!(item(&d, "another stands"), Delivered);
    assert_eq!(counted(&d, "another stands"), (1, 1));
    assert_eq!(said(&d), none());

    // A decision that is only proposed withdraws nothing.
    let proposed = |id: &str| {
        let d = thread().with_record(
            record::DECISION,
            "dec:maybe",
            props! {"name" => "Maybe", "status" => "proposed"},
        );
        with(d, link::OBSOLETES, "dec:maybe", id)
    };
    for id in [REQ, "ver:a", "art:a"] {
        assert_eq!(item(&proposed(id), "proposed"), Delivered, "{id}");
        assert_eq!(counted(&proposed(id), "proposed"), (1, 1), "{id}");
    }
}

/// Through the part a function is allocated to: its check and its file count while they stand, for a function that says it is
/// built (one marked `planned` is asked about: `a_planned_function_is_asked_about.rs`).
#[test]
fn a_check_and_a_file_of_the_part_count_while_they_stand() {
    let part = || {
        let d = design()
            .with_record(record::COMPONENT, "cmp:p", props! {"name" => "P"})
            .with_record(
                record::CAPABILITY,
                "cap:a",
                props! {"name" => "a", "status" => "realized"},
            )
            .with_record(record::ARTIFACT, "art:p", props! {"name" => "p"})
            .with_record(
                record::VERIFICATION,
                "ver:p",
                props! {"name" => "p", "status" => "passing"},
            )
            .with_link(link::SATISFIES, "cap:a", REQ, props! {"coverage" => "full"});
        let d = with(d, link::ALLOCATED_TO, "cap:a", "cmp:p");
        let d = with(d, link::REALIZES, "art:p", "cmp:p");
        with(d, link::VERIFIES, "ver:p", "cmp:p")
    };
    assert_eq!(item(&part(), "the part"), Delivered);
    for gone in ["ver:p", "art:p"] {
        let d = without(part(), &[gone]);
        assert_eq!(item(&d, gone), Outstanding, "{gone}");
        assert_eq!(said(&d), (row(REQ, &[gone]), Vec::new()), "{gone}");
    }
}

/// A split: the whole stands as the pieces that stand do. With none left it is a requirement that was never split: what
/// its own functions deliver, or nothing.
#[test]
fn a_withdrawn_piece_is_not_needed_and_a_whole_with_none_left_is_not_delivered_by_them() {
    let two = |second: bool| split(&[("one", true), ("two", second)]);
    let the_split = |d: &StandInReader| {
        let found = findings(d, FindingName::DecompositionCoverage);
        found
            .into_iter()
            .next()
            .map(|f| (f.title, f.evidence, f.id))
    };
    // Both delivered: with one withdrawn the whole is delivered by the other, as it would have been with both.
    let d = without(two(true), &["req:two"]);
    assert_eq!(item(&d, "two of two"), Delivered);
    assert_eq!(counted(&d, "two of two"), (2, 2));
    assert_eq!(said(&d), (Vec::new(), Vec::new()));

    // The second was never built: the whole waited on it, and now reads delivered without it, which is said.
    assert_eq!(item(&two(false), "before"), Outstanding);
    assert_eq!(counted(&two(false), "before"), (1, 3));
    let d = without(two(false), &["req:two"]);
    assert_eq!(item(&d, "one of two"), Delivered);
    assert_eq!(counted(&d, "one of two"), (2, 2));
    assert_eq!(said(&d), (Vec::new(), row(REQ, &["req:two"])));
    assert_eq!(awaited(&d), ["req:one", REQ]);
    // What the pieces that stand leave out is asked again, and the finding names the one that went.
    let (title, evidence, id) = the_split(&d).unwrap();
    assert!(title.contains("was split into 1"), "{title}");
    assert!(title.contains("already reports delivered"), "{title}");
    assert!(evidence.contains("no longer needs: req:two"), "{evidence}");
    assert_ne!(id, the_split(&two(false)).unwrap().2);

    // The piece that stands is not delivered: neither is the whole, and the withdrawn one is no reason.
    let d = without(two(false), &["req:one"]);
    assert_eq!(item(&d, "the other"), Outstanding);
    assert_eq!(counted(&d, "the other"), (0, 2));
    assert_eq!(said(&d), (Vec::new(), Vec::new()));

    // Every piece withdrawn, delivered or not: the need stands and nothing delivers it.
    for second in [true, false] {
        let d = without(two(second), &["req:one", "req:two"]);
        let at = format!("no piece left, {second}");
        assert_eq!(item(&d, &at), Outstanding, "{at}");
        assert_eq!(counted(&d, &at), (0, 1), "{at}");
        assert_eq!(
            said(&d),
            (row(REQ, &["req:one", "req:two"]), Vec::new()),
            "{at}"
        );
        assert_eq!(report(&d).delivery.unwrap().satisfied, 0, "{at}");
        assert_eq!(the_split(&d), None, "{at}");
        // A function of its own delivers it, as it would have before it was split.
        let d = delivered(d, "own", REQ);
        assert_eq!(item(&d, &at), Delivered, "{at}, and a function");
        assert_eq!(said(&d), (Vec::new(), Vec::new()), "{at}, and a function");
    }
}

/// Any item an accepted decision has withdrawn is owed nothing and is still listed, and the rest decides whether the
/// increment is done: a function scheduled for itself, and a question.
#[test]
fn a_withdrawn_item_leaves_the_rest_of_the_increment_to_decide() {
    let function = || {
        let d = StandInReader::new().with_record(
            record::DESIGN_EPOCH,
            "epoch:one",
            props! {"name" => "One", "status" => "planned"},
        );
        scheduled(delivered(requirement(d, REQ), "a", REQ), "cap:a")
    };
    assert_eq!(item(&function(), "a function"), Delivered);
    // Built by a file, or covered by a check, that was withdrawn, it is not done.
    for (gone, how) in [
        ("cap:a", Reads::Withdrawn),
        ("art:a", Outstanding),
        ("ver:a", Outstanding),
    ] {
        assert_eq!(item(&without(function(), &[gone]), gone), how, "{gone}");
    }

    // Beside another item: done when the other is, and not before.
    for (done, signals) in [(true, &["done_but_not_closed"][..]), (false, &[])] {
        let d = scheduled(requirement(design(), "req:other"), "req:other");
        let d = match done {
            true => delivered(d, "other", "req:other"),
            false => d,
        };
        let d = without(d, &[REQ]);
        let open = open_increments(&d, &kept(&d)).unwrap();
        let one = &open.increments[0];
        assert_eq!((one.scheduled, one.withdrawn), (2, 1));
        assert_eq!(one.signals, signals, "{done}");
        assert_eq!(arrival(&d).ready_to_cut, done);
        assert_eq!(
            unfinished_items(&d, "epoch:one").unwrap().items.is_empty(),
            done
        );
    }
    // Everything required was withdrawn: nothing is missed, nothing is ready, and the note says which it is.
    let delta = arrival(&without(delivered(design(), "a", REQ), &[REQ]));
    let notes = delta.notes.join("\n");
    assert!(
        notes.contains("everything scheduled `required` for 'epoch:one' was withdrawn"),
        "{notes}"
    );
    assert!(!notes.contains("has not been scoped"), "{notes}");
}

/// The counts of `graph_report` and `loop_status` that are of functions, files and checks, and the checks that ask
/// whether one is covered or built.
#[test]
fn what_was_withdrawn_is_in_no_count_and_covers_nothing_a_check_asks_about() {
    let thread = || {
        delivered(design(), "a", REQ).with_record(
            record::CAPABILITY,
            "cap:a",
            props! {"name" => "a", "status" => "verified"},
        )
    };
    // Functions, built, checked, by a check a file implements; files; and the bands realization and assurance.
    let counts = |d: &StandInReader| {
        let r = report(d);
        let band = |n: usize| (r.maturity.bands[n].present, r.maturity.bands[n].population);
        assert_eq!(
            band(4),
            (r.realization.realized, r.realization.capabilities)
        );
        assert_eq!(
            band(5),
            (
                r.verification.capabilities_verified,
                r.verification.capabilities
            )
        );
        (
            r.realization.capabilities,
            r.realization.realized,
            r.verification.capabilities_verified,
            r.verification.artifacts,
            r.confirmation.map_or(0, |c| c.unexamined),
        )
    };
    assert_eq!(counts(&thread()), (1, 1, 1, 1, 1));
    assert_eq!(counts(&without(thread(), &["cap:a"])), (0, 0, 0, 1, 0));
    assert_eq!(counts(&without(thread(), &["ver:a"])), (1, 1, 0, 1, 1));
    assert_eq!(counts(&without(thread(), &["art:a"])), (1, 0, 1, 0, 0));

    // The digest of the checks: a withdrawn one is counted as that, and asks for no attention.
    let of = |status: &str| {
        let d = without(thread(), &["ver:a"]).with_record(
            record::VERIFICATION,
            "ver:a",
            props! {"name" => "a", "status" => status},
        );
        let all = report(&d).verifications;
        assert_eq!((all.len(), all[0].withdrawn), (1, true));
        assert_eq!(all[0].status, status, "what it holds is not hidden");
        digest(&all, &[]).unwrap()
    };
    for status in ["passing", "failing"] {
        let said = of(status);
        assert_eq!(
            said["by_status"],
            serde_json::json!({"withdrawn": 1}),
            "{status}"
        );
        assert_eq!(said["attention"], serde_json::json!([]), "{status}");
        assert_eq!(said["never_run"], 0, "{status}");
    }

    // The gap checks: what covers or builds the function is gone, and the finding says so. The design holds one more
    // check and one more file: these are asked only where there is one that stands.
    let thread = || {
        thread()
            .with_record(
                record::VERIFICATION,
                "ver:other",
                props! {"name" => "other"},
            )
            .with_record(record::ARTIFACT, "art:other", props! {"name" => "other"})
    };
    let evidence = |d: &StandInReader, name: FindingName| {
        let found = findings(d, name).into_iter();
        found.map(|f| f.evidence).collect::<Vec<_>>()
    };
    for name in [
        FindingName::UnverifiedCapability,
        FindingName::StatusContradiction,
        FindingName::UnrealizedCapability,
    ] {
        assert!(evidence(&thread(), name).is_empty(), "{name:?}");
    }
    let d = without(thread(), &["ver:a"]);
    for name in [
        FindingName::UnverifiedCapability,
        FindingName::StatusContradiction,
    ] {
        let said = evidence(&d, name);
        assert_eq!(said.len(), 1, "{name:?}");
        assert!(
            said[0].contains("that stands (1 that an accepted decision withdrew)"),
            "{}",
            said[0]
        );
    }
    assert_eq!(
        evidence(&thread(), FindingName::UnvalidatedCapability).len(),
        1
    );
    assert!(evidence(&d, FindingName::UnvalidatedCapability).is_empty());
    let d = without(thread(), &["art:a"]);
    let said = evidence(&d, FindingName::UnrealizedCapability);
    assert_eq!(said.len(), 1);
    assert!(
        said[0].contains("but for 1 that an accepted decision withdrew"),
        "{}",
        said[0]
    );
    assert_eq!(
        evidence(&thread(), FindingName::InternalOnlyDelivery).len(),
        1
    );
    assert!(evidence(&d, FindingName::InternalOnlyDelivery).is_empty());

    // A rule and a published contract a withdrawn check covered.
    let guarded = |d: StandInReader| {
        let d = d
            .with_record(
                record::DESIGN_RULE,
                "rule:r",
                props! {"name" => "R", "enforced" => true},
            )
            .with_record(
                record::INTERFACE,
                "if:i",
                props! {"name" => "I", "designation" => "published"},
            );
        let d = with(d, link::VERIFIES, "ver:a", "rule:r");
        with(d, link::VERIFIES, "ver:a", "if:i")
    };
    for name in [
        FindingName::UnverifiedEnforcedRule,
        FindingName::UnverifiedPublishedContract,
    ] {
        assert!(evidence(&guarded(thread()), name).is_empty(), "{name:?}");
        let said = evidence(&without(guarded(thread()), &["ver:a"]), name);
        assert_eq!(said.len(), 1, "{name:?}");
        assert!(said[0].contains("that stands (1 that"), "{}", said[0]);
    }
}

/// A withdrawn check holds up no choice, and what it reported is no news of one.
#[test]
fn a_withdrawn_check_holds_no_choice_up() {
    let governed = || {
        let d = delivered(design(), "a", REQ)
        .with_record(
            record::DECISION,
            "dec:choice",
            props! {"name" => "The choice", "status" => "accepted"},
        )
        .with_record(
            record::VERIFICATION,
            "ver:a",
            props! {"name" => "a", "status" => "passing", "last_reconciled_outcome" => "passed"},
        )
        .with_record(
            record::VERIFICATION,
            "ver:bad",
            props! {"name" => "bad", "status" => "failing"},
        );
        let d = with(d, link::GOVERNED_BY, "cap:a", "dec:choice");
        with(d, link::VERIFIES, "ver:bad", "cap:a")
    };
    let held = |d: &StandInReader| {
        let report = choices_in_doubt(d, &kept(d)).unwrap();
        let said = report.decisions.iter();
        said.map(|one| (one.held_up, one.evidence.len()))
            .collect::<Vec<_>>()
    };
    assert_eq!(held(&governed()), [(1, 1)]);
    assert_eq!(held(&without(governed(), &["ver:a"])), [(0, 1)]);
    assert_eq!(held(&without(governed(), &["ver:bad"])), []);
}

/// With nothing withdrawn no report says a word of it, delivered or not: the members this brought are absent, and a
/// decision that is not accepted brings none. That each reply is then what it was is held on every recorded reply of
/// reflow2's, over the protocol (`crates/host/tests/the_acceptance_pass.rs`).
#[test]
fn with_nothing_withdrawn_no_report_says_that_anything_was() {
    let proposed = |id: &str| {
        let d = delivered(split(&[("one", true), ("two", false)]), "a", "req:two").with_record(
            record::DECISION,
            "dec:maybe",
            props! {"name" => "Maybe", "status" => "proposed"},
        );
        with(d, link::OBSOLETES, "dec:maybe", id)
    };
    for d in [
        design(),
        delivered(design(), "a", REQ),
        split(&[("one", true), ("two", false)]),
        proposed("ver:a"),
        proposed("req:one"),
        proposed(REQ),
    ] {
        let kept = kept(&d);
        let whole = report(&d);
        let said = [
            serde_json::to_string(&arrival(&d)),
            serde_json::to_string(&digest(&whole.verifications, &[]).unwrap()),
            serde_json::to_string(&whole),
            serde_json::to_string(&closure_report(&d, &kept).unwrap()),
            serde_json::to_string(&open_increments(&d, &kept).unwrap()),
        ];
        for reply in said {
            let reply = reply.unwrap();
            assert!(!reply.contains("withdr"), "{reply}");
        }
    }
}
