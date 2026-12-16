//! `schedule_for`: a Requirement, Capability or Question scheduled for the moment it is due, a DesignEpoch or a
//! Release (detailed design 6, section 2, the unit "typed links and their review").
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/temporal_tools.rs` (`schedule_for_on`), `ScheduleForReq`
//! in `service.rs`, and reflow2-core `temporal.rs` (`schedule_for`, `guard_schedule_loss`, `schedule_is_recorded`,
//! `live_schedule`, `snapshot_schedule`, `modality_of`, `parse_snapshot_edges`). A claim is `expected` (a plan) or
//! `required` (an obligation); there is no `achieved`, as delivery is worked out, never recorded. Adding to a plan is
//! free. Changing a claim's modality rewrites what was promised, so it is refused unless the plan for that moment, as
//! it stands, is held by the moment's latest snapshot.
//!
//! A delete is held to the same rule, as reflow2's core `delete_edge` and `delete_node` hold it (interface 4, section
//! 7): un-scheduling an item, deleting an item that is scheduled, or deleting a moment something is scheduled for,
//! is refused while the plan it would change is not on the record. The rule is registered before a link is deleted
//! and before a record is deleted; the links a record's deletion takes with it are the record's rule's to guard
//! (owner's word of 2026-12-11), so a moment whose plan is on the record is deleted whole.
//!
//! One caller un-schedules past that rule: a close (`crate::epoch::close`), which has put the moment's whole plan on
//! the record itself before its first item leaves, and takes its items off through
//! [`unschedule_on_the_record`] (reflow2's `delete_schedule_edge_on_the_record`). The rule asks that the latest
//! snapshot hold the plan as it stands, so a close that moves three items would pass it for the first and be
//! refused for the second, the plan having moved since its snapshot.

use schema::names;
use std::cell::RefCell;
use std::collections::BTreeSet;

use serde::Deserialize;

use graph::{Batch, GraphError, Link, Reader, Record, Value, WriterFacts};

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
pub type Plan = BTreeSet<(String, String, String)>;

/// A claim's modality, `expected` when it states none (reflow2's `modality_of`).
fn modality_of(modality: Option<&str>) -> String {
    modality.unwrap_or("expected").to_string()
}

/// Every SCHEDULED_FOR pointing at `target_id` now; a link from an id no record holds is passed over (reflow2's
/// `live_schedule`). `arrival_delta` reads it too, so the plan a delete is held to and the plan the report reads are
/// one reading.
pub fn live_plan<R: Reader + ?Sized>(reader: &R, target_id: &str) -> Result<Plan, GraphError> {
    let links: Vec<graph::Link> = reader
        .links_in(target_id, Some(names::link::SCHEDULED_FOR))?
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
/// that keeps no links holds an empty plan. The failure is the words of a kept list that does not parse.
pub fn snapshot_plan(snapshot: &Record) -> Result<Plan, String> {
    let Some(edges) = snapshot.properties.get("edges").and_then(Value::as_str) else {
        return Ok(Plan::new());
    };
    let kept: Vec<Kept> =
        serde_json::from_str(edges).map_err(|e| format!("parse snapshot edges: {e}"))?;
    Ok(kept
        .into_iter()
        .filter(|k| k.direction == "in" && k.edge_type == names::link::SCHEDULED_FOR)
        .map(|k| {
            let modality = modality_of(k.properties.get("modality").and_then(|v| v.as_str()));
            (k.other_type, k.other_id, modality)
        })
        .collect())
}

/// Whether the plan for `target_id` is on the record: it has none, or its latest snapshot holds it as it stands
/// (reflow2's `schedule_is_recorded`).
pub(crate) fn plan_is_recorded<R: Reader + ?Sized>(
    reader: &R,
    target_id: &str,
) -> Result<bool, Refused> {
    let live = live_plan(reader, target_id)?;
    if live.is_empty() {
        return Ok(true);
    }
    let snapshots = snapshots_of(reader, target_id)?;
    let Some(latest) = snapshots.last() else {
        return Ok(false);
    };
    Ok(snapshot_plan(latest).map_err(Refused::Failure)? == live)
}

/// The name of the rule that keeps a delete from losing a plan nobody recorded, at both points it is registered.
pub(crate) const PLAN_RULE: &str = "a delete does not lose a plan that is not on the record";

/// reflow2's words for an edit that would destroy part of the plan for `target_id` nobody has recorded; `what` says
/// what the edit is (reflow2's `guard_schedule_loss`).
fn plan_lost(target_id: &str, what: &str) -> String {
    format!(
        "Validation error on SCHEDULED_FOR.modality: the plan for '{target_id}' is not on the record, so {what} \
         would destroy it silently. Call snapshot_before_change against '{target_id}' first (filed in an epoch that \
         has ARRIVED, taking '{target_id}' as its target) — that snapshots every schedule edge pointing at it, and \
         then the plan may move."
    )
}

/// Refuse a delete that would destroy part of a plan nobody has recorded (reflow2's `guard_schedule_loss`). Adding
/// to a plan is not guarded: it loses no earlier claim.
fn guard_plan_loss(batch: &Batch, target_id: &str, what: &str) -> Result<(), GraphError> {
    match plan_is_recorded(batch, target_id) {
        Ok(true) => Ok(()),
        Ok(false) => Err(GraphError::refused(plan_lost(target_id, what))),
        Err(Refused::Refusal(words)) => Err(GraphError::refused(words)),
        Err(Refused::Failure(words)) => Err(GraphError::Storage(words)),
    }
}

thread_local! {
    /// The moment a close is taking an item off, for as long as that one delete runs: the close has put the moment's
    /// plan on the record, so [`check_unscheduling`] lets the item go. A registered rule is handed the batch, the
    /// link and the writer's facts and nothing of its caller, and the rule and this delete run one inside the other
    /// on one thread, so the unit tells its own rule here. Nothing else sets it.
    static CLOSING: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Clears [`CLOSING`] when the delete it was set for is over, however it ended.
struct Vouched;

impl Drop for Vouched {
    fn drop(&mut self) {
        CLOSING.with(|c| c.borrow_mut().take());
    }
}

/// Take one SCHEDULED_FOR off the moment `target_id` without asking whether its plan is on the record, for a
/// caller that has just put the whole plan there itself (reflow2's `delete_schedule_edge_on_the_record`): a close,
/// which checks every answer first, files the plan's snapshot or finds it filed, and only then lets its items go.
/// Every other rule on the link's delete still runs. Answers whether the link was there.
pub(crate) fn unschedule_on_the_record(
    batch: &mut Batch,
    item_id: &str,
    target_id: &str,
) -> Result<bool, GraphError> {
    CLOSING.with(|c| *c.borrow_mut() = Some(target_id.to_string()));
    let _vouched = Vouched;
    batch.delete_link(names::link::SCHEDULED_FOR, item_id, target_id)
}

/// Before a SCHEDULED_FOR is deleted on its own (reflow2's core `delete_edge`): un-scheduling an item from a moment
/// whose plan is not on the record is refused. A close's own delete is let through
/// ([`unschedule_on_the_record`]).
pub(crate) fn check_unscheduling(
    batch: &Batch,
    link: &Link,
    _: &WriterFacts,
) -> Result<(), GraphError> {
    if CLOSING.with(|c| c.borrow().as_deref() == Some(link.to.as_str())) {
        return Ok(());
    }
    guard_plan_loss(
        batch,
        &link.to,
        &format!("un-scheduling '{}' from it", link.from),
    )
}

/// Before a record that may take part in a plan is deleted, with its links (reflow2's core `delete_node`): each
/// moment it is scheduled for, in turn, and then itself, when it is a moment something is scheduled for.
pub(crate) fn check_record_deletion(batch: &Batch, record: &Record) -> Result<(), GraphError> {
    let id = &record.id;
    let scheduled_for: Vec<Link> = batch
        .links_out(id, Some(names::link::SCHEDULED_FOR))?
        .collect::<Result<_, _>>()?;
    for link in scheduled_for {
        guard_plan_loss(
            batch,
            &link.to,
            &format!("deleting '{id}', which is scheduled for it"),
        )?;
    }
    if let Some(first) = batch.links_in(id, Some(names::link::SCHEDULED_FOR))?.next() {
        first?;
        guard_plan_loss(batch, id, &format!("deleting '{id}' itself"))?;
    }
    Ok(())
}

/// The record types at either end of a SCHEDULED_FOR, as the schema declares them: the types whose deletion
/// [`check_record_deletion`] guards. An end the schema leaves open to any type would make it every type.
pub(crate) fn planned_types() -> Vec<String> {
    let schema = schema::the_schema();
    let Some(link) = schema.link_type(names::link::SCHEDULED_FOR) else {
        return Vec::new();
    };
    let named: BTreeSet<String> = [&link.from, &link.to]
        .into_iter()
        .flat_map(|ends| ends.names().iter().cloned())
        .collect();
    if named.contains(schema::Ends::WILDCARD) {
        return schema.record_types().map(str::to_string).collect();
    }
    named.into_iter().collect()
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
    if !matches!(
        target_type.as_str(),
        names::record::DESIGN_EPOCH | names::record::RELEASE
    ) {
        return Err(Refused::Refusal(format!(
            "Validation error on {target_type}.SCHEDULED_FOR.to: a schedule points at a moment, so '{target_type}' \
             cannot be one: use a DesignEpoch for the time axis or a Release for the capability-increment axis."
        )));
    }
    let existing = batch.link(names::link::SCHEDULED_FOR, &a.item_id, &a.target_id)?;
    if let Some(existing) = &existing {
        let had = modality_of(existing.properties.get("modality").and_then(Value::as_str));
        if had != modality && !plan_is_recorded(&*batch, &a.target_id)? {
            return Err(Refused::Refusal(plan_lost(
                &a.target_id,
                &format!("changing '{}' from `{had}` to `{modality}`", a.item_id),
            )));
        }
    }
    let mut properties = existing.map(|l| l.properties).unwrap_or_default();
    properties.insert("modality".into(), Value::String(modality.clone()));
    if let Some(at) = a.recorded_at {
        properties.insert("recorded_at".into(), Value::String(at));
    }
    batch.put_link(
        names::link::SCHEDULED_FOR,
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

    /// A delete that would lose a plan nobody recorded is refused in reflow2's three wordings; once the plan is on
    /// the record, a moment with two items scheduled for it is deleted whole, its links going with it.
    #[test]
    fn a_delete_loses_no_plan_that_is_not_on_the_record() {
        let d = graph::Design::in_memory(schema::the_schema(), "0123456789abcdef", "test").unwrap();
        crate::register_rules(&d).unwrap();
        let mut b = batch(&d);
        for (id, name) in [("req:a", "A"), ("req:b", "B")] {
            b.put_record(
                "Requirement",
                id,
                graph::props! {"name" => name, "statement" => name},
                graph::Expect::New,
            )
            .unwrap();
        }
        b.put_record(
            "DesignEpoch",
            "ep:a",
            graph::props! {"name" => "E", "epoch_type" => "milestone"},
            graph::Expect::New,
        )
        .unwrap();
        for item in ["req:a", "req:b"] {
            schedule_for(&mut b, scheduled(item, "ep:a", None)).unwrap();
        }
        let refused = |e: GraphError| match e {
            GraphError::RefusedByRule { message } => message,
            other => panic!("not refused by a rule: {other:?}"),
        };
        let so = |what: &str| {
            format!(
                "Validation error on SCHEDULED_FOR.modality: the plan for 'ep:a' is not on the record, so {what} \
                 would destroy it silently. Call snapshot_before_change against 'ep:a' first (filed in an epoch \
                 that has ARRIVED, taking 'ep:a' as its target) — that snapshots every schedule edge pointing at \
                 it, and then the plan may move."
            )
        };
        assert_eq!(
            refused(b.delete_link("SCHEDULED_FOR", "req:a", "ep:a").unwrap_err()),
            so("un-scheduling 'req:a' from it")
        );
        assert_eq!(
            refused(b.delete_record("Requirement", "req:a").unwrap_err()),
            so("deleting 'req:a', which is scheduled for it")
        );
        assert_eq!(
            refused(b.delete_record("DesignEpoch", "ep:a").unwrap_err()),
            so("deleting 'ep:a' itself")
        );
        assert!(b.link("SCHEDULED_FOR", "req:a", "ep:a").unwrap().is_some());

        let state = b.record("DesignEpoch", "ep:a").unwrap().unwrap().properties;
        snapshot_state(&mut b, "ep:a", "DesignEpoch", "ep:a", &state).unwrap();
        assert!(b.delete_record("DesignEpoch", "ep:a").unwrap());
        assert!(b.link("SCHEDULED_FOR", "req:b", "ep:a").unwrap().is_none());
        // A record no plan names is deleted as before.
        assert!(b.delete_record("Requirement", "req:a").unwrap());
        b.discard();
        assert_eq!(
            planned_types(),
            [
                "Capability",
                "Decision",
                "DesignEpoch",
                "Question",
                "Release",
                "Requirement",
                "Verification"
            ]
        );
    }
}
