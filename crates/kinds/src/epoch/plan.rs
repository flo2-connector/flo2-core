//! `plan_epoch` with an increment's steps: each step is a record of the design that is already there, given with
//! the steps it needs first; each is scheduled for the increment in the same call, the needs are drawn, and the
//! reply says what the increment holds and its critical path (detailed design 6, section 3, "Planning an increment
//! with its steps"; interface 10, section 11, which sets out the argument, every refusal's words and the reply's
//! field).
//!
//! reflow2 0.105.0's `plan_epoch` takes no steps, so nothing here is drawn from reflow2: the words and the order
//! are flo2-core's own, written after `close_increment`'s ([`super::close`]), whose way of checking it follows.
//! With no step the call is [`super::add`]'s, check for check and write for write.
//!
//! - **A step is scheduled** by a SCHEDULED_FOR link to the increment, written by the body a `draw_edges` item of
//!   that kind runs ([`schedule_for`]).
//! - **A need is drawn** as a DEPENDS_ON link from the step to the step it needs first, written by the body a
//!   `draw_edges` item of that kind runs ([`depends_on`]).
//! - **Nothing is taken away.** A step already scheduled and a need already drawn are left as they are, and a claim
//!   already made is never changed, so the call never asks that the plan be on the record.
//!
//! Every check runs before the first write, and every problem with the steps is named in one refusal.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use graph::{ById, GraphError, Link, Reader, Writer};
use schema::names;
use serde::{Deserialize, Deserializer, Serialize};

use super::{AddEpoch, Written, check, write};
use crate::Refused;
use crate::common::fields::refuse_what_a_null_cannot_unset;
use crate::typed_links::link_tools::{DependsOn, depends_on};
use crate::typed_links::schedule::{ScheduleFor, live_plan, moment_withdrawn_by, schedule_for};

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

/// What a planning wrote: the epoch, as [`super::add`] answers it, and the increment's plan.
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

/// The needs among a set of items: for each item that needs another of the set, the ones it needs.
type Needs = BTreeMap<String, BTreeSet<String>>;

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

/// The hops of a circle of needs, each item needing the next and the last the first: "'a' needs 'b', 'b' needs 'a'".
fn hops(circle: &[String]) -> String {
    (0..circle.len())
        .map(|i| format!("'{}' needs '{}'", circle[i], circle[(i + 1) % circle.len()]))
        .collect::<Vec<_>>()
        .join(", ")
}

/// A circle said from its least id, so that one circle has one name.
fn from_its_least(mut circle: Vec<String>) -> Vec<String> {
    if let Some(least) = (0..circle.len()).min_by_key(|i| &circle[*i]) {
        circle.rotate_left(least);
    }
    circle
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

/// Of the records `item` depends on, the others among `items`; none when there is none.
fn among(
    items: &BTreeSet<String>,
    item: &str,
    ends: impl IntoIterator<Item = String>,
) -> Option<BTreeSet<String>> {
    let among: BTreeSet<String> = ends
        .into_iter()
        .filter(|needed| needed != item && items.contains(needed))
        .collect();
    (!among.is_empty()).then_some(among)
}

/// The DEPENDS_ON links among `items`: each item's links out, keeping those that end at another of them. A link to
/// a record outside the set is not followed, so the reading never leaves the increment.
fn needs_among<R: Reader + ?Sized>(
    reader: &R,
    items: &BTreeSet<String>,
) -> Result<Needs, GraphError> {
    let mut needs = Needs::new();
    for item in items {
        let out: Vec<Link> = reader
            .links_out(item, Some(names::link::DEPENDS_ON))?
            .collect::<Result<_, _>>()?;
        if let Some(among) = among(items, item, out.into_iter().map(|link| link.to)) {
            needs.insert(item.clone(), among);
        }
    }
    Ok(needs)
}

/// The shortest way along the needs from `from` to `to`, both named, or `None` when there is none. Among ways of
/// one length, the one met first reading each item's needs in the order of their ids.
fn way(needs: &Needs, from: &str, to: &str) -> Option<Vec<String>> {
    let mut came_from: BTreeMap<&str, &str> = BTreeMap::new();
    let mut seen: BTreeSet<&str> = BTreeSet::from([from]);
    let mut next: VecDeque<&str> = VecDeque::from([from]);
    while let Some(at) = next.pop_front() {
        if at == to {
            let mut back = vec![at.to_string()];
            let mut at = at;
            while let Some(before) = came_from.get(at) {
                back.push((*before).to_string());
                at = *before;
            }
            back.reverse();
            return Some(back);
        }
        for needed in needs.get(at).into_iter().flatten() {
            if seen.insert(needed.as_str()) {
                came_from.insert(needed.as_str(), at);
                next.push_back(needed.as_str());
            }
        }
    }
    None
}

/// The circle a need from `item` to `needed` is part of, when the needs lead from `needed` back to `item`: each
/// item needing the next and the last the first, said from its least id.
fn circle_through(needs: &Needs, item: &str, needed: &str) -> Option<Vec<String>> {
    let mut back = way(needs, needed, item)?;
    back.pop();
    let mut circle = vec![item.to_string()];
    circle.append(&mut back);
    Some(from_its_least(circle))
}

/// One circle of needs that passes through one of `items`, read in the order given: the first need of the first
/// item that the needs lead back from, each item needing the next and the last the first, said from its least id.
fn a_circle_among<'a>(needs: &Needs, items: impl Iterator<Item = &'a str>) -> Option<Vec<String>> {
    items
        .flat_map(|item| {
            needs
                .get(item)
                .into_iter()
                .flatten()
                .map(move |needed| (item, needed.as_str()))
        })
        .find_map(|(item, needed)| circle_through(needs, item, needed))
}

