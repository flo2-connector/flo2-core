//! What is open in a design right now, read for the person who runs or repairs the thing it describes (interface 10,
//! section 11, "`loop_status`: the reply field `open_now`"; detailed design 7): the increment being worked on, what waits to
//! be closed, what is broken, what may have been fixed and nobody said so, whom it waits for, and what has not moved.
//! flo2-core's own, on the owner's word of 2026-12-27.
//!
//! Each part is a reading that stands elsewhere where there is one, so it cannot say otherwise than that one: the current
//! increment and an increment with nothing left (the module `planning`, by [`ReadsPlans`]), a cause nobody looked for
//! (`causes_not_looked_for.rs`), a defect a change may have fixed (`gaps/defect_overtaken_by_change.rs`), an open question
//! (`questions.rs`) and a decision a person was asked to settle (`loop_status.rs`).
//!
//! No clock is read here. What has not moved is kept with the day each last moved, and [`LastMoved::before`] is
//! asked with a day, so that a reading kept while a design is closed does not grow old.

use std::collections::BTreeSet;

use graph::{Reader, Record};
use views::Kept;

use crate::gaps::common::text;
use crate::gaps::defect_overtaken_by_change::open_defects;
use crate::gaps::stands::Stands;
use crate::plans::ReadsPlans;
use crate::reports::causes_not_looked_for::causes_not_looked_for;
use crate::reports::loop_status::assigned_decisions;
use crate::reports::questions::open_questions_among;
use crate::shown::{cut_name, name_as_shown};
use crate::{ChecksError, Until};

/// How many of each part are kept by name; every count is whole.
pub const LISTED: usize = 3;

/// A record as it is named here.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Item {
    /// Its id.
    pub id: String,
    /// What it is called, cut as an increment's name is; none when it says nothing.
    pub name: Option<String>,
}

/// How many there are, and the first few.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Listed {
    /// How many.
    pub count: usize,
    /// The first [`LISTED`].
    pub first: Vec<Item>,
}

/// The increment being worked on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AtWork {
    /// The increment.
    pub increment: Item,
    /// How many of its steps read done.
    pub done: usize,
    /// How many are left.
    pub left: usize,
    /// The first of those left, in the order their needs give.
    pub next: Vec<Item>,
}

/// Something that waits for a person.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Waits {
    /// The question or the decision.
    pub item: Item,
    /// Whom it waits for; none for a question put to nobody by name.
    pub on: Option<String>,
}

/// Open work, and the day it last moved.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Moved {
    /// The increment or the defect.
    pub item: Item,
    /// The day, as `YYYY-MM-DD`.
    pub on: String,
}

/// When each piece of open work last moved, in days and not in ages, so that it stays right however long it is kept.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LastMoved {
    /// Every day, the longest ago first.
    days: Vec<String>,
    /// The first [`LISTED`] of them, by name.
    first: Vec<Moved>,
}

impl LastMoved {
    /// Of these pieces of work, in any order.
    pub fn of(mut moved: Vec<Moved>) -> Self {
        moved.sort_by(|a, b| (&a.on, &a.item.id).cmp(&(&b.on, &b.item.id)));
        let days = moved.iter().map(|m| m.on.clone()).collect();
        moved.truncate(LISTED);
        Self { days, first: moved }
    }

    /// What has not moved since before `day`: how much, and the first few, the longest ago first.
    pub fn before(&self, day: &str) -> (usize, Vec<Moved>) {
        let count = self.days.partition_point(|on| on.as_str() < day);
        (count, self.first.iter().take(count).cloned().collect())
    }
}

/// What is open in one design.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpenNow {
    /// The increment being worked on, as `what_next` answers it.
    pub at_work: Option<AtWork>,
    /// The open increment that moved last, when it is another than that one.
    pub moved_last: Option<Moved>,
    /// The open increments with every step done, which wait for the owner to close them.
    pub to_close: Listed,
    /// The defects that read open and that no recorded change may have fixed, the newest first.
    pub broken: Listed,
    /// The findings of a defect that say nobody has looked for its cause.
    pub cause_not_looked_for: Listed,
    /// The defects that read open though a recorded change may have fixed them, the newest first.
    pub fix_not_confirmed: Listed,
    /// How many questions and decisions wait for a person.
    pub waiting: usize,
    /// The first [`LISTED`] of them: the questions, then the decisions.
    pub waits_for: Vec<Waits>,
    /// When each piece of open work last moved: the increments that were begun and are not done, and the broken things. One
    /// whose day is not known is not among them.
    pub moved: LastMoved,
}

