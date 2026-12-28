//! A defect still reading open after a change that may have fixed it: the changes joined to it, or repairs dated on
//! or after it that changed what it is about, offered most likely first. One finding for each defect.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_defect_overtaken_by_change`), with its severity and most of its
//! words; the changes are found as reflow2 finds them (`fix_sweep`). reflow2's name "the `invalidates` tool", which
//! flo2-core runs only as a `draw_edges` item, so the words say so (interface 10, rule 7 and section 8).

use super::common::{is_parked, name_of, record_by_id, text};
use super::fix_sweep::{FixSweep, changes_that_may_have_fixed, finding_is_closed};
use super::stands::Stands;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use graph::{Reader, Record};
use schema::names;
use views::Kept;

/// The defect-overtaken check.
#[derive(Debug)]
pub(crate) struct DefectOvertakenByChange;

/// A defect that reads open, with the changes that may have fixed it.
#[derive(Debug)]
pub(crate) struct OpenDefect {
    /// The finding.
    pub(crate) fact: Record,
    /// What it is about.
    subject: String,
    /// The day it was recorded, when it says one.
    recorded_on: Option<i64>,
    sweep: FixSweep,
}

impl OpenDefect {
    /// Whether a change may have fixed it that nobody has judged not to.
    pub(crate) fn may_be_fixed(&self) -> bool {
        self.sweep.offered.iter().any(|c| !c.judged)
    }
}

/// Every defect that reads open, in the order the store gives: one that nothing closed, of something still wanted, and that
/// nobody has set aside. What is open now (`reports/open_now.rs`) reads them too.
pub(crate) fn open_defects(
    view: &dyn Reader,
    views: &dyn Kept,
) -> Result<Vec<OpenDefect>, ChecksError> {
    let stands = Stands::of(view, Some(views));
    let mut open = Vec::new();
    for fact in live_records(view, views, names::record::TEMPORAL_FACT)? {
        let prop = |k: &str| text(&fact.properties, k);
        if prop("fact_type") != Some("defect") {
            continue;
        }
        let Some(subject) = prop("subject_id").filter(|s| !s.is_empty()) else {
            continue;
        };
        // A defect of something nobody wants any more is no question, as it is no open breach.
        if finding_is_closed(stands, &fact)? || stands.not_wanted(subject)?.is_some() {
            continue;
        }
        if is_parked(view, &fact.id)? {
            continue;
        }
        let recorded_on = prop("valid_from").and_then(schema::dates::parse_day);
        let sweep = changes_that_may_have_fixed(view, views, &fact.id, subject, recorded_on)?;
        open.push(OpenDefect {
            subject: subject.to_string(),
            recorded_on,
            sweep,
            fact,
        });
    }
    Ok(open)
}

/// The findings, one for each open defect a change may have fixed. The open breaches check reads them too.
pub(super) fn findings(view: &dyn Reader, views: &dyn Kept) -> Result<Vec<Finding>, ChecksError> {
    let mut found = Vec::new();
    for OpenDefect {
        fact,
        subject,
        recorded_on,
        sweep,
    } in open_defects(view, views)?
    {
        let prop = |k: &str| text(&fact.properties, k);
        let subject = subject.as_str();
        let Some(first) = sweep.offered.iter().find(|c| !c.judged) else {
            continue;
        };
        let name = name_of(&fact);
        let subject_name = record_by_id(view, subject)
            .ok()
            .flatten()
            .map(|s| name_of(&s))
            .unwrap_or_else(|| subject.to_string());
        let n = sweep.offered.len();
        let fresh = sweep.offered.iter().filter(|c| !c.judged).count();
        let others = match fresh {
            0 | 1 => String::new(),
            2 => ", or one other change,".to_string(),
            k => format!(", or one of {} other changes,", k - 1),
        };
        let recorded = prop("valid_from").unwrap_or("");
        let listed: Vec<String> = sweep
            .offered
            .iter()
            .enumerate()
            .map(|(i, c)| c.line(i, &subject_name, recorded_on))
            .collect();
        let joined_present = sweep.offered.iter().any(|c| c.is_joined());
        let join_note = if joined_present {
            " A CAUSES or MITIGATES edge, or naming the defect among what a change CHANGED, records that the change \
             ANSWERED the defect — it does not close it."
        } else {
            ""
        };
        let mut affected = vec![fact.id.clone()];
        affected.extend(sweep.offered.iter().map(|c| c.id.clone()));
        affected.sort();
        let recorded_phrase = if recorded.is_empty() {
            "with no valid_from".to_string()
        } else {
            format!("on {recorded}")
        };
        found.push(Finding::new(
            FindingName::DefectOvertakenByChange,
            Scope::Project,
            0.5,
            format!("“{name}” still reads open — did “{}”{others} fix it?", first.name),
            format!(
                "The defect “{name}” was recorded against “{subject_name}” {recorded_phrase} and nothing closes it. \
                 {n} change(s) may have fixed it, most likely first: {}. If one of them fixed it, draw INVALIDATES \
                 from that ChangeEvent to the fact — a `draw_edges` item `invalidates` — because only INVALIDATES \
                 (or a valid_to) closes a defect.{join_note} A session that trusted a stale open defect re-fixed it \
                 wrongly within a day. If the defect is still open despite them, acknowledge this gap with its \
                 affected_ids: each change named is then remembered as judged for this defect, and only a change \
                 nobody has judged asks again.",
                listed.join("; ")
            ),
            affected,
            1,
            sweep.evidence(&fact.id, recorded, subject),
        ));
    }
    Ok(found)
}

impl Check for DefectOvertakenByChange {
    fn name(&self) -> &'static str {
        "defect_overtaken_by_change"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::DefectOvertakenByChange]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        Ok(Ran::Findings(findings(reading.view, reading.views)?))
    }
}
