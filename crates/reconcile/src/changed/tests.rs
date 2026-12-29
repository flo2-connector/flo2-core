//! What a design says of the files that changed, on `reconcile` alone (interface 17, section 11, the first list): a stand-in
//! of two lists is the design, and the test says what is withdrawn. No store is opened.

use super::*;
use crate::stand_in::{Fault, Said, TYPES, TwoLists};

fn design() -> TwoLists {
    TwoLists::default()
        .with("Artifact", "art:pump", &[("location", "./src/pump.rs")])
        .with("Artifact", "art:src", &[("location", "src/")])
        .with("Artifact", "art:sheet", &[("location", "Sheet A-101")])
        .with("Artifact", "art:old", &[("location", "old/plan.md")])
        .with_record("Artifact", "art:nowhere")
        .with_link("REALIZES", "art:pump", "cap:pump")
        .with_link("IMPLEMENTS", "art:pump", "ver:pump")
        .with_link("REALIZES", "art:src", "cap:all")
        .with_link("DOCUMENTS", "art:sheet", "cmp:hall")
        .with_link("REALIZES", "art:old", "cap:gone")
        .with_link("DEPENDS_ON", "art:pump", "art:src")
}

fn compared(design: &TwoLists, changed: &[&str]) -> Result<ChangedCompared, Failed> {
    let changed: Vec<String> = changed.iter().map(ToString::to_string).collect();
    compare_changed(design, &Said::withdrawn(&["art:old"]), &TYPES, &changed)
}

fn row(location: &str, artifact: &str, records: &[&str]) -> StandsBehind {
    StandsBehind {
        location: location.into(),
        artifacts: vec![artifact.into()],
        records: records.iter().map(ToString::to_string).collect(),
    }
}

#[test]
fn a_changed_file_is_answered_by_the_nearest_registered_one_and_a_file_nobody_registered_is_named()
{
    let of = [
        "src/pump.rs",
        "src/valve.rs",
        "Sheet A-101",
        "new/idea.rs",
        "old/plan.md",
        "./src/pump.rs",
        " ",
    ];
    let got = compared(&design(), &of).unwrap();
    assert_eq!(
        got.stands_behind,
        [
            row("src/pump.rs", "art:pump", &["cap:pump", "ver:pump"]),
            row("src/valve.rs", "art:src", &["cap:all"]),
            row("Sheet A-101", "art:sheet", &["cmp:hall"]),
        ]
    );
    assert_eq!(
        got.unknown,
        ["new/idea.rs", "old/plan.md"],
        "a withdrawn file covers nothing"
    );
    assert_eq!(
        got.propagation_seeds,
        ["cap:all", "cap:pump", "cmp:hall", "ver:pump"]
    );
    let nothing = compared(&design(), &[]).unwrap();
    assert_eq!(nothing, ChangedCompared::default());
}

#[test]
fn a_file_with_nothing_linked_is_known_and_two_at_one_place_are_both_named() {
    let d = design().with("Artifact", "art:twin", &[("location", "src/pump.rs")]);
    let got = compared(&d, &["src/pump.rs"]).unwrap();
    assert_eq!(got.stands_behind[0].artifacts, ["art:pump", "art:twin"]);
    let bare = TwoLists::default().with("Artifact", "art:a", &[("location", "a")]);
    let got = compared(&bare, &["a"]).unwrap();
    assert_eq!(got.stands_behind, [row("a", "art:a", &[])]);
}

#[test]
fn a_read_that_fails_or_is_stopped_gives_no_part_answer() {
    for nth in 1..=2 {
        let stopped = compared(&design().failing_at(nth, Fault::Stopped), &["src/pump.rs"]);
        assert!(matches!(stopped, Err(Failed::Stopped)), "{nth}");
        let failed = compared(&design().failing_at(nth, Fault::Storage), &["src/pump.rs"]);
        assert!(matches!(failed, Err(Failed::Storage(_))), "{nth}");
    }
}
