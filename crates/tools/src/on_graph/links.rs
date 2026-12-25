//! `create_edges` and `delete_edge`: links of any type, written or deleted through an ordinary batch with the
//! schema's link checks and the rules `kinds` registers (detailed design 11).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/query.rs` (`create_edges`, `delete_edge`), `service.rs`
//! (`CreateEdgesReq`, `EdgeSpecReq`, `DeleteEdgeReq`, `bulk_result`, `bulk_result_refuting`), `dto.rs` (`EdgeDto`)
//! and reflow2-core `bulk.rs` (`create_edges_with`, `atomic`), `twins.rs` (`twin_edge_refusal`) and `graph.rs`
//! (`delete_edge`).
//!
//! `create_edges` works out the types of each item's ends first, as `create_edge` does, and refuses the call at the
//! first it cannot. It then names every item that would put a property's copy out of step before writing any, and
//! writes the rest in one batch: every item is tried, every failure named, and the batch goes back to where it
//! started when any failed or the call asked only to check. Each link is checked by the schema and by the rules
//! `kinds` registers, as `create_edge`'s is; no typed tool's own checks run (`draw_edges` runs those). A link
//! written again takes the properties sent, as `graph` puts it.
//!
//! `delete_edge` deletes one link by its type and ends. `graph` refuses the copy of a property that still names its
//! far end, and the rules `kinds` registers guard the rest: a signature is withdrawn only by its signer, and a plan
//! that is not on the record is not lost. A link that is not there is `deleted: false`.
//!
//! Where flo2-core answers differently, each decided:
//!
//! - An unknown link type is refused in reflow2's own words ("Unknown edge type: X"), where reflow2's `delete_edge`
//!   answers `deleted: false` (owner's word of 2026-12-11).
//! - A link that is not there is `deleted: false` before any rule is asked, as `graph` deletes (interface 3); reflow2
//!   asks its plan and signature checks first, so it can refuse to delete a link it does not hold.

use graph::{Batch, GraphError, Properties, Reader as _};
use kinds::common::bulk::{Failure, checked_note, rejected_words};
use serde_json::{Value, json};

use crate::answer::Answer;
use crate::now_refuted;
use crate::on_links::resolve;
use crate::served::Given;

