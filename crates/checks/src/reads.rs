//! What `checks` reads of a design for a rule that is `kinds`' or `views`': the records and the links are read here,
//! and what they come to is asked of a function of theirs that is handed them and reads nothing (the owner's word of
//! 2026-12-15: plain data in wherever it fits). So `checks` runs on any reader, a stand-in too, with nothing of
//! `kinds` or `views` reading below it, and the rule is said once, where it belongs.
//!
//! `kinds` reads the same for its own tools. `reads/held_to_kinds.rs` holds the two readings to one answer.

use std::collections::{BTreeMap, BTreeSet};

use graph::{ById, GraphError, Reader, Record, Value};
use kinds::artifact::{ComponentBuild, Evidence};
use kinds::common::keep_prior::{keeps_earlier_content, oldest_first};
use kinds::common::pin::{DESIGN_DEPENDENCY, Pin};
use kinds::epoch::plan::{NeedsOrder, order_of_needs};
use kinds::typed_links::schedule::{Plan, modality_of_claim};
use kinds::typed_links::{may_stand_for_another, spine, stands_for};
use schema::names;
use views::{Kept, Withdrawn};

use crate::check::ChecksError;
use crate::gaps::common::text;
use crate::gaps::stands::Stands;
use crate::shared::live_records;

#[cfg(test)]
mod held_to_kinds;

/// The type an id is held under, the first in the order of their names when several hold it.
pub(crate) fn type_holding(view: &dyn Reader, id: &str) -> Result<Option<String>, GraphError> {
    Ok(match view.record_by_id(id)? {
        ById::Absent => None,
        ById::One(record) => Some(record.record_type),
        ById::Several(types) => types.into_iter().next(),
    })
}

/// Whether the record `id` is withdrawn, read from its own links: the links of the withdrawing type into it, and the
/// record each leaves, until one withdraws it.
pub(crate) fn is_withdrawn(
    view: &dyn Reader,
    by: &Withdrawn,
    id: &str,
) -> Result<bool, GraphError> {
    for link in view.links_in(id, Some(&by.link_type))? {
        if let Some(record) = view.record(&by.by_type, &link?.from)?
            && by.withdraws(&record)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The design and the record that `id` stands for in another; none for a record of this one.
pub(crate) fn stands_elsewhere_for(
    view: &dyn Reader,
    id: &str,
) -> Result<Option<(String, String)>, GraphError> {
    if !may_stand_for_another(id) {
        return Ok(None);
    }
    Ok(view
        .record(names::record::RESOURCE, id)?
        .and_then(|record| stands_for(&record)))
}

/// Every pin of another design, in id order, read by the index of `resource_type`.
pub(crate) fn pins(view: &dyn Reader) -> Result<Vec<Pin>, GraphError> {
    let mut pins = view
        .records_by_property(
            names::record::RESOURCE,
            "resource_type",
            &Value::String(DESIGN_DEPENDENCY.into()),
        )?
        .map(|record| record.map(Pin::read))
        .collect::<Result<Vec<Pin>, GraphError>>()?;
    pins.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(pins)
}

/// What is scheduled for `moment` now, each with its claim's modality; a link from an id no record holds is passed over.
pub(crate) fn plan_of(view: &dyn Reader, moment: &str) -> Result<Plan, GraphError> {
    let mut plan = Plan::new();
    for claim in view.links_in(moment, Some(names::link::SCHEDULED_FOR))? {
        let claim = claim?;
        if let Some(item_type) = type_holding(view, &claim.from)? {
            let modality = modality_of_claim(&claim);
            plan.insert((item_type, claim.from, modality));
        }
    }
    Ok(plan)
}

/// The snapshots that keep the earlier content of `id`, oldest first.
pub(crate) fn snapshots_of(view: &dyn Reader, id: &str) -> Result<Vec<Record>, GraphError> {
    let mut found = Vec::new();
    for held in view.links_out(id, Some(names::link::HAS_SNAPSHOT))? {
        let snapshot = held?.to;
        if !keeps_earlier_content(&snapshot) {
            continue;
        }
        let Some(record) = view.record(names::record::SNAPSHOT, &snapshot)? else {
            continue;
        };
        let at = view
            .links_out(&snapshot, Some(names::link::AT_EPOCH))?
            .next()
            .transpose()?;
        let epoch = match at {
            Some(at) => view.record(names::record::DESIGN_EPOCH, &at.to)?,
            None => None,
        };
        let sequence = epoch.and_then(|e| e.properties.get("sequence").and_then(Value::as_i64));
        found.push((record, sequence));
    }
    Ok(oldest_first(found))
}

/// `items` in the order their needs give: one ask for each item's DEPENDS_ON links, and no record.
pub(crate) fn in_order_of_needs(
    view: &dyn Reader,
    items: &BTreeSet<String>,
) -> Result<NeedsOrder, GraphError> {
    let mut depends_on = BTreeMap::new();
    for item in items {
        let ends = view
            .links_out(item, Some(names::link::DEPENDS_ON))?
            .map(|link| link.map(|link| link.to))
            .collect::<Result<BTreeSet<String>, GraphError>>()?;
        depends_on.insert(item.clone(), ends);
    }
    Ok(order_of_needs(items, depends_on))
}

/// This design's ladder of levels, bottom first, as its Projects that stand declare it.
pub(crate) fn ladder(view: &dyn Reader, kept: &dyn Kept) -> Result<Vec<String>, ChecksError> {
    Ok(spine::ladder_of(live_records(
        view,
        kept,
        names::record::PROJECT,
    )?))
}

/// How much of a component the design shows built, by what stands of what is linked to it.
pub(crate) fn component_build(
    view: &dyn Reader,
    kept: &dyn Kept,
    component: &str,
) -> Result<ComponentBuild, ChecksError> {
    let stands = Stands::of(view, Some(kept));
    let evidence = |link_type: &str, record_type: &str| -> Result<Vec<Evidence>, ChecksError> {
        let mut found = Vec::new();
        for id in stands.far_ends(component, link_type)?.stand {
            if let Some(record) = view.record(record_type, &id)? {
                let status = text(&record.properties, "status").map(str::to_string);
                found.push((id, status));
            }
        }
        Ok(found)
    };
    Ok(ComponentBuild::of(
        evidence(names::link::ALLOCATED_TO, names::record::CAPABILITY)?,
        evidence(names::link::REALIZES, names::record::ARTIFACT)?,
        evidence(names::link::VERIFIES, names::record::VERIFICATION)?,
    ))
}
