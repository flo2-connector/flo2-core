//! `create_node`, `create_nodes` and `delete_node`: a record of any type the schema declares, written through an
//! ordinary batch with the schema's checks and the owner's word, or deleted with its links (detailed design 11).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/query.rs` (`create_node`, `create_nodes`,
//! `generic_settle`, `delete_node`, `delete_type_from_prefix`), `service.rs` (`split_null_props`, `parse_props`,
//! `node_error`, `NO_NEAR_MATCH_CHECK`, `bulk_result_noting`, `TypedIdReq`) and reflow2-core `graph.rs`
//! (`upsert_node`, `upsert_node_if_unchanged`, `refuse_if_moved`, `remove_properties`, `undeclared_properties`,
//! `delete_node`) and `bulk.rs` (`create_nodes_with`).
//!
//! An id the design holds under the type is revised: what the call sends overwrites, and what it leaves out is
//! kept. A null unsets a property, a required one refused. A settle among the properties is held to the owner's
//! word as the typed tools hold it, read before anything is written (`kinds`' `common/owners_word.rs`), and signed
//! once written. `create_node` keeps what a revise replaced (`kinds`' `common/keep_prior.rs`), says what moved, and
//! with `expected_content_hash` writes only over what the caller read. `create_nodes` writes every item in one
//! batch and goes back to where it started when any item fails, naming every failure.
//!
//! `delete_node` deletes the record of the type named, with every link out of it and into it; the rules `kinds`
//! registers before a record is deleted guard it, so a plan that is not on the record is not lost. With no type,
//! the id's prefix is taken as the type the caller means (`kinds`' `common/resolve.rs`, reflow2's typed-id
//! convention), and the record is deleted only when the one type holding the id is that type; otherwise nothing is
//! deleted and the refusal names what the id holds.
//!
//! Where flo2-core answers differently, each decided:
//!
//! - `delete_node` with a type the id is not held under deletes nothing; reflow2 answers the same
//!   `deleted: false` and has deleted the record's links. An unknown record type is refused in reflow2's own words
//!   ("Unknown node type: X"), where reflow2 answers `deleted: false` (owner's word of 2026-12-11).
//! - `create_nodes` reads a null as `create_node` does, and an item's reply names what it unset; reflow2 stored the
//!   null as a value (owner's word of 2026-12-11).
//! - `create_nodes`' refusal of items the owner's word blocks has no run of spaces in its first line, and says the
//!   items "were refused" when an item names an approver the design does not hold (owner's word of 2026-12-11).
//! - The note on the near-match check does not point to `relation_candidates`, which flo2-core does not keep, and
//!   the loop hint, which names `detect_gaps`, is given only once it is served (interface 10, rule 7).

use crate::below::Below;
use crate::cause_stated;
use graph::Writer;
use graph::{GraphError, Properties, Reader, Reason, Record};
use kinds::common::bulk::{Failure, checked_note, rejected_words};
use kinds::common::drawn::Drawn;
use kinds::common::owners_word::{Unsigned, gate, newly_settles, settles_intent};
use schema::names::record;
use serde_json::{Map, Value, json};

use crate::answer::Answer;
use crate::on_kinds::Named;
use crate::served::GivenOf;

/// How many properties a refusal lists before it gives the count only (reflow2's `MAX_SUGGESTIONS`).
const MAX_SUGGESTIONS: usize = 12;

/// What a generic write says about the near-match check it does not run (reflow2's `NO_NEAR_MATCH_CHECK`, without
/// its last sentence, which points to `relation_candidates`: interface 10, rule 7).
pub(crate) const NO_NEAR_MATCH_CHECK: &str = "NO NEAR-MATCH CHECK RAN: this generic path writes what it is given, so \
     nothing here means \"nothing close\" (by design, so a seed of many alike nodes is never blocked). To check \
     before writing, search_design each item's name (no read checks a whole list at once yet), or write the item \
     through its typed tool (add_requirement, add_decision ...), which runs the check.";

/// `create_node`'s hint, given only while every tool it names is served (`Named::put`).
pub(crate) const LOOP_HINT: &str = "loop: a generic write is still a design change — run detect_gaps (detect-and-ask) when the batch lands";