fn text<'a>(given: &'a Given<'_>, name: &str) -> Option<&'a str> {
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

/// One item of `create_edges`, as the argument check let it through (reflow2's `EdgeSpecReq`).
struct Item {
    edge_type: String,
    from_type: Option<String>,
    from_id: String,
    to_type: Option<String>,
    to_id: String,
    props: Properties,
}

impl Item {
    /// How a failure names the item (reflow2's `create_edges_with`).
    fn named(&self) -> String {
        format!("{} {} -> {}", self.edge_type, self.from_id, self.to_id)
    }
}

fn items(given: &Given<'_>) -> Result<Vec<Item>, String> {
    let Some(Value::Array(edges)) = given.args.get("edges") else {
        // The argument check refuses a call without them before the handler runs.
        return Err("`create_edges` needs `edges`.".into());
    };
    let mut out = Vec::with_capacity(edges.len());
    for edge in edges {
        let field = |name: &str| edge.get(name).and_then(Value::as_str).map(str::to_string);
        let (Some(edge_type), Some(from_id), Some(to_id)) =
            (field("edge_type"), field("from_id"), field("to_id"))
        else {
            return Err("each item of `edges` needs `edge_type`, `from_id` and `to_id`.".into());
        };
        let props = match edge.get("props").or_else(|| edge.get("properties")) {
            None | Some(Value::Null) => Properties::new(),
            Some(v) => serde_json::from_value(v.clone())
                .map_err(|e| format!("invalid props object: {e}"))?,
        };
        out.push(Item {
            edge_type,
            from_type: field("from_type"),
            from_id,
            to_type: field("to_type"),
            to_id,
            props,
        });
    }
    Ok(out)
}

/// Every item that would put a property's copy out of step, read against the design as the call found it, each
/// named (reflow2's pre-check in `create_edges`, over `twin_edge_refusal`).
fn out_of_step(batch: &Batch, items: &[Item]) -> Result<Option<String>, Answer> {
    let mut refusals = Vec::new();
    for (i, item) in items.iter().enumerate() {
        match batch.paired_link_refusal(&item.edge_type, &item.from_id, &item.to_id) {
            Ok(Some(why)) => refusals.push(format!("edges[{i}]: {why}")),
            Ok(None) => {}
            Err(e) if below(&e) => return Err(Answer::Failure(e.to_string())),
            // An id `graph` cannot hold: the item's own write names it.
            Err(_) => {}
        }
    }
    if refusals.is_empty() {
        return Ok(None);
    }
    Ok(Some(format!(
        "{} edge(s) would put a relation stored twice out of step, and NOTHING was written:\n  - {}",
        refusals.len(),
        refusals.join("\n  - ")
    )))
}

/// A link as a reply gives it (reflow2's `EdgeDto`), with `who_acted` beside reflow2's fields on an author link that
/// names no agent for one of its roles (interface 10, section 11).
fn shaped(given: &Given<'_>, reader: &Batch, link: graph::Link) -> Result<Value, GraphError> {
    let mut out = serde_json::Map::new();
    out.insert("edge_type".into(), json!(link.link_type));
    out.insert("from_id".into(), json!(link.from));
    out.insert("graph_id".into(), json!(given.design.id));
    out.insert("properties".into(), json!(link.properties));
    out.insert("to_id".into(), json!(link.to));
    crate::who_acted::beside_link(reader, &link, &mut out)?;
    Ok(Value::Object(out))
}

/// The handler of `create_edges`.
pub(crate) fn create_edges(given: &Given<'_>, batch: &mut Batch) -> Answer {
    let items = match items(given) {
        Ok(items) => items,
        Err(words) => return Answer::BadArguments(words),
    };
    let check_only = given
        .args
        .get("check_only")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    // Each item's ends, the start's type then the end's, in the order given: the first that cannot be worked out
    // refuses the call, before anything else is read.
    let mut ends = Vec::with_capacity(items.len());
    for item in &items {
        let from_type = match resolve(batch, item.from_type.as_deref(), &item.from_id, "from_type")
        {
            Ok(t) => t,
            Err(refused) => return refused,
        };
        let to_type = match resolve(batch, item.to_type.as_deref(), &item.to_id, "to_type") {
            Ok(t) => t,
            Err(refused) => return refused,
        };
        ends.push((from_type, to_type));
    }
    match out_of_step(batch, &items) {
        Ok(None) => {}
        Ok(Some(words)) => return Answer::BadArguments(words),
        Err(answer) => return answer,
    }
    let attacks: Vec<_> = items
        .iter()
        .filter_map(|item| now_refuted::drawn(&item.edge_type, &item.to_id, &item.props))
        .collect();
    let watched = match now_refuted::watch(batch, None, &attacks) {
        Ok(watched) => watched,
        Err(answer) => return answer,
    };
    let start = batch.mark();
    let mut written = Vec::with_capacity(items.len());
    let mut failures = Vec::new();
    for (index, (item, (from_type, to_type))) in items.iter().zip(&ends).enumerate() {
        let mark = batch.mark();
        let put = batch.put_link(
            &item.edge_type,
            from_type,
            &item.from_id,
            to_type,
            &item.to_id,
            item.props.clone(),
        );
        match put.and_then(|_| batch.link(&item.edge_type, &item.from_id, &item.to_id)) {
            Ok(Some(link)) => written.push(link),
            Ok(None) => {
                return Answer::Failure(format!("{} was put and does not read back", item.named()));
            }
            Err(e) if below(&e) => return Answer::Failure(e.to_string()),
            Err(e) => {
                batch.go_back(&mark);
                failures.push(Failure {
                    index,
                    id: item.named(),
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
        }));
    }
    if !failures.is_empty() {
        batch.go_back(&start);
        return Answer::BadArguments(rejected_words(&failures));
    }
    let mut not_said = serde_json::Map::new();
    crate::delivery_standing::on_a_write(&*batch, written.iter(), &mut not_said);
    let items: Vec<Value> = match written
        .into_iter()
        .map(|l| shaped(given, &*batch, l))
        .collect()
    {
        Ok(items) => items,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let mut reply = serde_json::Map::new();
    reply.insert("applied".into(), true.into());
    reply.insert("written".into(), items.len().into());
    reply.insert("items".into(), items.into());
    reply.append(&mut not_said);
    if let Err(answer) = now_refuted::put(&*batch, &watched, &mut reply) {
        return answer;
    }
    Answer::data(Value::Object(reply))
}

/// The handler of `delete_edge`.
pub(crate) fn delete_edge(given: &Given<'_>, batch: &mut Batch) -> Answer {
    let (Some(edge_type), Some(from_id), Some(to_id)) = (
        text(given, "edge_type"),
        text(given, "from_id"),
        text(given, "to_id"),
    ) else {
        // The argument check refuses a call without these before the handler runs.
        return Answer::BadArguments(
            "`delete_edge` needs `edge_type`, `from_id` and `to_id`.".into(),
        );
    };
    match batch.delete_link(edge_type, from_id, to_id) {
        Ok(deleted) => Answer::data(json!({ "deleted": deleted })),
        Err(e) if below(&e) => Answer::Failure(e.to_string()),
        Err(e) => Answer::BadArguments(e.to_string()),
    }
}
