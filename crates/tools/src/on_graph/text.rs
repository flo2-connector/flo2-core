//! `replace_text`: one piece of a record's text moved without sending the whole field again (detailed design 11).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/capture.rs` (`replace_text`), `service.rs`
//! (`ReplaceTextReq`, `call_can_give_the_owners_word`) and `cues.rs` (`batch_clause`).
//!
//! The record's type is worked out from its id when the call leaves it out, as `create_edge` works out an end's. The
//! field must hold text. `old` must occur exactly once in it and is replaced by `new`; left out, `new` is added after
//! a blank line. Text that would read as it already does writes nothing. An edit that would settle intent is refused,
//! as the owner's act is carried by the tools that take an approver (`kinds`' `common/owners_word.rs`,
//! `newly_settles`). The write is an ordinary change of one property, checked by the schema; the text it replaced is
//! kept (`kinds`' `common/keep_prior.rs`) and the reply's `revision` says what moved.
//!
//! The hint is reflow2's whole hint, worded by whether the call can give the owner's word. reflow2 adds its last
//! clause, naming `loop_status`, once per batch of writes, read from its usage ledger; flo2-core keeps no ledger and
//! gives the whole hint (as every unit's hint here), so, naming `loop_status`, it is given once that tool is served
//! (interface 10, rule 7).

use crate::below::Below;
use graph::Writer;
use graph::{GraphError, Properties, Reader as _, Reason, Value as GraphValue};
use kinds::common::owners_word::newly_settles;
use serde_json::{Value, json};

use crate::answer::Answer;
use crate::on_kinds::Named;
use crate::served::GivenOf;

/// The hint when the text already read as asked: nothing moved.
pub(crate) const NOTHING_MOVED: &str = "loop: nothing moved — the text already read this way";

/// The hint when a field moved, for a call that can give the owner's word, and for one that cannot.
pub const MOVED_FOR_AN_OWNER: &str = "loop: one field moved — if the change is a settlement, set_decision_status \
                                      carries the owner's word; loop_status says what else is owed";
pub(crate) const MOVED_FOR_NO_OWNER: &str = "loop: one field moved — if the change is a settlement, that is the owner's word \
                                      and this call was made for nobody who owns this design: a question for the \
                                      owner (ask_question), not your next call; loop_status says what else is owed";

fn text<'a, B: Below>(given: &'a GivenOf<'_, B>, name: &str) -> Option<&'a str> {
    given.args.get(name).and_then(Value::as_str)
}

/// A failure below the checks: the store, a busy design, a stop, or a rule that met one of those.
fn below(e: &GraphError) -> bool {
    matches!(
        e,
        GraphError::Storage(_)
            | GraphError::Busy { .. }
            | GraphError::Stopped
            | GraphError::RuleFailed { .. }
    )
}

/// The field's text after the edit, and the mode, or the refusal (reflow2's words).
fn edited(
    current: &str,
    field: &str,
    old: Option<&str>,
    new: &str,
) -> Result<(String, &'static str), String> {
    match old {
        Some("") => {
            Err("`old` is empty: pass the exact text to replace, or omit `old` to append".into())
        }
        Some(old) => {
            let n = current.matches(old).count();
            if n != 1 {
                let hint = if n == 0 {
                    " Check spacing, quotes and dashes against the stored text."
                } else {
                    ""
                };
                return Err(format!(
                    "`old` occurs {n} time(s) in `{field}` — nothing was written. Quote enough surrounding text to \
                     make it unique; get_node shows the field.{hint}"
                ));
            }
            Ok((current.replacen(old, new, 1), "replace"))
        }
        None if current.trim().is_empty() => Ok((new.to_string(), "append")),
        None => Ok((format!("{}\n\n{new}", current.trim_end()), "append")),
    }
}

