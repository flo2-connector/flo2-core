//! The handlers whose work is `graph`'s (detailed design 11): `get_node` and `scan_nodes` here; the writes of a
//! record of any type, `create_node` and `create_nodes`, and `delete_node`, in [`records`]; `create_edges` and
//! `delete_edge` in [`links`] (`create_edge` stays in `on_links.rs`, where build 2 put it); `replace_text` in
//! [`text`]; and `design_identity` in [`identity`].
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/query.rs` (`get_node`, `scan_nodes`) and
//! `service.rs` (`ok_read_bounded`, `SCAN_REPLY_RESERVE_CHARS`). `get_node` reads a record by its id, its
//! type found from the id when not given, with every "not there" answer saying which empty it is; with
//! `include_edges` it reads the record's links too ([`crate::links`]), and with `budget_chars` the whole
//! reply is held to that size, the record's prose giving first. `scan_nodes` lists the records of one
//! type, as many as fit, and says what it left out. Each record carries what is worked out when it is read
//! ([`crate::record::decorate`]).
//!
//! reflow2 also gives a read a `loop_hint`. It is not carried: read from the source it now says only that
//! an export file beside the store has moved, and no such file is kept (detailed design 11, "Hints").

use crate::below::Below;
use graph::{ById, Reader, Record};
use schema::names;
use serde_json::{Map, Value, json};
use views::Results;

use crate::answer::Answer;
use crate::answer::budget::{DEFAULT_REPLY_BUDGET_CHARS, bound_reply};
use crate::links::{self as read_links, EdgesError};
use crate::served::GivenOf;

pub mod identity;
pub mod links;
pub mod records;
pub mod text;

/// What a bounded `get_node` says to read the record whole.
const WHOLE: &str = "Read the record whole with get_node and no budget_chars, or a larger one.";

/// The share of `scan_nodes`' budget kept back from the records for the paging fields (reflow2's
/// `SCAN_REPLY_RESERVE_CHARS`).
const SCAN_REPLY_RESERVE_CHARS: usize = 2_000;

/// The rungs of the decomposition ladder, the values `scan_nodes`' `level` may take.
const LEVELS: [&str; 5] = [
    "component",
    "subsystem",
    "system",
    "system_of_systems",
    "enterprise",
];

fn to_usize(n: u64) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX)
}

/// `{node, ...}`, held to `budget_chars` when the caller named one (reflow2's `ok_read_bounded`, without
/// sampling: only prose gives). Omitted, the reply is whole. The members `who_acted` and `as_read` are outside the
/// budget: the record's, `node_said` and its mark, and each link row's are put on once the reply is bounded as reflow2
/// bounds it (interface 10, section 11).
fn bounded(
    mut reply: Value,
    budget_chars: Option<u64>,
    node_said: Option<kinds::common::who_acted::WhoActed>,
    as_read: String,
) -> Value {
    let rows = crate::who_acted::take_off(
        reply.pointer_mut("/edges/items"),
        crate::who_acted::link_key,
        None,
    );
    let mut reply = match budget_chars {
        None => reply,
        Some(budget) => bound_reply(crate::answer::envelope(reply), to_usize(budget), WHOLE),
    };
    crate::who_acted::put_back(
        reply.pointer_mut("/edges/items"),
        crate::who_acted::link_key,
        None,
        rows,
    );
    if let Some(Value::Object(node)) = reply.get_mut("node") {
        node.insert(crate::as_read::ARGUMENT.into(), Value::String(as_read));
        if let Some(said) = node_said {
            node.insert(kinds::common::who_acted::MEMBER.into(), json!(said));
        }
    }
    reply
}

/// The argument and the member that say who a record and each link shown with it was last written for.
const LAST_WRITTEN: &str = "last_written";

/// The reply, with who the record and each link still shown was last written for put beside its properties when `asked`. It
/// is read only then, and is outside the budget, as `who_acted` is (interface 10, section 11).
fn answered<B: Below>(view: &B::View, found: &Record, asked: bool, mut reply: Value) -> Answer {
    let put = |reply: &mut Value| -> Result<(), graph::GraphError> {
        let said = |writer: Option<graph::LastWriter>| {
            let writer = writer.unwrap_or_else(graph::LastWriter::unknown);
            B::last_written(view, &writer).map(|said| json!(said))
        };
        if let Some(node) = reply.get_mut("node").filter(|node| node.is_object()) {
            node[LAST_WRITTEN] = said(view.record_writer(&found.record_type, &found.id)?)?;
        }
        let rows = reply
            .pointer_mut("/edges/items")
            .and_then(Value::as_array_mut);
        for row in rows.into_iter().flatten() {
            let text = |field: &str| row[field].as_str().unwrap_or_default().to_string();
            let (link_type, from, to) = (text("edge_type"), text("from_id"), text("to_id"));
            row[LAST_WRITTEN] = said(view.link_writer(&link_type, &from, &to)?)?;
        }
        Ok(())
    };
    if asked && let Err(e) = put(&mut reply) {
        return Answer::Failure(e.to_string());
    }
    Answer::data(reply)
}

/// The handler of `get_node`.
pub(crate) fn get_node<B: Below>(given: &GivenOf<'_, B>, view: &B::View) -> Answer {
    let id = match given.args.get("id").or_else(|| given.args.get("node_id")) {
        Some(Value::String(id)) => id.clone(),
        _ => return Answer::BadArguments("`get_node` needs `id`.".into()),
    };
    let edges_asked = match read_links::asked(given.args.get("include_edges")) {
        Ok(asked) => asked,
        Err(why) => return Answer::BadArguments(why),
    };
    let node_type = given
        .args
        .get("node_type")
        .and_then(Value::as_str)
        .map(str::to_string);
    let found = match node_type {
        None => match view.record_by_id(&id) {
            Ok(ById::Absent) => {
                let mut reply = json!({
                    "node": Value::Null,
                    "empty_because": format!(
                        "no node with id {id:?} exists under ANY declared type, so this is \
                         \"not in this design\" rather than \"present and blank\". Check \
                         the id, or find it by its words with search_design."
                    ),
                });
                // Asked for links: say there is no `edges` block because there is no record, rather than
                // leave the key out and let its absence read as "no links".
                if edges_asked.is_some() {
                    reply["edges"] = Value::Null;
                }
                return Answer::data(reply);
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
            if schema::the_schema().record_type(&node_type).is_none() {
                return Answer::Refusal(not_a_type(&node_type, "`null`", "no such node"));
            }
            match view.record(&node_type, &id) {
                Ok(Some(record)) => record,
                Ok(None) => {
                    return Answer::data(absent_of_type(
                        view,
                        &node_type,
                        &id,
                        edges_asked.is_some(),
                    ));
                }
                Err(e) => return Answer::Failure(e.to_string()),
            }
        }
    };
    // The record and its links are read with one evaluator, so a claim that both rest on is read once.
    let kept = given.views.kept_of(view);
    let reasoning = match B::reasoning_of(view, Some(&*kept)) {
        Ok(reasoning) => reasoning,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let node = match crate::record::decorate::<B>(
        given.views,
        view,
        Some(&reasoning),
        crate::record::shape(given.design, &found),
        &found,
    ) {
        Ok(node) => Value::Object(node),
        Err(e) => return Answer::Failure(e.to_string()),
    };
    // A question that shows an answer says, beside its properties, when no agent was recorded for it; it is put on
    // once the reply is bounded.
    let node_said = match B::on_record(view, &found) {
        Ok(said) => said,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let as_read = crate::as_read::mark(&found.properties);
    let last_written = given.args.get(LAST_WRITTEN).and_then(Value::as_bool) == Some(true);
    let Some((query, edge_budget)) = edges_asked else {
        let reply = json!({ "node": node });
        let reply = bounded(reply, given.budget_chars, node_said, as_read);
        return answered::<B>(view, &found, last_written, reply);
    };
    // The record is sent whole, as it always is; the links get what is left of the budget, the smaller of
    // their own and the whole reply's.
    let spent_chars = node.to_string().len();
    let edge_budget = given
        .budget_chars
        .map_or(edge_budget, |b| to_usize(b).min(edge_budget));
    match read_links::node_edges::<B>(view, &reasoning, &found, &query, edge_budget, spent_chars) {
        Ok(edges) => {
            let mut reply = json!({ "node": node, "edges": edges });
            // The links read from the text, beside the ones drawn (interface 10, section 11): flo2-core's own field.
            match crate::named_in_text::of_a_record::<B>(given, view, &found) {
                Ok(None) => {}
                Ok(Some(named)) => reply[crate::named_in_text::FIELD] = named,
                Err(words) => return Answer::Failure(words),
            }
            let reply = bounded(reply, given.budget_chars, node_said, as_read);
            answered::<B>(view, &found, last_written, reply)
        }
        Err(EdgesError::Refused(why)) => Answer::Refusal(why),
        Err(EdgesError::Read(e)) => Answer::Failure(e.to_string()),
        Err(EdgesError::Reasoning(e)) => Answer::Failure(e.to_string()),
    }
}

/// The answer to a typed read of an id that type does not hold, naming any other type that does hold it.
/// The refusal of a `node_type` the schema does not declare, worded as reflow2 0.105.0's `get_node` words it:
/// `empty` is what the reply would have been, and `meant` the other fact it would have been taken for.
fn not_a_type(node_type: &str, empty: &str, meant: &str) -> String {
    let schema = schema::the_schema();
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
    format!(
        "`{node_type}` is not a node type in this schema, so {empty} here would mean \"no such TYPE\" \
         rather than \"{meant}\" — and those are different facts.{hint}\n\nKnown node types: {}.\n\nCall \
         `describe_schema` for the full vocabulary.",
        known.join(", ")
    )
}

fn absent_of_type(view: &dyn Reader, node_type: &str, id: &str, edges_asked: bool) -> Value {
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
             id, so this is \"not in this design\" rather than \"present and blank\"{}. \
             Check the id, or find it by its words with search_design.",
            if edges_asked {
                ", and there are no edges to read"
            } else {
                ""
            }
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
    if edges_asked {
        reply.insert("edges".into(), Value::Null);
    }
    Value::Object(reply)
}

/// The handler of `scan_nodes`.
///
/// The records of the type are read as a stream in id order, which is the order reflow2's store scans
/// them in. Without `level`, only the page is read, and `total` is `views`' count of the type: counted once on
/// the first ask and moved forward at each commit (interface 14, section 2), so a page reads as much on a large
/// design as on a small one. A count of keys at each call passed over every key of the type, which the check
/// "reads do not grow with the size of the design" found on 2026-12-07. With `level`, the type is read through
/// and only the page is kept (detailed design 11, choice L4: one of the two counted reads of a whole type; its
/// limit is set by measurement, and is not set yet).
pub(crate) fn scan_nodes<B: Below>(given: &GivenOf<'_, B>, view: &B::View) -> Answer {
    let Some(node_type) = given.args.get("node_type").and_then(Value::as_str) else {
        return Answer::BadArguments("`scan_nodes` needs `node_type`.".into());
    };
    let number = |field: &str| given.args.get(field).and_then(Value::as_u64).map(to_usize);
    let limit = number("limit");
    let brief = given
        .args
        .get("brief")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    // `level` narrows to one rung of the decomposition ladder. Refused on any other type and on an unknown
    // rung, rather than answered with an empty list: "no Components at that level" and "that is not a
    // level" are different facts.
    let level = given.args.get("level").and_then(Value::as_str);
    if let Some(level) = level {
        if node_type != names::record::COMPONENT {
            // The runs of spaces are reflow2 0.105.0's, as its server answers.
            return Answer::Refusal(format!(
                "`level` narrows the decomposition ladder and only `Component`                          \
                 carries one, so it cannot filter `{node_type}`. Drop `level`, or scan                          \
                 `Component`."
            ));
        }
        if !LEVELS.contains(&level) {
            return Answer::Refusal(format!(
                "`{level}` is not a decomposition level. The ladder is: {}.",
                LEVELS.join(" ▸ ")
            ));
        }
    }
    // An unknown type is refused, as reflow2 0.105.0's description of `node_type` says ("an unknown one is
    // refused rather than answered empty"), with `get_node`'s words. Settled on the owner's word of 2026-12-07:
    // reflow2's own code answers it empty (measured that day: `{"node_type": "Epoch"}` answered `total` 0), and
    // the description is served unchanged, so the code is made to keep it (interface 10, section 8). Asked after
    // `level`, so a `level` on an unknown type is refused in reflow2's words.
    if schema::the_schema().record_type(node_type).is_none() {
        return Answer::Refusal(not_a_type(node_type, "an empty list", "none of that type"));
    }
    let wanted = |r: &Record| match level {
        None => true,
        // The schema defaults an unset level to `component`, so a record with no level answers to it.
        Some(level) => {
            r.properties
                .get("level")
                .and_then(graph::Value::as_str)
                .unwrap_or("component")
                == level
        }
    };
    let requested_offset = number("offset").unwrap_or(0);
    // The records' share of the reply budget: the whole reply must fit, so the paging fields are kept back.
    let node_budget = given
        .budget_chars
        .map_or(DEFAULT_REPLY_BUDGET_CHARS, to_usize)
        .saturating_sub(SCAN_REPLY_RESERVE_CHARS);

    // One evaluator for the page. In brief a record says nothing of a line of reasoning, and none is made.
    let kept = given.views.kept_of(view);
    let reasoning = match (!brief)
        .then(|| B::reasoning_of(view, Some(&*kept)))
        .transpose()
    {
        Ok(reasoning) => reasoning,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let mut items: Vec<Value> = Vec::new();
    let mut bytes = 0usize;
    let mut capped_by: Option<&'static str> = None;
    let mut matching = 0usize;
    let records = match view.records_of_type(node_type) {
        Ok(records) => records,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    for record in records {
        let record = match record {
            Ok(record) => record,
            Err(e) => return Answer::Failure(e.to_string()),
        };
        if !wanted(&record) {
            continue;
        }
        let position = matching;
        matching += 1;
        if position < requested_offset || capped_by.is_some() {
            if capped_by.is_some() && level.is_none() {
                break;
            }
            continue;
        }
        // Stop at whichever bound bites first: the caller's `limit`, or the reply budget.
        if limit.is_some_and(|limit| items.len() >= limit) {
            capped_by = Some("limit");
            continue;
        }
        let rendered = if brief {
            crate::record::brief(&record)
        } else {
            crate::record::shape(given.design, &record)
        };
        // Decorated before the size is measured, so the budget counts what goes out.
        let rendered = match crate::record::decorate::<B>(
            given.views,
            view,
            reasoning.as_ref(),
            rendered,
            &record,
        ) {
            Ok(rendered) => Value::Object(rendered),
            Err(e) => return Answer::Failure(e.to_string()),
        };
        let size = rendered.to_string().len();
        // At least one record is always returned, so a record larger than the whole budget is still
        // readable. The comma before it counts too: the budget is the wire's.
        if !items.is_empty() && bytes + size + 1 > node_budget {
            capped_by = Some("size");
            continue;
        }
        bytes += size + 1;
        // In full, a question that shows an answer says when no agent was recorded for it, outside the budget
        // (interface 10, section 11); in brief it shows no answerer, so nothing is said. The mark
        // of a record given whole is put beside it the same way.
        let mut rendered = rendered;
        if !brief && let Value::Object(out) = &mut rendered {
            if let Err(e) = crate::who_acted::beside_record::<B>(view, &record, out) {
                return Answer::Failure(e.to_string());
            }
            let mark = crate::as_read::mark(&record.properties);
            out.insert(crate::as_read::ARGUMENT.into(), Value::String(mark));
        }
        items.push(rendered);
    }
    let total = match level {
        Some(_) => matching,
        None => match given
            .views
            .kept_of(view)
            .count(views::Count::Records(node_type))
        {
            Ok(n) => to_usize(n),
            Err(e) => return Answer::Failure(e.to_string()),
        },
    };
    let offset = requested_offset.min(total);
    let returned = items.len();
    let next = offset + returned;
    Answer::data(json!({
        // `count` keeps its meaning, how many came back in this reply; `total` is how many there are.
        "count": returned,
        "items": items,
        "total": total,
        "offset": offset,
        "returned": returned,
        "omitted": total.saturating_sub(next),
        "next_offset": (next < total).then_some(next),
        "capped_by": capped_by,
        "brief": brief,
    }))
}
