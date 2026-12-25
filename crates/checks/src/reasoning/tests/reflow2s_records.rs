//! All that one record says of its line of reasoning, held to what reflow2 0.105.0 itself answered on the 133 designs of
//! `crates/tools/tests/captured/reasoning/` (docs/checks.md): each part it served on a record, compared whole, and no part
//! where it served none. What differs is listed here, part by part, each with the decided difference it comes from.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value as Json, json};

use super::captured::{apart, captured, design, in_our_words};

/// The parts of a record's answer, and how often reflow2 served each.
const PARTS: [(&str, usize); 9] = [
    ("check_conditions", 8),
    ("failed_route", 31),
    ("foundations", 719),
    ("foundations_and_proof", 83),
    ("inference_reading", 735),
    ("proof_status", 712),
    ("reason_to_exist", 19),
    ("statement_reading", 540),
    ("test_reading", 31),
];

/// How many records reflow2 was asked for.
const RECORDS: usize = 1936;

/// How many links with an argument it served.
const ARGUMENTS: usize = 11;

/// The parts that differ from reflow2's, by design, id and part, under why. Each must differ.
const DIFFER: [(&str, &[&str]); 3] = [
    (
        "a requirement read as delivered reads by this program's rule: a function that covers a part of it, covers it \
         on a plan, or does not say how much, does not make the whole of it delivered, and a claim that rests on it as \
         delivered is not shown",
        &[
            "a_circle_of_delivery | inf:by-a-part-of-itself | inference_reading",
            "a_circle_of_delivery | inf:whole | inference_reading",
            "a_circle_of_delivery | req:it-is-all-there | foundations",
            "a_circle_of_delivery | req:it-is-all-there | proof_status",
            "a_circle_of_delivery | req:the-half | foundations",
            "a_circle_of_delivery | req:the-half | proof_status",
            "delivery | inf:rests-on-part | inference_reading",
            "delivery | inf:rests-on-planned | inference_reading",
            "delivery | inf:rests-on-twice | inference_reading",
            "delivery | inf:rests-on-unsaid | inference_reading",
            "delivery | req:it-keeps-part | foundations",
            "delivery | req:it-keeps-part | proof_status",
            "delivery | req:it-keeps-planned | foundations",
            "delivery | req:it-keeps-planned | proof_status",
            "delivery | req:it-keeps-twice | proof_status",
            "delivery | req:it-keeps-unsaid | foundations",
            "delivery | req:it-keeps-unsaid | proof_status",
            "intent_and_delivery | dec:pay-for-delivered | foundations",
            "intent_and_delivery | dec:pay-for-delivered | proof_status",
            "intent_and_delivery | inf:delivered-delivered | inference_reading",
        ],
    ),
    (
        "a step an accepted decision has withdrawn concludes nothing: the claim it concluded has no line and so no \
         foundations and no proof, and is itself the ground of what rests on it",
        &[
            "withdrawn_and_replaced | inf:above-withdrawn | inference_reading",
            "withdrawn_and_replaced | req:the-ladder-reaches-withdrawn | foundations",
            "withdrawn_and_replaced | req:the-ladder-reaches-withdrawn | foundations_and_proof",
            "withdrawn_and_replaced | req:the-ladder-reaches-withdrawn | proof_status",
            "withdrawn_and_replaced | req:the-roof-can-be-mended-withdrawn | foundations",
            "withdrawn_and_replaced | req:the-roof-can-be-mended-withdrawn | foundations_and_proof",
        ],
    ),
    (
        "a record of another design is not read yet, and the words that say so are this program's own",
        &[
            "premises_from_elsewhere | inf:mill-open | inference_reading",
            "premises_from_elsewhere | req:flour-by-friday | foundations",
        ],
    ),
];

#[test]
fn every_record_says_what_reflow2_said_of_it() {
    let mut served: BTreeMap<&str, usize> = BTreeMap::new();
    let (mut records, mut arguments) = (0, 0);
    let (mut out, mut differing) = (Vec::new(), BTreeSet::new());
    for captured in captured() {
        let name = captured["name"].as_str().unwrap();
        let design = design(&captured["export"]);
        design.ask(|r| {
            for answer in captured["answers"].as_array().unwrap() {
                if answer["tool"] != "get_node" {
                    continue;
                }
                records += 1;
                let (id, says) = (answer["args"]["id"].as_str().unwrap(), &answer["says"]);
                let graph::ById::One(of) = r.view.record_by_id(id).unwrap() else {
                    panic!("{name} | {id} is one record");
                };
                let ours = serde_json::to_value(r.record_reading(&of).unwrap()).unwrap();
                let unknown = ours.as_object().unwrap().keys();
                let unknown = unknown.filter(|k| !PARTS.iter().any(|(part, _)| part == k));
                assert_eq!(unknown.count(), 0, "every part is compared");
                let mut compare = |part: &str, ours: &Json, theirs: &Json| {
                    let mut differ = Vec::new();
                    apart(ours, &in_our_words(theirs), part, &mut differ);
                    if !differ.is_empty() {
                        differing.insert(format!("{name} | {id} | {part}"));
                    }
                    out.extend(differ.iter().map(|d| format!("{name} | {id} | {d}")));
                };
                for (part, _) in PARTS {
                    *served.entry(part).or_default() += usize::from(says.get(part).is_some());
                    compare(part, &ours[part], &says[part]);
                }
                // Those of the links that leave the record and those that enter it, each link as the design holds it.
                let both = r.view.links_out(id, None).unwrap();
                let both = both.chain(r.view.links_in(id, None).unwrap());
                let links: Vec<graph::Link> = both.collect::<Result<_, _>>().unwrap();
                let mut argued: Vec<Json> = Vec::new();
                for l in &links {
                    if let Some(argument) = r.argument_for(l).unwrap() {
                        argued.push(json!({
                            "argument": argument, "edge_type": l.link_type, "from_id": l.from, "to_id": l.to,
                        }));
                    }
                }
                let theirs = says["arguments"].as_array().cloned().unwrap_or_default();
                for one in &theirs {
                    arguments += 1;
                    let same = |l: &&Json| {
                        ["edge_type", "from_id", "to_id"].iter().all(|k| l[k] == one[k])
                    };
                    let ours = argued.iter().find(same).cloned().unwrap_or(Json::Null);
                    compare("argument", &ours, one);
                }
            }
        });
    }
    assert_eq!((records, arguments), (RECORDS, ARGUMENTS));
    assert_eq!(
        served,
        BTreeMap::from(PARTS),
        "every captured part is compared"
    );
    let named = DIFFER.iter().flat_map(|(_, parts)| *parts);
    let named: BTreeSet<String> = named.map(|r| r.to_string()).collect();
    let unnamed: Vec<_> = differing.difference(&named).collect();
    assert!(
        unnamed.is_empty(),
        "{} differ with no decision named: {unnamed:#?}\n{}",
        unnamed.len(),
        out.join("\n")
    );
    let alike: Vec<_> = named.difference(&differing).collect();
    assert!(
        alike.is_empty(),
        "named as differing, and read alike: {alike:?}"
    );
}
