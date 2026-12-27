//! `find_tools`: the tool for a job a caller can describe but cannot name, the one tool whose work is `tools`' own
//! (detailed design 11, choice L5; built with build 6 of 8, step 5).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/query.rs` (`find_tools`), `service.rs`
//! (`term_weights`, `has_word`, `score_tool`, `length_norm`, `trim_summary`, `DEFAULT_TOOL_SEARCH_RESULTS`,
//! `FIND_TOOLS_SCHEMA_BUDGET_CHARS`), `field_terms.rs` (a field's own words in the index), `find_relations.rs` (the
//! schema's relations ranked beside the tools) and `describe_tool.rs` (`ROUTE_FROM_FIND_TOOLS`). reflow2's scoring is
//! kept whole: each word weighed by how rare it is among the tools' descriptions, a name matched whole, in part or by
//! its start weighed more than a description's word, arguments' names counted, longer descriptions weighed down; a
//! field's word for a type adds what an exact name adds to the tools that write the type; a record type's name puts
//! its constructors first; the relations come back apart from the tools when one scores close to the top tool.
//!
//! **What is searched** (choice L5): the tools listed, which are the tools served, and no other. reflow2 weighs its
//! words over about 200 descriptions; here over the tools listed, so a word's rarity, and so a score, can differ, and
//! the order can change for some questions. Each question reflow2's own tests of `find_tools` ask is held to the
//! tool reflow2 put first among the tools listed, and the questions where that tool is not first here are listed for
//! the owner (`tests/find_tools.rs`). The index is made from each tool's entry as the list serves it (its edited
//! words, its arguments with those flo2-core adds to one tool), and, as reflow2 weighs them: without the sentence
//! the list adds to three link tools' words, which names their bulk form (reflow2's `name_the_bulk_route`), without
//! `echo` and without the argument flo2-core adds to every tool that writes (detailed design 11, "An addition on
//! every write"). It is made once, the first time it is asked, from the list, which is fixed when the program is
//! built, and every design shares it.
//!
//! **The program's name** is one word of the index, whichever of its two it is said by: flo2-core's own descriptions say
//! flo2-core where reflow2's say reflow2, and a question may say either. So the order is the one the same sentences
//! had, and an agent that asks in reflow2's name finds what one that asks in flo2-core's does ([`one_name`]).
//!
//! **Said otherwise**: `searched` counts the tools listed. A tool reflow2 serves and flo2-core does not keep is not
//! named, so a relation's typed tools are those served, as `describe_schema`'s `drawn_by` names them. The reply's
//! `describe` names the shell door under this program's name and leaves out reflow2's `--describe`, which flo2-core
//! does not carry (detailed design 13, section 7).

use crate::below::Below;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde_json::{Map, Value, json};

use crate::answer::Answer;
use crate::list::{ADDED_ON_EVERY_WRITE, Access};
use crate::served::GivenOf;
use crate::writers;

/// Matches answered when the call names no limit (reflow2's `DEFAULT_TOOL_SEARCH_RESULTS`).
const DEFAULT_TOOL_SEARCH_RESULTS: usize = 5;

/// How many characters of input schema one reply carries, best tool first; the top tool's is carried whatever its
/// size (reflow2's `FIND_TOOLS_SCHEMA_BUDGET_CHARS`).
const FIND_TOOLS_SCHEMA_BUDGET_CHARS: usize = 20_000;

/// What a field's word for a type is worth, before how rare it is and the length: an exact name's weight (reflow2's
/// `TERM_HIT`).
const TERM_HIT: f64 = 8.0;

/// How many relations a reply carries at most (reflow2's `RELATIONS_SHOWN`).
const RELATIONS_SHOWN: usize = 3;

/// A relation is kept only if it scores at least this share of the best relation (reflow2's `SHARE_OF_BEST`).
const SHARE_OF_BEST: f64 = 1.0 / 3.0;

/// A relation comes back only when it scores at least this share of the top tool's score (reflow2's
/// `CLOSE_TO_THE_TOP_TOOL`).
const CLOSE_TO_THE_TOP_TOOL: f64 = 0.8;

/// The weight of a question's word that names a type a relation may join (reflow2's `ENDPOINT_HIT`).
const ENDPOINT_HIT: f64 = 2.0;

/// The argument every tool that writes takes, which reflow2's index does not hold (reflow2's `ECHO`).
const ECHO: &str = "echo";

