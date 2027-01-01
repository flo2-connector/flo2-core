//! The records a record's own text names by exact id, where no link joins the two (interface 10, section 11, "What a
//! record's text names"; detailed design 7), for the reply of a write, a read of one record, and `loop_status`.
//!
//! It is worked out from the text each time and stored nowhere, on the owner's word of 2026-12-31: it holds for records
//! already written, and stays right when the text changes. It says only that the one names the other. Which relation that
//! is, if any, nobody has said, so no other report reads it.
//!
//! An id is a run of letters, digits and the signs in [`IN_AN_ID`] with a `:` inside it, and it counts only when a record
//! of the design has it. An id written with a space or another sign in it is not seen.
//!
//! A pull request or an issue of a repository names the design pinned here that is of it ([`super::pull_requests`], added
//! 2026-12-31): the record is then shown with the pin, and what its text calls it by. reflow2 0.105.0 has none of this.

use std::collections::{BTreeMap, BTreeSet};

use graph::{ById, Change, Reader, Record, Value};
use kinds::common::design_reference::reference_id;
use schema::names::record;
use serde::Serialize;

use crate::check::ChecksError;
use crate::finding::is_an_acknowledgement;
use crate::gaps::common::name_of;
use crate::reports::pull_requests::{self, Pinned};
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
    /// For the pin of another design, that design's id, and the pull requests of its repository the text names. Of a record
    /// that names a pin, they are what its own text names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub design: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pull_requests: Vec<String>,
}

impl Named {
    fn of(found: &Record) -> Self {
        Self {
            node_id: found.id.clone(),
            node_type: found.record_type.clone(),
            name: name_of(found),
            design: None,
            pull_requests: Vec::new(),
        }
    }
}

/// What a reading keeps, so that it looks each thing up once: what each id was found to be, and the repositories of the
/// designs pinned here, read when a text first may name one.
#[derive(Default)]
struct Kept {
    ids: BTreeMap<String, Option<Named>>,
    pinned: Option<Vec<Pinned>>,
}

impl Kept {
    /// The record of this id, or none. An id held by records of two types names neither of them.
    fn record(&mut self, reader: &dyn Reader, id: &str) -> Result<Option<Named>, ChecksError> {
        if !self.ids.contains_key(id) {
            let found = match reader.record_by_id(id)? {
                ById::One(found) if found.record_type != record::SNAPSHOT => {
                    Some(Named::of(&found))
                }
                _ => None,
            };
            self.ids.insert(id.to_string(), found);
        }
        Ok(self.ids[id].clone())
    }

