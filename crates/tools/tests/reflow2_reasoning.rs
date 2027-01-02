//! Every reply that says something of a line of reasoning, whole, beside reflow2 0.105.0's on the same designs
//! (docs/checks.md; interface 10, section 8, the owner's three rules).
//!
//! `captured/reasoning/` holds 133 designs that hold lines of reasoning, each as reflow2 exported it, with what its program
//! answered. Here each is imported and every tool of them that flo2-core serves is asked again through its own handler:
//! `get_node` of each record something is worked out of, `propagate_from` from each premise, and `loop_status`,
//! `detect_gaps`, `graph_report`, `closure_report` and `reasoning_report` of the whole design, the last from each decision
//! held open too. (`detect_defects` is not one of the 76; what it says of the reasoning is held in `checks`.) The replies must be reflow2's as
//! `shared/as_here.rs` says them here, field for field, but for what [`DIFFER`] names.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{Map, Value, json};

#[path = "shared/added.rs"]
#[allow(dead_code)]
mod added;
use added::without_added;
#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{a_step_is_said_by_its_rule, as_given_here, call, imported};
use tools::assemble::Assembled;

fn apart(ours: &Value, theirs: &Value, at: &str, out: &mut Vec<String>) {
    match (ours, theirs) {
        (Value::Object(a), Value::Object(b)) => {
            for k in a.keys().chain(b.keys()).collect::<BTreeSet<_>>() {
                let none = Value::Null;
                let (a, b) = (a.get(k).unwrap_or(&none), b.get(k).unwrap_or(&none));
                apart(a, b, &format!("{at}.{k}"), out);
            }
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            for (n, (a, b)) in a.iter().zip(b).enumerate() {
                apart(a, b, &format!("{at}[{n}]"), out);
            }
        }
        _ if ours != theirs => out.push(format!("{at}: here {ours}, there {theirs}")),
        _ => {}
    }
}

/// One captured value, with each part that is said once put in its place.
fn whole(value: &Value, parts: &[Value]) -> Value {
    match value {
        Value::Object(o) => match o.get("#").and_then(Value::as_u64) {
            Some(n) if o.len() == 1 => whole(&parts[n as usize], parts),
            _ => o
                .iter()
                .map(|(k, v)| (k.clone(), whole(v, parts)))
                .collect(),
        },
        Value::Array(items) => items.iter().map(|v| whole(v, parts)).collect(),
        _ => value.clone(),
    }
}

fn designs() -> Vec<Value> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/captured/reasoning");
    let mut designs = Vec::new();
    for file in ["made_designs.json", "reflow2s_reasoning_tests.json"] {
        let kept: Value =
            serde_json::from_str(&std::fs::read_to_string(folder.join(file)).unwrap()).unwrap();
        let parts = kept["parts"].as_array().unwrap();
        designs.extend(
            kept["designs"]
                .as_array()
                .unwrap()
                .iter()
                .map(|d| whole(d, parts)),
        );
    }
    designs
}

/// What `get_node` says of a record that is worked out, and the argument of each link that names one, as the captures
/// keep it.
fn worked_out(reply: &Value) -> Value {
    const STORED: [&str; 6] = [
        "graph_id",
        "node_id",
        "node_type",
        "properties",
        "discontinued",
        "built_reading",
    ];
    let node = reply["node"].as_object().unwrap().iter();
    let mut says: Map<String, Value> = node
        .filter(|(field, _)| !STORED.contains(&field.as_str()))
        .map(|(field, value)| (field.clone(), value.clone()))
        .collect();
    let argued = reply["edges"]["items"].as_array().unwrap().iter();
    let argued: Vec<Value> = argued
        .filter(|link| link.get("argument").is_some())
        .map(|link| {
            json!({"argument": link["argument"], "edge_type": link["edge_type"],
                   "from_id": link["from_id"], "to_id": link["to_id"]})
        })
        .collect();
    if !argued.is_empty() {
        says.insert("arguments".into(), argued.into());
    }
    says.into()
}

