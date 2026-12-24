//! An idea still open after what it became was taken up: a proposed decision that EVOLVES_INTO a live record that
//! has arrived on its own terms. One finding for each.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_decision_overtaken_by_promotion`,
//! `ideas_whose_promotion_landed`) and `arrival.rs` (`arrival`, `promotion_has_landed`, `finding_arrival`), with its
//! words and severity. Whether a requirement has arrived by being delivered is read through its satisfying and
//! decomposing links only (`delivery`; detailed design 7, choice C1, a named difference).

use super::common::{into, is_parked, name_of, out_of, text};
use super::delivery::Deliveries;
use super::fix_sweep::{asserts_a_link, finding_is_closed, type_of};
use super::stands::Stands;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use graph::{Reader, Record};
use kinds::artifact::is_built_status;
use schema::names;

/// The decision-overtaken check.
#[derive(Debug)]
pub(crate) struct DecisionOvertakenByPromotion;

/// Whether a finding has arrived: closed, answered by a change or an accepted decision, or led on to a decision, a
/// change or a requirement (reflow2's `finding_arrival`). A decision or a requirement that was withdrawn or dropped
/// answers nothing and is nothing it led to.
pub(crate) fn finding_arrived(stands: Stands<'_>, fact: &Record) -> Result<bool, ChecksError> {
    let view = stands.view();
    if finding_is_closed(view, fact)? {
        return Ok(true);
    }
    for l in into(view, &fact.id, names::link::MITIGATES)? {
        let answered = match type_of(view, &l.from)?.as_deref() {
            Some(names::record::CHANGE_EVENT) => true,
            Some(names::record::DECISION) => {
                stands.decision_reading(&l.from, "accepted")?.is_some()
            }
            _ => false,
        };
        if answered {
            return Ok(true);
        }
    }
    for t in [names::link::CAUSES, names::link::TRIGGERS] {
        for l in out_of(view, &fact.id, t)? {
            if matches!(
                type_of(view, &l.to)?.as_deref(),
                Some(
                    names::record::DECISION
                        | names::record::CHANGE_EVENT
                        | names::record::REQUIREMENT
                )
            ) && asserts_a_link(&l)
                && stands.not_wanted(&l.to)?.is_none()
            {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Whether the record of type `ty` has arrived on its own type's terms (reflow2's `arrival`, as a yes or no).
fn has_arrived(deliveries: &Deliveries<'_>, ty: &str, n: &Record) -> Result<bool, ChecksError> {
    let status = text(&n.properties, "status");
    Ok(match ty {
        names::record::DECISION => status == Some("accepted"),
        names::record::CAPABILITY | names::record::COMPONENT | names::record::ARTIFACT => {
            is_built_status(status)
        }
        names::record::REQUIREMENT => match status {
            Some("met") => true,
            _ => deliveries.is_delivered(&n.id)?,
        },
        names::record::DESIGN_EPOCH => status == Some("arrived"),
        names::record::CHANGE_EVENT | names::record::DESIGN_RULE => true,
        names::record::TEMPORAL_FACT => finding_arrived(deliveries.stands(), n)?,
        _ => false,
    })
}

/// Whether what an idea became has landed: it has arrived, or it is a requirement accepted (reflow2's
/// `promotion_has_landed`).
pub(crate) fn promotion_has_landed(
    deliveries: &Deliveries<'_>,
    ty: &str,
    n: &Record,
) -> Result<bool, ChecksError> {
    if has_arrived(deliveries, ty, n)? {
        return Ok(true);
    }
    Ok(ty == names::record::REQUIREMENT && text(&n.properties, "status") == Some("accepted"))
}

/// The live proposed decisions, how many, and those not parked whose promotion landed: each with what it became
/// that has arrived, by id and name, in order of id (reflow2's `ideas_whose_promotion_landed`).
#[allow(clippy::type_complexity)]
pub(crate) fn ideas_whose_promotion_landed(
    view: &dyn Reader,
    views: &dyn views::Kept,
) -> Result<(usize, Vec<(Record, Vec<(String, String)>)>), ChecksError> {
    let deliveries = Deliveries::of(view, Some(views));
    let mut proposed = 0usize;
    let mut open: Vec<(Record, Vec<(String, String)>)> = Vec::new();
    for dec in live_records(view, views, names::record::DECISION)? {
        if text(&dec.properties, "status") != Some("proposed") {
            continue;
        }
        proposed += 1;
        if is_parked(view, &dec.id)? {
            continue;
        }
        let mut taken_up: Vec<(String, String)> = Vec::new();
        for l in out_of(view, &dec.id, names::link::EVOLVES_INTO)? {
            let Some(ty) = type_of(view, &l.to)? else {
                continue;
            };
            if views.is_withdrawn(&l.to)? {
                continue;
            }
            let Some(target) = view.record(&ty, &l.to)? else {
                continue;
            };
            if promotion_has_landed(&deliveries, &ty, &target)? {
                taken_up.push((l.to.clone(), name_of(&target)));
            }
        }
        if !taken_up.is_empty() {
            taken_up.sort();
            taken_up.dedup();
            open.push((dec, taken_up));
        }
    }
    Ok((proposed, open))
}

impl Check for DecisionOvertakenByPromotion {
    fn name(&self) -> &'static str {
        "decision_overtaken_by_promotion"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::DecisionOvertakenByPromotion]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let (proposed, open) = ideas_whose_promotion_landed(view, views)?;
        let overtaken = open.len();
        let mut found = Vec::new();
        for (dec, taken_up) in open {
            let name = name_of(&dec);
            let n = taken_up.len();
            let became: Vec<String> = taken_up
                .iter()
                .map(|(id, nm)| format!("“{nm}” ({id})"))
                .collect();
            let mut affected = vec![dec.id.clone()];
            affected.extend(taken_up.iter().map(|(id, _)| id.clone()));
            affected.sort();
            found.push(Finding::new(
                FindingName::DecisionOvertakenByPromotion,
                Scope::Project,
                0.4,
                format!("“{name}” still reads open, and the {n} thing(s) it became have been taken up"),
                format!(
                    "The decision “{name}” is still at status `proposed`, yet it EVOLVES_INTO {}, which the design \
                     has already accepted, realized or recorded. The question was answered by the thing it became \
                     and nobody went back to close it — so it goes on being offered as open work, and the design \
                     reads as holding more open questions than it has. If that promotion IS the answer, \
                     `set_decision_status` to `accepted` with the `approver` whose word it is, saying in the \
                     rationale what answered it. If the question is genuinely still open despite the promotion — \
                     what was built was only part of it — acknowledge this once; a further promotion off the same \
                     decision will ask again. Closing it is the owner's word, never yours.",
                    became.join(", ")
                ),
                affected,
                1,
                format!(
                    "Decision '{}' has status=proposed and {n} outgoing EVOLVES_INTO edge(s) to a live node that has \
                     arrived (an accepted Decision; a realized or verified Capability, Component or Artifact; a \
                     delivered, met or accepted Requirement; an arrived epoch; a finding closed, answered or acted \
                     on) or to a ChangeEvent or DesignRule (both status-free, counted on existence); {} of \
                     {proposed} proposed Decision(s) in the design are in this state. Parked decisions are skipped. \
                     Only promotions that DREW the edge are reachable: an idea answered by work nobody linked back is \
                     invisible here, and on this design that was 2 of the 7 found by hand on 2026-09-14.",
                    dec.id, overtaken
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
