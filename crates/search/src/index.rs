// Draws from reflow2 0.105.0 crates/reflow2-core/src/foundation/text.rs: the document shape, the analyzer, reading
// the words as plain terms, the reader that reloads only on its own commits, committing with a payload, and setting
// aside an index that cannot be read (from foundation/store/engine/fulltext.rs, `open_kept_index`).
//! One design's Tantivy index (detailed design 5, `index.rs`): the document shape, reading a query, and committing
//! with the commit number (choices T1, T2, T4).
//!
//! The document is reflow2's, its design-id field included, and every search requires the design's id as reflow2's
//! does. An index holds one design (choice T2), so the clause narrows nothing; it is kept because it is part of every
//! score: Tantivy adds the idf of a term every document holds, ln(1 + 0.5 / (N + 0.5)) for N documents. It was first
//! dropped, on the reading that it changed no score; compared on flo2.io's 82 designs it was the only difference in
//! score, and it was put back on the owner's word of 2026-12-07.
//!
//! | Field | Kind | Holds |
//! |---|---|---|
//! | `uid` | not tokenized, not stored | the record's type and id, joined by a zero byte: the key a document is replaced or removed by |
//! | `graph_id` | not tokenized, stored | the design's id: a clause of every search, as in reflow2 |
//! | `node_type` | not tokenized, stored | the record's type: a search narrowed to one type, and the type a hit names |
//! | `node_id` | not tokenized, stored | the record's id |
//! | `text` | Tantivy's default analyzer, with frequencies and no positions | every full-text value of the record, joined by a line break |
//!
//! Until 2026-12-23 `text` kept each word's positions too, as reflow2's does. Only a search for a phrase reads them, and
//! none is made here; no score reads them. They were a third of the processor time of keeping the index in step, since
//! each merge writes them all again. An index made with them is opened as it is and goes on keeping them until it is built
//! again: its scores are the same to the last bit, where building it again would drop the deleted documents its scores
//! still count.
//!
//! reflow2 joined its design's id and the record's id in `uid`; two records of different types may share an id here
//! (interface 3, "one record, type not known"), so the type takes the design's place. `uid` is never scored.

use std::fmt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tantivy::collector::TopDocs;
use tantivy::directory::{Directory as _, INDEX_WRITER_LOCK, MmapDirectory};
use tantivy::query::{BooleanQuery, Occur, Query, TermQuery};
use tantivy::schema::{
    Field, IndexRecordOption, STORED, STRING, Schema, TEXT, TextFieldIndexing, TextOptions,
    Value as _,
};
use tantivy::tokenizer::TokenStream as _;
use tantivy::{
    Index, IndexReader, IndexWriter, ReloadPolicy, Searcher, TantivyDocument, TantivyError, Term,
};

use crate::{IndexPlace, SearchError};

/// The version of how a document is made from a record: its fields, how the values are joined, the analyzer. An
/// index committed under another number is rebuilt (choice T2). Raise it with any change to the document that a search
/// can tell. 2 (2026-12-07): the design-id field. Leaving out the positions of words did not raise it: an index with
/// them answers the same ([`Text::WithPositions`]).
pub(crate) const FORMAT: u32 = 2;

/// The writer's memory budget: reflow2's 50 MB, to start (choice T4). Set again from the 100-at-once run.
pub(crate) const WRITER_BUDGET: usize = 50_000_000;

/// The writer's indexing threads (choice T4). Tantivy's `Index::writer` would split the budget over three.
pub(crate) const WRITER_THREADS: usize = 1;

/// Joins a record's type and id in `uid`. No id or type holds a zero byte (interface 3, rule 12).
const UID_SEP: char = '\u{0}';

/// What each index commit carries (choice T2): the commit number the index is at, the design's id, the full-text
/// mark it was built under, and the document format. Kept as the commit's payload, which Tantivy writes with the
/// commit and carries over when a merge rewrites the index's record of its segments.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Stamp {
    pub(crate) format: u32,
    pub(crate) design: String,
    pub(crate) fulltext_mark: String,
    pub(crate) commit: u64,
}

/// The fields of the document.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Fields {
    uid: Field,
    pub(crate) graph_id: Field,
    node_type: Field,
    node_id: Field,
    pub(crate) text: Field,
}

