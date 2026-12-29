//! The handlers whose work is `reconcile`'s (detailed design 11; detailed design 14, section 3, "What the handler
//! does around each"): `reconcile_artifacts`, answering as reflow2 0.105.0's `crates/reflow2-mcp/src/tools/built.rs`
//! does, and `reconcile_verification` and `coverage_report`, answering as its `tools/assure.rs` does.
//!
//! A handler refuses what the module is not asked, makes "what the kinds say" from `kinds`, asks `reconcile` for
//! the comparison of the design as the batch found it, has `kinds` write each item of what is to be recorded through
//! the batch, and builds the reply. `reconcile` writes nothing, and no handler here writes a drift event, a mark or
//! a stamp straight through the batch (interface 17, rule 2).
//!
//! One difference from reflow2, decided on 2026-12-14 (interface 17, section 9; detailed design 14, choice E6):
//! with no observation sent, reflow2 on a server that holds the project's folder measures every registered file
//! itself. Nothing is measured here, so no observation is refused in reflow2's own words for a server that holds no
//! folder, and the module is not asked.

use std::marker::PhantomData;

use crate::below::Below;
use graph::CommitView;
use graph::GraphError;
use graph::Writer;
use schema::names;
use serde::Deserialize;
use serde_json::{Value, json};
use views::Results;

use crate::answer::Answer;
use crate::answer::budget::{DEFAULT_REPLY_BUDGET_CHARS, bound_reply_sampling};
use crate::on_kinds::{decode, refused};
use crate::served::GivenOf;
use kinds::artifact::checksums::{NOT_MEASURED, canonical_checksum, checksums_agree};
use kinds::artifact::drift;
use kinds::artifact::drift::DriftEvent;
use reconcile::{
    DependsOn, Failed, FilesAsked, ObservedFile, ObservedOutcome, ObservedPath, ObservedTestFile,
    RunAsked, ToRecord, Types, WhatTheKindsSay,
};
use views::ViewsError;

mod source;

/// The names of the types a comparison reads, from `schema`'s table: `reconcile` may use `graph` alone, so it is
/// handed them (detailed design 14, choice E13).
fn types() -> Types<'static> {
    Types {
        artifact: names::record::ARTIFACT,
        realizes: names::link::REALIZES,
        verification: names::record::VERIFICATION,
        drift_event: names::record::DRIFT_EVENT,
        verifies: names::link::VERIFIES,
        implements: names::link::IMPLEMENTS,
        depends_on: names::link::DEPENDS_ON,
        behind: &[
            names::link::REALIZES,
            names::link::SPECIFIES,
            names::link::DOCUMENTS,
            names::link::IMPLEMENTS,
        ],
    }
}

/// What the kinds say, made from `kinds`: "withdrawn" from the decision kind, as of the view the batch began from,
/// and the one form and the agreement of checksums from the artifact unit's two functions.
struct Says<'a, B> {
    views: &'a dyn Results,
    view: &'a dyn CommitView,
    below: PhantomData<B>,
}

impl<B: Below> WhatTheKindsSay for Says<'_, B> {
    fn withdrawn(&self, id: &str) -> Result<bool, Failed> {
        B::discontinued(self.views, self.view, id).map_err(|e| match e {
            ViewsError::Read(GraphError::Stopped)
            | ViewsError::NotBuilt {
                failure: GraphError::Stopped,
                ..
            } => Failed::Stopped,
            other => Failed::Kinds(other.to_string()),
        })
    }

    fn one_form(&self, checksum: &str) -> String {
        canonical_checksum(checksum)
    }

    fn agree(&self, a: &str, b: &str) -> bool {
        checksums_agree(a, b)
    }
}

/// What the caller saw of one registered file (reflow2's `ObservedArtifactReq`).
#[derive(Debug, Deserialize)]
struct Observed {
    artifact_id: String,
    present: bool,
    #[serde(default)]
    checksum: Option<String>,
    #[serde(default)]
    realizes: Option<Vec<String>>,
}

/// `reconcile_artifacts`' arguments (reflow2's `ReconcileArtifactsReq`). `budget_chars` is handed over beside them.
#[derive(Debug, Deserialize)]
struct ReconcileArtifacts {
    #[serde(default)]
    observed: Vec<Observed>,
    #[serde(default)]
    record_events: bool,
    #[serde(default)]
    exhaustive: bool,
    #[serde(default)]
    detected_at: Option<String>,
}

