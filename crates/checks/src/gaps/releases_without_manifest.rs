//! A deployed release that records shipping nothing: once some release records what it includes, one pinned to an
//! epoch and deployed with no INCLUDES link.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_releases_without_manifest`), with its words and severity, except
//! one name: reflow2's says `release_report` answers with an empty manifest, and flo2-core does not keep
//! `release_report` (the owner's word of 2026-12-12; interface 10, rule 7 and section 8).

use super::common::name_of;
use super::releases_without_epoch::{deployed, pinned};
use super::stands::Stands;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::not_there;
use crate::shared::{SharedResult, live_records};
use schema::names;

/// Whether the release records shipping anything: the first link says it, and a release can ship hundreds.
fn ships_something(view: &dyn graph::Reader, release: &str) -> Result<bool, ChecksError> {
    let first = view
        .links_out(release, Some(names::link::INCLUDES))?
        .next()
        .transpose()?;
    Ok(first.is_some())
}

/// The releases-without-a-manifest check.
#[derive(Debug)]
pub(crate) struct ReleasesWithoutManifest;

impl Check for ReleasesWithoutManifest {
    fn name(&self) -> &'static str {
        "releases_without_manifest"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::ReleaseWithoutManifest]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let releases = live_records(view, views, names::record::RELEASE)?;
        if releases.is_empty() {
            return Ok(Ran::found_none());
        }
        let mut with_manifest = 0usize;
        for rel in &releases {
            if ships_something(view, &rel.id)? {
                with_manifest += 1;
            }
        }
        if with_manifest == 0 {
            return Ok(Ran::DidNotLook(not_there::NO_MANIFEST));
        }
        let stands = Stands::of(view, Some(views));
        let mut found = Vec::new();
        for rel in &releases {
            if ships_something(view, &rel.id)? || !pinned(stands, &rel.id)? {
                continue;
            }
            if !deployed(stands, &rel.id)? {
                continue;
            }
            let name = name_of(rel);
            found.push(Finding::new(
                FindingName::ReleaseWithoutManifest,
                Scope::Project,
                0.85,
                format!("“{name}” is deployed and records shipping nothing"),
                format!(
                    "“{name}” is pinned to an epoch and deployed, and no INCLUDES edge says what it shipped. The \
                     as-released view is read off those edges, so “does what we released match what we \
                     designed?” silently answers “nothing was released”. Did the manifest never get written — \
                     release_includes_all defaults to a DRY RUN and reports what it WOULD add — or did this release \
                     genuinely ship no new content?"
                ),
                vec![rel.id.clone()],
                1,
                format!(
                    "Release '{}' has an AT_EPOCH edge and at least one DEPLOYED_TO edge, and zero INCLUDES edges. \
                     Only INCLUDES was counted; its `status` property was not consulted, deliberately — rel:v0380 \
                     was tagged, published and deployed while its status still read 'planned'. {} of {} release(s) \
                     in this design record a manifest.",
                    rel.id,
                    with_manifest,
                    releases.len()
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
