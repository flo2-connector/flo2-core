//! `create_edge`: one link of any type, written through an ordinary batch with the schema's link checks (detailed
//! design 11).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/query.rs` (`create_edge`), `service.rs`
//! (`resolve_node_type`, `parse_props`, `edge_error`), `writers.rs` (`invalid_pair_detail`) and reflow2-core
//! `graph.rs` (`create_edge_unstamped_with`: the ends must exist under the types named). The link's own checks are
//! `graph`'s: an unknown link type, ends of the wrong type, a link from a record to itself its type does not allow,
//! a property naming nothing, and the copy of a record's property written directly. Each is refused in reflow2's
//! words and nothing is written. No kind's rules run here: those `kinds` registers with `graph` run on every link a
//! batch puts, this one included.

use graph::{ById, GraphError, Properties, Reader as _};
use schema::EndMatch;
use serde_json::{Value, json};

use crate::answer::Answer;
use crate::served::Given;

/// How many alternatives a refusal lists before it gives the count only (reflow2's `MAX_ALTERNATIVES`).
const MAX_ALTERNATIVES: usize = 12;

/// Which kept tool draws which link type, from reflow2 0.105.0's `writers.json` (`draws_edge_type`), for the tools
/// flo2-core keeps. A refusal names one only while it is served; otherwise `create_edge` draws the link.
const DRAWN_BY: &[(&str, &[&str])] = &[
    ("authored_by", &["AUTHORED_BY"]),
    ("governed_by", &["GOVERNED_BY"]),
    ("realizes", &["REALIZES"]),
    ("release_includes_all", &["INCLUDES"]),
    (
        "review_relations",
        &[
            "ANTICIPATES",
            "BLOCKS",
            "CAUSES",
            "CONTRADICTS",
            "DEPENDS_ON",
            "DUPLICATES",
            "EVOLVES_INTO",
            "MASKS",
            "MITIGATES",
            "OBSOLETES",
            "RISKS",
            "TRIGGERS",
            "VIOLATES",
        ],
    ),
];

/// The served tools that draw `link_type`, sorted; empty when only `create_edge` does.
fn drawn_by(link_type: &str) -> Vec<&'static str> {
    let mut tools: Vec<&str> = DRAWN_BY
        .iter()
        .filter(|(tool, types)| types.contains(&link_type) && crate::served::find(tool).is_some())
        .map(|(tool, _)| *tool)
        .collect();
    tools.sort_unstable();
    tools
}

/// reflow2's pointer to `describe_schema`, said only while that tool is served: a refusal never points to a tool
/// that is not there.
fn describe_schema_served() -> bool {
    crate::served::find("describe_schema").is_some()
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
            let tools = drawn_by(&m.spec.link_type);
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

/// The type of the record an id names, when the caller did not name it (reflow2's `resolve_node_type`).
fn resolve(
    batch: &graph::Batch,
    given: Option<&str>,
    id: &str,
    field: &str,
) -> Result<String, Answer> {
    if let Some(t) = given {
        return Ok(t.to_string());
    }
    match batch.record_by_id(id) {
        Ok(ById::One(record)) => Ok(record.record_type),
        Ok(ById::Absent) => Err(Answer::BadArguments(format!(
            "no node with id {id:?} exists under any type, so `{field}` cannot be resolved \
             from it. Check the id; if you meant to CREATE this node, use its constructor."
        ))),
        Ok(ById::Several(types)) => Err(Answer::BadArguments(format!(
            "id {id:?} is held by MORE THAN ONE node type ({}). Refusing to guess — pass \
             `{field}` to say which you mean. (Ids are meant to be unique across types by \
             the typed-prefix convention; this one is not.)",
            types.join(", ")
        ))),
        Err(e) => Err(Answer::Failure(e.to_string())),
    }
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
pub fn create_edge(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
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
    // Both ends must exist under the types named: the link's type is checked first (vocabulary before instance),
    // as reflow2 does.
    if schema::the_schema().link_type(edge_type).is_some() {
        for (record_type, id) in [(&from_type, from_id), (&to_type, to_id)] {
            match batch.record(record_type, id) {
                Ok(Some(_)) => {}
                Ok(None) => {
                    return refused(GraphError::DoesNotExist {
                        record_type: Some(record_type.clone()),
                        id: id.to_string(),
                    });
                }
                Err(e) => return refused(e),
            }
        }
    }
    match batch.put_link(edge_type, from_id, to_id, props) {
        Ok(_) => {}
        // The copy of a record's property is refused on its own, naming what to do instead.
        Err(e @ GraphError::PairedLinkWrittenDirectly { .. }) => {
            return Answer::BadArguments(e.to_string());
        }
        Err(e) => return refused(e),
    }
    let stored = match batch.link(edge_type, from_id, to_id) {
        Ok(Some(link)) => link.properties,
        Ok(None) => Properties::new(),
        Err(e) => return Answer::Failure(e.to_string()),
    };
    Answer::data(json!({
        "edge_type": edge_type,
        "from_id": from_id,
        "graph_id": given.design.id,
        "properties": stored,
        "to_id": to_id,
    }))
}
