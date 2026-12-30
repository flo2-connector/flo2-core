//! `arrival_delta`: what was planned for a moment, an increment or a release, against what was delivered.
//!
//! Nothing here is stored. The plan is in the moment's snapshots and delivery is worked out from the design. The
//! baseline is the moment's first snapshot, and every later one is given as the trail of how the plan moved; with no
//! snapshot the plan never moved, so what is scheduled now is the baseline. Each item of the baseline reads
//! delivered, deferred (pointed only elsewhere now), discontinued (pointed nowhere, or a question withdrawn) or
//! outstanding (still pointed here, and not delivered: nobody has said whether it slips or drops).
//!
//! An item an accepted decision has withdrawn reads discontinued too, whatever was built for it, and says
//! `withdrawn` (the owner's word of 2026-12-23; interface 10, section 8): somebody has said that it drops. It is
//! listed, so that it does not vanish from the plan; it is owed nothing, so it is no missed obligation and nothing
//! a close must answer for; and it is not counted as delivered or as required, so what is left decides whether the
//! moment is done. A requirement marked `dropped` reads the same, and says `dropped` in place of it.
//!
//! Drawn from reflow2 0.105.0's `temporal.rs` (`arrival_delta`, `scheduled_item`, `item_is_delivered`), with its
//! words. The plans are read by `kinds`' two readers, the ones a delete of a schedule is held to. One note points to
//! a tool flo2-core does not keep (`set_capability_delivery`); it names `create_node` with the field, as the
//! finding on an undeclared standard names `create_node` for its record (interface 10, rule 7 and section 8). A
//! requirement a step of reasoning concludes is delivered by the step's rule.
//!
//! [`unfinished_items`] is the same reading asked of one increment for `close_increment` (reflow2's
//! `unfinished_items` in `close_increment.rs`): what a close must answer for. `kinds` closes the increment and may
//! not use this module, so the handler asks here and hands the answer over.

use schema::names;
use std::collections::BTreeSet;

use checks::ChecksError;
use checks::delivered::{NotWanted, Reads, ReadsDelivery};
use graph::Reader;
use kinds::epoch::is_closed_status;
use kinds::typed_links::schedule::{Plan, snapshot_plan};
use serde::Serialize;
use views::Kept;

use crate::below::Below;
use crate::close::Unfinished;
use crate::reads::{out_of, text, type_holding};
use crate::step::{check_passes, decision_is_done, is_set_down};

/// What became of one scheduled item (reflow2's `ScheduleOutcome`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case", tag = "outcome")]
pub enum ScheduleOutcome {
    /// The plan held.
    Delivered,
    /// Still intended; where it is due now.
    Deferred {
        /// The moments it is now due at, in order of id.
        now_due_at: Vec<String>,
    },
    /// No longer scheduled anywhere, a question withdrawn, an item an accepted decision has withdrawn, or a
    /// requirement marked `dropped`.
    Discontinued,
    /// Still pointed at this moment, and not delivered.
    Outstanding,
}

/// One item on a schedule, with what became of it (reflow2's `ScheduledItem`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScheduledItem {
    /// The item's type.
    pub item_type: String,
    /// The item.
    pub item_id: String,
    /// `expected` (a plan) or `required` (an obligation).
    pub modality: String,
    /// What became of it.
    #[serde(flatten)]
    pub outcome: ScheduleOutcome,
    /// Whether an accepted decision has withdrawn it, which is why it reads discontinued. flo2-core's own (interface 10,
    /// section 11), and absent when it stands.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub withdrawn: bool,
    /// Whether it is a requirement marked `dropped`, and not withdrawn, which is why it reads discontinued.
    /// flo2-core's own too, and absent when it is not.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub dropped: bool,
}

impl ScheduledItem {
    /// Whether it is still wanted: neither withdrawn nor dropped.
    fn stands(&self) -> bool {
        !self.withdrawn && !self.dropped
    }
}