/// What every reply says about the question it cannot rank (reflow2's `WHAT_JOINS`, word for word).
const WHAT_JOINS: &str = "To ask what may join an X to a Y (which relation links an Actor to a Capability, say), \
     call `describe_schema` with `from` and `to` set to the two node types: it lists every relation the schema \
     allows between them, best first, and the call that draws each.";

/// How to read a found tool's whole input schema (reflow2's `ROUTE_FROM_FIND_TOOLS`, said otherwise: the shell door
/// is this program's, and reflow2's `--describe`, which is not carried, is left out).
const DESCRIBE: &str = "To read a tool's whole input schema — nested shapes, allowed values, required fields — and \
     the lessons this design holds for it, call `describe_schema` with `tool` (through the shell door: `flo2-core \
     --call describe_schema --args '{\"tool\":\"<name>\"}'`). It is the tools/list entry a session on this design is \
     given, briefly by default; ask for `full` to have it unaltered.";

/// One listed tool, as the index weighs it and as a reply shows it.
#[derive(Debug)]
struct Listed {
    name: &'static str,
    /// The description the words are weighed in, lowercased.
    description_lc: String,
    /// Its first sentence, as a reply shows it.
    summary: String,
    /// The names of its arguments, as reflow2's index holds them.
    parameters: Vec<String>,
    /// Its arguments as the list serves them, for a reply.
    input_schema: Value,
}

/// One field's word in the index: the words it is matched by, where it lives, and the served tools that write that
/// type (reflow2's `field_terms::Entry`).
#[derive(Debug)]
struct Term {
    words: Vec<String>,
    home: schema::TermHome,
    tools: Vec<&'static str>,
}

/// One relation of the schema, with the words it is matched on.
#[derive(Debug)]
struct Relation {
    spec: schema::LinkTypeSpec,
    /// Its hint and every field's word for it, lowercased (reflow2's `prose`).
    prose: String,
}

/// The index: the tools listed, the corpus their words are weighed over, the fields' words and the relations.
#[derive(Debug)]
struct Index {
    tools: Vec<Listed>,
    /// Each tool as `(name, description)`, lowercased.
    corpus: Vec<(String, String)>,
    terms: Vec<Term>,
    relations: Vec<Relation>,
}

/// The index, made once.
fn index() -> &'static Index {
    static INDEX: OnceLock<Index> = OnceLock::new();
    INDEX.get_or_init(made)
}

/// The sentence reflow2's list adds to a typed link tool's words, naming its bulk form (`name_the_bulk_route`).
fn bulk_route(name: &str) -> String {
    format!(
        " MANY AT ONCE: `draw_edges` with `edges`: [{{\"tool\": \"{name}\", \"arguments\": {{…}}}}], same checks, \
         all or nothing."
    )
}

/// `lowered` with the program's name said one way, reflow2's: as one word, for `flo2-core` would be two.
fn one_name(lowered: &str) -> String {
    lowered
        .replace("flo2-core or reflow2", "reflow2")
        .replace("flo2-core", "reflow2")
}

fn made() -> Index {
    let added_on_every_write: Vec<&str> = ADDED_ON_EVERY_WRITE.iter().map(|(a, _)| *a).collect();
    let tools: Vec<Listed> = crate::list::captured()
        .iter()
        .map(|entry| {
            let description = entry
                .description
                .strip_suffix(bulk_route(&entry.name).as_str())
                .unwrap_or(&entry.description);
            let served = entry.as_served();
            let input_schema = served["inputSchema"].clone();
            let writes = entry.access() == Access::Writes;
            let parameters = input_schema
                .get("properties")
                .and_then(Value::as_object)
                .map(|p| {
                    p.keys()
                        .filter(|k| {
                            k.as_str() != ECHO
                                && !(writes && added_on_every_write.contains(&k.as_str()))
                        })
                        .cloned()
                        .collect()
                })
                .unwrap_or_default();
            Listed {
                name: entry.name.as_str(),
                description_lc: one_name(&description.to_lowercase()),
                summary: trim_summary(description),
                parameters,
                input_schema,
            }
        })
        .collect();
    let corpus = tools
        .iter()
        .map(|t| (t.name.to_lowercase(), t.description_lc.clone()))
        .collect();
    let schema = schema::the_schema();
    let terms = schema
        .field_terms()
        .into_iter()
        .filter_map(|home| {
            let tools = match (&home.record_type, &home.link_type) {
                (Some(t), _) => writers::constructors_of(t),
                (None, Some(l)) => writers::edge_tools(l),
                (None, None) => Vec::new(),
            };
            let words = words_of(&home.term);
            (!tools.is_empty() && !words.is_empty()).then_some(Term { words, home, tools })
        })
        .collect();
    let relations = schema
        .describe()
        .link_types
        .into_iter()
        .map(|spec| {
            let prose = prose(&spec);
            Relation { spec, prose }
        })
        .collect();
    Index {
        tools,
        corpus,
        terms,
        relations,
    }
}

