// Draws from reflow2 0.105.0 crates/reflow2-core/src/foundation/store/engine/fulltext.rs, `reindex_fulltext`: clear,
// then write every record of every type with full-text properties, then commit; a rebuild that fails keeps nothing.
// Read through a view here instead of a scan of the store (detailed design 5, section 7).
//! Building the index again from a view, when it cannot be trusted (detailed design 5, `rebuild.rs`; choices T2,
//! T7; interface 5, rule 7): the one path that reads every record, and it is reported.
//!
//! The reading is apart from the rest: [`fill`] reads every record through the read asks of `graph` and writes it
//! to an open writer, and [`searchable`] counts what the index should hold through the read asks and the kept
//! results of `views`. Neither names a view or a design, so each is tested against a stand-in reader, with a read
//! made to fail or the reader stopped. [`Follower::rebuild`] names the view, because it puts the call's stop signal
//! around a copy of it, and the design, whose id and last commit the index's commit carries.

use graph::{Reader, StopSignal, View};
use views::Kept;

use crate::follow::{Follower, State, values};
use crate::index::Writing;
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
        let records = fill(&reading, &self.definitions.record_types, &writing)?;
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
    /// so an empty search does not count the store's keys again. The view is named here because `views` keeps its
    /// counts with it; the counting itself is [`searchable`].
    pub(crate) fn searchable(&self, view: &View) -> Result<u64, SearchError> {
        searchable(view, &self.views.of(view), &self.definitions.record_types)
    }
}

