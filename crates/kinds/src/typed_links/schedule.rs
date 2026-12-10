//! `schedule_for`: a Requirement, Capability or Question scheduled for the moment it is due, a DesignEpoch or a
//! Release (detailed design 6, section 2, the unit "typed links and their review").
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/temporal_tools.rs` (`schedule_for_on`), `ScheduleForReq`
//! in `service.rs`, and reflow2-core `temporal.rs` (`schedule_for`, `guard_schedule_loss`, `schedule_is_recorded`,
//! `live_schedule`, `snapshot_schedule`, `modality_of`, `parse_snapshot_edges`). A claim is `expected` (a plan) or
//! `required` (an obligation); there is no `achieved`, as delivery is worked out, never recorded. Adding to a plan is
//! free. Changing a claim's modality rewrites what was promised, so it is refused unless the plan for that moment, as
//! it stands, is held by the moment's latest snapshot.

use std::collections::BTreeSet;

use serde::Deserialize;

use graph::{Batch, Reader, Record, Value};

use super::govern::resolved;
use super::link_tools::Linked;
use crate::Refused;
use crate::common::keep_prior::snapshots_of;
use crate::common::resolve::first_type_holding;

/// `schedule_for`'s arguments.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct ScheduleForReq", deny_unknown_fields)]
pub struct ScheduleFor {
    #[serde(default, alias = "from_type", alias = "node_type")]
    pub item_type: Option<String>,
    #[serde(alias = "from_id", alias = "node_id")]
    pub item_id: String,
    #[serde(default, alias = "to_type")]
    pub target_type: Option<String>,
    #[serde(alias = "to_id")]
    pub target_id: String,
    #[serde(default)]
    pub modality: Option<String>,
    #[serde(default)]
    pub recorded_at: Option<String>,
}

/// A moment's plan: each item scheduled for it, as its type, its id and the claim's modality.
type Plan = BTreeSet<(String, String, String)>;

/// A claim's modality, `expected` when it states none (reflow2's `modality_of`).
fn modality_of(modality: Option<&str>) -> String {
    modality.unwrap_or("expected").to_string()
}

/// Every SCHEDULED_FOR pointing at `target_id` now; a link from an id no record holds is passed over (reflow2's
/// `live_schedule`).
fn live_plan<R: Reader + ?Sized>(reader: &R, target_id: &str) -> Result<Plan, Refused> {
    let links: Vec<graph::Link> = reader
        .links_in(target_id, Some("SCHEDULED_FOR"))?
        .collect::<Result<_, _>>()?;
    let mut plan = Plan::new();
    for link in links {
        let Some(item_type) = first_type_holding(reader, &link.from)? else {
            continue;
        };
        let modality = modality_of(link.properties.get("modality").and_then(Value::as_str));
        plan.insert((item_type, link.from, modality));
    }
    Ok(plan)
}

/// One link a snapshot keeps (reflow2's `SnapshotEdge`).
#[derive(Deserialize)]
struct Kept {
    direction: String,
    edge_type: String,
    other_type: String,
    other_id: String,
    #[serde(default)]
    properties: serde_json::Map<String, serde_json::Value>,
}

/// The plan a snapshot of a moment holds: the SCHEDULED_FOR links into it (reflow2's `snapshot_schedule`). A snapshot
/// that keeps no links holds an empty plan.
fn snapshot_plan(snapshot: &Record) -> Result<Plan, Refused> {
    let Some(edges) = snapshot.properties.get("edges").and_then(Value::as_str) else {
        return Ok(Plan::new());
    };
    let kept: Vec<Kept> = serde_json::from_str(edges)
        .map_err(|e| Refused::Failure(format!("parse snapshot edges: {e}")))?;
    Ok(kept
        .into_iter()
        .filter(|k| k.direction == "in" && k.edge_type == "SCHEDULED_FOR")
        .map(|k| {
            let modality = modality_of(k.properties.get("modality").and_then(|v| v.as_str()));
            (k.other_type, k.other_id, modality)
        })
        .collect())
}

/// Whether the plan for `target_id` is on the record: it has none, or its latest snapshot holds it as it stands
/// (reflow2's `schedule_is_recorded`).
fn plan_is_recorded<R: Reader + ?Sized>(reader: &R, target_id: &str) -> Result<bool, Refused> {
    let live = live_plan(reader, target_id)?;
    if live.is_empty() {
        return Ok(true);
    }
    let snapshots = snapshots_of(reader, target_id)?;
    let Some(latest) = snapshots.last() else {
        return Ok(false);
    };
    Ok(snapshot_plan(latest)? == live)
}

/// Schedule an item for a moment (reflow2's `schedule_for_on` over `schedule_for`): the moment's type is resolved
/// first, then the item's; the modality is `expected` unless given.
pub fn schedule_for(batch: &mut Batch, a: ScheduleFor) -> Result<Linked, Refused> {
    let modality = modality_of(a.modality.as_deref());
    let target_type = resolved(
        &*batch,
        a.target_type.as_deref(),
        &a.target_id,
        "target_type",
    )?;
    let item_type = resolved(&*batch, a.item_type.as_deref(), &a.item_id, "item_type")?;
    if !matches!(modality.as_str(), "expected" | "required") {
        return Err(Refused::Refusal(format!(
            "Validation error on SCHEDULED_FOR.modality: '{modality}' is not a schedule modality (one of expected, \
             required). `expected` is a plan; `required` is an obligation whose miss at arrival is a violation. \
             There is no `achieved` — delivery is computed from the golden thread, never recorded here."
        )));
    }
    if !matches!(target_type.as_str(), "DesignEpoch" | "Release") {
        return Err(Refused::Refusal(format!(
            "Validation error on {target_type}.SCHEDULED_FOR.to: a schedule points at a moment, so '{target_type}' \
             cannot be one: use a DesignEpoch for the time axis or a Release for the capability-increment axis."
        )));
    }
    let existing = batch.link("SCHEDULED_FOR", &a.item_id, &a.target_id)?;
    if let Some(existing) = &existing {
        let had = modality_of(existing.properties.get("modality").and_then(Value::as_str));
        if had != modality && !plan_is_recorded(&*batch, &a.target_id)? {
            let (item, target) = (&a.item_id, &a.target_id);
            return Err(Refused::Refusal(format!(
                "Validation error on SCHEDULED_FOR.modality: the plan for '{target}' is not on the record, so \
                 changing '{item}' from `{had}` to `{modality}` would destroy it silently. Call \
                 snapshot_before_change against '{target}' first (filed in an epoch that has ARRIVED, taking \
                 '{target}' as its target) — that snapshots every schedule edge pointing at it, and then the plan \
                 may move."
            )));
        }
    }
    let mut properties = existing.map(|l| l.properties).unwrap_or_default();
    properties.insert("modality".into(), Value::String(modality.clone()));
    if let Some(at) = a.recorded_at {
        properties.insert("recorded_at".into(), Value::String(at));
    }
    batch.put_link(
        "SCHEDULED_FOR",
        &item_type,
        &a.item_id,
        &target_type,
        &a.target_id,
        properties,
    )?;
    Ok(Linked::Scheduled {
        item: a.item_id,
        target: a.target_id,
        modality,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::keep_prior::snapshot_state;
    use crate::testing::{batch, design, put, refusal};

    fn scheduled(item: &str, target: &str, modality: Option<&str>) -> ScheduleFor {
        ScheduleFor {
            item_type: None,
            item_id: item.into(),
            target_type: None,
            target_id: target.into(),
            modality: modality.map(str::to_string),
            recorded_at: None,
        }
    }

    #[test]
    fn a_claims_modality_moves_only_once_the_plan_is_on_the_record() {
        let (d, _search) = design();
        put(
            &d,
            "Requirement",
            "req:a",
            &[("name", "A"), ("statement", "A")],
        );
        put(
            &d,
            "DesignEpoch",
            "ep:a",
            &[("name", "E"), ("epoch_type", "milestone")],
        );
        put(
            &d,
            "Component",
            "comp:a",
            &[("name", "C"), ("purpose", "C")],
        );
        let mut b = batch(&d);
        let first = schedule_for(&mut b, scheduled("req:a", "ep:a", None)).unwrap();
        assert_eq!(
            first,
            Linked::Scheduled {
                item: "req:a".into(),
                target: "ep:a".into(),
                modality: "expected".into()
            }
        );
        schedule_for(&mut b, scheduled("req:a", "ep:a", Some("expected"))).unwrap();
        let words = refusal(schedule_for(
            &mut b,
            scheduled("req:a", "ep:a", Some("required")),
        ));
        assert!(words.starts_with(
            "Validation error on SCHEDULED_FOR.modality: the plan for 'ep:a' is not on the record, so changing \
             'req:a' from `expected` to `required` would destroy it silently."
        ));

        let state = b.record("DesignEpoch", "ep:a").unwrap().unwrap().properties;
        snapshot_state(&mut b, "ep:a", "DesignEpoch", "ep:a", &state).unwrap();
        schedule_for(&mut b, scheduled("req:a", "ep:a", Some("required"))).unwrap();
        let link = b.link("SCHEDULED_FOR", "req:a", "ep:a").unwrap().unwrap();
        assert_eq!(
            link.properties["modality"],
            Value::String("required".into())
        );
        let back = refusal(schedule_for(
            &mut b,
            scheduled("req:a", "ep:a", Some("expected")),
        ));
        assert!(back.contains("from `required` to `expected`"), "{back}");

        let words = refusal(schedule_for(&mut b, scheduled("req:a", "comp:a", None)));
        assert_eq!(
            words,
            "Validation error on Component.SCHEDULED_FOR.to: a schedule points at a moment, so 'Component' cannot \
             be one: use a DesignEpoch for the time axis or a Release for the capability-increment axis."
        );
        b.discard();
    }
}
