//! What a failed run takes back, and what is shown and what only claimed (detailed design 7, "What a failed run takes back"), on
//! stand-ins: a village hall whose fire alarm is tested every month.

use checks::Until;
use checks::reports::what_checks_show::{
    NoLongerShown, ShownOrClaimed, no_longer_shown, shown_or_claimed,
};
use graph::stand_in::StandInReader;
use graph::{Properties, props};
use schema::names::{link, record};
use views::stand_in::StandInKept;

const DRILL: &str = "ver:drill";

/// The alarm wakes the caretaker and opens the doors, shown by one drill; the lamp has a check of its own.
fn hall(drill: Properties) -> StandInReader {
    let verified = |name: &str| props! {"name" => name, "status" => "verified"};
    StandInReader::new()
        .with_record(
            record::CAPABILITY,
            "cap:wake",
            verified("Wake the caretaker"),
        )
        .with_record(record::CAPABILITY, "cap:doors", verified("Open the doors"))
        .with_record(record::CAPABILITY, "cap:lamp", verified("Light the stairs"))
        .with_record(
            record::ARTIFACT,
            "art:panel",
            props! {"name" => "The panel"},
        )
        .with_link(link::REALIZES, "art:panel", "cap:wake", props! {})
        .with_link(link::REALIZES, "art:panel", "cap:doors", props! {})
        .with_link(link::REALIZES, "art:panel", "cap:lamp", props! {})
        .with_record(record::VERIFICATION, DRILL, drill)
        .with_link(link::VERIFIES, DRILL, "cap:wake", props! {})
        .with_link(link::VERIFIES, DRILL, "cap:doors", props! {})
        .with_record(
            record::VERIFICATION,
            "ver:lamp",
            props! {"name" => "Somebody looked", "status" => "passing"},
        )
        .with_link(link::VERIFIES, "ver:lamp", "cap:lamp", props! {})
}

fn drill(more: Properties) -> Properties {
    let mut held = props! {"name" => "The monthly drill", "status" => "passing"};
    held.extend(more);
    held
}

fn failed() -> Properties {
    drill(props! {"last_reconciled_outcome" => "failed", "last_failed_run_at" => "2026-12-05"})
}

fn kept(d: &StandInReader) -> StandInKept<'_> {
    StandInKept::over(d).with_withdrawn_by(kinds::common::definitions::withdrawn_definition())
}

fn taken_back(d: &StandInReader) -> Vec<NoLongerShown> {
    no_longer_shown(d, &kept(d), Until::none()).unwrap()
}

fn said(d: &StandInReader) -> ShownOrClaimed {
    shown_or_claimed(d, &kept(d), Until::none()).unwrap()
}

fn ids(of: &NoLongerShown) -> Vec<&str> {
    of.no_longer_shown
        .iter()
        .map(|one| one.node_id.as_str())
        .collect()
}

#[test]
fn a_failed_run_takes_back_what_nothing_else_shows_and_says_which_check_and_when() {
    assert!(taken_back(&hall(drill(props! {}))).is_empty());
    let found = taken_back(&hall(failed()));
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].check.as_str(), found[0].failed_on.as_deref()),
        (DRILL, Some("2026-12-05"))
    );
    assert_eq!(ids(&found[0]), ["cap:doors", "cap:wake"]);
    // Another check shows one of them still.
    let another = hall(failed())
        .with_record(
            record::VERIFICATION,
            "ver:bell",
            props! {"name" => "The bell is heard", "status" => "passing"},
        )
        .with_link(link::VERIFIES, "ver:bell", "cap:wake", props! {});
    assert_eq!(ids(&taken_back(&another)[0]), ["cap:doors"]);
}

/// A run that skipped the check is no pass; one that passed gives the claim back, though it failed once.
#[test]
fn only_a_run_that_passes_gives_it_back() {
    let skipped = drill(props! {"last_reconciled_outcome" => "skipped",
    "last_failed_run_at" => "2026-12-05", "not_passed_since_it_failed" => true});
    assert_eq!(taken_back(&hall(skipped)).len(), 1);
    let passed =
        drill(props! {"last_reconciled_outcome" => "passed", "last_failed_run_at" => "2026-12-05"});
    assert!(taken_back(&hall(passed)).is_empty());
}

