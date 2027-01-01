//! The records a record's own text names by exact id, where no link joins the two (interface 10, section 11, "What a
//! record's text names"; detailed design 7), for the reply of a write, a read of one record, and `loop_status`.
//!
//! It is worked out from the text each time and stored nowhere, on the owner's word of 2026-12-31: it holds for records
//! already written, and stays right when the text changes. It says only that the one names the other. Which relation that
//! is, if any, nobody has said, so no other report reads it.
//!
//! An id is a run of letters, digits and the signs in [`IN_AN_ID`] with a `:` inside it, and it counts only when a record
//! of the design has it. An id written with a space or another sign in it is not seen. reflow2 0.105.0 has none of this.

use std::collections::{BTreeMap, BTreeSet};

use graph::{ById, Change, Reader, Record, Value};
use schema::names::record;
use serde::Serialize;

use crate::check::ChecksError;
use crate::finding::is_an_acknowledgement;
use crate::gaps::common::name_of;
use crate::run::Until;

/// The signs an id is written with, beside letters and digits.
const IN_AN_ID: &str = "-_.:/@+#%~";

/// A record, and the records its text names that no link joins to it, each once, in the order it names them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Names {
    pub node_id: String,
    pub node_type: String,
    pub names: Vec<Named>,
}

/// A record named, or one that names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Named {
    pub node_id: String,
    pub node_type: String,
    pub name: String,
}

impl Named {
    fn of(found: &Record) -> Self {
        Self {
            node_id: found.id.clone(),
            node_type: found.record_type.clone(),
            name: name_of(found),
        }
    }
}

/// Whether what a record says is its own: a snapshot repeats another record's words, and an acknowledgement names what it
/// was given about a finding.
fn speaks(record_type: &str, id: &str) -> bool {
    record_type != record::SNAPSHOT && !is_an_acknowledgement(id)
}

/// The properties that hold a record's text: the ones a search reads.
fn is_text(reader: &dyn Reader, record_type: &str, property: &str) -> Result<bool, ChecksError> {
    let searched = reader.fulltext_properties(record_type)?;
    Ok(searched.iter().any(|name| name == property))
}

/// Everything in `text` that is written as an id, each once, in order.
fn written_as_ids(text: &str) -> Vec<&str> {
    let mut found: Vec<&str> = Vec::new();
    let runs = text.split(|c: char| !(c.is_alphanumeric() || IN_AN_ID.contains(c)));
    for run in runs {
        // The end of a sentence is no part of an id, and a web address is none.
        let run = run.trim_matches(|c: char| !c.is_alphanumeric());
        if run.contains(':') && !run.contains("://") && !found.contains(&run) {
            found.push(run);
        }
    }
    found
}

/// The ids a record's text holds, its own left out.
fn ids_in(reader: &dyn Reader, of: &Record) -> Result<Vec<String>, ChecksError> {
    let mut ids: Vec<String> = Vec::new();
    for (property, value) in &of.properties {
        let Value::String(text) = value else { continue };
        if !text.contains(':') || !is_text(reader, &of.record_type, property)? {
            continue;
        }
        for id in written_as_ids(text) {
            if id != of.id && ids.iter().all(|known| known != id) {
                ids.push(id.to_string());
            }
        }
    }
    Ok(ids)
}

/// The records joined to `id` by a link of any type, either way.
fn joined(reader: &dyn Reader, id: &str) -> Result<BTreeSet<String>, ChecksError> {
    let mut ends = BTreeSet::new();
    for link in reader.links_out(id, None)? {
        ends.insert(link?.to);
    }
    for link in reader.links_in(id, None)? {
        ends.insert(link?.from);
    }
    Ok(ends)
}

