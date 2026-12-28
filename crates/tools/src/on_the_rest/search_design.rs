//! `search_design`: find the design's records by what they say (detailed design 11, section 2, `on_the_rest.rs`;
//! interface 15).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/query.rs` (`search_design`, `held_search`),
//! `crates/reflow2-core/src/search.rs` (`SearchHit`, `LinkedRecord`, `EXCERPT_CHARS`, `excerpt_of`, the hit's
//! fields as `search_design` fills them) and `crates/reflow2-mcp/src/service/tracked.rs` (`TRACKED_ON_A_REGISTRY`).
//! `search` gives each hit's id, type, score, record and linked records; this handler shapes the rest of what
//! reflow2's hit carries, with `kinds` where a field is a kind's rule: a claim's age and what overturned it, the
//! record a failed route was a route to, and the design a reference stands for (detailed design 5, choice T6).
//!
//! It searches one design, and names beside the answer the pinned designs it did not look in, on every search, as
//! reflow2 names them (`not_searched`, from `hub`; interface 8, rule 9; build 8, step 2). A search of a hub's members
//! (interface 15, rule 7; since build 8, step 3), and one of a local design and the designs it pins, from their export
//! files (`tracked_designs`; since step 12), are `callpath`'s and `hub`'s: this handler answers for each design, and
//! `hub` puts the hits in one list.

use crate::below::Below;
use graph::Reader;
use serde_json::{Map, Value, json};

use crate::answer::Answer;
use crate::answer::budget::{DEFAULT_REPLY_BUDGET_CHARS, bound_reply_rows_first};
use crate::served::{Files, Folders, GivenOf};

/// How long an excerpt may be, in characters, its mark of a cut included (reflow2's `EXCERPT_CHARS`).
pub(crate) const EXCERPT_CHARS: usize = 160;

/// Where a nameless record's excerpt is read from first, before its type's full-text properties (reflow2's
/// `EXCERPT_FIELDS`).
const EXCERPT_FIELDS: [&str; 5] = ["title", "statement", "question", "summary", "description"];

/// How many hits a search answers when the call names no limit (reflow2's default).
const DEFAULT_LIMIT: usize = 10;

/// What a held search reply says to do instead (reflow2's `held_search`).
const HELD: &str = "raise `budget_chars`, lower `limit`, or narrow the query or `node_type`";

/// The note when `tracked_designs` is asked of a design that pins others where no path is opened, which is every
/// hosted call: a search covers this design only (interface 8, section 8).
///
/// Reworded on the owner's word of 2026-12-07 from reflow2 0.105.0's `TRACKED_ON_A_REGISTRY`, which said "this
/// server holds many designs" (false on a person's own machine, where reflow2 read the pins' exports instead). Its
/// sentence about `not_searched` was left out until a reply carried that list, and is back since build 8, step 2
/// (detailed design 11, section 7).
pub(crate) const TRACKED_NOT_SERVED: &str = "`tracked_designs` was not served: this server does not read the export \
     file a pin names. This search covered this design only; `not_searched` names its pinned designs. Search them \
     through a hub's address, which searches every member of its view.";

/// The note when `tracked_designs` is asked on a person's own machine and the search was not made over the pinned
/// designs: `callpath` makes that search, taking the argument off, so a call that reaches the handler with it was aimed
/// at this design alone, or at none (reflow2's `NOT_AT_THE_CALL_LAYER`, in its words).
pub(crate) const NOT_AT_THE_CALL_LAYER: &str = "`tracked_designs` was not served on this path: the pinned designs' \
     exports are loaded where a tool call is received, and this search reached the handler without passing there. It \
     covered this design only.";

/// The note when `tracked_designs` is asked of a design that pins none, in the words reflow2 uses on a person's own
/// machine: where it serves many designs it gives the note above, which names a list the reply does not hold.
pub(crate) const NOTHING_PINNED: &str = "This design pins no other design (no external_dependency here names a \
     graph_id), so `tracked_designs` had nothing to add: the search covered this design alone.";

fn to_usize(n: u64) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX)
}

