//! `plan_epoch` with an increment's steps: each step is a record of the design that is already there, given with
//! the steps it needs first; each is scheduled for the increment in the same call, the needs are drawn, and the
//! reply says what the increment holds and its critical path (detailed design 15, "Planning an increment
//! with its steps"; interface 10, section 11, which sets out the argument, every refusal's words and the reply's
//! field).
//!
//! reflow2 0.105.0's `plan_epoch` takes no steps, so nothing here is drawn from reflow2: the words and the order
//! are flo2-core's own, written after `close_increment`'s ([`crate::close`]), whose way of checking it follows.
//! With no step the call is `add_epoch`'s, check for check and write for write.
//!
//! - **A step is scheduled** by a SCHEDULED_FOR link to the increment, written by the body a `draw_edges` item of
//!   that kind runs ([`Below::schedule`]).
//! - **A need is drawn** as a DEPENDS_ON link from the step to the step it needs first, written by the body a
//!   `draw_edges` item of that kind runs ([`Below::need`]).
//! - **Nothing is taken away.** A step already scheduled and a need already drawn are left as they are, and a claim
//!   already made is never changed, so the call never asks that the plan be on the record.
//!
//! Every check runs before the first write, and every problem with the steps is named in one refusal.

use std::collections::{BTreeMap, BTreeSet};

use graph::{ById, GraphError, Reader, Writer};
use kinds::Refused;
use kinds::common::fields::refuse_what_a_null_cannot_unset;
use kinds::epoch::{AddEpoch, Written};
use kinds::typed_links::link_tools::DependsOn;
use kinds::typed_links::schedule::ScheduleFor;
use schema::names;
use serde::{Deserialize, Deserializer, Serialize};

use crate::below::Below;
use crate::needs::{Chain, chain_of, circle_through, hops, needs_among};

/// A list sent as null is a list not given.
fn or_empty<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    Ok(Option::<Vec<String>>::deserialize(d)?.unwrap_or_default())
}

/// One step of an increment, as `plan_epoch`'s `steps` gives it: a record that is already there, its type when
/// more than one type holds the id, the claim's modality when it is not `expected`, and the steps it needs first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub item_id: String,
    #[serde(default)]
    pub item_type: Option<String>,
    #[serde(default)]
    pub modality: Option<String>,
    #[serde(default, deserialize_with = "or_empty")]
    pub needs: Vec<String>,
}

/// What a planning wrote: the epoch, as `kinds` answers it, and the increment's plan.
#[derive(Debug, Clone, PartialEq)]
pub struct Planned {
    pub written: Written,
    pub plan: IncrementPlan,
}

/// What an increment holds once the call is done, the reply's `plan`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct IncrementPlan {
    /// Each step the call gave, in the order given.
    pub scheduled: Vec<ScheduledStep>,
    /// Each need the call gave, in the order given.
    pub needs: Vec<NeedDrawn>,
    /// How many items are scheduled for the increment, by this call and by any before it.
    pub items: usize,
    /// The longest chain of needs among them, from the item that needs nothing in it to the one that waits on all
    /// of it. Empty when there is no chain.
    pub critical_path: Vec<String>,
    /// Said only when nothing is scheduled for the increment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_steps: Option<String>,
    /// Said only when items are scheduled and no chain can be given: why.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_critical_path: Option<String>,
}

/// One step as the call left it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScheduledStep {
    pub item_id: String,
    pub item_type: String,
    /// The claim's modality, as it stands.
    pub modality: String,
    /// The step was scheduled for the increment before this call, and its link was left as it was.
    pub already_scheduled: bool,
}

/// One need as the call left it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NeedDrawn {
    /// The step that needs.
    pub item_id: String,
    /// The step it needs first.
    pub needed_id: String,
    /// The link was there before this call, and was left as it was.
    pub already_drawn: bool,
}

/// A need that passed its checks, with the two types its link is written under.
#[derive(Debug)]
struct ReadyNeed {
    drawn: NeedDrawn,
    item_type: String,
    needed_type: String,
}

