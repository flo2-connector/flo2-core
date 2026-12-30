//! What moving work sooner asks for: the reading behind the member `sooner` of a write's `increment`, which `tools`
//! asks after the commit of a write that put an item, or a whole increment, before work it stood after (interface 18,
//! section 2; interface 10, section 11; detailed design 15, "Work that is moved sooner"). The first new thing the
//! planning module does (2026-12-30). reflow2 0.105.0 has none of it.
//!
//! It reads the design twice, as it was before the write and as the write left it, and sets the two lines of
//! increments beside each other. So whatever tool changed the order is answered the same, and an order that was said in
//! two writes is answered at the write that turned it.
//!
//! What is needed first is every unfinished step the needs lead to, in whichever increment it stands or in none. What is
//! finished, or wanted no more, is not followed: what it needed is behind it. It counts steps and never time, and it
//! says for how many of the steps no need was drawn, since the answer is only as true as the needs are.
//!
//! It refuses nothing and writes nothing.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

use checks::delivered::ReadsDelivery;
use checks::plans::Open;
use checks::{ChecksError, name_as_shown};
use graph::{Change, ChangeList, Reader};
use schema::names;

use crate::arrival::{
    ScheduleOutcome, any_unfinished, item_is_delivered, scheduled_item, unfinished_by,
};
use crate::below::Below;
use crate::increment::{as_open, line, open_records};
use crate::needs::{Chain, Needs, chain_of, order_of_needs};
use crate::reads::{into, out_of, record_by_id, type_holding};
use crate::step::{idea_is_done, is_set_down};

/// The types a step of an increment may be, which are the types a need is followed to: a need that ends at a part or a
/// material is not a piece of work to finish first.
const STEPS: [&str; 5] = [
    names::record::REQUIREMENT,
    names::record::CAPABILITY,
    names::record::QUESTION,
    names::record::VERIFICATION,
    names::record::DECISION,
];

/// A step as it is named: its id, and its name cut as an increment's name is; none when the record holds none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    /// The step's id.
    pub item_id: String,
    /// What the record is called.
    pub name: Option<String>,
    /// Whether the name was cut.
    pub name_cut: bool,
}

/// One unfinished step that has to be finished before what was moved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NeededFirst {
    /// The step.
    pub step: Named,
    /// The first open increment in the line it is scheduled for; none when it is scheduled for none.
    pub epoch_id: Option<String>,
    /// Whether that increment comes after the one that needs it: the order planned cannot be done as it stands.
    pub planned_later: bool,
}

/// What was moved sooner, and what that asks for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sooner {
    /// The steps that come sooner by themselves, each with the increment it comes in.
    pub items: Vec<(Named, String)>,
    /// The increments that come sooner whole, each with how many of its steps are unfinished.
    pub increments: Vec<(Open, usize)>,
    /// Every unfinished step they need, each after every one it needs.
    pub needs_first: Vec<NeededFirst>,
    /// The steps, among those needed and those moved, that wait on nothing unfinished.
    pub can_start_now: Vec<String>,
    /// The longest chain of needs among them, from the step that waits on nothing to the one that waits on all of it.
    /// Empty when no step waits on another, or when the needs run in a circle.
    pub longest_chain: Vec<String>,
    /// One circle among them, each step needing the next and the last the first. Empty when there is none.
    pub circle: Vec<String>,
    /// The open increments with unfinished work that stood before what was moved and stand after it now, in the line.
    pub pushed_back: Vec<Open>,
    /// How many steps were read: those moved and those needed.
    pub steps: usize,
    /// For how many of them no need is recorded.
    pub no_needs_recorded: usize,
}

/// Where each open increment stands in the line, by id.
fn places<B: Below>(view: &dyn Reader) -> Result<HashMap<String, usize>, ChecksError> {
    let in_line = line(view, &open_records::<B>(view)?)?;
    Ok(in_line
        .into_iter()
        .enumerate()
        .map(|(i, id)| (id, i))
        .collect())
}

