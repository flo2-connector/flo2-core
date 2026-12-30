//! The handlers whose work is none of one module's alone (detailed design 11, section 2). Build 3 of 8:
//! `describe_schema`, and `search_design` ([`search_design`]); build 6 of 8, step 3: `get_skill` and
//! `get_instructions` ([`skill_texts`]).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/query.rs` (`describe_schema`, `with_writers`,
//! `with_drawn_by`, `describe_by_term`), `describe_tool.rs` (one tool described, brief or full),
//! `schema_budget.rs` (`keep_to_budget`) and `lessons.rs` (`nearest`). The vocabulary itself is `schema`'s
//! ([`schema::Schema::describe`] and the calls beside it); this file chooses which answer a call asks for,
//! holds it to its size, and says which served tool writes each type and draws each link
//! ([`crate::writers`]).
//!
//! One thing reflow2 adds is not here: the deprecations a whole-vocabulary answer lists are not built until there
//! is something to remove (where reflow2's code goes, `deprecation.rs`); reflow2's name tools flo2-core does not
//! keep. A design's lessons, which `describe_schema` puts beside one tool's description, are read since build 6 of 8,
//! step 3 (detailed design 11, "A design's lessons"): the tool list carries none, so they are given here in both
//! forms, as records, and say so (interface 10, section 8).

use crate::below::Below;
use graph::Reader;
use serde_json::{Map, Value, json};

use crate::answer::Answer;
use crate::answer::budget::{DEFAULT_REPLY_BUDGET_CHARS, bound_reply, bound_reply_sampling};
use crate::served::GivenOf;
use crate::writers;

pub mod search_design;
pub(crate) mod skill_texts;

fn text<'a, B: Below>(given: &'a GivenOf<'_, B>, field: &str) -> Option<&'a str> {
    given.args.get(field).and_then(Value::as_str)
}

