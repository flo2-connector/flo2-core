//! The findings of a defect that say their cause was not looked for (detailed design 6, "Whether the cause of a defect was
//! looked for"; interface 10, section 11): what `loop_status` owes until somebody walks the steps. flo2-core's own, on the
//! owner's word of 2026-12-28.

use graph::Reader;
use kinds::root_cause::RootCause;
use schema::names;
use serde::Serialize;
use views::Kept;

use crate::gaps::common::text;
use crate::gaps::stands::Stands;
use crate::{ChecksError, Until};

/// One finding that is owed a cause.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Owed {
    pub finding_id: String,
    /// Its name; none when it holds none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// What it is about.
    pub subject_id: String,
}

/// Every such finding of the design, in order of id: none that has ended (a `valid_to`), and none that an accepted decision
/// withdrew, itself or by its subject. One a change has answered is among them: the repair does not say why it broke.
/// Stopped when `until` is past, since a part of the answer would read as the whole.
pub fn causes_not_looked_for(
    view: &dyn Reader,
    kept: &dyn Kept,
    until: Until,
) -> Result<Vec<Owed>, ChecksError> {
    let stands = Stands::of(view, Some(kept));
    let mut owed = Vec::new();
    for fact in view.records_of_type(names::record::TEMPORAL_FACT)? {
        if until.is_past() {
            return Err(ChecksError::Stopped);
        }
        let fact = fact?;
        if RootCause::of(&fact.properties).is_none_or(|answer| answer.looked_for) {
            continue;
        }
        let said = |field: &str| text(&fact.properties, field).filter(|s| !s.trim().is_empty());
        let subject = said("subject_id").unwrap_or_default();
        if said("valid_to").is_some()
            || stands.is_withdrawn(&fact.id)?
            || stands.not_wanted(subject)?.is_some()
        {
            continue;
        }
        owed.push(Owed {
            finding_id: fact.id.clone(),
            name: said("name").map(String::from),
            subject_id: subject.to_string(),
        });
    }
    owed.sort_by(|a, b| a.finding_id.cmp(&b.finding_id));
    Ok(owed)
}