fn text<'a, B: Below>(given: &'a GivenOf<'_, B>, name: &str) -> Option<&'a str> {
    given.args.get(name).and_then(Value::as_str)
}

/// A failure below the schema's checks: the store, a busy design, or a stop.
fn below(e: &GraphError) -> bool {
    matches!(
        e,
        GraphError::Storage(_) | GraphError::Busy { .. } | GraphError::Stopped
    )
}

/// reflow2's `node_error`: a refused write, then what its type accepts, required first, or, for a type the schema
/// does not declare, the types it does; then the pointer to `describe_schema` while it is served.
pub(crate) fn node_error(record_type: &str, refused: &str) -> String {
    let schema = schema::the_schema();
    let pointer = crate::writers::is_served("describe_schema");
    let detail = match schema.describe_record_type(record_type) {
        Ok(d) => {
            let mut s = format!("\n\n{record_type} accepts:");
            for p in d.spec.properties.iter().take(MAX_SUGGESTIONS) {
                let required = if p.required { " (required)" } else { "" };
                let values = match &p.values {
                    Some(v) => format!(" — one of: {}", v.join(", ")),
                    None => String::new(),
                };
                s.push_str(&format!(
                    "\n  {}: {}{required}{values}",
                    p.name, p.prop_type
                ));
            }
            if d.spec.properties.len() > MAX_SUGGESTIONS {
                let more = d.spec.properties.len() - MAX_SUGGESTIONS;
                if pointer {
                    s.push_str(&format!("\n  … and {more} more — call `describe_schema`."));
                } else {
                    s.push_str(&format!("\n  … and {more} more."));
                }
            }
            s
        }
        Err(_) => {
            let known: Vec<&str> = schema.record_types().collect();
            format!("\n\nKnown node types: {}.", known.join(", "))
        }
    };
    let call = if pointer {
        "\n\nCall `describe_schema` for the full vocabulary."
    } else {
        ""
    };
    format!("{refused}{detail}{call}")
}

/// A call's properties as reflow2's `split_null_props` and `parse_props` read them: each null a property to unset,
/// sorted, and the rest the values to write.
fn split_nulls(props: Option<&Value>) -> Result<(Properties, Vec<String>), String> {
    let values = match props {
        None | Some(Value::Null) => return Ok((Properties::new(), Vec::new())),
        Some(Value::Object(map)) => map,
        Some(other) => {
            return Err(match serde_json::from_value::<Properties>(other.clone()) {
                Err(e) => format!("invalid props object: {e}"),
                Ok(_) => "invalid props object: expected an object".to_string(),
            });
        }
    };
    let mut unset: Vec<String> = values
        .iter()
        .filter(|(_, v)| v.is_null())
        .map(|(k, _)| k.clone())
        .collect();
    unset.sort();
    let kept: Map<String, Value> = values
        .iter()
        .filter(|(_, v)| !v.is_null())
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    serde_json::from_value(Value::Object(kept))
        .map(|set| (set, unset))
        .map_err(|e| format!("invalid props object: {e}"))
}

/// The properties sent that the type does not declare, sorted (reflow2's `undeclared_properties`), read from what
/// the call sent and not from the record, so a caller is not told of what somebody else wrote. None for a type the
/// schema does not declare: the write refuses it. The answers on a defect's cause and on undoing a decision are not named, which the write itself
/// asks for: a caller told so would take it for a slip.
fn undeclared(record_type: &str, set: &Properties) -> Vec<String> {
    let Some(def) = schema::the_schema().record_type(record_type) else {
        return Vec::new();
    };
    set.keys()
        .filter(|k| !def.properties.contains_key(k.as_str()))
        .filter(|k| {
            !matches!(
                (record_type, k.as_str()),
                (record::TEMPORAL_FACT, kinds::root_cause::ROOT_CAUSE)
                    | (
                        record::DECISION,
                        kinds::undoing::IF_UNDONE | graph::MOVES_SCHEMA_TO
                    )
            )
        })
        .cloned()
        .collect()
}