/// Some items in the order their needs give ([`order_of_needs`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NeedsOrder {
    /// Every item handed in, once: first the ones the needs order, each after every item it needs; then, when the
    /// needs run in a circle, the ones they do not order, by id.
    pub order: Vec<String>,
    /// One circle among the items the needs do not order: each item needing the next and the last the first, said
    /// from its least id. Empty when the needs order every item.
    pub circle: Vec<String>,
}

/// `items` in the order their needs give. A need is a DEPENDS_ON link from an item to the item it needs first, and it
/// counts when both its ends are among `items`: `depends_on` is where those links of each item run, read by the
/// caller, and one that ends at itself or outside the set is passed over. The items are placed one at a time: each
/// time, among those not yet placed whose every need is placed, the one whose id comes first. So no item comes before
/// one it needs, and one set always gives one order. When items are left and none is free, the needs run in a circle
/// among what is left: those are placed in order of id, and one circle among them is answered. Nothing is refused and
/// nothing is written; the sentence a reply says of a circle is the caller's.
pub fn order_of_needs(
    items: &BTreeSet<String>,
    depends_on: BTreeMap<String, BTreeSet<String>>,
) -> NeedsOrder {
    let needs: Needs = depends_on
        .into_iter()
        .filter(|(item, _)| items.contains(item))
        .filter_map(|(item, ends)| Some((item.clone(), among(items, &item, ends)?)))
        .collect();
    // How many of its needs each item still waits on, and the items that wait on each item.
    let mut waits_on: BTreeMap<&str, usize> = items.iter().map(|i| (i.as_str(), 0)).collect();
    let mut needed_by: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (item, needed) in &needs {
        waits_on.insert(item.as_str(), needed.len());
        for one in needed {
            needed_by
                .entry(one.as_str())
                .or_default()
                .push(item.as_str());
        }
    }
    let mut free: BTreeSet<&str> = waits_on
        .iter()
        .filter(|(_, left)| **left == 0)
        .map(|(item, _)| *item)
        .collect();
    let mut found = NeedsOrder::default();
    while let Some(item) = free.pop_first() {
        found.order.push(item.to_string());
        waits_on.remove(item);
        for waiting in needed_by.get(item).into_iter().flatten() {
            if let Some(left) = waits_on.get_mut(waiting) {
                *left = left.saturating_sub(1);
                if *left == 0 {
                    free.insert(*waiting);
                }
            }
        }
    }
    if !waits_on.is_empty() {
        // What is left waits on a circle, or is on one. By id, which is the map's order.
        found.circle = a_circle_among(&needs, waits_on.keys().copied()).unwrap_or_default();
        found
            .order
            .extend(waits_on.keys().map(|item| (*item).to_string()));
    }
    found
}

/// What the needs among an increment's items give for its critical path.
#[derive(Debug, PartialEq, Eq)]
enum Chain {
    /// The longest chain, from the item that needs nothing in it to the item that waits on all of it.
    Longest(Vec<String>),
    /// No item needs another.
    NoNeed,
    /// The needs run in a circle: its items, each needing the next and the last the first.
    Circle(Vec<String>),
}

/// The longest chain of needs among `items`, counted in items; among chains of one length, the one whose ids come
/// first when the two lists are compared id by id. Each item is placed once every item that needs it is placed, and
/// keeps the longest chain that goes on from it through the items that need it: its length and the item that
/// follows. Two chains of one length from one item differ first in the item that follows, so the least id there
/// settles a tie, and no list is kept for each item.
fn chain_of(needs: &Needs, items: &BTreeSet<String>) -> Chain {
    if needs.is_empty() {
        return Chain::NoNeed;
    }
    let mut waiting: BTreeMap<&str, usize> = items.iter().map(|i| (i.as_str(), 0)).collect();
    for needed in needs.values().flatten() {
        *waiting.entry(needed.as_str()).or_default() += 1;
    }
    let mut onward: BTreeMap<&str, (usize, Option<&str>)> =
        items.iter().map(|i| (i.as_str(), (1, None))).collect();
    let mut placeable: Vec<&str> = waiting
        .iter()
        .filter(|(_, left)| **left == 0)
        .map(|(item, _)| *item)
        .collect();
    let mut placed = 0usize;
    while let Some(item) = placeable.pop() {
        placed += 1;
        let length = onward.get(item).map_or(1, |(length, _)| *length) + 1;
        for needed in needs.get(item).into_iter().flatten() {
            let held = onward.entry(needed.as_str()).or_insert((1, None));
            if length > held.0 || (length == held.0 && held.1.is_some_and(|next| item < next)) {
                *held = (length, Some(item));
            }
            let left = waiting.entry(needed.as_str()).or_default();
            *left = left.saturating_sub(1);
            if *left == 0 {
                placeable.push(needed.as_str());
            }
        }
    }
    if placed < waiting.len() {
        // What is left waits on itself. The least id on a circle is the least of its own circle.
        let left = waiting
            .iter()
            .filter(|(_, left)| **left > 0)
            .map(|(item, _)| *item);
        return Chain::Circle(a_circle_among(needs, left).unwrap_or_default());
    }
    // The longest, and among equals the least first id: the lists differ there.
    let mut first: Option<(&str, usize)> = None;
    for (item, (length, _)) in &onward {
        if first.is_none_or(|(_, longest)| *length > longest) {
            first = Some((item, *length));
        }
    }
    let mut chain = Vec::new();
    let mut at = first.map(|(item, _)| item);
    while let Some(item) = at {
        chain.push(item.to_string());
        at = onward.get(item).and_then(|(_, next)| *next);
    }
    Chain::Longest(chain)
}