/// What the `text` field keeps of each word beside the documents that hold it. The two answer every search the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Text {
    /// How often each document holds it: what BM25 reads, and what a new index is made with.
    Frequencies,
    /// Where in each document it stands too: what an index was made with before 2026-12-23.
    WithPositions,
}

fn document_schema(text: Text) -> (Schema, Fields) {
    let text = match text {
        Text::Frequencies => TextOptions::default().set_indexing_options(
            TextFieldIndexing::default().set_index_option(IndexRecordOption::WithFreqs),
        ),
        Text::WithPositions => TEXT,
    };
    let mut builder = Schema::builder();
    let uid = builder.add_text_field("uid", STRING);
    let graph_id = builder.add_text_field("graph_id", STRING | STORED);
    let node_type = builder.add_text_field("node_type", STRING | STORED);
    let node_id = builder.add_text_field("node_id", STRING | STORED);
    let text = builder.add_text_field("text", text);
    (
        builder.build(),
        Fields {
            uid,
            graph_id,
            node_type,
            node_id,
            text,
        },
    )
}

fn uid(record_type: &str, id: &str) -> String {
    format!("{record_type}{UID_SEP}{id}")
}

pub(crate) fn failed(e: TantivyError) -> SearchError {
    SearchError::Index(e.to_string())
}

/// One design's index: in memory, or in a directory of its own.
pub(crate) struct TextIndex {
    index: Index,
    /// Reloaded only when this index commits, never on its own: reflow2 found that a reader reloading itself after a
    /// background merge changed a search's scores with nothing written (`text.rs`, `finish`).
    reader: IndexReader,
    fields: Fields,
    folder: Option<PathBuf>,
}

impl fmt::Debug for TextIndex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TextIndex")
            .field("folder", &self.folder)
            .finish()
    }
}

impl TextIndex {
    /// Open the index at `place`, making it when there is none. An index that cannot be read is set aside (its
    /// directory removed, as reflow2 does) and made again empty; the second value says why, and the index is then
    /// rebuilt and that reported (detailed design 5, section 5). An index another program is writing is refused,
    /// and never taken from it.
    pub(crate) fn open(place: &IndexPlace) -> Result<(TextIndex, Option<String>), SearchError> {
        let (schema, fields) = document_schema(Text::Frequencies);
        let (index, set_aside, folder) = match place {
            IndexPlace::Memory => (Index::create_in_ram(schema), None, None),
            IndexPlace::Folder(dir) => {
                let (index, set_aside) = open_folder(dir, &schema)?;
                (index, set_aside, Some(dir.clone()))
            }
        };
        if let Some(dir) = &folder {
            // Held by another program's writer? The lock is taken and let go at once: a writer is opened only while
            // lists are taken in (choice T4).
            if let Err(e) = index.directory().acquire_lock(&INDEX_WRITER_LOCK) {
                return Err(SearchError::HeldByAnotherProgram {
                    directory: dir.clone(),
                    why: e.to_string(),
                });
            }
        }
        let reader = index
            .reader_builder()
            .reload_policy(ReloadPolicy::Manual)
            .try_into()
            .map_err(failed)?;
        Ok((
            TextIndex {
                index,
                reader,
                fields,
                folder,
            },
            set_aside,
        ))
    }

    /// What the index's last commit carried, or `None` when it carried nothing this program wrote.
    pub(crate) fn stamp(&self) -> Option<Stamp> {
        let payload = self.index.load_metas().ok()?.payload?;
        serde_json::from_str(&payload).ok()
    }

    /// The index as of its last commit, to search without holding anything a writer waits on, for the design
    /// whose id is `design`.
    pub(crate) fn reading(&self, design: &str) -> Reading {
        Reading {
            index: self.index.clone(),
            fields: self.fields,
            searcher: self.reader.searcher(),
            design: design.to_string(),
        }
    }

    /// A writer, opened now with one indexing thread and reflow2's budget (choice T4), and let go when the
    /// [`Writing`] is committed or dropped. Dropped without a commit, nothing it was given is kept.
    pub(crate) fn writer(&self, design: &str) -> Result<Writing<'_>, SearchError> {
        let writer = self
            .index
            .writer_with_num_threads::<TantivyDocument>(WRITER_THREADS, WRITER_BUDGET)
            .map_err(|e| match (&self.folder, &e) {
                (Some(dir), TantivyError::LockFailure(..)) => SearchError::HeldByAnotherProgram {
                    directory: dir.clone(),
                    why: e.to_string(),
                },
                _ => failed(e),
            })?;
        Ok(Writing {
            index: self,
            writer,
            design: design.to_string(),
        })
    }
}