/// The record as stored, `None` for one not there or a type the schema does not declare (the write refuses that).
fn stored(batch: &dyn Reader, record_type: &str, id: &str) -> Result<Option<Record>, GraphError> {
    match batch.record(record_type, id) {
        Err(e) if matches!(e.reason(), Some(Reason::RecordTypeNotKnown(_))) => Ok(None),
        other => other,
    }
}

/// What a record would hold after the write: what it holds, then what is sent, less what is unset.
fn overlaid(prior: Option<&Record>, set: &Properties, unset: &[String]) -> Properties {
    let mut after = prior.map(|p| p.properties.clone()).unwrap_or_default();
    after.extend(set.clone());
    for k in unset {
        after.remove(k);
    }
    after
}

/// The settle a generic write would make, refused in reflow2's words when nobody's name is on it (`generic_settle`
/// and `settles::gate`).
fn owners_word(
    tool: &str,
    record_type: &str,
    id: &str,
    prior: Option<&Record>,
    set: &Properties,
    unset: &[String],
    approver: Option<&str>,
) -> Result<(), String> {
    let after = overlaid(prior, set, unset);
    match newly_settles(record_type, id, prior.map(|p| &p.properties), &after) {
        Some(settle) => gate(
            tool,
            true,
            approver,
            &format!("a settle ({settle})"),
            Unsigned::Refused,
        )
        .map(|_| ()),
        None => Ok(()),
    }
}

/// The compare-and-swap (reflow2's `refuse_if_moved`): the record must still hold what the caller read. Refused in
/// reflow2's words, which `node_error` then completes.
fn unchanged(
    record_type: &str,
    id: &str,
    prior: Option<&Record>,
    expected: &str,
) -> Result<(), String> {
    let Some(prior) = prior else {
        return Err(format!(
            "Validation error on {record_type}.expected_content_hash: refusing the write: '{id}' does not exist, \
             and you passed an expected content hash, which means you read it and it has since been DELETED. \
             Creating it again would undo somebody's removal. Re-read, decide whether it should come back, and \
             write without an expectation if it should."
        ));
    };
    let actual = graph::content_hash(&prior.properties);
    if actual != expected {
        return Err(format!(
            "Validation error on {record_type}.expected_content_hash: refusing the write: '{id}' has changed since \
             you read it. You expected {expected} and it now holds {actual}. Somebody else's work is in there. \
             Re-read the node, merge your change on top of what it says NOW, and write again — this refusal is the \
             only thing standing between that work and a silent overwrite."
        ));
    }
    Ok(())
}

/// Why a finding of a defect may not be written this way: it does not say whether its cause was looked for. The same rule
/// `record_finding` asks, of the record as it would stand (detailed design 6).
fn defect_not_asked(
    record_type: &str,
    prior: Option<&Record>,
    set: &Properties,
    unset: &[String],
) -> Option<String> {
    let after = overlaid(prior, set, unset);
    kinds::root_cause::refused(record_type, prior.map(|p| &p.properties), &after)
}

/// Why a pin's fingerprint may not be written this way: only a declaration takes one (`kinds`' `common/pin.rs`).
fn fingerprint_by_hand(
    record_type: &str,
    id: &str,
    prior: Option<&Record>,
    set: &Properties,
    unset: &[String],
) -> Option<String> {
    let after = overlaid(prior, set, unset);
    kinds::common::pin::fingerprint_by_hand(record_type, id, prior.map(|p| &p.properties), &after)
}

/// Where a finding as it would stand says what a cause is and not whether it was looked for: a question beside the answer
/// (interface 10, section 11, `cause_stated`), asked by the same rule `record_finding` asks it by.
fn cause_said(
    record_type: &str,
    prior: Option<&Record>,
    set: &Properties,
    unset: &[String],
) -> Option<String> {
    let after = overlaid(prior, set, unset);
    kinds::root_cause::cause_said(record_type, prior.map(|p| &p.properties), &after)
}