/// The steps and needs of a call that passed every check.
#[derive(Debug, Default)]
struct Ready {
    steps: Vec<ScheduledStep>,
    needs: Vec<ReadyNeed>,
}

fn refuse(property: &str, message: String) -> Refused {
    Refused::Refusal(format!(
        "Validation error on {}.{property}: {message}",
        names::record::DESIGN_EPOCH
    ))
}

/// The steps given for an increment that is not open, as the call would leave it.
fn not_open(epoch_id: &str, status: &str) -> Refused {
    let how = if status == "arrived" {
        "It has happened: an item still owed there is scheduled with a `draw_edges` item `schedule_for`."
    } else {
        "Reopen it first with add_epoch (`status: planned`)."
    };
    refuse(
        "status",
        format!(
            "'{epoch_id}' reads `{status}`, and steps are planned only for an open increment (`planned`), so nothing \
             was written. {how}"
        ),
    )
}

/// Names as a sentence lists them: "A, B or C".
fn listed(names: &[String]) -> String {
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        Some((only, _)) => only.clone(),
        None => String::new(),
    }
}

/// Why a need between two types cannot be drawn, when the link type's ends do not let it: `link` is the schema's
/// DEPENDS_ON, which lets every pair today.
fn cannot_need(
    link: &schema::LinkType,
    (item, item_type): (&str, &str),
    (needed, needed_type): (&str, &str),
) -> Option<String> {
    if link.from.accepts(item_type) && link.to.accepts(needed_type) {
        return None;
    }
    Some(format!(
        "'{item}' ({item_type}) cannot need '{needed}' ({needed_type}): the schema's DEPENDS_ON does not join a \
         {item_type} to a {needed_type}"
    ))
}

/// The type of the record a step names, or what is wrong with it: a type a schedule link may not leave from, an id
/// no record holds, or an id more than one type holds with no type said.
fn step_type(
    batch: &dyn Writer,
    sources: &schema::Ends,
    step: &Step,
) -> Result<Result<String, String>, GraphError> {
    let id = &step.item_id;
    let cannot = |held: &str| {
        format!(
            "'{id}' is a {held}, which cannot be scheduled for an increment; a step is a {}",
            listed(sources.names())
        )
    };
    let absent = |what: &str| {
        format!(
            "'{id}' names no {what} of this design; a step is a record that is already there, so make it with its \
             own tool first, or check the id"
        )
    };
    Ok(
        match step.item_type.as_deref().filter(|given| !given.is_empty()) {
            Some(given) if !sources.accepts(given) => Err(cannot(given)),
            Some(given) => match batch.record(given, id)? {
                Some(_) => Ok(given.to_string()),
                None => Err(absent(given)),
            },
            None => match batch.record_by_id(id)? {
                ById::Absent => Err(absent("record")),
                ById::Several(types) => Err(format!(
                    "'{id}' is held by more than one type ({}); say which with `item_type`",
                    types.join(", ")
                )),
                ById::One(record) if sources.accepts(&record.record_type) => Ok(record.record_type),
                ById::One(record) => Err(cannot(&record.record_type)),
            },
        },
    )
}