/// One recorded state of a plan (reflow2's `PlanRevision`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlanRevision {
    /// The snapshot it was read from.
    pub snapshot_id: String,
    /// The epoch the snapshot is pinned to.
    pub recorded_in_epoch: Option<String>,
    /// The items scheduled then, as type and id, in order.
    pub items: Vec<(String, String)>,
}

/// Where the baseline came from (reflow2's `BaselineSource`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case", tag = "baseline")]
pub enum BaselineSource {
    /// The moment's first snapshot.
    FirstSnapshot {
        /// Which.
        snapshot_id: String,
    },
    /// No snapshot: what is scheduled now.
    LiveEdges,
}

/// The planned against the delivered (reflow2's `ArrivalDelta`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ArrivalDelta {
    /// `DesignEpoch` or `Release`.
    pub target_type: String,
    /// The moment.
    pub target_id: String,
    /// Its status.
    pub status: Option<String>,
    /// Where the baseline came from.
    #[serde(flatten)]
    pub baseline: BaselineSource,
    /// The baseline's items, with what became of each.
    pub items: Vec<ScheduledItem>,
    /// What was scheduled here after the baseline was taken.
    pub added_after_baseline: Vec<ScheduledItem>,
    /// Every recorded state of the plan, oldest first.
    pub movement: Vec<PlanRevision>,
    /// The `required` items not delivered, but for the withdrawn and the dropped.
    pub missed_obligations: Vec<String>,
    /// How many items that stand are `required` at all.
    pub required_count: usize,
    /// Every `required` item is delivered, and there is at least one.
    pub ready_to_cut: bool,
    /// What this reading cannot see, said.
    pub notes: Vec<String>,
}

fn failed(why: String) -> ChecksError {
    ChecksError::Failed {
        check: "arrival_delta",
        why,
    }
}