/// Write `set` onto the record and unset `unset`, as reflow2's `upsert_node` then `remove_properties` do. Answers
/// the record as it now stands.
fn write<B: Below>(
    batch: &mut dyn Writer,
    record_type: &str,
    id: &str,
    set: Properties,
    unset: &[String],
) -> Result<Record, GraphError> {
    B::revise_or_create(batch, record_type, id, set)?;
    if !unset.is_empty() {
        batch.change_record(record_type, id, Properties::new(), unset)?;
    }
    batch.record(record_type, id)?.ok_or_else(|| {
        batch.refusal(Reason::DoesNotExist {
            record_type: Some(record_type.to_string()),
            id: id.to_string(),
        })
    })
}

/// The owner's signature on a record whose stored values settle intent, when an approver is named.
fn sign<B: Below>(
    batch: &mut dyn Writer,
    record: &Record,
    approver: Option<&str>,
    acted_at: Option<&str>,
) -> Result<(), Answer> {
    if !settles_intent(&record.record_type, &record.properties) {
        return Ok(());
    }
    match B::sign_as_approver(batch, &record.record_type, &record.id, approver, acted_at) {
        Ok(Ok(())) => Ok(()),
        Ok(Err(words)) => Err(Answer::Refusal(words)),
        Err(e) if below(&e) => Err(Answer::Failure(e.to_string())),
        Err(e) => Err(Answer::Refusal(e.to_string())),
    }
}

/// The handler of `create_node`.
pub(crate) fn create_node<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let (Some(record_type), Some(id)) = (text(given, "node_type"), text(given, "id")) else {
        // The argument check refuses a call without these before the handler runs.
        return Answer::BadArguments("`create_node` needs `node_type` and `id`.".into());
    };
    let props = given
        .args
        .get("props")
        .or_else(|| given.args.get("properties"));
    let (set, unset) = match split_nulls(props) {
        Ok(split) => split,
        Err(words) => return Answer::BadArguments(words),
    };
    let approver = text(given, "approver");
    let undeclared = undeclared(record_type, &set);
    let prior = match stored(batch, record_type, id) {
        Ok(prior) => prior,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    match B::approver_must_exist(&*batch, approver, "create_node") {
        Ok(Ok(())) => {}
        Ok(Err(words)) => return Answer::Refusal(words),
        Err(e) => return Answer::Failure(e.to_string()),
    }
    if let Err(words) = owners_word(
        "create_node",
        record_type,
        id,
        prior.as_ref(),
        &set,
        &unset,
        approver,
    ) {
        return Answer::Refusal(words);
    }
    if let Some(words) = defect_not_asked(record_type, prior.as_ref(), &set, &unset) {
        return Answer::Refusal(words);
    }
    if let Some(words) = fingerprint_by_hand(record_type, id, prior.as_ref(), &set, &unset) {
        return Answer::Refusal(words);
    }
    let said = cause_said(record_type, prior.as_ref(), &set, &unset).map(|words| (id, words));
    if let Some(expected) = text(given, "expected_content_hash")
        && let Err(words) = unchanged(record_type, id, prior.as_ref(), expected)
    {
        return Answer::BadArguments(node_error(record_type, &words));
    }
    let record = match write::<B>(batch, record_type, id, set, &unset) {
        Ok(record) => record,
        Err(e) if below(&e) => return Answer::Failure(e.to_string()),
        Err(e) => return Answer::BadArguments(node_error(record_type, &e.to_string())),
    };
    let acted_at = text(given, "acted_at");
    if let Err(answer) = sign::<B>(batch, &record, approver, acted_at) {
        return answer;
    }
    // The day the person acted is kept on the record, with the move of its status.
    let record = match (approver, acted_at) {
        (Some(_), Some(_)) => match batch.record(record_type, id) {
            Ok(now) => now.unwrap_or(record),
            Err(e) => return Answer::Failure(e.to_string()),
        },
        _ => record,
    };
    let revision = match &prior {
        Some(prior) => {
            let kept = B::preserve_prior(batch, prior, &record.properties)
                .and_then(|()| B::revision_of(&*batch, prior, &record.properties));
            match kept {
                Ok(revision) => Some(revision),
                Err(e) => return Answer::Failure(e.to_string()),
            }
        }
        None => None,
    };
    let mut reply = crate::record::shape(given.design, &record);
    // A question written with an answer says, beside its properties, when no agent was recorded for the answer
    // (interface 10, section 11).
    if let Err(e) = crate::who_acted::beside_record::<B>(&*batch, &record, &mut reply) {
        return Answer::Failure(e.to_string());
    }
    if !undeclared.is_empty() {
        reply.insert("undeclared".into(), json!(undeclared));
    }
    reply.insert("near_match_check".into(), json!(NO_NEAR_MATCH_CHECK));
    Named {
        unset: &unset,
        drawn: &Drawn::default(),
        replaced: &[],
        judged_distinct: None,
        approver_not_drawn: None,
        source_note: None,
        loop_hint: LOOP_HINT,
        search_first: None,
        revision,
        rebuilt: &[],
    }
    .put(&mut reply, &given.session.held_back);
    if let Some(field) = cause_stated::field(said.as_slice()) {
        reply.insert(cause_stated::FIELD.into(), field);
    }
    Answer::data(Value::Object(reply))
}

