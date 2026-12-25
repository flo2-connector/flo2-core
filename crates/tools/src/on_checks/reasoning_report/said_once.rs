//! A page of `reasoning_report` says each premise's reason once, and each advice once with the ids it is for.
//!
//! A premise's row carries the leading clause of its reason; the whole reason is on the page once, under the premise's id;
//! and an advice that a reason would repeat for every citation nobody checked is said once, with every id it is for. Only
//! reasons are moved, and none is dropped: what a claim says, a step's warrant and a premise's name stay where they are.
//!
//! Drawn from reflow2 0.105.0's `crates/reflow2-mcp/src/said_once.rs`, with its words.

use std::collections::{BTreeMap, BTreeSet};

use checks::reports::reasoning_report::{CITED_UNVERIFIED, EVIDENCE_UNVERIFIED};
use serde_json::{Map, Value, json};

/// The reasons moved out of the rows, by the premise they are of.
pub(super) type Moved = BTreeMap<String, String>;

/// A reason this short is its own reading, and is never moved.
const SHORT_ENOUGH: usize = 100;

/// Where a reason's leading clause ends: at the first of these that it holds.
const CLAUSE_ENDS: [&str; 5] = [": ", "; ", ", under the", ", resting on", " — "];

/// What `premise_whys` is, said on a page that carries it.
const PREMISE_WHYS_NOTE: &str = "Each premise row says its reason in short (its `why`, the reason's leading clause); the \
     full reason of every premise on this page whose reason is longer is here ONCE, keyed by the premise's id. A premise \
     reads the same in every step that takes it up. A premise that is itself a claim on this page is not repeated here: \
     its own row's `why` says it in full.";

/// An advice that a reason may carry.
struct Advice {
    key: &'static str,
    /// As a reason says it.
    says: &'static str,
    /// What the reason says in its place.
    instead: &'static str,
}

const ADVICES: [Advice; 2] = [
    Advice {
        key: "cited_unverified",
        says: CITED_UNVERIFIED,
        instead: "cited, unverified (said once in `advisories`: cited_unverified)",
    },
    Advice {
        key: "evidence_unverified",
        says: EVIDENCE_UNVERIFIED,
        instead: ", unverified (said once in `advisories`: evidence_unverified)",
    },
];

/// The leading clause of a reason, which is never cut inside itself; all of a reason that is short or has one clause.
fn leading_clause(why: &str) -> &str {
    if why.chars().count() <= SHORT_ENOUGH {
        return why;
    }
    let end = CLAUSE_ENDS.iter().filter_map(|m| why.find(m)).min();
    &why[..end.unwrap_or(why.len())]
}

/// Cut the reason of every premise in one claim's row to its leading clause, and give back the whole ones.
pub(super) fn move_the_reasons(claim: &mut Value) -> Moved {
    let mut moved = Moved::new();
    let steps = claim.get_mut("support").and_then(Value::as_array_mut);
    let premises = steps
        .into_iter()
        .flatten()
        .filter_map(|step| step.get_mut("premises").and_then(Value::as_array_mut))
        .flatten();
    for premise in premises {
        let (Some(id), Some(why)) = (premise["id"].as_str(), premise["why"].as_str()) else {
            continue;
        };
        let clause = leading_clause(why);
        if clause != why {
            let clause = json!(clause);
            moved.insert(id.to_string(), why.to_string());
            premise["why"] = clause;
        }
    }
    moved
}

