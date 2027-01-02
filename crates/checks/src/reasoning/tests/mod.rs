//! The evaluator on made-up designs held in memory: each kind of premise, what stands against a claim, circles, depth,
//! what was withdrawn, and delivery. They are here and not in the crate's `tests` folder because nothing outside the
//! crate can name the unit yet.
//!
//! A test that carries a case of one of reflow2 0.105.0's library tests names that test.

mod as_walked;
mod captured;
mod change_costs;
mod changes;
mod circles;
mod confirmed_lines;
mod delivery;
mod far;
mod objections;
mod one_answer;
mod premises;
mod reach;
mod read_back;
mod records;
mod reflow2s_answers;
mod reflow2s_changes;
mod reflow2s_records;
mod reflow2s_whole;
mod refuted;
mod rulings;
mod steps;
mod who_asks;
mod whole;
mod whole_costs;
mod withdrawn;

use std::collections::{BTreeMap, BTreeSet};

use graph::stand_in::StandInReader;
use graph::{Change, Properties, ReadCounter, Reader as _, Value, props};
use schema::names::{link, record};

use super::outside::TheDesign;
use super::reading::{ObjectionReading, PremiseReading};
use super::rules::Truth;
use super::{Reasoning, StepReading};

/// A made-up design, written a record and a link at a time.
#[derive(Debug)]
struct Design(StandInReader);

impl Clone for Design {
    fn clone(&self) -> Self {
        Design(self.0.with_counter(ReadCounter::new()))
    }
}

impl Design {
    fn new() -> Self {
        Design(StandInReader::new())
    }

    fn with(self, record_type: &str, id: &str, properties: Properties) -> Self {
        Design(self.0.with_record(record_type, id, properties))
    }

    fn link(self, link_type: &str, from: &str, to: &str, properties: Properties) -> Self {
        Design(self.0.with_link(link_type, from, to, properties))
    }

    /// A requirement that is a need, with its status.
    fn need(self, id: &str, status: &str) -> Self {
        self.with(record::REQUIREMENT, id, props! { "status" => status })
    }

    /// A statement of this kind that nothing holds up yet.
    fn statement(self, id: &str, kind: &str) -> Self {
        self.with(record::REQUIREMENT, id, props! { "statement_kind" => kind })
    }

    /// A statement taken as given.
    fn given(self, id: &str, kind: &str) -> Self {
        self.with(
            record::REQUIREMENT,
            id,
            props! { "statement_kind" => kind, "taken_as_given" => true },
        )
    }

    fn decision(self, id: &str, status: &str) -> Self {
        self.with(record::DECISION, id, props! { "status" => status })
    }

    /// A step of this rule over ordinary premises.
    fn step(self, id: &str, rule: &str, premises: &[&str], conclusion: &str) -> Self {
        self.step_saying(id, props! { "rule" => rule }, premises, conclusion)
    }

    fn step_saying(self, id: &str, says: Properties, premises: &[&str], conclusion: &str) -> Self {
        let mut design = self.with(record::INFERENCE, id, says);
        for premise in premises {
            design = design.link(link::PREMISE_OF, premise, id, Properties::new());
        }
        design.link(link::CONCLUDES, id, conclusion, Properties::new())
    }

    /// The step takes the record up for the sake of argument.
    fn assumes(self, step: &str, id: &str) -> Self {
        self.link(link::PREMISE_OF, id, step, props! { "role" => "assumed" })
    }

    fn objects(self, from: &str, to: &str) -> Self {
        let says = props! { "alignment" => "opposing", "evidence" => "an objection" };
        self.link(link::CONTRADICTS, from, to, says)
    }

    fn concedes(self, from: &str, to: &str, moves_to: Option<&str>) -> Self {
        let mut says = props! { "alignment" => "conceding" };
        if let Some(to) = moves_to {
            says.insert("moves_to".to_string(), Value::from(to));
        }
        self.link(link::CONTRADICTS, from, to, says)
    }

