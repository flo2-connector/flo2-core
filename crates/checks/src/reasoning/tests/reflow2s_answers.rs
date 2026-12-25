//! The evaluator held to what reflow2 0.105.0 itself answered, on the 133 designs of
//! `crates/tools/tests/captured/reasoning/` (docs/checks.md): every step's whole reading, what each record a claim
//! rests on reads, how each check stands to the claims it was run against, and what is argued for a link. What differs is
//! listed here, record by record, each with the decided difference it comes from.

use std::collections::BTreeSet;
use std::path::Path;

use graph::{Properties, Value};
use serde_json::{Value as Json, json};

use super::Design;

/// The records whose reading differs from reflow2's, by design and id, under why. Each must differ.
const DIFFER: [(&str, &[&str]); 3] = [
    (
        "a requirement read as delivered reads by this program's rule: a function that covers a part of it, covers it \
         on a plan, or does not say how much, does not make the whole of it delivered",
        &[
            "a_circle_of_delivery | inf:by-a-part-of-itself",
            "a_circle_of_delivery | inf:whole",
            "a_circle_of_delivery | req:it-is-all-there",
            "a_circle_of_delivery | req:the-half",
            "delivery | inf:rests-on-part",
            "delivery | inf:rests-on-planned",
            "delivery | inf:rests-on-twice",
            "delivery | inf:rests-on-unsaid",
            "delivery | req:it-keeps-part",
            "delivery | req:it-keeps-planned",
            "delivery | req:it-keeps-unsaid",
            "intent_and_delivery | dec:pay-for-delivered",
            "intent_and_delivery | inf:delivered-delivered",
        ],
    ),
    (
        "a step an accepted decision has withdrawn concludes nothing: the claim reads as if it were not there",
        &["withdrawn_and_replaced | inf:above-withdrawn"],
    ),
    (
        "a record of another design is not read yet, and the words that say so are this program's own",
        &[
            "premises_from_elsewhere | inf:mill-open",
            "premises_from_elsewhere | req:flour-by-friday",
        ],
    ),
];

/// One captured value, with each part that is said once put in its place.
fn whole(value: &Json, parts: &[Json]) -> Json {
    match value {
        Json::Object(o) => match o.get("#").and_then(Json::as_u64) {
            Some(n) if o.len() == 1 => whole(&parts[n as usize], parts),
            _ => o
                .iter()
                .map(|(k, v)| (k.clone(), whole(v, parts)))
                .collect(),
        },
        Json::Array(items) => items.iter().map(|v| whole(v, parts)).collect(),
        _ => value.clone(),
    }
}

fn captured() -> Vec<Json> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools/tests/captured/reasoning");
    let mut designs = Vec::new();
    for file in ["made_designs.json", "reflow2s_reasoning_tests.json"] {
        let text = std::fs::read_to_string(folder.join(file)).unwrap();
        let kept: Json = serde_json::from_str(&text).unwrap();
        let parts = kept["parts"].as_array().unwrap();
        let held = kept["designs"].as_array().unwrap();
        designs.extend(held.iter().map(|d| whole(d, parts)));
    }
    designs
}

fn value(of: &Json) -> Value {
    match of {
        Json::Null => Value::Null,
        Json::Bool(b) => Value::from(*b),
        Json::Number(n) => match n.as_i64() {
            Some(n) => Value::from(n),
            None => Value::from(n.as_f64().unwrap()),
        },
        Json::String(s) => Value::from(s.as_str()),
        Json::Array(items) => Value::List(items.iter().map(value).collect()),
        Json::Object(_) => panic!("no property holds an object"),
    }
}

fn properties(of: &Json) -> Properties {
    let mut held = Properties::new();
    for (name, one) in of.as_object().into_iter().flatten() {
        held.insert(name.clone(), value(one));
    }
    held
}

fn design(export: &Json) -> Design {
    let text = |of: &Json, name: &str| of[name].as_str().unwrap().to_string();
    let mut design = Design::new();
    for n in export["nodes"].as_array().unwrap() {
        let (kind, id) = (text(n, "node_type"), text(n, "node_id"));
        design = design.with(&kind, &id, properties(&n["properties"]));
    }
    for e in export["edges"].as_array().unwrap() {
        let (kind, from, to) = (text(e, "edge_type"), text(e, "from_id"), text(e, "to_id"));
        design = design.link(&kind, &from, &to, properties(&e["properties"]));
    }
    design
}

/// reflow2's words, with this program's name where it names itself as the one that works a truth out.
fn in_our_name(of: &Json) -> Json {
    let text = of.to_string();
    let text = text.replace("reflow2 computes no truth", "flo2-core computes no truth");
    serde_json::from_str(&text).unwrap()
}