/// Check the steps of a call, all of them, before anything is written: each step in the order given, each step's
/// own problems before its needs', and a circle last. One refusal names every problem.
fn check_steps<B: Below>(
    batch: &dyn Writer,
    epoch_id: &str,
    steps: &[Step],
) -> Result<Ready, Refused> {
    let schema = schema::the_schema();
    let (Some(schedule_link), Some(needs_link)) = (
        schema.link_type(names::link::SCHEDULED_FOR),
        schema.link_type(names::link::DEPENDS_ON),
    ) else {
        return Err(Refused::Failure(
            "plan_epoch: the schema holds no SCHEDULED_FOR or no DEPENDS_ON".into(),
        ));
    };
    // What is scheduled for the increment already, read once: each item's type and its claim's modality.
    let scheduled: BTreeMap<String, (String, String)> = B::plan_of(batch, epoch_id)?
        .into_iter()
        .map(|(item_type, id, modality)| (id, (item_type, modality)))
        .collect();
    let given: BTreeSet<&str> = steps
        .iter()
        .map(|s| s.item_id.as_str())
        .filter(|id| !id.is_empty())
        .collect();

    // Each step's own checks. A step given twice is read where it is given first.
    let mut own: Vec<Vec<String>> = vec![Vec::new(); steps.len()];
    let mut first: BTreeMap<&str, usize> = BTreeMap::new();
    let mut said_twice: BTreeSet<&str> = BTreeSet::new();
    let mut types: BTreeMap<&str, String> = BTreeMap::new();
    let mut ready = Ready::default();
    for (at, step) in steps.iter().enumerate() {
        let id = step.item_id.as_str();
        if id.is_empty() {
            own[at].push(format!(
                "step {} names no record: its `item_id` is empty",
                at + 1
            ));
            continue;
        }
        if first.contains_key(id) {
            if said_twice.insert(id) {
                own[at].push(format!(
                    "'{id}' is given as a step twice; give it once, with all it needs"
                ));
            }
            continue;
        }
        first.insert(id, at);
        let item_type = match step_type(batch, &schedule_link.from, step)? {
            Ok(item_type) => Some(item_type),
            Err(problem) => {
                own[at].push(problem);
                None
            }
        };
        let had = scheduled.get(id).map(|(_, modality)| modality.as_str());
        match step.modality.as_deref() {
            Some(asked) if !matches!(asked, "expected" | "required") => own[at].push(format!(
                "'{id}' has modality `{asked}`; a step is `expected` (a plan, the default) or `required` (an \
                 obligation)"
            )),
            Some(asked) if had.is_some_and(|had| had != asked) => own[at].push(format!(
                "'{id}' is already scheduled for '{epoch_id}' as `{}`, and this call says `{asked}`; planning does \
                 not change a claim already made. Leave `modality` out to keep it, or change it with a `draw_edges` \
                 item `schedule_for`, which asks that the plan be on the record first",
                had.unwrap_or_default()
            )),
            _ => {}
        }
        if let Some(item_type) = item_type {
            types.insert(id, item_type.clone());
            ready.steps.push(ScheduledStep {
                item_id: id.to_string(),
                item_type,
                modality: had
                    .or(step.modality.as_deref())
                    .unwrap_or("expected")
                    .to_string(),
                already_scheduled: had.is_some(),
            });
        }
    }

    // Each step's needs. A need said twice for one step is read once. A check that needs a type an earlier problem
    // left unknown is passed over.
    let mut theirs: Vec<Vec<String>> = vec![Vec::new(); steps.len()];
    for (at, step) in steps.iter().enumerate() {
        let id = step.item_id.as_str();
        if first.get(id) != Some(&at) {
            continue;
        }
        let mut read: BTreeSet<&str> = BTreeSet::new();
        for needed in step.needs.iter().map(String::as_str) {
            if !read.insert(needed) {
                continue;
            }
            if needed.is_empty() {
                theirs[at].push(format!("'{id}' needs a record whose id is empty"));
                continue;
            }
            if needed == id {
                theirs[at].push(format!("'{id}' cannot need itself"));
                continue;
            }
            let a_step = given.contains(needed);
            if !a_step && !scheduled.contains_key(needed) {
                theirs[at].push(format!(
                    "'{id}' needs '{needed}', which is neither a step of this call nor scheduled for '{epoch_id}'; \
                     a need joins two steps of one increment, so give '{needed}' as a step too, or leave the need \
                     out"
                ));
                continue;
            }
            let needed_type = if a_step {
                types.get(needed)
            } else {
                scheduled.get(needed).map(|(item_type, _)| item_type)
            };
            let (Some(item_type), Some(needed_type)) = (
                types.get(id).map(String::as_str),
                needed_type.map(String::as_str),
            ) else {
                continue;
            };
            if let Some(problem) = cannot_need(needs_link, (id, item_type), (needed, needed_type)) {
                theirs[at].push(problem);
                continue;
            }
            ready.needs.push(ReadyNeed {
                drawn: NeedDrawn {
                    item_id: id.to_string(),
                    needed_id: needed.to_string(),
                    already_drawn: false,
                },
                item_type: item_type.to_string(),
                needed_type: needed_type.to_string(),
            });
        }
    }

    // The needs already drawn among what is scheduled and what this call gives, and a circle one of the call's new
    // needs would be part of. A circle that was there before is not this call's to refuse.
    let items: BTreeSet<String> = scheduled
        .keys()
        .cloned()
        .chain(types.keys().map(|id| (*id).to_string()))
        .collect();
    let mut needs = needs_among(batch, &items)?;
    for need in &mut ready.needs {
        need.drawn.already_drawn = needs
            .get(&need.drawn.item_id)
            .is_some_and(|drawn| drawn.contains(&need.drawn.needed_id));
    }
    for need in ready.needs.iter().filter(|n| !n.drawn.already_drawn) {
        needs
            .entry(need.drawn.item_id.clone())
            .or_default()
            .insert(need.drawn.needed_id.clone());
    }
    let mut circles: Vec<Vec<String>> = Vec::new();
    for need in ready.needs.iter().filter(|n| !n.drawn.already_drawn) {
        if let Some(circle) = circle_through(&needs, &need.drawn.item_id, &need.drawn.needed_id)
            && !circles.contains(&circle)
        {
            circles.push(circle);
        }
    }

    let problems: Vec<String> = own
        .into_iter()
        .zip(theirs)
        .flat_map(|(own, theirs)| own.into_iter().chain(theirs))
        .chain(circles.iter().map(|circle| {
            format!(
                "the needs run in a circle ({}); no step of a circle can be the first, so leave one of these needs \
                 out",
                hops(circle)
            )
        }))
        .collect();
    if !problems.is_empty() {
        return Err(refuse(
            "steps",
            format!(
                "the steps given for '{epoch_id}' were not scheduled, and nothing was written, the increment's own \
                 fields included: {}.",
                problems.join("; ")
            ),
        ));
    }
    Ok(ready)
}