/// The handler of `find_tools`.
pub(crate) fn find_tools<B: Below>(given: &GivenOf<'_, B>, _view: &B::View) -> Answer {
    let Some(query) = given.args.get("query").and_then(Value::as_str) else {
        return Answer::BadArguments("`find_tools` needs `query`.".into());
    };
    let limit = given
        .args
        .get("limit")
        .and_then(Value::as_u64)
        .map_or(DEFAULT_TOOL_SEARCH_RESULTS, |n| {
            usize::try_from(n).unwrap_or(usize::MAX)
        })
        .max(1);
    Answer::data(found(query, limit))
}

/// What `find_tools` answers for `query`, at most `limit` tools.
fn found(query: &str, limit: usize) -> Value {
    let index = index();
    let lowered = one_name(&query.to_lowercase());
    let terms: Vec<&str> = lowered
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|t| !t.is_empty())
        .collect();
    let weighted = term_weights(&terms, &index.corpus);

    let mut scored: Vec<(f64, Map<String, Value>)> = index
        .tools
        .iter()
        .filter_map(|tool| {
            let score = score_tool(tool, &weighted);
            (score > 0.0).then(|| (score, item(tool, score)))
        })
        .collect();

    // A question in a field's own words ranks the tools that write the type the word means.
    for (name, (raw, homes)) in hits(&terms, &index.terms, &index.corpus) {
        let Some(tool) = index.tools.iter().find(|t| t.name == name) else {
            continue;
        };
        let gain = raw / length_norm(tool.description_lc.len());
        if gain <= 0.0 {
            continue;
        }
        let homes = json!(homes);
        match scored.iter_mut().find(|(_, v)| v["tool"] == name) {
            Some((score, v)) => {
                *score += gain;
                v.insert("score".into(), json!(*score));
                v.insert("also_called".into(), homes);
            }
            None => {
                let mut v = item(tool, gain);
                v.insert("also_called".into(), homes);
                scored.push((gain, v));
            }
        }
    }

    // A question that names a record type, spelled as the schema spells it, is answered first with the tools that
    // create that type.
    let words: BTreeSet<&str> = query
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let mut creates: BTreeMap<&str, &str> = BTreeMap::new();
    for record_type in writers::node_types_written() {
        if !words.contains(record_type) {
            continue;
        }
        for tool in writers::constructors_of(record_type) {
            creates.entry(tool).or_insert(record_type);
        }
    }
    if !creates.is_empty() {
        let top = scored.iter().map(|(s, _)| *s).fold(0.0_f64, f64::max);
        for (name, record_type) in &creates {
            match scored.iter_mut().find(|(_, v)| v["tool"] == *name) {
                Some((score, v)) => {
                    *score += top + 1.0;
                    v.insert("score".into(), json!(*score));
                    v.insert("creates".into(), json!(record_type));
                }
                None => {
                    let Some(tool) = index.tools.iter().find(|t| t.name == *name) else {
                        continue;
                    };
                    let mut v = item(tool, top + 1.0);
                    v.insert("creates".into(), json!(record_type));
                    scored.push((top + 1.0, v));
                }
            }
        }
    }

    // Ties broken by name, so the same question answers the same way twice.
    scored.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.1["tool"].as_str().cmp(&b.1["tool"].as_str()))
    });
    let matched = scored.len();
    let top_tool = scored.first().map_or(0.0, |(s, _)| *s);
    let mut items: Vec<Map<String, Value>> =
        scored.into_iter().take(limit).map(|(_, v)| v).collect();

    // Each found tool's whole input schema, as the list serves it, best first, within the budget.
    let mut schema_chars = 0usize;
    let mut schemas_left_out: Vec<String> = Vec::new();
    for (rank, item) in items.iter_mut().enumerate() {
        let name = item["tool"].as_str().unwrap_or_default().to_string();
        let Some(tool) = index.tools.iter().find(|t| t.name == name) else {
            continue;
        };
        let size = tool.input_schema.to_string().len();
        if rank > 0 && schema_chars + size > FIND_TOOLS_SCHEMA_BUDGET_CHARS {
            schemas_left_out.push(name);
            continue;
        }
        schema_chars += size;
        item.insert("input_schema".into(), tool.input_schema.clone());
    }

    let relations = close_to_the_top_tool(rank(&index.relations, &terms, &index.corpus), top_tool);

    let mut reply = json!({
        "count": items.len(),
        "items": items,
        "matched": matched,
        "omitted": matched.saturating_sub(items.len()),
        "searched": index.tools.len(),
        "query": query,
        "what_joins": WHAT_JOINS,
        "describe": DESCRIBE,
    });
    if !relations.is_empty() {
        reply["relations"] = json!(relations);
    }
    if !schemas_left_out.is_empty() {
        reply["schemas_left_out"] = json!(schemas_left_out);
    }
    reply
}

