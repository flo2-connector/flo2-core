//! The handlers whose work is `graph`'s (detailed design 11). Build 1 of 8: `get_node`.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/query.rs` (`get_node`): a record by its
//! id, its type found from the id when not given, and every "not there" answer saying which empty it
//! is. A record's links (`include_edges`) and a reply held to a size (`budget_chars`) come with build 3
//! of 8, "reading a real design as reflow2 reads it"; asked for now, they are refused in plain words.

use graph::{ById, Reader as _};
use serde_json::{Map, Value, json};

use crate::answer::Answer;
use crate::served::Given;

/// The handler.
pub fn get_node(given: &Given<'_>, view: &graph::View) -> Answer {
    let id = match given.args.get("id").or_else(|| given.args.get("node_id")) {
        Some(Value::String(id)) => id.clone(),
        _ => return Answer::BadArguments("`get_node` needs `id`.".into()),
    };
    if let Some(edges) = given.args.get("include_edges")
        && !matches!(edges, Value::Null | Value::Bool(false))
    {
        return Answer::Refusal(
            "`get_node` was asked for `include_edges`, which this build of flo2-core does not carry yet: a \
             record's links come with build 3 of 8. Call it again without `include_edges`. Nothing was read."
                .into(),
        );
    }
    let node_type = given
        .args
        .get("node_type")
        .and_then(Value::as_str)
        .map(str::to_string);
    let found = match node_type {
        None => match view.record_by_id(&id) {
            Ok(ById::Absent) => {
                return Answer::data(json!({
                    "node": Value::Null,
                    "empty_because": format!(
                        "no node with id {id:?} exists under ANY declared type, so this is \
                         \"not in this design\" rather than \"present and blank\". Check \
                         the id, or find it by its words with search_design."
                    ),
                }));
            }
            Ok(ById::One(record)) => record,
            Ok(ById::Several(types)) => {
                return Answer::Refusal(format!(
                    "id {id:?} is held by MORE THAN ONE node type ({}). Refusing to \
                     guess — pass `node_type` to say which you mean. (Ids are meant \
                     to be unique across types by the typed-prefix convention; this \
                     one is not.)",
                    types.join(", ")
                ));
            }
            Err(e) => return Answer::Failure(e.to_string()),
        },
        Some(node_type) => {
            let schema = schema::the_schema();
            if schema.record_type(&node_type).is_none() {
                let known: Vec<&str> = schema.record_types().collect();
                let asked = node_type.to_ascii_lowercase();
                let near: Vec<&str> = known
                    .iter()
                    .copied()
                    .filter(|n| {
                        let n = n.to_ascii_lowercase();
                        !asked.is_empty() && (n.contains(&asked) || asked.contains(&n))
                    })
                    .collect();
                let hint = if near.is_empty() {
                    String::new()
                } else {
                    format!(" Did you mean {}?", near.join(" or "))
                };
                return Answer::Refusal(format!(
                    "`{node_type}` is not a node type in this schema, so `null` here would mean \"no \
                     such TYPE\" rather than \"no such node\" — and those are different facts.\
                     {hint}\n\nKnown node types: {}.\n\nCall `describe_schema` for the full \
                     vocabulary.",
                    known.join(", ")
                ));
            }
            match view.record(&node_type, &id) {
                Ok(Some(record)) => record,
                Ok(None) => return Answer::data(absent_of_type(view, &node_type, &id)),
                Err(e) => return Answer::Failure(e.to_string()),
            }
        }
    };
    let mut node = crate::record::shape(given.design, &found);
    match kinds::decision::discontinued(given.views, view, &found.id) {
        Ok(withdrawn) => {
            node.insert("discontinued".into(), Value::Bool(withdrawn));
        }
        Err(e) => return Answer::Failure(e.to_string()),
    }
    let reply = json!({ "node": Value::Object(node) });
    if let Some(budget) = given.budget_chars
        && reply.to_string().chars().count() as u64 > budget
    {
        return Answer::Refusal(format!(
            "`get_node` was given `budget_chars` {budget}, and the record is larger: holding a record to a \
             size comes with build 3 of 8. Call it again without `budget_chars`, or with a larger one. \
             Nothing was cut."
        ));
    }
    Answer::data(reply)
}

fn absent_of_type(view: &graph::View, node_type: &str, id: &str) -> Value {
    let elsewhere: Vec<String> = match view.record_by_id(id) {
        Ok(ById::One(r)) => vec![r.record_type],
        Ok(ById::Several(types)) => types,
        _ => Vec::new(),
    }
    .into_iter()
    .filter(|t| t != node_type)
    .collect();
    let because = if elsewhere.is_empty() {
        format!(
            "no {node_type} with id {id:?} exists, and no node of any other type holds that \
             id, so this is \"not in this design\" rather than \"present and blank\". \
             Check the id, or find it by its words with search_design."
        )
    } else {
        format!(
            "no {node_type} with id {id:?} exists, but that id IS held as {}. Read it \
             without `node_type`, or with that type.",
            elsewhere.join(" and ")
        )
    };
    let mut reply = Map::new();
    reply.insert("node".into(), Value::Null);
    reply.insert("empty_because".into(), Value::String(because));
    Value::Object(reply)
}
