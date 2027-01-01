//! A design holds the record types of the version of the schema it is written under, and its owner moves it to a later one
//! (detailed design 2, section 3; detailed design 6, "A design moves to a later version of the schema on its owner's word").
//!
//! Four rules, run at every ordinary write whatever tool makes it: a record of a type the design's version does not have is
//! refused, in words that say what to ask the owner; a decision may name a version only if there is one to move to; the
//! owner's word is not taken back while the design holds what only the later version has; and a write that gives the word or
//! takes it back has the store say which version the design is under from then on, so that a program that does not know that
//! version refuses it and does not leave out what it cannot read (the owner's word, 2027-01-01). An import is held to the same by
//! `exchange`, once the whole file is in, because a file may bring the owner's word after the records it allows.
//!
//! flo2-core's own (the owner's words, 2026-12-17, 2026-12-31 and 2027-01-01).

use graph::{
    Fields, GraphError, MOVES_SCHEMA_TO, Reader, Record, RecordPut, Rule, RunsRules, Scope, Value,
    Writer, Written, held_beyond, moves_to, written_under,
};
use schema::names::record;

/// Register the rules. `made_under` is the version the design's store was made under; none reads as the newest.
pub(crate) fn register(design: &dyn RunsRules, made_under: Option<u32>) -> Result<(), GraphError> {
    let schema = schema::the_schema();
    let first = schema.versions_known().first().copied();
    for record_type in schema.record_types() {
        if let Some(since) = schema.since(record_type).filter(|s| Some(*s) > first) {
            design.register_rule(Rule::before_record_put(
                format!(
                    "a design holds the types of its own version of the schema ({record_type})"
                ),
                Scope::of(record_type),
                move |batch, put| held_by_its_version(batch, put, made_under, since),
            ))?;
        }
    }
    design.register_rule(Rule::before_record_put(
        "a decision that moves a design to a later version of the schema",
        Scope::of(record::DECISION),
        move |batch, put| moved_by_a_decision(batch, put, made_under),
    ))?;
    design.register_rule(Rule::after_write(
        "the store says which version of the schema its design is under",
        Scope::of(record::DECISION),
        move |batch, written, _| {
            let word = match written {
                Written::RecordPut { record, before } => {
                    is_the_word(record) || before.as_ref().is_some_and(is_the_word)
                }
                Written::RecordDeleted { record } => is_the_word(record),
                Written::LinkPut { .. } | Written::LinkDeleted { .. } => false,
            };
            if word && made_under.is_some() {
                let version = written_under(reader(batch), made_under, None)?;
                batch.write_under(version)?;
            }
            Ok(Fields::new())
        },
    ))?;
    design.register_rule(Rule::before_record_delete(
        "a decision that moved a design to a later version of the schema, deleted",
        Scope::of(record::DECISION),
        move |batch, decision| {
            if is_the_word(decision) {
                still_allowed(batch, made_under, &decision.id, None)?;
            }
            Ok(())
        },
    ))
}

/// Why a record of `record_type` may not be written into a design under `version`, and what to ask its owner.
fn not_held_yet(record_type: &str, since: u32, version: u32) -> String {
    format!(
        "REFUSED, and nothing was written: this design is under version {version} of the schema, and a {record_type} came with \
         version {since}. Only the design's owner can let it hold one. Ask them, in these words or simpler ones: \"May this \
         design hold records of the kind {record_type} from now on? Nothing already in it changes, and you can take this back \
         until the first is written. From then on an older version of this program that knows no such record will not open \
         the design, and once it holds one, a file saved from it may not open in the older program reflow2.\" \
         When they say yes, write their word with `add_decision`: `status` `accepted`, them as `approver`, and \
         `{MOVES_SCHEMA_TO}` {since}. Then write this record again. Never answer for them."
    )
}

fn held_by_its_version(
    batch: &dyn Writer,
    put: &RecordPut<'_>,
    made_under: Option<u32>,
    since: u32,
) -> Result<(), GraphError> {
    let version = written_under(reader(batch), made_under, None)?;
    if version >= since {
        return Ok(());
    }
    Err(GraphError::refused(not_held_yet(
        &put.record.record_type,
        since,
        version,
    )))
}

/// Whether the decision, as it stands, is an owner's word that moves the design.
fn is_the_word(decision: &Record) -> bool {
    is_accepted(decision) && moves_to(decision).is_some()
}

fn is_accepted(decision: &Record) -> bool {
    decision.properties.get("status").and_then(Value::as_str) == Some("accepted")
}

fn moved_by_a_decision(
    batch: &dyn Writer,
    put: &RecordPut<'_>,
    made_under: Option<u32>,
) -> Result<(), GraphError> {
    let named = |r: &Record| {
        r.properties
            .get(MOVES_SCHEMA_TO)
            .filter(|v| !v.is_null())
            .cloned()
    };
    let (now, before) = (named(put.record), put.before.and_then(named));
    if now.is_some() && now != before {
        may_be_named(batch, put, made_under)?;
    }
    // The word taken back, or made to name an earlier version.
    if put.before.is_some_and(is_the_word) {
        let still = is_accepted(put.record)
            .then(|| moves_to(put.record))
            .flatten();
        still_allowed(batch, made_under, &put.record.id, still)?;
    }
    Ok(())
}

/// Whether the version a decision newly names is one the design can be moved to.
fn may_be_named(
    batch: &dyn Writer,
    put: &RecordPut<'_>,
    made_under: Option<u32>,
) -> Result<(), GraphError> {
    let known = schema::the_schema().versions_known();
    let refused = |why: String| Err(GraphError::refused(format!("{why} Nothing was written.")));
    if put.before.is_some_and(is_accepted) {
        return refused(format!(
            "`{MOVES_SCHEMA_TO}` is an owner's word of its own, and '{}' was accepted without it: write a new decision that \
             says it.",
            put.record.id
        ));
    }
    let Some(to) = moves_to(put.record).filter(|to| known.contains(to)) else {
        return refused(format!(
            "`{MOVES_SCHEMA_TO}` names a version of the schema this program knows, one of {known:?}."
        ));
    };
    let version = written_under(reader(batch), made_under, Some(&put.record.id))?;
    if to <= version {
        return refused(format!(
            "This design is under version {version} of the schema already, so a decision has nothing to move it to with \
             `{MOVES_SCHEMA_TO}` {to}: what came with that version can be written now."
        ));
    }
    Ok(())
}

/// Refuse the word of decision `id` being taken back, or lowered to `still`, while the design holds what only the version it
/// moved to has.
fn still_allowed(
    batch: &dyn Writer,
    made_under: Option<u32>,
    id: &str,
    still: Option<u32>,
) -> Result<(), GraphError> {
    let view = reader(batch);
    let without = written_under(view, made_under, Some(id))?;
    let version = still.map_or(without, |to| to.max(without));
    let held = held_beyond(view, version)?;
    if held.is_empty() {
        return Ok(());
    }
    let what: Vec<String> = held
        .iter()
        .map(|(t, n)| format!("{n} of type {t}"))
        .collect();
    Err(GraphError::refused(format!(
        "REFUSED, and nothing was written: '{id}' is the owner's word that this design may hold records of a later version of \
         the schema, and it holds {}. The word can be taken back only while it holds none.",
        what.join(", ")
    )))
}

fn reader(batch: &dyn Writer) -> &dyn Reader {
    batch
}
