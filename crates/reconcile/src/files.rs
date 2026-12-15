//! The comparison of the registered files with what the caller saw of each (interface 17, section 5, "The
//! registered files"): how one observation is judged, the direction when what a file implements was assessed, the
//! order of the divergences, what was not observed, and what is to be recorded.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/drift.rs` (`reconcile_artifacts`, `DriftKind`,
//! `DriftDirection`, `DriftFinding`, `DriftReport`, `severity_rank`), with its words and its field names, so the
//! handler builds `reconcile_artifacts`' reply from the answer without renaming. Two differences, each decided
//! (interface 17, section 9): the comparison writes nothing and returns what is to be recorded; and whether a file
//! is withdrawn, and whether two checksums agree, are answers it is handed.

use std::collections::{BTreeSet, HashSet};

use serde::Serialize;

use crate::ids::file_event_id;
use crate::record::{DependsOn, EventToWrite, ToRecord};
use crate::says::WhatTheKindsSay;
use crate::{Failed, Reads, Types};

/// What the caller saw of one registered file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservedFile {
    /// The registered file's id.
    pub artifact_id: String,
    /// Whether the file is there.
    pub present: bool,
    /// Its checksum, if one was taken. `None` means it was not hashed.
    pub checksum: Option<String>,
    /// The ids of what the file was seen to implement, if that was assessed. `None` means it was not assessed; an
    /// empty list means it was, and the file implements nothing.
    pub realizes: Option<Vec<String>>,
}

/// What the caller asked for beside the observations.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FilesAsked {
    /// Whether to say what is to be recorded. Looking is not writing (interface 17, rule 4).
    pub record: bool,
    /// Whether the observations are a complete sweep, so the files they do not name are reported.
    pub complete: bool,
    /// The time the caller gives, if any. `reconcile` reads no clock.
    pub at: Option<String>,
}

/// The kind of a divergence between a registered file and what was seen of it (reflow2's `DriftKind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FileKind {
    /// Registered in the design, and no longer there.
    MissingArtifact,
    /// There, and its content changed since it was registered.
    ChecksumChange,
    /// Seen, and no file is registered under its id.
    UndocumentedAddition,
    /// A registered file implements more than the design records.
    Understated,
    /// A registered file implements less than the design records.
    Overstated,
    /// It cannot be judged: no checksum recorded, or none seen.
    NoBaseline,
    /// The content changed, and the file says its content changes.
    ExpectedChange,
    /// The file is gone, and an accepted decision withdrew it.
    ExpectedAbsence,
}

impl FileKind {
    /// Its name in a reply, and in a drift event's id.
    fn as_str(self) -> &'static str {
        match self {
            FileKind::MissingArtifact => "missing_artifact",
            FileKind::ChecksumChange => "checksum_change",
            FileKind::UndocumentedAddition => "undocumented_addition",
            FileKind::Understated => "understated",
            FileKind::Overstated => "overstated",
            FileKind::NoBaseline => "no_baseline",
            FileKind::ExpectedChange => "expected_change",
            FileKind::ExpectedAbsence => "expected_absence",
        }
    }

    /// The drift type its event is recorded as; `None` when nothing is recorded for it. A file that implements
    /// more is an undocumented addition, and one that implements less is a mismatch with the specification
    /// (reflow2's `drift_type`).
    fn drift_type(self) -> Option<&'static str> {
        match self {
            FileKind::MissingArtifact => Some("missing_artifact"),
            FileKind::ChecksumChange => Some("checksum_change"),
            FileKind::UndocumentedAddition | FileKind::Understated => Some("undocumented_addition"),
            FileKind::Overstated => Some("spec_mismatch"),
            FileKind::NoBaseline | FileKind::ExpectedChange | FileKind::ExpectedAbsence => None,
        }
    }

    /// The severity of its drift event (reflow2's `severity`).
    fn severity(self) -> &'static str {
        match self {
            FileKind::MissingArtifact | FileKind::Overstated => "high",
            FileKind::ChecksumChange | FileKind::UndocumentedAddition | FileKind::Understated => {
                "medium"
            }
            FileKind::NoBaseline | FileKind::ExpectedChange | FileKind::ExpectedAbsence => "low",
        }
    }

    /// Its place in the order of the divergences, most severe first (reflow2's `severity_rank`).
    fn rank(self) -> u8 {
        match self {
            FileKind::MissingArtifact => 0,
            FileKind::Overstated => 1,
            FileKind::ChecksumChange => 2,
            FileKind::Understated => 3,
            FileKind::UndocumentedAddition => 4,
            FileKind::NoBaseline => 5,
            FileKind::ExpectedChange => 6,
            FileKind::ExpectedAbsence => 7,
        }
    }
}

/// Which way a file and the design differ on what the file implements (reflow2's `DriftDirection`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    /// The file implements what the design does not record.
    Understated,
    /// The design records what the file does not implement.
    Overstated,
    /// Both.
    Diverged,
}

