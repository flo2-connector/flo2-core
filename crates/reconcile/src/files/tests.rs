//! The comparison of the registered files, on `reconcile` alone (interface 17, section 11, the first list): a
//! stand-in of two lists is the design, and three small functions are what the kinds say. No store is opened.

use super::*;
use crate::stand_in::{Fault, Said, TYPES, TwoLists};

fn seen(id: &str) -> ObservedFile {
    ObservedFile {
        artifact_id: id.into(),
        present: true,
        checksum: None,
        realizes: None,
    }
}

fn hashed(id: &str, checksum: &str) -> ObservedFile {
    ObservedFile {
        checksum: Some(checksum.into()),
        ..seen(id)
    }
}

fn absent(id: &str) -> ObservedFile {
    ObservedFile {
        present: false,
        ..seen(id)
    }
}

fn implementing(mut file: ObservedFile, ids: &[&str]) -> ObservedFile {
    file.realizes = Some(ids.iter().map(|id| (*id).to_string()).collect());
    file
}

fn looking() -> FilesAsked {
    FilesAsked::default()
}

fn recording(at: Option<&str>) -> FilesAsked {
    FilesAsked {
        record: true,
        complete: false,
        at: at.map(str::to_string),
    }
}

/// A design with a file for every row of the table that judges an observation.
fn design() -> TwoLists {
    TwoLists::default()
        .with("Artifact", "art:same", &[("checksum", "h:aaaa")])
        .with("Artifact", "art:changed", &[("checksum", "h:aaaa")])
        .with(
            "Artifact",
            "art:living",
            &[("checksum", "h:aaaa"), ("volatility", "living")],
        )
        .with(
            "Artifact",
            "art:log",
            &[("checksum", "h:aaaa"), ("volatility", "append_only")],
        )
        .with("Artifact", "art:gone", &[("checksum", "h:aaaa")])
        .with("Artifact", "art:retired", &[("checksum", "h:aaaa")])
        .with("Artifact", "art:nobase", &[])
        .with("Artifact", "art:nohash", &[("checksum", "h:aaaa")])
        .with("Artifact", "art:neither", &[])
        .with("Artifact", "art:more", &[("checksum", "h:aaaa")])
        .with("Artifact", "art:less", &[("checksum", "h:aaaa")])
        .with("Artifact", "art:both", &[("checksum", "h:aaaa")])
        .with("Artifact", "art:exact", &[("checksum", "h:aaaa")])
        .with("Artifact", "art:unseen", &[("checksum", "h:aaaa")])
        // A record of another type under an id a file could have is not a registered file.
        .with_record("Capability", "cap:a")
        .with_link("REALIZES", "art:changed", "cap:b")
        .with_link("REALIZES", "art:changed", "cap:a")
        .with_link("REALIZES", "art:gone", "cap:c")
        .with_link("REALIZES", "art:more", "cap:a")
        .with_link("REALIZES", "art:less", "cap:a")
        .with_link("REALIZES", "art:less", "cap:b")
        .with_link("REALIZES", "art:both", "cap:a")
        .with_link("REALIZES", "art:exact", "cap:a")
        // Another link type out of a file is not what it implements.
        .with_link("DOCUMENTS", "art:exact", "cap:c")
}

fn every_row() -> Vec<ObservedFile> {
    vec![
        hashed("art:unknown", "cccc"),
        absent("art:retired"),
        absent("art:gone"),
        hashed("art:same", "aa"),
        hashed("art:living", "bbbb"),
        hashed("art:log", "bbbb"),
        hashed("art:changed", "bbbb"),
        hashed("art:nobase", "aaaa"),
        seen("art:nohash"),
        seen("art:neither"),
        implementing(hashed("art:more", "aaaa"), &["cap:b", "cap:a"]),
        implementing(hashed("art:less", "aaaa"), &["cap:a"]),
        implementing(hashed("art:both", "aaaa"), &["cap:c"]),
        implementing(hashed("art:exact", "aaaa"), &["cap:a"]),
    ]
}

fn compared(observed: &[ObservedFile], asked: &FilesAsked) -> FilesCompared {
    compare_files(
        &design(),
        &Said::withdrawn(&["art:retired"]),
        &TYPES,
        observed,
        asked,
    )
    .unwrap()
}

fn one(observed: ObservedFile) -> FileDivergence {
    let mut answer = compared(&[observed], &looking());
    assert_eq!(answer.findings.len(), 1, "{:?}", answer.findings);
    answer.findings.remove(0)
}

