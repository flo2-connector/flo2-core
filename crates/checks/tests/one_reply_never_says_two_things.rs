//! Three readings that said what the design does not show (found in use, mended 2026-12-29): that no run ever reported
//! a failure, beside checks that read failing; that a design which is no program has a repository whose instructions
//! are missing; and that the first open increment in the line is the one being worked on.
//!
//! None is about code alone: the designs here are a ring, a story and a program, on stand-ins.

#[path = "shared/one_thread.rs"]
mod one_thread;

use checks::reports::increment::told_by_the_design;
use checks::reports::loop_status::loop_status_for;
use checks::{FindingName, Until};
use graph::stand_in::StandInReader;
use graph::{Properties, props};
use one_thread::*;
use schema::names::{link, record};

/// Where the design stands on real results coming back: the state, how many checks a run was compared with, how many
/// failures came back, and the sentence.
fn closure(d: &StandInReader) -> (String, usize, usize, String) {
    let status = loop_status_for(d, &kept(d), None, Until::none()).unwrap();
    let read = status.loop_closure.unwrap();
    (
        format!("{:?}", read.state),
        read.compared_to_a_run,
        read.failures_fed_back,
        read.summary,
    )
}

fn check(d: StandInReader, id: &str, props: Properties) -> StandInReader {
    named(d, record::VERIFICATION, id, props)
}

/// A computed check with a file it produced; the file carries a checksum when `pinned`.
fn computed(status: &str, outcome: Option<&str>, pinned: bool) -> StandInReader {
    let d = check(
        new(),
        "ver:load",
        props! {"status" => status, "computed" => true},
    );
    let file = if pinned {
        props! {"checksum" => "abc", "artifact_type" => "data"}
    } else {
        props! {"artifact_type" => "data"}
    };
    let d = named(d, record::ARTIFACT, "art:load", file);
    let said = outcome.map_or(props! {}, |o| props! {"outcome" => o});
    d.with_link(link::PRODUCES, "ver:load", "art:load", said)
}

const CAME_BACK: &str = "AFailureCameBack";
const WITHOUT_A_FAILURE: &str = "ClosedWithoutAFailure";
const NEVER_FAILED: &str = "none has ever reported a failure";

/// A computed check's kept result is a run that came back, so a failing one is a failure that came back.
#[test]
fn a_computed_check_that_reads_failing_is_a_failure_that_came_back() {
    for (status, outcome) in [
        ("failing", None),
        ("failing", Some("fail")),
        ("passing", Some("fail")),
    ] {
        let (state, compared, failed, said) = closure(&computed(status, outcome, true));
        assert_eq!(
            (state.as_str(), compared, failed),
            (CAME_BACK, 1, 1),
            "{status} {outcome:?}"
        );
        assert!(!said.contains(NEVER_FAILED), "{said}");
    }
    for outcome in [None, Some("pass")] {
        let (state, compared, failed, said) = closure(&computed("passing", outcome, true));
        assert_eq!(
            (state.as_str(), compared, failed),
            (WITHOUT_A_FAILURE, 1, 0)
        );
        assert!(said.ends_with(&format!("and {NEVER_FAILED}.")), "{said}");
    }
    // With no kept result nothing came back: the failing reading is what somebody recorded.
    let (state, compared, failed, _) = closure(&computed("failing", None, false));
    assert_eq!((state.as_str(), compared, failed), ("NeverClosed", 0, 0));
}

/// A check somebody marked failing is a claim and no run, as reflow2 reads it; the sentence says it is there.
#[test]
fn a_check_marked_failing_is_counted_in_the_sentence_that_says_no_run_failed() {
    let ran = || {
        check(
            new(),
            "ver:ran",
            props! {"status" => "passing", "last_reconciled_outcome" => "passed",
            "last_reconciled_at" => "2026-12-01"},
        )
    };
    let whole = "Real runs have been compared against 1 of 1 check(s), most recently on 2026-12-01, and none has ever \
                 reported a failure.";
    assert_eq!(
        closure(&ran()),
        (WITHOUT_A_FAILURE.to_string(), 1, 0, whole.to_string()),
        "reflow2's sentence, where no check reads failing"
    );
    let marked = check(ran(), "ver:marked", props! {"status" => "failing"});
    let whole = "Real runs have been compared against 1 of 2 check(s), most recently on 2026-12-01, and none of those \
                 runs reported a failure; 1 check(s) read failing by what somebody recorded, with no failed run fed \
                 back.";
    assert_eq!(
        closure(&marked),
        (WITHOUT_A_FAILURE.to_string(), 1, 0, whole.to_string())
    );
    // One that an accepted decision withdrew claims nothing now.
    let (.., said) = closure(&without(marked, &["ver:marked"]));
    assert!(said.contains(NEVER_FAILED), "{said}");
}

