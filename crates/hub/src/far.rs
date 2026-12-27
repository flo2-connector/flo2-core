//! What a design's reasoning rests on in other designs, read there before a call runs on it (interface 8, section 3;
//! detailed design 9, "A premise another design holds").
//!
//! A step may take as its premise a **reference**, the record `xref:<design>:<record>` that stands for a record of
//! another design. What that record reads is worked out in its own design, by that design's own reasoning, and handed to
//! the call beside what it reads through ([`checks::far`]). Nothing is asked where the call can reach no other design, and
//! nothing is opened for a design whose reasoning rests on no reference.
//!
//! **What a caller learns.** Only a design the host says the caller may read is looked for: any other is said to be not
//! among those the call may read, whether or not it is here. A design that is not read gives no truth, only why.
//!
//! **What bounds it.** Each other design is found once for each design a call runs on, and each reference is read once, by
//! the evaluator that every reading has, with its own bounds. A design read for another is handed no readings itself, so
//! two that rest on each other end after one reading of each. In a walk carried from one design into others, what an entered
//! design rests on is read with the readings of the design the walk set out from, and with no more. One design is held at a
//! time (choice H3): the one the call runs on is let go while the others are read. On a call with a clock, one that is not
//! read in time ends that turn.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/service/far.rs` (`reaches_other_designs`, `far_readings`,
//! `read_far_ends`, `refusal_words`), in its words. Its walk runs within the call it is part of, whose readings are in force
//! wherever that call reads; here they are handed on. What differs: what one call read for a design is kept for that call,
//! so that a reply made again for its size, or a walk that comes back, reads nothing twice. And for a write the references
//! it names are read beside those the design rests on already ([`far_ends_of_a_write`]; the owner's word of 2026-12-25),
//! since its reply says what a claim then reads.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Instant;

use checks::ChecksError;
use checks::far::{FarReading, FarReadings, Reference, beside_another_design};
use graph::{Beside, GraphError, Reader, StopSignal};
use kinds::common::design_reference::reference_id;
use serde_json::{Map, Value};

use crate::finder::{Finder, Held, NotFound};

/// What is asked of an open design for another that rests on it, and of the one that rests on others. `tools` answers it.
pub trait AnswersForOthers {
    /// What a view of it is.
    type View: Reader;

    /// A view of it as it stands, with `stop` around it and `beside` beside it where there is any.
    fn view(&self, stop: StopSignal, beside: Option<Beside>) -> Self::View;

    /// The references to other designs its reasoning rests on, read through `view` ([`checks::far::references`]).
    fn references(&self, view: &Self::View) -> Result<Arc<Vec<Reference>>, ChecksError>;

    /// The design and the record the reference `id` stands for in another, as it keeps it; `None` when `id` is none of its
    /// references.
    fn stands_for(
        &self,
        view: &Self::View,
        id: &str,
    ) -> Result<Option<(String, String)>, GraphError>;

    /// What each of `records` reads in it, for a reference to it in another design
    /// ([`checks::far::read_for_another`]).
    fn read_for_another(
        &self,
        view: &Self::View,
        records: &[String],
    ) -> Result<Vec<FarReading>, ChecksError>;
}

/// How long the reading may take: the call's stop signal, and when its clock ends if it has one.
#[derive(Debug, Clone)]
pub struct Until {
    /// When a design not open yet is not waited for longer.
    pub by: Option<Instant>,
    /// What stops a reading.
    pub stop: StopSignal,
}

/// A design something is read for, and the one a walk set out from when it is read for that walk.
type ReadFor = (String, Option<String>);

/// What the designs of one call rest on in others, read as each comes to run.
#[derive(Debug)]
pub struct FarEnds<'a, D> {
    finder: &'a dyn Finder<D>,
    /// What goes beside each design read for so far; `None` for one that rests on nothing elsewhere.
    read: BTreeMap<ReadFor, Option<Beside>>,
    /// What the call names of other designs, when it is a write.
    named: NamedElsewhere,
}

/// What the arguments of a write name of other designs, which the design may rest on once it is made.
#[derive(Debug, Clone, Default)]
pub struct NamedElsewhere {
    /// Each text that may be the id of a reference the design keeps.
    ids: BTreeSet<String>,
    /// Each record named by its own design's id, `other_design`, and its id there: the write keeps a reference to it.
    records: BTreeSet<(String, String)>,
}

impl NamedElsewhere {
    /// What these arguments name, at any depth.
    pub fn in_arguments(args: &Map<String, Value>) -> Self {
        let mut named = Self::default();
        named.in_an_object(args);
        named
    }