/// Where a claim's count of steps is not the number of distinct steps under it: every step below one that concludes it and
/// holds, each once, and those confirmed among them (reflow2's own test of its count, on every design here).
fn counts_that_are_off(export: &Value, says: &BTreeMap<String, Value>) -> Vec<String> {
    let mut concluding: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut premises: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for link in export["edges"].as_array().unwrap() {
        let (from, to) = (
            link["from_id"].as_str().unwrap(),
            link["to_id"].as_str().unwrap(),
        );
        match link["edge_type"].as_str().unwrap() {
            "CONCLUDES" => concluding.entry(to).or_default().insert(from),
            "PREMISE_OF" => premises.entry(to).or_default().insert(from),
            _ => continue,
        };
    }
    let of = |id: &str, part: &str| {
        says.get(id)
            .map_or(&Value::Null, |s| &s["inference_reading"][part])
    };
    let mut off = Vec::new();
    for (claim, proof) in says
        .iter()
        .filter_map(|(id, s)| Some((id, s.get("proof_status")?)))
    {
        let mut under: BTreeSet<&str> = BTreeSet::new();
        let tops = concluding.get(claim.as_str()).into_iter().flatten();
        let mut left: Vec<&str> = tops
            .filter(|step| of(step, "verdict") == "holds")
            .copied()
            .collect();
        while let Some(step) = left.pop() {
            if under.insert(step) {
                let premises = premises.get(step).into_iter().flatten();
                left.extend(premises.filter_map(|p| concluding.get(p)).flatten());
            }
        }
        let confirmed = |step: &&&str| {
            let how = &of(step, "confirmation")["confirmed_how"];
            how == "person" || how == "checker"
        };
        let confirmed = under.iter().filter(confirmed).count();
        let counted =
            ["total_steps", "confirmed_steps", "unconfirmed_steps"].map(|n| proof[n].clone());
        let there = [under.len(), confirmed, under.len() - confirmed].map(|n| json!(n));
        if counted != there {
            off.push(format!("{claim}: counted {counted:?}, under it {there:?}"));
        }
    }
    off
}

/// How many replies of each tool are compared.
const COMPARED: [(&str, usize); 7] = [
    ("closure_report", 133),
    ("detect_gaps", 133),
    ("get_node", 1936),
    ("graph_report", 133),
    ("loop_status", 133),
    ("propagate_from", 556),
    ("reasoning_report", 138),
];

