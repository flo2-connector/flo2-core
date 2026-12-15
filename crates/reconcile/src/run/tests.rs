//! The comparison of a test run, on `reconcile` alone (interface 17, section 11, the first list): a stand-in of
//! two lists is the design. No store is opened.

use graph::Value;

use super::*;
use crate::stand_in::{Fault, TYPES, TwoLists};

fn by_id(id: &str, outcome: &str) -> ObservedOutcome {
    ObservedOutcome {
        verification_id: id.into(),
        outcome: outcome.into(),
    }
}

fn file(location: &str, outcome: &str) -> ObservedTestFile {
    ObservedTestFile {
        location: location.into(),
        outcome: outcome.into(),
    }
}

fn looking() -> RunAsked {
    RunAsked::default()
}

fn recording(at: Option<&str>) -> RunAsked {
    RunAsked {
        record: true,
        complete: false,
        at: at.map(str::to_string),
    }
}

const STATUSES: [&str; 5] = ["planned", "passing", "failing", "skipped", "blocked"];
const OUTCOMES: [&str; 4] = ["passed", "failed", "skipped", "blocked"];

/// A check for every pair of a recorded status and a reported outcome, and the checks a test file finds.
fn design() -> TwoLists {
    let mut d = TwoLists::default();
    for status in STATUSES {
        for outcome in OUTCOMES {
            let id = format!("ver:{status}-{outcome}");
            d = d
                .with("Verification", &id, &[("status", status)])
                .with_link("VERIFIES", &id, "cap:a");
        }
    }
    d.with_record("Verification", "ver:says-nothing")
        .with(
            "Verification",
            "ver:verifies-three",
            &[("status", "passing")],
        )
        .with_link("VERIFIES", "ver:verifies-three", "req:a")
        .with_link("VERIFIES", "ver:verifies-three", "cap:b")
        .with_link("VERIFIES", "ver:verifies-three", "cap:a")
        .with(
            "Verification",
            "ver:own-file",
            &[("status", "passing"), ("location", "./tests/own.rs")],
        )
        .with(
            "Verification",
            "ver:shares-a",
            &[("status", "passing"), ("location", "tests/shared.rs")],
        )
        .with(
            "Verification",
            "ver:shares-b",
            &[("status", "failing"), ("location", "tests/shared.rs")],
        )
        .with(
            "Verification",
            "ver:through-files",
            &[("status", "passing")],
        )
        .with(
            "Verification",
            "ver:empty-location",
            &[("status", "passing"), ("location", "")],
        )
        .with("Artifact", "art:t1", &[("location", "tests/t1.rs")])
        .with("Artifact", "art:t2", &[("location", "./tests/t2.rs")])
        .with_record("Artifact", "art:nowhere")
        .with_link("IMPLEMENTS", "art:t1", "ver:through-files")
        .with_link("IMPLEMENTS", "art:t2", "ver:through-files")
        .with_link("IMPLEMENTS", "art:nowhere", "ver:through-files")
        .with_link("IMPLEMENTS", "art:not-registered", "ver:through-files")
}

fn every_pair() -> Vec<ObservedOutcome> {
    let mut run = Vec::new();
    for status in STATUSES {
        for outcome in OUTCOMES {
            run.push(by_id(&format!("ver:{status}-{outcome}"), outcome));
        }
    }
    run
}

fn compared(
    design: &TwoLists,
    ids: &[ObservedOutcome],
    files: &[ObservedTestFile],
    asked: &RunAsked,
) -> RunCompared {
    compare_run(design, &TYPES, ids, files, asked).unwrap()
}