    fn in_an_object(&mut self, object: &Map<String, Value>) {
        let text = |name| object.get(name).and_then(Value::as_str).map(str::trim);
        if let (Some(design), Some(record)) = (text("other_design"), text("other_id"))
            && !design.is_empty()
            && !record.is_empty()
        {
            self.records.insert((design.into(), record.into()));
        }
        object.values().for_each(|value| self.in_a_value(value));
    }

    fn in_a_value(&mut self, value: &Value) {
        match value {
            Value::String(id) if id.starts_with("xref:") => drop(self.ids.insert(id.clone())),
            Value::Object(object) => self.in_an_object(object),
            Value::Array(items) => items.iter().for_each(|item| self.in_a_value(item)),
            _ => {}
        }
    }

    /// The reference to each, as `design` has it or the write makes it, but for those `known` already, which are in order
    /// of id.
    fn references<D: AnswersForOthers>(
        &self,
        design: &D,
        view: &D::View,
        known: &[Reference],
    ) -> Vec<Reference> {
        let mut found = BTreeMap::new();
        for id in &self.ids {
            if let Ok(Some(target)) = design.stands_for(view, id) {
                found.insert(id.clone(), target);
            }
        }
        for (design, record) in &self.records {
            let id = reference_id(design, record);
            found.insert(id, (design.clone(), record.clone()));
        }
        let is_known = |id: &String| known.binary_search_by(|known| known.id.cmp(id)).is_ok();
        let found = found.into_iter().filter(|(id, _)| !is_known(id));
        found
            .map(|(id, (design, record))| Reference { id, design, record })
            .collect()
    }
}

/// What a design is read for: what it rests on, and what the call names besides.
struct ToRead {
    rests_on: Arc<Vec<Reference>>,
    named: Vec<Reference>,
}

/// Nothing read yet, for the call whose finder this is.
pub fn far_ends_of_a_call<D>(finder: &dyn Finder<D>) -> FarEnds<'_, D> {
    FarEnds {
        finder,
        read: BTreeMap::new(),
        named: NamedElsewhere::default(),
    }
}

/// The same for a write, which names this of other designs: what it names is read too, for the design it runs on.
pub fn far_ends_of_a_write<D>(finder: &dyn Finder<D>, named: NamedElsewhere) -> FarEnds<'_, D> {
    FarEnds {
        named,
        ..far_ends_of_a_call(finder)
    }
}

/// What goes beside the design `id`, when this call has read for it.
pub fn known<D: AnswersForOthers>(far: &FarEnds<'_, D>, id: &str) -> Option<Beside> {
    far.known_within(id, None)
}

/// Read what `design`, whose id is `id`, rests on in others, and answer what goes beside it; `design` is not the finder's
/// to let go. Fails only when the clock ended first.
pub fn read_for_the_one_here<D: AnswersForOthers>(
    far: &mut FarEnds<'_, D>,
    id: &str,
    design: &D,
    until: &Until,
) -> Result<Option<Beside>, NotFound> {
    if !far.read.contains_key(&read_for(id, None)) {
        let beside = match far.rests_on(id, design, until) {
            Some(to_read) => Some(far.read_there(&to_read, None, until)?),
            None => None,
        };
        far.read.insert(read_for(id, None), beside);
    }
    Ok(known(far, id))
}

/// The same for one the finder gave: where it rests on another it is let go while that is read, and found again. What goes
/// beside it is then [`known`].
pub fn read_for_one_held<D: AnswersForOthers>(
    far: &mut FarEnds<'_, D>,
    id: &str,
    held: Box<dyn Held<D>>,
    until: &Until,
) -> Result<Box<dyn Held<D>>, NotFound> {
    far.for_one_within(id, held, None, until)
}

