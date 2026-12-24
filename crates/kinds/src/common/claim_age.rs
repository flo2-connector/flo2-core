//! How old a record's claim is, and what overturned it (detailed design 5, choice T6: "an age reads a claim's dates
//! and its INVALIDATES links"). Read when a search hit is shaped; never stored.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/search.rs` (`claim_age_of`). The dates are read by
//! `schema`'s calendar arithmetic, handed on by `graph` (`dates.rs`, decided 2026-12-03); the day it is counted to
//! is the day the call arrived, which the caller hands in (interface 7, rule 7).

use graph::dates::{ClaimAge, claim_age as dated};
use graph::{GraphError, Reader, Record};
use schema::names;

use super::near_match::withdrawn;

/// The age of `record`'s claim as of `today` (`YYYY-MM-DD`), with the first record that INVALIDATES it by id, so
/// the answer does not depend on the order links are read in. One that an accepted decision withdrew overturns nothing
/// (the owner's word of 2026-12-23; reflow2 names it).
pub fn claim_age<R: Reader + ?Sized>(
    reader: &R,
    record: &Record,
    today: &str,
) -> Result<ClaimAge, GraphError> {
    let mut age = dated(&record.properties, today);
    let mut invalidators = Vec::new();
    for link in reader.links_in(&record.id, Some(names::link::INVALIDATES))? {
        let from = link?.from;
        if !withdrawn(reader, &from)? {
            invalidators.push(from);
        }
    }
    invalidators.sort();
    age.superseded_by = invalidators.into_iter().next();
    Ok(age)
}