/// Put on the page the whole reasons of its premises, and say each advice once. A premise that is a claim on the page, whose
/// own row says its reason whole, is not said again.
pub(super) fn say_once<'m>(
    page: &mut Map<String, Value>,
    moved: impl IntoIterator<Item = &'m Moved>,
) {
    let mut whys = Moved::new();
    for (id, why) in moved.into_iter().flatten() {
        whys.entry(id.clone()).or_insert_with(|| why.clone());
    }
    let claims = page.get("claims").and_then(Value::as_array);
    for claim in claims.into_iter().flatten() {
        let (Some(id), Some(said)) = (claim["id"].as_str(), claim["why"].as_str()) else {
            continue;
        };
        if whys.get(id).is_some_and(|why| said.contains(why.as_str())) {
            whys.remove(id);
        }
    }
    let mut applies_to: [BTreeSet<String>; 2] = Default::default();
    for (key, value) in page.iter_mut() {
        point_to_the_advice(value, key == "why", None, &mut applies_to);
    }
    if !whys.is_empty() {
        for (id, why) in &mut whys {
            point_in(why, Some(id), &mut applies_to);
        }
        page.insert("premise_whys".into(), json!(whys));
        page.insert("premise_whys_note".into(), json!(PREMISE_WHYS_NOTE));
    }
    let said: Vec<Value> = ADVICES
        .iter()
        .zip(&applies_to)
        .filter(|(_, ids)| !ids.is_empty())
        .map(|(advice, ids)| {
            json!({
                "advisory": advice.key,
                "says": advice.says.trim_start_matches([',', ' ']),
                "applies_to": ids,
            })
        })
        .collect();
    if !said.is_empty() {
        page.insert("advisories".into(), Value::Array(said));
    }
}

/// In every `why` within, replace each advice by a pointer to it, and add the nearest `id` around it to those it is for.
fn point_to_the_advice(
    v: &mut Value,
    is_a_why: bool,
    id: Option<&str>,
    applies_to: &mut [BTreeSet<String>; 2],
) {
    match v {
        Value::String(why) if is_a_why => point_in(why, id, applies_to),
        Value::Array(items) => {
            for item in items {
                point_to_the_advice(item, false, id, applies_to);
            }
        }
        Value::Object(fields) => {
            let own = fields.get("id").and_then(Value::as_str).map(str::to_string);
            let id = own.as_deref().or(id);
            for (key, value) in fields.iter_mut() {
                point_to_the_advice(value, key == "why", id, applies_to);
            }
        }
        _ => {}
    }
}

fn point_in(why: &mut String, id: Option<&str>, applies_to: &mut [BTreeSet<String>; 2]) {
    for (advice, ids) in ADVICES.iter().zip(applies_to) {
        if why.contains(advice.says) {
            *why = why.replace(advice.says, advice.instead);
            ids.extend(id.map(str::to_string));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reading_is_the_leading_clause_of_its_reason() {
        assert_eq!(leading_clause(CITED_UNVERIFIED), "cited, unverified");
        assert_eq!(
            leading_clause(
                "concluded by inf:w-regular holds, under the assumption(s) req:hyp-two-solutions, which no step on the \
                 way discharges, resting on the unverified citation(s) req:cite-continuity-and-derivative-algebra"
            ),
            "concluded by inf:w-regular holds"
        );
        let short = "taken as given, a stated foundation; nothing records it violated";
        assert_eq!(leading_clause(short), short);
        let long = "word ".repeat(40);
        assert_eq!(leading_clause(&long), long);
    }

    #[test]
    fn a_reason_moves_once_and_an_advice_is_said_once_with_its_ids() {
        let cited = CITED_UNVERIFIED;
        let mut page = json!({
            "claims": [
                {"id": "req:a", "why": "concluded", "support": [{"premises": [
                    {"id": "req:cite", "name": "the cited lemma", "why": cited},
                    {"id": "req:b", "why": "taken as given"},
                    {"id": "req:far", "why": cited},
                ]}]},
                {"id": "req:cite", "why": cited, "statement": {"why": cited}},
            ]
        });
        let claims = page["claims"].as_array_mut().unwrap();
        let moved: Vec<Moved> = claims.iter_mut().map(move_the_reasons).collect();
        say_once(page.as_object_mut().unwrap(), &moved);
        assert_eq!(page.to_string().matches("Register the source").count(), 1);
        let premises = &page["claims"][0]["support"][0]["premises"];
        assert_eq!(premises[0]["why"], "cited, unverified");
        assert_eq!(premises[0]["name"], "the cited lemma");
        assert_eq!(premises[1]["why"], "taken as given");
        let applies_to = &page["advisories"][0]["applies_to"];
        assert_eq!(*applies_to, json!(["req:cite", "req:far"]));
        let far = page["premise_whys"]["req:far"].as_str().unwrap();
        assert!(far.contains("advisories"));
        assert!(page["premise_whys"].get("req:cite").is_none());
    }
}
