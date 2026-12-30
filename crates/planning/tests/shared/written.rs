//! What the tests of the two writes share: a design in memory with its batch, a record put in it, an accepted decision
//! that withdraws one, and a refusal's words. The writes run over the real modules below, as the program runs them.
#![allow(dead_code)]

use std::time::Duration;

use graph::stand_in::{StandInBatch, StandInDesign, StandInReader};
use graph::{Expect, Properties, Value, Writer, WriterFacts};
use kinds::Refused;
use planning::AsItRuns;
use planning::close::{CloseIncrement, Closed, Unfinished};
use planning::plan::{Planned, Step};
use schema::names::{link, record};

pub fn plan(
    batch: &mut dyn Writer,
    args: kinds::epoch::AddEpoch,
    nulled: &[String],
    steps: Vec<Step>,
) -> Result<Planned, Refused> {
    planning::plan::plan::<AsItRuns>(batch, args, nulled, steps)
}

pub fn close(
    batch: &mut dyn Writer,
    args: CloseIncrement,
    unfinished: &Unfinished,
) -> Result<Closed, Refused> {
    planning::close::close::<AsItRuns>(batch, args, unfinished)
}

/// A design in memory holding nothing, whose writes are checked by the program's schema.
pub fn empty() -> StandInDesign {
    let nothing = StandInReader::new().with_settings(graph::settings(schema::the_schema()));
    StandInDesign::new("0123456789abcdef", nothing)
}

/// A batch on `d`, written by nobody in particular.
pub fn batch(d: &StandInDesign) -> StandInBatch {
    d.batch(Duration::from_secs(1), WriterFacts::nobody("test"))
        .unwrap()
}

/// The words of a refusal; anything else fails the test.
pub fn refusal(r: Result<impl std::fmt::Debug, Refused>) -> String {
    match r {
        Err(Refused::Refusal(words)) => words,
        other => panic!("not refused: {other:?}"),
    }
}

/// A record of `record_type` with the given text properties, written and committed.
pub fn put(d: &StandInDesign, record_type: &str, id: &str, properties: &[(&str, &str)]) {
    let mut b = batch(d);
    let properties: Properties = properties
        .iter()
        .map(|(k, v)| (k.to_string(), Value::String(v.to_string())))
        .collect();
    b.put_record(record_type, id, properties, Expect::New)
        .unwrap();
    b.commit().unwrap();
}

/// The accepted decision `by` withdraws the record `id`, written and committed.
pub fn withdraw(d: &StandInDesign, by: &str, record_type: &str, id: &str) {
    let said = [("name", by), ("decision", by), ("status", "accepted")];
    put(d, record::DECISION, by, &said);
    let mut b = batch(d);
    b.put_link(
        link::OBSOLETES,
        record::DECISION,
        by,
        record_type,
        id,
        Properties::new(),
    )
    .unwrap();
    b.commit().unwrap();
}
