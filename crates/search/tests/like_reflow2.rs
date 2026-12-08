//! Scores and order compared with reflow2 0.105.0's, on hand-made records (detailed design 5, section 8, done here
//! on fixtures; the comparison on real designs is a later step). reflow2's index is rebuilt in this test as its
//! `foundation/text.rs` builds it: the same five fields, the design's id in each document, and its query with the
//! design-scope clause. The same records are written to a design here, and the same words asked of both.
//!
//! What it shows: the same hits with the same scores, and the same order but among hits of equal score, which are
//! put in order of id here (settled on the owner's word of 2026-12-07). Each score here was once reflow2's less one
//! amount, the weight of reflow2's design-scope clause (the idf of a term every document holds, ln(1 + 0.5 / (N +
//! 0.5)) for N documents); the clause was put back on the same day.

mod common;

use common::{Backend, Fixture, batch, req};
use graph::Expect;
use tantivy::collector::TopDocs;
use tantivy::query::{BooleanQuery, Occur, Query, TermQuery};
use tantivy::schema::{IndexRecordOption, STORED, STRING, Schema, TEXT, Value as _};
use tantivy::tokenizer::TokenStream as _;
use tantivy::{Index, TantivyDocument, Term};

const RECORDS: [(&str, &str, &str, &str); 8] = [
    (
        "Requirement",
        "req:tank",
        "Water tank",
        "The water tank holds two days of water for the house.",
    ),
    (
        "Requirement",
        "req:pump",
        "Water pump",
        "The pump moves water from the tank to the taps.",
    ),
    (
        "Requirement",
        "req:filter",
        "Filter",
        "The filter cleans the water before it reaches the tank.",
    ),
    (
        "Requirement",
        "req:roof",
        "Roof",
        "The roof sheds rain into the gutters.",
    ),
    (
        "Requirement",
        "req:gutter",
        "Gutter",
        "The gutter carries rain water to the tank.",
    ),
    (
        "Requirement",
        "req:solar",
        "Solar",
        "The solar panel runs the pump in daylight.",
    ),
    (
        "Decision",
        "dec:tank-size",
        "Tank size",
        "A tank of two thousand litres is used.",
    ),
    (
        "Decision",
        "dec:pump-kind",
        "Pump kind",
        "A small pump that needs no mains power is used.",
    ),
];

const ASKED: [(&str, Option<&str>); 6] = [
    ("water tank", None),
    ("rain water for the tank", None),
    ("pump", None),
    ("pump", Some("Decision")),
    ("solar panel daylight", None),
    ("tank", Some("Requirement")),
];

/// reflow2 0.105.0's index, as `text.rs` makes it, holding one design.
struct Theirs {
    index: Index,
    graph_id: tantivy::schema::Field,
    node_type: tantivy::schema::Field,
    node_id: tantivy::schema::Field,
    text: tantivy::schema::Field,
}

impl Theirs {
    fn new(design: &str) -> Theirs {
        let mut builder = Schema::builder();
        let uid = builder.add_text_field("uid", STRING);
        let graph_id = builder.add_text_field("graph_id", STRING | STORED);
        let node_type = builder.add_text_field("node_type", STRING | STORED);
        let node_id = builder.add_text_field("node_id", STRING | STORED);
        let text = builder.add_text_field("text", TEXT);
        let index = Index::create_in_ram(builder.build());
        let mut writer = index
            .writer_with_num_threads::<TantivyDocument>(1, 50_000_000)
            .unwrap();
        for (record_type, id, name, statement) in RECORDS {
            let mut doc = TantivyDocument::new();
            doc.add_text(uid, format!("{design}\u{0}{id}"));
            doc.add_text(graph_id, design);
            doc.add_text(node_type, record_type);
            doc.add_text(node_id, id);
            doc.add_text(text, [name, statement].join("\n"));
            writer.add_document(doc).unwrap();
        }
        writer.commit().unwrap();
        Theirs {
            index,
            graph_id,
            node_type,
            node_id,
            text,
        }
    }

