//! A release on no point of the time axis: once epochs exist, a release that is deployed or past planned with no
//! AT_EPOCH link to an epoch.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_releases_without_epoch`), with its words and severity.

use super::common::{name_of, out_of, text};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use graph::Reader;
use schema::names;

/// The releases-without-an-epoch check.
#[derive(Debug)]
pub(crate) struct ReleasesWithoutEpoch;

/// Whether a release is pinned to an epoch the design holds.
pub(super) fn pinned(view: &graph::View, id: &str) -> Result<bool, ChecksError> {
    for l in out_of(view, id, names::link::AT_EPOCH)? {
        if view.record(names::record::DESIGN_EPOCH, &l.to)?.is_some() {
            return Ok(true);
        }
    }
    Ok(false)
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
            return Ok(Ran::Findings(Vec::new()));
        }
        let mut found = Vec::new();
        for rel in live_records(view, views, names::record::RELEASE)? {
            let deployed = !out_of(view, &rel.id, names::link::DEPLOYED_TO)?.is_empty();
            if !deployed && text(&rel.properties, "status") == Some("planned") {
                continue;
            }
            if pinned(view, &rel.id)? {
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
                    "Release '{}' has no AT_EPOCH edge to a DesignEpoch. Only AT_EPOCH was considered — a name that \
                     matches an epoch node, or any other edge between them, does not pin it.",
                    rel.id
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
