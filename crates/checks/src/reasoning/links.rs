//! The structure of a line of reasoning, read off its links with no truth asked: which steps conclude a claim, what a
//! step takes up and how, who objects, what lies beneath a claim.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`inferences_concluding`, `premise_links`, `premise_marks`,
//! `premise_uses`, `conclusion_of`, `steps_resting_on`, `steps_assuming`, `steps_under`, `rests_on_closure`,
//! `rests_on_closure_of_node`, `takes_part_in_reasoning`, `is_in_a_line_of_reasoning`, `replaced_by`,
//! `superseded_reason`, `discharged_somewhere`, `type_holding`) and `inference_ruling.rs` (`held_on_purpose_as`,
//! `support_links`).
//!
//! What differs: a step an accepted decision has withdrawn is in none of these, as conclusion, premise or discharge
//! (the second named difference of this unit), and a design that keeps count of holding no step is asked for none.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::rc::Rc;
use std::sync::Arc;

use graph::{ById, Link, Properties, Reader, Record};
use schema::names::{link, record};
use views::Kept;

use super::beneath::Beneath;
use super::circles::WALKS_FIRST;
use super::gates::Fixed;
use super::memo::{Known, Tables};
use super::objections::Granted;
use super::outside::Outside;
use super::rules::held_as;
use super::rulings::Grounds;
use super::says::{self, text};
use crate::check::ChecksError;
use crate::far;
use crate::gaps::common;
use crate::gaps::deliveries::holds_a_step;

/// The name what is known of a view's reasoning is kept under with it.
const KEPT: &str = "checks: how each claim of the reasoning reads";

/// How many records a structural walk reads before it stops (reflow2's `WALK_CAP`).
pub(super) const WALK_CAP: usize = 4096;

/// How many readings the tests' plain walk of one design may take.
#[cfg(test)]
const WALK_AT_MOST: usize = 10_000;

/// The links read so far, by the record, their type, and whether they run into it.
type LinksRead = HashMap<(String, &'static str, bool), Vec<Link>>;

/// The reasoning of one design, asked claim by claim. What it works out with nothing counted as lost is kept with the
/// view, for every other that is asked of the same commit, or with the call when it was handed readings of other designs
/// ([`crate::far`]); the records it has read, and what it works out with
/// records counted as lost, are its own.
pub(crate) struct Reasoning<'a> {
    pub(super) view: &'a dyn Reader,
    pub(super) kept: Option<&'a dyn Kept>,
    pub(super) outside: Rc<dyn Outside + 'a>,
    pub(super) known: Arc<Known>,
    /// Whether the design may hold a step at all.
    pub(super) has_steps: bool,
    /// After how many readings of one record its circle is looked for. None for the tests alone: every claim is then
    /// walked and nothing is kept, which is the rule that what is kept is held to.
    pub(super) walks_first: Option<usize>,
    /// How many readings were worked out, for the tests that hold how they grow.
    #[cfg(test)]
    pub(super) worked_out: std::cell::Cell<usize>,
    records: RefCell<HashMap<String, Option<Rc<Record>>>>,
    links: RefCell<LinksRead>,
    /// What attacks each record, and the replies that grant each objection, of those asked about.
    pub(super) attacks: RefCell<HashMap<String, Rc<Vec<Link>>>>,
    pub(super) concessions: RefCell<HashMap<String, Rc<Vec<Granted>>>>,
    /// The steps that conclude each record and the premises of each step, of those asked about.
    concluding: RefCell<HashMap<String, Vec<String>>>,
    premises: RefCell<HashMap<String, Vec<Premise>>>,
    /// Which records were withdrawn, of those asked about.
    withdrawn: RefCell<HashMap<String, bool>>,
    /// What delivers each requirement by itself, of those asked about.
    delivered: RefCell<HashMap<String, Rc<Vec<String>>>>,
    /// What lies beneath each step that generalizes and fixes or mentions a variable of it.
    pub(super) fixed: RefCell<HashMap<String, Rc<Fixed>>>,
    /// What each ruling asked about rests on.
    pub(super) grounds: RefCell<HashMap<(String, String), Rc<Grounds>>>,
    losing: RefCell<HashMap<Vec<String>, Arc<Tables>>>,
    /// How each that attacks a record stands against it, of the records asked about, in order of id.
    pub(super) against: RefCell<HashMap<String, Vec<(String, &'static str)>>>,
    /// What the walks to the ground have read.
    pub(super) beneath_numbered: RefCell<Beneath>,
}

/// One premise of a step, as its link says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Premise {
    pub(super) id: String,
    /// Taken up as a hypothesis.
    pub(super) assumed: bool,
    pub(super) reads_as: Option<String>,
    /// How many times it is used, when more than once.
    pub(super) uses: Option<i64>,
}

