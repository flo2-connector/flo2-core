//! What the units' tests share: a design holding one contributor and the check a constructor asks its text index, a batch
//! on it, and a refusal's words. Nothing real stands below them: the design and its batch are the stand-ins `graph`
//! ships, the index is the one `search` ships, and what a unit asks of the kept results is answered by the stand-in of
//! `views` (`crates/host/tests/tested_alone.rs` reads that from these files; since 2026-12-23). `tests/the_real_design.rs`
//! holds the units to the same answers on the real ones.

use std::time::Duration;

use graph::stand_in::{StandInBatch, StandInDesign, StandInReader};
use graph::{Expect, Properties, Value, WriterFacts};
use search::stand_in::StandInSearch;

use crate::Refused;

/// A design in memory holding nothing, whose writes are checked by the program's schema.
pub(crate) fn empty() -> StandInDesign {
    let nothing = StandInReader::new().with_settings(graph::settings(schema::the_schema()));
    StandInDesign::new("0123456789abcdef", nothing)
}

/// A design in memory holding the contributor `who:owner`, and the check of its text a constructor asks for.
pub(crate) fn design() -> (StandInDesign, StandInSearch) {
    let d = empty();
    put(&d, "Contributor", "who:owner", &[("name", "The Owner")]);
    let types: Vec<String> = schema::the_schema()
        .record_types()
        .map(str::to_string)
        .collect();
    (d, StandInSearch::over(&types))
}

/// A batch on `d`, written by nobody in particular.
pub(crate) fn batch(d: &StandInDesign) -> StandInBatch {
    d.batch(Duration::from_secs(1), WriterFacts::nobody("test"))
        .unwrap()
}

/// When a record last answered, as `graph` keeps it beside the record (interface 3, rule 9), read through `b`.
pub(crate) fn answered(b: &StandInBatch, record_type: &str, id: &str) -> Option<String> {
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
pub(crate) fn put(d: &StandInDesign, record_type: &str, id: &str, properties: &[(&str, &str)]) {
    use graph::Writer as _;
    let mut b = batch(d);
    b.put_record(
        record_type,
        id,
        properties
            .iter()
            .map(|(k, v)| (k.to_string(), Value::String(v.to_string())))
            .collect::<Properties>(),
        Expect::New,
    )
    .unwrap();
    b.commit().unwrap();
}

/// The accepted decision `by` withdraws the record `id`, written and committed.
pub(crate) fn withdraw(d: &StandInDesign, by: &str, record_type: &str, id: &str) {
    use graph::Writer as _;
    let decision = schema::names::record::DECISION;
    put(
        d,
        decision,
        by,
        &[("name", by), ("decision", by), ("status", "accepted")],
    );
    let mut b = batch(d);
    b.put_link(
        schema::names::link::OBSOLETES,
        decision,
        by,
        record_type,
        id,
        Properties::new(),
    )
    .unwrap();
    b.commit().unwrap();
}
