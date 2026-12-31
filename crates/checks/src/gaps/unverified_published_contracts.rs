//! Published contracts nothing shows hold: an interface designated published with no passing check on it, and,
//! when boundaries are recorded and none is published, one question whether that is deliberate.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_unverified_published_contracts`), with its severities and most
//! of its words. reflow2's say to mark a boundary with `set_interface_designation`; flo2-core does not keep it, so
//! the designation is set with `create_node` (interface 10, rule 7 and section 8).

use super::common::{into, name_of, text};
use super::stands::{Stands, that_stands};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use schema::names;

/// The unverified-published-contracts check.
#[derive(Debug)]
pub(crate) struct UnverifiedPublishedContracts;

impl Check for UnverifiedPublishedContracts {
    fn name(&self) -> &'static str {
        "unverified_published_contracts"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[
            FindingName::NoPublishedBoundary,
            FindingName::UnverifiedPublishedContract,
        ]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let interfaces = live_records(view, views, names::record::INTERFACE)?;
        if interfaces.is_empty() {
            return Ok(Ran::Findings(Vec::new()));
        }
        let published: Vec<_> = interfaces
            .iter()
            .filter(|n| {
                matches!(
                    text(&n.properties, "designation"),
                    Some("published" | "both")
                )
            })
            .collect();
        if published.is_empty() {
            let total = interfaces.len();
            return Ok(Ran::Findings(vec![Finding::new(
                FindingName::NoPublishedBoundary,
                Scope::Project,
                0.3,
                format!(
                    "{total} boundary(ies) recorded and none is designated published — deliberate, or unclassified?"
                ),
                format!(
                    "This design records {total} boundary(ies) and designates none of them as published, so nothing \
                     here promises anything to anyone outside. That may be exactly right. But `designation` DEFAULTS \
                     to internal, so a boundary nobody classified and one deliberately kept internal are stored \
                     identically, and this cannot tell them apart. Which is it? Mark the ones others may rely on \
                     with create_node (type `Interface`, its id, `designation: published`), or acknowledge this once \
                     if this design publishes nothing on purpose."
                ),
                Vec::new(),
                1,
                format!(
                    "{total} Interface node(s), 0 with designation `published` or `both`. The property defaults to \
                     `internal`, so this count cannot distinguish a settled choice from an unclassified boundary — \
                     which is why the question is asked rather than answered."
                ),
            )]));
        }
        let stands = Stands::of(view, Some(views));
        let mut found = Vec::new();
        for n in published {
            let mut withdrawn = Vec::new();
            if stands.is_checked_but_for(&n.id, &mut withdrawn)? {
                continue;
            }
            let name = name_of(n);
            let attached = into(view, &n.id, names::link::VERIFIES)?.len();
            found.push(Finding::new(
                FindingName::UnverifiedPublishedContract,
                Scope::Project,
                0.6,
                format!("Nothing shows the published contract “{name}” holds"),
                format!(
                    "“{name}” is designated published — this design offers it and others are entitled to rely on it \
                     — but no passing check verifies it. What exercises this boundary? If it is not actually a \
                     published surface, create_node (type `Interface`, its id, `designation: internal`) says so."
                ),
                vec![n.id.clone()],
                2,
                if attached == 0 {
                    format!(
                        "Interface '{}' is designated `{}` and has 0 incoming VERIFIES. Note that VERIFIES could not \
                         reach an Interface at all before 2026-08-21, so an older design has none for a reason that \
                         is not neglect.",
                        n.id,
                        text(&n.properties, "designation").unwrap_or("published"),
                    )
                } else {
                    format!(
                        "Interface '{}' has {attached} incoming VERIFIES, none of them passing{}; a check that has not \
                         passed shows nothing.{}",
                        n.id,
                        that_stands(withdrawn.len()),
                        stands.failed_since(&n.id)?
                    )
                },
            ));
        }
        Ok(Ran::Findings(found))
    }
}