#[test]
fn each_row_that_judges_an_observation_gives_its_kind_in_reflow2s_words() {
    let d = one(hashed("art:unknown", "cccc"));
    assert_eq!(d.kind, FileKind::UndocumentedAddition);
    assert_eq!(
        d.message,
        "'art:unknown' exists but is not registered in the design"
    );
    assert_eq!(d.observed_checksum.as_deref(), Some("cccc"), "as sent");
    assert!(d.realizes.is_empty());

    let d = one(absent("art:retired"));
    assert_eq!(d.kind, FileKind::ExpectedAbsence);
    assert_eq!(
        d.message,
        "'art:retired' is gone, and an accepted decision retired it — the design and the build agree"
    );

    let d = one(absent("art:gone"));
    assert_eq!(d.kind, FileKind::MissingArtifact);
    assert_eq!(
        d.message,
        "'art:gone' is registered in the design but no longer exists"
    );
    assert_eq!(d.realizes, ["cap:c"]);
    assert_eq!(d.observed_checksum, None);

    let answer = compared(&[hashed("art:same", "aa")], &looking());
    assert!(
        answer.findings.is_empty(),
        "a shortened checksum agrees with the whole one"
    );
    assert_eq!(answer.unchanged, 1);

    let d = one(hashed("art:living", "bbbb"));
    assert_eq!(d.kind, FileKind::ExpectedChange);
    assert_eq!(
        d.message,
        "'art:living' has changed, and declares volatility 'living' — expected, so not recorded as drift. \
         Absence would still be reported."
    );
    let d = one(hashed("art:log", "bbbb"));
    assert_eq!(d.kind, FileKind::ExpectedChange);
    assert!(d.message.contains("volatility 'append_only'"));

    let d = one(hashed("art:changed", "bbbb"));
    assert_eq!(d.kind, FileKind::ChecksumChange);
    assert_eq!(
        d.message,
        "'art:changed' has changed since it was registered against the design"
    );
    assert_eq!(
        d.observed_checksum.as_deref(),
        Some("h:bbbb"),
        "in the one form"
    );
    assert_eq!(d.realizes, ["cap:a", "cap:b"], "sorted");

    for (file, why) in [
        (
            hashed("art:nobase", "aaaa"),
            "no checksum was recorded when it was registered",
        ),
        (seen("art:nohash"), "no checksum was supplied for it"),
        (
            seen("art:neither"),
            "neither a recorded nor an observed checksum is available",
        ),
    ] {
        let id = file.artifact_id.clone();
        let d = one(file);
        assert_eq!(d.kind, FileKind::NoBaseline);
        assert_eq!(
            d.message,
            format!("'{id}' cannot be checked for drift — {why}")
        );
        assert_eq!(d.observed_checksum, None);
    }

    let d = one(implementing(
        hashed("art:more", "aaaa"),
        &["cap:b", "cap:a"],
    ));
    assert_eq!(
        (d.kind, d.direction),
        (FileKind::Understated, Some(Direction::Understated))
    );
    assert_eq!(
        d.message,
        "'art:more' implements cap:b that the design does not record"
    );
    assert_eq!(
        (d.unrecorded, d.unbuilt),
        (vec!["cap:b".to_string()], vec![])
    );
    assert_eq!(d.observed_checksum.as_deref(), Some("aaaa"), "as sent");

    let d = one(implementing(hashed("art:less", "aaaa"), &["cap:a"]));
    assert_eq!(
        (d.kind, d.direction),
        (FileKind::Overstated, Some(Direction::Overstated))
    );
    assert_eq!(
        d.message,
        "'art:less' does not implement cap:b that the design claims"
    );

    let d = one(implementing(hashed("art:both", "aaaa"), &["cap:c"]));
    assert_eq!(
        (d.kind, d.direction),
        (FileKind::Overstated, Some(Direction::Diverged))
    );
    assert_eq!(
        d.message,
        "'art:both' implements cap:c that the design does not record; and does not implement cap:a that the \
         design claims"
    );

    let answer = compared(
        &[implementing(hashed("art:exact", "aaaa"), &["cap:a"])],
        &looking(),
    );
    assert!(
        answer.findings.is_empty(),
        "what was seen is what is recorded"
    );
}

