// Draws from reflow2 0.105.0 crates/reflow2-core/src/foundation/store/engine/fulltext.rs, `reindex_fulltext`: clear,
// then write every record of every type with full-text properties, then commit; a rebuild that fails keeps nothing.
// Read through a view here instead of a scan of the store (detailed design 5, section 7).
//! Building the index again from a view, when it cannot be trusted (detailed design 5, `rebuild.rs`; choices T2,
//! T7; interface 5, rule 7): the one path that reads every record, and it is reported.

use graph::{Reader, StopSignal, View};

use crate::follow::{Follower, State, values};
use crate::{Rebuilt, SearchError, Why};

impl Follower {
    /// Build the index again from `newest`: every record of every type with full-text properties, read through the
    /// view, the index cleared and written, and committed carrying the view's commit number. `stop` ends it; a
    /// rebuild that is stopped or fails keeps nothing, the index stays untrusted, and the next ask rebuilds.
    /// Reported beside the next answer, with `why`. The caller holds the lock.
    pub(crate) fn rebuild(
        &self,
        state: &mut State,
        newest: &View,
        why: Why,
        stop: Option<&StopSignal>,
    ) -> Result<(), SearchError> {
        state.untrusted = Some(why.clone());
        let reading = match stop {
            Some(stop) => newest.with_stop(stop.clone()),
            None => newest.clone(),
        };
        let writing = state.index.writer(&state.design_id()?)?;
        writing.clear()?;
        let mut records = 0u64;
        for record_type in &self.definitions.record_types {
            let names = reading.fulltext_properties(record_type)?;
            if names.is_empty() {
                continue;
            }
            for record in reading.records_of_type(record_type)? {
                let record = record?;
                writing.put(record_type, &record.id, &values(names, &record))?;
                records += 1;
            }
        }
        self.wait_at_the_gate();
        if stop.is_some_and(StopSignal::is_raised) {
            return Err(SearchError::Read(graph::GraphError::Stopped));
        }
        let stamp = self.stamp(state, newest)?;
        writing.commit(&stamp)?;
        self.committed(state, stamp);
        state.untrusted = None;
        state.checked = true;
        self.rebuilt();
        state.reports.push(Rebuilt {
            why,
            records,
            at: newest.commit_number(),
        });
        Ok(())
    }

