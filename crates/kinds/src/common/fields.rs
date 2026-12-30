//! A record's fields (detailed design 6, section 2, `common/fields.rs`): a field required to create a record and
//! optional to revise it; a null that unsets a field, and the fields a null cannot unset; the list setter; and the
//! revise-or-create write every constructor makes.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/service.rs` (`RequiredFields`), `nulls.rs` (`Nullable`,
//! `unset_nulled`, `refuse_history_and_status`, `status_setter`), `tools/capture.rs` (`set_optional_lists`) and
//! `crates/reflow2-core/src/graph.rs` (`upsert_node`). reflow2 wrote a constructor's fields in several merges; here
//! they are one put of the whole record, which leaves the same record (detailed design 6, section 3, step 3).

use graph::{Expect, GraphError, Properties, Record, Value, Writer};
use schema::names;

/// The required fields of a record, each the value the call passed or else the one stored (reflow2's
/// `RequiredFields`). `missing` names those neither holds.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Required {
    /// Each required field's text, in the order asked; empty when missing.
    pub values: Vec<(String, String)>,
    /// The required fields neither the call nor the stored record holds.
    pub missing: Vec<String>,
}

impl Required {
    /// The value of the required field `name` (empty when it was missing).
    pub fn get(&self, name: &str) -> &str {
        self.values
            .iter()
            .find(|(n, _)| n == name)
            .map_or("", |(_, v)| v.as_str())
    }
}

/// Read each required text field from the call, else from `stored` (reflow2's `RequiredFields::str`).
pub(crate) fn required_text(stored: Option<&Record>, given: &[(&str, Option<&str>)]) -> Required {
    let mut out = Required::default();
    for (name, value) in given {
        let held = value.map(str::to_string).or_else(|| {
            stored
                .and_then(|r| r.properties.get(*name))
                .and_then(Value::as_str)
                .map(str::to_string)
        });
        match held {
            Some(v) => out.values.push(((*name).to_string(), v)),
            None => {
                out.missing.push((*name).to_string());
                out.values.push(((*name).to_string(), String::new()));
            }
        }
    }
    out
}

/// reflow2's refusal of a null on a required field (`RequiredFields::refuse_nulled`): `required` in the order the
/// constructor reads them, `nulled` the fields the call sent as null.
pub(crate) fn refuse_nulled_required(
    record_type: &str,
    required: &[&str],
    nulled: &[String],
) -> Result<(), String> {
    let named: Vec<String> = required
        .iter()
        .filter(|f| nulled.iter().any(|n| n == *f))
        .map(|f| format!("`{f}`"))
        .collect();
    if named.is_empty() {
        return Ok(());
    }
    Err(format!(
        "{} {} REQUIRED on {record_type} and cannot be unset: a null unsets an optional field, and this one is \
         what the node is made from. Omit the field to keep the stored value, or pass a value. Nothing was \
         written.",
        named.join(", "),
        if named.len() == 1 { "is" } else { "are" },
    ))
}

/// reflow2's refusal when a field required to create is missing (`RequiredFields::finish`).
pub(crate) fn required_to_create(record_type: &str, id: &str, missing: &[&str]) -> String {
    let named = missing
        .iter()
        .map(|f| format!("`{f}`"))
        .collect::<Vec<_>>()
        .join(", ");
    let (verb, them) = if missing.len() == 1 {
        ("is", "it")
    } else {
        ("are", "them")
    };
    format!(
        "{named} {verb} required to CREATE {record_type} '{id}', and no such node exists yet to take \
         {them} from. These are optional only when REVISING a node that already \
         holds {them} — which is what lets you correct one field without \
         re-sending the others. If you meant to create this node, pass {named}; \
         if you meant to revise an existing one, check the id for a typo."
    )
}

/// reflow2's words when a record a call names is not there (`dyno_err` on `NodeNotFound`): `graph`'s refusal, then
/// why a record may only not be there yet.
pub fn not_found(record_type: &str, id: &str) -> String {
    format!(
        "Node not found: {record_type} {id}. IF YOU ISSUED THIS IN THE SAME PARALLEL BATCH AS THE CALL THAT CREATES \
         THAT NODE, THE TWO ARE NOT ORDERED — flo2-core serialises access, not intent, so this call can run first and \
         the node genuinely does not exist yet. Sequence the create before the call that names it, or use a \
         constructor that does both in one call where one exists. If the node was never created at all, that is \
         the other reading and this message cannot tell them apart."
    )
}