/// What reflow2 says under `measurement` when the observations were the caller's. It is all flo2-core ever says:
/// nothing is measured here.
const ASSERTED_NOTE: &str =
    "observations were supplied by the caller and used as given; nothing was measured";

/// What reflow2 says beside a reply it cut to size.
const CUT_HINT: &str = "`unchanged`, `measurement` and every count survive trimming; pass `observed` for the \
     artifacts you care about to read their findings in full, or raise `budget_chars`.";

/// Have `kinds` write each item of what a comparison says is to be recorded, through the batch, in order.
fn record<B: Below>(batch: &mut dyn Writer, items: &[ToRecord]) -> Result<(), kinds::Refused> {
    for item in items {
        match item {
            ToRecord::Event(event) => {
                B::record_drift_event(
                    batch,
                    &DriftEvent {
                        id: &event.id,
                        name: &event.name,
                        summary: &event.summary,
                        drift_type: event.drift_type,
                        severity: event.severity,
                        detected_at: event.detected_at.as_deref(),
                        depends_on: event.depends_on.as_ref().map(|about| match about {
                            DependsOn::File(id) => drift::DependsOn::File(id),
                            DependsOn::Check(id) => drift::DependsOn::Check(id),
                        }),
                    },
                )?;
            }
            ToRecord::FileConfirmed { artifact_id, at } => {
                B::mark_confirmed(batch, artifact_id, at)?;
            }
            ToRecord::CheckCompared {
                verification_id,
                outcome,
                at,
            } => {
                B::stamp_compared(batch, verification_id, outcome, at.as_deref())?;
            }
            ToRecord::EventResolved { id } => {
                B::mark_drift_resolved(batch, id)?;
            }
        }
    }
    Ok(())
}