#[test]
fn each_pair_of_a_recorded_status_and_an_outcome_is_an_agreement_or_a_divergence_in_reflow2s_words()
{
    let got = compared(&design(), &every_pair(), &[], &looking());
    assert_eq!(
        got.agreements, 4,
        "passing-passed, failing-failed, skipped-skipped, blocked-blocked"
    );
    assert_eq!(got.findings.len(), 16);
    for f in &got.findings {
        let (declared, observed) = f
            .verification_id
            .strip_prefix("ver:")
            .unwrap()
            .split_once('-')
            .unwrap();
        assert_eq!(
            (f.declared.as_str(), f.observed.as_str()),
            (declared, observed)
        );
        assert_eq!(
            f.message,
            format!(
                "'{}' is recorded as '{declared}' and the run reported '{observed}'",
                f.verification_id
            )
        );
        assert_eq!(f.verifies, ["cap:a"]);
        assert_eq!(f.event_id, None);
    }
    assert_eq!(got.propagation_seeds, ["cap:a"]);

    // A check that says no status is read as planned; what a check verifies comes sorted.
    let got = compared(
        &design(),
        &[
            by_id("ver:says-nothing", "passed"),
            by_id("ver:verifies-three", "failed"),
        ],
        &[],
        &looking(),
    );
    assert_eq!(got.findings[0].verification_id, "ver:verifies-three");
    assert_eq!(got.findings[0].verifies, ["cap:a", "cap:b", "req:a"]);
    assert_eq!(got.findings[1].declared, "planned");
    assert_eq!(got.propagation_seeds, ["cap:a", "cap:b", "req:a"]);
}

#[test]
fn an_id_no_check_has_and_an_outcome_that_is_none_of_the_four_are_named_and_the_rest_is_compared() {
    let got = compared(
        &design(),
        &[
            by_id("ver:z", "passed"),
            by_id("ver:passing-passed", "green"),
            by_id("ver:a", "failed"),
            by_id("ver:passing-passed", "passed"),
            by_id("ver:z", "failed"),
            by_id("ver:nobody", "amber"),
        ],
        &[],
        &recording(Some("now")),
    );
    assert_eq!(
        got.unknown_ids,
        ["ver:a", "ver:z", "ver:z"],
        "sorted, each time it was named"
    );
    assert_eq!(
        got.rejected,
        [
            "ver:nobody: outcome 'amber' is not one of passed/failed/skipped/blocked",
            "ver:passing-passed: outcome 'green' is not one of passed/failed/skipped/blocked",
        ]
    );
    assert_eq!(got.agreements, 1);
    assert_eq!(
        got.stamped,
        ["ver:passing-passed"],
        "only a check the run reached is stamped"
    );
}

#[test]
fn the_divergences_come_broken_first_then_by_id_and_the_same_run_gives_the_same_answer_twice() {
    let mut run = every_pair();
    run.reverse();
    let got = compared(&design(), &run, &[], &looking());
    let ids: Vec<&str> = got
        .findings
        .iter()
        .map(|f| f.verification_id.as_str())
        .collect();
    assert_eq!(
        ids[0], "ver:passing-failed",
        "believed proven, actually broken"
    );
    let mut rest = ids[1..].to_vec();
    rest.sort_unstable();
    assert_eq!(ids[1..], rest[..]);
    assert_eq!(got, compared(&design(), &run, &[], &looking()));

    // A check compared twice keeps the order it was compared in.
    let twice = compared(
        &design(),
        &[
            by_id("ver:failing-passed", "skipped"),
            by_id("ver:failing-passed", "passed"),
        ],
        &[],
        &looking(),
    );
    let observed: Vec<&str> = twice.findings.iter().map(|f| f.observed.as_str()).collect();
    assert_eq!(observed, ["skipped", "passed"]);
}

#[test]
fn a_test_file_finds_its_checks_and_a_check_under_several_files_takes_the_worst_outcome() {
    let d = design();
    let got = compared(
        &d,
        &[],
        &[
            file("tests/own.rs", "passed"),
            file(" ./tests/own.rs ", "blocked"),
            file("tests/own.rs", "skipped"),
            file("./tests/shared.rs", "failed"),
            file("tests/t1.rs", "skipped"),
            file("tests/t2.rs", "passed"),
            file("tests/unmapped.rs", "failed"),
            file("", "failed"),
            file("tests/unmapped.rs", "passed"),
        ],
        &looking(),
    );
    let seen: Vec<(&str, &str)> = got
        .findings
        .iter()
        .map(|f| (f.verification_id.as_str(), f.observed.as_str()))
        .collect();
    assert_eq!(
        seen,
        [
            ("ver:shares-a", "failed"),
            ("ver:own-file", "blocked"),
            ("ver:through-files", "skipped"),
        ],
        "the worst of each: failed, then blocked, then skipped, then passed"
    );
    assert_eq!(got.agreements, 1, "ver:shares-b is recorded failing");
    assert_eq!(
        got.unmapped_locations.as_deref(),
        Some(&["".to_string(), "tests/unmapped.rs".to_string()][..]),
        "as the caller wrote them, sorted, each once"
    );

    // With no test file given the checks' locations are not read, and the field is not there.
    let d = design();
    let got = compared(&d, &[by_id("ver:own-file", "passed")], &[], &looking());
    assert_eq!(got.unmapped_locations, None);
    assert_eq!(d.asked().total(), 2, "the check, and the drift events");
    assert_eq!(d.asked().links_in, 0);
}