/// Whether `id` is in a line of reasoning (reflow2's `is_in_a_line_of_reasoning`): a step concludes it, it is a
/// premise of something, or it states its kind of statement or that it is taken as given.
pub(crate) fn in_a_line_of_reasoning<R: graph::Reader + ?Sized>(
    reader: &R,
    record: &Record,
) -> Result<bool, GraphError> {
    if reader
        .links_in(&record.id, Some(names::link::CONCLUDES))?
        .next()
        .is_some()
        || reader
            .links_out(&record.id, Some(names::link::PREMISE_OF))?
            .next()
            .is_some()
    {
        return Ok(true);
    }
    Ok(record.properties.contains_key("statement_kind")
        || record.properties.contains_key("taken_as_given"))
}

/// reflow2's `source_note` (`service.rs` `with_source_note`): `source` was passed, the record is in a line of
/// reasoning, and nothing documents it.
///
/// reflow2's words point to `documents`, which flo2-core does not keep: here the link is drawn with `create_edge`
/// (interface 10, rule 7; the owner's word of 2026-12-09).
pub fn source_note<R: graph::Reader + ?Sized>(
    reader: &R,
    record: &Record,
    source_given: bool,
) -> Result<Option<String>, GraphError> {
    if !source_given || !in_a_line_of_reasoning(reader, record)? {
        return Ok(None);
    }
    if reader
        .links_in(&record.id, Some(names::link::DOCUMENTS))?
        .next()
        .is_some()
    {
        return Ok(None);
    }
    let id = &record.id;
    Ok(Some(format!(
        "`source` is kept as text and does not count as citing: `{id}` is cited only through an Artifact that \
         DOCUMENTS it. Register what was read (add_artifact, with its checksum, so it is pinned) and draw \
         DOCUMENTS from it to `{id}` with `create_edge`; until then reasoning_report lists it as uncited."
    )))
}

/// A list of names as reflow2's `set_optional_lists` stores it: each trimmed, sorted, once. An empty name is
/// refused in its words; `[]` stores an empty list.
pub(crate) fn list_of_names(field: &str, items: &[String]) -> Result<Value, String> {
    if items.iter().any(|x| x.trim().is_empty()) {
        return Err(format!(
            "`{field}` holds an empty name; give each entry, or leave `{field}` out"
        ));
    }
    let mut items: Vec<String> = items.iter().map(|x| x.trim().to_string()).collect();
    items.sort();
    items.dedup();
    Ok(Value::List(items.into_iter().map(Value::String).collect()))
}

/// Write `set` onto the record through `batch`: a record that exists is revised, every other stored property kept;
/// one that does not is created from `set`, its defaults filled in by `graph` (reflow2's `upsert_node`, a read and a
/// put in one batch; owner's word of 2026-12-08). Answers the record as it was before, `None` for a new one.
pub fn revise_or_create(
    batch: &mut dyn Writer,
    record_type: &str,
    id: &str,
    set: Properties,
) -> Result<Option<Record>, GraphError> {
    let before = batch.record(record_type, id)?;
    match &before {
        Some(stored) => {
            let mut properties = stored.properties.clone();
            properties.extend(set);
            batch.put_record(record_type, id, properties, Expect::Existing)?;
        }
        None => {
            batch.put_record(record_type, id, set, Expect::New)?;
        }
    }
    Ok(before)
}

/// Why a null could not unset a field.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum NotUnset {
    /// Refused in reflow2's words.
    Refusal(String),
    /// `graph` failed or refused.
    Graph(GraphError),
}

impl From<GraphError> for NotUnset {
    fn from(e: GraphError) -> Self {
        NotUnset::Graph(e)
    }
}

/// The tool that moves a status, for reflow2's words when a null would unset one (`nulls::status_setter`).
fn status_setter(record_type: &str) -> Option<&'static str> {
    match record_type {
        names::record::REQUIREMENT => Some("set_requirement_status"),
        names::record::CAPABILITY => Some("set_capability_status"),
        names::record::DECISION => Some("set_decision_status"),
        names::record::VERIFICATION => Some("set_verification_status"),
        // reflow2 names `set_epoch_status`, which flo2-core does not keep: an epoch's status is moved by sending
        // `add_epoch` again with it (interface 10, rule 7; the owner's word of 2026-12-09).
        _ => None,
    }
}