impl OpenNow {
    /// Whether nothing is open: what has not moved is open under another part.
    pub fn is_nothing(&self) -> bool {
        self.at_work.is_none()
            && self.to_close.count == 0
            && self.broken.count == 0
            && self.cause_not_looked_for.count == 0
            && self.fix_not_confirmed.count == 0
            && self.waiting == 0
    }
}

/// The day a text that begins with a date says, or none.
pub fn day_of(said: &str) -> Option<String> {
    let day = said.trim().get(..10)?;
    schema::dates::parse_day(day).map(|_| day.to_string())
}

/// The day the record says under `property`, or the day it was made when it says none.
fn day_said(
    view: &dyn Reader,
    record: &Record,
    property: &str,
) -> Result<Option<String>, ChecksError> {
    if let Some(day) = text(&record.properties, property).and_then(day_of) {
        return Ok(Some(day));
    }
    let stamps = view.stamps(&record.record_type, &record.id)?;
    Ok(stamps.and_then(|s| s.created).as_deref().and_then(day_of))
}

impl Item {
    /// The record, by what it is called.
    pub fn of(record: &Record) -> Self {
        Self {
            id: record.id.clone(),
            name: name_as_shown(record).0,
        }
    }

    /// The record `id`, called `name`.
    pub fn called(id: &str, name: &str) -> Self {
        let name = cut_name(name).unwrap_or_else(|| name.to_string());
        Self {
            id: id.to_string(),
            name: Some(name).filter(|n| !n.trim().is_empty()),
        }
    }
}

/// The first few of `items`, the newest first, and how many there are.
fn newest_first(mut items: Vec<(Option<String>, Item)>) -> Listed {
    items.sort_by(|(a, x), (b, y)| b.cmp(a).then_with(|| x.id.cmp(&y.id)));
    Listed {
        count: items.len(),
        first: items.into_iter().take(LISTED).map(|(_, i)| i).collect(),
    }
}

/// What is open. `plans` reads the increments; `held` is the increment the session said it works on, if it holds one. Stopped when `until` is past, since a part of the answer would read as the whole.
pub fn open_now(
    view: &dyn Reader,
    kept: &dyn Kept,
    held: Option<&str>,
    until: Until,
    plans: &dyn ReadsPlans,
) -> Result<OpenNow, ChecksError> {
    let in_time = || match until.is_past() {
        true => Err(ChecksError::Stopped),
        false => Ok(()),
    };
    view.hold_links();
    let mut open = OpenNow::default();

    // ---- The increments ----
    let increments = plans.increments_now(view, kept, held, until)?;
    open.at_work = increments.at_work;
    open.moved_last = increments.moved_last;
    open.to_close = increments.to_close;
    let mut moved = increments.moved;
    in_time()?;

    // ---- What is broken ----
    let (mut broken, mut maybe_fixed) = (Vec::new(), Vec::new());
    for defect in open_defects(view, kept)? {
        in_time()?;
        let day = day_said(view, &defect.fact, "valid_from")?;
        let item = Item::of(&defect.fact);
        if defect.may_be_fixed() {
            maybe_fixed.push((day, item));
            continue;
        }
        // It moved when it was recorded, or when what it says was last changed.
        let stamps = view.stamps(&defect.fact.record_type, &defect.fact.id)?;
        let changed = stamps.and_then(|s| s.changed).as_deref().and_then(day_of);
        if let Some(on) = day.clone().max(changed) {
            let item = item.clone();
            moved.push(Moved { item, on });
        }
        broken.push((day, item));
    }
    open.broken = newest_first(broken);
    open.fix_not_confirmed = newest_first(maybe_fixed);
    let owed = causes_not_looked_for(view, kept, until)?;
    open.cause_not_looked_for = Listed {
        count: owed.len(),
        first: owed
            .iter()
            .take(LISTED)
            .map(|o| Item::called(&o.finding_id, o.name.as_deref().unwrap_or_default()))
            .collect(),
    };
    in_time()?;

    // ---- Whom it waits for ----
    let questions = open_questions_among(view, kept, &BTreeSet::new(), None)?;
    let decisions = assigned_decisions(view, Stands::of(view, Some(kept)), None)?;
    open.waiting = questions.len() + decisions.len();
    let asked = questions.into_iter().map(|q| Waits {
        item: Item::called(&q.question_id, &q.question),
        on: q.asked_of,
    });
    let to_settle = decisions.into_iter().map(|d| Waits {
        item: Item::called(&d.decision_id, &d.name),
        on: Some(d.approver_id),
    });
    open.waits_for = asked.chain(to_settle).take(LISTED).collect();

    open.moved = LastMoved::of(moved);
    Ok(open)
}
