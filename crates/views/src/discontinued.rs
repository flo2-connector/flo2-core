//! The withdrawn set (detailed design 4, `discontinued.rs`): the records an accepted decision has withdrawn.
//!
//! Its meaning is reflow2 0.105.0's `discontinued_ids` (`crates/reflow2-core/src/detect.rs`): every record that a
//! record of the withdrawing type, holding the accepted value, links to by the withdrawing link type. What those
//! three are is handed in by `kinds` (choice V1). Moved forward at each commit instead of a scan of every decision.

use std::collections::BTreeSet;

use graph::{Change, ChangeList, GraphError, Reader, Value};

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
    /// The whole set, from `view`. Any reader serves: a view, a batch, or a stand-in in a test.
    pub(crate) fn build(&self, view: &dyn Reader) -> Result<BTreeSet<String>, GraphError> {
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
    /// the standing of is looked at again, through any reader of the design after the commit.
    pub(crate) fn forward(
        &self,
        before: &BTreeSet<String>,
        list: &ChangeList,
        after: &dyn Reader,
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

    /// Whether the record `id` is withdrawn, read from that record's own links: one ask for the links of the
    /// withdrawing type into it, and the record at the other end of each. It builds nothing and keeps nothing.
    /// This is the reading [`Withdrawn::forward`] moves the set forward with, so it answers what the set answers.
    /// It is public for a reading that looks at a few records after a write, where building the set would be a
    /// scan (detailed design 4, section 3; detailed design 7, "What is accepted and scheduled for nothing").
    pub fn is_withdrawn_in(&self, view: &dyn Reader, id: &str) -> Result<bool, GraphError> {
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

    use graph::stand_in::StandInReader;
    use graph::{CommitNumber, Design, Expect, Properties, ReadKind, WriterFacts};

    use crate::{Definitions, NetworkDefinition, Views};

    use super::*;

    /// A stand-in design before a commit: `dec:drop` and `dec:both` are accepted and `dec:maybe` is proposed.
    /// `req:old` is withdrawn twice over, `req:other` and `req:gone` once, and `req:kept` by nothing accepted.
    fn before() -> StandInReader {
        StandInReader::new()
            .with_record("Decision", "dec:drop", decision("accepted"))
            .with_record("Decision", "dec:both", decision("accepted"))
            .with_record("Decision", "dec:maybe", decision("proposed"))
            .with_record("Decision", "dec:gone", decision("accepted"))
            .with_link("OBSOLETES", "dec:drop", "req:old", Properties::new())
            .with_link("OBSOLETES", "dec:both", "req:old", Properties::new())
            .with_link("OBSOLETES", "dec:both", "req:other", Properties::new())
            .with_link("OBSOLETES", "dec:maybe", "req:kept", Properties::new())
            .with_link("OBSOLETES", "dec:gone", "req:gone", Properties::new())
            // A link of another type from an accepted decision withdraws nothing.
            .with_link("DEPENDS_ON", "dec:drop", "req:needed", Properties::new())
    }

    /// The same design after a commit, and the commit's list: `dec:maybe` was accepted; `dec:drop` no longer
    /// withdraws `req:old`, which `dec:both` still does; `dec:both` no longer withdraws `req:other`; `dec:gone`
    /// was deleted, its link first; and a new accepted decision withdraws `req:new`.
    fn after() -> (StandInReader, ChangeList) {
        let reader = StandInReader::new()
            .with_record("Decision", "dec:drop", decision("accepted"))
            .with_record("Decision", "dec:both", decision("accepted"))
            .with_record("Decision", "dec:maybe", decision("accepted"))
            .with_record("Decision", "dec:new", decision("accepted"))
            .with_link("OBSOLETES", "dec:both", "req:old", Properties::new())
            .with_link("OBSOLETES", "dec:maybe", "req:kept", Properties::new())
            .with_link("OBSOLETES", "dec:new", "req:new", Properties::new())
            .with_link("DEPENDS_ON", "dec:drop", "req:needed", Properties::new());
        let deleted = |from: &str, to: &str| Change::LinkDeleted {
            link_type: "OBSOLETES".into(),
            from: from.into(),
            to: to.into(),
        };
        let list = ChangeList {
            before: CommitNumber::new(1),
            after: CommitNumber::new(2),
            entries: vec![
                Change::RecordChanged {
                    record_type: "Decision".into(),
                    id: "dec:maybe".into(),
                    properties: vec!["status".into()],
                },
                deleted("dec:drop", "req:old"),
                deleted("dec:both", "req:other"),
                deleted("dec:gone", "req:gone"),
                Change::RecordDeleted {
                    record_type: "Decision".into(),
                    id: "dec:gone".into(),
                },
                Change::RecordCreated {
                    record_type: "Decision".into(),
                    id: "dec:new".into(),
                },
                Change::LinkCreated {
                    link_type: "OBSOLETES".into(),
                    from: "dec:new".into(),
                    to: "req:new".into(),
                },
            ],
        };
        (reader, list)
    }

    fn set(ids: &[&str]) -> BTreeSet<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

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
            chains: crate::Chains::default(),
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

    #[test]
    fn the_withdrawn_set_is_built_from_a_stand_in_design() {
        let design = before();
        let built = definitions().withdrawn.build(&design).unwrap();
        assert_eq!(built, set(&["req:gone", "req:old", "req:other"]));
        // One stream of the withdrawing type, and the links out of each accepted record of it, narrowed by the key.
        let counter = design.counter();
        assert_eq!(counter.get(ReadKind::RecordsOfType), 1);
        assert_eq!(counter.get(ReadKind::LinksOut), 3);
        assert_eq!(counter.total(), 4);
    }

    /// One record read from its own links answers what the built set answers, record by record, on the design
    /// before the commit and on the design after it; and it reads the links into the one record and the records
    /// at their other ends, never the withdrawing type through.
    #[test]
    fn one_record_read_from_its_own_links_answers_what_the_set_answers() {
        let withdrawn = definitions().withdrawn;
        let ids = [
            "req:old",
            "req:other",
            "req:gone",
            "req:kept",
            "req:new",
            "req:needed",
            "req:nothing-names",
        ];
        for design in [before(), after().0] {
            let built = withdrawn.build(&design).unwrap();
            for id in ids {
                assert_eq!(
                    withdrawn.is_withdrawn_in(&design, id).unwrap(),
                    built.contains(id),
                    "{id}"
                );
            }
        }
        // `req:kept` before the commit: one link into it, from a decision that is not accepted.
        let design = before();
        assert!(!withdrawn.is_withdrawn_in(&design, "req:kept").unwrap());
        let counter = design.counter();
        assert_eq!(counter.get(ReadKind::LinksIn), 1);
        assert_eq!(counter.get(ReadKind::RecordsOfType), 0);
        assert_eq!(counter.total(), 2);
        // A record nothing withdraws costs the one ask.
        let design = before();
        assert!(
            !withdrawn
                .is_withdrawn_in(&design, "req:nothing-names")
                .unwrap()
        );
        assert_eq!(design.counter().total(), 1);
    }

    #[test]
    fn the_withdrawn_set_moved_forward_by_a_list_equals_the_set_built_fresh_from_the_reader_after()
    {
        let withdrawn = definitions().withdrawn;
        let held = withdrawn.build(&before()).unwrap();
        let (after, list) = after();
        let moved = withdrawn.forward(&held, &list, &after).unwrap();
        assert_eq!(moved, set(&["req:kept", "req:new", "req:old"]));
        // Moved forward, the withdrawing type is not read through again: only the records the list names are.
        assert_eq!(after.counter().get(ReadKind::RecordsOfType), 0);
        assert_eq!(moved, withdrawn.build(&after).unwrap());

        // A list that names no decision and no withdrawing link reads nothing and leaves the set as it was.
        let (after, _) = self::after();
        let other = ChangeList {
            before: CommitNumber::new(1),
            after: CommitNumber::new(2),
            entries: vec![Change::RecordCreated {
                record_type: "Requirement".into(),
                id: "req:new".into(),
            }],
        };
        assert_eq!(withdrawn.forward(&held, &other, &after).unwrap(), held);
        assert_eq!(after.counter().total(), 0);
    }

    #[test]
    fn a_read_that_fails_fails_the_withdrawn_set_with_the_storage_failures_words() {
        let withdrawn = definitions().withdrawn;
        let words = "the disk failed under the decisions";
        let failed = Err(GraphError::Storage(words.to_string()));

        let unreadable = before().failing(ReadKind::RecordsOfType, Some("Decision"), words);
        assert_eq!(withdrawn.build(&unreadable), failed);
        let no_links = before().failing(ReadKind::LinksOut, Some("OBSOLETES"), words);
        assert_eq!(withdrawn.build(&no_links), failed);

        // Moved forward: the set held is not answered half moved.
        let held = withdrawn.build(&before()).unwrap();
        let (after, list) = after();
        let after = after.failing(ReadKind::Record, Some("Decision"), words);
        assert_eq!(withdrawn.forward(&held, &list, &after), failed);
        let (after, list) = self::after();
        let after = after.failing(ReadKind::LinksIn, Some("OBSOLETES"), words);
        assert_eq!(withdrawn.forward(&held, &list, &after), failed);
    }

    #[test]
    fn a_stopped_reader_ends_the_withdrawn_set_as_stopped() {
        let withdrawn = definitions().withdrawn;
        let design = before();
        design.stop();
        assert_eq!(withdrawn.build(&design), Err(GraphError::Stopped));
        // Stopped part-way: the stream of decisions is open when the links of the first accepted one are asked for.
        let part_way = before().stopped_from_read(2);
        assert_eq!(withdrawn.build(&part_way), Err(GraphError::Stopped));

        let held = withdrawn.build(&before()).unwrap();
        let (after, list) = after();
        after.stop();
        assert_eq!(
            withdrawn.forward(&held, &list, &after),
            Err(GraphError::Stopped)
        );
    }
}
