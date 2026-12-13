//! Settled decisions still named as open questions: accepted decisions whose name still begins "OPEN" or
//! "open question". One finding for the whole design.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_settled_decision_named_open`), with its severity and most of its
//! words; the name is read by `kinds`' `name_leads_with_open`, as reflow2's settle reply and this check share one.
//! reflow2's words also name `what_next` among what lists decisions by name, a kept tool not served yet, so it is
//! left out until it is (interface 10, rule 7; the owner's word of 2026-12-12).

use super::common::{is_parked, name_of, text};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use kinds::common::prose::name_leads_with_open;

/// The settled-but-named-open check.
#[derive(Debug)]
pub struct SettledDecisionNamedOpen;

impl Check for SettledDecisionNamedOpen {
    fn name(&self) -> &'static str {
        "settled_decision_named_open"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::SettledDecisionNamedOpen]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let mut accepted = 0usize;
        let mut hits: Vec<(String, String)> = Vec::new();
        for dec in live_records(view, views, "Decision")? {
            if text(&dec.properties, "status") != Some("accepted") {
                continue;
            }
            accepted += 1;
            let name = name_of(&dec);
            if !name_leads_with_open(&name) {
                continue;
            }
            if is_parked(view, &dec.id)? {
                continue;
            }
            hits.push((dec.id.clone(), name));
        }
        if hits.is_empty() {
            return Ok(Ran::Findings(Vec::new()));
        }
        hits.sort();
        let n = hits.len();
        let affected: Vec<String> = hits.iter().map(|(id, _)| id.clone()).collect();
        let listed: Vec<String> = hits
            .iter()
            .map(|(id, name)| format!("{id} (“{name}”)"))
            .collect();
        Ok(Ran::Findings(vec![Finding::new(
            FindingName::SettledDecisionNamedOpen,
            Scope::Project,
            0.4,
            format!("{n} accepted decision(s) are still NAMED as open questions"),
            format!(
                "{n} of {accepted} accepted decision(s) have a name that still begins as an open question (\"OPEN — \
                 …\") — the status the brainstorm convention writes into the name, left there when the question \
                 was settled. Anything that lists decisions by name (search results, a hub, a where-am-i read) \
                 presents each as an open question, and a reader trusts the heading over the status field. For \
                 each: retitle it to say what was decided — `replace_text` on field `name`, or \
                 `set_decision_status` with `name` the next time it is settled. The name is the owner's record, so \
                 nothing is renamed for you. If a name is deliberate, acknowledge this once; a newly stale name will \
                 ask again."
            ),
            affected,
            1,
            format!(
                "{n} of {accepted} live Decision(s) at status `accepted` have a name whose first word is OPEN in \
                 capitals, or which begins \"open question\" in any case; parked decisions are excluded. A \
                 lower-case \"Open the …\" is a decision about opening something and is not matched. Named: {}.",
                listed.join("; ")
            ),
        )]))
    }
}