/// The replies that differ from reflow2's, by design, tool and what it was asked of, under why. Each must differ. What the
/// evaluator itself says otherwise is listed part by part in `checks`' own tests (`reasoning/tests/reflow2s_*.rs`).
const DIFFER: [(&str, &[&str]); 6] = [
    (BY_ITS_OWN_RESULT, &["computed_checks | loop_status -"]),
    (
        BY_DELIVERY,
        &[
            "a_circle_of_delivery | closure_report -",
            "a_circle_of_delivery | detect_gaps -",
            "a_circle_of_delivery | get_node inf:by-a-part-of-itself",
            "a_circle_of_delivery | get_node inf:whole",
            "a_circle_of_delivery | get_node req:it-is-all-there",
            "a_circle_of_delivery | get_node req:the-half",
            "a_circle_of_delivery | graph_report -",
            "a_circle_of_delivery | loop_status -",
            "a_circle_of_delivery | propagate_from req:mended",
            "a_circle_of_delivery | propagate_from req:the-whole",
            "a_circle_of_delivery | reasoning_report -",
            "a_circle_of_intent | graph_report -",
            "delivery | closure_report -",
            "delivery | detect_gaps -",
            "delivery | get_node inf:rests-on-part",
            "delivery | get_node inf:rests-on-planned",
            "delivery | get_node inf:rests-on-twice",
            "delivery | get_node inf:rests-on-unsaid",
            "delivery | get_node req:it-keeps-part",
            "delivery | get_node req:it-keeps-planned",
            "delivery | get_node req:it-keeps-twice",
            "delivery | get_node req:it-keeps-unsaid",
            "delivery | graph_report -",
            "delivery | loop_status -",
            "delivery | propagate_from req:cold-failing",
            "delivery | propagate_from req:cold-part",
            "delivery | propagate_from req:cold-planned",
            "delivery | propagate_from req:cold-twice",
            "delivery | propagate_from req:cold-unsaid",
            "delivery | reasoning_report -",
            "intent_and_delivery | closure_report -",
            "intent_and_delivery | get_node dec:pay-for-delivered",
            "intent_and_delivery | get_node inf:delivered-delivered",
            "intent_and_delivery | graph_report -",
            "intent_and_delivery | propagate_from req:need-delivered",
            "no_reasoning | closure_report -",
            "no_reasoning | graph_report -",
            "what_a_change_costs | graph_report -",
        ],
    ),
    (
        BY_WITHDRAWAL,
        &[
            "capabilities_and_interfaces_as_intent | detect_gaps -",
            "failed_routes | graph_report -",
            "failed_routes | reasoning_report -",
            "reasons_to_exist | detect_gaps -",
            "reasons_to_exist | graph_report -",
            "reasons_to_exist | propagate_from req:rain-is-coming",
            "reasons_to_exist | reasoning_report -",
            "statuses_and_support | detect_gaps -",
            "statuses_and_support | graph_report -",
            "statuses_and_support | reasoning_report -",
            "withdrawn_and_replaced | detect_gaps -",
            "withdrawn_and_replaced | get_node inf:above-withdrawn",
            "withdrawn_and_replaced | get_node req:the-ladder-reaches-withdrawn",
            "withdrawn_and_replaced | get_node req:the-roof-can-be-mended-withdrawn",
            "withdrawn_and_replaced | graph_report -",
            "withdrawn_and_replaced | loop_status -",
            "withdrawn_and_replaced | propagate_from req:the-second-measure",
            "withdrawn_and_replaced | reasoning_report -",
        ],
    ),
    (
        BY_BOTH,
        &[
            "capabilities_and_interfaces_as_intent | graph_report -",
            "intent_and_delivery | detect_gaps -",
            "intent_and_delivery | loop_status -",
            "intent_and_delivery | reasoning_report -",
        ],
    ),
    (
        BY_64_STEPS,
        &[
            "a_chain_past_the_depth | closure_report -",
            "a_chain_past_the_depth | detect_gaps -",
            "a_chain_past_the_depth | graph_report -",
            "a_chain_past_the_depth | loop_status -",
            "a_chain_past_the_depth | propagate_from req:link-000",
            "a_chain_past_the_depth | propagate_from req:link-006",
            "a_chain_past_the_depth | propagate_from req:link-035",
        ],
    ),
    (
        BY_BRIDGES,
        &[
            "bridges | detect_gaps -",
            "bridges | graph_report -",
            "bridges | loop_status -",
            "kinds_as_premises | detect_gaps -",
            "kinds_as_premises | graph_report -",
            "kinds_as_premises | loop_status -",
            "kinds_on_constraints | detect_gaps -",
            "kinds_on_constraints | graph_report -",
            "kinds_on_constraints | loop_status -",
            "kinds_taken_as_given | detect_gaps -",
            "kinds_taken_as_given | graph_report -",
            "kinds_taken_as_given | loop_status -",
        ],
    ),
];

/// Asked again of the design with every link that satisfies saying that it covers the whole, each of these is reflow2's
/// reply, which the test holds.
const BY_DELIVERY: &str = "a requirement is delivered by this program's rule: a function that covers a part of it, covers \
     it on a plan, or does not say how much, does not make the whole of it delivered (the owner's word of 2026-12-23)";

/// Each of these designs holds a requirement marked dropped or a record another replaces, which the test holds.
const BY_WITHDRAWAL: &str = "what is withdrawn or marked dropped counts in no report, and a withdrawn step or decision \
     concludes and governs nothing (the owner's word of 2026-12-23)";

const BY_BOTH: &str = "both of these: with every link saying it covers the whole, fewer parts differ, and what is left is \
     what is withdrawn";

const BY_64_STEPS: &str = "a claim more than 64 steps above its ground always reads unknown, whatever was asked first (the \
     owner's word of 2026-12-24)";

const BY_ITS_OWN_RESULT: &str = "a computed check whose kept result says it failed is a failure that came back (the \
     owner's word of 2026-12-29)";

/// Each of these designs holds a bridge, which the test holds.
const BY_BRIDGES: &str = "a premise that says a formal statement models a claim of another field is counted apart, as \
     reasoning_report lists it, and is no premise that cites no source (the owner's word of 2027-01-02)";