/// The nulls that unset nothing, each refused in reflow2's words (the refusals of reflow2's `unset_nulled`): a
/// null on a property the schema keeps ADDITIVE, and a null on `status`. Only the record type's own properties are
/// read: a null on anything else means the argument was left out. The design is not read, so a call that makes
/// every check before its first write asks this first (`planning`'s, of an increment's steps); [`unset_nulled`] asks it where
/// reflow2 does, after the record is written.
pub fn refuse_what_a_null_cannot_unset(record_type: &str, nulled: &[String]) -> Result<(), String> {
    let Some(def) = schema::the_schema().record_type(record_type) else {
        return Ok(());
    };
    for k in nulled
        .iter()
        .filter(|k| def.properties.contains_key(k.as_str()))
    {
        let additive = def
            .properties
            .get(k.as_str())
            .and_then(|p| p.description.as_deref())
            .is_some_and(|d| d.contains("ADDITIVE"));
        if additive {
            return Err(format!(
                "`{k}` on {record_type} is history and a null cannot erase it: the schema keeps it ADDITIVE. \
                 Omit the field to keep it. Nothing was written."
            ));
        }
        if k == "status" {
            let how = match status_setter(record_type) {
                Some(set) => format!("move it with `{set}`"),
                None => "re-send this call with the status you mean".to_string(),
            };
            return Err(format!(
                "`status` on {record_type} cannot be unset: a null never resets a status to its default. To \
                 change it, {how}; omit the field to keep it. Nothing was written."
            ));
        }
    }
    Ok(())
}

/// Unset the fields the call sent as null (reflow2's `unset_nulled`). Only the record type's own properties are
/// read: a null on anything else means the argument was left out. A property the schema keeps ADDITIVE, and
/// `status`, are refused in reflow2's words ([`refuse_what_a_null_cannot_unset`]); a required one is refused by
/// `graph`. Answers every nulled property of the type, stored or not, as reflow2's `unset` reply field names them.
pub(crate) fn unset_nulled(
    batch: &mut dyn Writer,
    record_type: &str,
    id: &str,
    nulled: &[String],
) -> Result<Vec<String>, NotUnset> {
    let Some(def) = schema::the_schema().record_type(record_type) else {
        return Ok(Vec::new());
    };
    let declared: Vec<String> = nulled
        .iter()
        .filter(|k| def.properties.contains_key(k.as_str()))
        .cloned()
        .collect();
    if declared.is_empty() {
        return Ok(declared);
    }
    refuse_what_a_null_cannot_unset(record_type, &declared).map_err(NotUnset::Refusal)?;
    let required = declared
        .iter()
        .any(|k| def.properties.get(k.as_str()).is_some_and(|p| p.required));
    let present = batch
        .record(record_type, id)?
        .is_some_and(|r| declared.iter().any(|k| r.properties.contains_key(k)));
    if present || required {
        batch.change_record(record_type, id, Properties::new(), &declared)?;
    }
    Ok(declared)
}

#[cfg(test)]
mod tests {
    use super::*;
    use graph::Reader as _;
    use graph::WriterFacts;
    use graph::stand_in::{StandInBatch, StandInDesign};
    use std::time::Duration;

    fn batch(d: &StandInDesign) -> StandInBatch {
        d.batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap()
    }