/// Whether the entry may have changed the order of the increments themselves.
fn may_reorder(entry: &Change) -> bool {
    match entry {
        Change::RecordCreated { record_type, .. } => record_type == names::record::DESIGN_EPOCH,
        Change::RecordChanged {
            record_type,
            properties,
            ..
        } => {
            record_type == names::record::DESIGN_EPOCH
                && properties.iter().any(|p| p == "sequence" || p == "status")
        }
        Change::LinkCreated { link_type, .. } | Change::LinkDeleted { link_type, .. } => {
            link_type == names::link::PRECEDES
        }
        _ => false,
    }
}

/// Whether the entry may have changed what the line is worked out from: the order, or which increments are open, which an
/// accepted decision that withdraws one changes too. With no such entry the line before the write is the line after it.
fn may_change_the_line(entry: &Change) -> bool {
    let withdraws = |t: &str| t == names::record::DECISION;
    may_reorder(entry)
        || match entry {
            Change::RecordCreated { record_type, .. }
            | Change::RecordChanged { record_type, .. } => withdraws(record_type),
            Change::RecordDeleted { record_type, .. } => {
                withdraws(record_type) || record_type == names::record::DESIGN_EPOCH
            }
            Change::LinkCreated { link_type, .. } | Change::LinkDeleted { link_type, .. } => {
                link_type == names::link::OBSOLETES
            }
            _ => false,
        }
}

/// What the write moved sooner, and what that asks for; none when it moved nothing before work that is unfinished.
/// `before` is the design as it was when the write began, `after` as its commit left it, and `list` what it changed.
/// A write whose list shows no step scheduled and no increment placed reads nothing.
pub fn sooner<B: Below>(
    before: &dyn Reader,
    after: &dyn Reader,
    list: &ChangeList,
) -> Result<Option<Sooner>, ChecksError> {
    let scheduled: BTreeSet<&str> = list
        .entries
        .iter()
        .filter_map(|entry| match entry {
            Change::LinkCreated {
                link_type, from, ..
            } if link_type == names::link::SCHEDULED_FOR => Some(from.as_str()),
            _ => None,
        })
        .collect();
    let reordered = list.entries.iter().any(may_reorder);
    if scheduled.is_empty() && !reordered {
        return Ok(None);
    }
    let open = open_records::<B>(after)?;
    if open.len() < 2 {
        return Ok(None);
    }
    let in_line = line(after, &open)?;
    let now: HashMap<String, usize> = in_line.iter().cloned().zip(0..).collect();
    let was = match list.entries.iter().any(may_change_the_line) {
        true => places::<B>(before)?,
        false => now.clone(),
    };
    let deliveries = &*B::delivery(after, None);
    let mut reading = Reading::<B> {
        after,
        deliveries,
        was,
        now,
        in_line,
        works: HashMap::new(),
        steps: HashMap::new(),
        needs: Needs::new(),
        none_recorded: BTreeSet::new(),
        marker: std::marker::PhantomData,
    };
    let mut found = Sooner::default();
    let mut passed: BTreeSet<usize> = BTreeSet::new();
    // What was moved, by the place in the line it comes in now.
    let mut moved: BTreeMap<usize, BTreeSet<String>> = BTreeMap::new();
    if reordered {
        for place in 0..reading.in_line.len() {
            let id = reading.in_line[place].clone();
            let stood = reading.was.get(&id).copied();
            let over = reading.passed_over(place, stood)?;
            if over.is_empty() {
                continue;
            }
            let unfinished = unfinished_by::<B>(deliveries, after, &id)?.items;
            if unfinished.is_empty() {
                continue;
            }
            passed.extend(over);
            found
                .increments
                .push((called(&open, &id), unfinished.len()));
            moved
                .entry(place)
                .or_default()
                .extend(unfinished.into_iter().map(|(_, id, _)| id));
        }
    }
    for item in scheduled {
        let Some(place) = reading.place_of(item)? else {
            continue;
        };
        // One in the last increment has nothing after it, and one whose increment came sooner whole is said with it.
        let whole = |(open, _): &(Open, usize)| open.epoch_id == reading.in_line[place];
        if place + 1 == reading.in_line.len() || found.increments.iter().any(whole) {
            continue;
        }
        let stood = first_of(&reading.was, before, item)?;
        let now_stood = reading.was.get(&reading.in_line[place]).copied();
        let over = reading.passed_over(place, stood)?;
        let nearer = stood.is_some_and(|stood| now_stood.is_some_and(|now| now < stood));
        if (over.is_empty() && !nearer) || !reading.is_outstanding(item, place)? {
            continue;
        }
        passed.extend(over);
        found
            .items
            .push((reading.named(item)?, reading.in_line[place].clone()));
        moved.entry(place).or_default().insert(item.to_string());
    }
    if moved.is_empty() {
        return Ok(None);
    }
    found.pushed_back = passed
        .into_iter()
        .map(|place| called(&open, &reading.in_line[place]))
        .collect();
    reading.what_they_need(&moved, &mut found)?;
    Ok(Some(found))
}

