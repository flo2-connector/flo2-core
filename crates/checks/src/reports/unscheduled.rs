//! What is accepted and scheduled for nothing: the reading behind the member `accepted_unscheduled` of a write's
//! `increment`, which `tools` asks after a write's commit, and behind the field `accepted_unscheduled` of
//! `loop_status`'s and `graph_report`'s replies, which their handlers ask (interface 6, section 3; interface 10,
//! section 11; detailed design 7, "What is accepted and scheduled for nothing"). It is the seventh step of the
//! increment "increments have teeth" (2026-12-17): the act of accepting names the increment the work goes to, and
//! this is the net behind it.
//!
//! It is no report and no check: it runs no check and writes nothing. reflow2 0.105.0 has none of it.
//!
//! Two kinds of record are looked at: a Requirement whose `status` reads `accepted`, and an idea, which is a
//! Decision whose `kind` reads `exploratory` and whose `status` reads `accepted`. One is listed unless something
//! holds it. A record is held when a SCHEDULED_FOR link leaves it to a moment still to come: a DesignEpoch that
//! reads `planned` or `deferred`, or a Release that reads `planned`. A requirement is also held through what
//! carries it, a capability that satisfies it or a requirement it was split into; an idea through what it became.
//! What is delivered is not listed, and neither is what an accepted decision has withdrawn or what an accepted
//! ruling parks. A requirement marked `dropped` carries nothing and answers for no idea, as a withdrawn one does.
//!
//! Nothing is worked out here a second time. Delivery is [`item_is_delivered`], the reading `arrival_delta` and
//! every increment's count are made from, for a requirement and for an idea alike, so a change to what reads
//! delivered changes this reading in that one place. What a requirement was split into is `Deliveries::pieces`;
//! what leaves a requirement alone is the three readings the check for requirements nothing satisfies uses; whether
//! what an idea became has landed is the reading the check for an overtaken idea uses; and a name is shown as an
//! increment's item is shown.
//!
//! Whether an accepted decision has withdrawn a record is one definition, `kinds`', read two ways. The reports
//! read the set `views` keeps. After a write nothing may be scanned (interface 7, rule 10), and that set is built
//! by a scan the first time it is asked for, so for the few records a write accepted the same definition is asked
//! of one record's own links ([`crate::reads::is_withdrawn`]), as `views` moves the set forward at each commit.

use std::collections::{BTreeSet, HashMap};

use graph::{Reader, Record, Value};
use schema::names;
use views::Kept;

use crate::gaps::common::{into, is_concluded, is_parked, out_of, record_by_id, text};
use crate::gaps::decision_overtaken_by_promotion::promotion_has_landed;
use crate::gaps::deliveries::Deliveries;
use crate::gaps::delivery::{SPLIT_DEPTH, Standing};
use crate::reports::arrival::item_is_delivered;
use crate::reports::increment::{Open, name_as_shown, open_records};
use crate::shared::is_a_statement;
use crate::{ChecksError, Until};

/// The status of a record the owner's word has accepted.
const ACCEPTED: &str = "accepted";

/// The `kind` of a Decision that is an idea, as the brainstorm skill records one.
const IDEA: &str = "exploratory";

/// One record that is accepted and scheduled for nothing, as it is named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnscheduledItem {
    /// The record's id.
    pub item_id: String,
    /// Its type: `Requirement` or `Decision`.
    pub item_type: String,
    /// Its name, cut as an increment's name is cut; none when the record holds no name, or a blank one.
    pub name: Option<String>,
    /// Whether the name was cut.
    pub name_cut: bool,
}

/// Every accepted requirement and idea of a design that is scheduled for nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AcceptedUnscheduled {
    /// How many there are: whole, whatever `items` shows.
    pub count: usize,
    /// The first of them in order of id, as many as were asked for.
    pub items: Vec<UnscheduledItem>,
    /// Whether the call's time was used before every record was looked at. `count` is then 0 and `items` empty:
    /// a count of a part would read as the whole.
    pub not_computed: bool,
}

/// One reading: the view, how withdrawn is asked, and what has been read of the moments so far.
struct Looked<'a> {
    view: &'a dyn Reader,
    /// The reading of delivery, which also says what an accepted decision has withdrawn: from the set the design keeps,
    /// for a report, and from the one record's own links after a write, where the set may not be built.
    deliveries: Deliveries<'a>,
    /// Each moment looked at, and whether it is still to come. The open increments are put in before the first
    /// record is looked at, so a link to one of them costs no read.
    moments: HashMap<String, bool>,
}

