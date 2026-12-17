//! What the units' tests share: a design with its text index attached, as `tools` attaches it before the first
//! commit, holding one contributor; a batch on it; and a refusal's words.

use std::time::Duration;

use graph::{Batch, Design, Expect, Properties, Value, WriterFacts};
use search::Search;

use crate::Refused;

/// A design in memory with its views and text index attached, and the contributor `who:owner`.
pub(crate) fn design() -> (Design, Search) {
    let d = Design::in_memory(schema::the_schema(), "0123456789abcdef", "test").unwrap();
    let views = views::Views::register(&d, crate::common::definitions::view_definitions()).unwrap();
    let s = Search::attach(
        &d,
        crate::common::definitions::search_definitions(),
        &search::IndexPlace::Memory,
        views,
    )
    .unwrap();
    let mut b = batch(&d);
    b.put_record(
        "Contributor",
        "who:owner",
        Properties::from_iter([("name".to_string(), Value::String("The Owner".into()))]),
        Expect::New,
    )
    .unwrap();
    b.commit().unwrap();
    (d, s)
}

/// A batch on `d`, written by nobody in particular.
pub(crate) fn batch(d: &Design) -> Batch {
    d.batch(Duration::from_secs(1), WriterFacts::nobody("test"))
        .unwrap()
}

/// When a record last answered, as `graph` keeps it beside the record (interface 3, rule 9), read through `b`.
pub(crate) fn answered(b: &Batch, record_type: &str, id: &str) -> Option<String> {
    use graph::Reader as _;
    b.stamps(record_type, id)
        .unwrap()
        .expect("the record is there")
        .answered
}

/// The words of a refusal; anything else fails the test.
pub(crate) fn refusal(r: Result<impl std::fmt::Debug, Refused>) -> String {
    match r {
        Err(Refused::Refusal(words)) => words,
        other => panic!("not refused: {other:?}"),
    }
}

/// A record of `record_type` with the given text properties, written and committed.
pub(crate) fn put(d: &Design, record_type: &str, id: &str, properties: &[(&str, &str)]) {
    let mut b = batch(d);
    b.put_record(
        record_type,
        id,
        properties
            .iter()
            .map(|(k, v)| (k.to_string(), Value::String(v.to_string())))
            .collect(),
        Expect::New,
    )
    .unwrap();
    b.commit().unwrap();
}