/// Check the steps of a call, all of them, before anything is written: each step in the order given, each step's
/// own problems before its needs', and a circle last. One refusal names every problem.
fn check_steps(batch: &dyn Writer, epoch_id: &str, steps: &[Step]) -> Result<Ready, Refused> {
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
    let scheduled: BTreeMap<String, (String, String)> = live_plan(batch, epoch_id)?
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
fn read_plan<R: Reader + ?Sized>(
    reader: &R,
    epoch_id: &str,
    open: bool,
    ready: Ready,
) -> Result<IncrementPlan, GraphError> {
    let items: BTreeSet<String> = live_plan(reader, epoch_id)?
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

/// `plan_epoch`'s whole work: plan or revise the epoch as [`super::add`] does for it, and, with steps, schedule each
/// for it and draw what each needs first. `nulled` names the arguments the call sent as null; `steps` is empty when
/// the call gave none. The epoch's own checks come first, in reflow2's words; then, with a step, that the increment
/// is open, and every step and need; then the writes.
pub fn plan(
    batch: &mut dyn Writer,
    args: AddEpoch,
    nulled: &[String],
    steps: Vec<Step>,
) -> Result<Planned, Refused> {
    let epoch_id = args.id.clone();
    let checked = check(&*batch, args, nulled, true)?;
    let open = checked.leaves == "planned";
    let ready = if steps.is_empty() {
        Ready::default()
    } else {
        // The one refusal `add` makes after its write, made here before the steps are read, so that the epoch's
        // own refusals all come first.
        refuse_what_a_null_cannot_unset(names::record::DESIGN_EPOCH, nulled)
            .map_err(Refused::Refusal)?;
        if !open {
            return Err(not_open(&epoch_id, &checked.leaves));
        }
        if let Some(by) = moment_withdrawn_by(&*batch, &epoch_id)? {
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
        check_steps(&*batch, &epoch_id, &steps)?
    };
    let written = write(batch, checked, nulled)?;
    for step in ready.steps.iter().filter(|s| !s.already_scheduled) {
        schedule_for(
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
        depends_on(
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
    let plan = read_plan(&*batch, &epoch_id, open, ready)?;
    Ok(Planned { written, plan })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{batch, design, put, refusal};
    use graph::stand_in::{StandInBatch, StandInDesign};
    use graph::{Change, Properties, Value};

    const WHAT_A_STEP_IS: &str = "a step is a record that is already there, so make it with its own tool first, or \
                                  check the id";

    /// A design holding the worked example's four records (interface 10, section 11), two more capabilities, a
    /// component, an id two types hold, and three epochs: one open with `req:held` scheduled for it as `required`,
    /// one arrived and one dropped.
    fn farm() -> StandInDesign {
        let (d, _search) = design();
        for id in [
            "cap:store-opens",
            "cap:record-is-written",
            "cap:record-is-read",
            "cap:a",
            "cap:b",
            "dup:1",
        ] {
            put(&d, "Capability", id, &[("name", id), ("description", id)]);
        }
        for id in ["req:nothing-is-lost", "req:held", "dup:1"] {
            put(&d, "Requirement", id, &[("name", id), ("statement", id)]);
        }
        put(
            &d,
            "Component",
            "comp:frame",
            &[("name", "Frame"), ("purpose", "Holds")],
        );
        let mut b = batch(&d);
        for (id, sequence, status) in [
            ("epoch:open", 10, "planned"),
            ("epoch:done", 20, "arrived"),
            ("epoch:gone", 25, "planned"),
        ] {
            let mut args = epoch(id, Some(sequence));
            args.status = Some(status.into());
            super::super::add(&mut b, args, &[], false).unwrap();
        }
        b.change_record(
            names::record::DESIGN_EPOCH,
            "epoch:gone",
            Properties::from_iter([("status".to_string(), Value::String("dropped".into()))]),
            &[],
        )
        .unwrap();
        schedule_for(
            &mut b,
            ScheduleFor {
                item_type: None,
                item_id: "req:held".into(),
                target_type: None,
                target_id: "epoch:open".into(),
                modality: Some("required".into()),
                recorded_at: Some("2026-12-01".into()),
            },
        )
        .unwrap();
        b.commit().unwrap();
        d
    }

    fn epoch(id: &str, sequence: Option<i64>) -> AddEpoch {
        AddEpoch {
            id: id.into(),
            name: Some("A first write and read".into()),
            epoch_type: Some("milestone".into()),
            sequence,
            ..Default::default()
        }
    }

    fn step(id: &str, needs: &[&str]) -> Step {
        Step {
            item_id: id.into(),
            needs: needs.iter().map(|n| (*n).to_string()).collect(),
            ..Default::default()
        }
    }

    /// The worked example's steps (interface 10, section 11).
    fn example() -> Vec<Step> {
        let mut read = step("cap:record-is-read", &["cap:record-is-written"]);
        read.modality = Some("required".into());
        vec![
            step("cap:store-opens", &[]),
            step("cap:record-is-written", &["cap:store-opens"]),
            read,
            step("req:nothing-is-lost", &["cap:store-opens"]),
        ]
    }

    fn was(id: &str, item_type: &str, modality: &str, already: bool) -> ScheduledStep {
        ScheduledStep {
            item_id: id.into(),
            item_type: item_type.into(),
            modality: modality.into(),
            already_scheduled: already,
        }
    }

    fn need(item: &str, needed: &str, already: bool) -> NeedDrawn {
        NeedDrawn {
            item_id: item.into(),
            needed_id: needed.into(),
            already_drawn: already,
        }
    }

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|id| (*id).to_string()).collect()
    }

    /// The whole refusal the steps of `epoch_id` meet, from its problems.
    fn not_scheduled(epoch_id: &str, problems: &[&str]) -> String {
        format!(
            "Validation error on DesignEpoch.steps: the steps given for '{epoch_id}' were not scheduled, and nothing \
             was written, the increment's own fields included: {}.",
            problems.join("; ")
        )
    }

    /// The records [`farm`] makes that a step can name.
    const ITEMS: [&str; 9] = [
        "cap:store-opens",
        "cap:record-is-written",
        "cap:record-is-read",
        "cap:a",
        "cap:b",
        "dup:1",
        "req:nothing-is-lost",
        "req:held",
        "comp:frame",
    ];

    /// Everything a planning could have written for `epoch_id`, as the batch holds it: the epoch, the links
    /// scheduled for it, and every need out of a record a step can name.
    fn held(b: &StandInBatch, epoch_id: &str) -> (Option<graph::Record>, Vec<Link>, Vec<Link>) {
        let scheduled = b
            .links_in(epoch_id, Some(names::link::SCHEDULED_FOR))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        let needs = ITEMS
            .iter()
            .flat_map(|item| {
                b.links_out(item, Some(names::link::DEPENDS_ON))
                    .unwrap()
                    .collect::<Result<Vec<Link>, _>>()
                    .unwrap()
            })
            .collect();
        (
            b.record(names::record::DESIGN_EPOCH, epoch_id).unwrap(),
            scheduled,
            needs,
        )
    }

    /// The words of the refusal, after which the batch holds what it held before.
    fn refused_whole(
        d: &StandInDesign,
        args: AddEpoch,
        nulled: &[String],
        steps: Vec<Step>,
    ) -> String {
        let mut b = batch(d);
        let id = args.id.clone();
        let before = held(&b, &id);
        let words = refusal(plan(&mut b, args, nulled, steps));
        assert_eq!(held(&b, &id), before, "written after: {words}");
        words
    }

    fn draw_need(d: &StandInDesign, item: &str, needed: &str) {
        let mut b = batch(d);
        depends_on(
            &mut b,
            DependsOn {
                from_id: item.into(),
                to_id: needed.into(),
                from_type: None,
                to_type: None,
                argued_by: None,
            },
        )
        .unwrap();
        b.commit().unwrap();
    }

    #[test]
    fn each_step_is_scheduled_its_needs_drawn_and_the_longest_chain_is_the_critical_path() {
        let d = farm();
        let mut b = batch(&d);
        let planned = plan(&mut b, epoch("epoch:first-write", Some(30)), &[], example()).unwrap();
        assert_eq!(planned.written.record.id, "epoch:first-write");
        assert_eq!(
            planned.written.record.properties["status"],
            Value::String("planned".into())
        );
        assert_eq!(
            planned.plan,
            IncrementPlan {
                scheduled: vec![
                    was("cap:store-opens", "Capability", "expected", false),
                    was("cap:record-is-written", "Capability", "expected", false),
                    was("cap:record-is-read", "Capability", "required", false),
                    was("req:nothing-is-lost", "Requirement", "expected", false),
                ],
                needs: vec![
                    need("cap:record-is-written", "cap:store-opens", false),
                    need("cap:record-is-read", "cap:record-is-written", false),
                    need("req:nothing-is-lost", "cap:store-opens", false),
                ],
                items: 4,
                critical_path: ids(&[
                    "cap:store-opens",
                    "cap:record-is-written",
                    "cap:record-is-read"
                ]),
                no_steps: None,
                no_critical_path: None,
            }
        );
        let (_, scheduled, needs) = held(&b, "epoch:first-write");
        assert_eq!(scheduled.len(), 4);
        for link in &scheduled {
            let modality = if link.from == "cap:record-is-read" {
                "required"
            } else {
                "expected"
            };
            assert_eq!(
                link.properties,
                Properties::from_iter([("modality".to_string(), Value::String(modality.into()))]),
                "{}: the claim, and no `recorded_at`",
                link.from
            );
        }
        let drawn: Vec<(&str, &str)> = needs
            .iter()
            .map(|l| (l.from.as_str(), l.to.as_str()))
            .collect();
        assert_eq!(
            drawn,
            [
                ("cap:record-is-written", "cap:store-opens"),
                ("cap:record-is-read", "cap:record-is-written"),
                ("req:nothing-is-lost", "cap:store-opens"),
            ]
        );
    }

    #[test]
    fn the_same_call_again_writes_no_link_and_says_each_was_there() {
        let d = farm();
        let mut b = batch(&d);
        let first = plan(&mut b, epoch("epoch:first-write", Some(30)), &[], example()).unwrap();
        b.commit().unwrap();
        let mut b = batch(&d);
        let before = held(&b, "epoch:first-write");
        let again = plan(&mut b, epoch("epoch:first-write", Some(30)), &[], example()).unwrap();
        assert!(again.plan.scheduled.iter().all(|s| s.already_scheduled));
        assert!(again.plan.needs.iter().all(|n| n.already_drawn));
        assert_eq!(again.plan.items, first.plan.items);
        assert_eq!(again.plan.critical_path, first.plan.critical_path);
        let modalities = |p: &IncrementPlan| -> Vec<String> {
            p.scheduled.iter().map(|s| s.modality.clone()).collect()
        };
        assert_eq!(modalities(&again.plan), modalities(&first.plan));
        assert_eq!(held(&b, "epoch:first-write"), before);
        // The commit's list of changes is empty: no link, and the epoch as it was.
        let changed: Vec<Change> = b.commit().unwrap().changes.entries;
        assert!(changed.is_empty(), "the second call changed {changed:?}");
    }

    #[test]
    fn a_step_already_scheduled_and_a_need_already_drawn_are_left_as_they_were() {
        let d = farm();
        let mut b = batch(&d);
        b.put_link(
            names::link::DEPENDS_ON,
            "Capability",
            "cap:a",
            "Requirement",
            "req:held",
            Properties::from_iter([(
                "dependency_type".to_string(),
                Value::String("data_flow".into()),
            )]),
        )
        .unwrap();
        b.commit().unwrap();
        let mut b = batch(&d);
        let schedule_before = b
            .link(names::link::SCHEDULED_FOR, "req:held", "epoch:open")
            .unwrap()
            .unwrap();
        let planned = plan(
            &mut b,
            epoch("epoch:open", None),
            &[],
            vec![step("req:held", &[]), step("cap:a", &["req:held"])],
        )
        .unwrap();
        assert_eq!(
            planned.plan.scheduled,
            [
                was("req:held", "Requirement", "required", true),
                was("cap:a", "Capability", "expected", false),
            ]
        );
        assert_eq!(planned.plan.needs, [need("cap:a", "req:held", true)]);
        assert_eq!(planned.plan.items, 2);
        assert_eq!(planned.plan.critical_path, ids(&["req:held", "cap:a"]));
        assert_eq!(
            b.link(names::link::SCHEDULED_FOR, "req:held", "epoch:open")
                .unwrap()
                .unwrap(),
            schedule_before,
            "the claim keeps its modality and the day it was recorded"
        );
        assert_eq!(
            schedule_before.properties["recorded_at"],
            Value::String("2026-12-01".into())
        );
        assert_eq!(
            b.link(names::link::DEPENDS_ON, "cap:a", "req:held")
                .unwrap()
                .unwrap()
                .properties["dependency_type"],
            Value::String("data_flow".into())
        );
        // The modality it has, said again, is no change.
        let mut same = step("req:held", &[]);
        same.modality = Some("required".into());
        let again = plan(&mut b, epoch("epoch:open", None), &[], vec![same]).unwrap();
        assert_eq!(
            again.plan.scheduled,
            [was("req:held", "Requirement", "required", true)]
        );
    }

    #[test]
    fn every_problem_with_the_steps_is_named_in_one_refusal_and_nothing_is_written() {
        let d = farm();
        let mut wrong_type = step("cap:b", &[]);
        wrong_type.item_type = Some("Requirement".into());
        let mut no_modality = step("cap:record-is-read", &["req:nothing-is-lost"]);
        no_modality.modality = Some("achieved".into());
        let mut other_modality = step("req:held", &[]);
        other_modality.modality = Some("expected".into());
        let steps = vec![
            step("", &["cap:a"]),
            // `cap:b` is a step whose type is left unknown below, so the pair is passed over and is no problem.
            step("cap:a", &["", "cap:a", "cap:zzz", "cap:b", "cap:b"]),
            step("cap:a", &["cap:zzz"]),
            step("comp:frame", &[]),
            step("cap:nope", &[]),
            wrong_type,
            step("dup:1", &[]),
            no_modality,
            other_modality,
            step("req:nothing-is-lost", &["cap:record-is-read"]),
            step("cap:a", &[]),
        ];
        let mut revised = epoch("epoch:open", None);
        revised.name = Some("Renamed by a call that is refused".into());
        assert_eq!(
            refused_whole(&d, revised, &[], steps),
            not_scheduled(
                "epoch:open",
                &[
                    "step 1 names no record: its `item_id` is empty",
                    "'cap:a' needs a record whose id is empty",
                    "'cap:a' cannot need itself",
                    "'cap:a' needs 'cap:zzz', which is neither a step of this call nor scheduled for 'epoch:open'; a \
                     need joins two steps of one increment, so give 'cap:zzz' as a step too, or leave the need out",
                    "'cap:a' is given as a step twice; give it once, with all it needs",
                    "'comp:frame' is a Component, which cannot be scheduled for an increment; a step is a \
                     Requirement, Capability, Question, Verification or Decision",
                    &format!("'cap:nope' names no record of this design; {WHAT_A_STEP_IS}"),
                    &format!("'cap:b' names no Requirement of this design; {WHAT_A_STEP_IS}"),
                    "'dup:1' is held by more than one type (Capability, Requirement); say which with `item_type`",
                    "'cap:record-is-read' has modality `achieved`; a step is `expected` (a plan, the default) or \
                     `required` (an obligation)",
                    "'req:held' is already scheduled for 'epoch:open' as `required`, and this call says `expected`; \
                     planning does not change a claim already made. Leave `modality` out to keep it, or change it \
                     with a `draw_edges` item `schedule_for`, which asks that the plan be on the record first",
                    "the needs run in a circle ('cap:record-is-read' needs 'req:nothing-is-lost', \
                     'req:nothing-is-lost' needs 'cap:record-is-read'); no step of a circle can be the first, so \
                     leave one of these needs out",
                ]
            )
        );
    }

    #[test]
    fn one_wrong_step_among_several_leaves_a_new_epoch_unmade() {
        let d = farm();
        let mut steps = example();
        steps.push(step("cap:nope", &[]));
        assert_eq!(
            refused_whole(&d, epoch("epoch:first-write", Some(30)), &[], steps),
            not_scheduled(
                "epoch:first-write",
                &[&format!(
                    "'cap:nope' names no record of this design; {WHAT_A_STEP_IS}"
                )]
            )
        );
        assert_eq!(
            held(&batch(&d), "epoch:first-write"),
            (None, vec![], vec![])
        );
        // A type given names the one meant where two types hold the id, and a type no schedule leaves from is
        // refused as given.
        let mut of_two = step("dup:1", &[]);
        of_two.item_type = Some("Capability".into());
        let mut a_part = step("cap:a", &[]);
        a_part.item_type = Some("Component".into());
        assert_eq!(
            refused_whole(
                &d,
                epoch("epoch:first-write", Some(30)),
                &[],
                vec![of_two.clone(), a_part]
            ),
            not_scheduled(
                "epoch:first-write",
                &[
                    "'cap:a' is a Component, which cannot be scheduled for an increment; a step is a Requirement, \
                     Capability, Question, Verification or Decision"
                ]
            )
        );
        let mut b = batch(&d);
        let planned = plan(
            &mut b,
            epoch("epoch:first-write", Some(30)),
            &[],
            vec![of_two],
        )
        .unwrap();
        assert_eq!(
            planned.plan.scheduled,
            [was("dup:1", "Capability", "expected", false)]
        );
    }

    #[test]
    fn steps_are_refused_for_an_increment_that_is_not_open() {
        let d = farm();
        let mut renamed = epoch("epoch:done", None);
        renamed.name = Some("Renamed by a call that is refused".into());
        assert_eq!(
            refused_whole(&d, renamed, &[], vec![step("cap:a", &[])]),
            "Validation error on DesignEpoch.status: 'epoch:done' reads `arrived`, and steps are planned only for an \
             open increment (`planned`), so nothing was written. It has happened: an item still owed there is \
             scheduled with a `draw_edges` item `schedule_for`."
        );
        // The status is read before a step is: the step here names nothing.
        assert_eq!(
            refused_whole(
                &d,
                epoch("epoch:gone", None),
                &[],
                vec![step("cap:nope", &[])]
            ),
            "Validation error on DesignEpoch.status: 'epoch:gone' reads `dropped`, and steps are planned only for an \
             open increment (`planned`), so nothing was written. Reopen it first with add_epoch (`status: planned`)."
        );
        // One that reads open and was withdrawn takes no step either.
        crate::testing::withdraw(&d, "dec:not-now", "DesignEpoch", "epoch:open");
        let words = refused_whole(&d, epoch("epoch:open", None), &[], vec![step("cap:a", &[])]);
        assert!(
            words.starts_with(
                "Validation error on DesignEpoch.steps: 'epoch:open' was withdrawn by the accepted decision(s) \
                 'dec:not-now', and steps are planned only for an increment that stands, so nothing was written."
            ),
            "{words}"
        );
        // With no steps the same two calls are the revisions they always were.
        let mut b = batch(&d);
        let done = plan(&mut b, epoch("epoch:done", None), &[], vec![]).unwrap();
        assert_eq!(
            done.plan.no_steps.as_deref(),
            Some("'epoch:done' holds no steps: nothing is scheduled for it.")
        );
    }

    #[test]
    fn the_epochs_own_refusals_come_first_whatever_the_steps_hold() {
        let d = farm();
        let wrong = || vec![step("cap:nope", &[]), step("", &[])];
        assert!(
            refused_whole(&d, epoch("epoch:new", None), &[], wrong()).starts_with(
                "`sequence` is required to CREATE DesignEpoch 'epoch:new': the highest existing"
            )
        );
        let mut arrived = epoch("epoch:new", Some(40));
        arrived.status = Some("arrived".into());
        assert!(
            refused_whole(&d, arrived, &[], wrong())
                .starts_with("`plan_epoch` does not move an epoch's status")
        );
        // A null that unsets nothing is refused after the write when no step is given, as reflow2 refuses it, and
        // before a step is read when one is: the same words, and nothing written either way once the call path
        // discards the batch.
        let status_nulled = ["status".to_string()];
        let words = "`status` on DesignEpoch cannot be unset: a null never resets a status to its default. To change \
                     it, re-send this call with the status you mean; omit the field to keep it. Nothing was written.";
        assert_eq!(
            refused_whole(&d, epoch("epoch:open", None), &status_nulled, wrong()),
            words
        );
        assert_eq!(
            refusal(plan(
                &mut batch(&d),
                epoch("epoch:open", None),
                &status_nulled,
                vec![]
            )),
            words
        );
        // A null for a field that may be unset unsets it, with steps as without.
        put(
            &d,
            "DesignEpoch",
            "epoch:said",
            &[
                ("name", "Said"),
                ("epoch_type", "milestone"),
                ("description", "To be unset"),
                ("status", "planned"),
            ],
        );
        let mut b = batch(&d);
        let planned = plan(
            &mut b,
            epoch("epoch:said", Some(50)),
            &["description".to_string()],
            vec![step("cap:a", &[])],
        )
        .unwrap();
        assert_eq!(planned.written.unset, ["description"]);
        assert!(
            !planned
                .written
                .record
                .properties
                .contains_key("description")
        );
        assert_eq!(planned.plan.items, 1);
    }

    #[test]
    fn a_circle_the_call_would_close_is_refused_and_one_there_before_is_said() {
        let d = farm();
        // Among the call's own needs, three steps round.
        assert_eq!(
            refused_whole(
                &d,
                epoch("epoch:open", None),
                &[],
                vec![
                    step("cap:store-opens", &["cap:record-is-read"]),
                    step("cap:record-is-written", &["cap:store-opens"]),
                    step("cap:record-is-read", &["cap:record-is-written"]),
                ]
            ),
            not_scheduled(
                "epoch:open",
                &[
                    "the needs run in a circle ('cap:record-is-read' needs 'cap:record-is-written', \
                     'cap:record-is-written' needs 'cap:store-opens', 'cap:store-opens' needs 'cap:record-is-read'); \
                     no step of a circle can be the first, so leave one of these needs out"
                ]
            )
        );
        // With a need drawn before the call, between a scheduled item and a record the call makes a step.
        draw_need(&d, "req:held", "cap:a");
        assert_eq!(
            refused_whole(
                &d,
                epoch("epoch:open", None),
                &[],
                vec![step("cap:a", &["req:held"])]
            ),
            not_scheduled(
                "epoch:open",
                &[
                    "the needs run in a circle ('cap:a' needs 'req:held', 'req:held' needs 'cap:a'); no step of a \
                     circle can be the first, so leave one of these needs out"
                ]
            )
        );
        // A circle drawn by other calls among the items scheduled: the call that plans is not refused for it, with
        // steps or without, and says it.
        let mut b = batch(&d);
        plan(
            &mut b,
            epoch("epoch:open", None),
            &[],
            vec![step("cap:a", &[]), step("cap:b", &["cap:a"])],
        )
        .unwrap();
        b.commit().unwrap();
        draw_need(&d, "cap:a", "req:held");
        let said = "The needs among the items scheduled for 'epoch:open' run in a circle ('cap:a' needs 'req:held', \
                    'req:held' needs 'cap:a'), so there is no longest chain. Take one of those DEPENDS_ON links off \
                    with delete_edge.";
        let mut b = batch(&d);
        let bare = plan(&mut b, epoch("epoch:open", None), &[], vec![]).unwrap();
        assert_eq!(bare.plan.items, 3);
        assert!(bare.plan.critical_path.is_empty());
        assert_eq!(bare.plan.no_critical_path.as_deref(), Some(said));
        let with_a_step = plan(
            &mut b,
            epoch("epoch:open", None),
            &[],
            vec![
                step("cap:store-opens", &["cap:b"]),
                step("cap:b", &["cap:a"]),
            ],
        )
        .unwrap();
        assert_eq!(
            with_a_step.plan.needs,
            [
                need("cap:store-opens", "cap:b", false),
                need("cap:b", "cap:a", true)
            ]
        );
        assert_eq!(with_a_step.plan.items, 4);
        assert_eq!(with_a_step.plan.no_critical_path.as_deref(), Some(said));
    }

    #[test]
    fn with_no_steps_the_plan_says_what_the_increment_holds() {
        let d = farm();
        let mut b = batch(&d);
        let new = plan(&mut b, epoch("epoch:first-write", Some(30)), &[], vec![]).unwrap();
        assert_eq!(
            new.plan,
            IncrementPlan {
                no_steps: Some(
                    "'epoch:first-write' holds no steps: nothing is scheduled for it. Give `steps` to plan_epoch, \
                     each a record of this design with what it needs first, and each is scheduled for it in the \
                     same call."
                        .into()
                ),
                ..IncrementPlan::default()
            }
        );
        // One item and no need: no chain, and why.
        let held = plan(&mut b, epoch("epoch:open", None), &[], vec![]).unwrap();
        assert_eq!(
            held.plan,
            IncrementPlan {
                items: 1,
                no_critical_path: Some(
                    "No item scheduled for 'epoch:open' needs another item scheduled for it, so there is no chain \
                     of needs."
                        .into()
                ),
                ..IncrementPlan::default()
            }
        );
        // A need to a record that is not scheduled for the increment is not followed.
        drop(b);
        draw_need(&d, "req:held", "cap:a");
        let mut b = batch(&d);
        let still = plan(&mut b, epoch("epoch:open", None), &[], vec![]).unwrap();
        assert_eq!(still.plan, held.plan);
    }

    #[test]
    fn of_two_chains_of_one_length_the_one_whose_ids_come_first_is_given() {
        let needs = |pairs: &[(&str, &str)]| -> (Needs, BTreeSet<String>) {
            let mut needs = Needs::new();
            let mut items = BTreeSet::new();
            for (item, needed) in pairs {
                needs
                    .entry((*item).to_string())
                    .or_default()
                    .insert((*needed).to_string());
                items.insert((*item).to_string());
                items.insert((*needed).to_string());
            }
            (needs, items)
        };
        let chain = |pairs: &[(&str, &str)]| {
            let (needs, items) = needs(pairs);
            chain_of(&needs, &items)
        };
        // Two chains of three from one first item: they differ in the second, and `b` comes before `c`.
        assert_eq!(
            chain(&[("b", "a"), ("z", "b"), ("c", "a"), ("d", "c")]),
            Chain::Longest(ids(&["a", "b", "z"]))
        );
        // Two chains of two with different first items.
        assert_eq!(
            chain(&[("x", "m"), ("y", "k")]),
            Chain::Longest(ids(&["k", "y"]))
        );
        // Two chains of three that end in one item: they differ in the first.
        assert_eq!(
            chain(&[("end", "p"), ("end", "q"), ("p", "s"), ("q", "r")]),
            Chain::Longest(ids(&["r", "q", "end"]))
        );
        // The longer wins whatever its ids.
        assert_eq!(
            chain(&[("b", "a"), ("y", "z"), ("x", "y")]),
            Chain::Longest(ids(&["z", "y", "x"]))
        );
        // A circle, said from its least id, with an item outside it that needs one of its items.
        assert_eq!(
            chain(&[("n", "m"), ("m", "k"), ("k", "n"), ("a", "k")]),
            Chain::Circle(ids(&["k", "n", "m"]))
        );
        let (none, items) = needs(&[]);
        assert_eq!(chain_of(&none, &items), Chain::NoNeed);
        // A long chain is read item by item, with no call inside a call.
        let long: Vec<String> = (0..20_000).map(|n| format!("step:{n:05}")).collect();
        let pairs: Vec<(&str, &str)> = long
            .windows(2)
            .map(|w| (w[1].as_str(), w[0].as_str()))
            .collect();
        assert_eq!(chain(&pairs), Chain::Longest(long.clone()));

        // Through the call: two chains of two, and the tie goes to the ids that come first.
        let d = farm();
        let mut b = batch(&d);
        let planned = plan(
            &mut b,
            epoch("epoch:open", None),
            &[],
            vec![
                step("cap:store-opens", &[]),
                step("cap:record-is-written", &["cap:store-opens"]),
                step("cap:a", &[]),
                step("cap:b", &["cap:a"]),
            ],
        )
        .unwrap();
        assert_eq!(planned.plan.items, 5);
        assert_eq!(planned.plan.critical_path, ids(&["cap:a", "cap:b"]));
    }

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

    #[test]
    fn a_step_is_read_with_a_null_for_whatever_it_leaves_out() {
        let steps: Vec<Step> = serde_json::from_value(serde_json::json!([
            {"item_id": "cap:a"},
            {"item_id": "cap:b", "item_type": null, "modality": null, "needs": null},
            {"item_id": "cap:c", "item_type": "Capability", "modality": "required", "needs": ["cap:a"]},
        ]))
        .unwrap();
        assert_eq!(steps[0], step("cap:a", &[]));
        assert_eq!(steps[1], step("cap:b", &[]));
        assert_eq!(
            steps[2],
            Step {
                item_id: "cap:c".into(),
                item_type: Some("Capability".into()),
                modality: Some("required".into()),
                needs: vec!["cap:a".into()],
            }
        );
        assert!(
            serde_json::from_value::<Step>(
                serde_json::json!({"item_id": "cap:a", "fate": "stays"})
            )
            .is_err()
        );
    }

    #[test]
    fn the_order_of_needs_places_each_item_after_what_it_needs_and_the_least_id_first() {
        let set = |list: &[&str]| -> BTreeSet<String> { ids(list).into_iter().collect() };
        // Every end of each item's links is handed in, the ones outside the set too.
        let order = |b: &dyn Writer, items: &BTreeSet<String>| {
            let ends = |item: &String| -> BTreeSet<String> {
                let links = b.links_out(item, Some(names::link::DEPENDS_ON)).unwrap();
                links.map(|link| link.unwrap().to).collect()
            };
            order_of_needs(items, items.iter().map(|i| (i.clone(), ends(i))).collect())
        };
        let d = farm();
        let mut b = batch(&d);
        plan(&mut b, epoch("epoch:first-write", Some(30)), &[], example()).unwrap();
        b.commit().unwrap();
        let example = [
            "cap:record-is-read",
            "cap:record-is-written",
            "cap:store-opens",
            "req:nothing-is-lost",
        ];
        // The worked example: the store first, then the least id among the two that are free, and the one it frees
        // before the requirement, by id.
        let b = batch(&d);
        assert_eq!(
            order(&b, &set(&example)),
            NeedsOrder {
                order: ids(&[
                    "cap:store-opens",
                    "cap:record-is-written",
                    "cap:record-is-read",
                    "req:nothing-is-lost"
                ]),
                circle: vec![],
            }
        );
        // A need counts only when both its ends are handed in: without the store, two items are free at once.
        assert_eq!(
            order(&b, &set(&example[..2])).order,
            ids(&["cap:record-is-written", "cap:record-is-read"])
        );
        assert_eq!(
            order(&b, &set(&["req:nothing-is-lost", "cap:record-is-written"])).order,
            ids(&["cap:record-is-written", "req:nothing-is-lost"])
        );
        // No need among them: by id. An id no record holds is placed as any other, and none is no order.
        assert_eq!(
            order(&b, &set(&["req:held", "cap:b", "no:such", "cap:a"])).order,
            ids(&["cap:a", "cap:b", "no:such", "req:held"])
        );
        assert_eq!(order(&b, &BTreeSet::new()), NeedsOrder::default());
        drop(b);
        // A circle among three, an item that waits on it, and one item the needs still order: the free one first,
        // the rest by id, and the circle said from its least id.
        draw_need(&d, "cap:store-opens", "cap:record-is-read");
        draw_need(&d, "cap:b", "cap:a");
        let b = batch(&d);
        let all = [&example[..], &["cap:a", "cap:b"]].concat();
        assert_eq!(
            order(&b, &set(&all)),
            NeedsOrder {
                order: ids(&[
                    "cap:a",
                    "cap:b",
                    "cap:record-is-read",
                    "cap:record-is-written",
                    "cap:store-opens",
                    "req:nothing-is-lost"
                ]),
                circle: ids(&[
                    "cap:record-is-read",
                    "cap:record-is-written",
                    "cap:store-opens"
                ]),
            }
        );
    }
}