/// One item of `create_nodes`, as the argument check let it through.
struct Item {
    record_type: String,
    id: String,
    set: Properties,
    unset: Vec<String>,
    approver: Option<String>,
    acted_at: Option<String>,
}

fn items<B: Below>(given: &GivenOf<'_, B>) -> Result<Vec<Item>, String> {
    let Some(Value::Array(nodes)) = given.args.get("nodes") else {
        // The argument check refuses a call without them before the handler runs.
        return Err("`create_nodes` needs `nodes`.".into());
    };
    let mut out = Vec::with_capacity(nodes.len());
    for node in nodes {
        let field = |name: &str| node.get(name).and_then(Value::as_str).map(str::to_string);
        let (Some(record_type), Some(id)) = (field("node_type"), field("id")) else {
            return Err("each item of `nodes` needs `node_type` and `id`.".into());
        };
        let (set, unset) = split_nulls(node.get("props").or_else(|| node.get("properties")))?;
        out.push(Item {
            record_type,
            id,
            set,
            unset,
            approver: field("approver"),
            acted_at: field("acted_at"),
        });
    }
    Ok(out)
}

/// The owner's word on every item, read against the design as the call found it, every refusal named (reflow2's
/// pre-check in `create_nodes`). With none refused, the findings that say what a cause is and not whether it was looked for.
fn every_items_word<'a, B: Below>(
    batch: &dyn Writer,
    items: &'a [Item],
) -> Result<Result<Vec<cause_stated::Said<'a>>, String>, GraphError> {
    let mut refusals = Vec::new();
    let mut said = Vec::new();
    let (mut nobody_there, mut refused_outright) = (false, false);
    for (i, item) in items.iter().enumerate() {
        if let Err(words) = B::approver_must_exist(batch, item.approver.as_deref(), "create_nodes")?
        {
            nobody_there = true;
            refusals.push(format!("nodes[{i}]: {words}"));
            continue;
        }
        let prior = stored(batch, &item.record_type, &item.id)?;
        if let Err(words) = owners_word(
            "create_nodes",
            &item.record_type,
            &item.id,
            prior.as_ref(),
            &item.set,
            &item.unset,
            item.approver.as_deref(),
        ) {
            refusals.push(format!("nodes[{i}]: {words}"));
        }
        if let Some(words) =
            defect_not_asked(&item.record_type, prior.as_ref(), &item.set, &item.unset)
        {
            refused_outright = true;
            refusals.push(format!("nodes[{i}]: {words}"));
        }
        if let Some(words) = fingerprint_by_hand(
            &item.record_type,
            &item.id,
            prior.as_ref(),
            &item.set,
            &item.unset,
        ) {
            refused_outright = true;
            refusals.push(format!("nodes[{i}]: {words}"));
        }
        if let Some(words) = cause_said(&item.record_type, prior.as_ref(), &item.set, &item.unset) {
            said.push((item.id.as_str(), words));
        }
    }
    if refusals.is_empty() {
        return Ok(Ok(said));
    }
    let heading = if nobody_there || refused_outright {
        "were refused"
    } else {
        "would settle intent with nobody's name on them"
    };
    Ok(Err(format!(
        "{} item(s) {heading}, and NOTHING was written:\n  - {}",
        refusals.len(),
        refusals.join("\n  - ")
    )))
}

