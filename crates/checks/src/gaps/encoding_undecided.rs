//! Instances of one category encoded differently, or not at all: of components, boundaries, requirements and checks,
//! three or more of a type where some say their kind and the rest say nothing under no accepted encoding decision,
//! or five or more where none says it.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_encoding_undecided`), with its words and severities, except its
//! pointer to the establish-taxonomy skill, which flo2-core does not keep and which is left out (interface 10,
//! rule 7 and section 8); and except that an answer to another question is no encoding decision (the owner's word of
//! 2027-01-01). `acknowledge_gaps` joins the records its answer is about to the answer, which is an accepted decision, so
//! in reflow2 an answer to anything at all about a part counts as the decision how parts of its kind are recorded.

use schema::names;

use super::common::{out_of, text};
use super::stands::Stands;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope, acknowledgement_id, finding_id, is_an_acknowledgement};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};

/// The record types asked, the property that says their kind, and what it says.
const DISCRIMINATORS: &[(&str, &str, &str)] = &[
    (names::record::COMPONENT, "kind", "what kind of part it is"),
    (
        names::record::INTERFACE,
        "medium",
        "what medium the contract runs over",
    ),
    (
        names::record::REQUIREMENT,
        "kind",
        "what kind of need it is",
    ),
    (
        names::record::VERIFICATION,
        "method",
        "how the check is done",
    ),
];

/// The encoding check.
#[derive(Debug)]
pub(crate) struct EncodingUndecided;

impl Check for EncodingUndecided {
    fn name(&self) -> &'static str {
        "encoding_undecided"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::EncodingUndecided]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let stands = Stands::of(view, Some(views));
        // The answer to this question is under one id, whatever it is about.
        let answers_this = acknowledgement_id(&finding_id(FindingName::EncodingUndecided, &[]));
        let mut found = Vec::new();
        for (ty, prop, what) in DISCRIMINATORS {
            let mut nodes = live_records(view, views, ty)?;
            nodes.retain(|n| {
                *ty != names::record::REQUIREMENT
                    || text(&n.properties, "statement_kind").is_none_or(|k| k.trim().is_empty())
            });
            nodes.sort_by(|a, b| a.id.cmp(&b.id));
            if nodes.len() < 3 {
                continue;
            }
            let mut stated = 0usize;
            let mut unstated: Vec<String> = Vec::new();
            for n in &nodes {
                let said = text(&n.properties, prop)
                    .map(str::trim)
                    .is_some_and(|s| !s.is_empty() && s != "unspecified");
                if said {
                    stated += 1;
                } else {
                    unstated.push(n.id.clone());
                }
            }
            if unstated.is_empty() {
                continue;
            }
            let mut ungoverned: Vec<String> = Vec::new();
            for id in &unstated {
                let mut governed = false;
                for l in out_of(view, id, names::link::GOVERNED_BY)? {
                    if is_an_acknowledgement(&l.to) && l.to != answers_this {
                        continue;
                    }
                    if stands.decision_reading(&l.to, "accepted")?.is_some() {
                        governed = true;
                        break;
                    }
                }
                if !governed {
                    ungoverned.push(id.clone());
                }
            }
            if ungoverned.is_empty() {
                continue;
            }
            let mixed = stated > 0;
            if !mixed && ungoverned.len() < 5 {
                continue;
            }
            let sample: Vec<String> = ungoverned.iter().take(4).cloned().collect();
            let title = if mixed {
                format!(
                    "{} of {} {}(s) say {what} and {} say nothing, under no encoding decision",
                    stated,
                    nodes.len(),
                    ty,
                    ungoverned.len()
                )
            } else {
                format!(
                    "{} {}(s) and none says {what}, under no encoding decision",
                    nodes.len(),
                    ty
                )
            };
            found.push(Finding::new(
                FindingName::EncodingUndecided,
                Scope::Project,
                if mixed { 0.45 } else { 0.3 },
                title,
                format!(
                    "Instances of one category are being encoded differently, or not at all. Decide ONCE how a \
                     {ty} of this kind is recorded — its `{prop}`, the edges every instance carries, its name \
                     pattern — as an accepted Decision the owner confirms, and draw governed_by from each instance \
                     to it, so every later capture cites the decision instead of re-deciding. An instance that \
                     carries its `{prop}` is encoded; one that carries nothing and cites nothing is what this \
                     names. If this design genuinely uses no `{prop}` on {ty}, say so once with acknowledge_gaps. \
                     First few: {}.",
                    sample.join(", ")
                ),
                ungoverned,
                1,
                format!(
                    "{} live {ty} node(s): {stated} state `{prop}`, {} state nothing (or `unspecified`), of which \
                     {} are governed by no accepted Decision.",
                    nodes.len(),
                    unstated.len(),
                    sample.len().max(1)
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
