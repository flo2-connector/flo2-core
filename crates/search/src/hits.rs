// Draws from reflow2 0.105.0 crates/reflow2-core/src/search.rs: `SearchResult` (hits, stale, limit, searched), the
// hit read through the store with a missing one put in `stale`, and `linked_records`' order and limit; and from
// foundation/store/engine/fulltext.rs, `search_fulltext`: the count compared on an empty result.
//! A search (detailed design 5, `hits.rs`; section 3, "Search"): hits in order of score, each with its record and
//! its linked records (choice T6), and an empty answer from an index short of the store rebuilt and asked again
//! (choice T7).

use graph::{Reader, Record, StopSignal, View};
use views::Neighbour;

use crate::follow::Follower;
use crate::{Rebuilt, SearchError, Why};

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

/// Search `view` for `words` (detailed design 5, section 3, "Search", steps 1 to 6).
pub(crate) fn search(
    follower: &Follower,
    view: &View,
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
        let searchable = follower.searchable(&newest)?;
        if indexed != searchable {
            let why = Why::CountsDiffered {
                indexed,
                searchable,
            };
            follower.rebuild(&mut state, &newest, why, stop)?;
            reading = state.index.reading(&state.design_id()?);
            found = reading.search(words, record_type, limit)?;
        }
    }
    // 4 and 5. Each hit's record read through the view, and its linked records from `views`.
    let mut hits = Vec::with_capacity(found.len());
    let mut stale = Vec::new();
    let definitions = &follower.definitions;
    for one in found {
        match view.record(&one.record_type, &one.id)? {
            Some(record) => {
                let mut linked = views::neighbours(view, &one.id, Some(&definitions.linked_types))?;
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
