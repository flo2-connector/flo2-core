//! The counts (detailed design 4, `counts.rs`): how many records of one type, and how many links of one type, a
//! design holds as of one commit (interface 14, section 2).
//!
//! `graph` names no list of types to `views`, and a count is asked for one type, so the slot holds the counts of
//! the types asked for so far on a view. The first ask for a type counts it from the view: the records by a count
//! of keys, the links by reading every link of the type. Every later ask reads it. At each commit every count held
//! is moved forward by the list: each record or link of its type created adds one, each deleted takes one away
//! (section 3, one step per entry).

use std::collections::BTreeMap;

use graph::{Change, ChangeList, GraphError, Reader, View};

use crate::{Views, ViewsError};

/// Which count is asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Count<'a> {
    /// The records of this type.
    Records(&'a str),
    /// The links of this type.
    Links(&'a str),
}

/// The counts held on a view: one number for each type asked for so far, by records and by links.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Counts {
    records: BTreeMap<String, u64>,
    links: BTreeMap<String, u64>,
}

impl Counts {
    /// The count held for `which`, if it has been asked for on this view or one before it.
    pub(crate) fn held(&self, which: Count<'_>) -> Option<u64> {
        match which {
            Count::Records(t) => self.records.get(t).copied(),
            Count::Links(t) => self.links.get(t).copied(),
        }
    }

    /// Hold `n` as the count of `which`, as if it had been counted: how the stand-in is given a count to answer.
    #[cfg(feature = "stand-in")]
    pub(crate) fn hold(&mut self, which: Count<'_>, n: u64) {
        match which {
            Count::Records(t) => self.records.insert(t.to_string(), n),
            Count::Links(t) => self.links.insert(t.to_string(), n),
        };
    }

    /// Count `which` from `view`, and hold it.
    pub(crate) fn build(&mut self, view: &dyn Reader, which: Count<'_>) -> Result<u64, GraphError> {
        let n = match which {
            Count::Records(t) => view.count_records(Some(t))?,
            Count::Links(t) => {
                let mut n = 0u64;
                for link in view.links_of_type(t)? {
                    link?;
                    n += 1;
                }
                n
            }
        };
        match which {
            Count::Records(t) => self.records.insert(t.to_string(), n),
            Count::Links(t) => self.links.insert(t.to_string(), n),
        };
        Ok(n)
    }

    /// The counts as of the commit `list` made: each held count moved by the entries of its type. A count that
    /// would fall below zero means the list and the count disagree; the counts are then not moved forward.
    pub(crate) fn forward(&self, list: &ChangeList) -> Result<Counts, String> {
        let mut after = self.clone();
        for entry in &list.entries {
            let (held, type_name, up) = match entry {
                Change::RecordCreated { record_type, .. } => {
                    (&mut after.records, record_type, true)
                }
                Change::RecordDeleted { record_type, .. } => {
                    (&mut after.records, record_type, false)
                }
                Change::LinkCreated { link_type, .. } => (&mut after.links, link_type, true),
                Change::LinkDeleted { link_type, .. } => (&mut after.links, link_type, false),
                Change::RecordChanged { .. } | Change::LinkChanged { .. } => continue,
            };
            let Some(n) = held.get_mut(type_name) else {
                continue;
            };
            *n = if up {
                *n + 1
            } else {
                n.checked_sub(1).ok_or_else(|| {
                    format!(
                        "the list deletes one more {type_name} than the count held, at commit {}",
                        list.after
                    )
                })?
            };
        }
        Ok(after)
    }
}

impl Views {
    /// How many records of one type, or links of one type, as of `view`'s commit (interface 14, section 2): counted
    /// from the view on the first ask for that type on a view, read on every later one. Another caller asking at
    /// the same time waits for the one count (choice V4); a count that fails holds nothing, and fails the ask by
    /// name. A type the schema does not know fails, as `graph` refuses it.
    pub fn count(&self, view: &View, which: Count<'_>) -> Result<u64, ViewsError> {
        self.state(view).count(view, which, &self.builds)
    }
}