#[test]
fn a_check_named_by_its_id_and_by_its_test_file_is_compared_twice() {
    let got = compared(
        &design(),
        &[by_id("ver:own-file", "failed")],
        &[file("tests/own.rs", "failed")],
        &recording(None),
    );
    assert_eq!(
        got.findings.len(),
        2,
        "kept from reflow2 (interface 17, section 10)"
    );
    assert_eq!(got.findings[0], got.findings[1]);
    assert_eq!(got.recorded_events.len(), 2);
    assert_eq!(got.recorded_events[0], got.recorded_events[1]);
    assert_eq!(got.stamped, ["ver:own-file"]);
}

#[test]
fn what_a_run_did_not_reach_is_named_only_for_a_complete_run_and_only_claims_about_a_run() {
    let d = design();
    assert!(compared(&d, &[], &[], &looking()).unobserved.is_empty());
    assert_eq!(
        d.asked().total(),
        0,
        "nothing given and nothing asked: no read"
    );

    let complete = RunAsked {
        complete: true,
        ..RunAsked::default()
    };
    let got = compared(
        &design(),
        &[by_id("ver:passing-passed", "passed")],
        &[],
        &complete,
    );
    let mut expected: Vec<String> = Vec::new();
    for outcome in OUTCOMES {
        expected.push(format!("ver:failing-{outcome}"));
        if outcome != "passed" {
            expected.push(format!("ver:passing-{outcome}"));
        }
    }
    expected.extend(
        [
            "ver:empty-location",
            "ver:own-file",
            "ver:shares-a",
            "ver:shares-b",
            "ver:through-files",
            "ver:verifies-three",
        ]
        .map(str::to_string),
    );
    expected.sort();
    assert_eq!(
        got.unobserved, expected,
        "planned, skipped and blocked are not claims about a run"
    );
}

fn with_events(d: TwoLists) -> TwoLists {
    let event =
        |d: TwoLists, id: &str, drift_type: &str, resolved: Option<bool>, about: Option<&str>| {
            let mut properties = vec![("drift_type", Value::String(drift_type.into()))];
            if let Some(resolved) = resolved {
                properties.push(("resolved", Value::Bool(resolved)));
            }
            let d = d.with_values("DriftEvent", id, &properties);
            match about {
                Some(check) => d.with_link("DEPENDS_ON", id, check),
                None => d,
            }
        };
    let shown = run_event_id("ver:passing-failed", "passing", "failed");
    let d = event(
        d,
        &shown,
        "status_mismatch",
        Some(false),
        Some("ver:passing-failed"),
    );
    let d = event(
        d,
        "drift:earlier",
        "status_mismatch",
        Some(false),
        Some("ver:passing-failed"),
    );
    let d = event(
        d,
        "drift:no-mark",
        "status_mismatch",
        None,
        Some("ver:passing-passed"),
    );
    let d = event(
        d,
        "drift:done",
        "status_mismatch",
        Some(true),
        Some("ver:passing-passed"),
    );
    let d = event(
        d,
        "drift:of-a-file",
        "checksum_change",
        Some(false),
        Some("ver:passing-passed"),
    );
    let d = event(
        d,
        "drift:not-reached",
        "status_mismatch",
        Some(false),
        Some("ver:failing-failed"),
    );
    event(
        d,
        "drift:about-nothing",
        "status_mismatch",
        Some(false),
        None,
    )
}