#[test]
fn what_a_file_implements_is_judged_whether_or_not_its_checksum_moved_and_not_for_an_absent_file() {
    let answer = compared(
        &[implementing(hashed("art:less", "bbbb"), &["cap:a"])],
        &looking(),
    );
    let kinds: Vec<FileKind> = answer.findings.iter().map(|f| f.kind).collect();
    assert_eq!(kinds, [FileKind::Overstated, FileKind::ChecksumChange]);

    let answer = compared(&[implementing(absent("art:gone"), &[])], &looking());
    let kinds: Vec<FileKind> = answer.findings.iter().map(|f| f.kind).collect();
    assert_eq!(kinds, [FileKind::MissingArtifact]);
}

#[test]
fn the_divergences_come_in_reflow2s_order_and_the_same_evidence_gives_the_same_answer_twice() {
    let first = compared(&every_row(), &looking());
    let order: Vec<(&str, &str)> = first
        .findings
        .iter()
        .map(|f| (f.kind.as_str(), f.artifact_id.as_str()))
        .collect();
    assert_eq!(
        order,
        [
            ("missing_artifact", "art:gone"),
            ("overstated", "art:both"),
            ("overstated", "art:less"),
            ("checksum_change", "art:changed"),
            ("understated", "art:more"),
            ("undocumented_addition", "art:unknown"),
            ("no_baseline", "art:neither"),
            ("no_baseline", "art:nobase"),
            ("no_baseline", "art:nohash"),
            ("expected_change", "art:living"),
            ("expected_change", "art:log"),
            ("expected_absence", "art:retired"),
        ]
    );
    assert_eq!(
        first.unchanged, 5,
        "same, more, less, both and exact matched"
    );
    assert_eq!(first.propagation_seeds, ["cap:a", "cap:b", "cap:c"]);

    let mut reversed = every_row();
    reversed.reverse();
    let second = compared(&reversed, &looking());
    assert_eq!(first, second, "whatever order the observations came in");
    assert_eq!(first, compared(&every_row(), &looking()));
}

#[test]
fn looking_is_not_writing() {
    let answer = compared(&every_row(), &looking());
    assert!(answer.to_record.is_empty());
    assert!(answer.recorded_events.is_empty());
    assert!(answer.confirmed.is_empty());
    assert!(answer.unconfirmed_undated.is_empty());
    assert!(answer.findings.iter().all(|f| f.event_id.is_none()));

    // A time alone records nothing.
    let dated = FilesAsked {
        at: Some("2026-12-15T09:00:00Z".into()),
        ..looking()
    };
    assert!(compared(&every_row(), &dated).to_record.is_empty());
}

#[test]
fn asked_to_record_each_divergence_that_records_is_a_drift_event_and_each_match_a_date() {
    let at = "2026-12-15T09:00:00Z";
    let answer = compared(&every_row(), &recording(Some(at)));

    let events: Vec<&EventToWrite> = answer
        .to_record
        .iter()
        .filter_map(|item| match item {
            ToRecord::Event(e) => Some(e),
            _ => None,
        })
        .collect();
    let told: Vec<(&str, &str, &str, Option<&str>)> = events
        .iter()
        .map(|e| {
            (
                e.name.as_str(),
                e.drift_type,
                e.severity,
                match &e.depends_on {
                    Some(DependsOn::File(id)) => Some(id.as_str()),
                    Some(DependsOn::Check(_)) => panic!("a file's event depends on a file"),
                    None => None,
                },
            )
        })
        .collect();
    assert_eq!(
        told,
        [
            (
                "art:gone drift",
                "missing_artifact",
                "high",
                Some("art:gone")
            ),
            ("art:both drift", "spec_mismatch", "high", Some("art:both")),
            ("art:less drift", "spec_mismatch", "high", Some("art:less")),
            (
                "art:changed drift",
                "checksum_change",
                "medium",
                Some("art:changed")
            ),
            (
                "art:more drift",
                "undocumented_addition",
                "medium",
                Some("art:more")
            ),
            ("art:unknown drift", "undocumented_addition", "medium", None),
        ],
        "none for a missing baseline, an expected change or an expected absence"
    );
    for event in &events {
        assert_eq!(event.detected_at.as_deref(), Some(at));
        let finding = answer
            .findings
            .iter()
            .find(|f| f.event_id.as_deref() == Some(event.id.as_str()))
            .expect("each event is a divergence's");
        assert_eq!(event.summary, finding.message);
    }
    assert_eq!(
        answer.recorded_events,
        events.iter().map(|e| e.id.clone()).collect::<Vec<_>>()
    );

    // The drift events come first, then the dates, by file.
    let confirmed: Vec<(&str, &str)> = answer.to_record[events.len()..]
        .iter()
        .map(|item| match item {
            ToRecord::FileConfirmed { artifact_id, at } => (artifact_id.as_str(), at.as_str()),
            other => panic!("not a file to mark: {other:?}"),
        })
        .collect();
    assert_eq!(
        confirmed,
        [
            ("art:both", at),
            ("art:exact", at),
            ("art:less", at),
            ("art:more", at),
            ("art:same", at)
        ]
    );
    assert_eq!(
        answer.confirmed,
        ["art:both", "art:exact", "art:less", "art:more", "art:same"]
    );
    assert!(answer.unconfirmed_undated.is_empty());
}

