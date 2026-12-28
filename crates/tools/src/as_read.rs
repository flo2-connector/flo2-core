//! That a write may say what it read of a record, and is refused when the record has changed since (interface 10,
//! section 11, "Every write: the argument `as_read`"; detailed design 11).
//!
//! A read that gives a record whole gives its mark beside it, `as_read`: the first [`MARK`] hex digits of the hash of
//! its properties. Every tool that writes takes the marks back under the same name, `{record id: mark}`, and `callpath`
//! asks [`refused`] in the write's own batch, before the handler runs, so nobody writes between the check and the write.
//! An import commits a batch of its own, so it asks the same thing in that batch. What a write's reply says of the
//! records it wrote, [`written`], hands out their marks as they are now, so the next write need not read them again, and
//! says when each had last changed before, which is how a session that sent no mark can see that somebody else had been
//! there.
//!
//! The server does not keep who read what: a caller is known by its door, its person and its app, and two sessions of one
//! person's app are one caller. A mark is of a record's own properties; a link drawn meanwhile does not change it.
//!
//! reflow2 0.105.0 has such a check on `create_node` alone, `expected_content_hash`, which is kept as it is.

use std::collections::BTreeMap;

use graph::{ById, Change, GraphError, Properties, Reader, Record};
use kinds::common::keep_prior::{PRESERVE_EPOCH, content_digits};
use schema::names;
use serde_json::{Value, json};

use crate::below::Below;

/// The argument every tool that writes takes, and the member a read puts beside a record it gives whole.
pub const ARGUMENT: &str = hub::aim::AS_READ;

/// The field of a write's reply that says which records it wrote.
pub const FIELD: &str = "records_written";

/// How many hex digits of the hash a mark is.
const MARK: usize = 12;

/// How many records a reply names; it says how many more there are, and a read gives the mark of each.
const NAMED: usize = 20;

/// The mark of a record that holds these properties.
pub(crate) fn mark(properties: &Properties) -> String {
    let mut digits = content_digits(properties);
    digits.truncate(MARK);
    digits
}

/// What a write says it read: the mark of each record, by the record's id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AsRead(BTreeMap<String, String>);

impl AsRead {
    /// What the call sent; nothing when the argument was left out or null. The argument check has already refused a value
    /// that is no object of texts.
    pub fn of(sent: Option<&Value>) -> Self {
        let sent = sent.and_then(Value::as_object).into_iter().flatten();
        Self(
            sent.filter_map(|(id, mark)| {
                let mark = mark.as_str()?.trim().to_ascii_lowercase();
                // The whole hash, as `prior_content_hash` gives it, names itself first.
                let mark = mark.strip_prefix("sha256:").unwrap_or(&mark);
                Some((id.trim().to_string(), mark.to_string()))
            })
            .collect(),
        )
    }

