//! The comparison of a test run with what each check records (interface 17, section 5, "A test run"): test files
//! turned into the checks they cover, how one outcome is judged, the order of the divergences, the checks a
//! complete run did not reach, the earlier drift events this run answers, and what is to be recorded.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/verify.rs` (`reconcile_verification`,
//! `resolve_observed_files`, `outcome_rank`, `agrees`, `VerificationFinding`, `VerificationDriftReport`) and the
//! joining of the two lists in `crates/reflow2-mcp/src/tools/assure.rs`, with its words and its field names, so the
//! handler builds `reconcile_verification`'s reply from the answer without renaming. Three behaviours of reflow2
//! are kept as they are (interface 17, section 10): a run answers earlier drift events even when it was only
//! looked at; a check named by its id and by its test file is compared twice; and an outcome that is not one of
//! the four is named under `rejected` and the rest of the run is still compared. Two differences, each decided
//! (interface 17, section 9; detailed design 14, choice E10): the comparison writes nothing and returns what is
//! to be recorded; and test files are turned into checks only when test files were given.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::ids::run_event_id;
use crate::record::{DependsOn, EventToWrite, ToRecord};
use crate::{Failed, Reads, Types};

/// The outcomes a run may report for a check.
const OUTCOMES: [&str; 4] = ["passed", "failed", "skipped", "blocked"];

/// The drift type of a divergence between a recorded status and a run.
const STATUS_MISMATCH: &str = "status_mismatch";

/// What a run reported for one check, named by its id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservedOutcome {
    /// The check's id.
    pub verification_id: String,
    /// What the run reported: `passed`, `failed`, `skipped`, or `blocked` when it could not run the check.
    pub outcome: String,
}

/// What a run reported for one test file, the unit a test runner reports in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservedTestFile {
    /// The file's path, as the design records it: a check's `location`, or the `location` of a registered file
    /// that carries out a check.
    pub location: String,
    /// What the run reported for the file.
    pub outcome: String,
}

/// What the caller asked for beside the outcomes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunAsked {
    /// Whether to say what is to be recorded: a stamp on every check reached, and a drift event for each
    /// divergence. An earlier drift event this run answers is to be marked resolved either way.
    pub record: bool,
    /// Whether the run was complete, so the checks that claim an outcome and were not reached are named.
    pub complete: bool,
    /// The time the caller gives, if any. `reconcile` reads no clock.
    pub at: Option<String>,
}

/// One divergence between a check's recorded status and what the run reported (reflow2's `VerificationFinding`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RunDivergence {
    /// The check.
    pub verification_id: String,
    /// What the design recorded: the check's `status`, `planned` when it says none.
    pub declared: String,
    /// What the run reported.
    pub observed: String,
    /// The divergence in words.
    pub message: String,
    /// What the check verifies, sorted: where the divergence lands in the design.
    pub verifies: Vec<String>,
    /// The id of its drift event, when recording was asked.
    pub event_id: Option<String>,
}

/// The answer of the comparison, with reflow2's fields (its `VerificationDriftReport`), and what is to be
/// recorded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RunCompared {
    /// The divergences: recorded passing and reported failed first, then by the check's id.
    pub findings: Vec<RunDivergence>,
    /// How many outcomes matched the recorded status.
    pub agreements: usize,
    /// The ids the run named that no check has, sorted.
    pub unknown_ids: Vec<String>,
    /// The outcomes refused by name, sorted; the rest of the run is still compared.
    pub rejected: Vec<String>,
    /// The checks recorded passing or failing that the run did not reach, sorted. Only for a complete run.
    pub unobserved: Vec<String>,
    /// The earlier drift events this run answers, sorted.
    pub resolved_events: Vec<String>,
    /// The id of each divergence's drift event, in the divergences' order. Empty unless recording was asked.
    pub recorded_events: Vec<String>,
    /// The records a change's spread starts from: what the diverging checks verify, sorted, each once.
    pub propagation_seeds: Vec<String>,
    /// The checks to be stamped as compared, sorted, each once. Empty unless recording was asked.
    pub stamped: Vec<String>,
    /// The test files no check is found by, sorted, each once. Present only when test files were given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unmapped_locations: Option<Vec<String>>,
    /// What is to be recorded, in the order to write it: each stamp, then each drift event to mark resolved, then
    /// each drift event to write.
    #[serde(skip)]
    pub to_record: Vec<ToRecord>,
}

fn text<'a>(record: &'a graph::Record, property: &str) -> Option<&'a str> {
    record
        .properties
        .get(property)
        .and_then(graph::Value::as_str)
}

