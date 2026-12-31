//! What the checks of a design show, against what it says of itself (interface 10, section 11, "What a failed run takes back";
//! detailed design 7): what is no longer shown to work since a check failed, and which functions are shown by a check that can
//! be run again and which only by the word of one that cannot.
//!
//! A status is a claim and a run is what was seen. So where the two differ the run counts, in every report, and the status stays
//! as somebody wrote it: this says which check it was, when, and what is not shown since.
//!
//! flo2-core's own (the owner's word, 2026-12-31), on a need of the systems-engineering template's: a thing is verified only on a
//! run that passed.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Reader, Record};
use kinds::verification::reconciled::failed_when_it_last_ran;
use schema::names::{link, record};
use serde::Serialize;
use views::Kept;

use super::loop_status::kept_record::{ByLocation, KeptRun, kept_run};
use crate::check::ChecksError;
use crate::gaps::common::{name_of, record_by_id, text};
use crate::gaps::stands::Stands;
use crate::run::Until;
use crate::shared::live_records;

/// A check that failed, and what nothing else shows to work.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NoLongerShown {
    pub check: String,
    pub name: String,
    /// When the run failed, where the run or the check says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed_on: Option<String>,
    pub no_longer_shown: Vec<Unshown>,
}

/// One record that says it works and that no check shows to.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Unshown {
    pub node_id: String,
    pub node_type: String,
    pub name: String,
}

/// The functions a passing check covers, by what that check is.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ShownOrClaimed {
    /// How many a passing check covers.
    pub checked: usize,
    /// How many of them a check covers that can be run again.
    pub shown: usize,
    /// The others, in order of id.
    pub claimed: Vec<Claimed>,
}

/// One function whose passing check cannot be run again from what the design holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Claimed {
    pub function: String,
    pub name: String,
    /// The first check that says it passes.
    pub check: String,
}

/// Each check that failed when it last ran, in order of id, with what it covers and no other check shows. A check that says it
/// passes takes back everything it covers; one that says it fails takes back what still says `verified`, since the rest claims
/// nothing.
pub fn no_longer_shown(
    view: &dyn Reader,
    kept: &dyn Kept,
    until: Until,
) -> Result<Vec<NoLongerShown>, ChecksError> {
    let stands = Stands::of(view, Some(kept));
    let mut found = Vec::new();
    for check in live_records(view, kept, record::VERIFICATION)? {
        if until.is_past() {
            return Err(ChecksError::Stopped);
        }
        let says_passing = match text(&check.properties, "status") {
            Some("passing") if failed_when_it_last_ran(&check.properties) => true,
            Some("failing") => false,
            _ => continue,
        };
        let mut unshown = BTreeSet::new();
        for id in covered(stands, &check.id)? {
            let Some(one) = record_by_id(view, &id)? else {
                continue;
            };
            if (says_passing || text(&one.properties, "status") == Some("verified"))
                && !is_shown(stands, &one)?
            {
                unshown.insert(Unshown {
                    name: name_of(&one),
                    node_type: one.record_type,
                    node_id: id,
                });
            }
        }
        if !unshown.is_empty() {
            found.push(NoLongerShown {
                name: name_of(&check),
                failed_on: failed_on(&check, says_passing),
                check: check.id,
                no_longer_shown: unshown.into_iter().collect(),
            });
        }
    }
    found.sort_by(|a, b| a.check.cmp(&b.check));
    Ok(found)
}

/// How many functions a passing check covers, and which of them only by the word of a check that cannot be run again.
pub fn shown_or_claimed(
    view: &dyn Reader,
    kept: &dyn Kept,
    until: Until,
) -> Result<ShownOrClaimed, ChecksError> {
    let stands = Stands::of(view, Some(kept));
    let mut runs_again: BTreeMap<String, bool> = BTreeMap::new();
    let mut by_location = None;
    let mut found = ShownOrClaimed::default();
    for function in live_records(view, kept, record::CAPABILITY)? {
        if until.is_past() {
            return Err(ChecksError::Stopped);
        }
        if !stands.is_checked_somewhere(&function.id)? {
            continue;
        }
        found.checked += 1;
        let mut checks = stands.passing_checks(&function.id, &mut Vec::new())?;
        for part in stands.near_ends(&function.id, link::ALLOCATED_TO)?.stand {
            checks.extend(stands.passing_checks(&part, &mut Vec::new())?);
        }
        let mut shown = false;
        for check in &checks {
            let again = match runs_again.get(&check.id) {
                Some(again) => *again,
                None => {
                    let again = can_be_run_again(stands, kept, check, &mut by_location)?;
                    runs_again.insert(check.id.clone(), again);
                    again
                }
            };
            if again {
                shown = true;
                break;
            }
        }
        match (shown, checks.into_iter().next()) {
            (false, Some(check)) => found.claimed.push(Claimed {
                name: name_of(&function),
                function: function.id,
                check: check.id,
            }),
            _ => found.shown += 1,
        }
    }
    found.claimed.sort_by(|a, b| a.function.cmp(&b.function));
    Ok(found)
}

/// Whether a check can be run again: a file that stands is it (IMPLEMENTS), a run of it was fed back, or it was computed and its
/// record is kept.
fn can_be_run_again(
    stands: Stands<'_>,
    kept: &dyn Kept,
    check: &Record,
    by_location: &mut Option<ByLocation>,
) -> Result<bool, ChecksError> {
    Ok(!stands
        .far_ends(&check.id, link::IMPLEMENTS)?
        .stand
        .is_empty()
        || text(&check.properties, "last_reconciled_outcome") == Some("passed")
        || kept_run(
            stands.view(),
            kept,
            &check.id,
            &check.properties,
            by_location,
        )? != KeptRun::None)
}

/// What a check covers: what it verifies, and the functions given to a part it verifies.
fn covered(stands: Stands<'_>, check: &str) -> Result<BTreeSet<String>, ChecksError> {
    let mut ids = BTreeSet::new();
    for id in stands.near_ends(check, link::VERIFIES)?.stand {
        ids.extend(stands.far_ends(&id, link::ALLOCATED_TO)?.stand);
        ids.insert(id);
    }
    Ok(ids)
}

/// Whether another check shows it; and a planned function that shows nothing never did.
fn is_shown(stands: Stands<'_>, one: &Record) -> Result<bool, ChecksError> {
    if one.record_type != record::CAPABILITY {
        return stands.is_checked(&one.id);
    }
    Ok(stands.is_checked_somewhere(&one.id)? || stands.says_planned_and_shows_nothing(&one.id)?)
}

fn failed_on(check: &Record, says_passing: bool) -> Option<String> {
    let day = |field| text(&check.properties, field).filter(|day| !day.trim().is_empty());
    let own = (!says_passing).then(|| day("last_run_at")).flatten();
    own.or_else(|| day("last_failed_run_at"))
        .map(str::to_string)
}