/// The handler of `create_nodes`.
pub(crate) fn create_nodes<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let items = match items(given) {
        Ok(items) => items,
        Err(words) => return Answer::BadArguments(words),
    };
    let check_only = given
        .args
        .get("check_only")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let said = match every_items_word::<B>(batch, &items) {
        Ok(Ok(said)) => said,
        Ok(Err(words)) => return Answer::Refusal(words),
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let start = batch.mark();
    let mut written = Vec::with_capacity(items.len());
    let mut failures = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let mark = batch.mark();
        match write::<B>(
            batch,
            &item.record_type,
            &item.id,
            item.set.clone(),
            &item.unset,
        ) {
            Ok(record) => written.push((record, item)),
            Err(e) if below(&e) => return Answer::Failure(e.to_string()),
            Err(e) => {
                batch.go_back(&mark);
                failures.push(Failure {
                    index,
                    id: item.id.clone(),
                    error: e.to_string(),
                });
            }
        }
    }
    if check_only {
        batch.go_back(&start);
        return Answer::data(json!({
            "check_only": true,
            "applied": false,
            "checked": written.len() + failures.len(),
            "would_apply": failures.is_empty(),
            "failures": failures,
            "note": checked_note(&failures),
            "near_match_check": NO_NEAR_MATCH_CHECK,
        }));
    }
    if !failures.is_empty() {
        batch.go_back(&start);
        return Answer::BadArguments(rejected_words(&failures));
    }
    let mut replies = Vec::with_capacity(written.len());
    for (record, item) in &written {
        // Signed as the record stands once the whole batch is written, as reflow2 reads it after its commit.
        let stands = match batch.record(&record.record_type, &record.id) {
            Ok(Some(now)) => now,
            Ok(None) => record.clone(),
            Err(e) => return Answer::Failure(e.to_string()),
        };
        if let Err(answer) = sign::<B>(
            batch,
            &stands,
            item.approver.as_deref(),
            item.acted_at.as_deref(),
        ) {
            return answer;
        }
        let mut reply = crate::record::shape(given.design, record);
        if let Err(e) = crate::who_acted::beside_record::<B>(&*batch, record, &mut reply) {
            return Answer::Failure(e.to_string());
        }
        if !item.unset.is_empty() {
            reply.insert("unset".into(), json!(item.unset));
        }
        replies.push(Value::Object(reply));
    }
    let mut reply = json!({
        "applied": true,
        "written": replies.len(),
        "items": replies,
        "near_match_check": NO_NEAR_MATCH_CHECK,
    });
    if let Some(field) = cause_stated::field(&said) {
        reply[cause_stated::FIELD] = field;
    }
    Answer::data(reply)
}

/// The type `delete_node` deletes when none is passed: the one type holding `id`, and only when it is the type its
/// prefix names by convention; `None` when no record holds the id. Every other case is refused, naming what the id
/// holds and the way through (reflow2's `delete_type_from_prefix`, with its words).
fn type_from_prefix(batch: &dyn Reader, id: &str) -> Result<Option<String>, Answer> {
    let failed = |e: GraphError| Answer::Failure(e.to_string());
    let held = match batch.record_by_id(id).map_err(failed)? {
        graph::ById::Absent => return Ok(None),
        graph::ById::One(record) => record.record_type,
        graph::ById::Several(types) => {
            return Err(Answer::BadArguments(format!(
                "{id:?} is held by MORE THAN ONE node type ({}), so a bare id cannot say which to delete. Nothing \
                 was deleted. Pass node_type to name the one you mean.",
                types.join(", ")
            )));
        }
    };
    let links = batch.links_out(id, None).map_err(failed)?.count()
        + batch.links_in(id, None).map_err(failed)?.count();
    let refused = match kinds::common::resolve::type_named_by_prefix(id) {
        Some((_, Some(named))) if named == held => return Ok(Some(held)),
        Some((prefix, Some(named))) => format!(
            "{id:?} is a {held} with {links} edge(s), but its prefix `{prefix}:` names a {named} by convention, so \
             the id does not say you mean this {held}. Nothing was deleted. If you do, pass node_type: \"{held}\"."
        ),
        Some((prefix, None)) => format!(
            "{id:?} is a {held} with {links} edge(s), and its prefix `{prefix}:` names no type by convention, so \
             the id does not say which type you mean to delete. Nothing was deleted. To delete it, pass node_type: \
             \"{held}\"."
        ),
        None => format!(
            "{id:?} is a {held} with {links} edge(s), and it has no `<prefix>:` naming a type, so the id does not \
             say which type you mean to delete. Nothing was deleted. To delete it, pass node_type: \"{held}\"."
        ),
    };
    Err(Answer::BadArguments(refused))
}

