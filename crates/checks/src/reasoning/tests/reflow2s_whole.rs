//! What a whole design owes on its reasoning, held to what reflow2 0.105.0 itself answered on the 133 designs of
//! `crates/tools/tests/captured/reasoning/` (docs/checks.md): the debt and its lines (`loop_status`), the three findings
//! (`detect_gaps`), what is a defect of the reasoning (`detect_defects`), and what a step delivers (`graph_report`,
//! `closure_report`). Each is compared whole, ids and severities among it, and a finding only one side has is a difference.
//! What differs is listed here, each with the decided difference it comes from.

use std::collections::{BTreeMap, BTreeSet};

use graph::Reader;
use schema::names::record;
use serde_json::{Value as Json, json};
use views::stand_in::StandInKept;

use super::super::Reasoning;
use super::super::outside::TheDesign;
use super::captured::{apart, captured, design, in_our_words};
use crate::check::Reading;
use crate::defects::DefectCheck;
use crate::defects::contradiction::Contradiction;
use crate::finding::Finding;
use crate::gaps::common::text;
use crate::shared::Shared;

/// How often reflow2 gave each, over all the designs.
const GIVEN: [(&str, usize); 9] = [
    ("conclusion_does_not_follow", 15),
    ("contradiction", 253),
    ("debt", 126),
    ("delivered requirements", 309),
    ("next", 162),
    ("reasoning_not_as_stated", 58),
    ("single_point_of_failure", 4),
    ("unconfirmed_reasoning", 124),
    ("undelivered requirements", 840),
];