    fn pinned(&mut self, reader: &dyn Reader) -> Result<&[Pinned], ChecksError> {
        if self.pinned.is_none() {
            self.pinned = Some(pull_requests::repositories(reader)?);
        }
        Ok(self.pinned.as_deref().unwrap_or_default())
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
pub fn written_as_ids(text: &str) -> Vec<&str> {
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

/// The pins of the designs whose pull requests a record's text names, each once: its id, the design's, and the pull
/// requests. Every property written in words is read, and not only those a search reads: what a review found most often
/// names the pull request as its `source`. Left out are a design's own pin and the reference kept to a record of it, which are about it already.
fn designs_in(
    reader: &dyn Reader,
    of: &Record,
    kept: &mut Kept,
) -> Result<Vec<(String, String, Vec<String>)>, ChecksError> {
    let mut found: Vec<(String, String, Vec<String>)> = Vec::new();
    for value in of.properties.values() {
        let Value::String(text) = value else { continue };
        if !pull_requests::may_be_in(text) {
            continue;
        }
        for (pinned, request) in pull_requests::named(text, kept.pinned(reader)?) {
            if of.id == pinned.pin || of.id.starts_with(&reference_id(&pinned.design, "")) {
                continue;
            }
            match found.iter_mut().find(|(pin, ..)| *pin == pinned.pin) {
                Some((.., requests)) if requests.contains(&request) => {}
                Some((.., requests)) => requests.push(request),
                None => found.push((pinned.pin.clone(), pinned.design.clone(), vec![request])),
            }
        }
    }
    Ok(found)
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

/// Whether one of `ends` is the record named, or, where that is another design's pin, a record of that design.
fn is_joined(ends: &BTreeSet<String>, named: &Named) -> bool {
    ends.contains(&named.node_id)
        || named.design.as_ref().is_some_and(|design| {
            let of_it = reference_id(design, "");
            ends.range(of_it.clone()..)
                .next()
                .is_some_and(|end| end.starts_with(&of_it))
        })
}

/// What one record's text names and no link joins to it. With `kept`, a report of the whole design looks each up once.
fn read(reader: &dyn Reader, of: &Record, kept: &mut Kept) -> Result<Option<Names>, ChecksError> {
    if !speaks(&of.record_type, &of.id) {
        return Ok(None);
    }
    let mut names: Vec<Named> = Vec::new();
    for id in ids_in(reader, of)? {
        names.extend(kept.record(reader, &id)?);
    }
    for (pin, design, requests) in designs_in(reader, of, kept)? {
        let at = names.iter().position(|named| named.node_id == pin);
        let at = match at {
            Some(at) => at,
            None => {
                names.extend(kept.record(reader, &pin)?);
                names.len() - 1
            }
        };
        if let Some(named) = names.get_mut(at).filter(|named| named.node_id == pin) {
            named.design = Some(design);
            named.pull_requests = requests;
        }
    }
    if !names.is_empty() {
        let joined = joined(reader, &of.id)?;
        names.retain(|named| !is_joined(&joined, named));
    }
    Ok((!names.is_empty()).then(|| Names {
        node_id: of.id.clone(),
        node_type: of.record_type.clone(),
        names,
    }))
}

/// What the text of one record names that no link joins to it, or none.
pub fn of_the_record(reader: &dyn Reader, of: &Record) -> Result<Option<Names>, ChecksError> {
    read(reader, of, &mut Kept::default())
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

/// Every record whose text names the design that the pin `id` is of, by the pin's id or by a pull request of its
/// repository, and that no link joins to it, in order of id, each with the pull requests it names. Every record's text is
/// read: an index finds records that read like a pin, and of 112 that named one project's pull requests it found 4.
pub fn that_name_the_design_pinned(
    view: &dyn Reader,
    id: &str,
    until: Until,
) -> Result<Vec<Named>, ChecksError> {
    let mut found = Vec::new();
    for of in of_the_design(view, until)? {
        let Some(named) = of.names.into_iter().find(|named| named.node_id == id) else {
            continue;
        };
        if let Some(record) = view.record(&of.node_type, &of.node_id)? {
            found.push(Named {
                pull_requests: named.pull_requests,
                ..Named::of(&record)
            });
        }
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
                let now = after.record(record_type, id)?;
                for property in properties {
                    let value = now.as_ref().and_then(|now| now.properties.get(property));
                    let may_name = value
                        .and_then(Value::as_str)
                        .is_some_and(pull_requests::may_be_in);
                    if may_name || is_text(after, record_type, property)? {
                        wrote.insert((id, record_type));
                    }
                }
            }
            _ => {}
        }
    }
    let (mut kept, mut found) = (Kept::default(), Vec::new());
    for (id, record_type) in wrote {
        if let Some(of) = after.record(record_type, id)? {
            found.extend(read(after, &of, &mut kept)?);
        }
    }
    Ok(found)
}

/// Every such record of the design, in order of id. Stopped when `until` is past, since a part of the answer would read as
/// the whole.
pub fn of_the_design(view: &dyn Reader, until: Until) -> Result<Vec<Names>, ChecksError> {
    let (mut kept, mut found) = (Kept::default(), Vec::new());
    for record_type in schema::the_schema().record_types() {
        if record_type == record::SNAPSHOT {
            continue;
        }
        for of in view.records_of_type(record_type)? {
            if until.is_past() {
                return Err(ChecksError::Stopped);
            }
            found.extend(read(view, &of?, &mut kept)?);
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