/// One divergence between a registered file and what was seen of it, with reflow2's fields (its `DriftFinding`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileDivergence {
    /// The file it is about.
    pub artifact_id: String,
    /// Its kind.
    pub kind: FileKind,
    /// Its words.
    pub message: String,
    /// What the design records the file as implementing, sorted: where the divergence lands in the design.
    pub realizes: Vec<String>,
    /// The checksum seen, when the observation carried one and the kind keeps it.
    pub observed_checksum: Option<String>,
    /// The id of its drift event, when recording was asked and the kind records.
    pub event_id: Option<String>,
    /// Which way it diverges, when what the file implements was assessed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<Direction>,
    /// Seen to be implemented, and not recorded in the design.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unrecorded: Vec<String>,
    /// Recorded in the design, and not seen to be implemented.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unbuilt: Vec<String>,
}

/// The answer of the comparison, with reflow2's fields (its `DriftReport`), and what is to be recorded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FilesCompared {
    /// The divergences, most severe first, then by the file's id.
    pub findings: Vec<FileDivergence>,
    /// How many observations matched the recorded checksum.
    pub unchanged: usize,
    /// The files to be marked confirmed: those that matched, when recording was asked and a time given.
    pub confirmed: Vec<String>,
    /// The files that matched and cannot be marked, because recording was asked and no time was given.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unconfirmed_undated: Vec<String>,
    /// The registered files not observed, sorted. Only for a complete sweep.
    pub unobserved: Vec<String>,
    /// The records a change's spread starts from: what the files that diverge implement, sorted, each once.
    pub propagation_seeds: Vec<String>,
    /// The id of each divergence's drift event, in the divergences' order.
    pub recorded_events: Vec<String>,
    /// What is to be recorded, in the order to write it: each drift event, then each file to mark confirmed. Empty
    /// unless recording was asked.
    #[serde(skip)]
    pub to_record: Vec<ToRecord>,
}

fn text<'a>(record: &'a graph::Record, property: &str) -> Option<&'a str> {
    record
        .properties
        .get(property)
        .and_then(graph::Value::as_str)
}

/// What the design records the file as implementing, sorted (reflow2's `realized_targets`).
fn recorded_as_implementing<R: Reads + ?Sized>(
    reads: &R,
    types: &Types<'_>,
    artifact_id: &str,
) -> Result<Vec<String>, Failed> {
    let mut targets = Vec::new();
    for link in reads.links_out(artifact_id, types.realizes)? {
        targets.push(link?.to);
    }
    targets.sort();
    Ok(targets)
}

fn divergence(
    observed: &ObservedFile,
    kind: FileKind,
    message: String,
    realizes: Vec<String>,
    observed_checksum: Option<String>,
) -> FileDivergence {
    FileDivergence {
        artifact_id: observed.artifact_id.clone(),
        kind,
        message,
        realizes,
        observed_checksum,
        event_id: None,
        direction: None,
        unrecorded: Vec::new(),
        unbuilt: Vec::new(),
    }
}