/// A path as two records of it are compared: without the space around it and without a leading `./`.
fn one_form_of_a_path(location: &str) -> &str {
    location.trim().trim_start_matches("./")
}

/// The worst of several outcomes for one check wins: a failure, then a run that could not be made, then a skip,
/// then a pass. An outcome that is none of the four outranks them all, so the comparison names it.
fn rank(outcome: &str) -> u8 {
    match outcome {
        "passed" => 0,
        "skipped" => 1,
        "blocked" => 2,
        "failed" => 3,
        _ => 4,
    }
}

/// Whether a recorded status and a reported outcome say the same.
fn agrees(declared: &str, observed: &str) -> bool {
    matches!(
        (declared, observed),
        ("passing", "passed")
            | ("failing", "failed")
            | ("skipped", "skipped")
            | ("blocked", "blocked")
    )
}

/// Test files turned into the checks they cover, in the checks' id order, and the files no check is found by
/// (reflow2's `resolve_observed_files`). A file covers a check whose `location` it is, and a check that a
/// registered file at that location carries out; a check covered by several files takes the worst outcome.
fn checks_of_the_files<R: Reads + ?Sized>(
    reads: &R,
    types: &Types<'_>,
    files: &[ObservedTestFile],
) -> Result<(Vec<ObservedOutcome>, Vec<String>), Failed> {
    let mut by_location: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for check in reads.records_of_type(types.verification)? {
        let check = check?;
        if let Some(location) = text(&check, "location").filter(|l| !l.is_empty()) {
            by_location
                .entry(one_form_of_a_path(location).to_string())
                .or_default()
                .insert(check.id.clone());
        }
        for link in reads.links_in(&check.id, types.implements)? {
            let link = link?;
            if let Some(file) = reads.record(types.artifact, &link.from)?
                && let Some(location) = text(&file, "location").filter(|l| !l.is_empty())
            {
                by_location
                    .entry(one_form_of_a_path(location).to_string())
                    .or_default()
                    .insert(check.id.clone());
            }
        }
    }
    let mut worst: BTreeMap<&str, &str> = BTreeMap::new();
    let mut unmapped = BTreeSet::new();
    for file in files {
        let Some(checks) = by_location.get(one_form_of_a_path(&file.location)) else {
            unmapped.insert(file.location.clone());
            continue;
        };
        for check in checks {
            let keep = worst
                .get(check.as_str())
                .is_some_and(|w| rank(w) >= rank(&file.outcome));
            if !keep {
                worst.insert(check.as_str(), file.outcome.as_str());
            }
        }
    }
    Ok((
        worst
            .into_iter()
            .map(|(verification_id, outcome)| ObservedOutcome {
                verification_id: verification_id.to_string(),
                outcome: outcome.to_string(),
            })
            .collect(),
        unmapped.into_iter().collect(),
    ))
}