/// The delta for the moment `target_id`, a record of `target_type` the caller found (reflow2's `arrival_delta`,
/// after its two refusals).
pub fn arrival_delta<B: Below>(
    view: &dyn Reader,
    kept: &dyn Kept,
    target_type: &str,
    target_id: &str,
) -> Result<ArrivalDelta, ChecksError> {
    let deliveries = &*B::delivery(view, Some(kept));
    let mut notes: Vec<String> = Vec::new();
    let status = view
        .record(target_type, target_id)?
        .and_then(|n| text(&n.properties, "status").map(str::to_string));
    if status.as_deref() == Some("planned") {
        notes.push(format!(
            "'{target_id}' has not arrived yet — this is a forecast against the plan as it stands, not a delta. \
             Nothing has been missed until the moment passes."
        ));
    }
    match status.as_deref() {
        Some("deferred") => notes.push(format!(
            "'{target_id}' was DEFERRED by its owner: still meant, later. It has not arrived, so what stays with \
             it is a forecast, not a miss; an item that moved reads deferred to where it went."
        )),
        Some(how @ ("dropped" | "superseded")) => notes.push(format!(
            "'{target_id}' was closed as `{how}` by its owner without arriving. Every item unfinished at the \
             close was moved (it reads deferred, with where it went) or dropped from it (discontinued here, its \
             own status untouched); the close's ChangeEvent gives each one's reason."
        )),
        _ => {}
    }

    let snapshots = B::snapshots_of(view, target_id)?;
    let mut movement = Vec::new();
    let mut first: Option<Plan> = None;
    for snap in &snapshots {
        let plan = snapshot_plan(snap).map_err(failed)?;
        let items: BTreeSet<(String, String)> = plan
            .iter()
            .map(|(t, i, _)| (t.clone(), i.clone()))
            .collect();
        movement.push(PlanRevision {
            snapshot_id: snap.id.clone(),
            recorded_in_epoch: out_of(view, &snap.id, names::link::AT_EPOCH)?
                .into_iter()
                .next()
                .map(|l| l.to),
            items: items.into_iter().collect(),
        });
        if first.is_none() {
            first = Some(plan);
        }
    }

    let live = B::plan_of(view, target_id)?;
    let (baseline, baseline_source) = match (first, snapshots.first()) {
        (Some(plan), Some(snap)) => (
            plan,
            BaselineSource::FirstSnapshot {
                snapshot_id: snap.id.clone(),
            },
        ),
        _ => (live.clone(), BaselineSource::LiveEdges),
    };
    if baseline.is_empty() && movement.iter().any(|r| !r.items.is_empty()) {
        notes.push(
            "the baseline snapshot captured an EMPTY plan, so everything scheduled since reads as added after it. \
             The first snapshot was taken before this plan was written, not after — read the movement trail \
             rather than the headline."
                .to_string(),
        );
    }

    let baselined: BTreeSet<&String> = baseline.iter().map(|(_, id, _)| id).collect();
    let mut items = Vec::new();
    for (item_type, item_id, modality) in &baseline {
        items.push(scheduled_item(
            deliveries,
            view,
            (target_id, item_type, item_id),
            modality,
        )?);
    }
    let mut added_after_baseline = Vec::new();
    for (item_type, item_id, modality) in &live {
        if !baselined.contains(item_id) {
            added_after_baseline.push(scheduled_item(
                deliveries,
                view,
                (target_id, item_type, item_id),
                modality,
            )?);
        }
    }

    let closed_unarrived = status.as_deref().is_some_and(is_closed_status);
    let every = || items.iter().chain(added_after_baseline.iter());
    let missed_obligations: Vec<String> = every()
        .filter(|i| i.modality == "required" && i.stands())
        .filter(|i| i.outcome != ScheduleOutcome::Delivered)
        .filter(|i| !closed_unarrived || i.outcome == ScheduleOutcome::Outstanding)
        .map(|i| i.item_id.clone())
        .collect();
    let required = |which: fn(&ScheduledItem) -> bool| {
        every()
            .filter(|i| i.modality == "required" && which(i))
            .count()
    };
    let required_count = required(ScheduledItem::stands);
    let (required_withdrawn, required_dropped) =
        (required(|i| i.withdrawn), required(|i| i.dropped));
    let ids = |which: fn(&ScheduledItem) -> bool| -> Vec<&str> {
        every()
            .filter(|i| which(i))
            .map(|i| i.item_id.as_str())
            .collect()
    };
    for (gone, how) in [
        (ids(|i| i.withdrawn), "withdrawn by an accepted decision"),
        (ids(|i| i.dropped), "marked `dropped`"),
    ] {
        if gone.is_empty() {
            continue;
        }
        notes.push(format!(
            "{} item(s) scheduled for '{target_id}' were {how}: {}. Each reads \
             `discontinued`, whatever was built for it, and is owed nothing: it is counted neither in \
             `required_count` nor in `missed_obligations`.",
            gone.len(),
            gone.join(", ")
        ));
    }

    let mut checked_but_unbuilt: Vec<&str> = Vec::new();
    for i in &items {
        if i.outcome == ScheduleOutcome::Outstanding
            && i.item_type == names::record::CAPABILITY
            && deliveries.is_checked_somewhere(&i.item_id)?
            && !deliveries.is_built(&i.item_id)?
        {
            checked_but_unbuilt.push(i.item_id.as_str());
        }
    }
    if !checked_but_unbuilt.is_empty() {
        notes.push(format!(
            "{} outstanding item(s) have a PASSING CHECK but nothing on disk realizing them: {}. If the \
             deliverable was a change to the DESIGN rather than a file — a re-decomposition, a retirement, a \
             governance ruling — say so with create_node (type `Capability`, that id, `props` \
             `{{\"delivery\": \"model\"}}`) and delivery is computed from the check alone. If it is simply unbuilt, `outstanding` is correct and this note is \
             not for you.",
            checked_but_unbuilt.len(),
            checked_but_unbuilt.join(", ")
        ));
    }

    let ready_to_cut = missed_obligations.is_empty() && required_count > 0;
    if required_count == 0 && required_withdrawn + required_dropped > 0 {
        let gone = match (required_withdrawn, required_dropped) {
            (_, 0) => "withdrawn",
            (0, _) => "dropped",
            _ => "withdrawn or dropped",
        };
        notes.push(format!(
            "everything scheduled `required` for '{target_id}' was {gone}, so there is no obligation left to miss \
             and it is NOT ready to cut. Say what must ship for it to mean anything, or close it."
        ));
    } else if required_count == 0 {
        notes.push(format!(
            "nothing is scheduled `required` for '{target_id}', so there is no obligation to miss and it is NOT \
             ready to cut. An increment that promises nothing has not been scoped; say what must ship for it to \
             mean anything."
        ));
    }

    Ok(ArrivalDelta {
        target_type: target_type.to_string(),
        target_id: target_id.to_string(),
        status,
        baseline: baseline_source,
        items,
        added_after_baseline,
        movement,
        missed_obligations,
        required_count,
        ready_to_cut,
        notes,
    })
}