impl<D: AnswersForOthers> FarEnds<'_, D> {
    /// What goes beside `id` in a walk that set out from `from`.
    pub(crate) fn known_within(&self, id: &str, from: Option<&str>) -> Option<Beside> {
        self.read.get(&read_for(id, from)).cloned().flatten()
    }

    /// [`read_for_one_held`], and the same for one entered by a walk that set out from `from`, whose own readings are then
    /// beside what is read.
    pub(crate) fn for_one_within(
        &mut self,
        id: &str,
        held: Box<dyn Held<D>>,
        from: Option<&str>,
        until: &Until,
    ) -> Result<Box<dyn Held<D>>, NotFound> {
        let read_for = read_for(id, from);
        if self.read.contains_key(&read_for) {
            return Ok(held);
        }
        let Some(to_read) = self.rests_on(id, held.design(), until) else {
            self.read.insert(read_for, None);
            return Ok(held);
        };
        drop(held);
        let within = from.and_then(|from| self.known_within(from, None));
        let beside = self.read_there(&to_read, within.as_ref(), until)?;
        self.read.insert(read_for, Some(beside));
        self.finder.find(id, until.by)
    }

    /// The references its reasoning rests on, and those the call names; `None` when there is none, or this call reaches no
    /// other design. A design that cannot be read for them is read without, and says itself what is wrong with it.
    fn rests_on(&self, id: &str, design: &D, until: &Until) -> Option<ToRead> {
        self.finder.may_read(id)?;
        let view = design.view(until.stop.clone(), None);
        let rests_on = design.references(&view).ok()?;
        let named = self.named.references(design, &view, &rests_on);
        (!rests_on.is_empty() || !named.is_empty()).then_some(ToRead { rests_on, named })
    }

    /// Read what each reference stands for in its own design, one design after another, with what is `within` the walk
    /// beside each.
    fn read_there(
        &self,
        to_read: &ToRead,
        within: Option<&Beside>,
        until: &Until,
    ) -> Result<Beside, NotFound> {
        let mut by_design: BTreeMap<&str, Vec<&Reference>> = BTreeMap::new();
        for reference in to_read.rests_on.iter().chain(&to_read.named) {
            by_design
                .entry(&reference.design)
                .or_default()
                .push(reference);
        }
        let mut readings = Vec::new();
        for (design, wanted) in by_design {
            let records: Vec<String> = wanted.iter().map(|r| r.record.clone()).collect();
            let read = match self.read_in(design, &records, within, until)? {
                Ok(read) => read,
                Err(why) => records
                    .iter()
                    .map(|record| not_read(design, record, &why))
                    .collect(),
            };
            readings.extend(wanted.iter().map(|r| r.id.clone()).zip(read));
        }
        let named = to_read.named.iter().map(|r| r.id.clone()).collect();
        Ok(FarReadings::of(readings).naming(named).beside())
    }

    /// What the records read in `design`, or why it was not read; fails when the clock ended first.
    fn read_in(
        &self,
        design: &str,
        records: &[String],
        within: Option<&Beside>,
        until: &Until,
    ) -> Result<Result<Vec<FarReading>, String>, NotFound> {
        if self.finder.may_read(design) != Some(true) {
            return Ok(Err(format!(
                "design {design} is not among the designs this call may read"
            )));
        }
        let held = match self.finder.find(design, until.by) {
            Ok(held) => held,
            Err(late @ NotFound::NotInTime(_)) => return Err(late),
            Err(NotFound::NotHere(_)) => {
                return Ok(Err(format!("no design {design} is served here")));
            }
            Err(NotFound::NotNow(why) | NotFound::NotRead { why, .. }) => return Ok(Err(why)),
        };
        let beside = within.and_then(beside_another_design);
        let view = held.design().view(until.stop.clone(), beside);
        match held.design().read_for_another(&view, records) {
            Ok(read) => Ok(Ok(read)),
            Err(_) if until.stop.time_stopped_it() => Err(NotFound::NotInTime(format!(
                "design {design} was not read when the call's time ran out."
            ))),
            Err(e) => Ok(Err(format!("design {design} could not be read ({e})"))),
        }
    }
}

fn read_for(id: &str, from: Option<&str>) -> ReadFor {
    (id.to_string(), from.map(str::to_string))
}

/// The reading of a record whose design was not read.
fn not_read(design: &str, record: &str, why: &str) -> FarReading {
    let why =
        format!("unreachable: {why}, so {record} there is unknown here, never read as holding");
    FarReading::unreachable(design, record, why)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The id of a reference wherever it stands, and a design named with a record there; never one without the other.
    #[test]
    fn what_a_write_names_elsewhere_is_found_at_any_depth() {
        let args = json!({
            "premises": ["xref:dam:req:wall", "req:here"],
            "edges": [{"arguments": {"from_id": "xref:mill:req:wheel"}}],
            "links": [
                {"other_design": " dam ", "other_id": "req:rock", "evidence": "It names xref:no:one."},
                {"other_id": "req:near"},
                {"other_design": "", "other_id": "req:near"},
            ],
        });
        let named = NamedElsewhere::in_arguments(args.as_object().unwrap());
        let ids: Vec<&str> = named.ids.iter().map(String::as_str).collect();
        assert_eq!(ids, ["xref:dam:req:wall", "xref:mill:req:wheel"]);
        let records: Vec<_> = named.records.into_iter().collect();
        assert_eq!(records, [("dam".to_string(), "req:rock".to_string())]);
    }
}
