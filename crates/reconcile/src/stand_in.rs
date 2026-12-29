//! The stand-ins `reconcile` is tested with, and nothing below them (interface 17, section 7): a read view made
//! of two lists the test writes, which counts each ask and can stop or fail on the n-th read; and what the kinds
//! say, from a set of ids and a rule the test states. No store is opened and no other module's code runs.

use std::cell::Cell;
use std::collections::BTreeSet;

use graph::{GraphError, Link, Properties, Record, Stream, Value};

use crate::{Failed, Reads, Types, WhatTheKindsSay};

/// The names the stand-in's records and links are written with. A test writes them out: nothing below `reconcile`
/// is asked for them.
pub(crate) const TYPES: Types<'static> = Types {
    artifact: "Artifact",
    realizes: "REALIZES",
    verification: "Verification",
    drift_event: "DriftEvent",
    verifies: "VERIFIES",
    implements: "IMPLEMENTS",
    depends_on: "DEPENDS_ON",
    behind: &["REALIZES", "SPECIFIES", "DOCUMENTS", "IMPLEMENTS"],
};

/// What the n-th read answers instead of its records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fault {
    /// The stop signal was raised.
    Stopped,
    /// The store failed.
    Storage,
}

/// How many times each ask was made.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Asked {
    pub record: u64,
    pub records_of_type: u64,
    pub links_out: u64,
    pub links_in: u64,
}

impl Asked {
    pub(crate) fn total(self) -> u64 {
        self.record + self.records_of_type + self.links_out + self.links_in
    }
}

/// A stand-in for a read view: two lists the test writes.
#[derive(Debug, Default)]
pub(crate) struct TwoLists {
    records: Vec<Record>,
    links: Vec<Link>,
    asked: Cell<Asked>,
    fault: Option<(u64, Fault)>,
}

impl TwoLists {
    pub(crate) fn with_record(self, record_type: &str, id: &str) -> Self {
        self.with(record_type, id, &[])
    }

    /// A record with text properties.
    pub(crate) fn with(mut self, record_type: &str, id: &str, properties: &[(&str, &str)]) -> Self {
        self.records.push(Record {
            record_type: record_type.to_string(),
            id: id.to_string(),
            properties: properties
                .iter()
                .map(|(k, v)| ((*k).to_string(), Value::String((*v).to_string())))
                .collect::<Properties>(),
        });
        self
    }

    /// A record with properties of any value.
    pub(crate) fn with_values(
        mut self,
        record_type: &str,
        id: &str,
        properties: &[(&str, Value)],
    ) -> Self {
        self.records.push(Record {
            record_type: record_type.to_string(),
            id: id.to_string(),
            properties: properties
                .iter()
                .map(|(k, v)| ((*k).to_string(), v.clone()))
                .collect::<Properties>(),
        });
        self
    }

    pub(crate) fn with_link(mut self, link_type: &str, from: &str, to: &str) -> Self {
        self.links.push(Link {
            link_type: link_type.to_string(),
            from: from.to_string(),
            to: to.to_string(),
            properties: Properties::default(),
        });
        self
    }

    /// The same lists, answering the n-th read (from 1) with a fault.
    pub(crate) fn failing_at(mut self, nth: u64, fault: Fault) -> Self {
        self.fault = Some((nth, fault));
        self
    }

    pub(crate) fn asked(&self) -> Asked {
        self.asked.get()
    }

    fn count(&self, ask: impl FnOnce(&mut Asked)) -> Result<(), GraphError> {
        let mut asked = self.asked.get();
        ask(&mut asked);
        self.asked.set(asked);
        match self.fault {
            Some((nth, Fault::Stopped)) if asked.total() == nth => Err(GraphError::Stopped),
            Some((nth, Fault::Storage)) if asked.total() == nth => {
                Err(GraphError::Storage("the disk is gone".into()))
            }
            _ => Ok(()),
        }
    }
}

// Written out in full, not through `graph`'s read ask: this is the whole of what a stand-in must answer.
impl Reads for TwoLists {
    fn record(&self, record_type: &str, id: &str) -> Result<Option<Record>, GraphError> {
        self.count(|a| a.record += 1)?;
        Ok(self
            .records
            .iter()
            .find(|r| r.record_type == record_type && r.id == id)
            .cloned())
    }

    fn records_of_type(&self, record_type: &str) -> Result<Stream<'_, Record>, GraphError> {
        self.count(|a| a.records_of_type += 1)?;
        let mut found: Vec<Record> = self
            .records
            .iter()
            .filter(|r| r.record_type == record_type)
            .cloned()
            .collect();
        found.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(Box::new(found.into_iter().map(Ok)))
    }

    fn links_out(&self, id: &str, link_type: &str) -> Result<Stream<'_, Link>, GraphError> {
        self.count(|a| a.links_out += 1)?;
        Ok(Box::new(
            self.links
                .iter()
                .filter(move |l| l.from == id && l.link_type == link_type)
                .cloned()
                .map(Ok)
                .collect::<Vec<_>>()
                .into_iter(),
        ))
    }

    fn links_in(&self, id: &str, link_type: &str) -> Result<Stream<'_, Link>, GraphError> {
        self.count(|a| a.links_in += 1)?;
        Ok(Box::new(
            self.links
                .iter()
                .filter(move |l| l.to == id && l.link_type == link_type)
                .cloned()
                .map(Ok)
                .collect::<Vec<_>>()
                .into_iter(),
        ))
    }
}

/// A stand-in for what the kinds say: "withdrawn" from a set of ids the test names, and the one form and the
/// agreement of checksums by a rule stated here. The rule: a checksum with no `:` in it is given the prefix `h:`;
/// two agree when one begins the other.
#[derive(Debug, Default)]
pub(crate) struct Said {
    withdrawn: BTreeSet<String>,
    asked_withdrawn: Cell<u64>,
    fails: bool,
}

impl Said {
    pub(crate) fn withdrawn(ids: &[&str]) -> Self {
        Said {
            withdrawn: ids.iter().map(|id| (*id).to_string()).collect(),
            ..Said::default()
        }
    }

    /// One whose answer to "withdrawn" fails.
    pub(crate) fn failing() -> Self {
        Said {
            fails: true,
            ..Said::default()
        }
    }

    pub(crate) fn asked_withdrawn(&self) -> u64 {
        self.asked_withdrawn.get()
    }
}

impl WhatTheKindsSay for Said {
    fn withdrawn(&self, id: &str) -> Result<bool, Failed> {
        self.asked_withdrawn.set(self.asked_withdrawn.get() + 1);
        if self.fails {
            return Err(Failed::Kinds("the decision kind could not say".into()));
        }
        Ok(self.withdrawn.contains(id))
    }

    fn one_form(&self, checksum: &str) -> String {
        if checksum.contains(':') {
            checksum.to_string()
        } else {
            format!("h:{checksum}")
        }
    }

    fn agree(&self, a: &str, b: &str) -> bool {
        !a.is_empty() && !b.is_empty() && (a.starts_with(b) || b.starts_with(a))
    }
}
