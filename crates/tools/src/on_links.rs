//! `create_edge`: one link of any type, written through an ordinary batch with the schema's link checks (detailed
//! design 11).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/query.rs` (`create_edge`), `service.rs`
//! (`resolve_node_type`, kept once in `kinds`' `common/resolve.rs`; `parse_props`, `edge_error`), `writers.rs`
//! (`invalid_pair_detail`; which tool draws which link is read from [`crate::writers`]) and reflow2-core `graph.rs`
//! (`create_edge_unstamped_with`: the ends must exist under the types named). The link's own checks are `graph`'s:
//! an unknown link type, an end missing under the type named, ends of the wrong type, a link from a record to
//! itself its type does not allow, a property naming nothing, and the copy of a record's property written
//! directly. Each is refused in reflow2's words and nothing is written. No kind's rules run here:
//! those `kinds` registers with `graph` run on every link a batch puts, this one included.

use graph::{GraphError, Properties, Reader as _};
use kinds::common::resolve::Unresolved;
use schema::EndMatch;
use serde_json::{Value, json};

use crate::answer::Answer;
use crate::now_refuted;
use crate::served::Given;

/// How many alternatives a refusal lists before it gives the count only (reflow2's `MAX_ALTERNATIVES`).
const MAX_ALTERNATIVES: usize = 12;

/// reflow2's pointer to `describe_schema`, said only while that tool is served: a refusal never points to a tool
/// that is not there.
fn describe_schema_served() -> bool {
    crate::writers::is_served("describe_schema")
}

/// What DOES accept `from_type` → `to_type`, and the tool that draws each: the tail every refusal of a link's
/// write carries (reflow2's `invalid_pair_detail`).
pub fn invalid_pair_detail(from_type: &str, to_type: &str) -> String {
    let pointer = describe_schema_served();
    let q = match schema::the_schema().link_types_between(from_type, to_type) {
        Ok(q) => q,
        Err(inner) => {
            let call = if pointer {
                "\nCall `describe_schema` to list the valid node types."
            } else {
                ""
            };
            return format!("\n\n{inner}{call}");
        }
    };
    let mut s = format!("\n\n{}", q.note);
    if !q.matches.is_empty() {
        s.push_str("\n\nEdge types that accept this pair, the modelled fits first:");
        for m in q.matches.iter().take(MAX_ALTERNATIVES) {
            let basis = if m.is_exact() {
                "exact"
            } else if m.declared_for_this_pair {
                "declared for this pair"
            } else if m.from_match == EndMatch::Exact || m.to_match == EndMatch::Exact {
                "one end named, the other open by design"
            } else {
                "via * on both ends — tolerated, not modelled"
            };
            let tools = crate::writers::edge_type_writers(&m.spec.link_type);
            let how = if tools.is_empty() {
                "draw it with `create_edge`".to_string()
            } else {
                format!(
                    "draw it with {}",
                    tools
                        .iter()
                        .map(|t| format!("`{t}`"))
                        .collect::<Vec<_>>()
                        .join(" or ")
                )
            };
            s.push_str(&format!(
                "\n  {} ({}) — {} -> {} — {how}",
                m.spec.link_type,
                basis,
                m.spec.from.join("|"),
                m.spec.to.join("|")
            ));
            if let Some(h) = &m.spec.hint {
                s.push_str(&format!("\n      {}", h.lines().next().unwrap_or(h)));
            }
        }
        if q.matches.len() > MAX_ALTERNATIVES {
            let more = q.matches.len() - MAX_ALTERNATIVES;
            if pointer {
                s.push_str(&format!("\n  … and {more} more — call `describe_schema`."));
            } else {
                s.push_str(&format!("\n  … and {more} more."));
            }
        }
    }
    if pointer {
        s.push_str("\n\nCall `describe_schema` for the full vocabulary.");
    }
    s
}