fn open_folder(dir: &Path, schema: &Schema) -> Result<(Index, Option<String>), SearchError> {
    let open = || -> Result<Index, String> {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let directory = MmapDirectory::open(dir).map_err(|e| e.to_string())?;
        match Index::open_or_create(directory.clone(), schema.clone()) {
            // Made with other fields: as they were with positions, whose fields have the same numbers, or not ours.
            Err(TantivyError::SchemaError(_)) => {
                Index::open_or_create(directory, document_schema(Text::WithPositions).0)
            }
            opened => opened,
        }
        .map_err(|e| e.to_string())
    };
    match open() {
        Ok(index) => Ok((index, None)),
        Err(why) if !dir.exists() => Err(SearchError::Index(format!(
            "the text index at {} could not be made: {why}",
            dir.display()
        ))),
        Err(why) => {
            std::fs::remove_dir_all(dir).map_err(|io| {
                SearchError::Index(format!(
                    "the text index at {} could not be read ({why}), and could not be set aside to build \
                     it again: {io}",
                    dir.display()
                ))
            })?;
            let index = open().map_err(|again| {
                SearchError::Index(format!(
                    "the text index at {} could not be made again after it was set aside: {again}",
                    dir.display()
                ))
            })?;
            Ok((index, Some(why)))
        }
    }
}

/// An open writer, with the index it writes.
pub(crate) struct Writing<'a> {
    index: &'a TextIndex,
    writer: IndexWriter<TantivyDocument>,
    /// The design's id, which each document carries.
    design: String,
}

impl Writing<'_> {
    /// Put the document of a record, replacing the one it had: its full-text values, joined by a line break, as
    /// reflow2 joins them.
    pub(crate) fn put(
        &self,
        record_type: &str,
        id: &str,
        values: &[&str],
    ) -> Result<(), SearchError> {
        let fields = self.index.fields;
        let key = uid(record_type, id);
        let mut doc = TantivyDocument::new();
        doc.add_text(fields.uid, &key);
        doc.add_text(fields.graph_id, &self.design);
        doc.add_text(fields.node_type, record_type);
        doc.add_text(fields.node_id, id);
        doc.add_text(fields.text, values.join("\n"));
        // Delete, then add: the new document's number is after the delete's, so only the old one goes.
        self.writer
            .delete_term(Term::from_field_text(fields.uid, &key));
        self.writer.add_document(doc).map_err(failed)?;
        Ok(())
    }

    /// Remove a record's document, if it has one.
    pub(crate) fn remove(&self, record_type: &str, id: &str) {
        let fields = self.index.fields;
        self.writer
            .delete_term(Term::from_field_text(fields.uid, &uid(record_type, id)));
    }

    /// Remove every document: the first step of a rebuild.
    pub(crate) fn clear(&self) -> Result<(), SearchError> {
        self.writer.delete_all_documents().map_err(failed)?;
        Ok(())
    }

    /// Commit what was given, carrying `stamp`, and reload the reader while the writer is still held, so two
    /// commits cannot reload out of order (reflow2's `commit`). The writer is then let go once the merges its
    /// commit started have finished, so that segments are still merged with no writer held between lists.
    pub(crate) fn commit(mut self, stamp: &Stamp) -> Result<(), SearchError> {
        let payload = serde_json::to_string(stamp)
            .map_err(|e| SearchError::Index(format!("the index's stamp does not write: {e}")))?;
        let mut prepared = self.writer.prepare_commit().map_err(failed)?;
        prepared.set_payload(&payload);
        prepared.commit().map_err(failed)?;
        self.index.reader.reload().map_err(failed)?;
        self.writer.wait_merging_threads().map_err(failed)
    }
}

/// One document a search found: its record's id and type, and its score.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Found {
    pub(crate) id: String,
    pub(crate) record_type: String,
    pub(crate) score: f32,
}

/// The words of a query, as the analyzer of the `text` field reads them: one term per token, in order, a word
/// asked twice being two terms, as reflow2 builds its query.
#[derive(Debug, Clone)]
pub(crate) struct Words {
    pub(crate) terms: Vec<Term>,
    pub(crate) tokens: Vec<String>,
}