/// Compare a test run with what each check records (interface 17, section 3, "Compare a test run"). Reads through
/// `reads` and nothing else, writes nothing, and reads no clock. `by_id` are the outcomes named by a check's id;
/// `by_file` those named by a test file, turned into checks here and compared after the first.
pub fn compare_run<R: Reads + ?Sized>(
    reads: &R,
    types: &Types<'_>,
    by_id: &[ObservedOutcome],
    by_file: &[ObservedTestFile],
    asked: &RunAsked,
) -> Result<RunCompared, Failed> {
    // Only when test files were given (detailed design 14, choice E10).
    let (of_the_files, unmapped_locations) = if by_file.is_empty() {
        (Vec::new(), None)
    } else {
        let (checks, unmapped) = checks_of_the_files(reads, types, by_file)?;
        (checks, Some(unmapped))
    };

    let mut findings: Vec<RunDivergence> = Vec::new();
    let mut agreements = 0usize;
    let mut unknown_ids = Vec::new();
    let mut rejected = Vec::new();
    let mut reached: BTreeSet<String> = BTreeSet::new();
    let mut stamps = Vec::new();

    for seen in by_id.iter().chain(&of_the_files) {
        let id = seen.verification_id.as_str();
        if !OUTCOMES.contains(&seen.outcome.as_str()) {
            rejected.push(format!(
                "{id}: outcome '{}' is not one of {}",
                seen.outcome,
                OUTCOMES.join("/")
            ));
            continue;
        }
        let Some(check) = reads.record(types.verification, id)? else {
            unknown_ids.push(id.to_string());
            continue;
        };
        reached.insert(id.to_string());
        if asked.record {
            // Every check the run reached, agreeing or not: an agreeing run used to leave no trace.
            stamps.push(ToRecord::CheckCompared {
                verification_id: id.to_string(),
                outcome: seen.outcome.clone(),
                at: asked.at.clone(),
            });
        }
        let declared = text(&check, "status").unwrap_or("planned");
        if agrees(declared, &seen.outcome) {
            agreements += 1;
            continue;
        }
        let mut verifies = Vec::new();
        for link in reads.links_out(id, types.verifies)? {
            verifies.push(link?.to);
        }
        verifies.sort();
        findings.push(RunDivergence {
            verification_id: id.to_string(),
            declared: declared.to_string(),
            observed: seen.outcome.clone(),
            message: format!(
                "'{id}' is recorded as '{declared}' and the run reported '{}'",
                seen.outcome
            ),
            verifies,
            event_id: None,
        });
    }

    // Believed proven and actually broken sorts first; then by the check's id. The sort is stable, so a check
    // compared twice keeps the order it was compared in.
    findings.sort_by(|a, b| {
        let broken =
            |f: &RunDivergence| u8::from(!(f.declared == "passing" && f.observed == "failed"));
        broken(a)
            .cmp(&broken(b))
            .then_with(|| a.verification_id.cmp(&b.verification_id))
    });

    // A run that is not complete is not evidence of absence (interface 17, rule 8). Only a claim about a run can
    // be contradicted by a run that did not include it: planned, skipped and blocked are not such claims.
    let mut unobserved = Vec::new();
    if asked.complete {
        for check in reads.records_of_type(types.verification)? {
            let check = check?;
            if !reached.contains(&check.id)
                && matches!(text(&check, "status"), Some("passing" | "failing"))
            {
                unobserved.push(check.id);
            }
        }
        unobserved.sort();
    }

    // The earlier drift events this run answers: unresolved, about a status, about a check this run reached, and
    // not a divergence this run still shows. Asked to record or not (interface 17, rule 4). A run that reached no
    // check answers none, and the drift events are not read.
    let still_shown: BTreeSet<String> = findings
        .iter()
        .map(|f| run_event_id(&f.verification_id, &f.declared, &f.observed))
        .collect();
    let mut resolved_events = Vec::new();
    if !reached.is_empty() {
        for event in reads.records_of_type(types.drift_event)? {
            let event = event?;
            let resolved = event
                .properties
                .get("resolved")
                .and_then(graph::Value::as_bool)
                .unwrap_or(false);
            if text(&event, "drift_type") != Some(STATUS_MISMATCH)
                || resolved
                || still_shown.contains(&event.id)
            {
                continue;
            }
            let mut about_a_check_reached = false;
            for link in reads.links_out(&event.id, types.depends_on)? {
                if reached.contains(&link?.to) {
                    about_a_check_reached = true;
                }
            }
            if about_a_check_reached {
                resolved_events.push(event.id);
            }
        }
        resolved_events.sort();
    }

    let mut to_record = stamps;
    to_record.extend(
        resolved_events
            .iter()
            .map(|id| ToRecord::EventResolved { id: id.clone() }),
    );
    let mut recorded_events = Vec::new();
    if asked.record {
        for finding in &mut findings {
            let id = run_event_id(
                &finding.verification_id,
                &finding.declared,
                &finding.observed,
            );
            to_record.push(ToRecord::Event(EventToWrite {
                id: id.clone(),
                name: format!("{} status drift", finding.verification_id),
                summary: finding.message.clone(),
                drift_type: STATUS_MISMATCH,
                // Believed proven, actually broken.
                severity: if finding.declared == "passing" && finding.observed == "failed" {
                    "high"
                } else {
                    "medium"
                },
                detected_at: asked.at.clone(),
                depends_on: Some(DependsOn::Check(finding.verification_id.clone())),
            }));
            recorded_events.push(id.clone());
            finding.event_id = Some(id);
        }
    }

    let mut propagation_seeds: Vec<String> = findings
        .iter()
        .flat_map(|f| f.verifies.iter().cloned())
        .collect();
    propagation_seeds.sort();
    propagation_seeds.dedup();
    unknown_ids.sort();
    rejected.sort();
    let stamped: Vec<String> = if asked.record {
        reached.iter().cloned().collect()
    } else {
        Vec::new()
    };

    Ok(RunCompared {
        findings,
        agreements,
        unknown_ids,
        rejected,
        unobserved,
        resolved_events,
        recorded_events,
        propagation_seeds,
        stamped,
        unmapped_locations,
        to_record,
    })
}

#[cfg(test)]
mod tests;