/// What differs from reflow2's, by design and part, under why. Each must differ.
const DIFFER: [(&str, &[&str]); 7] = [
    (
        "a requirement reads delivered by this program's own rule: a function that covers a part of it, covers it \
         on a plan, or does not say how much, delivers nothing alone, and a claim that rests on it as delivered is \
         not shown",
        &[
            "a_circle_of_delivery | debt.shown_not_proven",
            "a_circle_of_delivery | debt.shown_not_proven_ids",
            "a_circle_of_delivery | delivered requirements",
            "a_circle_of_delivery | next",
            "a_circle_of_delivery | unconfirmed_reasoning gap:8692b7d4a429b64f",
            "a_circle_of_delivery | undelivered requirements",
            "delivery | debt.shown_not_proven",
            "delivery | debt.shown_not_proven_ids",
            "delivery | delivered requirements",
            "delivery | next",
            "delivery | unconfirmed_reasoning gap:8692b7d4a429b64f",
            "delivery | undelivered requirements",
            "intent_and_delivery | debt.shown_not_proven",
            "intent_and_delivery | debt.shown_not_proven_ids",
            "intent_and_delivery | delivered requirements",
            "intent_and_delivery | undelivered requirements",
            "no_reasoning | delivered requirements",
            "no_reasoning | undelivered requirements",
        ],
    ),
    (
        "a requirement marked dropped is wanted by nobody, as a withdrawn one is, so it is no premise to cite and \
         none that awaits its owner's word",
        &[
            "intent_and_delivery | debt.awaiting_the_owners_word",
            "intent_and_delivery | debt.awaiting_the_owners_word_ids",
            "intent_and_delivery | debt.uncited_premise_ids",
            "intent_and_delivery | debt.uncited_premises",
        ],
    ),
    (
        "both of these: a lost premise fewer to cite, and a claim fewer that is shown",
        &[
            "intent_and_delivery | next",
            "intent_and_delivery | unconfirmed_reasoning gap:8692b7d4a429b64f",
        ],
    ),
    (
        "what an accepted decision has withdrawn counts nowhere, and a requirement marked dropped reads as \
         withdrawn: a step, a choice, a wish and a statement taken as given are in no count here; and the claim that \
         only the withdrawn step concluded is itself a premise with no source",
        &[
            "withdrawn_and_replaced | debt.awaiting_the_owners_word",
            "withdrawn_and_replaced | debt.awaiting_the_owners_word_ids",
            "withdrawn_and_replaced | debt.stated_foundations",
            "withdrawn_and_replaced | debt.steps",
            "withdrawn_and_replaced | debt.uncited_premise_ids",
            "withdrawn_and_replaced | debt.uncited_premises",
            "withdrawn_and_replaced | debt.unconfirmed_step_ids",
            "withdrawn_and_replaced | debt.unconfirmed_steps",
            "withdrawn_and_replaced | next",
            "withdrawn_and_replaced | unconfirmed_reasoning gap:8692b7d4a429b64f",
        ],
    ),
    (
        "a claim more than 64 steps above its ground always reads unknown here, whatever was asked first (the owner's \
         word of 2026-12-24), and there it holds when a claim nearer \
         the ground was read before it",
        &[
            "a_chain_past_the_depth | debt.shown_not_proven",
            "a_chain_past_the_depth | next",
            "a_chain_past_the_depth | unconfirmed_reasoning gap:8692b7d4a429b64f",
        ],
    ),
    (
        "the owner's rule of 64 steps again: there a requirement's own reading takes one level of the 64, so the closure report counts \
         one fewer delivered along the chain than the graph report, and here both read one bound",
        &["a_chain_past_the_depth | undelivered requirements"],
    ),
    (
        "a premise that says a formal statement models a claim of another field is counted apart, as \
         `reasoning_report` lists it, and is no premise that cites no source (the owner's word of 2027-01-02)",
        &[
            "bridges | debt.bridge_ids",
            "bridges | debt.bridges",
            "bridges | debt.bridges_mean",
            "bridges | debt.uncited_premise_ids",
            "bridges | debt.uncited_premises",
            "bridges | next",
            "bridges | unconfirmed_reasoning gap:8692b7d4a429b64f",
            "kinds_as_premises | debt.bridge_ids",
            "kinds_as_premises | debt.bridges",
            "kinds_as_premises | debt.bridges_mean",
            "kinds_as_premises | debt.uncited_premise_ids",
            "kinds_as_premises | debt.uncited_premises",
            "kinds_as_premises | next",
            "kinds_as_premises | unconfirmed_reasoning gap:8692b7d4a429b64f",
            "kinds_on_constraints | debt.bridge_ids",
            "kinds_on_constraints | debt.bridges",
            "kinds_on_constraints | debt.bridges_mean",
            "kinds_on_constraints | debt.uncited_premise_ids",
            "kinds_on_constraints | debt.uncited_premises",
            "kinds_on_constraints | next",
            "kinds_on_constraints | unconfirmed_reasoning gap:8692b7d4a429b64f",
            "kinds_taken_as_given | debt.bridge_ids",
            "kinds_taken_as_given | debt.bridges",
            "kinds_taken_as_given | debt.bridges_mean",
            "kinds_taken_as_given | debt.stated_foundations",
            "kinds_taken_as_given | unconfirmed_reasoning gap:8692b7d4a429b64f",
        ],
    ),
];

/// The gaps whose findings are compared.
const SOURCES: [&str; 3] = [
    "conclusion_does_not_follow",
    "reasoning_not_as_stated",
    "unconfirmed_reasoning",
];

/// What the design answers to this tool.
fn answer<'a>(captured: &'a Json, tool: &str) -> &'a Json {
    let answers = captured["answers"].as_array().unwrap();
    let mut of = answers.iter().filter(|a| a["tool"] == tool);
    let one = of.next().unwrap_or_else(|| panic!("no answer of {tool}"));
    assert!(of.next().is_none(), "one answer of {tool}");
    &one["says"]
}

/// A finding as `detect_gaps` serves it: a list of ids cut at eight, with how many there are.
fn served(finding: Finding) -> Json {
    let list = crate::size::cut_to_size(vec![finding], usize::MAX, "");
    serde_json::to_value(&list.items[0]).unwrap()
}