/// Files of these types, on a design with a project.
fn files(types: &[(&str, usize)]) -> StandInReader {
    let mut d = named(new(), record::PROJECT, "proj:p", props! {});
    for (file_type, many) in types {
        for n in 0..*many {
            let id = format!("art:{file_type}-{n}");
            d = named(
                d,
                record::ARTIFACT,
                &id,
                props! {"artifact_type" => *file_type},
            );
        }
    }
    d
}

/// Where the agent's instructions live is asked of a program, and of nothing else.
#[test]
fn a_ring_a_story_and_a_building_are_not_asked_for_a_repositorys_instructions() {
    let raised = |types: &[(&str, usize)]| {
        findings(&files(types), FindingName::AgentInstructionsUnregistered).len()
    };
    assert_eq!(raised(&[("model", 9), ("data", 31), ("document", 8)]), 0);
    assert_eq!(raised(&[("document", 60)]), 0, "a story");
    assert_eq!(
        raised(&[("model", 90), ("drawing", 40), ("data", 160), ("code", 1)]),
        0,
        "a building with one script"
    );
    assert_eq!(raised(&[("code", 4), ("document", 20)]), 0);
    assert_eq!(raised(&[("code", 5)]), 1);
    assert_eq!(raised(&[("code", 2), ("test", 2), ("config", 1)]), 1);
}

/// This design with one more open increment, holding one unfinished step when `owes`.
fn open(d: StandInReader, id: &str, sequence: i64, owes: bool) -> StandInReader {
    let d = named(
        d,
        record::DESIGN_EPOCH,
        id,
        props! {"status" => "planned", "sequence" => sequence},
    );
    if !owes {
        return d;
    }
    let step = format!("cap:of-{id}");
    with(
        named(d, record::CAPABILITY, &step, props! {}),
        link::SCHEDULED_FOR,
        &step,
        id,
    )
}

/// The design tells which increment is worked on when no other open one owes anything, or when every other that does is
/// drawn after it. An order made of numbers tells nothing of it.
#[test]
fn the_design_tells_the_increment_only_where_no_other_could_be_it() {
    let told = |d: &StandInReader| told_by_the_design(d, "epoch:a").unwrap();
    let two = || open(open(new(), "epoch:a", 1, true), "epoch:b", 2, true);
    let precedes = |d, from: &str, to: &str| with(d, link::PRECEDES, from, to);

    assert!(told(&open(new(), "epoch:a", 1, true)), "the only one");
    let done = open(open(new(), "epoch:a", 1, true), "epoch:b", 2, false);
    assert!(told(&done), "the other owes nothing");
    assert!(!told(&two()), "only a number puts it first");
    assert!(told(&precedes(two(), "epoch:a", "epoch:b")), "drawn first");
    assert!(
        !told(&precedes(two(), "epoch:b", "epoch:a")),
        "drawn after the other"
    );
    let circle = precedes(precedes(two(), "epoch:a", "epoch:b"), "epoch:b", "epoch:a");
    assert!(!told(&circle), "a circle orders nothing");

    // Through an epoch that has arrived, and with a third that nothing orders.
    let through = named(
        two(),
        record::DESIGN_EPOCH,
        "epoch:past",
        props! {"status" => "arrived"},
    );
    let through = precedes(
        precedes(through, "epoch:a", "epoch:past"),
        "epoch:past",
        "epoch:b",
    );
    assert!(told(&through));
    assert!(!told(&open(through, "epoch:c", 3, true)));
}
