//! Nothing says what the design is FOR: no accepted decision carries a `quality_target`. One finding for the whole
//! design, gentler when a proposed decision already leans toward one. Asked once capabilities or requirements exist,
//! and never of a line of reasoning with nothing to build.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_quality_target_unstated`), with its words and severities.

use super::common::text;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::not_there;
use crate::shared::{SharedResult, live_records};
use schema::names;

/// The quality-target check.
#[derive(Debug)]
pub(crate) struct QualityTargetUnstated;

impl Check for QualityTargetUnstated {
    fn name(&self) -> &'static str {
        "quality_target_unstated"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::QualityTargetUnstated]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[SharedResult::Population]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let pop = reading.shared.population(view, views)?;
        if pop.reasoning_only {
            return Ok(Ran::DidNotLook(not_there::ONLY_REASONING));
        }
        if pop.capabilities == 0 && pop.requirements == 0 {
            return Ok(Ran::DidNotLook(not_there::NO_INTENT));
        }
        let mut settled = false;
        let mut leaning: Vec<String> = Vec::new();
        for dec in live_records(view, views, names::record::DECISION)? {
            let Some(t) = text(&dec.properties, "quality_target") else {
                continue;
            };
            match text(&dec.properties, "status") {
                Some("accepted") => settled = true,
                Some("proposed") => leaning.push(format!("{} ({})", dec.id, t)),
                _ => {}
            }
        }
        if settled {
            return Ok(Ran::found_none());
        }
        leaning.sort();
        let deferred = !leaning.is_empty();
        let title = if deferred {
            format!(
                "What this design is FOR is still being weighed — {} candidate(s) proposed, none settled",
                leaning.len()
            )
        } else {
            "Nothing says what this design is FOR — the quality attribute is unstated".to_string()
        };
        let description = format!(
            "{}The four pull apart: performance wants the least chatter across boundaries; \
             reliability wants no single part everything depends on, and may deliberately put \
             the same function in two places; maintainability wants the things that change \
             together to live together; security wants boundaries that follow trust and data \
             classification rather than coupling. Grouping the parts without answering this \
             silently optimises for performance. Record the answer with `set_quality_target` \
             on the decision that says so, accept that decision, and link what it shapes with \
             `governed_by`. \u{1f6d1} NOT KNOWING YET IS A FINE ANSWER, and the way to record \
             it is a PROPOSED decision naming the candidate you lean toward — never \
             `acknowledge_gaps`, which silences this permanently and for every capability \
             added afterwards, so a deferral accepted that way never comes back.",
            if deferred {
                "This design has weighed which quality attribute it is built for and has not \
                 settled on one, so the question is still open and the structure it shapes is \
                 still unanchored. "
            } else {
                "No accepted decision records which quality attribute this system is built \
                 for, and the answer changes how it should be structured. Ask it EARLY — \
                 asking is cheap, and the cost of asking late is reworking services that are \
                 already built. "
            }
        );
        let evidence = format!(
            "0 accepted Decision(s) carry a `quality_target`; {} proposed one(s) do{}. \
             Project has {} capability(ies) and {} requirement(s). The property has NO \
             DEFAULT, so absence counts designs nobody asked rather than designs that \
             answered; a proposed target counts as WEIGHED BUT NOT SETTLED, which is why this \
             reads differently from silence.",
            leaning.len(),
            if leaning.is_empty() {
                String::new()
            } else {
                format!(" ({})", leaning.join(", "))
            },
            pop.capabilities,
            pop.requirements
        );
        Ok(Ran::Findings(vec![Finding::new(
            FindingName::QualityTargetUnstated,
            Scope::Project,
            if deferred { 0.40 } else { 0.55 },
            title,
            description,
            Vec::new(),
            3,
            evidence,
        )]))
    }
}