#[test]
fn a_whole_design_owes_what_reflow2_said_it_did() {
    let mut given: BTreeMap<&str, usize> = GIVEN.iter().map(|(part, _)| (*part, 0)).collect();
    let (mut out, mut differing) = (Vec::new(), BTreeSet::new());
    for captured in captured() {
        let name = captured["name"].as_str().unwrap();
        let design = design(&captured["export"]).0;
        let withdrawn_by = kinds::common::definitions::withdrawn_definition();
        let kept = StandInKept::over(&design).with_withdrawn_by(withdrawn_by);
        let outside = TheDesign::of(&design, Some(&kept));
        let r = Reasoning::of(&design, Some(&kept), &outside).unwrap();
        let mut compare = |part: &str, ours: &Json, theirs: &Json| {
            let mut differ = Vec::new();
            apart(ours, &in_our_words(theirs), part, &mut differ);
            if !differ.is_empty() {
                differing.insert(format!("{name} | {part}"));
            }
            out.extend(differ.iter().map(|d| format!("{name} | {d}")));
        };

        // The debt, and what `next` says of it.
        let status = answer(&captured, "loop_status");
        let debt = r.debt().unwrap();
        let theirs = status.get("reasoning").cloned().unwrap_or(Json::Null);
        *given.get_mut("debt").unwrap() += usize::from(!theirs.is_null());
        let ours = serde_json::to_value(debt).unwrap();
        assert_eq!(ours.is_null(), theirs.is_null(), "{name}");
        let fields = |of: &Json| -> Vec<String> {
            let held = of.as_object().into_iter().flatten();
            held.map(|(field, _)| field.clone()).collect()
        };
        for field in fields(&ours)
            .into_iter()
            .chain(fields(&theirs))
            .collect::<BTreeSet<_>>()
        {
            compare(&format!("debt.{field}"), &ours[&field], &theirs[&field]);
        }
        let of_the_reasoning = [
            "THE REASONING OWES",
            "THE REASONING IS NOT AS STATED",
            "WHAT HAS LOST ITS REASON NOW",
            "WHAT AWAITS THE OWNER'S WORD",
        ];
        let theirs = status["next"].as_array().unwrap().iter();
        let theirs = theirs.filter(|line| {
            let line = line.as_str().unwrap();
            of_the_reasoning.iter().any(|says| line.starts_with(says))
        });
        let theirs: Vec<&Json> = theirs.collect();
        *given.get_mut("next").unwrap() += theirs.len();
        let ours = debt.map(|d| d.next()).unwrap_or_default();
        compare("next", &json!(ours), &json!(theirs));

        // The findings, by id: what only one side has reads as nothing on the other.
        let mut ours = r.reasoning_not_as_stated().unwrap();
        ours.extend(r.conclusion_does_not_follow().unwrap());
        ours.extend(r.unconfirmed_reasoning().unwrap());
        let of = |items: Vec<Json>| -> BTreeMap<String, Json> {
            let held = items.len();
            let by_id: BTreeMap<String, Json> = items
                .into_iter()
                .map(|i| (i["id"].as_str().unwrap().to_string(), i))
                .collect();
            assert_eq!(by_id.len(), held, "{name}: each has an id of its own");
            by_id
        };
        let ours = of(ours.into_iter().map(served).collect());
        let gaps = answer(&captured, "detect_gaps");
        assert_eq!(
            gaps["count"],
            gaps["items"].as_array().unwrap().len(),
            "{name}"
        );
        let theirs = gaps["items"].as_array().unwrap().iter();
        let theirs = theirs.filter(|i| SOURCES.contains(&i["gap_source"].as_str().unwrap()));
        let theirs = of(theirs.cloned().collect());
        for one in theirs.values() {
            *given.get_mut(one["gap_source"].as_str().unwrap()).unwrap() += 1;
        }
        for id in ours.keys().chain(theirs.keys()).collect::<BTreeSet<_>>() {
            let source = ours.get(id).or(theirs.get(id)).unwrap()["gap_source"].clone();
            let part = format!("{} {id}", source.as_str().unwrap());
            let none = Json::Null;
            compare(
                &part,
                ours.get(id).unwrap_or(&none),
                theirs.get(id).unwrap_or(&none),
            );
        }

        // The defects: the single points whole, and the contradictions the reasoning leaves.
        let defects = answer(&captured, "detect_defects");
        let theirs = |category: &str| -> Vec<Json> {
            let all = defects["defects"].as_array().unwrap().iter();
            let all = all.filter(|d| d["category"] == category);
            all.cloned().collect()
        };
        let shared = Shared::new();
        let reading = Reading {
            view: &design,
            views: &kept,
            shared: &shared,
        };
        let left = Contradiction.run(&reading).unwrap().into_iter();
        let left = left.filter(|d| {
            let (from, to) = (&d.affected_ids[0], &d.affected_ids[1]);
            let links = design_links(&design, from, to);
            let argued = links
                .iter()
                .any(|l| text(&l.properties, "evidence").is_some_and(|e| !e.trim().is_empty()));
            from == to || !r.is_no_defect(from, to, argued).unwrap()
        });
        // By their words: two that object to each other share an id.
        let left: BTreeSet<String> = left.map(|d| d.message).collect();
        let contradictions = theirs("contradiction");
        *given.get_mut("contradiction").unwrap() += contradictions.len();
        let said = contradictions
            .iter()
            .map(|d| d["message"].as_str().unwrap());
        let theirs_left: BTreeSet<String> = said.map(str::to_string).collect();
        assert_eq!(theirs_left.len(), contradictions.len(), "{name}");
        for says in left.symmetric_difference(&theirs_left) {
            let (here, there) = (left.contains(says), theirs_left.contains(says));
            compare(
                &format!("contradiction {says}"),
                &json!(here),
                &json!(there),
            );
        }
        let points = of(theirs("single_point_of_failure"));
        *given.get_mut("single_point_of_failure").unwrap() += points.len();
        let ours = r.single_points().unwrap();
        let ours = of(ours
            .iter()
            .map(|d| serde_json::to_value(d).unwrap())
            .collect());
        for id in ours.keys().chain(points.keys()).collect::<BTreeSet<_>>() {
            let none = Json::Null;
            compare(
                &format!("single_point_of_failure {id}"),
                ours.get(id).unwrap_or(&none),
                points.get(id).unwrap_or(&none),
            );
        }

        // How many requirements are delivered (`graph_report`), and of those one phase sweeps the first that is not
        // (`closure_report`).
        let (mut delivered, mut closed, mut first_open) = (0, 0, Json::Null);
        let needs = design.records_of_type(record::REQUIREMENT).unwrap();
        let mut needs: Vec<graph::Record> = needs.map(Result::unwrap).collect();
        needs.sort_by(|a, b| a.id.cmp(&b.id));
        for need in needs {
            if r.counts_nowhere(&need.id).unwrap() {
                continue;
            }
            let inferred = text(&need.properties, "provenance") == Some("inferred");
            if r.delivered(&need.id).unwrap().is_some() && !inferred {
                delivered += 1;
                closed += 1;
            } else if first_open.is_null() {
                first_open = json!(need.id);
            }
        }
        let theirs = &answer(&captured, "graph_report")["delivery"];
        let theirs = theirs.get("delivered").cloned().unwrap_or(json!(0));
        *given.get_mut("delivered requirements").unwrap() += theirs.as_u64().unwrap() as usize;
        compare("delivered requirements", &json!(delivered), &theirs);
        let legs = answer(&captured, "closure_report")["legs"]
            .as_array()
            .unwrap();
        let leg = legs.iter().find(|l| l["leg"] == "traceability").unwrap();
        *given.get_mut("undelivered requirements").unwrap() +=
            leg["swept"].as_u64().unwrap() as usize - leg["closed"].as_u64().unwrap() as usize;
        let theirs = json!([leg["closed"], leg["worst"]["id"]]);
        compare(
            "undelivered requirements",
            &json!([closed, first_open]),
            &theirs,
        );
    }
    assert_eq!(
        given,
        BTreeMap::from(GIVEN),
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

fn design_links(design: &dyn graph::Reader, from: &str, to: &str) -> Vec<graph::Link> {
    let links = design
        .links_out(from, Some(schema::names::link::CONTRADICTS))
        .unwrap();
    links.map(Result::unwrap).filter(|l| l.to == to).collect()
}
