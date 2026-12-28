//! The question asked of a function marked `planned` that shows nothing of its own while a part it is allocated to is built
//! and checked: is it built? (The owner's word of 2026-12-28; interface 10, sections 8 and 11; detailed design 7, "A
//! function marked planned".) What the part shows is counted for no such function
//! ([`Stands::says_planned_and_shows_nothing`](super::stands::Stands::says_planned_and_shows_nothing)). The check
//! `understated_statuses` asks the same of one that has a file or a passing check of its own.
//!
//! The answer "it is" is the function's status, moved on. The answer "it is not" is an accepted acknowledgement under the
//! id [`still_planned_id`] makes.

use std::collections::BTreeSet;

use graph::Reader;
use schema::names;

use super::common::{is_parked, text};
use super::stands::Stands;
use crate::check::ChecksError;
use crate::run::acknowledgement;

/// The id under which "it is still planned" is recorded for a function whose parts, these, are built or checked. It is
/// made of the ids, so another part that comes to be built or checked makes another id, and the question is open again.
pub(crate) fn still_planned_id(function: &str, parts: &BTreeSet<String>) -> String {
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
    format!(
        "gap:{:016x}",
        graph::fnv1a(&format!("still_planned|{function}|{}", parts.join(",")))
    )
}

/// The parts that would make the function read built and checked, were what they show counted for it: none where nothing
/// would, or where it counts by what it shows itself. One that is delivered by the design change itself needs a check
/// and no file.
pub(crate) fn parts_not_counted(
    stands: Stands<'_>,
    function: &str,
) -> Result<BTreeSet<String>, ChecksError> {
    if !stands.says_planned_and_shows_nothing(function)? {
        return Ok(BTreeSet::new());
    }
    let (built, checked) = stands.built_and_checked_parts(function)?;
    let by_the_change = || -> Result<bool, ChecksError> {
        let held = stands.view().record(names::record::CAPABILITY, function)?;
        Ok(held.is_some_and(|f| text(&f.properties, "delivery") == Some("model")))
    };
    if checked.is_empty() || (built.is_empty() && !by_the_change()?) {
        return Ok(BTreeSet::new());
    }
    Ok(&built | &checked)
}

/// Whether it is to be asked if the function is built: the parts that are and the id its answer "it is not" is recorded
/// under. None once that is answered, and none for a function an accepted decision has withdrawn or parked.
pub(crate) fn whether_built(
    stands: Stands<'_>,
    function: &str,
) -> Result<Option<(BTreeSet<String>, String)>, ChecksError> {
    let view: &dyn Reader = stands.view();
    let parts = parts_not_counted(stands, function)?;
    if parts.is_empty() || stands.is_withdrawn(function)? || is_parked(view, function)? {
        return Ok(None);
    }
    let id = still_planned_id(function, &parts);
    Ok(acknowledgement(view, &id)?.is_none().then_some((parts, id)))
}