/// `reconcile_artifacts`.
pub(crate) fn reconcile_artifacts<B: Below>(
    given: &GivenOf<'_, B>,
    batch: &mut B::Batch,
) -> Answer {
    if let Some(asked) = given.args.get(source::SOURCE).filter(|a| !a.is_null()) {
        return source::source::<B>(given, asked, batch);
    }
    let args: ReconcileArtifacts = match decode("reconcile_artifacts", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    // Refused before the module is asked, and before any read of the design.
    if args.observed.is_empty() {
        return Answer::Refusal(format!("nothing to reconcile: {NOT_MEASURED}"));
    }
    let observed: Vec<ObservedFile> = args
        .observed
        .into_iter()
        .map(|o| ObservedFile {
            artifact_id: o.artifact_id,
            present: o.present,
            checksum: o.checksum,
            realizes: o.realizes,
        })
        .collect();
    let carried = args.record_events && args.exhaustive;
    let asked = FilesAsked {
        record: args.record_events,
        complete: args.exhaustive,
        at: args.detected_at,
    };
    // The comparison reads through the batch, which holds no write yet: it reads the commit the batch began from,
    // and its reads are counted and stopped as the batch's are.
    let compared = {
        let says = Says {
            views: given.views,
            view: B::before(batch),
            below: PhantomData::<B>,
        };
        match B::compare_files(batch, &says, &types(), &observed, &asked) {
            Ok(compared) => compared,
            Err(e) => return Answer::Failure(e.to_string()),
        }
    };
    if let Err(r) = record::<B>(batch, &compared.to_record) {
        return refused(r);
    }
    // A complete, recording sweep is marked, an empty one included, for the loop's reading (interface 10, section
    // 11, "`loop_status`: the reply field `carriers_overdue`"). A look writes nothing of the design and a partial
    // sweep covers only what it was handed, so neither is; nor is a refused run, whose batch is discarded.
    if carried {
        B::mark_ran(batch, crate::carriers::FILES_RECONCILED);
    }
    let mut out = match serde_json::to_value(&compared) {
        Ok(Value::Object(map)) => map,
        Ok(_) | Err(_) => {
            return Answer::Failure("reconcile_artifacts: its reply did not serialise".into());
        }
    };
    out.insert(
        "measurement".into(),
        json!({ "basis": "asserted", "note": ASSERTED_NOTE }),
    );
    let budget = given.budget_chars.map_or(DEFAULT_REPLY_BUDGET_CHARS, |b| {
        usize::try_from(b).unwrap_or(usize::MAX)
    });
    Answer::data(bound_reply_sampling(Value::Object(out), budget, CUT_HINT))
}

/// What a run reported for one check (reflow2's `ObservedVerificationReq`).
#[derive(Debug, Deserialize)]
struct Outcome {
    verification_id: String,
    outcome: String,
}

/// What a run reported for one test file (reflow2's `ObservedFileReq`).
#[derive(Debug, Deserialize)]
struct FileOutcome {
    location: String,
    outcome: String,
}

/// `reconcile_verification`'s arguments (reflow2's `ReconcileVerificationReq`).
#[derive(Debug, Deserialize)]
struct ReconcileVerification {
    #[serde(default)]
    observed: Vec<Outcome>,
    #[serde(default)]
    observed_by_file: Vec<FileOutcome>,
    #[serde(default)]
    record_events: bool,
    #[serde(default)]
    exhaustive: bool,
    #[serde(default)]
    detected_at: Option<String>,
}

/// `reconcile_verification`. A run of nothing is answered, as reflow2 answers it: nothing is refused here. The
/// reply is not cut to size (detailed design 14, choice E12).
pub(crate) fn reconcile_verification<B: Below>(
    given: &GivenOf<'_, B>,
    batch: &mut B::Batch,
) -> Answer {
    let args: ReconcileVerification = match decode("reconcile_verification", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    let by_id: Vec<ObservedOutcome> = args
        .observed
        .into_iter()
        .map(|o| ObservedOutcome {
            verification_id: o.verification_id,
            outcome: o.outcome,
        })
        .collect();
    let by_file: Vec<ObservedTestFile> = args
        .observed_by_file
        .into_iter()
        .map(|f| ObservedTestFile {
            location: f.location,
            outcome: f.outcome,
        })
        .collect();
    let carried = args.record_events && args.exhaustive;
    let asked = RunAsked {
        record: args.record_events,
        complete: args.exhaustive,
        at: args.detected_at,
    };
    // Read through the batch, which holds no write yet, as `reconcile_artifacts` reads.
    let compared = match B::compare_run(batch, &types(), &by_id, &by_file, &asked) {
        Ok(compared) => compared,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    if let Err(r) = record::<B>(batch, &compared.to_record) {
        return refused(r);
    }
    // A complete, recording run is marked, a run of nothing included, as `reconcile_artifacts`' is.
    if carried {
        B::mark_ran(batch, crate::carriers::CHECKS_RECONCILED);
    }
    match serde_json::to_value(&compared) {
        Ok(reply @ Value::Object(_)) => Answer::data(reply),
        Ok(_) | Err(_) => {
            Answer::Failure("reconcile_verification: its reply did not serialise".into())
        }
    }
}

/// One path a sweep saw (reflow2's `ObservedPathReq`).
#[derive(Debug, Deserialize)]
struct SweptPath {
    path: String,
    #[serde(default)]
    mass: u64,
}

/// `coverage_report`'s arguments (reflow2's `CoverageReportReq`).
#[derive(Debug, Deserialize)]
struct CoverageReport {
    observed: Vec<SweptPath>,
    #[serde(default)]
    exclusions: Vec<String>,
    #[serde(default)]
    swept_at: Option<String>,
}

/// `coverage_report`. It reads and writes nothing: the sweep is the caller's and is not kept. An empty sweep is
/// answered, as reflow2 answers it, and the reply is not cut to size (detailed design 14, choice E12).
pub(crate) fn coverage_report<B: Below>(given: &GivenOf<'_, B>, view: &B::View) -> Answer {
    let args: CoverageReport = match decode("coverage_report", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    let observed: Vec<ObservedPath> = args
        .observed
        .into_iter()
        .map(|o| ObservedPath {
            path: o.path,
            mass: o.mass,
        })
        .collect();
    let compared = match B::compare_paths(
        view,
        &types(),
        &observed,
        &args.exclusions,
        args.swept_at.as_deref(),
    ) {
        Ok(compared) => compared,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    match serde_json::to_value(&compared) {
        Ok(reply @ Value::Object(_)) => Answer::data(reply),
        Ok(_) | Err(_) => Answer::Failure("coverage_report: its reply did not serialise".into()),
    }
}
