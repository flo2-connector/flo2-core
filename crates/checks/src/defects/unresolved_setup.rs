//! A record anticipates another, and nothing followed through: the anticipated record has evolved into nothing and
//! has not arrived, by the arrival its type has. Left alone when either end is an idea not yet settled.
//!
//! Drawn from reflow2 0.105.0's `heal.rs` (`all_defects`, its unresolved-setup rule) and `arrival.rs`
//! (`arrival_condition`, `arrival`, `follows_through`, `has_evolved`, `finding_arrival`, `is_built_status`), with
//! their words. A requirement is delivered through its satisfying and decomposing links only, as the gap checks read
//! it: reflow2 also reads a step of reasoning's rule, which needs the evaluator (choice C1, a named difference).

use schema::names;
use std::collections::BTreeMap;

use graph::Reader;

use super::common::{is_parked_idea, links_from_held, status};
use super::{Category, Defect, DefectCheck, Severity};
use crate::check::{ChecksError, Reading};
use crate::gaps::decision_overtaken_by_promotion::finding_arrived;
use crate::gaps::delivery::Deliveries;

/// The unresolved-setup check.
#[derive(Debug)]
pub(crate) struct UnresolvedSetup;

impl DefectCheck for UnresolvedSetup {
    fn name(&self) -> &'static str {
        "unresolved_setup"
    }

    fn category(&self) -> Category {
        Category::UnresolvedSetup
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Vec<Defect>, ChecksError> {
        let view = reading.view;
        let deliveries = Deliveries::of(view, Some(reading.views));
        let index = reading.shared.index(view)?;
        let mut found = Vec::new();
        for e in links_from_held(view, index, names::link::ANTICIPATES)? {
            if is_parked_idea(view, index, &e.from)? || is_parked_idea(view, index, &e.to)? {
                continue;
            }
            // Nothing is to follow where either was withdrawn or dropped: one that nobody wants sets nothing up, and
            // is not waited for.
            let stands = deliveries.stands();
            if stands.not_wanted(&e.from)?.is_some() || stands.not_wanted(&e.to)?.is_some() {
                continue;
            }
            if follows_through(&deliveries, view, index, &e.to)? {
                continue;
            }
            let condition = arrival_condition(index.get(&e.to).map(String::as_str));
            found.push(Defect::new(
                Category::UnresolvedSetup,
                Severity::Info,
                format!(
                    "'{}' anticipates '{}' but nothing follows through: '{}' has evolved \
                     into nothing and has not arrived ({condition})",
                    e.from, e.to, e.to
                ),
                Some("generate_entity"),
                None,
                vec![e.from.clone(), e.to.clone()],
            ));
        }
        Ok(found)
    }
}

/// How a record of this type arrives, in words (reflow2's `arrival_condition`).
fn arrival_condition(node_type: Option<&str>) -> String {
    match node_type {
        Some(names::record::DECISION) => "a Decision arrives when it is `accepted`".to_string(),
        Some(
            t @ (names::record::CAPABILITY | names::record::COMPONENT | names::record::ARTIFACT),
        ) => {
            format!("a {t} arrives when it is `realized` or `verified`")
        }
        Some(names::record::REQUIREMENT) => {
            "a Requirement arrives when it is delivered (a realized \
             capability whose check passes satisfies it) or set `met`"
                .to_string()
        }
        Some(names::record::DESIGN_EPOCH) => "an epoch arrives when it is `arrived`".to_string(),
        Some(names::record::TEMPORAL_FACT) => {
            "a finding arrives when it is closed (a `valid_to`, or \
             INVALIDATES from a change), answered (MITIGATES from an accepted Decision or a \
             change), or has led to a decision, change or requirement (CAUSES or TRIGGERS)"
                .to_string()
        }
        Some(t) => format!("a {t} has no way to arrive of its own, so only evolving counts"),
        None => "it names no node in this design".to_string(),
    }
}

/// Whether the record evolved into something that is still wanted, or arrived (reflow2's `follows_through`).
fn follows_through(
    deliveries: &Deliveries<'_>,
    view: &dyn Reader,
    index: &BTreeMap<String, String>,
    id: &str,
) -> Result<bool, ChecksError> {
    let stands = deliveries.stands();
    if !stands
        .near_ends(id, names::link::EVOLVES_INTO)?
        .stand
        .is_empty()
    {
        return Ok(true);
    }
    has_arrived(deliveries, view, index, id)
}

/// Whether the record has arrived, by its type (reflow2's `arrival`).
fn has_arrived(
    deliveries: &Deliveries<'_>,
    view: &dyn Reader,
    index: &BTreeMap<String, String>,
    id: &str,
) -> Result<bool, ChecksError> {
    let Some(node_type) = index.get(id) else {
        return Ok(false);
    };
    let Some(n) = view.record(node_type, id)? else {
        return Ok(false);
    };
    let st = status(&n);
    Ok(match node_type.as_str() {
        names::record::DECISION => st == Some("accepted"),
        names::record::CAPABILITY | names::record::COMPONENT | names::record::ARTIFACT => {
            matches!(st, Some("realized" | "verified"))
        }
        names::record::REQUIREMENT => match st {
            Some("met") => true,
            _ => deliveries.is_delivered(id)?,
        },
        names::record::DESIGN_EPOCH => st == Some("arrived"),
        names::record::CHANGE_EVENT | names::record::DESIGN_RULE => true,
        names::record::TEMPORAL_FACT => finding_arrived(deliveries.stands(), &n)?,
        _ => false,
    })
}