    /// How many records of the types with full-text properties `view` holds: what the index should hold as
    /// documents (choice T7). The counts are `views`' (detailed design 4, choice V6), kept current at each commit,
    /// so an empty search does not count the store's keys again.
    pub(crate) fn searchable(&self, view: &View) -> Result<u64, SearchError> {
        let mut total = 0;
        for record_type in &self.definitions.record_types {
            if !view.fulltext_properties(record_type)?.is_empty() {
                total += self
                    .views
                    .count(view, views::Count::Records(record_type))
                    .map_err(SearchError::Views)?;
            }
        }
        Ok(total)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use graph::{Design, Expect, WriterFacts, props};

    use crate::index::tests::stamp;
    use crate::index::{Stamp, TextIndex};
    use crate::{Definitions, IndexPlace, Search, Why};

    fn definitions() -> Definitions {
        Definitions {
            linked_types: Vec::new(),
            linked_at_most: 8,
            record_types: vec!["Requirement".into(), "Snapshot".into()],
        }
    }

    /// `views` registered with `design`, as `tools` registers it before the index is attached.
    fn views_of(design: &Design) -> views::Views {
        views::Views::register(
            design,
            views::Definitions {
                withdrawn: views::Withdrawn {
                    by_type: "Decision".into(),
                    property: "status".into(),
                    value: "accepted".into(),
                    link_type: "OBSOLETES".into(),
                },
                network: views::NetworkDefinition {
                    member_types: vec!["Requirement".into()],
                    coupling_types: Vec::new(),
                    review_prefix: String::new(),
                },
            },
        )
        .unwrap()
    }

    fn folder(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("search-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn write_one(design: &Design, id: &str, statement: &str) {
        let mut b = design
            .batch(Duration::from_secs(5), WriterFacts::nobody("a test"))
            .unwrap();
        b.put_record(
            "Requirement",
            id,
            props! {"name" => id, "statement" => statement},
            Expect::Either,
        )
        .unwrap();
        b.commit().unwrap();
    }

    /// An index whose last commit carried `kept`, in `dir`.
    fn index_carrying(dir: &std::path::Path, kept: &Stamp) {
        let (index, _) = TextIndex::open(&IndexPlace::Folder(dir.to_path_buf())).unwrap();
        index
            .writer(crate::index::tests::TEST_DESIGN)
            .unwrap()
            .commit(kept)
            .unwrap();
    }

    fn attached_over(dir: &std::path::Path) -> (Design, Search) {
        let design = Design::in_memory(schema::the_schema(), "0123456789abcdef", "test").unwrap();
        let search = Search::attach(
            &design,
            definitions(),
            &IndexPlace::Folder(dir.to_path_buf()),
            views_of(&design),
        )
        .unwrap();
        design.seal();
        write_one(&design, "req:one", "The pump starts within two seconds.");
        (design, search)
    }

    fn rebuilt_because(search: &Search, design: &Design) -> Vec<Why> {
        search
            .search(&design.view(), "pump", None, 10, None)
            .unwrap()
            .rebuilt
            .into_iter()
            .map(|r| r.why)
            .collect()
    }

    #[test]
    fn an_index_built_under_another_full_text_mark_is_rebuilt_and_says_so() {
        let dir = folder("other-mark");
        index_carrying(
            &dir,
            &Stamp {
                fulltext_mark: "sha256:an older list of fields".into(),
                ..stamp(0)
            },
        );
        let (design, search) = attached_over(&dir);
        assert_eq!(rebuilt_because(&search, &design), [Why::MarkChanged]);
        drop((search, design));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_index_of_another_design_or_format_is_rebuilt_and_says_so() {
        let dir = folder("other-design");
        index_carrying(
            &dir,
            &Stamp {
                design: "fedcba9876543210".into(),
                ..stamp(0)
            },
        );
        let (design, search) = attached_over(&dir);
        assert_eq!(
            rebuilt_because(&search, &design),
            [Why::OtherDesign("fedcba9876543210".into())]
        );
        drop((search, design));
        std::fs::remove_dir_all(&dir).unwrap();

        let dir = folder("other-format");
        index_carrying(
            &dir,
            &Stamp {
                format: crate::index::FORMAT + 1,
                ..stamp(0)
            },
        );
        let (design, search) = attached_over(&dir);
        assert_eq!(
            rebuilt_because(&search, &design),
            [Why::OtherFormat(crate::index::FORMAT + 1)]
        );
        drop((search, design));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_stopped_rebuild_keeps_nothing_and_the_next_ask_rebuilds() {
        let design = Design::in_memory(schema::the_schema(), "0123456789abcdef", "test").unwrap();
        let search = Search::attach(
            &design,
            definitions(),
            &IndexPlace::Memory,
            views_of(&design),
        )
        .unwrap();
        search.hold(true);
        design.seal();
        write_one(&design, "req:one", "The pump starts within two seconds.");
        let stop = graph::StopSignal::new();
        stop.raise();
        let stopped = search.search(&design.view(), "pump", None, 10, Some(&stop));
        assert_eq!(
            stopped.unwrap_err(),
            crate::SearchError::Read(graph::GraphError::Stopped)
        );
        assert_eq!((search.rebuilds(), search.index_commits()), (0, 0));
        assert_eq!(search.at(), None, "still untrusted");
        let answer = search
            .search(&design.view(), "pump", None, 10, None)
            .unwrap();
        assert_eq!(answer.hits.len(), 1);
        assert_eq!(answer.rebuilt.len(), 1);
        assert_eq!(search.rebuilds(), 1);
    }
}