    /// reflow2's `TextIndex::search`.
    fn search(&self, design: &str, words: &str, node_type: Option<&str>) -> Vec<(String, f32)> {
        let searcher = self.index.reader().unwrap().searcher();
        let mut analyzer = self.index.tokenizer_for_field(self.text).unwrap();
        let mut term_clauses: Vec<(Occur, Box<dyn Query>)> = Vec::new();
        let mut stream = analyzer.token_stream(words);
        while stream.advance() {
            let term = Term::from_field_text(self.text, &stream.token().text);
            term_clauses.push((
                Occur::Should,
                Box::new(TermQuery::new(term, IndexRecordOption::WithFreqs)),
            ));
        }
        let mut clauses: Vec<(Occur, Box<dyn Query>)> =
            vec![(Occur::Must, Box::new(BooleanQuery::new(term_clauses)))];
        clauses.push((
            Occur::Must,
            Box::new(TermQuery::new(
                Term::from_field_text(self.graph_id, design),
                IndexRecordOption::Basic,
            )),
        ));
        if let Some(nt) = node_type {
            clauses.push((
                Occur::Must,
                Box::new(TermQuery::new(
                    Term::from_field_text(self.node_type, nt),
                    IndexRecordOption::Basic,
                )),
            ));
        }
        let hits = searcher
            .search(
                &BooleanQuery::new(clauses),
                &TopDocs::with_limit(20).order_by_score(),
            )
            .unwrap();
        hits.into_iter()
            .map(|(score, address)| {
                let doc: TantivyDocument = searcher.doc(address).unwrap();
                let id = doc
                    .get_first(self.node_id)
                    .and_then(|v| v.as_str())
                    .unwrap()
                    .to_string();
                (id, score)
            })
            .collect()
    }
}

/// Hits of equal score put in order of id. Tantivy answers equal scores in the order of the documents in the
/// index, which is the order they were written in: reflow2's rebuild wrote them in its own order, a rebuild here
/// writes them type by type (measured: "Water pump" and "Pump kind" score the same for "pump", their lengths
/// falling in one of Tantivy's length buckets, and came back in opposite orders).
fn ties_by_id(mut hits: Vec<(String, f32)>) -> Vec<(String, f32)> {
    assert!(
        hits.windows(2).all(|w| w[0].1 >= w[1].1),
        "in order of score"
    );
    hits.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    hits
}

#[test]
fn the_same_words_find_the_same_records_with_the_same_scores_as_reflow2_and_ties_in_order_of_id() {
    let theirs = Theirs::new(common::DESIGN_ID);

    let fixture = Fixture::new(Backend::Memory, "like-reflow2");
    let ours = fixture.make();
    let mut b = batch(&ours.design);
    for (record_type, id, name, statement) in RECORDS {
        let properties = match record_type {
            "Decision" => common::props(&[
                ("name", name),
                ("decision", statement),
                ("status", "proposed"),
            ]),
            _ => req(name, statement),
        };
        b.put_record(record_type, id, properties, Expect::New)
            .unwrap();
    }
    b.commit().unwrap();

    for (words, record_type) in ASKED {
        let expected = theirs.search(common::DESIGN_ID, words, record_type);
        let found = ours
            .search
            .search(&ours.design.view(), words, record_type, 20, None)
            .unwrap();
        let got: Vec<(String, f32)> = found.hits.iter().map(|h| (h.id.clone(), h.score)).collect();
        assert_eq!(
            got,
            ties_by_id(got.clone()),
            "{words:?}: hits of equal score already in order of id"
        );
        let expected = ties_by_id(expected);
        assert!(!expected.is_empty(), "{words:?} finds something");
        assert_eq!(
            got.iter().map(|(id, _)| id).collect::<Vec<_>>(),
            expected.iter().map(|(id, _)| id).collect::<Vec<_>>(),
            "{words:?} {record_type:?}"
        );
        for ((id, ours), (_, theirs)) in got.iter().zip(&expected) {
            assert!(
                (theirs - ours).abs() < 1e-6,
                "{words:?} {id}: reflow2 {theirs}, here {ours}"
            );
        }
    }
}