impl<'a> Looked<'a> {
    fn new(view: &'a dyn Reader, kept: Option<&'a dyn Kept>, open: &[String]) -> Self {
        Self {
            view,
            deliveries: Deliveries::of(view, kept),
            moments: open.iter().map(|id| (id.clone(), true)).collect(),
        }
    }

    fn withdrawn(&self, id: &str) -> Result<bool, ChecksError> {
        self.deliveries.is_withdrawn(id)
    }

    /// Whether a moment is still to come: a DesignEpoch that reads `planned` or `deferred`, or a Release that reads
    /// `planned`. One that states no status reads its type's default, `arrived` for an epoch and `planned` for a
    /// release. Each moment is read once.
    fn still_to_come(&mut self, moment: &str) -> Result<bool, ChecksError> {
        if let Some(known) = self.moments.get(moment) {
            return Ok(*known);
        }
        let coming = match record_by_id(self.view, moment)? {
            Some(record) if record.record_type == names::record::DESIGN_EPOCH => matches!(
                text(&record.properties, "status").unwrap_or("arrived"),
                "planned" | "deferred"
            ),
            Some(record) if record.record_type == names::record::RELEASE => {
                text(&record.properties, "status").unwrap_or("planned") == "planned"
            }
            _ => false,
        };
        // What was to happen at a moment that was withdrawn is scheduled for nothing.
        let coming = coming && !self.withdrawn(moment)?;
        self.moments.insert(moment.to_string(), coming);
        Ok(coming)
    }

