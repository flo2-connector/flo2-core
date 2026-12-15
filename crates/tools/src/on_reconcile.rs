//! The handlers whose work is `reconcile`'s (detailed design 11; detailed design 14, section 3, "What the handler
//! does around each"): `reconcile_artifacts`, answering as reflow2 0.105.0's `crates/reflow2-mcp/src/tools/built.rs`
//! does. `reconcile_verification` and `coverage_report` arrive in steps 13 and 14.
//!
//! A handler refuses what the module is not asked, makes "what the kinds say" from `kinds`, asks `reconcile` for
//! the comparison of the design as the batch found it, has `kinds` write each item of what is to be recorded through
//! the batch, and builds the reply. `reconcile` writes nothing, and no handler here writes a drift event or a mark
//! straight through the batch (interface 17, rule 2).
//!
//! One difference from reflow2, decided on 2026-12-14 (interface 17, section 9; detailed design 14, choice E6):
//! with no observation sent, reflow2 on a server that holds the project's folder measures every registered file
//! itself. Nothing is measured here, so no observation is refused in reflow2's own words for a server that holds no
//! folder, and the module is not asked.

use graph::GraphError;
use schema::names;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::answer::Answer;
use crate::answer::budget::{DEFAULT_REPLY_BUDGET_CHARS, bound_reply_sampling};
use crate::on_kinds::{decode, refused};
use crate::served::Given;
use kinds::artifact::checksums::{NOT_MEASURED, canonical_checksum, checksums_agree};
use kinds::artifact::drift::{DriftEvent, mark_confirmed, record_drift_event};
use reconcile::{
    Failed, FilesAsked, ObservedFile, ToRecord, Types, WhatTheKindsSay, compare_files,
};
use views::ViewsError;

/// The names of the types a comparison reads, from `schema`'s table: `reconcile` may use `graph` alone, so it is
/// handed them (detailed design 14, choice E13).
fn types() -> Types<'static> {
    Types {
        artifact: names::record::ARTIFACT,
        realizes: names::link::REALIZES,
    }
}

/// What the kinds say, made from `kinds`: "withdrawn" from the decision kind, as of the view the batch began from,
/// and the one form and the agreement of checksums from the artifact unit's two functions.
struct Says<'a> {
    views: &'a views::Views,
    view: &'a graph::View,
}

impl WhatTheKindsSay for Says<'_> {
    fn withdrawn(&self, id: &str) -> Result<bool, Failed> {
        kinds::decision::discontinued(self.views, self.view, id).map_err(|e| match e {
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
fn record(batch: &mut graph::Batch, items: &[ToRecord]) -> Result<(), kinds::Refused> {
    for item in items {
        match item {
            ToRecord::Event(event) => {
                record_drift_event(
                    batch,
                    &DriftEvent {
                        id: &event.id,
                        name: &event.name,
                        summary: &event.summary,
                        drift_type: event.drift_type,
                        severity: event.severity,
                        detected_at: event.detected_at.as_deref(),
                        depends_on: event.depends_on.as_deref(),
                    },
                )?;
            }
            ToRecord::FileConfirmed { artifact_id, at } => {
                mark_confirmed(batch, artifact_id, at)?;
            }
        }
    }
    Ok(())
}

/// `reconcile_artifacts`.
pub fn reconcile_artifacts(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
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
            view: batch.view_before_writes(),
        };
        match compare_files(&*batch, &says, &types(), &observed, &asked) {
            Ok(compared) => compared,
            Err(e) => return Answer::Failure(e.to_string()),
        }
    };
    if let Err(r) = record(batch, &compared.to_record) {
        return refused(r);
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
