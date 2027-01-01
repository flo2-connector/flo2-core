//! The reports of `checks`, as the report tools' handlers ask for them (interface 6, section 3). Build 5 brings the
//! twelve tools over in parts; until `detect_gaps` is served, the findings are reached through [`findings`], which
//! the comparison with reflow2 0.105.0 (`examples/findings.rs`, `tests/reflow2_findings.rs`) reads.

pub mod closure;
pub mod doubt;
mod far;
pub mod gaps;
pub mod graph_report;
pub mod loop_status;
pub(crate) mod page;
pub mod propagate;
pub(crate) mod reasoning_report;
pub mod repair;
pub mod unclaimed;
pub mod what_next;

use crate::below::Below;
use checks::{Finding, Found, NotComputed, Until};
use graph::CommitView;
use views::Results;

/// What the gap checks brought over so far find on `view`: the open findings in reflow2's order, the acknowledged
/// ones set apart, and what was not computed.
#[derive(Debug, Clone, PartialEq)]
pub struct Findings {
    /// Open: no accepted acknowledgement exists for them.
    pub open: Vec<Finding>,
    /// Acknowledged, with the decision that records it.
    pub acknowledged: Vec<(Finding, String)>,
    /// The checks that did not run or finish.
    pub not_computed: Vec<NotComputed>,
    /// Of each check, whether it looked.
    pub looked: checks::WhetherLooked,
}

/// Run the gap checks on `view`, with no time limit.
pub fn findings<B: Below>(
    view: &dyn CommitView,
    views: &dyn Results,
) -> Result<Findings, checks::ChecksError> {
    let Found {
        findings,
        not_computed,
        looked,
    } = B::run_checks(
        view,
        &*views.kept_of(view),
        checks::gaps::ALL,
        Until::none(),
        "detect_gaps",
    )?;
    let apart = B::set_acknowledged_apart(view, findings)?;
    Ok(Findings {
        open: apart.open,
        acknowledged: apart
            .acknowledged
            .into_iter()
            .map(|(f, a)| (f, a.decision_id))
            .collect(),
        not_computed,
        looked,
    })
}

/// The names the gap checks brought over so far can raise: what a comparison with reflow2 0.105.0 reads its replies
/// for, until all 48 are here.
pub fn names_raised() -> Vec<checks::FindingName> {
    let mut names: Vec<checks::FindingName> = checks::gaps::ALL
        .iter()
        .flat_map(|c| c.raises().iter().copied())
        .collect();
    names.sort();
    names.dedup();
    names
}
