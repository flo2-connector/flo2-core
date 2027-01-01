//! A run of checks (detailed design 7, section 3): each check in order, one after another, on the caller's thread;
//! before each, whether the call was stopped or its time used. A check that stops or fails is named in what was not
//! computed and the rest go on (interface 6, rule 3); a storage failure fails the run. After the gap checks,
//! reflow2's post-pass that joins findings with a shared cause, and its order.
//!
//! Then the findings acknowledged set apart (rule 5): a finding is open until an accepted decision
//! `decision:ack:<hex>` exists for it.
//!
//! A whole run that finished is kept with the view it was worked out on (interface 6, section 8, decided by the
//! owner on 2026-12-02): `detect_gaps`, `loop_status`, `graph_report`, `open_questions` and the rest asked of one
//! commit work the checks out once between them, as reflow2's memo did between writes. `views` holds it and drops
//! it at the next commit. A run that was stopped, ran out of time or had a check fail is not kept: the next ask
//! runs again.
//!
//! Drawn from reflow2 0.105.0's `detect.rs`: `all_gaps` (the order, the post-pass and the sort), `detect_gaps` and
//! `gap_acknowledgement`. reflow2 asks its clock at a check point before each detecting function and fails the
//! whole call when the time is used; here the time is asked the same way, and only the checks not yet run are lost.

use schema::names;
use std::sync::Arc;
use std::time::Instant;

use graph::Reader;
use views::{Count, Kept};

use crate::check::{Check, ChecksError, Ran, Reading};
use crate::far;
use crate::finding::{self, Finding, acknowledgement_id};
use crate::gaps::stands::Stands;
use crate::looked::WhetherLooked;
use crate::not_computed::NotComputed;
use crate::shared::Shared;

/// When the call's time is used, counted from when it arrived (interface 6, rule 10); none for no limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Until(pub Option<Instant>);

impl Until {
    /// No limit.
    pub fn none() -> Self {
        Self(None)
    }

    /// Whether the time is used.
    pub fn is_past(&self) -> bool {
        self.0.is_some_and(|at| Instant::now() >= at)
    }
}

/// What a run of checks found, and what it did not compute.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Found {
    /// Every finding, acknowledged or not, in reflow2's order.
    pub findings: Vec<Finding>,
    /// The checks that did not run, or did not finish.
    pub not_computed: Vec<NotComputed>,
    /// Of each check asked, whether it looked.
    pub looked: WhetherLooked,
}

/// The name the finding set of every gap check is kept under with its view.
const KEPT: &str = "checks: the findings of every gap check";

/// Run `checks` in order on `view`, sharing one run's results. Asked for every gap check, the finding set kept with
/// the view is answered when there is one, and a run that finished is kept.
pub fn run_checks(
    view: &dyn Reader,
    views: &dyn Kept,
    checks: &[&dyn Check],
    until: Until,
    call: &str,
) -> Result<Found, ChecksError> {
    let every_check = std::ptr::eq(checks, crate::gaps::ALL);
    if every_check && let Some(kept) = far::kept::<Found>(view, views, KEPT) {
        return Ok(Found::clone(&kept));
    }
    if every_check {
        view.hold_links();
    }
    let found = run_now(view, views, checks, until, call)?;
    if every_check && found.not_computed.is_empty() {
        far::keep(view, views, KEPT, Arc::new(found.clone()));
    }
    Ok(found)
}

fn run_now(
    view: &dyn Reader,
    views: &dyn Kept,
    checks: &[&dyn Check],
    until: Until,
    call: &str,
) -> Result<Found, ChecksError> {
    let shared = Shared::new();
    let reading = Reading {
        view,
        views,
        shared: &shared,
    };
    let mut found = Found::default();
    found.looked.checks = checks.len();
    for check in checks {
        let why_stopped = || {
            if view.is_stopped() {
                "caller_gone"
            } else {
                "budget"
            }
        };
        if view.is_stopped() || until.is_past() {
            found
                .not_computed
                .push(entry(*check, call, why_stopped(), false));
            continue;
        }
        if !applies(*check, views)? {
            let because = format!("no {}", check.applies_when().join(" and no "));
            found.looked.did_not_look(check.name(), &because);
            continue;
        }
        match check.run(&reading) {
            Ok(Ran::Findings(f)) => {
                found.looked.looked += 1;
                found.findings.extend(f);
            }
            Ok(Ran::DidNotLook(because)) => found.looked.did_not_look(check.name(), because),
            Ok(Ran::CannotKnow(because)) => found.looked.cannot_know(check.name(), because),
            Err(ChecksError::Stopped) => {
                found
                    .not_computed
                    .push(entry(*check, call, why_stopped(), true))
            }
            Err(ChecksError::Failed { why, .. }) => {
                let mut e = entry(*check, call, "failed", true);
                e.what = format!("{} ({why})", e.what);
                found.not_computed.push(e);
            }
            Err(e @ ChecksError::Storage(_)) => return Err(e),
        }
    }
    finding::group_shared_causes(&mut found.findings);
    finding::sort(&mut found.findings);
    Ok(found)
}

