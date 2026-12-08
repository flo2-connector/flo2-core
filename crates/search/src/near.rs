//! Records that read like a text (detailed design 5, `near.rs`; section 3; choice T5): the text scored against the
//! committed records with the batch's own records counted as if they were in the index, and the batch's records
//! scored with the same weights.
//!
//! reflow2 0.105.0 wrote the batch's text into the index and committed it before the near-match check searched
//! (`crates/reflow2-mcp/src/tools/capture.rs`, `search_first`; `engine/mod.rs`, publishing a batch's text). Here
//! the index holds committed records only (interface 15, section 2). The same scores come from Tantivy's published
//! hook for the statistics BM25 reads (`Bm25StatisticsProvider`): the number of documents, the number of tokens in
//! the text field, and how many documents hold each term, each with the batch's documents added. A batch record
//! that is already committed stands in for its committed document, which is left out of the hits and left in the
//! statistics, as reflow2's replaced document stayed in them until a merge. A batch's document holds the design's
//! id, as reflow2's committed one did, so it is counted in that term's statistics and given its weight (settled on
//! the owner's word of 2026-12-07, with the design-id field).
//!
//! The check's rule (half the new record's own score, 12 asked, 6 reported, 12 words at least, which match may
//! refuse) is `kinds`' (interface 4); this only scores.

use std::collections::{HashMap, HashSet};

use graph::CommitNumber;
use tantivy::collector::TopDocs;
use tantivy::fieldnorm::FieldNormReader;
use tantivy::query::{Bm25StatisticsProvider, Bm25Weight};
use tantivy::schema::Field;
use tantivy::{Searcher, Term};

use crate::follow::Follower;
use crate::index::failed;
use crate::{Rebuilt, SearchError};

/// A record of the open batch, of a type with full-text properties: its type, its id and its full-text values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchRecord {
    /// The record's type.
    pub record_type: String,
    /// Its id.
    pub id: String,
    /// Its full-text values, as the batch holds them.
    pub values: Vec<String>,
}

/// One record that reads like the text.
#[derive(Debug, Clone, PartialEq)]
pub struct Alike {
    /// The record's id.
    pub id: String,
    /// Its type.
    pub record_type: String,
    /// Its BM25 score for the text.
    pub score: f32,
    /// Whether it is one of the batch's records rather than a committed one.
    pub from_batch: bool,
}

/// What "records that read like this text" answers: the records, highest score first, and any rebuild beside it.
#[derive(Debug, Clone, PartialEq)]
pub struct ReadAlike {
    /// The records, highest score first; among equal scores, the committed before the batch's, then by id and type.
    pub alike: Vec<Alike>,
    /// The rebuilds made since the last answer, each with why.
    pub rebuilt: Vec<Rebuilt>,
}

/// A batch record's document, as the index would hold it: how many tokens, and how often each.
struct BatchDocument<'a> {
    record: &'a BatchRecord,
    tokens: u32,
    frequency: HashMap<String, u32>,
}

/// The committed index's statistics with the batch's documents added.
struct WithTheBatch<'a> {
    searcher: &'a Searcher,
    text: Field,
    graph_id: Field,
    documents: u64,
    tokens: u64,
    holding: HashMap<String, u64>,
}

impl Bm25StatisticsProvider for WithTheBatch<'_> {
    fn total_num_tokens(&self, field: Field) -> tantivy::Result<u64> {
        let committed = Bm25StatisticsProvider::total_num_tokens(self.searcher, field)?;
        // Each of the batch's documents holds one token in the design-id field.
        let batch = if field == self.text {
            self.tokens
        } else if field == self.graph_id {
            self.documents
        } else {
            0
        };
        Ok(committed + batch)
    }

    fn total_num_docs(&self) -> tantivy::Result<u64> {
        Ok(Bm25StatisticsProvider::total_num_docs(self.searcher)? + self.documents)
    }

    fn doc_freq(&self, term: &Term) -> tantivy::Result<u64> {
        let committed = Bm25StatisticsProvider::doc_freq(self.searcher, term)?;
        let batch = if term.field() == self.text {
            term.value()
                .as_str()
                .and_then(|word| self.holding.get(word))
                .copied()
                .unwrap_or(0)
        } else if term.field() == self.graph_id {
            // Every document of the batch holds the design's id.
            self.documents
        } else {
            0
        };
        Ok(committed + batch)
    }
}