/// A question's status, `asked` when it states none.
fn question_status(view: &dyn Reader, id: &str) -> Result<String, ChecksError> {
    Ok(view
        .record(names::record::QUESTION, id)?
        .and_then(|q| text(&q.properties, "status").map(str::to_string))
        .unwrap_or_else(|| "asked".to_string()))
}

/// Whether the question was withdrawn by its status.
pub(crate) fn is_withdrawn_question(view: &dyn Reader, id: &str) -> Result<bool, ChecksError> {
    Ok(question_status(view, id)? == "withdrawn")
}

/// Whether the item is delivered: a requirement by the delivery line; a capability checked, and built or declared
/// delivered by the design change itself; a question answered (reflow2's `item_is_delivered`). A check that passes and a
/// decision that is done for the moment it is scheduled for are flo2-core's own ([`super::step`]); reflow2 reads neither
/// as delivered. It is asked of an item that stands: whoever asks has read first that it was neither withdrawn nor
/// dropped.
pub(crate) fn item_is_delivered(
    deliveries: &dyn ReadsDelivery,
    view: &dyn Reader,
    (target_id, item_type, item_id): (&str, &str, &str),
) -> Result<bool, ChecksError> {
    Ok(match item_type {
        names::record::REQUIREMENT => matches!(deliveries.standing(item_id)?, Reads::Delivered(_)),
        names::record::CAPABILITY => {
            deliveries.is_checked_somewhere(item_id)?
                && (view
                    .record(names::record::CAPABILITY, item_id)?
                    .is_some_and(|c| text(&c.properties, "delivery") == Some("model"))
                    || deliveries.is_built(item_id)?)
        }
        names::record::QUESTION => question_status(view, item_id)? == "answered",
        names::record::VERIFICATION => check_passes(view, item_id)?,
        names::record::DECISION => decision_is_done(deliveries, view, item_id, target_id)?,
        _ => false,
    })
}

/// One scheduled item's outcome; delivery wins over everything (reflow2's `scheduled_item`) but a withdrawal, and
/// the `dropped` of a requirement.
pub(crate) fn scheduled_item(
    deliveries: &dyn ReadsDelivery,
    view: &dyn Reader,
    (target_id, item_type, item_id): (&str, &str, &str),
    modality: &str,
) -> Result<ScheduledItem, ChecksError> {
    let not_wanted = deliveries.item_not_wanted(item_type, item_id)?;
    let outcome = if not_wanted.is_some() {
        ScheduleOutcome::Discontinued
    } else if item_is_delivered(deliveries, view, (target_id, item_type, item_id))? {
        ScheduleOutcome::Delivered
    } else if (item_type == names::record::QUESTION && is_withdrawn_question(view, item_id)?)
        || (item_type == names::record::DECISION && is_set_down(view, item_id)?)
    {
        ScheduleOutcome::Discontinued
    } else {
        let mut elsewhere: Vec<String> = out_of(view, item_id, names::link::SCHEDULED_FOR)?
            .into_iter()
            .map(|l| l.to)
            .collect();
        elsewhere.sort();
        if elsewhere.iter().any(|t| t == target_id) {
            ScheduleOutcome::Outstanding
        } else {
            // An item moved to a moment that was withdrawn is due nowhere (the owner's word of 2026-12-23).
            let mut now_due_at = Vec::new();
            for moment in elsewhere {
                if !deliveries.is_withdrawn(&moment)? {
                    now_due_at.push(moment);
                }
            }
            match now_due_at.is_empty() {
                true => ScheduleOutcome::Discontinued,
                false => ScheduleOutcome::Deferred { now_due_at },
            }
        }
    };
    Ok(ScheduledItem {
        item_type: item_type.to_string(),
        item_id: item_id.to_string(),
        modality: modality.to_string(),
        outcome,
        withdrawn: not_wanted == Some(NotWanted::Withdrawn),
        dropped: not_wanted == Some(NotWanted::Dropped),
    })
}