/// The index as of one commit: what a search reads.
pub(crate) struct Reading {
    index: Index,
    pub(crate) fields: Fields,
    pub(crate) searcher: Searcher,
    /// The design's id, which every search requires.
    pub(crate) design: String,
}

impl fmt::Debug for Reading {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Reading")
            .field("documents", &self.searcher.num_docs())
            .finish()
    }
}

impl Reading {
    /// How many documents the index holds: what a search runs over.
    pub(crate) fn documents(&self) -> u64 {
        self.searcher.num_docs()
    }

    /// The tokens of `text`, by the analyzer the `text` field uses: Tantivy's default, which splits on what is not
    /// a letter or a digit, drops tokens over 40 bytes and lower-cases.
    pub(crate) fn tokens(&self, text: &str) -> Result<Vec<String>, SearchError> {
        let mut analyzer = self
            .index
            .tokenizer_for_field(self.fields.text)
            .map_err(failed)?;
        let mut stream = analyzer.token_stream(text);
        let mut tokens = Vec::new();
        while stream.advance() {
            tokens.push(stream.token().text.clone());
        }
        Ok(tokens)
    }

    /// Read `words` as reflow2 does: plain words, never Tantivy's query grammar, so a colon or a parenthesis is only
    /// text. `None` when they hold no token: such words match nothing (interface 15, rule 8).
    pub(crate) fn words(&self, words: &str) -> Result<Option<Words>, SearchError> {
        let tokens = self.tokens(words)?;
        if tokens.is_empty() {
            return Ok(None);
        }
        let terms = tokens
            .iter()
            .map(|t| Term::from_field_text(self.fields.text, t))
            .collect();
        Ok(Some(Words { terms, tokens }))
    }

    /// The query for `words`, narrowed to `record_type` when one is given: any term enough to match, ranked by
    /// BM25. The terms are nested as one required clause, as reflow2 nests them, so a narrowing clause can never
    /// match a document on its own (`text.rs`, `search`). The design's id is required too, as in reflow2: it
    /// narrows nothing here, and adds its term's weight to every score, as reflow2's does (settled 2026-12-07).
    pub(crate) fn query(&self, words: &Words, record_type: Option<&str>) -> BooleanQuery {
        let any: Vec<(Occur, Box<dyn Query>)> = words
            .terms
            .iter()
            .map(|term| {
                (
                    Occur::Should,
                    Box::new(TermQuery::new(term.clone(), IndexRecordOption::WithFreqs))
                        as Box<dyn Query>,
                )
            })
            .collect();
        let mut clauses: Vec<(Occur, Box<dyn Query>)> = vec![
            (Occur::Must, Box::new(BooleanQuery::new(any))),
            (
                Occur::Must,
                Box::new(TermQuery::new(
                    Term::from_field_text(self.fields.graph_id, &self.design),
                    IndexRecordOption::Basic,
                )),
            ),
        ];
        if let Some(record_type) = record_type {
            clauses.push((
                Occur::Must,
                Box::new(TermQuery::new(
                    Term::from_field_text(self.fields.node_type, record_type),
                    IndexRecordOption::Basic,
                )),
            ));
        }
        BooleanQuery::new(clauses)
    }

