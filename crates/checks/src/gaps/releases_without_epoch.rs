//! A release on no point of the time axis: once epochs exist, a release that is deployed or past planned with no
//! AT_EPOCH link to an epoch.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_releases_without_epoch`), with its words and severity.

use super::common::{name_of, text};
use super::stands::{Stands, that_stands_of};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::not_there;
use crate::shared::{SharedResult, live_records};
use schema::names;

/// The releases-without-an-epoch check.
#[derive(Debug)]
pub(crate) struct ReleasesWithoutEpoch;

/// Whether a release is pinned to an epoch the design holds and no accepted decision withdrew.
pub(super) fn pinned(stands: Stands<'_>, id: &str) -> Result<bool, ChecksError> {
    for epoch in stands.near_ends(id, names::link::AT_EPOCH)?.stand {
        let held = stands.view().record(names::record::DESIGN_EPOCH, &epoch)?;
        if held.is_some() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether a release is deployed to an environment that no accepted decision withdrew.
pub(super) fn deployed(stands: Stands<'_>, id: &str) -> Result<bool, ChecksError> {
    let to = stands.near_ends(id, names::link::DEPLOYED_TO)?;
    Ok(!to.stand.is_empty())
}

impl Check for ReleasesWithoutEpoch {
    fn name(&self) -> &'static str {
        "releases_without_epoch"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::ReleaseWithoutEpoch]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        if live_records(view, views, names::record::DESIGN_EPOCH)?.is_empty() {
            return Ok(Ran::DidNotLook(not_there::NO_EPOCH));
        }
        let stands = Stands::of(view, Some(views));
        let mut found = Vec::new();
        for rel in live_records(view, views, names::record::RELEASE)? {
            if text(&rel.properties, "status") == Some("planned") && !deployed(stands, &rel.id)? {
                continue;
            }
            if pinned(stands, &rel.id)? {
                continue;
            }
            let name = name_of(&rel);
            found.push(Finding::new(
                FindingName::ReleaseWithoutEpoch,
                Scope::Project,
                0.6,
                format!("“{name}” is not pinned to any epoch"),
                format!(
                    "“{name}” has no AT_EPOCH edge, so it names no point on the time axis. Anything computing a \
                     window from it — a changelog between two releases, an as-of-epoch read — gets no lower bound \
                     and silently widens to the beginning of the design. Which epoch does it belong to, or was it \
                     cut before the epoch spine existed?"
                ),
                vec![rel.id.clone()],
                1,
                format!(
                    "Release '{}' has no AT_EPOCH edge to a DesignEpoch{}. Only AT_EPOCH was considered — a name that \
                     matches an epoch node, or any other edge between them, does not pin it.",
                    rel.id,
                    that_stands_of(&stands.near_ends(&rel.id, names::link::AT_EPOCH)?)
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