/// The open increment `id` as it is named.
fn called(open: &[graph::Record], id: &str) -> Open {
    open.iter()
        .find(|epoch| epoch.id == id)
        .map(as_open)
        .unwrap_or_else(|| Open {
            epoch_id: id.to_string(),
            name: String::new(),
            name_cut: false,
        })
}

/// The first place among `places` the item is scheduled for on `view`.
fn first_of(
    places: &HashMap<String, usize>,
    view: &dyn Reader,
    item: &str,
) -> Result<Option<usize>, ChecksError> {
    Ok(out_of(view, item, names::link::SCHEDULED_FOR)?
        .iter()
        .filter_map(|link| places.get(&link.to).copied())
        .min())
}

/// One reading: the two lines, and what was read of each step and increment so far, each once.
struct Reading<'a, B> {
    after: &'a dyn Reader,
    deliveries: &'a dyn ReadsDelivery,
    /// Where each increment that was open stood.
    was: HashMap<String, usize>,
    /// Where each open increment stands.
    now: HashMap<String, usize>,
    in_line: Vec<String>,
    /// Whether the increment at a place holds unfinished work.
    works: HashMap<usize, bool>,
    /// Of each record a need led to: whether it is an unfinished step; none when it is no step at all.
    steps: HashMap<String, Option<bool>>,
    /// The unfinished steps each step needs.
    needs: Needs,
    none_recorded: BTreeSet<String>,
    marker: std::marker::PhantomData<B>,
}