/// Whether the link of a premise takes it up as a hypothesis.
fn is_assumed(l: &Link) -> bool {
    text(&l.properties, "role") == Some("assumed")
}

/// Sorted, each once.
fn each_once(mut ids: Vec<String>) -> Vec<String> {
    ids.sort();
    ids.dedup();
    ids
}

impl<'a> Reasoning<'a> {
    /// The reasoning of `view`. With the results kept with the view handed in, a design that holds no step costs one
    /// count, and what is worked out is shared; a batch hands in none, and is asked for a first step.
    pub(crate) fn of(
        view: &'a dyn Reader,
        kept: Option<&'a dyn Kept>,
        outside: impl Outside + 'a,
    ) -> Result<Self, ChecksError> {
        let (known, has_steps) = match kept {
            None => (Arc::default(), holds_a_step(view, None)?),
            Some(kept) => (
                match far::kept::<Known>(view, kept, KEPT) {
                    Some(known) => known,
                    None => far::keep(view, kept, KEPT, Arc::new(Known::default())),
                },
                holds_a_step(view, Some(kept))?,
            ),
        };
        Ok(Self {
            view,
            kept,
            outside: Rc::new(outside),
            known,
            has_steps,
            walks_first: Some(WALKS_FIRST),
            #[cfg(test)]
            worked_out: std::cell::Cell::default(),
            records: RefCell::default(),
            links: RefCell::default(),
            attacks: RefCell::default(),
            concessions: RefCell::default(),
            concluding: RefCell::default(),
            premises: RefCell::default(),
            withdrawn: RefCell::default(),
            delivered: RefCell::default(),
            fixed: RefCell::default(),
            grounds: RefCell::default(),
            losing: RefCell::default(),
            against: RefCell::default(),
            beneath_numbered: RefCell::default(),
        })
    }

    /// Count a reading worked out, for the tests: the plain walk is stopped past [`WALK_AT_MOST`] of them.
    #[cfg(test)]
    pub(super) fn count_one_worked_out(&self) -> Result<(), ChecksError> {
        self.worked_out.set(self.worked_out.get() + 1);
        if self.walks_first.is_none() && self.worked_out.get() > WALK_AT_MOST {
            return Err(ChecksError::Stopped);
        }
        Ok(())
    }

    /// The readings kept with these records counted as lost.
    pub(super) fn tables(&self, lost: &BTreeSet<String>) -> Arc<Tables> {
        if lost.is_empty() {
            return Arc::clone(&self.known.tables);
        }
        let lost: Vec<String> = lost.iter().cloned().collect();
        Arc::clone(self.losing.borrow_mut().entry(lost).or_default())
    }

    /// The record the id names, when exactly one type holds it: what an id held by two names is not known.
    pub(super) fn held(&self, id: &str) -> Result<Option<Rc<Record>>, ChecksError> {
        if let Some(held) = self.records.borrow().get(id) {
            return Ok(held.clone());
        }
        let held = match self.view.record_by_id(id)? {
            ById::One(record) => Some(Rc::new(record)),
            ById::Absent | ById::Several(_) => None,
        };
        self.records
            .borrow_mut()
            .insert(id.to_string(), held.clone());
        Ok(held)
    }

    /// The type of the one record that holds the id.
    pub(super) fn type_of(&self, id: &str) -> Result<Option<String>, ChecksError> {
        Ok(self.held(id)?.map(|r| r.record_type.clone()))
    }

    /// The record of one type under the id, whatever else holds it.
    pub(super) fn get(&self, of: &str, id: &str) -> Result<Option<Rc<Record>>, ChecksError> {
        match self.held(id)? {
            Some(record) => Ok((record.record_type == of).then_some(record)),
            None => Ok(self.view.record(of, id)?.map(Rc::new)),
        }
    }

