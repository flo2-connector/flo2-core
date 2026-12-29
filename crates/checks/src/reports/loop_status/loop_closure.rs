//! Whether a real result has ever come back into the design: a check a run was compared against (its stamp
//! `last_reconciled_outcome`, a `status_mismatch` divergence naming it, or a computed check's kept record), and
//! whether any such run reported a failure. It states the fact and judges no check.
//!
//! A computed check's own result is what its run reported. So one that reads `failing`, or whose kept record says it
//! failed, is a failure that came back (flo2-core's own since 2026-12-29: reflow2 counts such a run as compared and never
//! as failed). A check somebody marked `failing`, with no run on record, is a claim, as in reflow2; where no run reported
//! a failure the sentence says how many such there are, so that one reply never says "none has ever reported a failure"
//! beside checks that read failing.
//!
//! Drawn from reflow2 0.105.0's `loop_closure.rs` (`LoopClosureState`, `LoopClosure`, `loop_closure`), with its
//! words. Every Verification and DriftEvent is read, a withdrawn one included, as reflow2's scan reads them: whether a run
//! ever came back is what happened, and a decision made since does not undo it. A withdrawn check claims no outcome now
//! (the owner's word of 2026-12-23).

use graph::{Properties, Reader, Value};
use schema::names;
use serde::Serialize;

use super::kept_record::{ByLocation, KeptRun, kept_run};
use crate::ChecksError;
use crate::gaps::common::out_of;
use crate::run::Until;
use views::Kept;

/// Where a design stands on feeding real results back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LoopClosureState {
    /// No check claims an outcome.
    NothingToClose,
    /// Checks claim outcomes and no real run was ever compared to any of them.
    NeverClosed,
    /// Real runs came back, and none reported a failure.
    ClosedWithoutAFailure,
    /// At least one real run reported a failure.
    AFailureCameBack,
}

/// The reading.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LoopClosure {
    /// Where it stands.
    pub state: LoopClosureState,
    /// The checks that are not superseded, a withdrawn one included: the whole that `compared_to_a_run` is of.
    pub checks: usize,
    /// Of those, how many claim `passing` or `failing` and stand.
    pub claiming_an_outcome: usize,
    /// How many a real run was compared against.
    pub compared_to_a_run: usize,
    /// How many had a failure come back from a run.
    pub failures_fed_back: usize,
    /// The most recent dated comparison.
    pub last_compared_at: Option<String>,
    /// One sentence a person can read.
    pub summary: String,
}

fn str_prop(p: &Properties, k: &str) -> Option<String> {
    p.get(k)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// The reading, asking before each check whether the call was stopped or its time used.
pub(crate) fn loop_closure(
    view: &dyn Reader,
    views: &dyn Kept,
    until: Until,
) -> Result<LoopClosure, ChecksError> {
    let mut mismatched = std::collections::BTreeSet::new();
    for ev in view.records_of_type(names::record::DRIFT_EVENT)? {
        let ev = ev?;
        if str_prop(&ev.properties, "drift_type").as_deref() != Some("status_mismatch") {
            continue;
        }
        for l in out_of(view, &ev.id, names::link::DEPENDS_ON)? {
            mismatched.insert(l.to);
        }
    }
    let mut by_location: Option<ByLocation> = None;
    let (mut checks, mut claiming, mut compared, mut failed, mut only_marked) = (0, 0, 0, 0, 0);
    let mut last: Option<String> = None;
    for v in view.records_of_type(names::record::VERIFICATION)? {
        if view.is_stopped() || until.is_past() {
            return Err(ChecksError::Stopped);
        }
        let v = v?;
        let status = str_prop(&v.properties, "status").unwrap_or_else(|| "planned".into());
        if status == "superseded" {
            continue;
        }
        checks += 1;
        let claims = status == "passing" || status == "failing";
        let stands = claims && !views.is_withdrawn(&v.id)?;
        if stands {
            claiming += 1;
        }
        let outcome = str_prop(&v.properties, "last_reconciled_outcome");
        let kept = if claims {
            kept_run(view, views, &v.id, &v.properties, &mut by_location)?
        } else {
            KeptRun::None
        };
        if outcome.is_some() || mismatched.contains(&v.id) || kept != KeptRun::None {
            compared += 1;
        }
        if outcome.as_deref() == Some("failed")
            || str_prop(&v.properties, "last_failed_run_at").is_some()
            || kept == KeptRun::Failed
            || (kept == KeptRun::Kept && status == "failing")
        {
            failed += 1;
        } else if stands && status == "failing" {
            only_marked += 1;
        }
        if let Some(at) = str_prop(&v.properties, "last_reconciled_at")
            && last.as_ref().is_none_or(|l| at > *l)
        {
            last = Some(at);
        }
    }
    let state = if failed > 0 {
        LoopClosureState::AFailureCameBack
    } else if compared > 0 {
        LoopClosureState::ClosedWithoutAFailure
    } else if claiming > 0 {
        LoopClosureState::NeverClosed
    } else {
        LoopClosureState::NothingToClose
    };
    let when = last
        .as_deref()
        .map(|d| format!(", most recently on {d}"))
        .unwrap_or_default();
    let summary = match state {
        LoopClosureState::NothingToClose => {
            "No check claims a result yet, so there is nothing a real run could have \
                                             confirmed or refuted."
                .to_string()
        }
        LoopClosureState::NeverClosed => format!(
            "{claiming} check(s) claim a result and no real run has ever been fed back \
             against any of them — every pass and fail this design holds is what \
             somebody recorded, never what a run was compared to."
        ),
        LoopClosureState::ClosedWithoutAFailure if only_marked > 0 => format!(
            "Real runs have been compared against {compared} of {checks} check(s){when}, \
             and none of those runs reported a failure; {only_marked} check(s) read failing \
             by what somebody recorded, with no failed run fed back."
        ),
        LoopClosureState::ClosedWithoutAFailure => format!(
            "Real runs have been compared against {compared} of {checks} check(s){when}, \
             and none has ever reported a failure."
        ),
        LoopClosureState::AFailureCameBack => format!(
            "Real runs have been compared against {compared} of {checks} check(s){when}; \
             {failed} check(s) have had a failure come back."
        ),
    };
    Ok(LoopClosure {
        state,
        checks,
        claiming_an_outcome: claiming,
        compared_to_a_run: compared,
        failures_fed_back: failed,
        last_compared_at: last,
        summary,
    })
}