/// One tool's item in a reply, before what a field's word or a type's name adds to it.
fn item(tool: &Listed, score: f64) -> Map<String, Value> {
    let mut v = Map::new();
    v.insert("tool".into(), json!(tool.name));
    v.insert("score".into(), json!(score));
    v.insert("summary".into(), json!(tool.summary));
    v.insert("parameters".into(), json!(tool.parameters));
    v
}

/// How discriminating each word of the question is across the tools listed: `ln((n + 1) / (df + 1))`, so a word in
/// every tool weighs nothing (reflow2's `term_weights`).
fn term_weights<'a>(terms: &[&'a str], corpus: &[(String, String)]) -> Vec<(&'a str, f64)> {
    let n = corpus.len() as f64;
    terms
        .iter()
        .map(|term| {
            let df = corpus
                .iter()
                .filter(|(name, desc)| name.contains(term) || has_word(desc, term))
                .count() as f64;
            (*term, ((n + 1.0) / (df + 1.0)).ln().max(0.0))
        })
        .collect()
}

/// Whether `term` is a whole word of `hay`: a run of letters and digits, so `capability_id` holds `capability` and
/// `id` (reflow2's `has_word`).
fn has_word(hay: &str, term: &str) -> bool {
    hay.split(|c: char| !c.is_alphanumeric()).any(|w| w == term)
}

/// One tool's score: an exact name beats a part of a name beats a name's word started, then a description's word,
/// then an argument's name, each times how discriminating the word is, over the length (reflow2's `score_tool`).
fn score_tool(tool: &Listed, terms: &[(&str, f64)]) -> f64 {
    let name_lc = tool.name.to_lowercase();
    let mut score = 0.0;
    for (term, weight) in terms {
        let term = *term;
        if name_lc == term {
            score += 8.0 * weight;
        } else if name_lc.contains(term) {
            score += 5.0 * weight;
        } else if name_lc.split('_').any(|part| part.starts_with(term)) {
            score += 1.5 * weight;
        }
        if has_word(&tool.description_lc, term) {
            score += 2.0 * weight;
        }
        if tool
            .parameters
            .iter()
            .any(|p| has_word(&p.to_lowercase(), term))
        {
            score += weight;
        }
    }
    score / length_norm(tool.description_lc.len())
}

/// What a tool's raw score is divided by (reflow2's `length_norm`).
fn length_norm(description_lc_len: usize) -> f64 {
    (2.0 + description_lc_len as f64 / 200.0).ln()
}

/// The first sentence of a description, or its first 200 characters (reflow2's `trim_summary`).
fn trim_summary(description: &str) -> String {
    let flat = description.split_whitespace().collect::<Vec<_>>().join(" ");
    if let Some(end) = flat.find(". ").filter(|end| *end < 240) {
        return flat[..=end].to_string();
    }
    if flat.chars().count() <= 200 {
        return flat;
    }
    let cut: String = flat.chars().take(200).collect();
    format!("{cut}…")
}

// ---- A field's own words (reflow2's `field_terms.rs`) ----------------------------------------------------------