#[test]
fn a_drift_events_id_is_fixed_by_what_it_is_about() {
    let id_of = |observed: ObservedFile, kind: FileKind| {
        compared(&[observed], &recording(None))
            .findings
            .into_iter()
            .find(|f| f.kind == kind)
            .and_then(|f| f.event_id)
            .unwrap()
    };
    let first = id_of(hashed("art:changed", "bbbb"), FileKind::ChecksumChange);
    assert_eq!(
        first,
        id_of(hashed("art:changed", "h:bbbb"), FileKind::ChecksumChange),
        "the same content in another form is the same event"
    );
    assert_ne!(
        first,
        id_of(hashed("art:changed", "cccc"), FileKind::ChecksumChange),
        "a change to another content is another event"
    );
    assert_eq!(
        id_of(
            hashed("art:unknown", "cccc"),
            FileKind::UndocumentedAddition
        ),
        id_of(seen("art:unknown"), FileKind::UndocumentedAddition),
        "only a changed checksum is part of an id"
    );
    assert_ne!(
        id_of(
            implementing(hashed("art:more", "aaaa"), &["cap:a", "cap:b"]),
            FileKind::Understated
        ),
        id_of(hashed("art:more", "bbbb"), FileKind::ChecksumChange)
    );
    assert_eq!(
        first,
        crate::ids::file_event_id("checksum_change", "art:changed", Some("h:bbbb"))
    );
}

#[test]
fn a_file_that_matched_with_no_time_given_has_no_item_and_is_named() {
    let answer = compared(
        &[
            hashed("art:same", "aaaa"),
            hashed("art:exact", "aaaa"),
            hashed("art:same", "aaaa"),
        ],
        &recording(None),
    );
    assert!(answer.to_record.is_empty());
    assert!(answer.confirmed.is_empty());
    assert_eq!(
        answer.unconfirmed_undated,
        ["art:exact", "art:same"],
        "each once"
    );
    assert_eq!(
        answer.unchanged, 3,
        "every observation that matched is counted"
    );
}

#[test]
fn what_was_not_observed_is_empty_unless_the_list_was_said_to_be_complete() {
    let observed = [hashed("art:same", "aaaa"), absent("art:gone")];
    assert!(compared(&observed, &looking()).unobserved.is_empty());

    let complete = FilesAsked {
        complete: true,
        ..looking()
    };
    let answer = compared(&observed, &complete);
    assert_eq!(answer.unobserved.len(), 12);
    assert!(answer.unobserved.is_sorted());
    assert!(!answer.unobserved.iter().any(|id| id == "art:same"));
    assert!(!answer.unobserved.iter().any(|id| id == "art:gone"));
    assert!(
        !answer.unobserved.iter().any(|id| id == "cap:a"),
        "only registered files"
    );
}

#[test]
fn withdrawn_is_asked_only_for_a_file_reported_absent() {
    let design = design();
    let said = Said::withdrawn(&["art:retired"]);
    compare_files(
        &design,
        &said,
        &TYPES,
        &[
            hashed("art:same", "aaaa"),
            hashed("art:changed", "bbbb"),
            absent("art:unknown"),
        ],
        &looking(),
    )
    .unwrap();
    assert_eq!(
        said.asked_withdrawn(),
        0,
        "not for a file that is there, nor for one nobody registered"
    );
    compare_files(&design, &said, &TYPES, &[absent("art:gone")], &looking()).unwrap();
    assert_eq!(said.asked_withdrawn(), 1);
}