    pub(super) fn is_withdrawn(&self, id: &str) -> Result<bool, ChecksError> {
        if let Some(withdrawn) = self.withdrawn.borrow().get(id) {
            return Ok(*withdrawn);
        }
        let withdrawn = self.outside.is_withdrawn(id)?;
        self.withdrawn
            .borrow_mut()
            .insert(id.to_string(), withdrawn);
        Ok(withdrawn)
    }

    /// The functions that deliver the requirement by themselves.
    pub(super) fn delivered_by(&self, requirement: &str) -> Result<Rc<Vec<String>>, ChecksError> {
        if let Some(by) = self.delivered.borrow().get(requirement) {
            return Ok(Rc::clone(by));
        }
        let by = Rc::new(self.outside.delivered_by_its_functions(requirement)?);
        self.delivered
            .borrow_mut()
            .insert(requirement.to_string(), Rc::clone(&by));
        Ok(by)
    }

    /// The links of one type into the record. Read once: a chain longer than the bound on depth is walked again for
    /// each claim of it, and the walk must cost no reads.
    pub(super) fn into(&self, id: &str, of: &'static str) -> Result<Vec<Link>, ChecksError> {
        self.links_of(id, of, true)
    }

    /// The links of one type out of the record, read once.
    pub(super) fn out_of(&self, id: &str, of: &'static str) -> Result<Vec<Link>, ChecksError> {
        self.links_of(id, of, false)
    }

    fn links_of(&self, id: &str, of: &'static str, into: bool) -> Result<Vec<Link>, ChecksError> {
        let key = (id.to_string(), of, into);
        if let Some(links) = self.links.borrow().get(&key) {
            return Ok(links.clone());
        }
        let links = if into {
            common::into(self.view, id, of)?
        } else {
            common::out_of(self.view, id, of)?
        };
        self.links.borrow_mut().insert(key, links.clone());
        Ok(links)
    }

    /// Of these steps, those that stand, each once.
    fn those_standing(&self, steps: Vec<String>) -> Result<Vec<String>, ChecksError> {
        let mut stand = Vec::new();
        for step in each_once(steps) {
            if !self.is_withdrawn(&step)? {
                stand.push(step);
            }
        }
        Ok(stand)
    }

    /// The steps that conclude the record.
    pub(super) fn concluding(&self, id: &str) -> Result<Vec<String>, ChecksError> {
        if !self.has_steps {
            return Ok(Vec::new());
        }
        if let Some(steps) = self.concluding.borrow().get(id) {
            return Ok(steps.clone());
        }
        let links = self.into(id, link::CONCLUDES)?;
        let steps = self.those_standing(links.into_iter().map(|l| l.from).collect())?;
        self.concluding
            .borrow_mut()
            .insert(id.to_string(), steps.clone());
        Ok(steps)
    }

    /// The premises of a step, in order of id.
    pub(super) fn premises(&self, step: &str) -> Result<Vec<Premise>, ChecksError> {
        if let Some(premises) = self.premises.borrow().get(step) {
            return Ok(premises.clone());
        }
        let mut premises: Vec<Premise> = self
            .into(step, link::PREMISE_OF)?
            .into_iter()
            .map(|l| Premise {
                assumed: is_assumed(&l),
                reads_as: text(&l.properties, "reads_as").map(str::to_string),
                uses: l
                    .properties
                    .get("uses")
                    .and_then(graph::Value::as_i64)
                    .filter(|n| *n > 1),
                id: l.from,
            })
            .collect();
        premises.sort_by(|a, b| a.id.cmp(&b.id));
        premises.dedup_by(|a, b| a.id == b.id);
        self.premises
            .borrow_mut()
            .insert(step.to_string(), premises.clone());
        Ok(premises)
    }

    /// The one record a step concludes.
    pub(super) fn conclusion(&self, step: &str) -> Result<Option<String>, ChecksError> {
        let links = self.out_of(step, link::CONCLUDES)?;
        Ok(links.into_iter().map(|l| l.to).min())
    }