/// A check marked failing takes back only what still says it is verified; a withdrawn or superseded one takes back nothing.
#[test]
fn a_check_that_says_it_fails_takes_back_what_says_verified() {
    let failing = || {
        props! {"name" => "The monthly drill", "status" => "failing", "last_run_at" => "2026-12-06"}
    };
    let found = taken_back(&hall(failing()));
    assert_eq!(ids(&found[0]), ["cap:doors", "cap:wake"]);
    assert_eq!(found[0].failed_on.as_deref(), Some("2026-12-06"));
    let built = hall(failing()).with_record(
        record::CAPABILITY,
        "cap:wake",
        props! {"name" => "Wake the caretaker", "status" => "realized"},
    );
    assert_eq!(ids(&taken_back(&built)[0]), ["cap:doors"]);
    let withdrawn = hall(failed())
        .with_record(
            record::DECISION,
            "dec:no-drill",
            props! {"name" => "No more drills", "status" => "accepted"},
        )
        .with_link(link::OBSOLETES, "dec:no-drill", DRILL, props! {});
    assert!(taken_back(&withdrawn).is_empty());
    let mut superseded = failed();
    superseded.insert("status".into(), "superseded".into());
    assert!(taken_back(&hall(superseded)).is_empty());
}

/// A check of a part covers the functions given to it.
#[test]
fn a_check_of_a_part_takes_back_the_functions_of_the_part() {
    let d = StandInReader::new()
        .with_record(
            record::COMPONENT,
            "cmp:alarm",
            props! {"name" => "The alarm"},
        )
        .with_record(
            record::CAPABILITY,
            "cap:wake",
            props! {"name" => "Wake the caretaker", "status" => "realized"},
        )
        .with_link(link::ALLOCATED_TO, "cap:wake", "cmp:alarm", props! {})
        .with_record(
            record::CAPABILITY,
            "cap:text",
            props! {"name" => "Send a message", "status" => "planned"},
        )
        .with_link(link::ALLOCATED_TO, "cap:text", "cmp:alarm", props! {})
        .with_record(record::VERIFICATION, DRILL, failed())
        .with_link(link::VERIFIES, DRILL, "cmp:alarm", props! {});
    assert_eq!(
        ids(&taken_back(&d)[0]),
        ["cap:wake", "cmp:alarm"],
        "a planned function that shows nothing never was shown"
    );
}

/// Claimed is told apart from shown: by a file that is the check, a run that was fed back, or a kept record of a calculation.
#[test]
fn a_function_is_shown_by_a_check_that_can_be_run_again_and_else_only_claimed() {
    let read = said(&hall(drill(props! {"last_reconciled_outcome" => "passed"})));
    assert_eq!((read.checked, read.shown), (3, 2));
    assert_eq!(read.claimed.len(), 1);
    assert_eq!(
        (
            read.claimed[0].function.as_str(),
            read.claimed[0].check.as_str()
        ),
        ("cap:lamp", "ver:lamp")
    );
    let with_a_file = hall(drill(props! {}))
        .with_record(
            record::ARTIFACT,
            "art:script",
            props! {"name" => "The drill's script"},
        )
        .with_link(link::IMPLEMENTS, "art:script", DRILL, props! {});
    assert_eq!(said(&with_a_file).shown, 2);
    let computed = hall(drill(props! {"computed" => true}))
        .with_record(
            record::ARTIFACT,
            "art:sum",
            props! {"name" => "The sum", "checksum" => "sha256:00"},
        )
        .with_link(link::DOCUMENTS, "art:sum", DRILL, props! {});
    assert_eq!(said(&computed).shown, 2);
    let nothing_runs = said(&hall(drill(props! {})));
    assert_eq!((nothing_runs.shown, nothing_runs.claimed.len()), (0, 3));
    // What a failed run took back is neither.
    assert_eq!(said(&hall(failed())).checked, 1);
}

/// A part of the answer would read as the whole.
#[test]
fn a_reading_that_is_stopped_gives_nothing() {
    let d = hall(failed());
    let past = || Until(Some(std::time::Instant::now()));
    let stopped = Some(checks::ChecksError::Stopped);
    assert_eq!(no_longer_shown(&d, &kept(&d), past()).err(), stopped);
    assert_eq!(shown_or_claimed(&d, &kept(&d), past()).err(), stopped);
}