/// The type of the record an id names, when the caller did not name it: `kinds`' one copy of reflow2's
/// `resolve_node_type` (owner's word of 2026-12-08). `create_edges` asks it too.
pub(crate) fn resolve(
    batch: &graph::Batch,
    given: Option<&str>,
    id: &str,
    field: &str,
) -> Result<String, Answer> {
    kinds::common::resolve::resolve(batch, given, id, field).map_err(
        |unresolved| match unresolved {
            Unresolved::Refusal(words) => Answer::BadArguments(words),
            Unresolved::Failure(words) => Answer::Failure(words),
        },
    )
}

fn text<'a>(given: &'a Given<'_>, name: &str) -> Option<&'a str> {
    given.args.get(name).and_then(Value::as_str)
}

/// A failure below the schema's checks: the store, a busy design, or a stop.
fn below(e: &GraphError) -> bool {
    matches!(
        e,
        GraphError::Storage(_) | GraphError::Busy { .. } | GraphError::Stopped
    )
}

/// The handler.
pub(crate) fn create_edge(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let (Some(edge_type), Some(from_id), Some(to_id)) = (
        text(given, "edge_type"),
        text(given, "from_id"),
        text(given, "to_id"),
    ) else {
        // The argument check refuses a call without these before the handler runs.
        return Answer::BadArguments(
            "`create_edge` needs `edge_type`, `from_id` and `to_id`.".into(),
        );
    };
    let props: Properties = match given
        .args
        .get("props")
        .or_else(|| given.args.get("properties"))
    {
        None | Some(Value::Null) => Properties::new(),
        Some(v) => match serde_json::from_value(v.clone()) {
            Ok(props) => props,
            Err(e) => return Answer::BadArguments(format!("invalid props object: {e}")),
        },
    };
    let to_type = match resolve(batch, text(given, "to_type"), to_id, "to_type") {
        Ok(t) => t,
        Err(refused) => return refused,
    };
    let from_type = match resolve(batch, text(given, "from_type"), from_id, "from_type") {
        Ok(t) => t,
        Err(refused) => return refused,
    };
    let refused = |e: GraphError| {
        if below(&e) {
            Answer::Failure(e.to_string())
        } else {
            Answer::BadArguments(format!("{e}{}", invalid_pair_detail(&from_type, &to_type)))
        }
    };
    let attacks: Vec<_> = now_refuted::drawn(edge_type, to_id, &props)
        .into_iter()
        .collect();
    let watched = match now_refuted::watch(batch, None, &attacks) {
        Ok(watched) => watched,
        Err(answer) => return answer,
    };
    // Both ends must exist under the types named, after the link's type is known (vocabulary before instance), as
    // reflow2 does: `graph`'s link step checks both, in that order.
    match batch.put_link(edge_type, &from_type, from_id, &to_type, to_id, props) {
        Ok(_) => {}
        // The copy of a record's property is refused on its own, naming what to do instead.
        Err(e @ GraphError::PairedLinkWrittenDirectly { .. }) => {
            return Answer::BadArguments(e.to_string());
        }
        Err(e) => return refused(e),
    }
    let stored = match batch.link(edge_type, from_id, to_id) {
        Ok(Some(link)) => link,
        Ok(None) => graph::Link {
            link_type: edge_type.to_string(),
            from: from_id.to_string(),
            to: to_id.to_string(),
            properties: Properties::new(),
        },
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let mut reply = json!({
        "edge_type": edge_type,
        "from_id": from_id,
        "graph_id": given.design.id,
        "properties": stored.properties,
        "to_id": to_id,
    });
    // An author link that names no agent for one of its roles says so beside reflow2's fields (interface 10,
    // section 11).
    if let Value::Object(out) = &mut reply
        && let Err(e) = crate::who_acted::beside_link(&*batch, &stored, out)
    {
        return Answer::Failure(e.to_string());
    }
    if let Value::Object(out) = &mut reply {
        crate::delivery_standing::on_a_write(&*batch, [&stored], out);
        if let Err(answer) = now_refuted::put(&*batch, &watched, out) {
            return answer;
        }
    }
    Answer::data(reply)
}