fn applies(check: &dyn Check, views: &dyn Kept) -> Result<bool, ChecksError> {
    let types = check.applies_when();
    if types.is_empty() {
        return Ok(true);
    }
    for t in types {
        if views.count(Count::Records(t))? > 0 {
            return Ok(true);
        }
    }
    Ok(false)
}

fn entry(check: &dyn Check, call: &str, why: &str, started: bool) -> NotComputed {
    NotComputed {
        section: "gaps".to_string(),
        what: format!("the {} check", check.name()),
        fields: check
            .raises()
            .iter()
            .map(|n| n.as_str().to_string())
            .collect(),
        call: call.to_string(),
        why: why.to_string(),
        started,
        stopped_at: format!("gaps:{}", check.name()),
    }
}

/// An accepted acknowledgement of a finding: the decision that records it, and its reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Acknowledgement {
    /// `decision:ack:<hex>`.
    pub decision_id: String,
    /// Why it was accepted; reflow2's words when none was recorded.
    pub reason: String,
}

/// The accepted acknowledgement of the finding `id`, if one exists (reflow2's `gap_acknowledgement`) and no accepted
/// decision has withdrawn it (the owner's word of 2026-12-23).
pub fn acknowledgement(
    view: &dyn Reader,
    id: &str,
) -> Result<Option<Acknowledgement>, ChecksError> {
    Ok(acknowledgement_and_items_read(view, id)?.0)
}

/// The accepted acknowledgement of the finding `id`, if one stands, and how many stored items were read to say so,
/// for a reading that counts them: none where the design holds no record under the acknowledging id, one where it
/// does, accepted or not, and two more, a link and the decision it leaves, where that decision withdrew it.
pub(crate) fn acknowledgement_and_items_read(
    view: &dyn Reader,
    id: &str,
) -> Result<(Option<Acknowledgement>, usize), ChecksError> {
    Ok(match accepted_acknowledgement(view, id)? {
        Held::Nothing => (None, 0),
        Held::NotAccepted => (None, 1),
        Held::Accepted(a) if Stands::of(view, None).is_withdrawn(&a.decision_id)? => (None, 3),
        Held::Accepted(acknowledgement) => (Some(acknowledgement), 1),
    })
}

/// What the design holds under the id that acknowledges a finding.
enum Held {
    Nothing,
    NotAccepted,
    Accepted(Acknowledgement),
}

fn accepted_acknowledgement(view: &dyn Reader, id: &str) -> Result<Held, ChecksError> {
    let decision_id = acknowledgement_id(id);
    let Some(decision) = view.record(names::record::DECISION, &decision_id)? else {
        return Ok(Held::Nothing);
    };
    if decision.properties.get("status").and_then(|v| v.as_str()) != Some("accepted") {
        return Ok(Held::NotAccepted);
    }
    let reason = decision
        .properties
        .get("rationale")
        .and_then(|v| v.as_str())
        .unwrap_or("(no reason recorded)")
        .to_string();
    Ok(Held::Accepted(Acknowledgement {
        decision_id,
        reason,
    }))
}

/// The findings of a run, the acknowledged set apart from the open.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SetApart {
    /// No accepted acknowledgement exists for them.
    pub open: Vec<Finding>,
    /// Acknowledged, each with its acknowledgement.
    pub acknowledged: Vec<(Finding, Acknowledgement)>,
}

/// Set the acknowledged findings apart from the open ones, keeping the order of each.
pub fn set_acknowledged_apart(
    view: &dyn Reader,
    findings: Vec<Finding>,
) -> Result<SetApart, ChecksError> {
    let mut apart = SetApart::default();
    for f in findings {
        match acknowledgement(view, &f.id)? {
            Some(a) => apart.acknowledged.push((f, a)),
            None => apart.open.push(f),
        }
    }
    Ok(apart)
}