impl<B: Below> Reading<'_, B> {
    /// The places after `place` whose increments stood before `stood`, or stood anywhere when what is asked about stood
    /// nowhere, and hold unfinished work.
    fn passed_over(
        &mut self,
        place: usize,
        stood: Option<usize>,
    ) -> Result<Vec<usize>, ChecksError> {
        let mut over = Vec::new();
        for later in place + 1..self.in_line.len() {
            let Some(was) = self.was.get(&self.in_line[later]) else {
                continue;
            };
            if stood.is_some_and(|stood| *was >= stood) {
                continue;
            }
            let works = match self.works.get(&later) {
                Some(known) => *known,
                None => {
                    let works = any_unfinished::<B>(self.after, &self.in_line[later])?;
                    self.works.insert(later, works);
                    works
                }
            };
            if works {
                over.push(later);
            }
        }
        Ok(over)
    }

    /// The first place in the line the item is scheduled for now.
    fn place_of(&self, item: &str) -> Result<Option<usize>, ChecksError> {
        first_of(&self.now, self.after, item)
    }

    /// Whether the item is owed by the increment at `place`, by the reading every increment's count is made from.
    fn is_outstanding(&self, item: &str, place: usize) -> Result<bool, ChecksError> {
        let Some(item_type) = type_holding(self.after, item)? else {
            return Ok(false);
        };
        let of = (self.in_line[place].as_str(), item_type.as_str(), item);
        Ok(scheduled_item(self.deliveries, self.after, of, "")?.outcome
            == ScheduleOutcome::Outstanding)
    }

    fn named(&self, item: &str) -> Result<Named, ChecksError> {
        let record = record_by_id(self.after, item)?;
        let (name, name_cut) = record.as_ref().map_or((None, false), name_as_shown);
        Ok(Named {
            item_id: item.to_string(),
            name,
            name_cut,
        })
    }

    /// Whether the record a need ends at is an unfinished step, wherever it is scheduled; none when it is no step.
    fn unfinished(&mut self, id: &str) -> Result<Option<bool>, ChecksError> {
        if let Some(known) = self.steps.get(id) {
            return Ok(*known);
        }
        let step = match type_holding(self.after, id)? {
            Some(t) if STEPS.contains(&t.as_str()) => Some(self.is_unfinished(&t, id)?),
            _ => None,
        };
        self.steps.insert(id.to_string(), step);
        Ok(step)
    }

    fn is_unfinished(&self, item_type: &str, id: &str) -> Result<bool, ChecksError> {
        if self.deliveries.item_not_wanted(item_type, id)?.is_some() {
            return Ok(false);
        }
        Ok(match item_type {
            names::record::DECISION => {
                !is_set_down(self.after, id)? && !idea_is_done(self.deliveries, self.after, id)?
            }
            names::record::QUESTION if crate::arrival::is_withdrawn_question(self.after, id)? => {
                false
            }
            _ => !item_is_delivered(self.deliveries, self.after, ("", item_type, id))?,
        })
    }

    /// The unfinished steps `id` needs, read once: where the DEPENDS_ON links out of it run and, for a requirement,
    /// those out of the functions that satisfy it, since the work that meets it is theirs.
    fn read_needs(&mut self, id: &str) -> Result<Vec<String>, ChecksError> {
        if let Some(known) = self.needs.get(id) {
            return Ok(known.iter().cloned().collect());
        }
        if self.none_recorded.contains(id) {
            return Ok(Vec::new());
        }
        let mut carriers = vec![id.to_string()];
        for link in into(self.after, id, names::link::SATISFIES)? {
            if self
                .deliveries
                .item_not_wanted(names::record::CAPABILITY, &link.from)?
                .is_none()
            {
                carriers.push(link.from);
            }
        }
        let mut recorded = false;
        let mut unfinished = BTreeSet::new();
        for from in &carriers {
            for link in out_of(self.after, from, names::link::DEPENDS_ON)? {
                if carriers.contains(&link.to) {
                    continue;
                }
                match self.unfinished(&link.to)? {
                    None => {}
                    Some(owed) => {
                        recorded = true;
                        if owed {
                            unfinished.insert(link.to);
                        }
                    }
                }
            }
        }
        if !recorded {
            self.none_recorded.insert(id.to_string());
        }
        let ends = unfinished.iter().cloned().collect();
        self.needs.insert(id.to_string(), unfinished);
        Ok(ends)
    }

    /// Everything the moved steps need, followed from each place they come in, and what the needs give of it.
    fn what_they_need(
        &mut self,
        moved: &BTreeMap<usize, BTreeSet<String>>,
        found: &mut Sooner,
    ) -> Result<(), ChecksError> {
        let mut all: BTreeSet<String> = moved.values().flatten().cloned().collect();
        let were_moved = all.clone();
        let mut planned_later = BTreeSet::new();
        for (place, items) in moved {
            let mut seen: BTreeSet<String> = items.clone();
            let mut queue: VecDeque<String> = items.iter().cloned().collect();
            while let Some(id) = queue.pop_front() {
                for needed in self.read_needs(&id)? {
                    if !seen.insert(needed.clone()) {
                        continue;
                    }
                    if self.place_of(&needed)?.is_some_and(|at| at > *place) {
                        planned_later.insert(needed.clone());
                    }
                    queue.push_back(needed);
                }
            }
            all.extend(seen);
        }
        let ordered = order_of_needs(&all, self.needs.clone());
        for id in ordered.order.iter().filter(|id| !were_moved.contains(*id)) {
            found.needs_first.push(NeededFirst {
                step: self.named(id)?,
                epoch_id: self.place_of(id)?.map(|at| self.in_line[at].clone()),
                planned_later: planned_later.contains(id),
            });
        }
        found.can_start_now = ordered
            .order
            .into_iter()
            .filter(|id| self.needs.get(id).is_none_or(BTreeSet::is_empty))
            .collect();
        found.circle = ordered.circle;
        let waits: Needs = std::mem::take(&mut self.needs)
            .into_iter()
            .filter(|(_, needed)| !needed.is_empty())
            .collect();
        if let Chain::Longest(chain) = chain_of(&waits, &all) {
            found.longest_chain = chain;
        }
        found.steps = all.len();
        found.no_needs_recorded = self.none_recorded.len();
        Ok(())
    }
}
