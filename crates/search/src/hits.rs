// Draws from reflow2 0.105.0 crates/reflow2-core/src/search.rs: `SearchResult` (hits, stale, limit, searched), the
// hit read through the store with a missing one put in `stale`, and `linked_records`' order and limit; and from
// foundation/store/engine/fulltext.rs, `search_fulltext`: the count compared on an empty result.
//! A search (detailed design 5, `hits.rs`; section 3, "Search"): hits in order of score, each with its record and
//! its linked records (choice T6), and an empty answer from an index short of the store rebuilt and asked again
//! (choice T7).

use graph::{Reader, Record, StopSignal};
use views::{Neighbour, Results};

use crate::follow::Follower;
use crate::index::Found;
use crate::{Definitions, Rebuilt, SearchError, Why};

/// One hit: a record's id and type, its score, the record as read through the view, and its linked records.
/// The rest of what reflow2's hit carries (name, excerpt, status, kind, age, route) is shaped by the handler of
/// `search_design`, with `kinds` where a field is a kind's rule (choice T6).
#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    /// The record's id.
    pub id: String,
    /// The record's type.
    pub record_type: String,
    /// Its BM25 score: comparable within one answer, not across asks.
    pub score: f32,
    /// The record, as the view holds it.
    pub record: Record,
    /// The records linked to it along the link types handed in, read from `views` as of the same view: outgoing
    /// first, then by link type, then by id, at most as many as handed in (reflow2: 8).
    pub linked: Vec<Neighbour>,
}

/// What a search answers (reflow2's `SearchResult`), with any rebuild beside it.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchResult {
    /// The hits, highest score first.
    pub hits: Vec<Hit>,
    /// Ids the index named that the view does not hold. When the index is ahead of an older view, a record
    /// deleted after it shows here.
    pub stale: Vec<String>,
    /// The limit that bounded the hits: as many hits as the limit means there may be more.
    pub limit: usize,
    /// How many documents the index searched: what tells "nothing matched in 6,000" from "nothing matched in 0".
    pub searched: u64,
    /// The rebuilds made since the last answer, each with why (interface 5, rule 7).
    pub rebuilt: Vec<Rebuilt>,
}

/// Search `view` for `words` (detailed design 5, section 3, "Search", steps 1 to 6). The caller's view is only
/// read (its commit number, each hit's record and its links), so it is taken as the read asks of `graph`; the
/// design whose lists are taken in, and the newest view a rebuild reads, are the follower's.
pub(crate) fn search(
    follower: &Follower,
    view: &dyn Reader,
    words: &str,
    record_type: Option<&str>,
    limit: usize,
    stop: Option<&StopSignal>,
) -> Result<SearchResult, SearchError> {
    // 1. Catch up to the view's commit number.
    let mut reading = {
        let state = follower.caught_up(view.commit_number(), stop)?;
        state.index.reading(&state.design_id()?)
    };
    // 2 and 3. The words read as reflow2 reads them; the top hits, of the type if one was given.
    let mut found = reading.search(words, record_type, limit)?;
    if found.is_empty() {
        // Choice T7: nothing came back, so the documents are counted against the records that belong in the index,
        // at the commit the index is at; if they differ, the index is rebuilt and the words asked again.
        let mut state = follower.lock();
        let newest = follower.take_in(&mut state, stop)?;
        let indexed = state.index.reading(&state.design_id()?).documents();
        let searchable = follower.searchable(&*newest)?;
        if indexed != searchable {
            let why = Why::CountsDiffered {
                indexed,
                searchable,
            };
            follower.rebuild(&mut state, &*newest, why, stop)?;
            reading = state.index.reading(&state.design_id()?);
            found = reading.search(words, record_type, limit)?;
        }
    }
    // 4 and 5. Each hit's record read through the view, and its linked records from `views`.
    let (hits, stale) = read_hits(view, &*follower.views, found, &follower.definitions)?;
    // 6. The hits, `stale`, the limit, and how many documents were searched.
    let rebuilt = std::mem::take(&mut follower.lock().reports);
    Ok(SearchResult {
        hits,
        stale,
        limit,
        searched: reading.documents(),
        rebuilt,
    })
}

/// Steps 4 and 5 of a search: each document the index found, in the order found, read through `reader` as a hit
/// with its record and its linked records, or named in the second list, `stale`, when `reader` does not hold its
/// record. Any reader serves, so it is tested against a stand-in; a read that fails or is stopped fails it with
/// that failure, unchanged. The linked records are asked of `views`.
fn read_hits(
    reader: &dyn Reader,
    views: &dyn Results,
    found: Vec<Found>,
    definitions: &Definitions,
) -> Result<(Vec<Hit>, Vec<String>), SearchError> {
    let mut hits = Vec::with_capacity(found.len());
    let mut stale = Vec::new();
    for one in found {
        match reader.record(&one.record_type, &one.id)? {
            Some(record) => {
                let mut linked =
                    views.neighbours(reader, &one.id, Some(&definitions.linked_types))?;
                linked.truncate(definitions.linked_at_most);
                hits.push(Hit {
                    id: one.id,
                    record_type: one.record_type,
                    score: one.score,
                    record,
                    linked,
                });
            }
            None => stale.push(one.id),
        }
    }
    Ok((hits, stale))
}

