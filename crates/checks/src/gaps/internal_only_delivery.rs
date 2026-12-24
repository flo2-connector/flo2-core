//! A need delivered only by internal work: a requirement whose satisfying capabilities are realized only by
//! artifacts declared `audience: internal`, none declared `consumer`. One finding for each.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_internal_only_delivery`), with its severity and most of its
//! words. reflow2's say to mark a deliverable with `set_artifact_intent`; flo2-core does not keep it, so the
//! audience is set with `create_node` (interface 10, rule 7 and section 8).

use schema::names;
use std::collections::BTreeMap;

use super::common::text;
use super::stands::Stands;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};

/// The internal-only-delivery check.
#[derive(Debug)]
pub(crate) struct InternalOnlyDelivery;

impl Check for InternalOnlyDelivery {
    fn name(&self) -> &'static str {
        "internal_only_delivery"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::InternalOnlyDelivery]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let mut audience_of: BTreeMap<String, String> = BTreeMap::new();
        for art in live_records(view, views, names::record::ARTIFACT)? {
            if let Some(a) = text(&art.properties, "audience") {
                audience_of.insert(art.id.clone(), a.to_string());
            }
        }
        let stands = Stands::of(view, Some(views));
        let mut found = Vec::new();
        for req in live_records(view, views, names::record::REQUIREMENT)? {
            let status = text(&req.properties, "status").unwrap_or("proposed");
            if matches!(status, "dropped" | "deferred") {
                continue;
            }
            let mut declared_internal: Vec<String> = Vec::new();
            let mut declared_consumer = false;
            let mut undeclared = 0usize;
            // What an accepted decision withdrew, a function or a file, delivers nothing to anybody (the owner's word of
            // 2026-12-23).
            for function in stands.far_ends(&req.id, names::link::SATISFIES)?.stand {
                for file in stands.far_ends(&function, names::link::REALIZES)?.stand {
                    match audience_of.get(&file).map(String::as_str) {
                        Some("consumer") => declared_consumer = true,
                        Some("internal") => declared_internal.push(file),
                        _ => undeclared += 1,
                    }
                }
            }
            if declared_consumer || declared_internal.is_empty() {
                continue;
            }
            let n = declared_internal.len();
            let mut affected = vec![req.id.clone()];
            affected.extend(declared_internal.iter().cloned());
            let name = text(&req.properties, "name").unwrap_or(&req.id).to_string();
            found.push(Finding::new(
                FindingName::InternalOnlyDelivery,
                Scope::Project,
                0.45,
                format!("Only internal work delivers “{name}” — nothing a consumer reaches"),
                format!(
                    "Everything delivering this need is declared as serving the project's own machinery rather than \
                     its users: {n} internal deliverable(s) and nothing marked `consumer`. That may be exactly right \
                     — plenty of needs are internal, and flo2-core does not judge which. It is worth one look because \
                     the opposite case is a specific and expensive mistake: closing a user-facing need with a fix \
                     that only reaches your own tooling looks like completion, and the gap it leaves belongs to \
                     everybody downstream. Either mark the deliverable that a user actually reaches with \
                     `create_node` (type `Artifact`, its id, `audience: consumer`), or acknowledge this once."
                ),
                affected,
                2,
                format!(
                    "Requirement '{}' is satisfied only through artifacts declared `audience: internal` ({n} of them), \
                     with none declared `consumer` and {undeclared} carrying no audience at all. An undeclared \
                     artifact is read as evidence of NEITHER side — unknown is a true answer and is never counted as \
                     internal.",
                    req.id
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
