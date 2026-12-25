//! What a change does to the reasoning, held to what reflow2 0.105.0's `propagate_from` said of it from each premise of
//! the 133 designs of `crates/tools/tests/captured/reasoning/` (docs/checks.md). Its reply was kept in its short form,
//! which shortens none of these parts, so each is compared whole. What differs is listed here, change by change, each
//! with the decided difference it comes from.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value as Json;

use super::Design;
use super::captured::{apart, captured, design, in_our_words};

/// The parts of the reply that the evaluator answers, with how many of the captured replies hold each.
const PARTS: [(&str, usize); 7] = [
    ("inferences", 555),
    ("reasons_to_exist_lost", 9),
    ("arguments_lost", 6),
    ("objections_returning", 8),
    ("checks_gone_stale", 2),
    ("rulings_lost", 6),
    ("equivalents_reached", 10),
];

/// Said full by every link that says how much of a requirement it covers, each of these reads as reflow2 read it, which
/// the test holds.
const BY_DELIVERY: &str = "a requirement read as delivered reads by this program's rule: a function that covers a part \
     of it, covers it on a plan, or does not say how much, does not make the whole of it delivered, so what rested on \
     it did not hold before";

/// The changes read otherwise than reflow2 read them, by design and seed, under why. Each must differ.
const DIFFER: [(&str, &[&str]); 4] = [
    (
        BY_DELIVERY,
        &[
            "a_circle_of_delivery | req:mended",
            "a_circle_of_delivery | req:the-whole",
            "delivery | req:cold-failing",
            "delivery | req:cold-part",
            "delivery | req:cold-planned",
            "delivery | req:cold-twice",
            "delivery | req:cold-unsaid",
            "intent_and_delivery | req:need-delivered",
        ],
    ),
    (
        "a step an accepted decision has withdrawn is not reached",
        &["withdrawn_and_replaced | req:the-second-measure"],
    ),
    (
        "a decision an accepted decision has withdrawn governs nothing, so nothing loses its reason with it",
        &["reasons_to_exist | req:rain-is-coming"],
    ),
    (
        // reflow2's walk reads the claims from the ground up and hands each reading to the next at whatever depth, so
        // its rows say that claims held which its own reading of the same steps, asked alone, gives as unknown.
        "a claim more than 64 steps above its ground always reads unknown, whatever was asked first (the owner's word of \
         2026-12-24), so it did not hold before the change",
        &[
            "a_chain_past_the_depth | req:link-000",
            "a_chain_past_the_depth | req:link-006",
            "a_chain_past_the_depth | req:link-035",
        ],
    ),
];

/// The design with every link that satisfies a requirement saying that it covers the whole of it.
fn covered_in_full(export: &Json) -> Json {
    let mut export = export.clone();
    for link in export["edges"].as_array_mut().unwrap() {
        if link["edge_type"] == "SATISFIES" {
            link["properties"]["coverage"] = "full".into();
        }
    }
    export
}

#[test]
fn every_change_does_to_the_reasoning_what_reflow2_said_it_does() {
    let mut held: BTreeMap<&str, usize> = BTreeMap::new();
    let (mut changes, mut out, mut differing) = (0, Vec::new(), BTreeSet::new());
    for captured in captured() {
        let name = captured["name"].as_str().unwrap();
        let design = design(&captured["export"]);
        let answers = captured["answers"].as_array().unwrap();
        for answer in answers.iter().filter(|a| a["tool"] == "propagate_from") {
            let says = &answer["says"];
            // A recorded change is walked from what it changed, which its reply names as the seeds.
            let seeds = says["seeds"].as_array().unwrap();
            let seeds: Vec<&str> = seeds.iter().map(|s| s.as_str().unwrap()).collect();
            let asked = answer["args"]["seed_ids"][0].as_str().unwrap();
            changes += 1;
            let mut theirs = serde_json::Map::new();
            for (part, _) in PARTS {
                if let Some(value) = says.get(part) {
                    *held.entry(part).or_default() += 1;
                    theirs.insert(part.to_string(), in_our_words(value));
                }
            }
            let theirs = Json::Object(theirs);
            let compared = |design: &Design| {
                let ours = design.ask(|r| serde_json::to_value(r.change(&seeds).unwrap()).unwrap());
                let mut differ = Vec::new();
                apart(&ours, &theirs, "change", &mut differ);
                differ
            };
            let differ = compared(&design);
            let change = format!("{name} | {asked}");
            if DIFFER[0].1.contains(&change.as_str()) {
                let in_full = compared(&self::design(&covered_in_full(&captured["export"])));
                assert_eq!(in_full, Vec::<String>::new(), "{change}: {BY_DELIVERY}");
            }
            if !differ.is_empty() {
                differing.insert(change);
            }
            out.extend(
                differ
                    .into_iter()
                    .map(|d| format!("{name} | {asked} | {d}")),
            );
        }
    }
    assert_eq!(changes, 556, "every captured change is compared");
    let held: Vec<(&str, usize)> = PARTS.iter().map(|(p, _)| (*p, held[p])).collect();
    assert_eq!(held, PARTS, "every captured part is compared");
    let named = DIFFER.iter().flat_map(|(_, changes)| *changes);
    let named: BTreeSet<String> = named.map(|c| c.to_string()).collect();
    let unnamed: Vec<_> = out
        .iter()
        .filter(|d| !named.iter().any(|n| d.starts_with(&format!("{n} | "))))
        .cloned()
        .collect();
    assert!(
        unnamed.is_empty(),
        "{} differ with no decision named:\n{}",
        unnamed.len(),
        unnamed.join("\n")
    );
    let alike: Vec<_> = named.difference(&differing).collect();
    assert!(
        alike.is_empty(),
        "named as differing, and read alike: {alike:?}"
    );
}