/// Compare the registered files with what was seen of each (interface 17, section 3, "Compare the registered
/// files"). Reads through `reads` and nothing else, writes nothing, and reads no clock.
pub fn compare_files<R: Reads + ?Sized>(
    reads: &R,
    says: &dyn WhatTheKindsSay,
    types: &Types<'_>,
    observed: &[ObservedFile],
    asked: &FilesAsked,
) -> Result<FilesCompared, Failed> {
    let mut findings = Vec::new();
    let mut unchanged = 0usize;
    let mut matched: Vec<String> = Vec::new();

    for seen in observed {
        let id = seen.artifact_id.as_str();
        let Some(artifact) = reads.record(types.artifact, id)? else {
            findings.push(divergence(
                seen,
                FileKind::UndocumentedAddition,
                format!("'{id}' exists but is not registered in the design"),
                Vec::new(),
                seen.checksum.clone(),
            ));
            continue;
        };
        let realizes = recorded_as_implementing(reads, types, id)?;

        if !seen.present {
            let (kind, message) = if says.withdrawn(id)? {
                (
                    FileKind::ExpectedAbsence,
                    format!(
                        "'{id}' is gone, and an accepted decision retired it — the design and the build agree"
                    ),
                )
            } else {
                (
                    FileKind::MissingArtifact,
                    format!("'{id}' is registered in the design but no longer exists"),
                )
            };
            findings.push(divergence(seen, kind, message, realizes, None));
            continue;
        }

        let recorded = text(&artifact, "checksum").map(|c| says.one_form(c));
        let current = seen.checksum.as_deref().map(|c| says.one_form(c));
        match (&recorded, &current) {
            (Some(recorded), Some(current)) if says.agree(recorded, current) => {
                unchanged += 1;
                matched.push(id.to_string());
            }
            (Some(_), Some(current)) => {
                let volatility = text(&artifact, "volatility").unwrap_or("stable");
                let (kind, message) = if matches!(volatility, "append_only" | "living") {
                    (
                        FileKind::ExpectedChange,
                        format!(
                            "'{id}' has changed, and declares volatility '{volatility}' — expected, so not \
                             recorded as drift. Absence would still be reported."
                        ),
                    )
                } else {
                    (
                        FileKind::ChecksumChange,
                        format!("'{id}' has changed since it was registered against the design"),
                    )
                };
                findings.push(divergence(
                    seen,
                    kind,
                    message,
                    realizes.clone(),
                    Some(current.clone()),
                ));
            }
            (recorded, current) => {
                let why = match (recorded.is_some(), current.is_some()) {
                    (false, true) => "no checksum was recorded when it was registered",
                    (true, false) => "no checksum was supplied for it",
                    _ => "neither a recorded nor an observed checksum is available",
                };
                findings.push(divergence(
                    seen,
                    FileKind::NoBaseline,
                    format!("'{id}' cannot be checked for drift — {why}"),
                    realizes.clone(),
                    None,
                ));
            }
        }

        // Judged whether or not the checksum moved: what the file was seen to implement, beside what the design
        // records.
        if let Some(seen_to_implement) = &seen.realizes {
            let recorded: BTreeSet<&str> = realizes.iter().map(String::as_str).collect();
            let assessed: BTreeSet<&str> = seen_to_implement.iter().map(String::as_str).collect();
            let unrecorded: Vec<String> = assessed
                .difference(&recorded)
                .map(|s| (*s).to_string())
                .collect();
            let unbuilt: Vec<String> = recorded
                .difference(&assessed)
                .map(|s| (*s).to_string())
                .collect();
            let direction = match (unrecorded.is_empty(), unbuilt.is_empty()) {
                (true, true) => None,
                (false, true) => Some(Direction::Understated),
                (true, false) => Some(Direction::Overstated),
                (false, false) => Some(Direction::Diverged),
            };
            if let Some(direction) = direction {
                let mut parts = Vec::new();
                if !unrecorded.is_empty() {
                    parts.push(format!(
                        "implements {} that the design does not record",
                        unrecorded.join(", ")
                    ));
                }
                if !unbuilt.is_empty() {
                    parts.push(format!(
                        "does not implement {} that the design claims",
                        unbuilt.join(", ")
                    ));
                }
                let kind = match direction {
                    Direction::Understated => FileKind::Understated,
                    Direction::Overstated | Direction::Diverged => FileKind::Overstated,
                };
                findings.push(FileDivergence {
                    direction: Some(direction),
                    unrecorded,
                    unbuilt,
                    ..divergence(
                        seen,
                        kind,
                        format!("'{id}' {}", parts.join("; and ")),
                        realizes,
                        seen.checksum.clone(),
                    )
                });
            }
        }
    }

    // A list that is not complete is not evidence of absence (interface 17, rule 8).
    let mut unobserved = Vec::new();
    if asked.complete {
        let named: HashSet<&str> = observed.iter().map(|o| o.artifact_id.as_str()).collect();
        for artifact in reads.records_of_type(types.artifact)? {
            let artifact = artifact?;
            if !named.contains(artifact.id.as_str()) {
                unobserved.push(artifact.id);
            }
        }
        unobserved.sort();
    }

    findings.sort_by(|a, b| {
        a.kind
            .rank()
            .cmp(&b.kind.rank())
            .then_with(|| a.artifact_id.cmp(&b.artifact_id))
    });

    let mut to_record = Vec::new();
    let mut confirmed = Vec::new();
    let mut unconfirmed_undated = Vec::new();
    if asked.record {
        for finding in &mut findings {
            let Some(drift_type) = finding.kind.drift_type() else {
                continue;
            };
            let checksum_seen = match finding.kind {
                FileKind::ChecksumChange => finding.observed_checksum.as_deref(),
                _ => None,
            };
            let event_id =
                file_event_id(finding.kind.as_str(), &finding.artifact_id, checksum_seen);
            to_record.push(ToRecord::Event(EventToWrite {
                id: event_id.clone(),
                name: format!("{} drift", finding.artifact_id),
                summary: finding.message.clone(),
                drift_type,
                severity: finding.kind.severity(),
                detected_at: asked.at.clone(),
                // No file is registered under the id of an undocumented addition, so its event depends on nothing.
                depends_on: (finding.kind != FileKind::UndocumentedAddition)
                    .then(|| DependsOn::File(finding.artifact_id.clone())),
            }));
            finding.event_id = Some(event_id);
        }
        matched.sort();
        matched.dedup();
        // A confirmation with no date is not written, and is named (interface 17, rule 9).
        match &asked.at {
            Some(at) => {
                for artifact_id in &matched {
                    to_record.push(ToRecord::FileConfirmed {
                        artifact_id: artifact_id.clone(),
                        at: at.clone(),
                    });
                }
                confirmed = matched;
            }
            None => unconfirmed_undated = matched,
        }
    }

    let mut propagation_seeds: Vec<String> = findings
        .iter()
        .flat_map(|f| f.realizes.iter().cloned())
        .collect();
    propagation_seeds.sort();
    propagation_seeds.dedup();

    let recorded_events = findings.iter().filter_map(|f| f.event_id.clone()).collect();

    Ok(FilesCompared {
        findings,
        unchanged,
        confirmed,
        unconfirmed_undated,
        unobserved,
        propagation_seeds,
        recorded_events,
        to_record,
    })
}

#[cfg(test)]
mod tests;