    /// Whether the call said nothing of what it read.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Why the write is refused, when a record it says it read is not as it was: every such record, when it last changed,
/// what changed where a kept version shows it, and its mark now. `reader` is the write's own batch, before anything is
/// written. `None` when every record is as it was read.
pub fn refused<B: Below>(reader: &dyn Reader, sent: &AsRead) -> Result<Option<String>, GraphError> {
    let mut moved = Vec::new();
    for (id, mark) in &sent.0 {
        if !(MARK..=64).contains(&mark.len()) || !mark.bytes().all(|b| b.is_ascii_hexdigit()) {
            moved.push(format!(
                "'{id}': \"{mark}\" is not a mark. Send the `{ARGUMENT}` a read of the record gives."
            ));
            continue;
        }
        let held = held(reader, id)?;
        if held.is_empty() {
            moved.push(format!(
                "'{id}' is not in this design: it was removed since you read it, or the id is another's."
            ));
        } else if !held.iter().any(|record| is_as_read(record, mark)) {
            for record in &held {
                moved.push(what_moved::<B>(reader, record, mark)?);
            }
        }
    }
    if moved.is_empty() {
        return Ok(None);
    }
    Ok(Some(format!(
        "Nothing was written: what this call says it read (`{ARGUMENT}`) is not what the design holds now.\n  · {}\nRead it \
         again, put your change on top of what it says now, and send its new mark.",
        moved.join("\n  · ")
    )))
}

/// The records this id names: one, none, or one of each type that holds it.
fn held(reader: &dyn Reader, id: &str) -> Result<Vec<Record>, GraphError> {
    match reader.record_by_id(id)? {
        ById::Absent => Ok(Vec::new()),
        ById::One(record) => Ok(vec![record]),
        ById::Several(types) => {
            let mut held = Vec::new();
            for record_type in types {
                held.extend(reader.record(&record_type, id)?);
            }
            Ok(held)
        }
    }
}

fn is_as_read(record: &Record, mark: &str) -> bool {
    content_digits(&record.properties).starts_with(mark)
}

fn what_moved<B: Below>(
    reader: &dyn Reader,
    record: &Record,
    was: &str,
) -> Result<String, GraphError> {
    let changed = reader
        .stamps(&record.record_type, &record.id)?
        .and_then(|stamps| stamps.changed)
        .map_or(String::new(), |at| format!(", last at {at}"));
    let what = match B::changed_since(reader, record, was)? {
        Some(names) => {
            let names: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
            format!("What differs from what you read: {}.", names.join(", "))
        }
        None => "No kept version has that mark, so what differs is not known.".to_string(),
    };
    Ok(format!(
        "'{}' has changed since you read it{changed}. {what} Its mark is now \"{}\".",
        record.id,
        mark(&record.properties)
    ))
}

/// What a write's reply says of the records it wrote, asked of its batch before the commit: each one's mark as it is now
/// and, where it was there before, when it had last changed. The versions a write keeps by itself are not named. `None`
/// when it wrote no record.
pub fn written<B: Below>(batch: &B::Batch) -> Result<Option<Value>, GraphError> {
    let before = B::before(batch);
    let (mut records, mut left_out) = (Vec::new(), 0usize);
    for change in B::changes_so_far(batch)? {
        let (record_type, id, was_there) = match &change {
            Change::RecordCreated { record_type, id } => (record_type, id, false),
            Change::RecordChanged {
                record_type, id, ..
            } => (record_type, id, true),
            _ => continue,
        };
        if record_type == names::record::SNAPSHOT || id == PRESERVE_EPOCH {
            continue;
        }
        if records.len() == NAMED {
            left_out += 1;
            continue;
        }
        let Some(now) = batch.record(record_type, id)? else {
            continue;
        };
        let mut row = json!({"node_id": id, ARGUMENT: mark(&now.properties)});
        if was_there && let Some(at) = before.stamps(record_type, id)?.and_then(|s| s.changed) {
            row["last_changed_before"] = json!(at);
        }
        records.push(row);
    }
    if records.is_empty() {
        return Ok(None);
    }
    let mut said = json!({"records": records});
    if left_out > 0 {
        said["left_out"] = json!(left_out);
    }
    Ok(Some(said))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_is_the_start_of_the_hash_of_the_properties() {
        let held = Properties::from_iter([("name".to_string(), graph::Value::String("A".into()))]);
        let mark = mark(&held);
        assert_eq!(mark.len(), MARK);
        assert_eq!(mark, graph::content_hash(&held)["sha256:".len()..][..MARK]);
        let whole = json!({"req:a": graph::content_hash(&held)});
        assert!(AsRead::of(Some(&whole)).0["req:a"].starts_with(&mark));
    }

    #[test]
    fn what_a_call_sent_is_read_with_its_spaces_and_its_case_taken_off() {
        assert!(AsRead::of(None).is_empty());
        assert!(AsRead::of(Some(&Value::Null)).is_empty());
        assert!(AsRead::of(Some(&json!({}))).is_empty());
        let sent = AsRead::of(Some(&json!({" req:a ": " AB12 "})));
        assert_eq!(
            sent.0.into_iter().collect::<Vec<_>>(),
            [("req:a".into(), "ab12".into())]
        );
    }
}
