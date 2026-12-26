//! What may read otherwise once a record or a link has changed: every record whose reading rests on it, however far up
//! the line of reasoning.
//!
//! A claim is read by following links down from it, so a change is followed the other way: from a record to each record
//! that is read through it. Which links those are is the table of [`Reasoning::read_through`], and it is held to what the
//! evaluator reads by a test over designs drawn by chance (`tests/reach.rs`): each record that a reading asks for reaches
//! what it was asked for. It reaches more than what will read otherwise, and never less.
//!
//! reflow2 0.105.0 has no such walk: it asks only of what a write itself draws an objection to.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};

use graph::{Properties, Reader};
use kinds::verification::hypothesis_test::CriteriaLock;
use schema::names::{link, record};

use super::links::Reasoning;
use super::objections::concedes;
use super::says::{self, trimmed};
use crate::check::ChecksError;
use crate::finding::{acknowledgement_id, is_an_acknowledgement};
use crate::gaps::deliveries::Deliveries;
use crate::gaps::delivery::together_id;
use crate::reports::loop_status::kept_record::{places_named, str_prop};

/// The properties of a step that name a record it is read through.
const A_STEP_NAMES: [&str; 2] = ["rule_node", "cases_exhaustive"];

/// The properties of a step that name what it discharges, which every other step that takes it up is read by.
const A_STEP_DISCHARGES: [&str; 2] = ["discharges", "cases"];

/// The steps and the checks that name a record in a property, by what they name: no link leads from one to the other.
#[derive(Default)]
struct NamedBy {
    records: BTreeMap<String, Vec<String>>,
    /// The checks whose record is at a place, by the place.
    places: BTreeMap<String, Vec<String>>,
    /// The checks whose criteria were locked when their data came.
    locked: Vec<String>,
    /// The requirements that functions cover in part, by the decision that would say that together they are all of it.
    /// Read when an acknowledgement is met, for the id is made of what the links of each say.
    in_parts: OnceCell<BTreeMap<String, String>>,
}

impl NamedBy {
    fn read(view: &dyn Reader) -> Result<Self, ChecksError> {
        let mut named = Self::default();
        for step in view.records_of_type(record::INFERENCE)? {
            let step = step?;
            for id in A_STEP_NAMES
                .iter()
                .filter_map(|key| trimmed(&step.properties, key))
            {
                let by = named.records.entry(id.to_string()).or_default();
                by.push(step.id.clone());
            }
        }
        for check in view.records_of_type(record::VERIFICATION)? {
            let check = check?;
            let locked = CriteriaLock::of(&check.properties).map(|lock| lock.records());
            if locked.is_some() {
                named.locked.push(check.id.clone());
            }
            let (files, places) = str_prop(&check.properties, "location")
                .map(places_named)
                .unwrap_or_default();
            for id in locked.into_iter().flatten().chain(files) {
                let by = named.records.entry(id).or_default();
                by.push(check.id.clone());
            }
            for place in places {
                let by = named.places.entry(place).or_default();
                by.push(check.id.clone());
            }
        }
        Ok(named)
    }
}

/// What the record's own words lead to: what a step discharges, and where a file is.
#[derive(Debug, Default)]
pub(super) struct Said {
    discharges: Vec<String>,
    place: Option<String>,
}

impl Said {
    /// Whether a record of this type says anything of the kind.
    pub(super) fn is_of(record_type: &str) -> bool {
        matches!(record_type, record::INFERENCE | record::ARTIFACT)
    }

    pub(super) fn of(record_type: &str, properties: &Properties) -> Self {
        let mut said = Self::default();
        match record_type {
            record::INFERENCE => {
                let of = |key: &&str| says::list(properties, key);
                said.discharges = A_STEP_DISCHARGES.iter().flat_map(of).collect();
            }
            record::ARTIFACT => {
                said.place = str_prop(properties, "location").map(str::to_string);
            }
            _ => {}
        }
        said
    }
}