/// What one record's text names and no link joins to it. `seen` keeps what each id was found to be, so a report of the
/// whole design looks each up once.
fn read(
    reader: &dyn Reader,
    of: &Record,
    seen: &mut BTreeMap<String, Option<Named>>,
) -> Result<Option<Names>, ChecksError> {
    if !speaks(&of.record_type, &of.id) {
        return Ok(None);
    }
    let mut names = Vec::new();
    for id in ids_in(reader, of)? {
        if !seen.contains_key(&id) {
            // An id held by records of two types names neither of them.
            let found = match reader.record_by_id(&id)? {
                ById::One(found) if found.record_type != record::SNAPSHOT => {
                    Some(Named::of(&found))
                }
                _ => None,
            };
            seen.insert(id.clone(), found);
        }
        names.extend(seen[&id].clone());
    }
    if !names.is_empty() {
        let joined = joined(reader, &of.id)?;
        names.retain(|named| !joined.contains(&named.node_id));
    }
    Ok((!names.is_empty()).then(|| Names {
        node_id: of.id.clone(),
        node_type: of.record_type.clone(),
        names,
    }))
}

/// What the text of one record names that no link joins to it, or none.
pub fn of_the_record(reader: &dyn Reader, of: &Record) -> Result<Option<Names>, ChecksError> {
    read(reader, of, &mut BTreeMap::new())
}

/// Those among `candidates`, each a type and an id, whose text names `id` and that no link joins to it. The candidates are
/// what the text index found for the id; each is read here, since an index finds words and not ids.
pub fn that_name(
    reader: &dyn Reader,
    id: &str,
    candidates: &[(String, String)],
) -> Result<Vec<Named>, ChecksError> {
    let mut found = Vec::new();
    for (record_type, from) in candidates {
        if from == id || !speaks(record_type, from) {
            continue;
        }
        if let Some(of) = reader.record(record_type, from)?
            && ids_in(reader, &of)?.iter().any(|named| named == id)
        {
            found.push(Named::of(&of));
        }
    }
    if !found.is_empty() {
        let joined = joined(reader, id)?;
        found.retain(|named| !joined.contains(&named.node_id));
    }
    Ok(found)
}

/// Those among the records a write made, or whose text it changed, in order of id.
pub fn of_the_write(after: &dyn Reader, changes: &[Change]) -> Result<Vec<Names>, ChecksError> {
    let mut wrote: BTreeSet<(&str, &str)> = BTreeSet::new();
    for change in changes {
        match change {
            Change::RecordCreated { record_type, id } => {
                wrote.insert((id, record_type));
            }
            Change::RecordChanged {
                record_type,
                id,
                properties,
            } => {
                for property in properties {
                    if is_text(after, record_type, property)? {
                        wrote.insert((id, record_type));
                    }
                }
            }
            _ => {}
        }
    }
    let (mut seen, mut found) = (BTreeMap::new(), Vec::new());
    for (id, record_type) in wrote {
        if let Some(of) = after.record(record_type, id)? {
            found.extend(read(after, &of, &mut seen)?);
        }
    }
    Ok(found)
}

/// Every such record of the design, in order of id. Stopped when `until` is past, since a part of the answer would read as
/// the whole.
pub fn of_the_design(view: &dyn Reader, until: Until) -> Result<Vec<Names>, ChecksError> {
    let (mut seen, mut found) = (BTreeMap::new(), Vec::new());
    for record_type in schema::the_schema().record_types() {
        if record_type == record::SNAPSHOT {
            continue;
        }
        for of in view.records_of_type(record_type)? {
            if until.is_past() {
                return Err(ChecksError::Stopped);
            }
            found.extend(read(view, &of?, &mut seen)?);
        }
    }
    found.sort_by(|a, b| a.node_id.cmp(&b.node_id));
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::written_as_ids;

    #[test]
    fn an_id_is_read_out_of_a_sentence_without_the_signs_around_it() {
        let cases: [(&str, &[&str]); 7] = [
            (
                "It answers fact:the-pump-stalls-2026-12-30.",
                &["fact:the-pump-stalls-2026-12-30"],
            ),
            (
                "(see `req:a`, \"dec:b\"; cmp:c's seal) — art:src/x.rs:",
                &["req:a", "dec:b", "cmp:c", "art:src/x.rs"],
            ),
            ("req:a and req:a again", &["req:a"]),
            ("xref:0123:req:far", &["xref:0123:req:far"]),
            ("https://example.org/a:b", &[]),
            ("Note: nothing, at all: here", &[]),
            ("", &[]),
        ];
        for (text, ids) in cases {
            assert_eq!(written_as_ids(text), ids, "{text}");
        }
    }
}
