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
//! A moment an accepted decision has withdrawn takes no claim, new or changed (the owner's word of 2026-12-25): what is
//! withdrawn counts in no report, so the work would be owed nowhere. That is a rule too, run before a link is put, so
//! `create_edge` meets it as a tool of the plan does. An import does not: a design's own history holds claims on
//! moments withdrawn since, and comes back whole.
//!
//! Several items leave one moment through [`take_off_a_recorded_plan`], which is how a close takes its items off
//! (reflow2's `delete_schedule_edge_on_the_record`). The rule asks that the latest snapshot hold the plan as it stands, so
//! three items taken off one by one would pass it for the first and be refused for the second, the plan having moved since
//! its snapshot. So the function asks once, before the first leaves, that the whole plan is on the record.

use schema::names;
use std::cell::RefCell;
use std::collections::BTreeSet;

use serde::Deserialize;

use graph::{GraphError, Link, LinkPut, Reader, Record, Value, Writer, WriterFacts};

use super::govern::resolved;
use super::link_tools::Linked;
use crate::Refused;
use crate::common::keep_prior::snapshots_of;
use crate::common::near_match::{withdrawing, withdrawn};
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

/// The modality of the claim a SCHEDULED_FOR link makes, `expected` when it states none.
pub fn modality_of_claim(claim: &graph::Link) -> String {
    modality_of(claim.properties.get("modality").and_then(Value::as_str))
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
        let modality = modality_of_claim(&link);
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
pub fn plan_is_recorded<R: Reader + ?Sized>(reader: &R, target_id: &str) -> Result<bool, Refused> {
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
fn guard_plan_loss(batch: &dyn Writer, target_id: &str, what: &str) -> Result<(), GraphError> {
    match plan_is_recorded(batch, target_id) {
        Ok(true) => Ok(()),
        Ok(false) => Err(GraphError::refused(plan_lost(target_id, what))),
        Err(Refused::Refusal(words)) => Err(GraphError::refused(words)),
        Err(Refused::Failure(words)) => Err(GraphError::Storage(words)),
    }
}

thread_local! {
    /// The moment [`take_off_a_recorded_plan`] is taking items off, for as long as its deletes run: it has seen the
    /// moment's whole plan on the record, so [`check_unscheduling`] lets them go. A registered rule is handed the batch,
    /// the link and the writer's facts and nothing of its caller, and the rule and these deletes run one inside the other
    /// on one thread, so the unit tells its own rule here. Nothing else sets it.
    static LEAVING: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Clears [`LEAVING`] when the deletes it was set for are over, however they ended.
struct Vouched;

impl Drop for Vouched {
    fn drop(&mut self) {
        LEAVING.with(|c| c.borrow_mut().take());
    }
}

/// Take `items` off the moment `target_id`, whose whole plan must be on the record: one of its snapshots holds it as it
/// stands, whichever epoch that one is filed in. While none does it is refused in the plan's rule's words and nothing is
/// taken off. Every other rule on a link's delete still runs. An item that is not scheduled for the moment is passed over.
pub fn take_off_a_recorded_plan(
    batch: &mut dyn Writer,
    target_id: &str,
    items: &[&str],
) -> Result<(), Refused> {
    let live = live_plan(&*batch, target_id)?;
    let mut recorded = live.is_empty();
    // The newest first: a close has just found or filed the one that holds it.
    for snapshot in snapshots_of(&*batch, target_id)?.iter().rev() {
        if recorded {
            break;
        }
        recorded = snapshot_plan(snapshot).map_err(Refused::Failure)? == live;
    }
    if !recorded {
        let named: Vec<String> = items.iter().map(|item| format!("'{item}'")).collect();
        let what = format!("un-scheduling {} from it", named.join(", "));
        return Err(Refused::Refusal(plan_lost(target_id, &what)));
    }
    LEAVING.with(|c| *c.borrow_mut() = Some(target_id.to_string()));
    let _vouched = Vouched;
    for item in items {
        batch.delete_link(names::link::SCHEDULED_FOR, item, target_id)?;
    }
    Ok(())
}

/// Before a SCHEDULED_FOR is deleted on its own (reflow2's core `delete_edge`): un-scheduling an item from a moment
/// whose plan is not on the record is refused. The deletes of [`take_off_a_recorded_plan`],
/// which has asked that of the whole plan, are let through.
pub(crate) fn check_unscheduling(
    batch: &dyn Writer,
    link: &Link,
    _: &WriterFacts,
) -> Result<(), GraphError> {
    if LEAVING.with(|c| c.borrow().as_deref() == Some(link.to.as_str())) {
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
pub(crate) fn check_record_deletion(batch: &dyn Writer, record: &Record) -> Result<(), GraphError> {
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

/// The accepted decisions that have withdrawn the moment `id`, as a refusal names them; none while it stands.
pub fn moment_withdrawn_by<R: Reader + ?Sized>(
    reader: &R,
    id: &str,
) -> Result<Option<String>, GraphError> {
    let by = withdrawing(reader, id)?;
    let named: Vec<String> = by.iter().map(|d| format!("'{d}'")).collect();
    Ok((!named.is_empty()).then(|| named.join(", ")))
}

/// The name of the rule that a withdrawn moment takes no claim.
pub(crate) const STANDS_RULE: &str = "nothing is scheduled for a moment that was withdrawn";

/// Before a SCHEDULED_FOR is put: one to a moment an accepted decision has withdrawn is refused, with who withdrew it,
/// unless it says again the claim that is there.
pub(crate) fn check_scheduling(batch: &dyn Writer, put: &LinkPut<'_>) -> Result<(), GraphError> {
    let claims = |l: &Link| modality_of(l.properties.get("modality").and_then(Value::as_str));
    let (item, target) = (put.link.from.as_str(), put.link.to.as_str());
    let had = batch.link(names::link::SCHEDULED_FOR, item, target)?;
    if had.is_some_and(|had| claims(&had) == claims(put.link)) {
        return Ok(());
    }
    let Some(by) = moment_withdrawn_by(batch, target)? else {
        return Ok(());
    };
    Err(GraphError::refused(format!(
        "Validation error on SCHEDULED_FOR.to: '{target}' was withdrawn by the accepted decision(s) {by}, and what is \
         withdrawn counts in no report, so '{item}' would be owed nowhere: nothing was scheduled. Schedule it for a \
         moment that stands; or, if '{target}' is wanted after all, take the withdrawal back first: record in a new \
         decision whatever else {by} decided that still holds, and move {by} to `superseded` with \
         set_decision_status."
    )))
}

/// Schedule an item for a moment (reflow2's `schedule_for_on` over `schedule_for`): the moment's type is resolved
/// first, then the item's; the modality is `expected` unless given.
pub fn schedule_for(batch: &mut dyn Writer, a: ScheduleFor) -> Result<Linked, Refused> {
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

/// The status a record reads when the owner's word has accepted it.
const ACCEPTED: &str = "accepted";

/// The status an open increment reads.
const PLANNED: &str = "planned";

/// How many open increments a refusal of [`schedule_accepted`] names.
const OPEN_NAMED: usize = 10;

/// Schedule a record the call leaves accepted for the open increment `epoch_id`: what `scheduled_for` asks on the
/// four tools that accept a requirement or a decision (interface 10, section 11; detailed design 6, "Accepting
/// into an increment"). reflow2 0.105.0 has none of it. The handler asks it in the batch of the accept, after the
/// accepting unit has answered, so a refusal here leaves the accept unwritten too.
///
/// The record must read `accepted` as the batch holds it, and the id must be a DesignEpoch that reads `planned`:
/// an increment that arrived or was closed is not one to send work to, and a Release is scheduled for through
/// [`schedule_for`] as before. A claim on that increment that is already there is left as it is, its modality
/// included. Otherwise the link is written by [`schedule_for`], the one place a SCHEDULED_FOR link is written,
/// with the modality that function gives a claim that states none. A claim the record holds on another moment is
/// not touched: the call adds one link and removes none.
pub fn schedule_accepted(
    batch: &mut dyn Writer,
    item_type: &str,
    item_id: &str,
    epoch_id: &str,
) -> Result<(), Refused> {
    let left_at = batch
        .record(item_type, item_id)?
        .and_then(|r| {
            r.properties
                .get("status")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .unwrap_or_else(|| "proposed".to_string());
    if left_at != ACCEPTED {
        return Err(Refused::Refusal(format!(
            "`scheduled_for` goes with a record this call leaves at status `accepted`, and this call leaves \
             '{item_id}' at `{left_at}`: nothing was written. Send it with `status` `accepted`, or leave \
             `scheduled_for` out."
        )));
    }
    match batch.record(names::record::DESIGN_EPOCH, epoch_id)? {
        Some(epoch) => {
            // An epoch that states no status reads `arrived`, as everywhere.
            let reads = epoch
                .properties
                .get("status")
                .and_then(Value::as_str)
                .unwrap_or("arrived");
            if reads != PLANNED {
                return Err(Refused::Refusal(format!(
                    "`scheduled_for` names '{epoch_id}', which reads `{reads}`, and a record is scheduled this way \
                     only for an open increment (`planned`): nothing was written. {}",
                    open_named(&*batch)?
                )));
            }
            if let Some(by) = moment_withdrawn_by(&*batch, epoch_id)? {
                return Err(Refused::Refusal(format!(
                    "`scheduled_for` names '{epoch_id}', which was withdrawn by the accepted decision(s) {by}, and a \
                     record is scheduled this way only for an open increment that stands: nothing was written. {}",
                    open_named(&*batch)?
                )));
            }
        }
        None => {
            let held_as = match batch.record_by_id(epoch_id)? {
                graph::ById::Absent => None,
                graph::ById::One(record) => Some(record.record_type),
                graph::ById::Several(types) => Some(types.join(" and a ")),
            };
            let open = open_named(&*batch)?;
            return Err(Refused::Refusal(match held_as {
                None => format!(
                    "`scheduled_for` names '{epoch_id}', which is no increment of this design: nothing was \
                     written. {open}"
                ),
                Some(record_type) => format!(
                    "`scheduled_for` names '{epoch_id}', which is a {record_type} and not an increment (a \
                     DesignEpoch): nothing was written. A release is scheduled for with a `schedule_for` item of \
                     draw_edges. {open}"
                ),
            }));
        }
    }
    if batch
        .link(names::link::SCHEDULED_FOR, item_id, epoch_id)?
        .is_some()
    {
        return Ok(());
    }
    schedule_for(
        batch,
        ScheduleFor {
            item_type: Some(item_type.to_string()),
            item_id: item_id.to_string(),
            target_type: Some(names::record::DESIGN_EPOCH.to_string()),
            target_id: epoch_id.to_string(),
            modality: None,
            recorded_at: None,
        },
    )
    .map(|_| ())
}

/// The open increments the record `item_id` is scheduled for, each with its claim's modality, in order of id: those that
/// read `planned` and that no accepted decision has withdrawn.
pub(crate) fn open_claims<R: Reader + ?Sized>(
    reader: &R,
    item_id: &str,
) -> Result<Vec<(String, String)>, GraphError> {
    let claims: Vec<Link> = reader
        .links_out(item_id, Some(names::link::SCHEDULED_FOR))?
        .collect::<Result<_, _>>()?;
    let mut open = Vec::new();
    for claim in claims {
        let reads_planned = reader
            .record(names::record::DESIGN_EPOCH, &claim.to)?
            .is_some_and(|e| e.properties.get("status").and_then(Value::as_str) == Some(PLANNED));
        if reads_planned && !withdrawn(reader, &claim.to)? {
            open.push((claim.to.clone(), modality_of_claim(&claim)));
        }
    }
    open.sort();
    Ok(open)
}

/// The sentence that ends a refusal of [`schedule_accepted`]: the open increments by id, in order of id, the first
/// [`OPEN_NAMED`], or that the design holds none. One that was withdrawn is not open. One ask of the index, and one for
/// what withdraws each.
fn open_named<R: Reader + ?Sized>(reader: &R) -> Result<String, GraphError> {
    let mut ids: Vec<String> = Vec::new();
    for record in reader.records_by_property(
        names::record::DESIGN_EPOCH,
        "status",
        &Value::String(PLANNED.to_string()),
    )? {
        ids.push(record?.id);
    }
    let mut stand = Vec::with_capacity(ids.len());
    for id in ids {
        if !withdrawn(reader, &id)? {
            stand.push(id);
        }
    }
    let mut ids = stand;
    ids.sort();
    if ids.is_empty() {
        return Ok("This design holds no open increment: plan one with plan_epoch.".to_string());
    }
    let named = ids
        .iter()
        .take(OPEN_NAMED)
        .map(|id| format!("'{id}'"))
        .collect::<Vec<_>>()
        .join(", ");
    Ok(if ids.len() > OPEN_NAMED {
        format!(
            "The open increments: {named}, and {} more (loop_status lists them).",
            ids.len() - OPEN_NAMED
        )
    } else {
        format!("The open increments: {named}.")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::keep_prior::snapshot_state;
    use crate::testing::{batch, design, put, refusal};
    use graph::stand_in::StandInDesign;
    use search::stand_in::StandInSearch;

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

    /// What was withdrawn takes no claim, new or changed: an epoch and a release alike. A claim said again as it stands
    /// is left as it is, and no withdrawn increment is named among the open ones.
    #[test]
    fn a_withdrawn_moment_takes_no_claim() {
        let d = crate::testing::empty();
        crate::register_rules(&d, None).unwrap();
        put(
            &d,
            "Requirement",
            "req:a",
            &[
                ("name", "A"),
                ("statement", "A holds."),
                ("status", "accepted"),
            ],
        );
        for id in ["ep:gone", "ep:open"] {
            put(
                &d,
                "DesignEpoch",
                id,
                &[
                    ("name", id),
                    ("epoch_type", "milestone"),
                    ("status", "planned"),
                ],
            );
        }
        put(&d, "Release", "rel:gone", &[("name", "R")]);
        put(
            &d,
            "Capability",
            "cap:held",
            &[("name", "C"), ("description", "It does.")],
        );
        let mut b = batch(&d);
        schedule_for(&mut b, scheduled("cap:held", "ep:gone", None)).unwrap();
        b.commit().unwrap();
        crate::testing::withdraw(&d, "dec:no-epoch", "DesignEpoch", "ep:gone");
        crate::testing::withdraw(&d, "dec:no-release", "Release", "rel:gone");

        let mut b = batch(&d);
        for (item, to, modality, by) in [
            ("req:a", "ep:gone", None, "dec:no-epoch"),
            ("req:a", "rel:gone", None, "dec:no-release"),
        ] {
            let words = refusal(schedule_for(&mut b, scheduled(item, to, modality)));
            assert!(
                words.starts_with(&format!(
                    "Validation error on SCHEDULED_FOR.to: '{to}' was withdrawn by the accepted decision(s) '{by}', \
                     and what is withdrawn counts in no report, so '{item}' would be owed nowhere: nothing was \
                     scheduled."
                )),
                "{words}"
            );
        }
        assert!(
            b.link("SCHEDULED_FOR", "req:a", "ep:gone")
                .unwrap()
                .is_none()
        );
        // Nor does a claim there change, once its plan is on the record.
        let state = b.record("DesignEpoch", "ep:gone").unwrap().unwrap();
        snapshot_state(
            &mut b,
            "ep:gone",
            "DesignEpoch",
            "ep:gone",
            &state.properties,
        )
        .unwrap();
        let firmer = scheduled("cap:held", "ep:gone", Some("required"));
        let words = refusal(schedule_for(&mut b, firmer));
        assert!(words.contains("'ep:gone' was withdrawn by"), "{words}");
        schedule_for(&mut b, scheduled("cap:held", "ep:gone", None)).unwrap();
        assert_eq!(
            refusal(schedule_accepted(&mut b, "Requirement", "req:a", "ep:gone")),
            "`scheduled_for` names 'ep:gone', which was withdrawn by the accepted decision(s) 'dec:no-epoch', and a \
             record is scheduled this way only for an open increment that stands: nothing was written. The open \
             increments: 'ep:open'."
        );
        schedule_accepted(&mut b, "Requirement", "req:a", "ep:open").unwrap();
        b.discard();
    }

    /// A delete that would lose a plan nobody recorded is refused in reflow2's three wordings; once the plan is on
    /// the record, a moment with two items scheduled for it is deleted whole, its links going with it.
    #[test]
    fn a_delete_loses_no_plan_that_is_not_on_the_record() {
        let d = crate::testing::empty();
        crate::register_rules(&d, None).unwrap();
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

    /// A design with a requirement and a decision, each at `status`, and three epochs: one open, one arrived and
    /// one that states no status.
    fn with_an_accepted(status: &str) -> (StandInDesign, StandInSearch) {
        let (d, search) = design();
        put(
            &d,
            "Requirement",
            "req:a",
            &[("name", "A"), ("statement", "A"), ("status", status)],
        );
        put(
            &d,
            "Decision",
            "dec:a",
            &[("name", "D"), ("decision", "D"), ("status", status)],
        );
        put(
            &d,
            "DesignEpoch",
            "ep:open",
            &[
                ("name", "Open"),
                ("epoch_type", "milestone"),
                ("status", "planned"),
            ],
        );
        put(
            &d,
            "DesignEpoch",
            "ep:done",
            &[
                ("name", "Done"),
                ("epoch_type", "milestone"),
                ("status", "arrived"),
            ],
        );
        put(
            &d,
            "DesignEpoch",
            "ep:unstated",
            &[("name", "Unstated"), ("epoch_type", "milestone")],
        );
        (d, search)
    }

    /// An accepted record scheduled for an open increment holds the link `schedule_for` writes, for a requirement
    /// and for a decision; sent again it writes nothing; and a claim already there keeps its modality.
    #[test]
    fn an_accepted_record_is_scheduled_as_schedule_for_schedules_it() {
        let (d, _search) = with_an_accepted("accepted");
        let mut b = batch(&d);
        schedule_accepted(&mut b, "Requirement", "req:a", "ep:open").unwrap();
        schedule_accepted(&mut b, "Decision", "dec:a", "ep:open").unwrap();
        let link = b
            .link("SCHEDULED_FOR", "req:a", "ep:open")
            .unwrap()
            .unwrap();
        assert_eq!(
            link.properties["modality"],
            Value::String("expected".into())
        );
        assert!(!link.properties.contains_key("recorded_at"));

        // The same design, the link written by `schedule_for` itself: the two links are one.
        let (other, _others_search) = with_an_accepted("accepted");
        let mut ob = batch(&other);
        schedule_for(&mut ob, scheduled("req:a", "ep:open", None)).unwrap();
        let by_schedule_for = ob
            .link("SCHEDULED_FOR", "req:a", "ep:open")
            .unwrap()
            .unwrap();
        assert_eq!(link, by_schedule_for);
        ob.discard();

        // Sent again: nothing moves.
        schedule_accepted(&mut b, "Requirement", "req:a", "ep:open").unwrap();
        assert_eq!(
            b.link("SCHEDULED_FOR", "req:a", "ep:open")
                .unwrap()
                .unwrap()
                .properties,
            link.properties
        );
        b.discard();

        // A claim that is `required` stays `required`, and the plan is not asked to be on the record for it.
        let mut b = batch(&d);
        schedule_for(&mut b, scheduled("req:a", "ep:open", Some("required"))).unwrap();
        schedule_accepted(&mut b, "Requirement", "req:a", "ep:open").unwrap();
        assert_eq!(
            b.link("SCHEDULED_FOR", "req:a", "ep:open")
                .unwrap()
                .unwrap()
                .properties["modality"],
            Value::String("required".into())
        );
        b.discard();
    }

    /// A record already scheduled for one open increment and accepted into another holds both claims: the call
    /// adds a link and removes none (interface 10, section 11, the choice on a second claim).
    #[test]
    fn a_record_scheduled_elsewhere_keeps_that_claim_and_gains_one() {
        let (d, _search) = with_an_accepted("accepted");
        put(
            &d,
            "DesignEpoch",
            "ep:other",
            &[
                ("name", "Other"),
                ("epoch_type", "milestone"),
                ("status", "planned"),
            ],
        );
        let mut b = batch(&d);
        schedule_for(&mut b, scheduled("req:a", "ep:other", Some("required"))).unwrap();
        schedule_accepted(&mut b, "Requirement", "req:a", "ep:open").unwrap();
        let first = b
            .link("SCHEDULED_FOR", "req:a", "ep:other")
            .unwrap()
            .unwrap();
        assert_eq!(
            first.properties["modality"],
            Value::String("required".into())
        );
        let second = b
            .link("SCHEDULED_FOR", "req:a", "ep:open")
            .unwrap()
            .unwrap();
        assert_eq!(
            second.properties["modality"],
            Value::String("expected".into())
        );
        b.discard();
    }

    /// Each refusal, in the words interface 10 gives, with nothing written.
    #[test]
    fn what_cannot_be_scheduled_is_refused_with_the_open_increments_named() {
        // A record the call leaves at another status.
        let (d, _search) = with_an_accepted("proposed");
        let mut b = batch(&d);
        assert_eq!(
            refusal(schedule_accepted(&mut b, "Requirement", "req:a", "ep:open")),
            "`scheduled_for` goes with a record this call leaves at status `accepted`, and this call leaves 'req:a' \
             at `proposed`: nothing was written. Send it with `status` `accepted`, or leave `scheduled_for` out."
        );
        assert!(
            b.link("SCHEDULED_FOR", "req:a", "ep:open")
                .unwrap()
                .is_none()
        );
        b.discard();

        let (d, _search) = with_an_accepted("accepted");
        put(
            &d,
            "Release",
            "rel:one",
            &[("name", "One"), ("version", "1.0")],
        );
        let mut b = batch(&d);
        assert_eq!(
            refusal(schedule_accepted(&mut b, "Decision", "dec:a", "ep:none")),
            "`scheduled_for` names 'ep:none', which is no increment of this design: nothing was written. The open \
             increments: 'ep:open'."
        );
        assert_eq!(
            refusal(schedule_accepted(&mut b, "Decision", "dec:a", "ep:done")),
            "`scheduled_for` names 'ep:done', which reads `arrived`, and a record is scheduled this way only for \
             an open increment (`planned`): nothing was written. The open increments: 'ep:open'."
        );
        assert!(
            refusal(schedule_accepted(
                &mut b,
                "Decision",
                "dec:a",
                "ep:unstated"
            ))
            .starts_with("`scheduled_for` names 'ep:unstated', which reads `arrived`,")
        );
        assert_eq!(
            refusal(schedule_accepted(&mut b, "Decision", "dec:a", "rel:one")),
            "`scheduled_for` names 'rel:one', which is a Release and not an increment (a DesignEpoch): nothing was \
             written. A release is scheduled for with a `schedule_for` item of draw_edges. The open increments: \
             'ep:open'."
        );
        assert_eq!(
            refusal(schedule_accepted(&mut b, "Decision", "dec:a", "req:a")),
            "`scheduled_for` names 'req:a', which is a Requirement and not an increment (a DesignEpoch): nothing \
             was written. A release is scheduled for with a `schedule_for` item of draw_edges. The open \
             increments: 'ep:open'."
        );
        for target in ["ep:none", "ep:done", "ep:unstated", "rel:one", "req:a"] {
            assert!(
                b.link("SCHEDULED_FOR", "dec:a", target).unwrap().is_none(),
                "{target}"
            );
        }
        b.discard();
    }

    /// The sentence that names the open increments: none, a few in order of id, and the first ten of twelve.
    #[test]
    fn a_refusal_names_the_open_increments_none_a_few_and_the_first_ten() {
        let (d, _search) = design();
        let b = batch(&d);
        assert_eq!(
            open_named(&b).unwrap(),
            "This design holds no open increment: plan one with plan_epoch."
        );
        b.discard();
        let planned = |d: &StandInDesign, id: &str| {
            put(
                d,
                "DesignEpoch",
                id,
                &[
                    ("name", "E"),
                    ("epoch_type", "milestone"),
                    ("status", "planned"),
                ],
            );
        };
        for id in ["ep:c", "ep:a", "ep:b"] {
            planned(&d, id);
        }
        let b = batch(&d);
        assert_eq!(
            open_named(&b).unwrap(),
            "The open increments: 'ep:a', 'ep:b', 'ep:c'."
        );
        b.discard();
        for n in 0..9 {
            planned(&d, &format!("ep:d{n}"));
        }
        let b = batch(&d);
        assert_eq!(
            open_named(&b).unwrap(),
            "The open increments: 'ep:a', 'ep:b', 'ep:c', 'ep:d0', 'ep:d1', 'ep:d2', 'ep:d3', 'ep:d4', 'ep:d5', \
             'ep:d6', and 2 more (loop_status lists them)."
        );
        b.discard();
    }

    /// Several items leave a moment whose whole plan is on the record, past the rule that would refuse the second; while it
    /// is not there, or no longer as it stands, none leaves; and the rule holds again afterwards.
    #[test]
    fn items_leave_a_moment_together_only_while_its_whole_plan_is_on_the_record() {
        let d = crate::testing::empty();
        crate::register_rules(&d, None).unwrap();
        for id in ["req:a", "req:b", "req:c", "req:d"] {
            put(&d, "Requirement", id, &[("name", id), ("statement", id)]);
        }
        for id in ["ep:past", "ep:next"] {
            let said = [("name", id), ("epoch_type", "milestone")];
            put(&d, "DesignEpoch", id, &said);
        }
        let mut b = batch(&d);
        let on = |b: &graph::stand_in::StandInBatch| -> Vec<String> {
            let plan = live_plan(b, "ep:next").unwrap();
            plan.into_iter().map(|(_, id, _)| id).collect()
        };
        for id in ["req:a", "req:b", "req:c"] {
            schedule_for(&mut b, scheduled(id, "ep:next", None)).unwrap();
        }
        let leaving = ["req:a", "req:b"];
        let refused = |b: &mut graph::stand_in::StandInBatch| {
            let words = refusal(take_off_a_recorded_plan(b, "ep:next", &leaving));
            assert!(
                words.contains(
                    "the plan for 'ep:next' is not on the record, so un-scheduling 'req:a', 'req:b' from it would \
                     destroy it silently"
                ),
                "{words}"
            );
        };
        refused(&mut b);
        let next = b.record("DesignEpoch", "ep:next").unwrap().unwrap();
        snapshot_state(
            &mut b,
            "ep:past",
            "DesignEpoch",
            "ep:next",
            &next.properties,
        )
        .unwrap();
        schedule_for(&mut b, scheduled("req:d", "ep:next", None)).unwrap();
        refused(&mut b);
        assert_eq!(on(&b), ["req:a", "req:b", "req:c", "req:d"]);
        assert!(!plan_is_recorded(&b, "ep:next").unwrap());
        snapshot_state(
            &mut b,
            "ep:past",
            "DesignEpoch",
            "ep:next",
            &next.properties,
        )
        .unwrap();
        assert!(plan_is_recorded(&b, "ep:next").unwrap());
        take_off_a_recorded_plan(&mut b, "ep:next", &leaving).unwrap();
        assert_eq!(on(&b), ["req:c", "req:d"]);
        let guarded = b.delete_link("SCHEDULED_FOR", "req:c", "ep:next");
        let words = guarded.unwrap_err().to_string();
        assert!(words.contains("is not on the record"), "{words}");
    }

    /// A moment that stands is withdrawn by nobody; one that does not is said with every decision that withdrew it.
    #[test]
    fn what_has_withdrawn_a_moment_is_named_as_a_refusal_names_it() {
        let (d, _search) = design();
        let said = [("name", "Next"), ("epoch_type", "milestone")];
        put(&d, "DesignEpoch", "ep:next", &said);
        assert_eq!(moment_withdrawn_by(&batch(&d), "ep:next").unwrap(), None);
        for by in ["dec:one", "dec:two"] {
            crate::testing::withdraw(&d, by, "DesignEpoch", "ep:next");
        }
        assert_eq!(
            moment_withdrawn_by(&batch(&d), "ep:next")
                .unwrap()
                .as_deref(),
            Some("'dec:one', 'dec:two'")
        );
    }
}