/// The reads of one comparison do not grow with the design (interface 17, rule 14): one record and its links for
/// each observation, and one read of every registered file only for a complete sweep.
#[test]
fn at_1000_and_at_10000_records_the_comparison_makes_the_same_reads() {
    for files in [1_000usize, 10_000] {
        let mut design = TwoLists::default();
        for n in 0..files {
            design = design.with(
                "Artifact",
                &format!("art:{n:05}"),
                &[("checksum", "h:aaaa")],
            );
        }
        let observed: Vec<ObservedFile> = (0..10)
            .map(|n| hashed(&format!("art:{n:05}"), "aaaa"))
            .chain([absent("art:00010"), seen("art:nobody")])
            .collect();
        let said = Said::default();

        compare_files(&design, &said, &TYPES, &observed, &recording(Some("now"))).unwrap();
        let asked = design.asked();
        assert_eq!(
            (
                asked.record,
                asked.links_out,
                asked.records_of_type,
                asked.links_in
            ),
            (12, 11, 0, 0),
            "at {files} records: one record for each observation, and its links when it is registered"
        );

        let complete = FilesAsked {
            complete: true,
            ..looking()
        };
        let answer = compare_files(&design, &said, &TYPES, &observed, &complete).unwrap();
        assert_eq!(answer.unobserved.len(), files - 11);
        assert_eq!(
            design.asked().records_of_type,
            1,
            "at {files} records: every registered file is read once, for a complete sweep only"
        );
        assert_eq!(design.asked().total(), 2 * (12 + 11) + 1);
    }
}

#[test]
fn a_view_made_to_stop_or_to_fail_ends_the_comparison_with_no_answer() {
    let complete = FilesAsked {
        record: true,
        complete: true,
        at: Some("now".into()),
    };
    // 28 reads are made for the whole list: stop or fail at each in turn.
    let reads_made = {
        let design = design();
        compare_files(&design, &Said::default(), &TYPES, &every_row(), &complete).unwrap();
        design.asked().total()
    };
    assert_eq!(reads_made, 28);
    for nth in 1..=reads_made {
        let stopped = compare_files(
            &design().failing_at(nth, Fault::Stopped),
            &Said::default(),
            &TYPES,
            &every_row(),
            &complete,
        );
        assert!(matches!(stopped, Err(Failed::Stopped)), "read {nth}");
        let failed = compare_files(
            &design().failing_at(nth, Fault::Storage),
            &Said::default(),
            &TYPES,
            &every_row(),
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
fn an_answer_of_the_kinds_that_fails_is_passed_up_unchanged() {
    let failed = compare_files(
        &design(),
        &Said::failing(),
        &TYPES,
        &[hashed("art:same", "aaaa"), absent("art:gone")],
        &looking(),
    );
    assert!(
        matches!(&failed, Err(Failed::Kinds(words)) if words == "the decision kind could not say"),
        "{failed:?}"
    );
}

#[test]
fn the_answer_serialises_under_reflow2s_field_names() {
    let answer = compared(
        &[
            implementing(hashed("art:both", "aaaa"), &["cap:c"]),
            hashed("art:same", "aaaa"),
        ],
        &recording(None),
    );
    let value = serde_json::to_value(&answer).unwrap();
    let mut fields: Vec<&str> = value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    fields.sort_unstable();
    assert_eq!(
        fields,
        [
            "confirmed",
            "findings",
            "propagation_seeds",
            "recorded_events",
            "unchanged",
            "unconfirmed_undated",
            "unobserved"
        ],
        "what is to be recorded is not part of the reply"
    );
    let finding = &value["findings"][0];
    assert_eq!(finding["kind"], "overstated");
    assert_eq!(finding["direction"], "diverged");
    assert_eq!(finding["unrecorded"][0], "cap:c");
    assert_eq!(finding["unbuilt"][0], "cap:a");

    let plain = serde_json::to_value(compared(&[absent("art:gone")], &looking())).unwrap();
    assert!(
        plain.get("unconfirmed_undated").is_none(),
        "left out when empty"
    );
    let finding = plain["findings"][0].as_object().unwrap();
    assert!(finding["observed_checksum"].is_null() && finding["event_id"].is_null());
    assert!(
        !finding.contains_key("direction")
            && !finding.contains_key("unrecorded")
            && !finding.contains_key("unbuilt"),
        "left out when what the file implements was not assessed"
    );
}