    /// Every record it concludes, in order of id: one, but for an import.
    pub(super) fn concluded_by(&self, step: &str) -> Result<Vec<String>, ChecksError> {
        let links = self.out_of(step, link::CONCLUDES)?;
        Ok(each_once(links.into_iter().map(|l| l.to).collect()))
    }

    /// The steps that take the record up, as a hypothesis or as an ordinary premise.
    fn taking_up(&self, id: &str, assumed: bool) -> Result<Vec<String>, ChecksError> {
        if !self.has_steps {
            return Ok(Vec::new());
        }
        let links = self.out_of(id, link::PREMISE_OF)?;
        let steps = links.into_iter().filter(|l| is_assumed(l) == assumed);
        self.those_standing(steps.map(|l| l.to).collect())
    }

    /// The steps the record is an ordinary premise of.
    pub(super) fn resting_on(&self, id: &str) -> Result<Vec<String>, ChecksError> {
        self.taking_up(id, false)
    }

    /// The steps that take the record up as a hypothesis.
    pub(super) fn assuming(&self, id: &str) -> Result<Vec<String>, ChecksError> {
        self.taking_up(id, true)
    }

    /// Whether the record is a supposition: a hypothesis, or one some step takes up as one.
    pub(super) fn is_supposition(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(self
            .held(id)?
            .is_some_and(|r| says::kind(&r.properties) == Some("hypothesis"))
            || !self.assuming(id)?.is_empty())
    }