/// The handler of `replace_text`.
pub(crate) fn replace_text<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let (Some(id), Some(field), Some(new)) = (
        text(given, "node_id"),
        text(given, "field"),
        text(given, "new"),
    ) else {
        // The argument check refuses a call without these before the handler runs.
        return Answer::BadArguments("`replace_text` needs `node_id`, `field` and `new`.".into());
    };
    let record_type =
        match crate::on_links::resolve::<B>(batch, text(given, "node_type"), id, "node_type") {
            Ok(t) => t,
            Err(refused) => return refused,
        };
    // A type the schema does not declare holds no record, as reflow2 answers it.
    let prior = match batch.record(&record_type, id) {
        Ok(Some(record)) => record,
        Ok(None) => return Answer::BadArguments(format!("no {record_type} `{id}` to edit")),
        Err(e) if matches!(e.reason(), Some(Reason::RecordTypeNotKnown(_))) => {
            return Answer::BadArguments(format!("no {record_type} `{id}` to edit"));
        }
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let Some(current) = prior.properties.get(field).and_then(GraphValue::as_str) else {
        let mut text_fields: Vec<&str> = prior
            .properties
            .iter()
            .filter(|(_, v)| v.as_str().is_some())
            .map(|(k, _)| k.as_str())
            .collect();
        text_fields.sort_unstable();
        return Answer::BadArguments(format!(
            "`{id}` has no text property `{field}` — its text properties are {text_fields:?}"
        ));
    };
    let current = current.to_string();
    let (next, mode) = match edited(&current, field, text(given, "old"), new) {
        Ok(edit) => edit,
        Err(words) => return Answer::BadArguments(words),
    };
    if next == current {
        let node = match crate::who_acted::shaped_record::<B>(given.design, &*batch, &prior) {
            Ok(node) => node,
            Err(e) => return Answer::Failure(e.to_string()),
        };
        let mut reply = serde_json::Map::new();
        reply.insert("node".into(), Value::Object(node));
        reply.insert(
            "edit".into(),
            json!({"field": field, "mode": mode, "changed": false}),
        );
        reply.insert("loop_hint".into(), json!(NOTHING_MOVED));
        return Answer::data(Value::Object(reply));
    }
    // A text edit is not a door to settled intent: moving a record's settling value goes through the tool that
    // carries the owner's word, asked of the one table every writer asks.
    let mut after = prior.properties.clone();
    after.insert(field.to_string(), GraphValue::String(next.clone()));
    if let Some(settle) = newly_settles(&record_type, id, Some(&prior.properties), &after) {
        return Answer::BadArguments(format!(
            "`replace_text` will not settle intent: this edit would make it read {settle}, which is the owner's act \
             and carries their name. Use set_requirement_status / set_decision_status with `approver` (the settle \
             is declared on those tools under _meta[\"reflow2/settles\"]). Nothing was written."
        ));
    }
    if let Some(words) =
        kinds::common::pin::fingerprint_by_hand(&record_type, id, Some(&prior.properties), &after)
    {
        return Answer::Refusal(words);
    }
    let mut set = Properties::new();
    set.insert(field.to_string(), GraphValue::String(next.clone()));
    if let Err(e) = batch.change_record(&record_type, id, set, &[]) {
        return if below(&e) {
            Answer::Failure(e.to_string())
        } else {
            Answer::BadArguments(e.to_string())
        };
    }
    let stored = match batch.record(&record_type, id) {
        Ok(Some(record)) => record,
        Ok(None) => {
            return Answer::Failure(format!(
                "{record_type} {id} was changed and does not read back"
            ));
        }
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let revision = match B::preserve_prior(batch, &prior, &stored.properties)
        .and_then(|()| B::revision_of(&*batch, &prior, &stored.properties))
    {
        Ok(revision) => revision,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let hint = match B::owner_can_settle(batch) {
        Ok(true) => MOVED_FOR_AN_OWNER,
        Ok(false) => MOVED_FOR_NO_OWNER,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let node = match crate::who_acted::shaped_record::<B>(given.design, &*batch, &stored) {
        Ok(node) => node,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let mut reply = serde_json::Map::new();
    reply.insert("node".into(), Value::Object(node));
    reply.insert(
        "edit".into(),
        json!({
            "field": field,
            "mode": mode,
            "changed": true,
            "chars_before": current.chars().count(),
            "chars_after": next.chars().count(),
        }),
    );
    Named {
        unset: &[],
        drawn: &kinds::common::drawn::Drawn::default(),
        replaced: &[],
        judged_distinct: None,
        approver_not_drawn: None,
        source_note: None,
        loop_hint: hint,
        search_first: None,
        revision: Some(revision),
        rebuilt: &[],
    }
    .put(&mut reply, &given.session.held_back);
    Answer::data(Value::Object(reply))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_edit_replaces_one_occurrence_or_appends_after_a_blank_line() {
        assert_eq!(
            edited("a b c", "f", Some("b"), "B"),
            Ok(("a B c".to_string(), "replace"))
        );
        assert_eq!(
            edited("first  \n", "f", None, "second"),
            Ok(("first\n\nsecond".to_string(), "append"))
        );
        assert_eq!(
            edited("  ", "f", None, "only"),
            Ok(("only".to_string(), "append"))
        );
        assert!(
            edited("a a", "f", Some("a"), "b")
                .unwrap_err()
                .starts_with("`old` occurs 2 time(s) in `f`")
        );
        assert!(
            edited("a", "f", Some("z"), "b")
                .unwrap_err()
                .ends_with("Check spacing, quotes and dashes against the stored text.")
        );
        assert!(
            edited("a", "f", Some(""), "b")
                .unwrap_err()
                .starts_with("`old` is empty")
        );
    }
}