/// The one reply of [`BY_DELIVERY`] that says how many requirements are covered in part: with every link saying it covers the
/// whole, none is.
const COUNTS_THE_PARTS: &str = "delivery | graph_report -";

/// Whether the design holds something withdrawn or marked dropped.
fn holds_something_withdrawn(export: &Value) -> bool {
    let dropped = |n: &Value| n["properties"]["status"] == "dropped";
    export["nodes"].as_array().unwrap().iter().any(dropped)
        || export["edges"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["edge_type"] == "OBSOLETES")
}

/// Whether the design holds a bridge.
fn holds_a_bridge(export: &Value) -> bool {
    let is_one = |n: &Value| n["properties"]["statement_kind"] == "bridge";
    export["nodes"].as_array().unwrap().iter().any(is_one)
}

/// The design with every link that satisfies a requirement saying that it covers the whole of it.
fn covered_in_full(export: &Value) -> Value {
    let mut export = export.clone();
    for link in export["edges"].as_array_mut().unwrap() {
        if link["edge_type"] == "SATISFIES" {
            link["properties"]["coverage"] = "full".into();
        }
    }
    export.as_object_mut().unwrap().remove("content_hash");
    export
}

/// A premise's reason of at most 100 characters stands whole in its row. Three of reflow2's are longer only by a run of
/// spaces, which is one space here, so each stands in its row and not among the page's `premise_whys`.
fn each_short_reason_in_its_row(report: &mut Value) {
    let Some(whys) = report
        .get_mut("premise_whys")
        .and_then(Value::as_object_mut)
    else {
        return;
    };
    let is_short = |why: &Value| why.as_str().unwrap().chars().count() <= 100;
    let short: BTreeMap<String, Value> = whys
        .iter()
        .filter(|(_, why)| is_short(why))
        .map(|(id, why)| (id.clone(), why.clone()))
        .collect();
    whys.retain(|id, _| !short.contains_key(id));
    if whys.is_empty() {
        let report = report.as_object_mut().unwrap();
        report.remove("premise_whys");
        report.remove("premise_whys_note");
    }
    let claims = report["claims"].as_array_mut().unwrap().iter_mut();
    let steps = claims.filter_map(|c| c.get_mut("support")?.as_array_mut());
    let premises = steps
        .flatten()
        .filter_map(|s| s["premises"].as_array_mut())
        .flatten();
    for premise in premises {
        if let Some(why) = short.get(premise["id"].as_str().unwrap()) {
            premise["why"] = why.clone();
        }
    }
}

/// What a tool answers here to a captured call, and what reflow2 answered as it is said here: a record's worked-out fields,
/// or the reply whole but for what the captures leave out, which is of the call and not of the design.
fn both(open: &Assembled, tool: &str, answer: &Value) -> (Value, Value) {
    let mut args = answer["args"].clone();
    if tool == "get_node" {
        args["include_edges"] = json!({"limit": 500});
        args["budget_chars"] = json!(20_000_000);
    }
    let ours = call(open, tool, &args)
        .answer
        .unwrap_or_else(|w| panic!("{tool} {args}: {w}"));
    let mut ours = without_added(tool, ours);
    let mut theirs = as_given_here(tool, &answer["says"]);
    if tool == "get_node" {
        return (worked_out(&ours), theirs);
    }
    for left_out in ["served_by", "session", "time_budget"] {
        ours.as_object_mut().unwrap().remove(left_out);
    }
    if tool == "loop_status" {
        a_step_is_said_by_its_rule(&ours, &mut theirs);
    }
    if tool == "reasoning_report" {
        each_short_reason_in_its_row(&mut theirs);
    }
    // The size of a reply some of whose words are said otherwise.
    for reply in [&mut ours, &mut theirs] {
        if let Some(budget) = reply.get_mut("budget").and_then(Value::as_object_mut) {
            budget.remove("chars");
        }
    }
    if ours.get("design").is_some() {
        ours["design"] = theirs["design"].clone();
    }
    (ours, theirs)
}

