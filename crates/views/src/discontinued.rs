//! The withdrawn set (detailed design 4, `discontinued.rs`): the records an accepted decision has withdrawn.
//!
//! Its meaning is reflow2 0.105.0's `discontinued_ids` (`crates/reflow2-core/src/detect.rs`): every record that a
//! record of the withdrawing type, holding the accepted value, links to by the withdrawing link type. What those
//! three are is handed in by `kinds` (choice V1). Moved forward at each commit instead of a scan of every decision.

use std::collections::BTreeSet;

use graph::{Change, ChangeList, GraphError, Reader as _, Value, View};

/// What withdraws a record, as `kinds`' decision unit defines it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Withdrawn {
    /// The record type whose accepted status withdraws (reflow2: `Decision`).
    pub by_type: String,
    /// The property, and the value of it, that mean accepted (reflow2: `status`, `accepted`).
    pub property: String,
    pub value: String,
    /// The link type that names what is withdrawn (reflow2: `OBSOLETES`).
    pub link_type: String,
}

impl Withdrawn {
    /// The whole set, from `view`.
    pub(crate) fn build(&self, view: &View) -> Result<BTreeSet<String>, GraphError> {
        let mut set = BTreeSet::new();
        for record in view.records_of_type(&self.by_type)? {
            let record = record?;
            if self.accepts(&record) {
                for link in view.links_out(&record.id, Some(&self.link_type))? {
                    set.insert(link?.to);
                }
            }
        }
        Ok(set)
    }

    /// The set as of `after`, from the set before and the commit's list: each record an entry may have changed
    /// the standing of is looked at again.
    pub(crate) fn forward(
        &self,
        before: &BTreeSet<String>,
        list: &ChangeList,
        after: &View,
    ) -> Result<BTreeSet<String>, GraphError> {
        let mut again = BTreeSet::new();
        for entry in &list.entries {
            match entry {
                Change::RecordCreated { record_type, id }
                | Change::RecordChanged {
                    record_type, id, ..
                } if *record_type == self.by_type => {
                    for link in after.links_out(id, Some(&self.link_type))? {
                        again.insert(link?.to);
                    }
                }
                Change::LinkCreated { link_type, to, .. }
                | Change::LinkChanged { link_type, to, .. }
                | Change::LinkDeleted { link_type, to, .. }
                    if *link_type == self.link_type =>
                {
                    again.insert(to.clone());
                }
                // A record deleted has its links deleted first, each an entry of its own; a record of the
                // withdrawing type deleted withdraws nothing more, and its links' entries say what to look at.
                _ => {}
            }
        }
        let mut set = before.clone();
        for id in again {
            if self.is_withdrawn_in(after, &id)? {
                set.insert(id);
            } else {
                set.remove(&id);
            }
        }
        Ok(set)
    }

    fn accepts(&self, record: &graph::Record) -> bool {
        record.properties.get(&self.property) == Some(&Value::String(self.value.clone()))
    }

    fn is_withdrawn_in(&self, view: &View, id: &str) -> Result<bool, GraphError> {
        for link in view.links_in(id, Some(&self.link_type))? {
            let link = link?;
            if let Some(by) = view.record(&self.by_type, &link.from)?
                && self.accepts(&by)
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use graph::{Design, Expect, Properties, WriterFacts};

    use crate::{Definitions, NetworkDefinition, Views};

    use super::*;

    fn definitions() -> Definitions {
        Definitions {
            withdrawn: Withdrawn {
                by_type: "Decision".into(),
                property: "status".into(),
                value: "accepted".into(),
                link_type: "OBSOLETES".into(),
            },
            network: NetworkDefinition {
                member_types: vec!["Decision".into(), "Requirement".into()],
                coupling_types: vec!["DEPENDS_ON".into(), "GOVERNED_BY".into()],
                review_prefix: "decision:ack:".into(),
            },
        }
    }

    fn props(pairs: &[(&str, &str)]) -> Properties {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), Value::String((*v).to_string())))
            .collect()
    }

    fn write(design: &Design, f: impl FnOnce(&mut graph::Batch)) {
        let mut batch = design
            .batch(Duration::from_secs(1), WriterFacts::nobody("test"))
            .unwrap();
        f(&mut batch);
        batch.commit().unwrap();
    }

    fn decision(status: &str) -> Properties {
        props(&[
            ("name", "Drop the old one"),
            ("status", status),
            ("rationale", "r"),
            ("question", "q"),
            ("decision", "d"),
        ])
    }

    #[test]
    fn a_record_is_withdrawn_only_while_an_accepted_decision_obsoletes_it_and_the_set_moves_forward()
     {
        let design = Design::in_memory(schema::the_schema(), "0123456789abcdef", "test").unwrap();
        let views = Arc::new(Views::register(&design, definitions()).unwrap());
        write(&design, |b| {
            b.put_record(
                "Requirement",
                "req:old",
                props(&[("name", "Old"), ("statement", "s")]),
                Expect::New,
            )
            .unwrap();
            b.put_record("Decision", "dec:drop", decision("proposed"), Expect::New)
                .unwrap();
            b.put_link(
                "OBSOLETES",
                "Decision",
                "dec:drop",
                "Requirement",
                "req:old",
                Properties::new(),
            )
            .unwrap();
        });
        // Asked once, so the slot is held and moved forward from here on.
        assert!(!views.is_withdrawn(&design.view(), "req:old").unwrap());

        write(&design, |b| {
            b.change_record(
                "Decision",
                "dec:drop",
                props(&[("status", "accepted")]),
                &[],
            )
            .unwrap();
        });
        assert!(
            views.is_withdrawn(&design.view(), "req:old").unwrap(),
            "moved forward on the status change"
        );
        let rebuilt = definitions().withdrawn.build(&design.view()).unwrap();
        assert!(
            rebuilt.contains("req:old"),
            "and agrees with a build from scratch"
        );

        write(&design, |b| {
            b.delete_link("OBSOLETES", "dec:drop", "req:old").unwrap();
        });
        assert!(
            !views.is_withdrawn(&design.view(), "req:old").unwrap(),
            "moved forward on the link deleted"
        );
    }
}