impl Reasoning<'_> {
    /// Every record that may read otherwise once these have changed, themselves among them. `before` is what those of
    /// them that were there said before the change: a step that no longer discharges an assumption changes what rests on
    /// it as much as one that now does.
    pub(super) fn reached_from(
        &self,
        changed: impl IntoIterator<Item = String>,
        before: &[Said],
    ) -> Result<BTreeSet<String>, ChecksError> {
        let named = NamedBy::read(self.view)?;
        let mut to_read: Vec<String> = changed.into_iter().collect();
        for said in before {
            to_read.extend(named.by_what_it_says(said));
        }
        for id in to_read.clone() {
            to_read.extend(self.once_changed(&id)?);
        }
        let mut reached: BTreeSet<String> = to_read.iter().cloned().collect();
        while let Some(id) = to_read.pop() {
            self.goes_on()?;
            for next in self.read_through(&id, &named)? {
                if reached.insert(next.clone()) {
                    to_read.push(next);
                }
            }
        }
        Ok(reached)
    }

    /// What rests on the changed record itself, and not on how it reads: the steps that conclude it, which read what type
    /// it is, and what each step takes up that stands or no longer does with it. A record that such a step alone takes up
    /// is in a line of reasoning by it, and so a condition of the checks it constrains.
    fn once_changed(&self, id: &str) -> Result<Vec<String>, ChecksError> {
        let mut next: Vec<String> = Vec::new();
        next.extend(self.into(id, link::CONCLUDES)?.into_iter().map(|l| l.from));
        let mut withdrawn = BTreeSet::from([id.to_string()]);
        let mut to_read = vec![id.to_string()];
        while let Some(id) = to_read.pop() {
            for l in self.out_of(&id, link::OBSOLETES)? {
                if withdrawn.insert(l.to.clone()) {
                    to_read.push(l.to);
                }
            }
            if self.get(record::INFERENCE, &id)?.is_some() {
                next.extend(self.premises(&id)?.into_iter().map(|p| p.id));
            }
        }
        Ok(next)
    }

    /// The records that are read through this one.
    fn read_through(&self, id: &str, named: &NamedBy) -> Result<Vec<String>, ChecksError> {
        let mut next = Vec::new();
        // Whatever it is, it may be a premise, an objection or a reply, a condition of a check, what replaces a statement,
        // and what a rule or a finding is broken by.
        for of in [
            link::PREMISE_OF,
            link::CONTRADICTS,
            link::CONSTRAINS,
            link::OBSOLETES,
            link::VIOLATES,
            link::INVALIDATES,
        ] {
            next.extend(self.out_of(id, of)?.into_iter().map(|l| l.to));
        }
        // A requirement is read by what it is split into, whose type is asked last.
        for l in self.out_of(id, link::DECOMPOSES)? {
            if self.get(record::REQUIREMENT, &l.to)?.is_some() {
                next.push(l.to);
            }
        }
        // What a result goes against is read by the ruling on it, and the ruling by the assumptions beneath that.
        for l in self.into(id, link::CONTRADICTS)? {
            if self.is_result(&l.from)? || (concedes(&l) && self.is_result(id)?) {
                next.push(l.from);
            }
        }
        // A budget is read by what each part adds to it, and a test by what it assumes.
        for (of, reader) in [
            (link::CONSTRAINS, record::CONSTRAINT),
            (link::DEPENDS_ON, record::VERIFICATION),
        ] {
            for l in self.into(id, of)? {
                if self.get(reader, &l.from)?.is_some() {
                    next.push(l.from);
                }
            }
        }
        next.extend(named.records.get(id).into_iter().flatten().cloned());
        // An acknowledgement is asked for by the id made of what it accepts: the criteria a test moved, or that the
        // functions which each cover a part of a requirement are together all of it.
        if is_an_acknowledgement(id) {
            next.extend(named.locked.iter().cloned());
            next.extend(named.in_parts(self.view)?.get(id).cloned());
        }
        let Some(held) = self.held(id)? else {
            return Ok(next);
        };
        next.extend(named.by_what_it_says(&Said::of(&held.record_type, &held.properties)));
        let (out, into): (&[&'static str], &[&'static str]) = match held.record_type.as_str() {
            record::INFERENCE => (&[link::CONCLUDES], &[]),
            record::DECISION => (&[], &[link::GOVERNED_BY]),
            record::REQUIREMENT => (&[], &[link::SATISFIES]),
            record::CAPABILITY => (&[link::SATISFIES], &[]),
            record::VERIFICATION => (&[link::VERIFIES], &[]),
            record::ARTIFACT => (&[link::DOCUMENTS, link::REALIZES], &[link::PRODUCES]),
            record::DRIFT_EVENT => (&[link::DEPENDS_ON], &[]),
            record::COMPONENT => (&[], &[link::ALLOCATED_TO]),
            record::INTERFACE => (&[], &[link::CONSUMES, link::PROVIDES]),
            _ => (&[], &[]),
        };
        for of in out {
            next.extend(self.out_of(id, of)?.into_iter().map(|l| l.to));
        }
        for of in into {
            next.extend(self.into(id, of)?.into_iter().map(|l| l.from));
        }
        if held.record_type == record::INFERENCE {
            // How an assumption is held is read over every step that takes it up.
            let premises = self.premises(id)?.into_iter();
            next.extend(premises.filter(|p| p.assumed).map(|p| p.id));
        }
        if held.record_type == record::DECISION {
            for l in self.out_of(id, link::CONTRADICTS)? {
                if concedes(&l) && self.is_result(&l.to)? {
                    next.extend(self.ruled_beneath(id, &l.to)?);
                }
            }
        }
        Ok(next)
    }
}

impl NamedBy {
    fn in_parts(&self, view: &dyn Reader) -> Result<&BTreeMap<String, String>, ChecksError> {
        if let Some(read) = self.in_parts.get() {
            return Ok(read);
        }
        let deliveries = Deliveries::of(view, None);
        let mut read = BTreeMap::new();
        for requirement in view.records_of_type(record::REQUIREMENT)? {
            let id = requirement?.id;
            let said = deliveries.said_by_its_links(&id)?;
            let parts: Vec<String> = said.part.into_iter().chain(said.nothing).collect();
            if !parts.is_empty() {
                read.insert(acknowledgement_id(&together_id(&id, &parts)), id);
            }
        }
        Ok(self.in_parts.get_or_init(|| read))
    }

    fn by_what_it_says(&self, said: &Said) -> Vec<String> {
        let at = said.place.as_ref().and_then(|place| self.places.get(place));
        let checks = at.into_iter().flatten().cloned();
        said.discharges.iter().cloned().chain(checks).collect()
    }
}