/// What is scheduled for the increment `epoch_id` now and not finished (reflow2's `unfinished_items`): each item
/// `arrival_delta` would read outstanding, as its type, its id and its claim's modality, with how many need no
/// answer because they are delivered, were withdrawn or were dropped. The reading `arrival_delta` and the open
/// increments make, never a second working-out of delivery.
pub fn unfinished_items<B: Below>(
    view: &dyn Reader,
    epoch_id: &str,
) -> Result<Unfinished, ChecksError> {
    unfinished_by::<B>(&*B::delivery(view, None), view, epoch_id)
}

/// [`unfinished_items`], by a reading of delivery already begun.
pub(crate) fn unfinished_by<B: Below>(
    deliveries: &dyn ReadsDelivery,
    view: &dyn Reader,
    epoch_id: &str,
) -> Result<Unfinished, ChecksError> {
    let mut unfinished = Unfinished::default();
    for (item_type, item_id, modality) in &B::plan_of(view, epoch_id)? {
        let item = scheduled_item(deliveries, view, (epoch_id, item_type, item_id), modality)?;
        match item.outcome {
            ScheduleOutcome::Delivered => unfinished.delivered += 1,
            ScheduleOutcome::Discontinued if item.dropped => {
                unfinished.dropped.insert(item_id.clone());
            }
            ScheduleOutcome::Discontinued => {
                unfinished.withdrawn += 1;
                if item.withdrawn {
                    unfinished.by_a_decision.insert(item_id.clone());
                }
            }
            _ => {
                if item_type == names::record::REQUIREMENT
                    && deliveries.standing(item_id)? == Reads::NotSaid
                {
                    unfinished.not_said.push(item_id.clone());
                }
                let ask = match item_type.as_str() {
                    names::record::REQUIREMENT => deliveries.to_ask_whether_built(item_id)?,
                    names::record::CAPABILITY => deliveries
                        .is_asked_whether_built(item_id)?
                        .then(|| item_id.clone())
                        .into_iter()
                        .collect(),
                    _ => Vec::new(),
                };
                if !ask.is_empty() {
                    unfinished.whether_built.insert(item_id.clone(), ask);
                }
                unfinished
                    .items
                    .push((item_type.clone(), item_id.clone(), modality.clone()));
            }
        }
    }
    Ok(unfinished)
}

/// Whether anything scheduled for the increment `epoch_id` is unfinished: [`unfinished_items`]' reading of each
/// item, one schedule link at a time, stopped at the first item it would list. The links are read as they come and
/// not gathered into the plan first, so an increment whose first link is unfinished work costs that one item's
/// reading, however much is scheduled for it; one with nothing unfinished is read whole. Asked for each increment
/// in the line when the current one is worked out after a write, which needs only whether there is one (detailed
/// design 7, "The current increment, and what a write touched").
pub(crate) fn any_unfinished<B: Below>(
    view: &dyn Reader,
    epoch_id: &str,
) -> Result<bool, ChecksError> {
    let deliveries = &*B::delivery(view, None);
    for link in view.links_in(epoch_id, Some(names::link::SCHEDULED_FOR))? {
        let item = link?.from;
        // A link from an id no record holds is passed over, as the plan passes it over.
        let Some(item_type) = type_holding(view, &item)? else {
            continue;
        };
        // The claim's modality is not part of an item's outcome.
        match scheduled_item(deliveries, view, (epoch_id, &item_type, &item), "")?.outcome {
            ScheduleOutcome::Delivered | ScheduleOutcome::Discontinued => {}
            _ => return Ok(true),
        }
    }
    Ok(false)
}