    /// The documents that match `words`, of `record_type` when one is given, highest score first, at most `limit`.
    pub(crate) fn search(
        &self,
        words: &str,
        record_type: Option<&str>,
        limit: usize,
    ) -> Result<Vec<Found>, SearchError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let Some(words) = self.words(words)? else {
            return Ok(Vec::new());
        };
        let query = self.query(&words, record_type);
        self.top(limit, |n| {
            self.searcher
                .search(&query, &TopDocs::with_limit(n).order_by_score())
        })
    }

    /// The `limit` documents `collect` scores highest, highest first, and among equal scores the lower record id
    /// first, then the lower type (settled on the owner's word of 2026-12-07). Tantivy keeps tied documents in the
    /// order they were written, which no reader can see; by id, which tied documents are kept at the cut and their
    /// order are the same on every index of the design. When the document at the cut is tied with one beyond it,
    /// twice as many are collected, until the cut's score is passed or every match is in.
    pub(crate) fn top(
        &self,
        limit: usize,
        collect: impl Fn(usize) -> tantivy::Result<Vec<(f32, tantivy::DocAddress)>>,
    ) -> Result<Vec<Found>, SearchError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let documents = usize::try_from(self.searcher.num_docs()).unwrap_or(usize::MAX);
        let mut asked = limit;
        loop {
            let top = collect(asked).map_err(failed)?;
            let every_match = top.len() < asked || asked >= documents;
            let cut = top.get(limit - 1).map(|(score, _)| *score);
            let past_the_cut = match (cut, top.last()) {
                (Some(cut), Some((last, _))) => *last < cut,
                _ => true,
            };
            if every_match || past_the_cut {
                let mut found = self.found(top)?;
                found.sort_by(|a, b| {
                    b.score
                        .total_cmp(&a.score)
                        .then_with(|| a.id.cmp(&b.id))
                        .then_with(|| a.record_type.cmp(&b.record_type))
                });
                found.truncate(limit);
                return Ok(found);
            }
            asked = asked.saturating_mul(2);
        }
    }

    /// The documents of `top`, each read for its record's id and type.
    pub(crate) fn found(
        &self,
        top: Vec<(f32, tantivy::DocAddress)>,
    ) -> Result<Vec<Found>, SearchError> {
        let mut out = Vec::with_capacity(top.len());
        for (score, address) in top {
            let doc: TantivyDocument = self.searcher.doc(address).map_err(failed)?;
            let read = |field: Field| {
                doc.get_first(field)
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string()
            };
            out.push(Found {
                id: read(self.fields.node_id),
                record_type: read(self.fields.node_type),
                score,
            });
        }
        Ok(out)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    //! reflow2 0.105.0's tests of its index (`text.rs`) that are about the index and not its voucher, carried over
    //! (detailed design 5, section 8). Each writes through a writer and commits, as a list taken in does.
    use std::collections::BTreeSet;

    use super::*;

    /// The id of the design the tests' documents belong to.
    pub(crate) const TEST_DESIGN: &str = "0123456789abcdef";

    pub(crate) fn stamp(commit: u64) -> Stamp {
        Stamp {
            format: FORMAT,
            design: TEST_DESIGN.into(),
            fulltext_mark: "a mark".into(),
            commit,
        }
    }

    fn in_ram() -> TextIndex {
        TextIndex::open(&IndexPlace::Memory).unwrap().0
    }

    fn put_all(index: &TextIndex, docs: &[(&str, &str, &str)]) {
        let w = index.writer(TEST_DESIGN).unwrap();
        for (t, id, text) in docs {
            w.put(t, id, &[text]).unwrap();
        }
        w.commit(&stamp(1)).unwrap();
    }

    fn ids(index: &TextIndex, words: &str, record_type: Option<&str>) -> Vec<String> {
        index
            .reading(TEST_DESIGN)
            .search(words, record_type, 10)
            .unwrap()
            .into_iter()
            .map(|f| f.id)
            .collect()
    }

    #[test]
    fn a_document_put_is_found_by_any_of_its_values_words() {
        let index = in_ram();
        let w = index.writer(TEST_DESIGN).unwrap();
        w.put(
            "Document",
            "n1",
            &["The Quick Brown Fox", "jumps over the lazy dog"],
        )
        .unwrap();
        w.commit(&stamp(1)).unwrap();
        let hits = index.reading(TEST_DESIGN).search("fox", None, 10).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(
            (hits[0].id.as_str(), hits[0].record_type.as_str()),
            ("n1", "Document")
        );
        assert!(hits[0].score > 0.0);
        assert_eq!(
            ids(&index, "lazy", None),
            ["n1"],
            "a word of the second value"
        );
        assert!(ids(&index, "elephant", None).is_empty());
    }

    #[test]
    fn what_is_put_and_not_committed_is_not_found_and_is_not_kept() {
        let index = in_ram();
        let w = index.writer(TEST_DESIGN).unwrap();
        w.put("Document", "n1", &["hello world"]).unwrap();
        assert!(ids(&index, "hello", None).is_empty());
        drop(w);
        put_all(&index, &[]);
        assert!(
            ids(&index, "hello", None).is_empty(),
            "a writer dropped keeps nothing"
        );
        put_all(&index, &[("Document", "n1", "hello world")]);
        assert_eq!(ids(&index, "hello", None), ["n1"]);
    }

    #[test]
    fn a_document_put_again_replaces_the_one_before() {
        let index = in_ram();
        put_all(&index, &[("Document", "n1", "alpha")]);
        put_all(&index, &[("Document", "n1", "beta")]);
        assert!(ids(&index, "alpha", None).is_empty());
        assert_eq!(ids(&index, "beta", None), ["n1"]);
        assert_eq!(index.reading(TEST_DESIGN).documents(), 1);
    }

    #[test]
    fn a_document_removed_is_not_found_and_removing_it_again_is_harmless() {
        let index = in_ram();
        put_all(&index, &[("Document", "n1", "deletable")]);
        let w = index.writer(TEST_DESIGN).unwrap();
        w.remove("Document", "n1");
        w.commit(&stamp(2)).unwrap();
        assert!(ids(&index, "deletable", None).is_empty());
        let w = index.writer(TEST_DESIGN).unwrap();
        w.remove("Document", "n1");
        w.commit(&stamp(3)).unwrap();
    }

    #[test]
    fn two_records_of_different_types_may_share_an_id() {
        let index = in_ram();
        put_all(
            &index,
            &[
                ("Requirement", "x", "shared word"),
                ("Capability", "x", "shared word"),
            ],
        );
        assert_eq!(
            index
                .reading(TEST_DESIGN)
                .search("shared", None, 10)
                .unwrap()
                .len(),
            2
        );
        let w = index.writer(TEST_DESIGN).unwrap();
        w.remove("Requirement", "x");
        w.commit(&stamp(2)).unwrap();
        let left = index
            .reading(TEST_DESIGN)
            .search("shared", None, 10)
            .unwrap();
        assert_eq!(
            (left.len(), left[0].record_type.as_str()),
            (1, "Capability")
        );
    }

    #[test]
    fn a_type_given_narrows_the_hits_to_that_type() {
        let index = in_ram();
        put_all(
            &index,
            &[("Document", "d1", "common"), ("Note", "x1", "common")],
        );
        assert_eq!(ids(&index, "common", None).len(), 2);
        assert_eq!(ids(&index, "common", Some("Document")), ["d1"]);
    }

    #[test]
    fn a_query_of_several_words_ranks_rather_than_excludes() {
        let index = in_ram();
        put_all(
            &index,
            &[
                ("Document", "n1", "the quick brown fox"),
                ("Document", "n2", "only brown here"),
            ],
        );
        let both = index
            .reading(TEST_DESIGN)
            .search("quick brown", None, 10)
            .unwrap();
        assert_eq!(both.len(), 2, "a partial match is a match, ranked lower");
        assert_eq!(both[0].id, "n1");
        assert!(both[0].score > both[1].score);
    }

    #[test]
    fn punctuation_is_read_as_text_and_never_as_query_grammar() {
        let index = in_ram();
        put_all(&index, &[("Document", "n1", "meeting at 3 30 pm")]);
        assert_eq!(ids(&index, "3:30", None), ["n1"]);
        assert!(
            ids(&index, "!!! ??? :::", None).is_empty(),
            "words with no token match nothing, and not every document"
        );
    }

    #[test]
    fn a_field_name_in_the_words_does_not_narrow_the_search() {
        let index = in_ram();
        put_all(
            &index,
            &[("Document", "d1", "common"), ("Note", "x1", "common")],
        );
        assert!(ids(&index, "node_type:Note", None).is_empty());
        assert_eq!(ids(&index, "common", Some("Note")), ["x1"]);
    }

    #[test]
    fn a_word_no_document_holds_does_not_erase_a_match() {
        let index = in_ram();
        put_all(
            &index,
            &[("Requirement", "r1", "a design survives a reflow2 upgrade")],
        );
        assert_eq!(ids(&index, "upgrade zzzznotaword", None), ["r1"]);
        assert_eq!(
            ids(&index, "does an existing design survive an upgrade?", None),
            ["r1"]
        );
    }

    #[test]
    fn more_words_matched_raises_the_score_when_length_and_shared_words_are_held_equal() {
        let index = in_ram();
        put_all(
            &index,
            &[("Doc", "both", "alpha beta"), ("Doc", "one", "alpha only")],
        );
        let hits = index
            .reading(TEST_DESIGN)
            .search("alpha beta", None, 10)
            .unwrap();
        assert_eq!(hits[0].id, "both");
        assert!(hits[0].score > hits[1].score);
    }

    #[test]
    fn a_search_can_never_answer_every_document() {
        let index = in_ram();
        put_all(
            &index,
            &[("Doc", "hit", "alpha"), ("Doc", "miss", "unrelated")],
        );
        assert_eq!(ids(&index, "alpha", Some("Doc")), ["hit"]);
        assert!(ids(&index, "zzzznotaword qqqqnope", Some("Doc")).is_empty());
    }

    #[test]
    fn a_limit_of_zero_answers_nothing() {
        let index = in_ram();
        put_all(&index, &[("Document", "n1", "hello")]);
        assert!(
            index
                .reading(TEST_DESIGN)
                .search("hello", None, 0)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn an_index_in_a_folder_keeps_its_documents_and_its_stamp_when_opened_again() {
        let dir = std::env::temp_dir().join(format!("search-index-reopen-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        {
            let (index, set_aside) = TextIndex::open(&IndexPlace::Folder(dir.clone())).unwrap();
            assert!(set_aside.is_none());
            assert!(index.stamp().is_none(), "a new index carries no stamp");
            let w = index.writer(TEST_DESIGN).unwrap();
            w.put("Document", "n1", &["persistent"]).unwrap();
            w.commit(&stamp(7)).unwrap();
        }
        let (index, _) = TextIndex::open(&IndexPlace::Folder(dir.clone())).unwrap();
        assert_eq!(ids(&index, "persistent", None), ["n1"]);
        assert_eq!(index.stamp(), Some(stamp(7)));
        drop(index);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// An index made before 2026-12-23 keeps the positions of its words, and a new one does not. The older one is opened
    /// as it is, with nothing set aside, and after the same writes, merges among them, both hold the same segments and
    /// answer the same words with the same documents and the same scores, to the last bit.
    #[test]
    fn an_index_that_keeps_positions_is_opened_as_it_is_and_scores_the_same_as_one_without() {
        let folder = |name: &str| {
            let dir =
                std::env::temp_dir().join(format!("search-index-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            dir
        };
        let (older, newer) = (folder("with-positions"), folder("without-positions"));
        Index::create_in_dir(&older, document_schema(Text::WithPositions).0).unwrap();
        let open = |dir: &PathBuf| {
            let (index, set_aside) = TextIndex::open(&IndexPlace::Folder(dir.clone())).unwrap();
            assert_eq!(set_aside, None, "{}", dir.display());
            index
        };
        let keeps_positions = |index: &TextIndex| {
            let schema = index.index.schema();
            let options = schema.get_field_entry(index.fields.text).field_type();
            options.get_index_record_option().unwrap().has_positions()
        };

        let mut n = 5u64;
        let mut below = |most: usize| {
            n = n
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((n >> 33) as usize) % most
        };
        let types = ["Requirement", "Decision", "Capability"];
        let mut text = |most: usize| {
            let words: Vec<String> = (0..1 + below(most))
                .map(|_| {
                    let common = below(60);
                    format!("w{}", below(1 + common))
                })
                .collect();
            words.join(" ")
        };
        let mut indexes = [open(&older), open(&newer)];
        let (mut merges, mut found) = (0, 0);
        for commit in 1..=60u64 {
            // Ten documents, so most writes replace one, and the deleted ones count until they are merged away.
            let record_type = types[(commit % 3) as usize];
            let (id, words) = (format!("r{}", commit * 7 % 10), text(80));
            let before = indexes[1].index.searchable_segment_ids().unwrap().len();
            for index in &indexes {
                let w = index.writer(TEST_DESIGN).unwrap();
                w.put(record_type, &id, &[&words]).unwrap();
                w.remove("Requirement", &format!("r{}", commit % 23));
                w.commit(&stamp(commit)).unwrap();
            }
            if indexes[1].index.searchable_segment_ids().unwrap().len() + 1 < before {
                merges += 1;
            }
            if commit % 20 == 0 {
                drop(indexes);
                indexes = [open(&older), open(&newer)];
            }
            assert!(keeps_positions(&indexes[0]) && !keeps_positions(&indexes[1]));
            assert_eq!(indexes[0].stamp(), Some(stamp(commit)));
            for of in [None, Some("Requirement"), Some("Decision")] {
                for _ in 0..5 {
                    let asked = text(6);
                    let said = |index: &TextIndex| -> Vec<(String, String, u32)> {
                        let hits = index.reading(TEST_DESIGN).search(&asked, of, 10).unwrap();
                        hits.into_iter()
                            .map(|f| (f.record_type, f.id, f.score.to_bits()))
                            .collect()
                    };
                    let hits = said(&indexes[1]);
                    assert_eq!(said(&indexes[0]), hits, "commit {commit}: {asked}, {of:?}");
                    found += hits.len();
                }
            }
        }
        assert!(merges > 0 && found > 500, "{merges} merges, {found} found");
        drop(indexes);
        for dir in [older, newer] {
            std::fs::remove_dir_all(&dir).unwrap();
        }
    }

    #[test]
    fn an_index_that_cannot_be_read_is_set_aside_and_made_again_empty() {
        let dir =
            std::env::temp_dir().join(format!("search-index-unreadable-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        {
            let (index, _) = TextIndex::open(&IndexPlace::Folder(dir.clone())).unwrap();
            put_all(&index, &[("Document", "n1", "kept")]);
        }
        std::fs::write(dir.join("meta.json"), b"not an index's record").unwrap();
        let (index, set_aside) = TextIndex::open(&IndexPlace::Folder(dir.clone())).unwrap();
        assert!(set_aside.is_some(), "it says why it was set aside");
        assert_eq!(index.reading(TEST_DESIGN).documents(), 0);
        assert!(index.stamp().is_none());
        drop(index);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_index_another_writer_holds_is_refused_and_left_alone() {
        let dir = std::env::temp_dir().join(format!("search-index-held-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (first, _) = TextIndex::open(&IndexPlace::Folder(dir.clone())).unwrap();
        put_all(&first, &[("Document", "n1", "theirs")]);
        let held = first.writer(TEST_DESIGN).unwrap();
        let refused = TextIndex::open(&IndexPlace::Folder(dir.clone())).unwrap_err();
        assert!(
            matches!(&refused, SearchError::HeldByAnotherProgram { directory, .. } if *directory == dir),
            "{refused}"
        );
        drop(held);
        assert_eq!(
            ids(&first, "theirs", None),
            ["n1"],
            "nothing was taken from it"
        );
        drop(first);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// reflow2's `a_search_is_unchanged_by_a_background_merge`: the same search on an index nobody wrote answers the
    /// same score, though Tantivy merged its segments in between. Here every commit waits for the merges it started,
    /// so a merge lands with the writer still held, before the reader is next reloaded by a commit.
    fn a_search_is_unchanged_by_a_merge(index: &TextIndex) {
        let score = |index: &TextIndex| {
            index
                .reading(TEST_DESIGN)
                .search("datastream firewall", None, 1)
                .unwrap()[0]
                .score
        };
        let w = index.writer(TEST_DESIGN).unwrap();
        w.put("Document", "target", &["firewall datastream"])
            .unwrap();
        w.commit(&stamp(1)).unwrap();
        let on_record = || -> BTreeSet<String> {
            index
                .index
                .searchable_segment_ids()
                .unwrap()
                .iter()
                .map(|s| s.uuid_string())
                .collect()
        };
        // Bounded by commits, as reflow2's test is (20 rounds of 12), never by the clock: a merge lands after a set
        // number of segments whatever the machine's speed, so a slow disk takes longer and does not fail it.
        let mut n = 0;
        while n < 240 {
            n += 1;
            let w = index.writer(TEST_DESIGN).unwrap();
            w.put(
                "Document",
                &format!("filler-{n}"),
                &["firewall other words"],
            )
            .unwrap();
            w.put("Document", "hot", &[&format!("firewall hot {n}")])
                .unwrap();
            w.commit(&stamp(n + 1)).unwrap();
            let first = score(index);
            let read: BTreeSet<String> = index
                .reader
                .searcher()
                .segment_readers()
                .iter()
                .map(|r| r.segment_id().uuid_string())
                .collect();
            if on_record() == read {
                continue;
            }
            assert_eq!(
                score(index),
                first,
                "the same search on an index nobody wrote scores the same, a merge between the two notwithstanding"
            );
            return;
        }
        panic!("no merge landed after a search in {n} commits, so this proved nothing");
    }

    #[test]
    fn a_search_in_memory_is_unchanged_by_a_merge() {
        a_search_is_unchanged_by_a_merge(&in_ram());
    }

    #[test]
    fn a_search_in_a_folder_is_unchanged_by_a_merge() {
        let dir = std::env::temp_dir().join(format!("search-index-merge-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (index, _) = TextIndex::open(&IndexPlace::Folder(dir.clone())).unwrap();
        a_search_is_unchanged_by_a_merge(&index);
        drop(index);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