/// What the increment holds now, read through `reader`: how many items are scheduled for it, and the longest chain
/// of needs among them, whoever drew each need. `open` says whether the increment reads `planned`.
fn read_plan<B: Below>(
    reader: &dyn Reader,
    epoch_id: &str,
    open: bool,
    ready: Ready,
) -> Result<IncrementPlan, GraphError> {
    let items: BTreeSet<String> = B::plan_of(reader, epoch_id)?
        .into_iter()
        .map(|(_, id, _)| id)
        .collect();
    let mut plan = IncrementPlan {
        scheduled: ready.steps,
        needs: ready.needs.into_iter().map(|need| need.drawn).collect(),
        items: items.len(),
        ..IncrementPlan::default()
    };
    if items.is_empty() {
        let how = if open {
            " Give `steps` to plan_epoch, each a record of this design with what it needs first, and each is \
             scheduled for it in the same call."
        } else {
            ""
        };
        plan.no_steps = Some(format!(
            "'{epoch_id}' holds no steps: nothing is scheduled for it.{how}"
        ));
        return Ok(plan);
    }
    match chain_of(&needs_among(reader, &items)?, &items) {
        Chain::Longest(chain) => plan.critical_path = chain,
        Chain::NoNeed => {
            plan.no_critical_path = Some(format!(
                "No item scheduled for '{epoch_id}' needs another item scheduled for it, so there is no chain of \
                 needs."
            ));
        }
        Chain::Circle(circle) => {
            plan.no_critical_path = Some(format!(
                "The needs among the items scheduled for '{epoch_id}' run in a circle ({}), so there is no longest \
                 chain. Take one of those DEPENDS_ON links off with delete_edge.",
                hops(&circle)
            ));
        }
    }
    Ok(plan)
}