    /// Whether the record is held: a SCHEDULED_FOR link leaves it to a moment still to come.
    fn held(&mut self, id: &str) -> Result<bool, ChecksError> {
        for link in out_of(self.view, id, names::link::SCHEDULED_FOR)? {
            if self.still_to_come(&link.to)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether something carries the requirement, and whether anything satisfies it or it was split at all. A
    /// capability that satisfies it carries it when the capability is held; a requirement it was split into
    /// carries it when that requirement is held or carried in turn. A carrier an accepted decision has withdrawn
    /// carries nothing. Each requirement is looked at
    /// once, to the depth delivery reads a split to.
    fn carried(
        &mut self,
        id: &str,
        depth: usize,
        seen: &mut BTreeSet<String>,
    ) -> Result<(bool, bool), ChecksError> {
        let satisfiers = into(self.view, id, names::link::SATISFIES)?;
        let children = self.deliveries.pieces(id)?.stand;
        let any = !satisfiers.is_empty() || !children.is_empty();
        for link in &satisfiers {
            if self.held(&link.from)? && !self.withdrawn(&link.from)? {
                return Ok((true, any));
            }
        }
        if depth > 0 {
            for child in &children {
                if !seen.insert(child.clone()) {
                    continue;
                }
                if self.held(child)? || self.carried(child, depth - 1, seen)?.0 {
                    return Ok((true, any));
                }
            }
        }
        Ok((false, any))
    }

    /// Whether an accepted requirement is scheduled for nothing. The asks are in the order of what they cost, and
    /// delivery is asked only when something satisfies the requirement or it was split, since it is read from
    /// those two.
    fn requirement_is_unscheduled(&mut self, record: &Record) -> Result<bool, ChecksError> {
        let id = record.id.as_str();
        if self.held(id)? {
            return Ok(false);
        }
        let mut seen = BTreeSet::from([id.to_string()]);
        let (carried, any) = self.carried(id, SPLIT_DEPTH, &mut seen)?;
        if carried {
            return Ok(false);
        }
        // One that would read delivered if its links said how much they cover owes that answer and no place in an
        // increment: it is asked about where delivery is read, and listed here if the answer is a part.
        if any
            && matches!(
                self.deliveries.standing(id)?,
                Standing::Delivered(_) | Standing::NotSaid(_)
            )
        {
            return Ok(false);
        }
        // Nor does one that waits on whether a function marked `planned` is built: that is asked there too, and it is
        // listed here once the answer is that it is not.
        if any && self.deliveries.waits_on_whether_built(id, SPLIT_DEPTH)? {
            return Ok(false);
        }
        if is_a_statement(&record.properties)
            || is_parked(self.view, id)?
            || is_concluded(self.view, id)?
        {
            return Ok(false);
        }
        Ok(!self.withdrawn(id)?)
    }

    /// Whether an accepted idea is scheduled for nothing. What it became answers for it when that record is held,
    /// or has landed by the reading the check for an overtaken idea uses, and no accepted decision has withdrawn
    /// it and it is no dropped requirement.
    fn idea_is_unscheduled(&mut self, record: &Record) -> Result<bool, ChecksError> {
        let id = record.id.as_str();
        if self.held(id)? {
            return Ok(false);
        }
        for link in out_of(self.view, id, names::link::EVOLVES_INTO)? {
            let Some(heir) = record_by_id(self.view, &link.to)? else {
                continue;
            };
            let answers = self.held(&heir.id)?
                || promotion_has_landed(&self.deliveries, &heir.record_type, &heir)?;
            if answers && self.deliveries.not_wanted(&heir.id)?.is_none() {
                return Ok(false);
            }
        }
        if item_is_delivered(&self.deliveries, self.view, names::record::DECISION, id)? {
            return Ok(false);
        }
        if is_parked(self.view, id)? {
            return Ok(false);
        }
        Ok(!self.withdrawn(id)?)
    }

    /// Whether the record is one this reading lists: an accepted requirement, or an accepted idea, that is
    /// scheduled for nothing. A record of another type, at another status, or a decision that is not an idea, is
    /// never listed.
    fn listed(&mut self, record: &Record) -> Result<bool, ChecksError> {
        if text(&record.properties, "status") != Some(ACCEPTED) {
            return Ok(false);
        }
        match record.record_type.as_str() {
            names::record::REQUIREMENT => self.requirement_is_unscheduled(record),
            names::record::DECISION if text(&record.properties, "kind") == Some(IDEA) => {
                self.idea_is_unscheduled(record)
            }
            _ => Ok(false),
        }
    }
}

fn item(record: &Record) -> UnscheduledItem {
    let (name, name_cut) = name_as_shown(record);
    UnscheduledItem {
        item_id: record.id.clone(),
        item_type: record.record_type.clone(),
        name,
        name_cut,
    }
}

/// Which of the records a write left newly accepted are scheduled for nothing, in order of id. `accepted` is each
/// record the write's list of changes shows made, or with its `status` changed, by type and id; `open` is the open
/// increments the caller has already read. Each record is read once: one that does not read `accepted`, or is a
/// decision that is not an idea, is passed over. With no open increment nothing is read and nothing is answered:
/// a design with no increment is asked nothing.
pub fn unscheduled_among(
    view: &dyn Reader,
    accepted: &[(String, String)],
    open: &[Open],
) -> Result<Vec<UnscheduledItem>, ChecksError> {
    if accepted.is_empty() || open.is_empty() {
        return Ok(Vec::new());
    }
    let open: Vec<String> = open.iter().map(|o| o.epoch_id.clone()).collect();
    let mut looked = Looked::new(view, None, &open);
    let records: BTreeSet<(&str, &str)> = accepted
        .iter()
        .filter(|(record_type, _)| {
            matches!(
                record_type.as_str(),
                names::record::REQUIREMENT | names::record::DECISION
            )
        })
        .map(|(record_type, id)| (id.as_str(), record_type.as_str()))
        .collect();
    let mut found = Vec::new();
    for (id, record_type) in records {
        let Some(record) = view.record(record_type, id)? else {
            continue;
        };
        if looked.listed(&record)? {
            found.push(item(&record));
        }
    }
    Ok(found)
}

/// Every accepted requirement and idea of the design that is scheduled for nothing: the whole count, and the first
/// `show` in order of id. Nothing, on a design with no open increment, at the cost of the one ask of the index
/// that finds none. The time is looked at between records, as a run looks at it between checks; when it is used,
/// the answer says it was not computed and counts nothing.
pub fn accepted_unscheduled(
    view: &dyn Reader,
    views: &dyn Kept,
    show: usize,
    until: Until,
) -> Result<Option<AcceptedUnscheduled>, ChecksError> {
    let open: Vec<String> = open_records(view)?.into_iter().map(|r| r.id).collect();
    if open.is_empty() {
        return Ok(None);
    }
    let mut records: Vec<Record> = Vec::new();
    for (record_type, property, value) in [
        (names::record::REQUIREMENT, "status", ACCEPTED),
        (names::record::DECISION, "kind", IDEA),
    ] {
        for record in
            view.records_by_property(record_type, property, &Value::String(value.to_string()))?
        {
            records.push(record?);
        }
    }
    records.sort_by(|a, b| (&a.id, &a.record_type).cmp(&(&b.id, &b.record_type)));
    let mut looked = Looked::new(view, Some(views), &open);
    let mut found = AcceptedUnscheduled::default();
    for record in &records {
        if until.is_past() {
            return Ok(Some(AcceptedUnscheduled {
                not_computed: true,
                ..AcceptedUnscheduled::default()
            }));
        }
        if looked.listed(record)? {
            found.count += 1;
            if found.items.len() < show {
                found.items.push(item(record));
            }
        }
    }
    Ok(Some(found))
}