/// The words a term or a question is matched by: lowercased, split where `find_tools` splits a question.
fn words_of(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// Whether `phrase`'s words are in `words`, one after another and whole.
fn uses(words: &[&str], phrase: &[String]) -> bool {
    !phrase.is_empty()
        && words
            .windows(phrase.len())
            .any(|w| w.iter().zip(phrase).all(|(a, b)| *a == b.as_str()))
}

/// Whether `phrase` is written in a tool's lowercased description, as whole words.
fn written_in(description_lc: &str, phrase: &[String]) -> bool {
    let words: Vec<&str> = description_lc
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    uses(&words, phrase)
}

/// What the terms the question uses add to each tool, before the length, and the homes that explain it, by tool
/// (reflow2's `field_terms::hits`).
fn hits<'a>(
    query_words: &[&str],
    terms: &'a [Term],
    corpus: &[(String, String)],
) -> BTreeMap<&'static str, (f64, Vec<&'a schema::TermHome>)> {
    let n = corpus.len() as f64;
    let mut out: BTreeMap<&'static str, (f64, Vec<&'a schema::TermHome>)> = BTreeMap::new();
    for term in terms.iter().filter(|t| uses(query_words, &t.words)) {
        let df = corpus
            .iter()
            .filter(|(name, desc)| {
                term.tools.contains(&name.as_str()) || written_in(desc, &term.words)
            })
            .count() as f64;
        let weight = ((n + 1.0) / (df + 1.0)).ln().max(0.0);
        for tool in &term.tools {
            let slot = out.entry(*tool).or_default();
            slot.0 += TERM_HIT * weight;
            slot.1.push(&term.home);
        }
    }
    out
}

// ---- The schema's relations (reflow2's `find_relations.rs`) -----------------------------------------------------

/// Two spellings of one word: equal, or sharing a start of at least four letters that leaves no more than three over
/// on the longer (reflow2's `same_word`).
fn same_word(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let shorter = a.len().min(b.len());
    if shorter < 4 {
        return false;
    }
    let shared = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    shared >= 4.max(a.len().max(b.len()).saturating_sub(3))
}

fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// The words a relation is matched on: its hint and every field's word for it.
fn prose(spec: &schema::LinkTypeSpec) -> String {
    let mut text = spec.hint.clone().unwrap_or_default();
    for term in spec.also_called.values().flatten() {
        text.push(' ');
        text.push_str(&term.term);
    }
    one_name(&text.to_lowercase())
}

fn score_relation(relation: &Relation, weighted: &[(&str, f64)]) -> f64 {
    let spec = &relation.spec;
    let name = spec.link_type.to_lowercase();
    let parts: Vec<&str> = name.split('_').collect();
    let text = words(&relation.prose);
    let props: Vec<String> = spec
        .properties
        .iter()
        .flat_map(|p| words(&p.name))
        .collect();
    let ends: Vec<String> = spec
        .from
        .iter()
        .chain(&spec.to)
        .filter(|t| t.as_str() != "*")
        .map(|t| t.to_lowercase())
        .collect();
    let mut score = 0.0;
    for (term, weight) in weighted {
        let term = *term;
        if name == term {
            score += 8.0 * weight;
        } else if parts.iter().any(|p| same_word(term, p)) {
            score += 5.0 * weight;
        }
        if text.iter().any(|w| same_word(term, w)) {
            score += 2.0 * weight;
        }
        if props.iter().any(|w| same_word(term, w)) {
            score += weight;
        }
        if ends.iter().any(|e| same_word(term, e)) {
            score += ENDPOINT_HIT * weight;
        }
    }
    score / length_norm(relation.prose.len())
}

/// The call that draws a relation: its served typed tools, the items of `draw_edges` that draw it, and `create_edge`
/// always (reflow2's `draw_with`, which knows no items: there each is a tool of its own).
fn draw_with(link_type: &str) -> Value {
    let typed = writers::edge_type_writers(link_type);
    let generic = format!("create_edge with edge_type \"{link_type}\"");
    let how = match typed.as_slice() {
        [] => match writers::items_that_draw(link_type).as_slice() {
            [] => format!("{generic} (no typed tool draws it)"),
            [one] => format!("a `draw_edges` item `{one}`, or {generic}"),
            [first @ .., last] => {
                let first: Vec<String> = first.iter().map(|item| format!("`{item}`")).collect();
                format!(
                    "a `draw_edges` item {} or `{last}`, or {generic}",
                    first.join(", ")
                )
            }
        },
        [one] => format!("{one}, or {generic}"),
        many => format!("{} (any one), or {generic}", many.join(", ")),
    };
    json!({
        "how": how,
        "typed_tools": typed,
        "create_edge": {
            "edge_type": link_type,
            "from_id": "<id of the source node>",
            "to_id": "<id of the target node>",
        },
    })
}

