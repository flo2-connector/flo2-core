//! Whether one step of an increment reads done, and what is missing while it does not (the owner's word of 2026-12-28;
//! interface 10, section 11, "`add_change_event`: the argument `finishes`"; detailed design 7, "A step of an increment").
//! flo2-core's own.
//!
//! A step is an item scheduled for a moment. It reads done by its own evidence and nothing is stored for it: a
//! requirement, a function and a question as reflow2 0.105.0 reads them; a check when it passes and a decision when it
//! is accepted (the owner's word of 2026-12-17); and an idea, which is accepted before anything of it is built, when
//! all it became for the same moment is delivered. A decision turned down or replaced is owed nothing.

use std::collections::BTreeSet;

use checks::delivered::ReadsDelivery;
use checks::plans::Open;
use checks::{ChecksError, name_as_shown};
use graph::{Reader, Record};
use schema::names;

use crate::arrival::item_is_delivered;
use crate::below::Below;
use crate::increment::{as_open, open_records, scheduled_near};
use crate::reads::{into, out_of, text, type_holding};

/// The kind of an idea.
const IDEA: &str = "exploratory";
/// The status of a decision the owner's word has accepted.
const ACCEPTED: &str = "accepted";

/// What a step that does not read done is missing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Missing {
    /// No file that stands realizes the function, and it does not say the design change itself delivers it.
    Built(String),
    /// No check that passes and stands covers the function.
    Checked(String),
    /// Something that satisfies the requirement in full, and is delivered.
    Satisfied(String),
    /// The question is not answered.
    Answered(String),
    /// The scheduled check does not pass; the status it reads.
    Passing(String, String),
    /// The decision is not settled; the status it reads.
    Settled(String, String),
    /// The idea became nothing that is scheduled for the same moment.
    Became(String),
}

/// One step, as it reads for one open increment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// The step.
    pub item_id: String,
    /// What it is called, cut as an increment's name is; none when it holds no name.
    pub name: Option<String>,
    /// Whether the name was cut.
    pub name_cut: bool,
    /// The open increment it is scheduled for.
    pub epoch_id: String,
    /// What is missing; empty when it reads done.
    pub missing: Vec<Missing>,
}

fn said<'a>(record: Option<&'a Record>, field: &str, unsaid: &'a str) -> &'a str {
    record
        .and_then(|r| text(&r.properties, field))
        .unwrap_or(unsaid)
}

/// What an idea became that is scheduled for `moment`, or for any when none is named: the requirements and the functions
/// an EVOLVES_INTO link runs to from it and that are wanted, as type and id.
fn became(
    deliveries: &dyn ReadsDelivery,
    view: &dyn Reader,
    idea: &str,
    moment: Option<&str>,
) -> Result<Vec<(String, String)>, ChecksError> {
    let mut found = Vec::new();
    for link in out_of(view, idea, names::link::EVOLVES_INTO)? {
        let Some(t) = type_holding(view, &link.to)?.filter(|t| {
            matches!(
                t.as_str(),
                names::record::REQUIREMENT | names::record::CAPABILITY
            )
        }) else {
            continue;
        };
        let is_due = match moment {
            Some(moment) => view
                .link(names::link::SCHEDULED_FOR, &link.to, moment)?
                .is_some(),
            None => true,
        };
        if is_due && deliveries.item_not_wanted(&t, &link.to)?.is_none() {
            found.push((t, link.to));
        }
    }
    Ok(found)
}

/// Whether a scheduled decision reads done for `moment`.
pub(crate) fn decision_is_done(
    deliveries: &dyn ReadsDelivery,
    view: &dyn Reader,
    id: &str,
    moment: &str,
) -> Result<bool, ChecksError> {
    is_done(deliveries, view, id, Some(moment))
}

/// Whether a decision something needs reads done, whatever moment it is scheduled for: it is accepted and, where it is
/// an idea, everything it became is delivered.
pub(crate) fn idea_is_done(
    deliveries: &dyn ReadsDelivery,
    view: &dyn Reader,
    id: &str,
) -> Result<bool, ChecksError> {
    is_done(deliveries, view, id, None)
}

fn is_done(
    deliveries: &dyn ReadsDelivery,
    view: &dyn Reader,
    id: &str,
    moment: Option<&str>,
) -> Result<bool, ChecksError> {
    let decision = view.record(names::record::DECISION, id)?;
    if said(decision.as_ref(), "status", "proposed") != ACCEPTED {
        return Ok(false);
    }
    if said(decision.as_ref(), "kind", "") != IDEA {
        return Ok(true);
    }
    let all = became(deliveries, view, id, moment)?;
    for (t, item) in &all {
        if !item_is_delivered(deliveries, view, (moment.unwrap_or_default(), t, item))? {
            return Ok(false);
        }
    }
    Ok(!all.is_empty())
}

/// Whether a scheduled decision was turned down or replaced: nothing is owed for it.
pub(crate) fn is_set_down(view: &dyn Reader, id: &str) -> Result<bool, ChecksError> {
    let decision = view.record(names::record::DECISION, id)?;
    Ok(matches!(
        said(decision.as_ref(), "status", "proposed"),
        "rejected" | "superseded"
    ))
}

/// Whether a scheduled check passes: its status says so, and its last run did not fail since. Whoever asks has read first that it was not withdrawn.
pub(crate) fn check_passes(view: &dyn Reader, id: &str) -> Result<bool, ChecksError> {
    let check = view.record(names::record::VERIFICATION, id)?;
    Ok(check.is_some_and(|check| {
        said(Some(&check), "status", "planned") == "passing"
            && !kinds::verification::reconciled::failed_when_it_last_ran(&check.properties)
    }))
}