#[test]
fn every_reply_that_reads_the_reasoning_is_reflow2s() {
    let mut compared: BTreeMap<String, usize> = BTreeMap::new();
    let (mut out, mut differing) = (Vec::new(), BTreeSet::new());
    for design in designs() {
        let name = design["name"].as_str().unwrap();
        let export = &design["export"];
        let open = imported(&export["stamp"], export);
        let mut in_full = None;
        let mut says: BTreeMap<String, Value> = BTreeMap::new();
        for answer in design["answers"].as_array().unwrap() {
            let tool = answer["tool"].as_str().unwrap();
            if tool == "detect_defects" {
                continue;
            }
            *compared.entry(tool.into()).or_default() += 1;
            let asked = answer["args"]["id"].as_str();
            let asked = asked
                .or(answer["args"]["claim"].as_str())
                .or(answer["args"]["seed_ids"][0].as_str())
                .unwrap_or("-");
            let at = format!("{name} | {tool} {asked}");
            let (ours, theirs) = both(&open, tool, answer);
            if tool == "get_node" {
                says.insert(asked.into(), ours.clone());
            }
            let mut differ = Vec::new();
            apart(&ours, &theirs, "", &mut differ);
            if differ.is_empty() {
                continue;
            }
            differing.insert(at.clone());
            let why = DIFFER
                .iter()
                .find(|(_, replies)| replies.contains(&at.as_str()));
            match why.map(|(why, _)| *why) {
                None => out.extend(
                    differ
                        .iter()
                        .map(|d| format!("{at} | {}", d.chars().take(700).collect::<String>())),
                ),
                Some(BY_WITHDRAWAL) => assert!(holds_something_withdrawn(export), "{at}"),
                Some(BY_BRIDGES) => assert!(holds_a_bridge(export), "{at}"),
                Some(why @ (BY_DELIVERY | BY_BOTH)) => {
                    let full = in_full.get_or_insert_with(|| {
                        imported(&export["stamp"], &covered_in_full(export))
                    });
                    let (ours, theirs) = both(full, tool, answer);
                    let mut left = Vec::new();
                    apart(&ours, &theirs, "", &mut left);
                    if why == BY_BOTH {
                        assert!(holds_something_withdrawn(export), "{at}");
                        assert!(left.len() < differ.len(), "{at}: {left:#?}");
                    } else if at != COUNTS_THE_PARTS {
                        assert_eq!(left, Vec::<String>::new(), "{at}: {why}");
                    }
                }
                Some(_) => {}
            }
        }
        let off = counts_that_are_off(export, &says);
        out.extend(
            off.into_iter()
                .map(|c| format!("{name} | steps counted | {c}")),
        );
    }
    assert_eq!(
        compared,
        BTreeMap::from(COMPARED.map(|(tool, n)| (tool.to_string(), n)))
    );
    assert!(
        out.is_empty(),
        "{} differ with no decision named:\n{}",
        out.len(),
        out.join("\n")
    );
    let named = DIFFER.iter().flat_map(|(_, replies)| *replies);
    let alike: Vec<&&str> = named.filter(|at| !differing.contains(**at)).collect();
    assert!(
        alike.is_empty(),
        "named as differing, and answered alike: {alike:?}"
    );
}

/// `propagate_from` keeps its counts when its reply is held to a size, and names the steps it left out.
#[test]
fn a_walk_held_to_a_size_names_the_steps_it_left_out() {
    let designs = designs();
    let long = designs
        .iter()
        .find(|d| d["name"] == "a_chain_past_the_depth")
        .unwrap();
    let open = imported(&long["export"]["stamp"], &long["export"]);
    let ask = |budget: usize| {
        let args = json!({"seed_ids": ["req:link-000"], "budget_chars": budget});
        call(&open, "propagate_from", &args).answer.unwrap()
    };
    let whole = ask(1_000_000);
    let steps = whole["inferences"].as_array().unwrap().len();
    for budget in [5_000, 10_000] {
        let held = ask(budget);
        assert!(
            held.to_string().chars().count() <= budget,
            "asked at {budget}"
        );
        for count in ["total_impacted", "counts_by_distance"] {
            assert_eq!(held[count], whole[count], "at {budget}");
        }
        let shortened = held["budget"]["lists_shortened"].as_array().expect("named");
        let row = shortened
            .iter()
            .find(|l| l["path"] == "inferences")
            .expect("the steps gave");
        assert_eq!(row["total"], steps, "{row}");
        assert!(held["inferences"].as_array().unwrap().len() < steps);
    }
}