/// The reading of a rebuild: every record of every one of `record_types` that has full-text properties, read
/// through `reading` and written to `writing`. Answers how many records were written. It commits nothing: a read
/// that fails or is stopped part-way fails it with that failure, unchanged, and the caller then lets the writer go,
/// so the index keeps what its last commit held.
pub(crate) fn fill(
    reading: &dyn Reader,
    record_types: &[String],
    writing: &Writing<'_>,
) -> Result<u64, SearchError> {
    let mut records = 0u64;
    for record_type in record_types {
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
    Ok(records)
}

/// How many records of those of `record_types` that have full-text properties the design holds: which types have
/// them is asked of `reader`, and each count of `kept`, the kept results of the same commit.
pub(crate) fn searchable(
    reader: &dyn Reader,
    kept: &dyn Kept,
    record_types: &[String],
) -> Result<u64, SearchError> {
    let mut total = 0;
    for record_type in record_types {
        if !reader.fulltext_properties(record_type)?.is_empty() {
            total += kept
                .count(views::Count::Records(record_type))
                .map_err(SearchError::Views)?;
        }
    }
    Ok(total)
}

#[cfg(test)]
pub(crate) mod tests {
    use std::time::Duration;

    use graph::stand_in::StandInReader;
    use graph::{Design, Expect, GraphError, ReadKind, WriterFacts, props};
    use views::stand_in::StandInKept;

    use crate::index::tests::{TEST_DESIGN, stamp};
    use crate::index::{Stamp, TextIndex};
    use crate::{Definitions, IndexPlace, Search, SearchError, Why};

    use super::{fill, searchable};

    /// A made-up design held by a stand-in reader: two requirements and a decision, whose types were given
    /// full-text properties, and a snapshot, whose type was given none.
    pub(crate) fn made_up() -> StandInReader {
        StandInReader::new()
            .with_fulltext("Requirement", &["name", "statement"])
            .with_fulltext("Decision", &["name", "rationale"])
            .with_record(
                "Requirement",
                "req:one",
                props! {"name" => "Start", "statement" => "The pump starts within two seconds."},
            )
            .with_record(
                "Requirement",
                "req:two",
                props! {"name" => "Close", "statement" => "The valve closes on loss of power."},
            )
            .with_record(
                "Decision",
                "dec:one",
                props! {"name" => "One pump", "rationale" => "A pump is cheaper than a tank.", "status" => "accepted"},
            )
            .with_record(
                "Snapshot",
                "snap:one",
                props! {"name" => "Frozen", "statement" => "The pump as it stood."},
            )
    }

    /// The record types handed in for [`made_up`], sorted as `search` sorts them when it is attached.
    pub(crate) fn made_up_types() -> Vec<String> {
        vec!["Decision".into(), "Requirement".into(), "Snapshot".into()]
    }

    /// A new index in a folder of its own, filled from [`made_up`] and committed carrying commit number 1.
    pub(crate) fn filled(name: &str) -> (std::path::PathBuf, TextIndex) {
        let dir = folder(name);
        let (index, set_aside) = TextIndex::open(&IndexPlace::Folder(dir.clone())).unwrap();
        assert!(set_aside.is_none());
        let writing = index.writer(TEST_DESIGN).unwrap();
        writing.clear().unwrap();
        assert_eq!(fill(&made_up(), &made_up_types(), &writing), Ok(3));
        writing.commit(&stamp(1)).unwrap();
        (dir, index)
    }

    /// The ids `words` find in `index`, sorted.
    pub(crate) fn found(index: &TextIndex, words: &str) -> Vec<String> {
        let mut ids: Vec<String> = index
            .reading(TEST_DESIGN)
            .search(words, None, 10)
            .unwrap()
            .into_iter()
            .map(|f| f.id)
            .collect();
        ids.sort();
        ids
    }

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
                chains: views::Chains::default(),
            },
        )
        .unwrap()
    }

    pub(crate) fn folder(name: &str) -> std::path::PathBuf {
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

    #[test]
    fn an_index_filled_from_a_stand_in_design_holds_one_document_for_each_record_with_full_text_properties()
     {
        let reader = made_up();
        let dir = folder("fill-stand-in");
        let (index, _) = TextIndex::open(&IndexPlace::Folder(dir.clone())).unwrap();
        let writing = index.writer(TEST_DESIGN).unwrap();
        writing.clear().unwrap();
        assert_eq!(fill(&reader, &made_up_types(), &writing), Ok(3));
        // Written and not committed, the index holds nothing yet: the fill commits nothing itself.
        assert_eq!(index.reading(TEST_DESIGN).documents(), 0);
        writing.commit(&stamp(1)).unwrap();

        assert_eq!(index.reading(TEST_DESIGN).documents(), 3);
        assert_eq!(found(&index, "pump"), ["dec:one", "req:one"]);
        assert_eq!(found(&index, "valve"), ["req:two"]);
        // Each full-text value is in the document, and no other property: the decision's status is not.
        assert_eq!(found(&index, "close"), ["req:two"]);
        assert_eq!(found(&index, "accepted"), Vec::<String>::new());
        // The snapshot's type has no full-text property: it is not written, and its records are not read.
        assert_eq!(found(&index, "frozen"), Vec::<String>::new());
        let counter = reader.counter();
        assert_eq!(counter.get(ReadKind::FulltextProperties), 3);
        assert_eq!(counter.get(ReadKind::RecordsOfType), 2);
        assert_eq!(counter.total(), 5);
        drop(index);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_read_that_fails_part_way_through_a_fill_fails_it_with_the_stores_words_and_nothing_is_committed()
     {
        let (dir, index) = filled("fill-fails");
        let words = "the disk failed under the requirements";
        let storage = || Err(SearchError::Read(GraphError::Storage(words.to_string())));
        // The decisions are read and written first; the requirements, a third among them, cannot be read.
        let more = made_up().with_record(
            "Requirement",
            "req:three",
            props! {"name" => "Third", "statement" => "The alarm sounds."},
        );
        let part_way = more.failing(ReadKind::RecordsOfType, Some("Requirement"), words);
        let writing = index.writer(TEST_DESIGN).unwrap();
        writing.clear().unwrap();
        let failed = fill(&part_way, &made_up_types(), &writing);
        assert_eq!(failed, storage());
        assert_eq!(failed.unwrap_err().to_string(), words);
        assert_eq!(part_way.counter().get(ReadKind::RecordsOfType), 2);
        // A rebuild returns here, before its commit, and its writer is let go.
        drop(writing);
        assert_eq!(index.reading(TEST_DESIGN).documents(), 3);
        assert_eq!(found(&index, "valve"), ["req:two"]);
        assert_eq!(found(&index, "alarm"), Vec::<String>::new());
        assert_eq!(index.stamp(), Some(stamp(1)));

        // The ask for a type's full-text properties failing fails it the same way.
        let no_names = made_up().failing(ReadKind::FulltextProperties, Some("Requirement"), words);
        let writing = index.writer(TEST_DESIGN).unwrap();
        assert_eq!(fill(&no_names, &made_up_types(), &writing), storage());
        drop(writing);

        // Stopped as the third ask is made, with the decisions written: it ends as "stopped".
        let stopped = made_up().stopped_from_read(3);
        let writing = index.writer(TEST_DESIGN).unwrap();
        writing.clear().unwrap();
        assert_eq!(
            fill(&stopped, &made_up_types(), &writing),
            Err(SearchError::Read(GraphError::Stopped))
        );
        drop(writing);
        assert_eq!(index.reading(TEST_DESIGN).documents(), 3);
        assert_eq!(index.stamp(), Some(stamp(1)));
        drop(index);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_records_that_belong_in_the_index_are_counted_for_the_types_with_full_text_properties_only()
     {
        let reader = made_up();
        let kept = StandInKept::over(&reader);
        assert_eq!(searchable(&reader, &kept, &made_up_types()), Ok(3));
        // The snapshots are not counted: one count for each of the two types with full-text properties.
        assert_eq!(reader.counter().get(ReadKind::CountRecords), 2);
        // The counts are the kept results', whatever the reader holds.
        let given = StandInKept::over(&reader).with_count(views::Count::Records("Requirement"), 40);
        assert_eq!(searchable(&reader, &given, &made_up_types()), Ok(41));
        assert_eq!(searchable(&reader, &kept, &[]), Ok(0));

        let words = "the disk failed under the counts";
        let failing = made_up().failing(ReadKind::CountRecords, Some("Requirement"), words);
        let kept = StandInKept::over(&failing);
        assert_eq!(
            searchable(&failing, &kept, &made_up_types()),
            Err(SearchError::Views(views::ViewsError::NotBuilt {
                result: views::Derived::Counts,
                failure: GraphError::Storage(words.to_string()),
            }))
        );
        let no_names = made_up().failing(ReadKind::FulltextProperties, None, words);
        let kept = StandInKept::over(&no_names);
        assert_eq!(
            searchable(&no_names, &kept, &made_up_types()),
            Err(SearchError::Read(GraphError::Storage(words.to_string())))
        );
    }
}
