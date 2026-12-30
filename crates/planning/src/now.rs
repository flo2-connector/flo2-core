//! The increments, for what is open in a design right now (interface 10, section 11, "`loop_status`: the reply field
//! `open_now`"; detailed design 7, "What is open now"): the one being worked on, the ones with every step done, and when
//! each of the rest last moved. The rest of that reading, what is broken and whom it waits for, is `checks`', which asks
//! this through [`checks::plans::ReadsPlans`].

use std::collections::{BTreeMap, BTreeSet};

use checks::plans::IncrementsNow;
use checks::reports::open_now::{AtWork, Item, LISTED, Listed, Moved, day_of};
use checks::{ChecksError, Until};
use graph::{Reader, Record};
use schema::names;
use views::Kept;

use crate::below::Below;
use crate::increment::{as_open, next_in_current, open_records};
use crate::open_increments::what_moves;
use crate::reads::{into, record_by_id, text};
use crate::step::nothing_left;

/// The open increments as they stand now. `held` is the increment the session said it works on, if it holds one. Stopped
/// when `until` is past, since a part of the answer would read as the whole.
pub fn increments_now<B: Below>(
    view: &dyn Reader,
    kept: &dyn Kept,
    held: Option<&str>,
    until: Until,
) -> Result<IncrementsNow, ChecksError> {
    let in_time = || match until.is_past() {
        true => Err(ChecksError::Stopped),
        false => Ok(()),
    };
    let mut now = IncrementsNow::default();
    let increments = open_records::<B>(view)?;
    if !increments.is_empty()
        && let Some(next) = next_in_current::<B>(view, kept, held, LISTED)?
        && let (Some(id), Some(plan)) = (next.current.current, next.scheduled)
    {
        let found = next.current.open.into_iter().find(|o| o.epoch_id == id);
        now.at_work = found.map(|epoch| AtWork {
            increment: Item::called(&epoch.epoch_id, &epoch.name),
            done: plan.delivered,
            left: plan.unfinished,
            next: plan
                .next
                .into_iter()
                .map(|i| Item {
                    id: i.item_id,
                    name: i.name,
                })
                .collect(),
        });
    }
    in_time()?;
    let ids: BTreeSet<String> = increments.iter().map(|e| e.id.clone()).collect();
    let done: BTreeSet<String> = nothing_left::<B>(view, &ids)?
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    now.to_close = Listed {
        count: done.len(),
        first: increments
            .iter()
            .filter(|e| done.contains(&e.id))
            .take(LISTED)
            .map(Item::of)
            .collect(),
    };
    in_time()?;
    let mut days = BTreeMap::new();
    for epoch in increments.iter().filter(|e| !done.contains(&e.id)) {
        in_time()?;
        // One no change ever named was not begun: that it has not moved says nothing.
        if let Some(on) = last_moved(view, &epoch.id, &mut days)? {
            let epoch = as_open(epoch);
            let item = Item::called(&epoch.epoch_id, &epoch.name);
            now.moved.push(Moved { item, on });
        }
    }
    let current = now.at_work.as_ref().map(|w| w.increment.id.as_str());
    now.moved_last = now
        .moved
        .iter()
        .max_by(|a, b| a.on.cmp(&b.on).then_with(|| b.item.id.cmp(&a.item.id)))
        .filter(|last| Some(last.item.id.as_str()) != current)
        .filter(|last| {
            // On the same day as the current one, nothing says that another is worked on.
            let of_current = now
                .moved
                .iter()
                .find(|m| Some(m.item.id.as_str()) == current);
            of_current.is_none_or(|c| c.on < last.on)
        })
        .cloned();
    Ok(now)
}

/// The day the change `event` was made, as it says itself, or the day it was recorded when it says none.
fn day_made(view: &dyn Reader, event: &Record) -> Result<Option<String>, ChecksError> {
    if let Some(day) = text(&event.properties, "detected_at").and_then(day_of) {
        return Ok(Some(day));
    }
    let stamps = view.stamps(&event.record_type, &event.id)?;
    Ok(stamps.and_then(|s| s.created).as_deref().and_then(day_of))
}

/// The day of the newest change that named something scheduled for the increment, or something that delivers it: what
/// `loop_status`' `changes_since_it_moved` counts by. `days` keeps the day of each change read already.
fn last_moved(
    view: &dyn Reader,
    epoch: &str,
    days: &mut BTreeMap<String, Option<String>>,
) -> Result<Option<String>, ChecksError> {
    let mut last: Option<String> = None;
    for scheduled in into(view, epoch, names::link::SCHEDULED_FOR)? {
        let Some(item) = record_by_id(view, &scheduled.from)? else {
            continue;
        };
        for watched in what_moves(view, &item.record_type, &item.id)? {
            for change in into(view, &watched, names::link::CHANGED)? {
                let day = match days.get(&change.from) {
                    Some(known) => known.clone(),
                    None => {
                        let day = match view.record(names::record::CHANGE_EVENT, &change.from)? {
                            Some(event) => day_made(view, &event)?,
                            None => None,
                        };
                        days.insert(change.from.clone(), day.clone());
                        day
                    }
                };
                last = last.max(day);
            }
        }
    }
    Ok(last)
}