    fn text(pairs: &[(&str, &str)]) -> Properties {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), Value::String((*v).to_string())))
            .collect()
    }

    #[test]
    fn a_revise_keeps_every_field_it_was_not_given_and_a_create_fills_the_defaults() {
        let d = crate::testing::empty();
        let mut b = batch(&d);
        let before = revise_or_create(
            &mut b,
            "Requirement",
            "req:a",
            text(&[("name", "A"), ("statement", "S"), ("source", "x")]),
        )
        .unwrap();
        assert!(before.is_none());
        let created = b.record("Requirement", "req:a").unwrap().unwrap();
        assert_eq!(
            created.properties["priority"],
            Value::String("medium".into())
        );
        let before = revise_or_create(&mut b, "Requirement", "req:a", text(&[("name", "B")]))
            .unwrap()
            .unwrap();
        assert_eq!(before.properties["name"], Value::String("A".into()));
        let now = b.record("Requirement", "req:a").unwrap().unwrap();
        assert_eq!(now.properties["name"], Value::String("B".into()));
        assert_eq!(now.properties["source"], Value::String("x".into()));
    }

    #[test]
    fn a_null_unsets_an_optional_field_and_is_refused_on_history_and_status_in_reflow2s_words() {
        let d = crate::testing::empty();
        let mut b = batch(&d);
        revise_or_create(
            &mut b,
            "Requirement",
            "req:a",
            text(&[
                ("name", "A"),
                ("statement", "S"),
                ("source", "x"),
                ("priority", "high"),
            ]),
        )
        .unwrap();
        let unset = unset_nulled(
            &mut b,
            "Requirement",
            "req:a",
            &["approver".into(), "priority".into(), "source".into()],
        )
        .unwrap();
        assert_eq!(unset, ["priority", "source"]);
        let now = b.record("Requirement", "req:a").unwrap().unwrap();
        assert!(!now.properties.contains_key("source"));
        assert_eq!(
            now.properties["priority"],
            Value::String("medium".into()),
            "the default comes back"
        );
        assert_eq!(
            unset_nulled(&mut b, "Requirement", "req:a", &["status".into()]),
            Err(NotUnset::Refusal(
                "`status` on Requirement cannot be unset: a null never resets a status to its default. To \
                 change it, move it with `set_requirement_status`; omit the field to keep it. Nothing was \
                 written."
                    .into()
            ))
        );
        assert!(matches!(
            unset_nulled(&mut b, "Requirement", "req:a", &["distinct_from".into()]),
            Err(NotUnset::Refusal(words)) if words.starts_with("`distinct_from` on Requirement is history")
        ));
    }

    #[test]
    fn the_required_fields_are_read_from_the_call_else_the_record_and_a_null_on_one_is_refused() {
        let stored = Record {
            record_type: "Requirement".into(),
            id: "req:a".into(),
            properties: text(&[("name", "A"), ("statement", "S")]),
        };
        let r = required_text(Some(&stored), &[("name", Some("B")), ("statement", None)]);
        assert_eq!((r.get("name"), r.get("statement")), ("B", "S"));
        assert!(r.missing.is_empty());
        let r = required_text(None, &[("name", Some("B")), ("statement", None)]);
        assert_eq!(r.missing, ["statement"]);
        assert_eq!(
            refuse_nulled_required("Requirement", &["name", "statement"], &["statement".into()]),
            Err("`statement` is REQUIRED on Requirement and cannot be unset: a null unsets an optional field, \
                 and this one is what the node is made from. Omit the field to keep the stored value, or pass \
                 a value. Nothing was written."
                .into())
        );
    }

    #[test]
    fn a_list_is_trimmed_sorted_and_kept_once_and_an_empty_name_is_refused() {
        assert_eq!(
            list_of_names("variables", &[" n".into(), "L".into(), "n".into()]).unwrap(),
            Value::List(vec![Value::String("L".into()), Value::String("n".into())])
        );
        assert_eq!(
            list_of_names("fixes", &["n=1".into(), " ".into()]),
            Err("`fixes` holds an empty name; give each entry, or leave `fixes` out".into())
        );
    }

    /// Asked of the arguments alone: a null that would unset a status is refused, and one that unsets a property, or that
    /// names no property of the type, is not.
    #[test]
    fn a_null_that_cannot_unset_is_refused_before_anything_is_read() {
        let nulled = |names: &[&str]| -> Vec<String> {
            names.iter().map(|name| (*name).to_string()).collect()
        };
        let epoch = names::record::DESIGN_EPOCH;
        let ask = |names: &[&str]| refuse_what_a_null_cannot_unset(epoch, &nulled(names));
        assert_eq!(ask(&["description", "steps"]), Ok(()));
        let words = ask(&["description", "status"]).unwrap_err();
        assert!(
            words.starts_with("`status` on DesignEpoch cannot be unset"),
            "{words}"
        );
    }
}