/// The handler of `search_design`.
pub(crate) fn search_design<B: Below>(given: &GivenOf<'_, B>, view: &B::View) -> Answer {
    let Some(query) = given.args.get("query").and_then(Value::as_str) else {
        return Answer::BadArguments("`search_design` needs `query`.".into());
    };
    let node_type = given.args.get("node_type").and_then(Value::as_str);
    let limit = given
        .args
        .get("limit")
        .and_then(Value::as_u64)
        .map_or(DEFAULT_LIMIT, to_usize);
    let tracked = given
        .args
        .get("tracked_designs")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let budget = given
        .budget_chars
        .map_or(DEFAULT_REPLY_BUDGET_CHARS, to_usize);

    let found = match B::search(given.search, view, query, node_type, limit) {
        Ok(found) => found,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let mut hits = Vec::with_capacity(found.hits.len());
    for one in &found.hits {
        match hit::<B>(view, one, &given.today) {
            Ok(shaped) => hits.push(Value::Object(shaped)),
            Err(e) => return Answer::Failure(e.to_string()),
        }
    }
    let mut reply = Map::new();
    reply.insert("hits".into(), Value::Array(hits));
    reply.insert("stale".into(), json!(found.stale));
    reply.insert("limit".into(), json!(found.limit));
    reply.insert("searched".into(), json!(found.searched));
    // Whether a pin's export file is there is looked at only where a tool may open a file: hosted, a path names a file
    // on the server's own machine. The file is not opened on either.
    let folders = Folders {
        own: given.session.design_folder.clone(),
        working: given.session.working_folder.clone(),
    };
    let is_there = |path: &str| {
        (given.files != Files::NotServed).then(|| folders.places(path).iter().any(|at| at.exists()))
    };
    let pinned = match B::pins(view) {
        Ok(pins) => hub::pins::not_searched(pins, is_there),
        Err(e) => return Answer::Failure(e.to_string()),
    };
    if tracked {
        let note = if pinned.is_empty() {
            NOTHING_PINNED
        } else if given.files != Files::NotServed {
            NOT_AT_THE_CALL_LAYER
        } else {
            TRACKED_NOT_SERVED
        };
        reply.insert("tracked_note".into(), json!(note));
    }
    if !pinned.is_empty() {
        reply.insert(
            "not_searched_note".into(),
            json!(hub::pins::not_searched_note(pinned.len(), false)),
        );
        reply.insert("not_searched".into(), json!(pinned));
    }
    report_rebuilt(&mut reply, &found.rebuilt);
    Answer::data(bound_reply_rows_first(
        Value::Object(reply),
        budget,
        HELD,
        &["hits"],
        &[],
    ))
}

/// A rebuild of the text index, reported beside the answer that made it (detailed design 5, section 5, "Rebuilt";
/// interface 5, rule 7), one sentence each.
// The field is `index_rebuilt`, present only when the ask rebuilt (decided on the owner's word of 2026-12-07; interface
// 10, section 8). reflow2 0.105.0's `search_design` reply has none, as reflow2 rebuilt only at open.
pub(crate) fn report_rebuilt(reply: &mut Map<String, Value>, rebuilt: &[search::Rebuilt]) {
    if !rebuilt.is_empty() {
        reply.insert(
            "index_rebuilt".into(),
            Value::Array(
                rebuilt
                    .iter()
                    .map(|r| Value::String(r.to_string()))
                    .collect(),
            ),
        );
    }
}

/// One hit as reflow2 0.105.0 serves it (`SearchHit`): its id, type and score; its name, empty when it has none; an
/// excerpt only when it has no name; its status and kind; its claim's age, flattened; its linked records; and the
/// record a failed route was a route to.
fn hit<B: Below>(
    view: &dyn Reader,
    one: &search::Hit,
    today: &str,
) -> Result<Map<String, Value>, graph::GraphError> {
    let props = &one.record.properties;
    let text = |key: &str| props.get(key).and_then(graph::Value::as_str);
    let mut out = Map::new();
    out.insert("node_id".into(), json!(one.id));
    out.insert("node_type".into(), json!(one.record_type));
    out.insert("score".into(), json!(one.score));
    out.insert("name".into(), json!(text("name").unwrap_or_default()));
    if text("name").is_none_or(|n| n.trim().is_empty())
        && let Some(excerpt) = excerpt_of(props, view.fulltext_properties(&one.record_type)?)
    {
        out.insert("excerpt".into(), json!(excerpt));
    }
    for key in ["status", "kind"] {
        if let Some(v) = text(key) {
            out.insert(key.into(), json!(v));
        }
    }
    let age = B::claim_age(view, &one.record, today)?;
    if let Value::Object(age) = json!(age) {
        out.extend(age);
    }
    if !one.linked.is_empty() {
        let mut linked = Vec::with_capacity(one.linked.len());
        for n in &one.linked {
            let mut l = Map::new();
            l.insert("node_id".into(), json!(n.other()));
            l.insert("relation".into(), json!(n.link_type()));
            l.insert(
                "direction".into(),
                json!(match n.direction {
                    views::Direction::Out => "out",
                    views::Direction::In => "in",
                }),
            );
            if let Some((design, far)) = B::reference_target(view, n.other())? {
                l.insert("design".into(), json!(design));
                l.insert("design_node_id".into(), json!(far));
            }
            linked.push(Value::Object(l));
        }
        out.insert("linked".into(), Value::Array(linked));
    }
    if let Some(route) = kinds::requirement::route_to(props) {
        out.insert("route_to".into(), json!(route));
    }
    Ok(out)
}

/// A short excerpt of a record's own text (reflow2's `excerpt_of`): the first of the label fields, then `others`,
/// that holds text once its whitespace is collapsed, cut to [`EXCERPT_CHARS`] with a mark that it was cut. `None`
/// when no field holds text, never an empty string.
pub(crate) fn excerpt_of(props: &graph::Properties, others: &[String]) -> Option<String> {
    EXCERPT_FIELDS
        .iter()
        .copied()
        .chain(others.iter().map(String::as_str))
        .filter_map(|f| props.get(f).and_then(graph::Value::as_str))
        .map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
        .find(|t| !t.is_empty())
        .map(|t| {
            if t.chars().count() <= EXCERPT_CHARS {
                t
            } else {
                let cut: String = t.chars().take(EXCERPT_CHARS - 1).collect();
                format!("{}…", cut.trim_end())
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use graph::{Properties, Value as V};

    fn props(pairs: &[(&str, &str)]) -> Properties {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), V::String(v.to_string())))
            .collect()
    }

    /// reflow2's `the_excerpt_prefers_the_label_and_is_never_empty`, restated.
    #[test]
    fn the_excerpt_prefers_the_label_collapses_whitespace_and_is_never_empty() {
        assert_eq!(excerpt_of(&Properties::new(), &[]), None);
        let mut p = props(&[("summary", "CURRENT   VALUES\n as of")]);
        assert_eq!(excerpt_of(&p, &[]).as_deref(), Some("CURRENT VALUES as of"));
        p.insert("title".into(), V::String("   ".into()));
        assert_eq!(
            excerpt_of(&p, &[]).as_deref(),
            Some("CURRENT VALUES as of"),
            "a blank title is skipped"
        );
        p.insert("title".into(), V::String("State as of 12 Nov".into()));
        assert_eq!(excerpt_of(&p, &[]).as_deref(), Some("State as of 12 Nov"));
    }

    #[test]
    fn a_long_excerpt_is_cut_to_its_limit_with_a_mark_that_it_was_cut() {
        let long = "word ".repeat(100);
        let excerpt = excerpt_of(&props(&[("statement", &long)]), &[]).unwrap();
        assert_eq!(excerpt.chars().count(), EXCERPT_CHARS);
        assert!(excerpt.ends_with("word…"), "{excerpt}");
        let fits = "x".repeat(EXCERPT_CHARS);
        assert_eq!(excerpt_of(&props(&[("statement", &fits)]), &[]), Some(fits));
    }

    #[test]
    fn a_type_without_a_label_field_gives_its_excerpt_from_its_own_full_text_properties() {
        let p = props(&[("fails_because", "the bound is not uniform")]);
        assert_eq!(excerpt_of(&p, &[]), None);
        assert_eq!(
            excerpt_of(&p, &["fails_because".to_string()]).as_deref(),
            Some("the bound is not uniform")
        );
    }
}