/// The handler of `delete_node`.
pub(crate) fn delete_node<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let Some(id) = text(given, "id") else {
        // The argument check refuses a call without it before the handler runs.
        return Answer::BadArguments("`delete_node` needs `id`.".into());
    };
    let deleted =
        |batch: &mut B::Batch, record_type: &str| match batch.delete_record(record_type, id) {
            Ok(deleted) => Ok(deleted),
            Err(e) if below(&e) || matches!(e, GraphError::RuleFailed { .. }) => {
                Err(Answer::Failure(e.to_string()))
            }
            Err(e) => Err(Answer::BadArguments(e.to_string())),
        };
    if let Some(record_type) = text(given, "node_type") {
        return match deleted(batch, record_type) {
            Ok(deleted) => Answer::data(json!({ "deleted": deleted })),
            Err(answer) => answer,
        };
    }
    // The type left out: the id's prefix is the caller's stated type, and the one type holding the id must be it.
    let record_type = match type_from_prefix(batch, id) {
        Ok(Some(t)) => t,
        // Nothing holds the id: reported, not refused, as with a type.
        Ok(None) => return Answer::data(json!({ "deleted": false })),
        Err(answer) => return answer,
    };
    match deleted(batch, &record_type) {
        Ok(deleted) => Answer::data(json!({ "deleted": deleted, "node_type": record_type })),
        Err(answer) => answer,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_null_is_a_property_to_unset_and_the_rest_are_values() {
        let (set, unset) = split_nulls(Some(&json!({"b": null, "name": "N", "a": null}))).unwrap();
        assert_eq!(unset, ["a", "b"]);
        assert_eq!(set.len(), 1);
        assert_eq!(set["name"].as_str(), Some("N"));
        assert!(split_nulls(None).unwrap().0.is_empty());
        assert!(split_nulls(Some(&Value::Null)).unwrap().1.is_empty());
        assert!(
            split_nulls(Some(&json!("name")))
                .unwrap_err()
                .starts_with("invalid props object: ")
        );
    }

    #[test]
    fn a_refused_write_names_what_its_type_accepts_or_the_types_there_are() {
        let words = node_error(
            "Actor",
            "Validation error on Actor.name: required property is missing",
        );
        assert!(words.starts_with(
            "Validation error on Actor.name: required property is missing\n\nActor accepts:\n  name: string \
             (required)"
        ));
        let unknown = node_error("Gizmo", "Unknown node type: Gizmo");
        assert!(unknown.starts_with("Unknown node type: Gizmo\n\nKnown node types: Actor, "));
    }

    #[test]
    fn only_the_properties_a_type_does_not_declare_are_undeclared() {
        let (set, _) = split_nulls(Some(&json!({"name": "N", "colour": "red"}))).unwrap();
        assert_eq!(undeclared("Actor", &set), ["colour"]);
        assert!(undeclared("Gizmo", &set).is_empty());
        let (set, _) = split_nulls(Some(&json!({"root_cause": "{}", "colour": "red"}))).unwrap();
        assert_eq!(undeclared("TemporalFact", &set), ["colour"]);
        assert_eq!(undeclared("Actor", &set), ["colour", "root_cause"]);
    }
}
