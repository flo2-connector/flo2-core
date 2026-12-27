//! The replies of a call on a hub, put together (interface 8, section 3, "What `hub` puts in the reply"; detailed
//! design 9, "Where a call is aimed, and the replies put together", and choices H3 and H5).
//!
//! **Marks.** An id a member's reply holds comes back to the hub's caller with the member's id and a colon in front of
//! it, so the caller can pass it back and the call goes to that member. Which texts are ids is reflow2's rule, small
//! and stated in [`mark`]; a name and prose are never changed.
//!
//! **Every design.** A read on the hub and each member it may read answers each design's reply under `by_design`; for
//! `search_design` it is one list of hits, ranked by score ([`merged_search`]). A design not reached in time is named
//! with why, and one that refused or could not be opened has its words in its place: none is left out, or read as
//! empty.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/service/view.rs` (`prefix_ids`, `prefix_held_values`,
//! `prefix_ids_in_text`, `looks_like_an_id`, `names_a_node_elsewhere`, `View`, `not_reached_entry`, and the notes of
//! `route` and `within_budget`), in its words.

use std::collections::{BTreeMap, BTreeSet};

use graph::{ById, Reader};
use serde_json::{Map, Value, json};

use crate::aim::MEMBER;
use crate::clock::Clock;
use crate::finder::Members;
use crate::pins::{NotSearched, Pinned, Pins};

/// The field a change's spread carried into other designs stands under: each entry's ids carry that design's mark
/// already, so a member's is never put on them.
const ACROSS_DESIGNS: &str = "across_designs";

// ---- marks ----------------------------------------------------------------------------------------------------------

/// Which ids are a member's: those the call passed with its mark, and those the member holds a record by.
#[derive(Debug)]
pub struct Its<'a> {
    member: &'a str,
    /// The ids the call passed.
    passed: &'a BTreeSet<String>,
    view: &'a dyn Reader,
    /// What was looked up already: each id is read once for a reply.
    looked: BTreeMap<String, bool>,
}

impl<'a> Its<'a> {
    /// The ids of `member`, read through `view`, a view of it, and those the call `passed` with its mark.
    pub fn new(member: &'a str, view: &'a dyn Reader, passed: &'a BTreeSet<String>) -> Self {
        Self {
            member,
            passed,
            view,
            looked: BTreeMap::new(),
        }
    }

    fn holds(&mut self, text: &str) -> bool {
        if self.passed.contains(text) {
            return true;
        }
        if !looks_like_an_id(text) {
            return false;
        }
        if let Some(known) = self.looked.get(text) {
            return *known;
        }
        // An id that cannot be read is not said to be the member's, as in reflow2.
        let held = !matches!(self.view.record_by_id(text), Ok(ById::Absent) | Err(_));
        self.looked.insert(text.to_string(), held);
        held
    }

    /// Mark the ids in a member's reply.
    pub fn mark(&mut self, reply: &mut Value) {
        mark(reply, self.member);
        let member = self.member;
        mark_held(reply, member, &mut |text| self.holds(text));
    }

    /// Mark the ids that stand in a refusal's words.
    pub fn mark_words(&mut self, words: &str) -> String {
        let member = self.member;
        mark_words(words, member, &mut |text| self.holds(text))
    }
}

/// Whether a text could be a record's id: ids are `type:slug`, so one holds a colon and no space, and is short. Only
/// such a text is looked up.
fn looks_like_an_id(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 512
        && text.contains(':')
        && !text.contains(char::is_whitespace)
}

