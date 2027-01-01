//! A built part that ships in nothing: once a release records what it includes, a component that a file realizes,
//! directly or through a capability allocated to it, and that no release includes, nor anything that realizes it.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_unreleased_components`), with its words and severity.

use schema::names;
use std::collections::BTreeSet;

use super::common::{name_of, out_of};
use super::stands::Stands;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::not_there;
use crate::shared::{SharedResult, live_records};

/// The unreleased-components check.
#[derive(Debug)]
pub(crate) struct UnreleasedComponents;

impl Check for UnreleasedComponents {
    fn name(&self) -> &'static str {
        "unreleased_components"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::UnreleasedComponent]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let releases = live_records(view, views, names::record::RELEASE)?;
        if releases.is_empty() {
            return Ok(Ran::DidNotLook(not_there::NO_RELEASE));
        }
        let mut shipped: BTreeSet<String> = BTreeSet::new();
        for rel in &releases {
            for l in out_of(view, &rel.id, names::link::INCLUDES)? {
                shipped.insert(l.to);
            }
        }
        if shipped.is_empty() {
            return Ok(Ran::CannotKnow(not_there::NO_MANIFEST));
        }
        let mut frontier: Vec<String> = shipped.iter().cloned().collect();
        while let Some(id) = frontier.pop() {
            for l in out_of(view, &id, names::link::CONTAINS)? {
                if shipped.insert(l.to.clone()) {
                    frontier.push(l.to);
                }
            }
        }
        let stands = Stands::of(view, Some(views));
        let mut found = Vec::new();
        for cmp in live_records(view, views, names::record::COMPONENT)? {
            if shipped.contains(&cmp.id) {
                continue;
            }
            // A withdrawn file builds nothing, and neither does one of a withdrawn function (the owner's word of
            // 2026-12-23).
            let mut built_by = stands.far_ends(&cmp.id, names::link::REALIZES)?.stand;
            for function in stands.far_ends(&cmp.id, names::link::ALLOCATED_TO)?.stand {
                built_by.extend(stands.far_ends(&function, names::link::REALIZES)?.stand);
            }
            if built_by.is_empty() || built_by.iter().any(|a| shipped.contains(a)) {
                continue;
            }
            let name = name_of(&cmp);
            found.push(Finding::new(
                FindingName::UnreleasedComponent,
                Scope::Component,
                0.5,
                format!("“{name}” is built but ships in nothing"),
                format!(
                    "“{name}” is built, and no release includes it or anything that realizes it — is it part of a future release, or dead weight?"
                ),
                vec![cmp.id.clone()],
                2,
                format!(
                    "Component '{}' has realizing artifacts; {} release(s) exist and model their contents, and none includes it.",
                    cmp.id,
                    releases.len()
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