#[test]
fn an_earlier_drift_event_is_resolved_when_the_run_no_longer_shows_it_asked_to_record_or_not() {
    let run = [
        by_id("ver:passing-failed", "failed"),
        by_id("ver:passing-passed", "passed"),
    ];
    for asked in [looking(), recording(Some("now"))] {
        let got = compared(&with_events(design()), &run, &[], &asked);
        assert_eq!(
            got.resolved_events,
            ["drift:earlier", "drift:no-mark"],
            "left: the divergence shown again, one resolved already, one of another type, one about a check \
             not reached, one about nothing"
        );
        let resolutions: Vec<&str> = got
            .to_record
            .iter()
            .filter_map(|item| match item {
                ToRecord::EventResolved { id } => Some(id.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(resolutions, ["drift:earlier", "drift:no-mark"]);
        if !asked.record {
            assert_eq!(
                got.to_record.len(),
                2,
                "on a look, only resolutions are to be recorded"
            );
            assert!(got.stamped.is_empty() && got.recorded_events.is_empty());
        }
    }
    // A run that reached no check answers none.
    let got = compared(
        &with_events(design()),
        &[by_id("ver:nobody", "passed")],
        &[],
        &looking(),
    );
    assert!(got.resolved_events.is_empty() && got.to_record.is_empty());
}

#[test]
fn asked_to_record_every_check_reached_is_stamped_and_each_divergence_is_a_drift_event() {
    let got = compared(
        &design(),
        &[
            by_id("ver:passing-passed", "passed"),
            by_id("ver:passing-failed", "failed"),
            by_id("ver:planned-skipped", "skipped"),
            by_id("ver:nobody", "failed"),
        ],
        &[],
        &recording(Some("2026-12-15T09:00:00Z")),
    );
    assert_eq!(
        got.stamped,
        [
            "ver:passing-failed",
            "ver:passing-passed",
            "ver:planned-skipped"
        ]
    );
    let at = Some("2026-12-15T09:00:00Z".to_string());
    let stamp = |id: &str, outcome: &str| ToRecord::CheckCompared {
        verification_id: id.into(),
        outcome: outcome.into(),
        at: at.clone(),
    };
    let event = |id: &str, declared: &str, observed: &str, severity: &'static str| {
        ToRecord::Event(EventToWrite {
            id: run_event_id(id, declared, observed),
            name: format!("{id} status drift"),
            summary: format!(
                "'{id}' is recorded as '{declared}' and the run reported '{observed}'"
            ),
            drift_type: "status_mismatch",
            severity,
            detected_at: at.clone(),
            depends_on: Some(DependsOn::Check(id.into())),
        })
    };
    assert_eq!(
        got.to_record,
        [
            stamp("ver:passing-passed", "passed"),
            stamp("ver:passing-failed", "failed"),
            stamp("ver:planned-skipped", "skipped"),
            event("ver:passing-failed", "passing", "failed", "high"),
            event("ver:planned-skipped", "planned", "skipped", "medium"),
        ],
        "the stamps in the run's order, then the events in the divergences' order"
    );
    assert_eq!(
        got.recorded_events,
        [
            run_event_id("ver:passing-failed", "passing", "failed"),
            run_event_id("ver:planned-skipped", "planned", "skipped"),
        ]
    );
    assert_eq!(
        got.findings[0].event_id.as_deref(),
        Some(got.recorded_events[0].as_str())
    );

    // With no time given the stamps and the events carry none.
    let undated = compared(
        &design(),
        &[by_id("ver:passing-failed", "failed")],
        &[],
        &recording(None),
    );
    assert!(matches!(
        &undated.to_record[0],
        ToRecord::CheckCompared { at: None, .. }
    ));
    assert!(matches!(&undated.to_record[1], ToRecord::Event(e) if e.detected_at.is_none()));
}

/// Ids reflow2 0.105.0 gave, captured from its program on 2026-12-15 on designs made for the purpose.
#[test]
fn a_runs_drift_event_has_the_id_reflow2_gave_the_same_divergence() {
    let got = compared(
        &design(),
        &[
            by_id("ver:passing-failed", "failed"),
            by_id("ver:blocked-failed", "failed"),
            by_id("ver:blocked-passed", "passed"),
        ],
        &[],
        &recording(None),
    );
    assert_eq!(
        got.recorded_events,
        [
            "drift:805c560191e8d446",
            "drift:1b55fc2f99506f34",
            "drift:43d1727d6a81a0d6",
        ]
    );
}

/// The reads a run is held to (interface 17, section 10): one record for each outcome and one read of its links
/// when it diverges; one read of the drift events, and one of the links of each unresolved one about a status; one
/// read of every check for a complete run; and, only when test files were given, one more read of every check, one
/// of the links into each, and one record for each file that carries one out. None of it grows with the records of
/// other types.
#[test]
fn the_reads_of_a_run_are_counted_and_do_not_grow_with_the_rest_of_the_design() {
    let grown = |others: usize| {
        let mut d = with_events(design());
        for n in 0..others {
            d = d
                .with_record("Requirement", &format!("req:{n:05}"))
                .with(
                    "Artifact",
                    &format!("art:other-{n:05}"),
                    &[("location", "src/x.rs")],
                )
                .with_link("REALIZES", &format!("art:other-{n:05}"), "cap:a");
        }
        d
    };
    let complete = RunAsked {
        record: true,
        complete: true,
        at: Some("now".into()),
    };
    let files = [
        file("tests/own.rs", "failed"),
        file("tests/t1.rs", "passed"),
    ];
    let mut counts = Vec::new();
    for others in [1_000, 10_000] {
        let d = grown(others);
        compare_run(&d, &TYPES, &every_pair(), &files, &complete).unwrap();
        counts.push(d.asked());
    }
    assert_eq!(
        counts[0], counts[1],
        "the same reads at 1,000 and at 10,000 other records"
    );
    let asked = counts[0];
    let checks = 27;
    // The 20 pairs and the 2 checks the files found, each read once.
    assert_eq!(
        asked.record,
        22 + 4,
        "and the four files named as carrying out a check, one of them not registered"
    );
    assert_eq!(
        asked.records_of_type, 3,
        "the checks twice (files, complete run) and the drift events once"
    );
    assert_eq!(
        asked.links_in, checks,
        "the files that carry out each check"
    );
    // 16 pairs and 1 check found by a file diverge (the other file's check agrees); 5 drift events are unresolved
    // and about a status, and the links of 4 are read: the fifth is the divergence still shown.
    assert_eq!(asked.links_out, 17 + 4);
}

#[test]
fn a_view_made_to_stop_or_to_fail_ends_the_comparison_with_no_answer() {
    let complete = RunAsked {
        record: true,
        complete: true,
        at: Some("now".into()),
    };
    let files = [
        file("tests/own.rs", "failed"),
        file("tests/t1.rs", "passed"),
    ];
    let run = [
        by_id("ver:passing-failed", "failed"),
        by_id("ver:passing-passed", "passed"),
    ];
    let reads_made = {
        let d = with_events(design());
        compare_run(&d, &TYPES, &run, &files, &complete).unwrap();
        d.asked().total()
    };
    assert!(reads_made > 30, "{reads_made}");
    for nth in 1..=reads_made {
        let stopped = compare_run(
            &with_events(design()).failing_at(nth, Fault::Stopped),
            &TYPES,
            &run,
            &files,
            &complete,
        );
        assert!(matches!(stopped, Err(Failed::Stopped)), "read {nth}");
        let failed = compare_run(
            &with_events(design()).failing_at(nth, Fault::Storage),
            &TYPES,
            &run,
            &files,
            &complete,
        );
        assert!(
            matches!(
                &failed,
                Err(Failed::Storage(graph::GraphError::Storage(words))) if words == "the disk is gone"
            ),
            "read {nth}: {failed:?}"
        );
    }
}

#[test]
fn the_answer_serialises_under_reflow2s_field_names() {
    let got = compared(
        &design(),
        &[by_id("ver:passing-failed", "failed")],
        &[file("tests/nowhere.rs", "passed")],
        &recording(None),
    );
    let json = serde_json::to_value(&got).unwrap();
    let mut fields: Vec<&str> = json
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    fields.sort_unstable();
    assert_eq!(
        fields,
        [
            "agreements",
            "findings",
            "propagation_seeds",
            "recorded_events",
            "rejected",
            "resolved_events",
            "stamped",
            "unknown_ids",
            "unmapped_locations",
            "unobserved",
        ]
    );
    assert_eq!(
        json["findings"][0],
        serde_json::json!({
            "verification_id": "ver:passing-failed",
            "declared": "passing",
            "observed": "failed",
            "message": "'ver:passing-failed' is recorded as 'passing' and the run reported 'failed'",
            "verifies": ["cap:a"],
            "event_id": "drift:805c560191e8d446",
        })
    );
    // With no test file given, `unmapped_locations` is left out; an event id not made is null.
    let looked = compared(
        &design(),
        &[by_id("ver:passing-failed", "failed")],
        &[],
        &looking(),
    );
    let json = serde_json::to_value(&looked).unwrap();
    assert!(json.get("unmapped_locations").is_none());
    assert!(json["findings"][0]["event_id"].is_null());
}