/// The records of every type that read like `text`, as of commit `base` or later (detailed design 5, section 3,
/// "Records that read like this text").
pub(crate) fn read_alike(
    follower: &Follower,
    base: CommitNumber,
    text: &str,
    how_many: usize,
    batch: &[BatchRecord],
) -> Result<ReadAlike, SearchError> {
    let reading = {
        let state = follower.caught_up(base, None)?;
        state.index.reading(&state.design_id()?)
    };
    let rebuilt = std::mem::take(&mut follower.lock().reports);
    let Some(words) = reading.words(text)? else {
        return Ok(ReadAlike {
            alike: Vec::new(),
            rebuilt,
        });
    };
    if how_many == 0 {
        return Ok(ReadAlike {
            alike: Vec::new(),
            rebuilt,
        });
    }

    // The batch's documents, read by the analyzer the index uses.
    let mut documents = Vec::with_capacity(batch.len());
    for record in batch {
        let tokens = reading.tokens(&record.values.join("\n"))?;
        let mut frequency = HashMap::new();
        for token in &tokens {
            *frequency.entry(token.clone()).or_insert(0u32) += 1;
        }
        documents.push(BatchDocument {
            record,
            tokens: u32::try_from(tokens.len()).unwrap_or(u32::MAX),
            frequency,
        });
    }
    let mut holding: HashMap<String, u64> = HashMap::new();
    for document in &documents {
        for word in document.frequency.keys() {
            *holding.entry(word.clone()).or_insert(0) += 1;
        }
    }
    let statistics = WithTheBatch {
        searcher: &reading.searcher,
        text: reading.fields.text,
        graph_id: reading.fields.graph_id,
        documents: documents.len() as u64,
        tokens: documents.iter().map(|d| u64::from(d.tokens)).sum(),
        holding,
    };

    // The committed records, scored with the batch counted; a batch record's committed document left out.
    let replaced: HashSet<(&str, &str)> = batch
        .iter()
        .map(|r| (r.record_type.as_str(), r.id.as_str()))
        .collect();
    let query = reading.query(&words, None);
    let top = reading.top(how_many + replaced.len(), |n| {
        reading.searcher.search_with_statistics_provider(
            &query,
            &TopDocs::with_limit(n).order_by_score(),
            &statistics,
        )
    })?;
    let mut alike: Vec<Alike> = top
        .into_iter()
        .filter(|f| !replaced.contains(&(f.record_type.as_str(), f.id.as_str())))
        .map(|f| Alike {
            id: f.id,
            record_type: f.record_type,
            score: f.score,
            from_batch: false,
        })
        .collect();

    // The batch's records, each scored with the same weights: for each term of the query, in order, BM25's weight
    // over the statistics above, at the document's length and the term's frequency in it. A record that holds no
    // term of the text does not match, as it would not in the index.
    let mut weights = Vec::with_capacity(words.terms.len());
    for term in &words.terms {
        weights
            .push(Bm25Weight::for_terms(&statistics, std::slice::from_ref(term)).map_err(failed)?);
    }
    // The design-id clause's weight: one token, once, in a field every document holds one token of.
    let design_term = Term::from_field_text(reading.fields.graph_id, &reading.design);
    let design_weight = Bm25Weight::for_terms(&statistics, &[design_term]).map_err(failed)?;
    for document in &documents {
        let length = FieldNormReader::fieldnorm_to_id(document.tokens);
        let mut score = 0.0f32;
        let mut matched = false;
        for (token, weight) in words.tokens.iter().zip(&weights) {
            if let Some(&frequency) = document.frequency.get(token) {
                score += weight.score(length, frequency);
                matched = true;
            }
        }
        if matched {
            score += design_weight.score(FieldNormReader::fieldnorm_to_id(1), 1);
            alike.push(Alike {
                id: document.record.id.clone(),
                record_type: document.record.record_type.clone(),
                score,
                from_batch: true,
            });
        }
    }
    // Highest first; among equal scores the committed before the batch's, then by id and type (settled 2026-12-07).
    alike.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then_with(|| a.from_batch.cmp(&b.from_batch))
            .then_with(|| a.id.cmp(&b.id))
            .then_with(|| a.record_type.cmp(&b.record_type))
    });
    alike.truncate(how_many);
    Ok(ReadAlike { alike, rebuilt })
}