#[cfg(test)]
mod tests {
    use graph::stand_in::StandInReader;
    use graph::{GraphError, ReadKind, props};
    use views::stand_in::StandInResults;

    use super::*;

    fn definitions() -> Definitions {
        Definitions {
            linked_types: vec!["DECOMPOSES".into(), "SUPERSEDES".into()],
            linked_at_most: 2,
            record_types: Vec::new(),
        }
    }

    /// A made-up design held by a stand-in reader: `req:a` with three links along the link types handed in and one
    /// along another, and `dec:x` with none.
    fn design() -> StandInReader {
        StandInReader::new()
            .with_record(
                "Requirement",
                "req:a",
                props! {"name" => "A", "statement" => "The pump starts."},
            )
            .with_record("Decision", "dec:x", props! {"name" => "X"})
            .with_link("SUPERSEDES", "req:a", "req:old", props! {})
            .with_link("DECOMPOSES", "req:a", "req:part", props! {})
            .with_link("DECOMPOSES", "req:whole", "req:a", props! {})
            .with_link("DEPENDS_ON", "req:a", "dec:x", props! {})
    }

    /// What the index found, in its order: `req:a`, a record the design no longer holds, and `dec:x`.
    fn found() -> Vec<Found> {
        let one = |record_type: &str, id: &str, score| Found {
            id: id.to_string(),
            record_type: record_type.to_string(),
            score,
        };
        vec![
            one("Requirement", "req:a", 2.5),
            one("Requirement", "req:gone", 2.0),
            one("Decision", "dec:x", 1.0),
        ]
    }

    #[test]
    fn hits_are_read_from_a_stand_in_reader_and_a_hit_whose_record_is_gone_is_reported_as_stale() {
        let reader = design();
        let (hits, stale) =
            read_hits(&reader, &StandInResults::new(), found(), &definitions()).unwrap();
        assert_eq!(stale, ["req:gone"]);
        let named: Vec<(&str, &str, f32)> = hits
            .iter()
            .map(|h| (h.record_type.as_str(), h.id.as_str(), h.score))
            .collect();
        assert_eq!(
            named,
            [("Requirement", "req:a", 2.5), ("Decision", "dec:x", 1.0)]
        );
        // The record is the reader's.
        assert_eq!(
            hits[0].record.properties,
            props! {"name" => "A", "statement" => "The pump starts."}
        );
        assert_eq!(hits[0].record.id, "req:a");
        // The linked records: along the link types handed in only, outgoing first, then by link type, and no more
        // than handed in, so the third, incoming, is left out.
        let linked: Vec<String> = hits[0]
            .linked
            .iter()
            .map(|n| format!("{} {} {}", n.direction.word(), n.link_type(), n.other()))
            .collect();
        assert_eq!(
            linked,
            ["out DECOMPOSES req:part", "out SUPERSEDES req:old"]
        );
        assert!(hits[1].linked.is_empty());
        // One read for each document found, and the links of each record held, by the two link types: none for
        // the record that is gone.
        let counter = reader.counter();
        assert_eq!(counter.get(ReadKind::Record), 3);
        assert_eq!(counter.get(ReadKind::LinksOut), 4);
        assert_eq!(counter.get(ReadKind::LinksIn), 4);
        assert_eq!(counter.total(), 11);

        // Nothing found reads nothing.
        let reader = design();
        let (hits, stale) =
            read_hits(&reader, &StandInResults::new(), Vec::new(), &definitions()).unwrap();
        assert!(hits.is_empty() && stale.is_empty());
        assert_eq!(reader.counter().total(), 0);
    }

    #[test]
    fn a_read_that_fails_or_is_stopped_while_hits_are_read_fails_the_search_with_that_failure() {
        let words = "the disk failed under a hit";
        let storage = || GraphError::Storage(words.to_string());

        let no_record = design().failing(ReadKind::Record, Some("Decision"), words);
        let failed =
            read_hits(&no_record, &StandInResults::new(), found(), &definitions()).unwrap_err();
        assert_eq!(failed, SearchError::Read(storage()));
        assert_eq!(failed.to_string(), words);

        let no_links = design().failing(ReadKind::LinksIn, Some("SUPERSEDES"), words);
        let failed =
            read_hits(&no_links, &StandInResults::new(), found(), &definitions()).unwrap_err();
        assert_eq!(
            failed,
            SearchError::Views(views::ViewsError::Read(storage()))
        );
        assert!(failed.to_string().ends_with(words), "{failed}");

        // A stopped reader still answers a hit's record; its links are a stream, which ends as "stopped".
        let stopped = design();
        stopped.stop();
        assert_eq!(
            read_hits(&stopped, &StandInResults::new(), found(), &definitions()).unwrap_err(),
            SearchError::Views(views::ViewsError::Read(GraphError::Stopped))
        );
        assert_eq!(stopped.counter().get(ReadKind::Record), 1);
    }
}
