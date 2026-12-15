//! A record, or a link, whose property declared as naming a record names one the design does not hold. Reported
//! whatever else the record is linked to, and never quieted by parking: a design cannot decide that a record is about
//! a record it does not have.
//!
//! Drawn from reflow2 0.105.0's `heal.rs` (`all_defects`, its dangling-reference rules for records and for links),
//! with its words. The properties that name a record are read by the reader every write reads them by
//! (`schema::hints::declared_refs`), so this check and the write's refusal cannot disagree about what a reference is.

use graph::{Reader as _, Record};
use schema::hints::declared_refs;

use super::{Category, Defect, DefectCheck, Severity};
use crate::check::{ChecksError, Reading};

/// The dangling-reference check.
#[derive(Debug)]
pub(crate) struct DanglingReference;

const RECORD_REPAIR: &str = "No mechanical repair, and guessing would manufacture the exact kind of                          false record this rule exists to find. Three outcomes are all possible                          and only a person can tell them apart: the id is a TYPO for a node that                          exists (repoint it), the target was RETIRED and the record is now about                          nothing (repoint or retire the record), or the id was WRONG WHEN                          WRITTEN and never named anything (repoint it, and the right target is                          not recoverable from the id). A close-spelling match is not evidence —                          on reflow2's own graph the four capability references repaired                          2026-08-29 were settled by reading each record and asking which node                          OWNED what it was about, and one of the four was decided by a VERIFIES                          edge rather than by any resemblance in the words.";

const LINK_REPAIR: &str = "No mechanical repair: the claim was retired, renamed or never \
                             recorded, and only a person can say which. Re-draw the edge naming \
                             the claim that argues for it now, or record that claim again.";

impl DefectCheck for DanglingReference {
    fn name(&self) -> &'static str {
        "dangling_reference"
    }

    fn category(&self) -> Category {
        Category::DanglingReference
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Vec<Defect>, ChecksError> {
        let view = reading.view;
        let index = reading.shared.index(view)?;
        let schema = schema::the_schema();
        let mut found = Vec::new();
        for node_type in schema.record_types() {
            for record in view.records_of_type(node_type)? {
                let record = record?;
                if index.get(&record.id).map(String::as_str) != Some(node_type) {
                    continue;
                }
                let node_id = &record.id;
                for (prop, target) in naming_nothing(&record, |id| index.contains_key(id)) {
                    found.push(Defect::new(
                        Category::DanglingReference,
                        Severity::Warning,
                        format!("{node_type} '{node_id}' has `{prop}: {target}`, and '{target}' names                          no node in this design — so this record is about something the design                          does not have. Reported whatever else the node is linked to: a broken                          pointer on a well-connected node is read down MORE paths than one on                          an isolated node, not fewer."),
                        None,
                        Some(RECORD_REPAIR.to_string()),
                        vec![node_id.clone()],
                    ));
                }
            }
        }
        for t in schema.link_types_naming_records() {
            let Some(def) = schema.link_type(t) else {
                continue;
            };
            for link in view.links_of_type(t)? {
                let link = link?;
                if !index.contains_key(&link.from) {
                    continue;
                }
                for (prop, target) in declared_refs(&def.properties, &link.properties) {
                    if index.contains_key(&target) {
                        continue;
                    }
                    found.push(Defect::new(
                        Category::DanglingReference,
                        Severity::Warning,
                        format!(
                            "The {t} edge '{}' -> '{}' has `{prop}: {target}`, and '{target}' \
                             names no node in this design — so the edge names an argument the \
                             design does not have.",
                            link.from, link.to
                        ),
                        None,
                        Some(LINK_REPAIR.to_string()),
                        vec![link.from.clone(), link.to.clone()],
                    ));
                }
            }
        }
        Ok(found)
    }
}

/// The properties of `record` declared as naming a record that name none `holds` knows, sorted by property.
pub(super) fn naming_nothing(
    record: &Record,
    holds: impl Fn(&str) -> bool,
) -> Vec<(String, String)> {
    let Some(def) = schema::the_schema().record_type(&record.record_type) else {
        return Vec::new();
    };
    declared_refs(&def.properties, &record.properties)
        .into_iter()
        .filter(|(_, target)| !holds(target))
        .collect()
}