/// The rule by a field's name:
///
/// - a text under `id`, or a name that ends in `_id`, is a record's id and is marked;
/// - so is each text of a list under a name that ends in `_ids`;
/// - under `drawn`, `edges_drawn` and `edges_already_present` each text is a link said as `A REL B`, and A and B are
///   marked;
/// - a name that ends in `graph_id` or `graph_ids` names a design and not a record, and is left;
/// - an id that a record of another design is named by is that design's, and is left: `<p>_node_id` in an object that
///   names its design in a `<p>`, `<p>_design` or `<p>_graph_id` that is not empty.
///
/// An empty text, or one that carries the mark already, is left as it is.
fn mark(value: &mut Value, member: &str) {
    match value {
        Value::Object(map) => {
            let elsewhere = named_elsewhere(map);
            for (key, value) in map.iter_mut() {
                if elsewhere.contains(key) || key == ACROSS_DESIGNS {
                    continue;
                }
                let is_link = matches!(
                    key.as_str(),
                    "drawn" | "edges_drawn" | "edges_already_present"
                );
                let is_id = key == "id" || (key.ends_with("_id") && !key.ends_with("graph_id"));
                let is_list = is_link || (key.ends_with("_ids") && !key.ends_with("graph_ids"));
                match value {
                    Value::String(id) if is_id => *id = marked(id, member),
                    Value::Array(items) if is_list => {
                        for item in items {
                            match item {
                                Value::String(link) if is_link => {
                                    *link = marked_link(link, member);
                                }
                                Value::String(id) => *id = marked(id, member),
                                other => mark(other, member),
                            }
                        }
                    }
                    other => mark(other, member),
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|v| mark(v, member)),
        _ => {}
    }
}

/// The rule by what the member holds: any whole text that is an id of the member's is marked, whatever it stands
/// under, but for a design's id, a name (words, even when the words are the id) and an id of another design's.
fn mark_held(value: &mut Value, member: &str, holds: &mut impl FnMut(&str) -> bool) {
    match value {
        Value::String(text) => {
            if !carries(text, member) && holds(text) {
                *text = marked(text, member);
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|v| mark_held(v, member, holds)),
        Value::Object(map) => {
            let elsewhere = named_elsewhere(map);
            for (key, value) in map.iter_mut() {
                let is_name = key == "name" || key.ends_with("_name");
                let is_design = key.ends_with("graph_id") || key.ends_with("graph_ids");
                if elsewhere.contains(key) || key == ACROSS_DESIGNS || is_name || is_design {
                    continue;
                }
                mark_held(value, member, holds);
            }
        }
        _ => {}
    }
}

/// The member's ids marked where they stand in a refusal's words. A word is what stands between two spaces; the
/// quotes, brackets and stops round an id are kept, and the id between them is marked.
fn mark_words(words: &str, member: &str, holds: &mut impl FnMut(&str) -> bool) -> String {
    const OPENS: &[char] = &['"', '\'', '`', '(', '[', '{', '<'];
    const CLOSES: &[char] = &[
        '"', '\'', '`', ')', ']', '}', '>', ',', ';', '.', ':', '!', '?',
    ];
    words
        .split_inclusive(char::is_whitespace)
        .map(|piece| {
            let word = piece.trim_end_matches(char::is_whitespace);
            let inner = word.trim_start_matches(OPENS);
            let id = inner.trim_end_matches(CLOSES);
            if id.is_empty() || carries(id, member) || !holds(id) {
                return piece.to_string();
            }
            let before = &word[..word.len() - inner.len()];
            let after = &piece[before.len() + id.len()..];
            format!("{before}{member}:{id}{after}")
        })
        .collect()
}

/// The names in `map` of an id that lives in another design, which the same object names.
fn named_elsewhere(map: &Map<String, Value>) -> BTreeSet<String> {
    map.keys()
        .filter(|key| {
            key.strip_suffix("_node_id").is_some_and(|of| {
                [
                    of.to_string(),
                    format!("{of}_design"),
                    format!("{of}_graph_id"),
                ]
                .iter()
                .any(|name| {
                    map.get(name)
                        .and_then(Value::as_str)
                        .is_some_and(|design| !design.is_empty())
                })
            })
        })
        .cloned()
        .collect()
}

fn carries(text: &str, member: &str) -> bool {
    text.strip_prefix(member)
        .is_some_and(|rest| rest.starts_with(':'))
}

fn marked(id: &str, member: &str) -> String {
    if id.is_empty() || carries(id, member) {
        id.to_string()
    } else {
        format!("{member}:{id}")
    }
}

/// `A REL B` with both ends marked; a text of fewer than three words is marked whole, as an id.
fn marked_link(link: &str, member: &str) -> String {
    match (link.find(' '), link.rfind(' ')) {
        (Some(first), Some(last)) if first < last => format!(
            "{}{}{}",
            marked(&link[..first], member),
            &link[first..=last],
            marked(&link[last + 1..], member)
        ),
        _ => marked(link, member),
    }
}

// ---- one design -----------------------------------------------------------------------------------------------------

/// The note on the reply of a call that ran on one member.
pub fn ran_on(member: &str) -> String {
    format!(
        "This call ran on design {member} alone, a member of this hub's view. Ids that design holds carry its \
         graph_id as a prefix ('{member}:<id>'); pass one back through this hub, or pass `{MEMBER}: \"{member}\"`, and \
         the call goes to {member} again."
    )
}

/// The note on the reply of a read that ran on a pinned design, read from its export at `path` (reflow2's `route`).
pub fn read_from_its_export(design: &str, path: &str) -> String {
    format!(
        "This read ran on design {design} alone, from its committed export at {path}, read-only: the design as of when \
         that export was taken, not its live store. Ids that design holds carry its graph_id as a prefix \
         ('{design}:<id>'); pass one back here, or pass `{MEMBER}: \"{design}\"`, and the read goes to that export \
         again."
    )
}

/// `note`, on a reply asked for again at `asked` characters so that it fits `size` with what the hub adds.
pub fn held_to(note: &str, size: usize, asked: usize) -> String {
    format!(
        "{note} This reply was held to budget_chars {size} with what the hub adds counted (each id's design prefix \
         and this note): the design was asked at {asked}."
    )
}

// ---- every design ---------------------------------------------------------------------------------------------------

/// One design's answer to a call on every design, its ids marked.
#[derive(Debug, Clone, PartialEq)]
pub enum Part {
    /// Data.
    Data(Value),
    /// Words: a document, or a reply that holds no data.
    Words(String),
    /// Why it did not answer: its refusal, or why it could not be opened.
    Refused(String),
}

/// The answers of a call on every design of a hub, as they come in.
#[derive(Debug, Clone)]
pub struct Answers<'a> {
    tool: &'a str,
    members: &'a Members,
    clock: Clock,
    /// Each design that answered, or said why it did not, in the order they were asked.
    parts: Vec<(String, Part)>,
    /// Each design not reached in time, and whether its turn had begun.
    not_reached: Vec<(String, bool)>,
}

impl<'a> Answers<'a> {
    /// None yet, of a call to `tool`.
    pub fn new(tool: &'a str, members: &'a Members, clock: Clock) -> Self {
        Self {
            tool,
            members,
            clock,
            parts: Vec::new(),
            not_reached: Vec::new(),
        }
    }

    /// `design` answered this.
    pub fn answered(&mut self, design: &str, part: Part) {
        self.parts.push((design.to_string(), part));
    }

    /// `design` was not reached in time; `begun` when its turn had begun.
    pub fn not_reached(&mut self, design: &str, begun: bool) {
        self.not_reached.push((design.to_string(), begun));
    }

    /// The reply to any tool but `search_design`: each design's own, under `by_design`, and the sentence that says it
    /// is several designs'.
    pub fn by_design(mut self) -> (Value, String) {
        let parts = std::mem::take(&mut self.parts);
        let hub = &self.members.hub;
        let tool = self.tool;
        let asked: Vec<&str> = parts.iter().map(|(id, _)| id.as_str()).collect();
        let sentence = format!(
            "This reply is a VIEW over {} designs ({}): `{tool}` answered by each in turn, under `by_design`.{}",
            asked.len(),
            asked.join(", "),
            self.partly()
        );
        let note = format!(
            "A VIEW over hub {hub} and its members: `{tool}` ran on each design in turn, and `by_design` holds each \
             design's own reply, keyed by graph_id ({hub} is the hub). Ids in a member's reply carry its graph_id as \
             a prefix ('<graph_id>:<id>'); pass one back through this hub and the call goes to that design alone.{}{}",
            self.not_asked(),
            self.partly()
        );
        let by_design: Map<String, Value> = parts
            .into_iter()
            .map(|(id, part)| {
                let reply = match part {
                    Part::Data(data) => data,
                    Part::Words(text) => json!({ "text": text }),
                    Part::Refused(why) => json!({ "error": why }),
                };
                (id, reply)
            })
            .collect();
        let mut reply = Map::new();
        reply.insert("view".into(), json!(self.members.named));
        reply.insert("by_design".into(), Value::Object(by_design));
        reply.insert("unreachable".into(), json!(self.members.not_readable));
        reply.insert("view_note".into(), json!(note));
        self.name_the_not_reached(&mut reply);
        (Value::Object(reply), sentence)
    }

    /// The reply to `search_design`: every design's hits in one list, by score (choice H5). Each design was asked with
    /// the caller's own `limit`, so the first `limit` of the list are the first of all; what falls off its end is
    /// counted. The scores are each design's own, and the reply says so. Equal scores keep the order of the designs,
    /// the hub first, and each design's own order within it. `limit` and what a search says beside its hits are read
    /// from the designs' own replies. `tracked` is the note on `tracked_designs`, when it was asked for.
    pub fn merged_search(&self, tracked: Option<&str>) -> Value {
        let mut hits: Vec<Value> = Vec::new();
        let mut stale: Vec<Value> = Vec::new();
        let (mut found_in, mut failed) = (Map::new(), Map::new());
        let (mut hints, mut rebuilt) = (Map::new(), Map::new());
        let mut searched: Vec<&str> = Vec::new();
        let mut pinned: Vec<Value> = Vec::new();
        let mut records = 0;
        let mut limit = Value::Null;
        for (id, part) in &self.parts {
            let reply = match part {
                Part::Data(reply) => reply,
                Part::Words(why) | Part::Refused(why) => {
                    failed.insert(id.clone(), json!(why));
                    continue;
                }
            };
            let listed = |name: &str| reply[name].as_array().cloned().unwrap_or_default();
            let own = listed("hits");
            if !own.is_empty() {
                found_in.insert(id.clone(), json!(own.len()));
            }
            hits.extend(own.into_iter().map(|hit| with(hit, "design", id)));
            // `stale` holds records' ids under a name the rule on names does not know, so they are marked here.
            let is_member = *id != self.members.hub;
            stale.extend(listed("stale").into_iter().map(|one| match one {
                Value::String(one) if is_member => json!(marked(&one, id)),
                other => other,
            }));
            records += reply["searched"].as_u64().unwrap_or(0);
            if limit.is_null() {
                limit = reply["limit"].clone();
            }
            for (name, kept) in [("loop_hint", &mut hints), ("index_rebuilt", &mut rebuilt)] {
                if let Some(said) = reply.get(name) {
                    kept.insert(id.clone(), said.clone());
                }
            }
            pinned.extend(
                listed("not_searched")
                    .into_iter()
                    .map(|pin| with(pin, "pinned_by", id)),
            );
            searched.push(id);
        }
        // A pinned design that was searched, or is a member and named as such, was not left out; another is named
        // once, by the first design that pins it.
        let mut seen = BTreeSet::new();
        pinned.retain(|pin| {
            let design = pin["design"].as_str().unwrap_or_default();
            !searched.contains(&design)
                && !self.members.named.iter().any(|m| m == design)
                && seen.insert(design.to_string())
        });
        let score = |hit: &Value| hit["score"].as_f64().unwrap_or(f64::NEG_INFINITY);
        hits.sort_by(|a, b| score(b).total_cmp(&score(a)));
        let ranked = hits.len();
        if let Some(limit) = limit.as_u64() {
            hits.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
        }
        let withheld = ranked - hits.len();
        let note = format!(
            "search_design through hub {}'s view: every design's hits ranked together by score, each member's node_id \
             prefixed with its graph_id ('<graph_id>:<id>') and the hub's own unprefixed; `design` names where each \
             hit came from. Scores come from each design's own index, so the order across designs is a guide, not a \
             measurement. The one `limit` bounds this merged list: each design was asked for that many, `found_in` \
             says how many each design with hits returned (a design at the limit may hold more), `searched` how many \
             nodes the searches ran over in all, and `hits_withheld` counts the ranked hits that fell outside it — \
             raise `limit`, or search a member's own address, to see them.{}{}",
            self.members.hub,
            self.not_asked(),
            self.partly()
        );
        let nothing = hits.is_empty();
        let mut reply = Map::new();
        reply.insert("hits".into(), Value::Array(hits));
        reply.insert("limit".into(), limit);
        reply.insert("hits_withheld".into(), json!(withheld));
        reply.insert("found_in".into(), Value::Object(found_in));
        reply.insert("searched".into(), json!(records));
        reply.insert("designs_searched".into(), json!(searched));
        reply.insert("stale".into(), Value::Array(stale));
        reply.insert("unreachable".into(), json!(self.members.not_readable));
        reply.insert("view_note".into(), json!(note));
        if nothing {
            let why = if self.not_reached.is_empty() {
                "no design in the view matched the query; `searched` says how many nodes the searches ran over in all"
                    .to_string()
            } else {
                format!(
                    "no design SEARCHED matched the query, and {} design(s) of the view were not reached in time \
                     (`not_reached`), so this is not an answer for them; `searched` says how many nodes the searches \
                     ran over",
                    self.not_reached.len()
                )
            };
            reply.insert("empty_because".into(), json!(why));
        }
        for (name, kept) in [
            ("failed", failed),
            ("loop_hints", hints),
            ("index_rebuilt", rebuilt),
        ] {
            if !kept.is_empty() {
                reply.insert(name.into(), Value::Object(kept));
            }
        }
        if !pinned.is_empty() {
            reply.insert(
                "not_searched_note".into(),
                json!(crate::pins::not_searched_note(pinned.len(), true)),
            );
            reply.insert("not_searched".into(), Value::Array(pinned));
        }
        if let Some(tracked) = tracked {
            reply.insert("tracked_note".into(), json!(tracked));
        }
        self.name_the_not_reached(&mut reply);
        Value::Object(reply)
    }

    /// The reply to `search_design` with `tracked_designs` on a person's own machine, and the sentence beside it: the
    /// hits of the design the call came to and of each design it pins whose export was read (`searched`, the members of
    /// these answers), in one list; with the pinned designs that were not searched (`unsearched`), and those the
    /// searched ones pin in turn, which are not followed (reflow2's `tracked::search`).
    pub fn over_pins(
        &self,
        pins: &Pins,
        searched: &[&Pinned],
        unsearched: Vec<NotSearched>,
    ) -> (Value, String) {
        let Value::Object(mut reply) = self.merged_search(None) else {
            return (Value::Null, String::new());
        };
        let here = &pins.here;
        let text = |pin: &Value, name: &str| pin[name].as_str().unwrap_or_default().to_string();
        let beyond = match reply.remove("not_searched") {
            Some(Value::Array(beyond)) => beyond,
            _ => Vec::new(),
        };
        let mut unsearched: Vec<Value> = unsearched.iter().map(|pin| json!(pin)).collect();
        for mut pin in beyond {
            let (by, design) = (text(&pin, "pinned_by"), text(&pin, "design"));
            // This design's own pins are in `unsearched` or were searched; and it is not beyond itself.
            if by == *here || design == *here || pins.named(&design).is_some() {
                continue;
            }
            pin["state"] = json!("not_followed");
            pin["why"] = json!(format!(
                "pinned by design {by}, whose export was searched; a pinned design's own pins are not followed from \
                 here, so search {design} where it is held"
            ));
            unsearched.push(pin);
        }
        for only_of_a_hub in ["view", "unreachable", "view_note", "not_searched_note"] {
            reply.remove(only_of_a_hub);
        }
        let (read, missed) = (searched.len(), unsearched.len());
        let not_these = if missed == 0 {
            "Every design it pins was searched.".to_string()
        } else {
            format!(
                "{missed} design(s) it pins were NOT searched, each named in `not_searched` with its `state` and why, \
                 so a hit missing here says nothing about them."
            )
        };
        if reply.contains_key("empty_because") {
            reply.insert(
                "empty_because".into(),
                json!(format!(
                    "no design searched matched the query: this design and {read} pinned design(s) read from their \
                     exports; `searched` says how many nodes the searches ran over in all. {not_these}"
                )),
            );
        }
        reply.insert(
            "view_note".into(),
            json!(format!(
                "search_design over this design ({here}) and the {read} design(s) it pins whose committed exports were \
                 read on this machine (`read_from`), read-only and as of when each was exported: every design's hits \
                 ranked together by score, `design` naming where each came from, a pinned design's node_id prefixed \
                 with its graph_id ('<graph_id>:<id>', which get_node opens) and this design's own unprefixed. Scores \
                 come from each design's own index, so the order across designs is a guide, not a measurement. The one \
                 `limit` bounds the merged list: `found_in` says how many each design with hits returned and \
                 `hits_withheld` counts what fell outside it. {not_these}"
            )),
        );
        let of_each = |what: fn(&Pinned) -> &str| -> Value {
            searched
                .iter()
                .map(|pin| (pin.design.clone(), json!(what(pin))))
                .collect::<Map<String, Value>>()
                .into()
        };
        reply.insert(
            "read_from".into(),
            of_each(|pin| pin.read_at.export.as_deref().unwrap_or_default()),
        );
        reply.insert("design_names".into(), of_each(|pin| &pin.name));
        reply.insert("not_searched".into(), Value::Array(unsearched));
        let sentence = format!(
            "search_design over this design and {read} pinned design(s) read from their committed exports, the hits \
             merged and ranked together; {missed} pinned design(s) not searched."
        );
        (Value::Object(reply), sentence)
    }

    /// The sentence beside a merged search's reply, which says which designs it was over, as `reply` names them once
    /// it is held to its size.
    pub fn search_sentence(&self, reply: &Value) -> String {
        let designs: Vec<&str> = reply["designs_searched"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        format!(
            "This reply is a VIEW: search_design over {} design(s) ({}), the hits merged and ranked together.{}",
            designs.len(),
            designs.join(", "),
            self.partly()
        )
    }

    /// What a reply says of the designs not reached in time; nothing when every one was.
    fn partly(&self) -> String {
        if self.not_reached.is_empty() {
            return String::new();
        }
        let named: Vec<&str> = self.not_reached.iter().map(|(id, _)| id.as_str()).collect();
        format!(
            " PARTIAL: {} design(s) were not reached in time ({}) — the hub's time budget ran out first — and are named \
             in `not_reached`, each with the call that reaches it alone; nothing they hold is in this answer, and no \
             count here covers them (`time_budget`).",
            named.len(),
            named.join(", ")
        )
    }

    /// What a reply says of the members the caller may not read; nothing when there are none.
    fn not_asked(&self) -> String {
        if self.members.not_readable.is_empty() {
            return String::new();
        }
        format!(
            " {} member(s) the caller may not read are named in `unreachable` and were not asked.",
            self.members.not_readable.len()
        )
    }

    /// The designs not reached in time, each with why and the call that reaches it alone, and the clock.
    fn name_the_not_reached(&self, reply: &mut Map<String, Value>) {
        if self.not_reached.is_empty() {
            return;
        }
        let tool = self.tool;
        let named: Vec<Value> = self
            .not_reached
            .iter()
            .map(|(design, begun)| {
                json!({
                    "design": design,
                    "why": "budget",
                    "started": begun,
                    "call": format!(
                        "{tool} with {MEMBER}: \"{design}\" through this hub's address, or {tool} on design \
                         {design}'s own address"
                    ),
                })
            })
            .collect();
        let designs = 1 + self.members.readable.len();
        reply.insert("time_budget".into(), self.clock.block(named.len(), designs));
        reply.insert("not_reached".into(), Value::Array(named));
    }
}

/// `value` with `name` naming a design, when it is an object.
fn with(mut value: Value, name: &str, design: &str) -> Value {
    if let Some(map) = value.as_object_mut() {
        map.insert(name.to_string(), json!(design));
    }
    value
}

/// What a search through a hub says of `tracked_designs`, which adds nothing there.
pub const TRACKED_DESIGNS: &str = "`tracked_designs` searches the designs a design PINS, read from their committed \
     exports on the machine serving it. Through a hub's address every member of the view is already searched, live, so \
     it changes nothing here.";

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    /// reflow2's own cases of the rule by a field's name.
    #[test]
    fn the_rule_by_name_marks_ids_lists_of_ids_and_the_ends_of_links_and_nothing_else() {
        let mut v = json!({
            "id": "req:a", "node_id": "req:b", "graph_id": "g", "imported_graph_id": "g",
            "affected_ids": ["req:d", {"to_id": "req:e"}], "readable_graph_ids": ["g"],
            "edges_drawn": ["dec:a DEPENDS_ON dec:b"], "drawn": ["one"], "statement": "req:a is free text",
            "nested": [{"to_id": "req:f", "name": "req:g"}], "empty_id": "", "already_id": "G:req:h", "count_id": 3,
            "linked": [{"node_id": "ref:x", "design": "OTHER", "design_node_id": "req:far"}],
            "sent": {"to_design": "OTHER", "to_node_id": "req:t"},
            "received": {"from_design": "", "from_node_id": "req:u"},
            "properties": {"design_graph_id": "OTHER", "design_node_id": "req:v"},
            "across_designs": [{"node_id": "OTHER:req:w"}]
        });
        mark(&mut v, "G");
        assert_eq!(
            v,
            json!({
                "id": "G:req:a", "node_id": "G:req:b", "graph_id": "g", "imported_graph_id": "g",
                "affected_ids": ["G:req:d", {"to_id": "G:req:e"}], "readable_graph_ids": ["g"],
                "edges_drawn": ["G:dec:a DEPENDS_ON G:dec:b"], "drawn": ["G:one"], "statement": "req:a is free text",
                "nested": [{"to_id": "G:req:f", "name": "req:g"}], "empty_id": "", "already_id": "G:req:h",
                "count_id": 3,
                "linked": [{"node_id": "G:ref:x", "design": "OTHER", "design_node_id": "req:far"}],
                "sent": {"to_design": "OTHER", "to_node_id": "req:t"},
                "received": {"from_design": "", "from_node_id": "G:req:u"},
                "properties": {"design_graph_id": "OTHER", "design_node_id": "req:v"},
                "across_designs": [{"node_id": "OTHER:req:w"}]
            })
        );
    }

    /// reflow2's own cases of the rule by what the member holds, in data and in a refusal's words.
    #[test]
    fn a_whole_text_or_a_refusals_word_that_is_an_id_the_member_holds_is_marked() {
        let mut holds = |s: &str| ["req:a", "inf:s", "req:passed"].contains(&s);
        let mut v = json!({
            "assumes": ["req:a"], "cases": [{"case": "inf:s"}], "statement": "req:a is prose", "free": "not:held",
            "graph_id": "req:a", "name": "req:a", "premise_name": "req:a", "already": "G:req:a",
            "linked": {"design": "OTHER", "design_node_id": "req:a"}, "across_designs": ["req:a"]
        });
        mark_held(&mut v, "G", &mut holds);
        assert_eq!(
            v,
            json!({
                "assumes": ["G:req:a"], "cases": [{"case": "G:inf:s"}], "statement": "req:a is prose",
                "free": "not:held", "graph_id": "req:a", "name": "req:a", "premise_name": "req:a",
                "already": "G:req:a", "linked": {"design": "OTHER", "design_node_id": "req:a"},
                "across_designs": ["req:a"]
            })
        );
        assert_eq!(
            mark_words(
                "no node 'req:passed' (premise of inf:s): see req:a, req:a. and `req:a`;\n  not:held  G:req:a  stays",
                "G",
                &mut holds
            ),
            "no node 'G:req:passed' (premise of G:inf:s): see G:req:a, G:req:a. and `G:req:a`;\n  not:held  G:req:a  \
             stays"
        );
    }

    fn hub() -> Members {
        Members {
            hub: "H".into(),
            named: ["B", "D", "A"].map(String::from).to_vec(),
            readable: ["B", "A"].map(String::from).to_vec(),
            not_readable: vec!["D".into()],
        }
    }

    /// Choice H5: by each design's own score, equal scores in the order the designs were asked, cut to the caller's
    /// one limit with what was cut counted; a design that did not answer is named and never read as empty.
    #[test]
    fn a_merged_search_is_one_list_by_score_and_names_each_design_that_did_not_answer() {
        let members = hub();
        let mut answers = Answers::new(
            "search_design",
            &members,
            Clock::start(Instant::now(), None),
        );
        let hit = |id: &str, score: f64| json!({"node_id": id, "score": score});
        let found = |hits: Vec<Value>, stale: &[&str]| {
            Part::Data(
                json!({"hits": hits, "limit": 3, "searched": 5, "stale": stale,
                "not_searched": [{"design": "A"}, {"design": "P"}, {"design": "D"}]}),
            )
        };
        answers.answered(
            "H",
            found(vec![hit("req:h", 1.0), hit("req:i", 0.5)], &["req:h"]),
        );
        answers.answered("B", Part::Refused("B is busy".into()));
        answers.answered(
            "A",
            found(vec![hit("A:req:a", 2.0), hit("A:req:b", 1.0)], &["req:a"]),
        );
        let reply = answers.merged_search(None);
        let ids: Vec<&Value> = reply["hits"]
            .as_array()
            .unwrap()
            .iter()
            .map(|h| &h["node_id"])
            .collect();
        assert_eq!(ids, ["A:req:a", "req:h", "A:req:b"]);
        assert_eq!(reply["hits"][1]["design"], "H");
        assert_eq!(
            (&reply["hits_withheld"], &reply["searched"]),
            (&json!(1), &json!(10))
        );
        assert_eq!(reply["failed"], json!({"B": "B is busy"}));
        assert_eq!(reply["designs_searched"], json!(["H", "A"]));
        assert_eq!(reply["unreachable"], json!(["D"]));
        assert_eq!(reply["stale"], json!(["req:h", "A:req:a"]));
        // P alone is outside the hub, and is named once, by the first that pins it.
        assert_eq!(
            reply["not_searched"],
            json!([{"design": "P", "pinned_by": "H"}])
        );
    }

    /// Interface 8, rule 5: a design not reached in time is named in either reply, with the call that reaches it.
    #[test]
    fn a_design_not_reached_in_time_is_named_and_the_reply_is_said_to_be_partial() {
        let members = hub();
        let mut answers = Answers::new("get_node", &members, Clock::start(Instant::now(), None));
        answers.answered("H", Part::Words("a document".into()));
        answers.not_reached("B", true);
        answers.not_reached("A", false);
        let searched = answers.merged_search(None);
        let (reply, sentence) = answers.by_design();
        assert_eq!(reply["by_design"], json!({"H": {"text": "a document"}}));
        for reply in [reply, searched] {
            assert_eq!(reply["not_reached"][0]["design"], "B");
            assert_eq!(reply["not_reached"][0]["started"], true);
            assert_eq!(reply["not_reached"][1]["started"], false);
            assert_eq!(reply["time_budget"]["complete"], false);
            assert!(
                reply["view_note"]
                    .as_str()
                    .unwrap()
                    .contains("PARTIAL: 2 design(s)")
            );
        }
        assert!(
            sentence.contains("were not reached in time (B, A)"),
            "{sentence}"
        );
    }
}
