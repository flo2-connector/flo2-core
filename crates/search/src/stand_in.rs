//! A stand-in for the text index's one ask a kind makes before it writes, for tests: it answers [`ReadsAlike`] with no
//! index, nothing attached and nothing kept, reading the design through the reader it is handed. It is built only with
//! the `stand-in` feature, which a module turns on for its tests.
//!
//! What it does as [`Search`](crate::Search) does, held to it by `tests/the_real_design.rs`:
//!
//! - the records of the types it was told that hold any word of the text, scored by BM25 over the committed records and
//!   the batch's together, the weight the index gives, highest first, and at most as many as asked for;
//! - a record of the batch in the place of the committed one of its type and id, and named as the batch's;
//! - a text with no word matches nothing.
//!
//! What it does not do:
//!
//! - **It knows only the record types it was told** ([`StandInSearch::over`]): which properties of each are its text,
//!   the reader says.
//! - **A record the batch deleted is not found**, since the reader it is handed no longer holds it, where an index
//!   still names it until the commit. A test that wants a record named that is not there adds it
//!   ([`StandInSearch::with_alike`]).
//! - **It weighs a committed record the batch wrote again by its new words**, the only ones the reader still holds, where
//!   an index weighs it by the words it had until the commit.
//! - **It rounds no length.** The index keeps the length of a text of more than 40 words rounded, so the scores there
//!   differ a little.

use graph::{Reader, Value};

use crate::{Alike, BatchRecord, ReadAlike, ReadsAlike, Rebuilt, SearchError};

/// Answers which records read like a text, over whatever reader it is asked with. The module's own documentation says
/// what it does as the text index does.
#[derive(Debug, Clone, Default)]
pub struct StandInSearch {
    record_types: Vec<String>,
    named: Vec<Alike>,
    rebuilt: Vec<Rebuilt>,
    failing: Option<String>,
}

/// BM25's two constants, as the index has them.
const K1: f32 = 1.2;
const B: f32 = 0.75;

/// The words of a text as the index's analyzer reads them: split on what is no letter or digit, none of 40 bytes or
/// more, in lower case.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty() && word.len() < 40)
        .map(str::to_lowercase)
        .collect()
}

impl StandInSearch {
    /// An index over the records of these types.
    pub fn over(record_types: &[String]) -> Self {
        StandInSearch {
            record_types: record_types.to_vec(),
            ..StandInSearch::default()
        }
    }

    /// This index naming one more record at each ask, with this score, whether or not the design holds it.
    pub fn with_alike(mut self, record_type: &str, id: &str, score: f32) -> Self {
        self.named.push(Alike {
            id: id.to_string(),
            record_type: record_type.to_string(),
            score,
            from_batch: false,
        });
        self
    }

    /// This index reporting that it was built again, beside each answer.
    pub fn with_rebuilt(mut self, rebuilt: Rebuilt) -> Self {
        self.rebuilt.push(rebuilt);
        self
    }

    /// This index failing at each ask: it answers `SearchError::Index(message)`.
    pub fn failing(mut self, message: &str) -> Self {
        self.failing = Some(message.to_string());
        self
    }
}

impl ReadsAlike for StandInSearch {
    fn read_alike(
        &self,
        reader: &dyn Reader,
        text: &str,
        how_many: usize,
        batch: &[BatchRecord],
    ) -> Result<ReadAlike, SearchError> {
        if let Some(message) = &self.failing {
            return Err(SearchError::Index(message.clone()));
        }
        // Each document: its id and type, whether it is the batch's, and its words.
        let mut documents: Vec<(String, String, bool, Vec<String>)> = Vec::new();
        for record_type in &self.record_types {
            let names = reader.fulltext_properties(record_type)?;
            if names.is_empty() {
                continue;
            }
            for record in reader.records_of_type(record_type)? {
                let record = record?;
                let values = names.iter().filter_map(|n| record.properties.get(n));
                let values: Vec<&str> = values.filter_map(Value::as_str).collect();
                let held = words(&values.join("\n"));
                documents.push((record.id, record.record_type, false, held));
            }
        }
        // A committed record the batch holds again is counted in the weights with the batch's, and not named.
        let is_of_the_batch = |id: &str, record_type: &str| {
            let mut of_the_batch = batch.iter();
            of_the_batch.any(|r| r.id == id && r.record_type == record_type)
        };
        for record in batch {
            let held = words(&record.values.join("\n"));
            documents.push((record.id.clone(), record.record_type.clone(), true, held));
        }
        let count = documents.len() as f32;
        let average = documents.iter().map(|d| d.3.len()).sum::<usize>() as f32 / count;
        let weight = |holding: usize| {
            let holding = holding as f32;
            (1.0 + (count - holding + 0.5) / (holding + 0.5)).ln() * (1.0 + K1)
        };
        let asked: Vec<(String, f32)> = words(text)
            .into_iter()
            .map(|word| {
                let holding = documents.iter().filter(|d| d.3.contains(&word)).count();
                (word, weight(holding))
            })
            .collect();
        let mut alike = self.named.clone();
        for (id, record_type, from_batch, held) in &documents {
            if !from_batch && is_of_the_batch(id, record_type) {
                continue;
            }
            let length = K1 * (1.0 - B + B * held.len() as f32 / average);
            let times = |word: &String| held.iter().filter(|w| *w == word).count() as f32;
            let of_words: f32 = asked
                .iter()
                .map(|(word, weight)| weight * times(word) / (times(word) + length))
                .sum();
            if of_words > 0.0 {
                // The design's own id, which every document of the index holds once and every search asks for.
                let of_the_design = weight(documents.len()) / (1.0 + K1);
                alike.push(Alike {
                    id: id.clone(),
                    record_type: record_type.clone(),
                    score: of_words + of_the_design,
                    from_batch: *from_batch,
                });
            }
        }
        alike.sort_by(|a, b| {
            let by_score = b.score.total_cmp(&a.score);
            by_score
                .then_with(|| a.from_batch.cmp(&b.from_batch))
                .then_with(|| a.id.cmp(&b.id))
                .then_with(|| a.record_type.cmp(&b.record_type))
        });
        alike.truncate(how_many);
        Ok(ReadAlike {
            alike,
            rebuilt: self.rebuilt.clone(),
        })
    }
}