    /// An accepted decision withdraws the record.
    fn withdrawn(self, id: &str) -> Self {
        let by = format!("dec:withdraws-{id}");
        self.decision(&by, "accepted")
            .link(link::OBSOLETES, &by, id, Properties::new())
    }

    /// A file with a checksum documents the record.
    fn documented(self, id: &str, file: &str) -> Self {
        self.with(
            record::ARTIFACT,
            file,
            props! { "location" => file, "checksum" => "sha256:1" },
        )
        .link(link::DOCUMENTS, file, id, Properties::new())
    }

    /// Ask the evaluator, with nothing kept from before.
    fn ask<T>(&self, ask: impl FnOnce(&Reasoning<'_>) -> T) -> T {
        let outside = TheDesign::of(&self.0, None);
        ask(&Reasoning::of(&self.0, None, &outside).unwrap())
    }

    fn truth(&self, id: &str) -> Truth {
        self.ask(|r| r.truth(id).unwrap().truth)
    }

    fn why(&self, id: &str) -> String {
        self.ask(|r| r.truth(id).unwrap().why)
    }

    /// The assumptions the claim holds under on its lightest line.
    fn under(&self, id: &str) -> Vec<String> {
        self.ask(|r| {
            let read = r.truth(id).unwrap();
            read.lightest().assumes.iter().cloned().collect()
        })
    }

    fn reads(&self, step: &str) -> StepReading {
        self.ask(|r| r.step(step).unwrap().expect("a step"))
    }

    fn against(&self, id: &str) -> Vec<ObjectionReading> {
        self.ask(|r| r.objections_to(id).unwrap())
    }
}

/// What differs between two made-up designs, as a commit from one to the other would list it.
fn changes(before: &Design, after: &Design) -> Vec<Change> {
    let schema = schema::the_schema();
    let mut changes = Vec::new();
    for of in schema.record_types() {
        let held = |design: &Design| -> BTreeMap<String, Properties> {
            let records = design.0.records_of_type(of).unwrap().map(Result::unwrap);
            records.map(|r| (r.id, r.properties)).collect()
        };
        let (was, is) = (held(before), held(after));
        for id in was.keys().chain(is.keys()).collect::<BTreeSet<_>>() {
            let (record_type, id) = (of.to_string(), id.clone());
            changes.extend(match (was.get(&id), is.get(&id)) {
                (None, _) => Some(Change::RecordCreated { record_type, id }),
                (_, None) => Some(Change::RecordDeleted { record_type, id }),
                (was, is) => (was != is).then_some(Change::RecordChanged {
                    record_type,
                    id,
                    properties: Vec::new(),
                }),
            });
        }
    }
    for of in schema.link_types() {
        let held = |design: &Design| -> BTreeMap<(String, String), Properties> {
            let links = design.0.links_of_type(of).unwrap().map(Result::unwrap);
            links.map(|l| ((l.from, l.to), l.properties)).collect()
        };
        let (was, is) = (held(before), held(after));
        for ends in was.keys().chain(is.keys()).collect::<BTreeSet<_>>() {
            let (link_type, (from, to)) = (of.to_string(), ends.clone());
            changes.extend(match (was.get(ends), is.get(ends)) {
                (None, _) => Some(Change::LinkCreated {
                    link_type,
                    from,
                    to,
                }),
                (_, None) => Some(Change::LinkDeleted {
                    link_type,
                    from,
                    to,
                }),
                (was, is) => (was != is).then_some(Change::LinkChanged {
                    link_type,
                    from,
                    to,
                }),
            });
        }
    }
    changes
}

/// The reading of one premise in a step's.
fn premise<'a>(of: &'a StepReading, id: &str) -> &'a PremiseReading {
    of.premises
        .iter()
        .find(|p| p.id == id)
        .unwrap_or_else(|| panic!("{id} is no premise of {}", of.inference))
}

/// Several texts as one list.
fn list(items: &[&str]) -> Value {
    Value::List(items.iter().map(|s| Value::from(*s)).collect())
}