/// Where the two differ, each as one line: the place, what is read here, what reflow2 read.
fn apart(here: &Json, there: &Json, at: &str, out: &mut Vec<String>) {
    match (here, there) {
        (Json::Object(a), Json::Object(b)) => {
            let names: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
            for name in names {
                let none = Json::Null;
                let (a, b) = (a.get(name).unwrap_or(&none), b.get(name).unwrap_or(&none));
                apart(a, b, &format!("{at}.{name}"), out);
            }
        }
        (Json::Array(a), Json::Array(b)) if a.len() == b.len() => {
            for (n, (a, b)) in a.iter().zip(b).enumerate() {
                apart(a, b, &format!("{at}[{n}]"), out);
            }
        }
        _ if here == there => {}
        _ => out.push(format!("{at}\n    here   {here}\n    reflow2 {there}")),
    }
}

#[test]
fn every_step_and_every_ground_reads_as_reflow2_read_it() {
    let (mut steps, mut grounds, mut conditions, mut argued) = (0, 0, 0, 0);
    let (mut out, mut differing) = (Vec::new(), BTreeSet::new());
    for captured in captured() {
        let name = captured["name"].as_str().unwrap();
        let design = design(&captured["export"]);
        let taken_by: Vec<(&str, &str)> = captured["export"]["edges"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["edge_type"] == "PREMISE_OF")
            .map(|e| (e["to_id"].as_str().unwrap(), e["from_id"].as_str().unwrap()))
            .collect();
        for answer in captured["answers"].as_array().unwrap() {
            if answer["tool"] != "get_node" {
                continue;
            }
            let (id, says) = (answer["args"]["id"].as_str().unwrap(), &answer["says"]);
            let mut differ = Vec::new();
            design.ask(|r| {
                if let Some(theirs) = says.get("inference_reading") {
                    steps += 1;
                    let ours = serde_json::to_value(r.step(id).unwrap()).unwrap();
                    apart(&ours, &in_our_name(theirs), "step", &mut differ);
                }
                for theirs in says["foundations"]["foundations"]
                    .as_array()
                    .into_iter()
                    .flatten()
                {
                    grounds += 1;
                    let ground = theirs["id"].as_str().unwrap();
                    let theirs =
                        json!({ "truth": theirs["truth"], "why": in_our_name(&theirs["why"]) });
                    let as_itself = r.truth(ground).unwrap();
                    // A ground is served as a step above it reads it: as its owner's intent where the step does.
                    let in_a_step = taken_by.iter().filter(|(_, premise)| *premise == ground);
                    let in_a_step = in_a_step
                        .filter_map(|(step, _)| Some(r.premise_in_step(step, ground).unwrap()?.0));
                    let ways: Vec<Json> = std::iter::once(as_itself)
                        .chain(in_a_step)
                        .map(|read| json!({ "truth": read.truth, "why": read.why }))
                        .collect();
                    if !ways.contains(&theirs) {
                        apart(&ways[0], &theirs, &format!("ground {ground}"), &mut differ);
                    }
                }
                if let Some(theirs) = says.get("check_conditions") {
                    conditions += 1;
                    let ours = serde_json::to_value(r.check_conditions(id).unwrap()).unwrap();
                    apart(&ours, theirs, "conditions", &mut differ);
                }
                for link in says["arguments"].as_array().into_iter().flatten() {
                    let theirs = &link["argument"];
                    if theirs["truth"].is_null() || theirs["claim_type"].is_null() {
                        continue; // The link names no record of the design.
                    }
                    argued += 1;
                    let read = r.truth(theirs["claim"].as_str().unwrap()).unwrap();
                    let ours = json!({ "truth": read.truth, "why": read.why });
                    // How a claim that holds only under something is named is the whole claim's reading, a later step.
                    let truth = match theirs["truth"].as_str().unwrap() {
                        "conditional" | "supported" => "holds",
                        other => other,
                    };
                    let theirs = json!({ "truth": truth, "why": theirs["why"] });
                    apart(&ours, &theirs, "argued", &mut differ);
                }
            });
            if !differ.is_empty() {
                differing.insert(format!("{name} | {id}"));
            }
            out.extend(differ.into_iter().map(|d| format!("{name} | {id} | {d}")));
        }
    }
    assert_eq!(
        (steps, grounds, conditions, argued),
        (735, 790, 8, 10),
        "every captured answer is compared"
    );
    let named = DIFFER.iter().flat_map(|(_, records)| *records);
    let named: BTreeSet<String> = named.map(|r| r.to_string()).collect();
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