/// `plan_epoch`'s whole work: plan or revise the epoch as `kinds` does for it, and, with steps, schedule each for it
/// and draw what each needs first. `nulled` names the arguments the call sent as null; `steps` is empty when the call
/// gave none. The epoch's own checks come first, in reflow2's words; then, with a step, that the increment is open, and
/// every step and need; then the writes.
pub fn plan<B: Below>(
    batch: &mut dyn Writer,
    args: AddEpoch,
    nulled: &[String],
    steps: Vec<Step>,
) -> Result<Planned, Refused> {
    let epoch_id = args.id.clone();
    let mut open = false;
    let mut ready = Ready::default();
    let written = B::plan_the_epoch(batch, args, nulled, &mut |batch, leaves| {
        open = leaves == "planned";
        if !steps.is_empty() {
            ready = ready_to_write::<B>(batch, &epoch_id, leaves, nulled, &steps)?;
        }
        Ok(())
    })?;
    for step in ready.steps.iter().filter(|s| !s.already_scheduled) {
        B::schedule(
            batch,
            ScheduleFor {
                item_type: Some(step.item_type.clone()),
                item_id: step.item_id.clone(),
                target_type: Some(names::record::DESIGN_EPOCH.to_string()),
                target_id: epoch_id.clone(),
                modality: Some(step.modality.clone()),
                recorded_at: None,
            },
        )?;
    }
    for need in ready.needs.iter().filter(|n| !n.drawn.already_drawn) {
        B::need(
            batch,
            DependsOn {
                from_id: need.drawn.item_id.clone(),
                to_id: need.drawn.needed_id.clone(),
                from_type: Some(need.item_type.clone()),
                to_type: Some(need.needed_type.clone()),
                argued_by: None,
            },
        )?;
    }
    let plan = read_plan::<B>(&*batch, &epoch_id, open, ready)?;
    Ok(Planned { written, plan })
}

/// The steps of a call that gives some, checked between the epoch's own checks and its write: the increment is open and
/// stands, and every step and need can be written. `leaves` is the status the epoch reads once the call is written.
fn ready_to_write<B: Below>(
    batch: &dyn Writer,
    epoch_id: &str,
    leaves: &str,
    nulled: &[String],
    steps: &[Step],
) -> Result<Ready, Refused> {
    // The one refusal the epoch's own write makes after it, made here before the steps are read, so that the epoch's own
    // refusals all come first.
    refuse_what_a_null_cannot_unset(names::record::DESIGN_EPOCH, nulled)
        .map_err(Refused::Refusal)?;
    if leaves != "planned" {
        return Err(not_open(epoch_id, leaves));
    }
    if let Some(by) = B::withdrawn_by(batch, epoch_id)? {
        return Err(refuse(
            "steps",
            format!(
                "'{epoch_id}' was withdrawn by the accepted decision(s) {by}, and steps are planned only for an \
                 increment that stands, so nothing was written. Plan them for another increment; or, if this one is \
                 wanted after all, take the withdrawal back first: record in a new decision whatever else {by} \
                 decided that still holds, and move {by} to `superseded` with set_decision_status."
            ),
        ));
    }
    check_steps::<B>(batch, epoch_id, steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pair_of_types_the_needs_link_does_not_join_has_its_words() {
        let schema = schema::the_schema();
        // The schema's DEPENDS_ON joins any two types, so no call reaches these words today.
        let depends_on = schema.link_type(names::link::DEPENDS_ON).unwrap();
        for item_type in schema.record_types() {
            assert_eq!(
                cannot_need(
                    depends_on,
                    ("a", item_type),
                    ("b", names::record::COMPONENT)
                ),
                None
            );
        }
        // They are read here against a link type that does hold its ends to some types.
        let narrow = schema.link_type(names::link::SCHEDULED_FOR).unwrap();
        assert_eq!(
            cannot_need(narrow, ("cap:a", "Capability"), ("comp:frame", "Component")).as_deref(),
            Some(
                "'cap:a' (Capability) cannot need 'comp:frame' (Component): the schema's DEPENDS_ON does not join a \
                 Capability to a Component"
            )
        );
    }
}