/// What the item is missing to read done for `moment`; empty when it does, or when nobody wants it any more.
fn missing(
    deliveries: &dyn ReadsDelivery,
    view: &dyn Reader,
    (moment, item_type, id): (&str, &str, &str),
) -> Result<Vec<Missing>, ChecksError> {
    if deliveries.item_not_wanted(item_type, id)?.is_some()
        || item_is_delivered(deliveries, view, (moment, item_type, id))?
    {
        return Ok(Vec::new());
    }
    let own = || id.to_string();
    let record = view.record(item_type, id)?;
    let status = said(record.as_ref(), "status", "");
    Ok(match item_type {
        names::record::REQUIREMENT => vec![Missing::Satisfied(own())],
        names::record::CAPABILITY => {
            let mut all = Vec::new();
            if said(record.as_ref(), "delivery", "") != "model" && !deliveries.is_built(id)? {
                all.push(Missing::Built(own()));
            }
            if !deliveries.is_checked_somewhere(id)? {
                all.push(Missing::Checked(own()));
            }
            all
        }
        names::record::QUESTION if status == "withdrawn" => Vec::new(),
        names::record::QUESTION => vec![Missing::Answered(own())],
        names::record::VERIFICATION => {
            let reads = said(record.as_ref(), "status", "planned");
            vec![Missing::Passing(own(), reads.to_string())]
        }
        _ if is_set_down(view, id)? => Vec::new(),
        _ if status != ACCEPTED => {
            let reads = said(record.as_ref(), "status", "proposed");
            vec![Missing::Settled(own(), reads.to_string())]
        }
        _ => {
            let all = became(deliveries, view, id, Some(moment))?;
            let mut of_each = Vec::new();
            for (t, item) in &all {
                of_each.extend(missing(deliveries, view, (moment, t, item))?);
            }
            match all.is_empty() {
                true => vec![Missing::Became(own())],
                false => of_each,
            }
        }
    })
}

/// The steps `ids`, each for every open increment it is scheduled for, with what it is missing: in the order given, and
/// the increments of one in order of id.
pub fn steps_read<B: Below>(view: &dyn Reader, ids: &[String]) -> Result<Vec<Step>, ChecksError> {
    let deliveries = B::delivery(view, None);
    let open = open_records::<B>(view)?;
    let mut steps = Vec::new();
    for id in ids {
        for epoch in &open {
            if view
                .link(names::link::SCHEDULED_FOR, id, &epoch.id)?
                .is_some()
            {
                steps.extend(step(&*deliveries, view, id, &epoch.id)?);
            }
        }
    }
    Ok(steps)
}

fn step(
    deliveries: &dyn ReadsDelivery,
    view: &dyn Reader,
    id: &str,
    epoch: &str,
) -> Result<Option<Step>, ChecksError> {
    let Some(item_type) = type_holding(view, id)? else {
        return Ok(None);
    };
    let (name, name_cut) = view
        .record(&item_type, id)?
        .as_ref()
        .map_or((None, false), name_as_shown);
    Ok(Some(Step {
        item_id: id.to_string(),
        name,
        name_cut,
        epoch_id: epoch.to_string(),
        missing: missing(deliveries, view, (epoch, &item_type, id))?,
    }))
}

/// The steps of the open increments whose work the change event `event` touches and that do not read done, but for the
/// ones in `named`: what a recorded change is asked about. A change touches a step when it is drawn CHANGED to the step
/// or to something that delivers it, by the chains a write touches an increment by.
pub fn steps_not_named<B: Below>(
    view: &dyn Reader,
    event: &str,
    named: &BTreeSet<String>,
) -> Result<Vec<Step>, ChecksError> {
    let open: Vec<Open> = open_records::<B>(view)?.iter().map(as_open).collect();
    let mut changed = BTreeSet::new();
    if !open.is_empty() {
        for link in out_of(view, event, names::link::CHANGED)? {
            changed.insert(link.to);
        }
    }
    let deliveries = B::delivery(view, None);
    let mut steps = Vec::new();
    for (id, epoch) in scheduled_near(view, &changed, &open)? {
        if named.contains(&id) || is_of_a_named_one(view, &id, named)? {
            continue;
        }
        steps.extend(step(&*deliveries, view, &id, &epoch)?.filter(|s| !s.missing.is_empty()));
    }
    Ok(steps)
}

/// Whether the item is what a named idea became: naming the idea named it.
fn is_of_a_named_one(
    view: &dyn Reader,
    id: &str,
    named: &BTreeSet<String>,
) -> Result<bool, ChecksError> {
    Ok(!named.is_empty()
        && into(view, id, names::link::EVOLVES_INTO)?
            .iter()
            .any(|l| named.contains(&l.from)))
}

/// Of the open increments `ids`, those that hold steps and whose every step reads done or is wanted no more, at least one
/// done: each with how many are done.
pub fn nothing_left<B: Below>(
    view: &dyn Reader,
    ids: &BTreeSet<String>,
) -> Result<Vec<(String, usize)>, ChecksError> {
    let mut all = Vec::new();
    for id in ids {
        // The first unfinished item stops the reading, so an increment still at work costs little.
        if crate::arrival::any_unfinished::<B>(view, id)? {
            continue;
        }
        let read = crate::arrival::unfinished_items::<B>(view, id)?;
        if read.delivered > 0 {
            all.push((id.clone(), read.delivered));
        }
    }
    Ok(all)
}