    /// How the record is held as an assumption, over the design: as a supposition when any step holds it as one or
    /// does not say; else as a principle when any says so; else as a model. None when no step says how.
    pub(super) fn held_on_purpose_as(&self, id: &str) -> Result<Option<&'static str>, ChecksError> {
        if !self.has_steps {
            return Ok(None);
        }
        let mut marks = Vec::new();
        for l in self.out_of(id, link::PREMISE_OF)? {
            if is_assumed(&l) && !self.is_withdrawn(&l.to)? {
                marks.push(held_as(text(&l.properties, "held_as")));
            }
        }
        Ok(if marks.iter().all(Option::is_none) {
            None
        } else if marks
            .iter()
            .any(|m| matches!(m, None | Some("supposition")))
        {
            Some("supposition")
        } else if marks.contains(&Some("principle")) {
            Some("principle")
        } else {
            Some("model")
        })
    }

    /// Whether the record is held on purpose, as a principle or a model: never discharged by design.
    pub(super) fn is_held_on_purpose(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(matches!(
            self.held_on_purpose_as(id)?,
            Some("principle" | "model")
        ))
    }

    /// Whether some step discharges the record, by naming it in `discharges` or as one of its `cases`.
    pub(super) fn is_discharged_somewhere(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(!self.discharging(id)?.is_empty())
    }

    /// The steps that discharge the record, in order of id. A step need not be linked to what it discharges, so every
    /// step is read for it, once for a commit.
    pub(super) fn discharging(&self, id: &str) -> Result<Vec<String>, ChecksError> {
        if !self.has_steps {
            return Ok(Vec::new());
        }
        let of = |all: &BTreeMap<String, Vec<String>>| all.get(id).cloned().unwrap_or_default();
        if let Some(all) = self.known.discharged.get() {
            return Ok(of(all));
        }
        let mut all: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for step in self.view.records_of_type(record::INFERENCE)? {
            let step = step?;
            let mut named = says::list(&step.properties, "discharges");
            named.extend(says::list(&step.properties, "cases"));
            if !named.is_empty() && !self.is_withdrawn(&step.id)? {
                for id in each_once(named) {
                    all.entry(id).or_default().push(step.id.clone());
                }
            }
        }
        all.values_mut().for_each(|steps| steps.sort());
        Ok(of(self.known.discharged.get_or_init(|| all)))
    }

    /// Every step a step rests on, itself among them, through the premises it assumes too.
    pub(crate) fn steps_under(&self, step: &str) -> Result<BTreeSet<String>, ChecksError> {
        let mut seen = BTreeSet::new();
        let mut to_read = vec![step.to_string()];
        while let Some(s) = to_read.pop() {
            if !seen.insert(s.clone()) {
                continue;
            }
            for p in self.premises(&s)? {
                to_read.extend(self.concluding(&p.id)?);
                if self.get(record::INFERENCE, &p.id)?.is_some() && !self.is_withdrawn(&p.id)? {
                    to_read.push(p.id);
                }
            }
        }
        Ok(seen)
    }

    /// Every record a step rests on, at any depth.
    pub(super) fn beneath_step(&self, step: &str) -> Result<BTreeSet<String>, ChecksError> {
        let mut seen = BTreeSet::new();
        let mut steps_seen = BTreeSet::new();
        let mut to_read = vec![step.to_string()];
        while let Some(s) = to_read.pop() {
            if !steps_seen.insert(s.clone()) {
                continue;
            }
            for p in self.premises(&s)? {
                if seen.insert(p.id.clone()) {
                    to_read.extend(self.concluding(&p.id)?);
                }
            }
        }
        Ok(seen)
    }

    /// Every record a claim rests on, through every step that concludes it.
    pub(super) fn beneath(&self, id: &str) -> Result<BTreeSet<String>, ChecksError> {
        let mut all = BTreeSet::new();
        for step in self.concluding(id)? {
            all.extend(self.beneath_step(&step)?);
        }
        Ok(all)
    }

    /// The support beneath the records: each step that concludes one of them or a premise beneath, with each premise
    /// of it and whether it is assumed. It stops at [`WALK_CAP`] records.
    pub(super) fn support(
        &self,
        roots: &[String],
    ) -> Result<Vec<(String, String, bool)>, ChecksError> {
        let mut out = Vec::new();
        let mut seen: BTreeSet<String> = roots.iter().cloned().collect();
        let mut to_read: VecDeque<String> = roots.iter().cloned().collect();
        let mut read = 0;
        while let Some(x) = to_read.pop_front() {
            read += 1;
            if read > WALK_CAP {
                break;
            }
            for step in self.concluding(&x)? {
                for p in self.premises(&step)? {
                    out.push((step.clone(), p.id.clone(), p.assumed));
                    if seen.insert(p.id.clone()) {
                        to_read.push_back(p.id);
                    }
                }
            }
        }
        Ok(out)
    }

    /// Whether the record belongs to a line of reasoning: a step concludes it or takes it up, or it is a statement.
    pub(super) fn is_in_a_line_of_reasoning(&self, id: &str) -> Result<bool, ChecksError> {
        if !self.concluding(id)?.is_empty()
            || !self.resting_on(id)?.is_empty()
            || !self.assuming(id)?.is_empty()
        {
            return Ok(true);
        }
        Ok(self.held(id)?.is_some_and(|r| {
            r.properties.contains_key("statement_kind")
                || r.properties.contains_key("taken_as_given")
        }))
    }

    /// The statement that takes the record's place: an OBSOLETES from a requirement or a constraint that is wanted. A
    /// decision's is a withdrawal, and is read as one.
    pub(super) fn replaced_by(&self, id: &str) -> Result<Option<String>, ChecksError> {
        let mut by = Vec::new();
        for l in self.into(id, link::OBSOLETES)? {
            for of in [record::REQUIREMENT, record::CONSTRAINT] {
                if let Some(r) = self.get(of, &l.from)?
                    && text(&r.properties, "status") != Some("dropped")
                    && !self.is_withdrawn(&l.from)?
                {
                    by.push(l.from.clone());
                }
            }
        }
        Ok(by.into_iter().min())
    }

    /// Why a record copied from another design, which that design withdrew, feeds no chain; none for any other.
    pub(super) fn withdrawn_at_its_source(
        &self,
        id: &str,
        properties: &Properties,
    ) -> Result<Option<String>, ChecksError> {
        let Some(at) = says::withdrawn_at_surface(properties) else {
            return Ok(None);
        };
        if let Some(by) = self.replaced_by(id)? {
            return Ok(Some(format!(
                "superseded: {by} takes its place, so it feeds no chain and is not published"
            )));
        }
        let from = text(properties, "mirrored_from").unwrap_or("the design it was mirrored from");
        Ok(Some(format!(
            "superseded: withdrawn by {from} at surface {at}, and kept here so that what rested on it reads \
             reason-lost until it is re-grounded"
        )))
    }
}