fn flag<B: Below>(given: &GivenOf<'_, B>, field: &str) -> bool {
    given
        .args
        .get(field)
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

/// The handler of `describe_schema`.
pub(crate) fn describe_schema<B: Below>(given: &GivenOf<'_, B>, view: &B::View) -> Answer {
    let budget = given
        .budget_chars
        .map(|b| usize::try_from(b).unwrap_or(usize::MAX));
    let node_type = text(given, "node_type");
    let from = text(given, "from");
    let to = text(given, "to");
    let full = flag(given, "full");
    // `tool` alone: how to call one served tool, as tools/list gives it.
    if let Some(tool) = text(given, "tool") {
        if node_type.is_some() || from.is_some() || to.is_some() {
            return Answer::Refusal(
                "describe_schema takes `tool` alone (how to call one served tool), or the \
                 vocabulary arguments (`node_type`, or `from` and `to`) \u{2014} not a mix."
                    .into(),
            );
        }
        return match describe_one(
            view,
            tool,
            full,
            budget.unwrap_or(DEFAULT_REPLY_BUDGET_CHARS),
        ) {
            Ok(v) => Answer::data(v),
            Err(why) => Answer::Refusal(why),
        };
    }
    if full {
        return Answer::Refusal(
            "`full` only means something with `tool`: it asks for one tool's tools/list \
             entry unaltered. The vocabulary is narrowed with `node_type`, or `from` and \
             `to` together."
                .into(),
        );
    }
    let bound = |v: Value| {
        bound_reply(
            v,
            budget.unwrap_or(DEFAULT_REPLY_BUDGET_CHARS),
            "Every type and edge name is still listed; narrow with `node_type`, or `from` \
             and `to` together, to read one part's hints in full.",
        )
    };
    let schema = schema::the_schema();
    let as_value = |v: Result<Value, serde_json::Error>| v.unwrap_or(Value::Null);
    // A field's own word given as `node_type` is answered as the type that holds it. A term is never spelled
    // as a type's name, so the lookup cannot shadow a type.
    let by_term = match node_type {
        Some(t) if schema.record_type(t).is_none() => schema.types_called(t),
        _ => Vec::new(),
    };
    let reply = match (node_type, from, to) {
        (Some(word), None, None) if !by_term.is_empty() => {
            match describe_by_term(word, by_term, flag(given, "required_only"), &bound) {
                Ok(v) => v,
                Err(why) => return Answer::Refusal(why),
            }
        }
        (None, None, None) => bound(as_value(serde_json::to_value(schema.describe()))),
        (Some(t), None, None) if flag(given, "required_only") => {
            match schema.describe_record_type_required(t) {
                Ok(spec) => with_writers(t, bound(as_value(serde_json::to_value(spec)))),
                Err(e) => return Answer::Refusal(e.to_string()),
            }
        }
        (Some(t), None, None) => match schema.describe_record_type(t) {
            Ok(detail) => with_writers(t, bound(as_value(serde_json::to_value(detail)))),
            Err(e) => return Answer::Refusal(e.to_string()),
        },
        (None, Some(f), Some(t)) => match schema.link_types_between(f, t) {
            Ok(q) => with_drawn_by(bound(as_value(serde_json::to_value(q)))),
            Err(e) => return Answer::Refusal(e.to_string()),
        },
        _ => {
            return Answer::Refusal(
                "describe_schema takes no arguments (the full vocabulary), `node_type` alone, \
                 or `from` and `to` together — not a mix."
                    .into(),
            );
        }
    };
    // The whole reply keeps to a budget the caller names: the prose bound above cannot shorten the
    // structure, and the writers ride after it. With none, the reply is bounded as above only.
    let reply = match budget {
        None => reply,
        Some(budget) => keep_to_budget(
            reply,
            budget,
            "Every name is listed; narrow with `node_type`, or `from` and `to` together, to \
             read one part in full.",
        ),
    };
    Answer::data(reply)
}

/// A record type's answer says which served tool writes it (reflow2's `with_writers`), and `no_typed_writer`
/// ("`create_node` does") when no typed tool writes the type. Until build 4 of 8 served `create_node`, that was left
/// out (interface 10, rule 7, settled on the owner's word of 2026-12-08); since, the answer is reflow2's.
fn with_writers(record_type: &str, mut v: Value) -> Value {
    let tools = writers::node_type_writers(record_type);
    if let Some(obj) = v.as_object_mut() {
        if tools.is_empty() {
            obj.insert(
                "no_typed_writer".into(),
                Value::String(writers::NO_TYPED_WRITER.into()),
            );
        }
        obj.insert("written_by".into(), json!(tools));
    }
    v
}

/// Each link type that accepts a pair says which served tool draws it (reflow2's `with_drawn_by`).
fn with_drawn_by(mut v: Value) -> Value {
    if let Some(matches) = v.get_mut("matches").and_then(Value::as_array_mut) {
        for m in matches {
            let link_type = m
                .get("edge_type")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            if let Some(obj) = m.as_object_mut() {
                obj.insert(
                    "drawn_by".into(),
                    json!(writers::edge_type_writers(&link_type)),
                );
            }
        }
    }
    v
}

/// The answer to a field's word given as `node_type`: the type that holds it, answered exactly as its own
/// name would be, with `found_by_term` naming where the word lives and a `note` saying the answer is for
/// that type. A word some field uses for a link type answers that link type, whole, with the tools that
/// draw it. A word that names different types in different fields answers none of them.
fn describe_by_term(
    word: &str,
    homes: Vec<schema::TermHome>,
    required_only: bool,
    bound: &dyn Fn(Value) -> Value,
) -> Result<Value, String> {
    let schema = schema::the_schema();
    let record_types: std::collections::BTreeSet<&str> = homes
        .iter()
        .filter_map(|h| h.record_type.as_deref())
        .collect();
    let link_types: std::collections::BTreeSet<&str> = homes
        .iter()
        .filter_map(|h| h.link_type.as_deref())
        .collect();
    let word = word.trim();
    let fields: Vec<&str> = {
        let mut f: Vec<&str> = homes.iter().map(|h| h.field.as_str()).collect();
        f.dedup();
        f
    };
    let (mut reply, note) = match (
        record_types.iter().next(),
        link_types.iter().next(),
        record_types.len() + link_types.len(),
    ) {
        (Some(t), None, 1) => {
            let v = if required_only {
                serde_json::to_value(
                    schema
                        .describe_record_type_required(t)
                        .map_err(|e| e.to_string())?,
                )
            } else {
                serde_json::to_value(schema.describe_record_type(t).map_err(|e| e.to_string())?)
            }
            .map_err(|e| e.to_string())?;
            (
                with_writers(t, bound(v)),
                format!(
                    "`{word}` is not one of flo2-core's type names. In {} it names what flo2-core \
                     calls {t}, so this is {t}'s own answer. `found_by_term` says what that \
                     mapping means and what it does not.",
                    fields.join(" and ")
                ),
            )
        }
        (None, Some(e), 1) => {
            let mut v = bound(
                serde_json::to_value(schema.describe_link_type(e).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?,
            );
            if let Some(m) = v.as_object_mut() {
                m.insert("drawn_by".into(), json!(writers::edge_tools(e)));
            }
            (
                v,
                format!(
                    "`{word}` is not one of flo2-core's type names. In {} it names what flo2-core \
                     draws as the edge type {e}, so this is {e}'s answer, whole, with the tools \
                     that draw it. \
                     `found_by_term` says what that mapping means and what it does not.",
                    fields.join(" and ")
                ),
            )
        }
        _ => (
            json!({}),
            format!(
                "`{word}` names different types in different fields, so no one type is \
                 answered: each is listed in `found_by_term` with what it means there. Ask \
                 again with the type's own name."
            ),
        ),
    };
    if let Some(m) = reply.as_object_mut() {
        m.insert("found_by_term".into(), json!(homes));
        m.insert("note".into(), json!(note));
    }
    Ok(reply)
}

// ---- One tool described (reflow2's `describe_tool.rs`, the served door) ----------------------------------

fn full_route(tool: &str) -> String {
    format!(
        "`describe_schema` with `tool: \"{tool}\"` and `full: true` returns the whole \
         description and input schema, exactly as tools/list serves them on this design."
    )
}

/// The lessons beside one tool's description (reflow2's `lessons_block`, for "this design"): how many, and the
/// lessons themselves or why there are none.
///
/// reflow2 appends a tool's lessons to its description in the tool list, and its full form points there (`where`).
/// flo2-core's tool list is the same for every design and carries none (interface 10, section 9), so both forms give
/// the lessons as records, and the note says where they are; with none, `none_because` names `create_node` where
/// reflow2 names `add_design_rule`, which is not kept (interface 10, section 8).
fn lessons_block(tool: &str, lessons: &[crate::lessons::Lesson]) -> Value {
    if lessons.is_empty() {
        return json!({
            "count": 0,
            "items": [],
            "none_because": format!(
                "this design holds no lesson for `{tool}`: no DesignRule and no current TemporalFact names it \
                 in `steps`. So tools/list serves its description unchanged. A lesson is hung on a tool with \
                 record_finding, or with create_node for a DesignRule (`steps`)."
            ),
        });
    }
    json!({
        "count": lessons.len(),
        "note": format!(
            "{} lesson(s) THIS DESIGN holds for `{tool}`, recorded by earlier sessions on it. They are \
             given here, and not appended to the tool's description: this server's tool list is the same \
             for every design. Read them before you call it; get_node reads any one in full.",
            lessons.len()
        ),
        "items": lessons,
    })
}

/// The refusal of a tool that is not served, with the nearest served names.
fn not_served(name: &str) -> String {
    let near = nearest_served(name);
    let nearest = if near.is_empty() {
        String::new()
    } else {
        format!(" The nearest served names: {}.", near.join(", "))
    };
    // reflow2 then points to `find_tools`; said only while it is served.
    let find_tools = if writers::is_served("find_tools") {
        " find_tools finds a tool from a sentence in your own words."
    } else {
        ""
    };
    format!(
        "no tool named `{name}` is served, so there is nothing to describe.{nearest}{find_tools}"
    )
}

/// The served names nearest to one that is not served, at most five.
pub(crate) fn nearest_served(asked: &str) -> Vec<String> {
    let served: Vec<&str> = crate::list::captured()
        .iter()
        .map(|t| t.name.as_str())
        .filter(|name| writers::is_served(name))
        .collect();
    nearest(asked, &served)
}

/// The closest of `served` to a typo: containment first, then a shared start of three or more, then a
/// cheap edit distance. At most five (reflow2's `nearest`, `crates/reflow2-mcp/src/lessons.rs`).
fn nearest(asked: &str, served: &[&str]) -> Vec<String> {
    let lower = asked.to_ascii_lowercase();
    let mut scored: Vec<(usize, &str)> = served
        .iter()
        .map(|name| {
            let n = name.to_ascii_lowercase();
            let score = if n.contains(&lower) || lower.contains(&n) {
                0
            } else {
                let prefix = n
                    .chars()
                    .zip(lower.chars())
                    .take_while(|(a, b)| a == b)
                    .count();
                if prefix >= 3 {
                    1
                } else {
                    2 + edit_distance(&n, &lower)
                }
            };
            (score, *name)
        })
        .filter(|(score, _)| *score < 6)
        .collect();
    scored.sort_unstable();
    scored
        .into_iter()
        .take(5)
        .map(|(_, n)| n.to_string())
        .collect()
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            cur.push((prev[j] + cost).min(prev[j + 1] + 1).min(cur[j] + 1));
        }
        prev = cur;
    }
    prev[b.len()]
}