/// The relations a question names, best first, at most [`RELATIONS_SHOWN`], each word weighed over the tools alone
/// (reflow2's `rank`).
fn rank(relations: &[Relation], terms: &[&str], tool_corpus: &[(String, String)]) -> Vec<Value> {
    let weighted = term_weights(terms, tool_corpus);
    let mut scored: Vec<(f64, &Relation)> = relations
        .iter()
        .map(|r| (score_relation(r, &weighted), r))
        .filter(|(s, _)| *s > 0.0)
        .collect();
    scored.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.1.spec.link_type.cmp(&b.1.spec.link_type))
    });
    let best = scored.first().map_or(0.0, |(s, _)| *s);
    scored
        .into_iter()
        .filter(|(s, _)| *s >= best * SHARE_OF_BEST)
        .take(RELATIONS_SHOWN)
        .map(|(score, r)| {
            json!({
                "relation": r.spec.link_type,
                "kind": "relation: an edge type in the schema, not a tool",
                "joins": { "from": r.spec.from, "to": r.spec.to },
                "means": r.spec.hint.as_deref().map(trim_summary),
                "draw_with": draw_with(&r.spec.link_type),
                "score": score,
            })
        })
        .collect()
}

/// The relations close enough to the top tool to be shown beside it; with no tool found, every one ranked stays
/// (reflow2's `close_to_the_top_tool`).
fn close_to_the_top_tool(relations: Vec<Value>, top_tool: f64) -> Vec<Value> {
    if top_tool <= 0.0 {
        return relations;
    }
    relations
        .into_iter()
        .filter(|r| {
            r["score"]
                .as_f64()
                .is_some_and(|s| s >= top_tool * CLOSE_TO_THE_TOP_TOOL)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_summary_is_the_first_sentence_or_the_first_200_characters() {
        assert_eq!(trim_summary("One.  Two. Three"), "One.");
        let long = "a".repeat(250);
        assert_eq!(trim_summary(&long), format!("{}…", "a".repeat(200)));
        assert_eq!(trim_summary("no stop here"), "no stop here");
    }

    #[test]
    fn a_word_is_matched_whole_and_a_word_in_every_tool_weighs_nothing() {
        assert!(has_word("a capability_id here", "capability"));
        assert!(!has_word("interface", "in"));
        let corpus = vec![
            ("a".to_string(), "the one".to_string()),
            ("b".to_string(), "the two".to_string()),
        ];
        let w = term_weights(&["the", "one"], &corpus);
        assert_eq!(w[0].1, 0.0);
        assert!(w[1].1 > 0.0);
    }

    #[test]
    fn a_question_that_names_the_program_either_way_finds_the_same() {
        for (theirs, ours) in [
            (
                "how has this project been using reflow2",
                "how has this project been using flo2-core",
            ),
            (
                "which Reflow2 wrote this file",
                "which Flo2-Core wrote this file",
            ),
        ] {
            let (mut a, mut b) = (found(theirs, 76), found(ours, 76));
            assert!(a["count"].as_u64().unwrap() > 0);
            for reply in [&mut a, &mut b] {
                reply["query"] = Value::Null;
            }
            assert_eq!(a, b);
        }
    }

    #[test]
    fn two_spellings_of_one_word_are_the_same_word() {
        assert!(same_word("capabilities", "capability"));
        assert!(same_word("operated", "operates"));
        assert!(!same_word("uses", "causes"));
        assert!(!same_word("part", "participates"));
    }

    #[test]
    fn the_index_holds_the_tools_listed_without_echo_or_the_bulk_sentence() {
        let index = index();
        assert_eq!(index.tools.len(), crate::list::captured().len());
        for tool in &index.tools {
            assert!(!tool.parameters.iter().any(|p| p == ECHO), "{}", tool.name);
            assert!(
                !tool.description_lc.contains("many at once: `draw_edges`"),
                "{}",
                tool.name
            );
        }
    }
}