/// A description cut to its first sentence, said to be cut: at the first `.`, `!` or `?` followed by
/// whitespace, or a blank line, at or past 40 characters and before 240; past 240 with no end, at 240.
fn first_sentence(text: &str) -> String {
    const AT_LEAST: usize = 40;
    const AT_MOST: usize = 240;
    let t = text.trim();
    let chars: Vec<char> = t.chars().collect();
    let mut end = None;
    for i in 0..chars.len() {
        if i + 1 >= AT_MOST {
            break;
        }
        let ends = matches!(chars[i], '.' | '!' | '?')
            && chars.get(i + 1).is_some_and(|c| c.is_whitespace());
        let paragraph = chars[i] == '\n' && chars.get(i + 1) == Some(&'\n');
        if (ends || paragraph) && i + 1 >= AT_LEAST {
            end = Some(i + 1);
            break;
        }
    }
    match end {
        Some(e) if e < chars.len() => {
            let head: String = chars[..e].iter().collect();
            format!("{} …", head.trim_end())
        }
        Some(_) => t.to_string(),
        None if chars.len() <= AT_MOST => t.to_string(),
        None => {
            let head: String = chars[..AT_MOST].iter().collect();
            format!("{head}…")
        }
    }
}

/// An input schema with every field description cut to its first sentence. Nothing structural is
/// dropped: every property, type, required list, `$ref`, `$defs` entry, allowed value and default stays.
fn brief_schema(schema: &Value) -> Value {
    match schema {
        Value::Object(map) => {
            let mut out = Map::new();
            for (k, v) in map {
                let kept = match (k.as_str(), v) {
                    ("description", Value::String(s)) => Value::String(first_sentence(s)),
                    ("default" | "enum" | "const" | "examples", _) => v.clone(),
                    _ => brief_schema(v),
                };
                out.insert(k.clone(), kept);
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.iter().map(brief_schema).collect()),
        other => other.clone(),
    }
}

/// One served tool, as tools/list gives it: brief (descriptions cut to their first sentence, held to
/// `budget`), or with `full` the entry unaltered. The tool list is fixed and carries no lessons
/// (interface 10, section 9), so the entry is the one listed, and the design's lessons for the tool are beside it.
/// They are read only for a tool that is served, and a design that cannot be read gives none, as reflow2's listing
/// does.
fn describe_one(view: &dyn Reader, name: &str, full: bool, budget: usize) -> Result<Value, String> {
    let Some(tool) = crate::list::captured_entry(name) else {
        return Err(not_served(name));
    };
    let lessons = crate::lessons::for_step(view, &[name]).unwrap_or_default();
    let served = tool.as_served();
    if full {
        return Ok(json!({
            "tool": name,
            "form": "full",
            "served": served,
            "lessons": lessons_block(name, &lessons),
        }));
    }
    let annotations = if tool.annotations.is_empty() {
        Value::Null
    } else {
        Value::Object(tool.annotations.clone())
    };
    let brief = json!({
        "tool": name,
        "form": "brief",
        "annotations": annotations,
        "description": tool.description,
        "input_schema": brief_schema(&served["inputSchema"]),
        "lessons": lessons_block(name, &lessons),
        "full_form": full_route(name),
    });
    Ok(bound_reply(
        brief,
        budget,
        &format!(
            "Every property, type, required list, allowed value and lesson id is kept; only \
             prose was cut. {}",
            full_route(name)
        ),
    ))
}

// ---- The whole reply held to a budget (reflow2's `schema_budget.rs`) -------------------------------------

/// The keys `keep_to_budget` withholds first: prose and readings, never a name, a type or a legal value.
const DETAIL_KEYS: &[&str] = &[
    "hint",
    "reads_as",
    "reading",
    "from_match",
    "to_match",
    "drawn_by",
    "description",
    "extraction_hint",
    "cues",
    "confused_with",
    "counter_example",
    "mathematics",
];

/// Characters of JSON, counted as characters (reflow2's `schema_budget::chars_of`).
fn chars_of(v: &Value) -> usize {
    serde_json::to_string(v).map_or(usize::MAX, |s| s.chars().count())
}

fn strip_detail(v: &mut Value, depth: usize) {
    match v {
        Value::Object(m) => {
            if depth > 0 {
                for k in DETAIL_KEYS {
                    m.remove(*k);
                }
                if m.contains_key("edge_type") {
                    m.remove("properties");
                }
            }
            for (k, child) in m.iter_mut() {
                if k != "budget" {
                    strip_detail(child, depth + 1);
                }
            }
        }
        Value::Array(items) => {
            for child in items {
                strip_detail(child, depth + 1);
            }
        }
        _ => {}
    }
}

fn names_of_lists(m: &Map<String, Value>) -> Map<String, Value> {
    let mut out = Map::new();
    for (k, v) in m {
        let Value::Array(items) = v else { continue };
        let names: Vec<Value> = items
            .iter()
            .filter_map(|i| {
                i.get("edge_type")
                    .or_else(|| i.get("node_type"))
                    .and_then(Value::as_str)
                    .map(|s| Value::String(s.to_string()))
            })
            .collect();
        if !names.is_empty() && names.len() == items.len() {
            out.insert(k.clone(), Value::Array(names));
        }
    }
    out
}

/// Hold a vocabulary answer to `budget`: first withhold the detail of every item below the top level, and
/// then, if that is not enough, shorten the lists while `all_names` keeps every name each one held.
fn keep_to_budget(reply: Value, budget: usize, hint: &str) -> Value {
    if chars_of(&reply) <= budget {
        return reply;
    }
    let mut compact = reply.clone();
    strip_detail(&mut compact, 0);
    let note_detail = "DETAIL WITHHELD TO FIT: each edge keeps `edge_type`, `from` and `to`, each \
                       property its name, type, `required` and legal values; readings, hints, \
                       match tiers and an edge's own properties are withheld. Narrow with \
                       `node_type`, or `from` and `to`, or raise `budget_chars`, to read them.";
    let mark = |v: &mut Value, note: &str| {
        if let Some(m) = v.as_object_mut() {
            let block = m.entry("budget").or_insert_with(|| json!({}));
            if let Some(b) = block.as_object_mut() {
                b.insert("applied".into(), json!(true));
                b.insert("budget_chars".into(), json!(budget));
                b.insert("compacted".into(), json!(note));
            }
        }
    };
    mark(&mut compact, note_detail);
    if chars_of(&compact) <= budget {
        return compact;
    }
    // Then shorten the lists, keeping every name.
    let names = compact.as_object().map(names_of_lists).unwrap_or_default();
    let mut without_budget = compact.clone();
    if let Some(m) = without_budget.as_object_mut() {
        m.remove("budget");
    }
    let names_chars = chars_of(&Value::Object(names.clone()));
    let room = budget.saturating_sub(names_chars + 600);
    let mut shortened = bound_reply_sampling(without_budget, room, hint);
    if let Some(m) = shortened.as_object_mut() {
        if !names.is_empty() {
            m.insert("all_names".into(), Value::Object(names));
        }
        let block = m.entry("budget").or_insert_with(|| json!({}));
        if let Some(b) = block.as_object_mut() {
            b.insert("applied".into(), json!(true));
            b.insert("budget_chars".into(), json!(budget));
            b.insert(
                "compacted".into(),
                json!(format!(
                    "{note_detail} THE LISTS ARE SHORTENED TOO, AND NO NAME IS DROPPED: \
                     `budget.lists_shortened` says which list shows how many of how many, and \
                     `all_names` lists every name each one held."
                )),
            );
        }
    }
    shortened
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_first_sentence_is_cut_where_it_ends_and_says_so() {
        let s = "The node at the other end of the relation. The edge runs TO it unless told.";
        assert_eq!(
            first_sentence(s),
            "The node at the other end of the relation. …"
        );
        assert_eq!(first_sentence("Short."), "Short.");
        // "e.g. x" this early is not a sentence end.
        let eg = "e.g. a path. Then a much longer explanation follows here, past forty.";
        assert!(
            first_sentence(eg).starts_with("e.g. a path. Then"),
            "{}",
            first_sentence(eg)
        );
    }

    #[test]
    fn the_brief_schema_differs_from_the_served_one_only_in_prose() {
        let served = json!({
            "type": "object",
            "description": "One. Two.",
            "properties": {
                "description": { "type": "string", "description": "A property named description. More." },
                "related_to": { "type": "array", "items": { "$ref": "#/$defs/Link" } }
            },
            "required": ["description"],
            "$defs": { "Link": {
                "type": "object",
                "properties": { "relation": { "type": "string", "enum": ["CAUSES", "BLOCKS"],
                    "description": "Which relation, of many more words than forty characters. And more." } },
                "required": ["relation"]
            } },
            "default": { "description": "data, never cut. Not a schema." }
        });
        let brief = brief_schema(&served);
        fn strip(v: &Value) -> Value {
            match v {
                Value::Object(m) => Value::Object(
                    m.iter()
                        .filter(|(k, v)| !(k.as_str() == "description" && v.is_string()))
                        .map(|(k, v)| {
                            let kept = if k == "default" { v.clone() } else { strip(v) };
                            (k.clone(), kept)
                        })
                        .collect(),
                ),
                Value::Array(a) => Value::Array(a.iter().map(strip).collect()),
                o => o.clone(),
            }
        }
        assert_eq!(strip(&brief), strip(&served));
        assert_eq!(
            brief["$defs"]["Link"]["properties"]["relation"]["enum"],
            json!(["CAUSES", "BLOCKS"])
        );
        assert_eq!(
            brief["default"]["description"],
            json!("data, never cut. Not a schema.")
        );
    }

    #[test]
    fn detail_goes_first_and_every_name_survives_a_shortened_list() {
        let edges: Vec<Value> = (0..80)
            .map(|i| {
                json!({"edge_type": format!("EDGE_{i}"), "from": ["A"], "to": ["B"],
                       "hint": "x".repeat(200), "reads_as": "y", "properties": [{"name": "p"}]})
            })
            .collect();
        let reply = json!({"node_type": "A", "incoming": edges});
        let out = keep_to_budget(reply, 3000, "narrow it");
        assert!(chars_of(&out) <= 3000, "{}", chars_of(&out));
        let names = out["all_names"]["incoming"].as_array().unwrap();
        assert_eq!(names.len(), 80, "every name is kept");
        let shown = out["incoming"].as_array().unwrap();
        assert!(shown.len() < 80);
        assert!(shown[0].get("hint").is_none() && shown[0].get("properties").is_none());
    }

    #[test]
    fn the_nearest_names_put_containment_first_then_a_shared_start() {
        let served = [
            "get_node",
            "get_skill",
            "get_instructions",
            "scan_nodes",
            "create_edge",
        ];
        assert_eq!(
            nearest("get_nod", &served),
            vec!["get_node", "get_instructions", "get_skill"]
        );
        assert!(nearest("zzzzzzzzzz", &served).is_empty());
    }
}
