//! What `tools` asks of `checks` beside a run: a region of the findings, the checks needing attention, the sentence on
//! the reader's words, a change carried on from another design, and how a line of reasoning reads. Each is asked here of a design held in memory.

#[path = "shared/no_plans.rs"]
mod no_plans;

use no_plans::NoPlans;
use std::collections::BTreeMap;

use checks::reports::gaps::{holds, in_scope, region};
use checks::reports::loop_status::{
    attention_ids, lens_field, lens_line, loop_status_for, needing_attention, reader_lens,
};
use checks::reports::propagate::{
    change_seeds, propagate_arriving, propagate_from, stale_edge_evidence,
};
use checks::reports::questions::open_questions_for;
use checks::reports::reasoning::{Readings, says_both_intent_and_delivery};
use checks::reports::reasoning_report::{Asked, reasoning_report};
use checks::reports::repair::repair_report;
use checks::{FindingName, Until, is_a_statement, run_checks, takes_part_in_reasoning};
use graph::stand_in::StandInReader;
use graph::{Properties, Reader, props};
use kinds::common::definitions::network_definition;
use schema::names::{link, record};
use views::stand_in::StandInKept;

fn named(design: StandInReader, record_type: &str, id: &str, says: Properties) -> StandInReader {
    let mut properties = props! {"name" => id};
    properties.extend(says);
    design.with_record(record_type, id, properties)
}

fn joined(design: StandInReader, link_type: &str, from: &str, to: &str) -> StandInReader {
    design.with_link(link_type, from, to, Properties::new())
}

fn kept_of(design: &StandInReader) -> StandInKept<'_> {
    StandInKept::over(design).with_network(network_definition())
}

/// Two requirements nothing satisfies: the region of one holds the finding of it alone, and the other is counted
/// outside.
#[test]
fn a_region_holds_the_findings_of_its_own_records() {
    let design = named(
        StandInReader::new(),
        record::REQUIREMENT,
        "req:a",
        props! {},
    );
    let design = named(design, record::REQUIREMENT, "req:b", props! {});
    // The check applies once there is a function that might satisfy one.
    let design = named(design, record::CAPABILITY, "cap:c", props! {});
    assert!(holds(&design, "req:a").unwrap());
    assert!(!holds(&design, "req:nowhere").unwrap());

    let kept = kept_of(&design);
    let picked: Vec<_> = checks::gaps::ALL
        .iter()
        .copied()
        .filter(|c| c.raises() == [FindingName::UnsatisfiedRequirement])
        .collect();
    let open = run_checks(&design, &kept, &picked, Until::none(), "detect_gaps")
        .unwrap()
        .findings;
    assert_eq!(open.len(), 2, "{open:?}");
    let around = region(&design, "req:a", 1).unwrap();
    assert!(around.contains("req:a") && !around.contains("req:b"));
    let scoped = in_scope(open, "req:a", 1, &around, 60_000);
    assert_eq!((scoped.in_scope, scoped.out_of_scope), (1, 1));
    assert_eq!(scoped.items.len(), 1);
}

/// A check that passes needs none, and one that fails does; both askers name the same.
/// Five parts and none says what kind it is. An answer about one of them to some other question leaves the question whole; a
/// decision that says how such a part is recorded, and the answer to this very question, take that part out of it.
#[test]
fn an_answer_to_another_question_about_a_part_does_not_say_how_such_parts_are_recorded() {
    let parts = ["cmp:a", "cmp:b", "cmp:c", "cmp:d", "cmp:e"];
    let governed_by = |decision: &str| {
        let design = parts.iter().fold(StandInReader::new(), |d, id| {
            named(d, record::COMPONENT, id, props! {})
        });
        let accepted = props! {"decision" => "It is fine.", "status" => "accepted"};
        let design = named(design, record::DECISION, decision, accepted);
        joined(design, link::GOVERNED_BY, "cmp:a", decision)
    };
    let asked = |design: &StandInReader| -> Option<(String, Vec<String>)> {
        let kept = kept_of(design);
        let picked: Vec<_> = checks::gaps::ALL
            .iter()
            .copied()
            .filter(|c| c.name() == "encoding_undecided")
            .collect();
        let run = run_checks(design, &kept, &picked, Until::none(), "detect_gaps").unwrap();
        let mut found = run.findings.into_iter();
        let one = found.next().map(|f| (f.id, f.affected_ids));
        assert!(found.next().is_none());
        one
    };
    let (this, about) = asked(&governed_by("decision:ack:0000000000000000")).expect("asked");
    assert_eq!(about, parts);
    assert!(asked(&governed_by("dec:how-parts-are-recorded")).is_none());
    let its_answer = this.replace("gap:", "decision:ack:");
    assert!(asked(&governed_by(&its_answer)).is_none());
}

#[test]
fn the_checks_that_need_attention_are_the_ones_not_passing() {
    let design = named(
        StandInReader::new(),
        record::VERIFICATION,
        "ver:good",
        props! {"status" => "passing"},
    );
    let design = named(
        design,
        record::VERIFICATION,
        "ver:bad",
        props! {"status" => "failing"},
    );
    let kept = kept_of(&design);
    let status = loop_status_for(&design, &kept, None, Until::none(), &NoPlans).unwrap();
    assert_eq!(attention_ids(&status), ["ver:bad"]);
    assert_eq!(needing_attention(&status.verifications), ["ver:bad"]);
}

/// The sentence names the people the design records, and the field of `loop_status` carries it whole.
#[test]
fn the_sentence_on_the_readers_words_names_who_is_on_record() {
    let design = named(
        StandInReader::new(),
        record::CONTRIBUTOR,
        "who:farmer",
        props! {"kind" => "human", "name" => "A farmer", "description" => "Keeps sheep."},
    );
    let lens = reader_lens(&design).unwrap();
    let line = lens_line(&lens);
    assert!(line.contains("who:farmer (A farmer)"), "{line}");
    let field = lens_field(&lens);
    assert!(field.ends_with(&line) && field.len() > line.len());
}

/// A statement says its kind, or that it is taken as given; a blank kind says nothing.
#[test]
fn a_statement_of_a_line_of_reasoning_says_so_itself() {
    assert!(is_a_statement(&props! {"statement_kind" => "axiom"}));
    assert!(is_a_statement(&props! {"taken_as_given" => "Euclid's"}));
    assert!(!is_a_statement(&props! {"statement_kind" => " "}));
    assert!(!is_a_statement(&props! {"statement" => "It holds."}));
}

/// The records a change CHANGED are where its spread begins, and the summary counts what the walk reached.
#[test]
fn a_recorded_change_spreads_from_what_it_changed() {
    let design = named(
        StandInReader::new(),
        record::REQUIREMENT,
        "req:a",
        props! {},
    );
    let design = named(design, record::CAPABILITY, "cap:a", props! {});
    let design = named(design, record::CHANGE_EVENT, "chg:a", props! {});
    let design = joined(design, link::SATISFIES, "cap:a", "req:a");
    let design = joined(design, link::CHANGED, "chg:a", "req:a");
    assert_eq!(change_seeds(&design, "chg:none").unwrap(), None);
    let seeds = change_seeds(&design, "chg:a").unwrap().unwrap();
    assert_eq!(seeds, ["req:a"]);

    let radius = propagate_from(&design, &kept_of(&design), "here", &seeds, 3).unwrap();
    let summary = radius.summarize();
    assert_eq!(summary.seeds, seeds);
    assert_eq!(summary.total_impacted, radius.impacted.len());
    let mut by_distance: BTreeMap<usize, usize> = BTreeMap::new();
    for reached in &radius.impacted {
        *by_distance.entry(reached.distance).or_default() += 1;
    }
    let counted = summary
        .counts_by_distance
        .iter()
        .map(|b| (b.distance, b.count));
    assert_eq!(counted.collect::<BTreeMap<_, _>>(), by_distance);
    assert!(summary.direct_ring.iter().any(|n| n.node_id == "cap:a"));
}

/// A change in a design this one uses comes in at the interface it reached, and a change in one it does not name does
/// not come in.
#[test]
fn a_change_in_another_design_comes_in_at_the_interface_it_reached() {
    let pin = props! {
        "resource_type" => "design-dependency",
        "dependency_graph_id" => "mains",
        "member_relation" => "uses",
        "relation_interfaces" => "if:power, if:gas"
    };
    let design = named(StandInReader::new(), record::RESOURCE, "dep:mains", pin);
    let design = named(design, record::INTERFACE, "if:power", props! {});
    let kept = kept_of(&design);
    let ask = |from: &str, reached: &str| {
        propagate_arriving(&design, &kept, "here", from, &[reached.to_string()], 3).unwrap()
    };
    let arriving = ask("mains", "if:power").unwrap();
    assert_eq!(arriving.arrivals.len(), 1);
    assert_eq!(arriving.arrivals[0].seeds, ["if:power"]);
    assert_eq!(arriving.arrivals[0].direction, "across");
    assert_eq!(arriving.radius.seeds, ["if:power"]);
    assert!(ask("mains", "if:water").is_none());
    assert!(ask("gas", "if:power").is_none());
}

/// A link's note is stale when it uses a word its record said once and says no longer; with no earlier state kept there
/// is nothing to tell it by, and the report says so.
#[test]
fn a_note_that_outlived_its_record_is_named_once_an_earlier_state_is_kept() {
    let before = || {
        let design = named(
            StandInReader::new(),
            record::REQUIREMENT,
            "req:a",
            props! {"statement" => "Heated by electricity."},
        );
        let design = named(design, record::CAPABILITY, "cap:a", props! {});
        design.with_link(
            link::SATISFIES,
            "cap:a",
            "req:a",
            props! {"note" => "The paraffin burner does it."},
        )
    };
    let silent = stale_edge_evidence(&before(), "req:a").unwrap();
    assert!(silent.no_prior_state && silent.findings.is_empty());

    let state = r#"{"name":"req:a","statement":"Heated by paraffin."}"#;
    let kept = named(
        before(),
        record::SNAPSHOT,
        "snap:one:req:a",
        props! {"target_id" => "req:a", "state" => state},
    );
    let kept = joined(kept, link::HAS_SNAPSHOT, "req:a", "snap:one:req:a");
    let told = stale_edge_evidence(&kept, "req:a").unwrap();
    assert_eq!(told.edges_with_prose, 1);
    assert_eq!(told.findings.len(), 1, "{told:?}");
    assert_eq!(told.findings[0].other_id, "cap:a");
    assert_eq!(told.findings[0].absent_terms, ["paraffin"]);
}

/// Every question that waits, or those put to one person.
#[test]
fn the_open_questions_are_all_of_them_or_one_persons() {
    let asked = |to: &str| props! {"status" => "asked", "question" => "Which?", "asked_of" => to};
    let design = named(
        StandInReader::new(),
        record::QUESTION,
        "q:a",
        asked("who:a"),
    );
    let design = named(design, record::QUESTION, "q:b", asked("who:b"));
    let kept = kept_of(&design);
    let ids = |of: Option<&str>| -> Vec<String> {
        let open = open_questions_for(&design, &kept, of).unwrap();
        open.into_iter().map(|q| q.question_id).collect()
    };
    assert_eq!(ids(None), ["q:a", "q:b"]);
    assert_eq!(ids(Some("who:b")), ["q:b"]);
}

/// A repair whose author says it contained a symptom stands until the cause is corrected.
#[test]
fn a_repair_that_contained_a_symptom_is_listed_as_standing() {
    let says = |repair: &str| props! {"change_type" => "defect_fix", "repair" => repair, "stands_in_for" => "a new roof"};
    let design = named(
        StandInReader::new(),
        record::CHANGE_EVENT,
        "chg:tarpaulin",
        says("contained_symptom"),
    );
    let design = named(
        design,
        record::CHANGE_EVENT,
        "chg:gutter",
        says("corrected_cause"),
    );
    let report = repair_report(&design, &kept_of(&design)).unwrap();
    assert_eq!((report.repairs, report.corrected_cause), (2, 1));
    assert_eq!((report.contained_symptom, report.unstated), (1, 0));
    assert_eq!(report.standing.len(), 1);
    assert_eq!(report.standing[0].change_event_id, "chg:tarpaulin");
    assert_eq!(report.standing[0].stands_in_for, "a new roof");
}

/// One step, from what is taken as given to what it shows: the claim, the step, a record and a link that is argued for
/// each read, the whole read back, and what a change to the ground breaks.
#[test]
fn a_line_of_reasoning_reads_from_every_side_it_is_asked() {
    let ground = props! {"statement_kind" => "axiom", "taken_as_given" => true};
    let design = named(
        StandInReader::new(),
        record::REQUIREMENT,
        "req:rock",
        ground,
    );
    let design = named(design, record::REQUIREMENT, "req:wall", props! {});
    let design = named(design, record::CAPABILITY, "cap:dam", props! {});
    let design = named(
        design,
        record::INFERENCE,
        "inf:wall",
        props! {"rule" => "all"},
    );
    let design = joined(design, link::PREMISE_OF, "req:rock", "inf:wall");
    let design = joined(design, link::CONCLUDES, "inf:wall", "req:wall");
    let argued = props! {"argued_by" => "req:wall"};
    let design = design.with_link(link::SATISFIES, "cap:dam", "req:wall", argued);

    assert!(takes_part_in_reasoning(&design, "req:rock").unwrap());
    assert!(takes_part_in_reasoning(&design, "req:wall").unwrap());
    assert!(!takes_part_in_reasoning(&design, "cap:dam").unwrap());
    let held = |record_type: &str, id: &str| design.record(record_type, id).unwrap().unwrap();
    let wall = held(record::REQUIREMENT, "req:wall");
    assert!(says_both_intent_and_delivery(&wall));
    let rock = held(record::REQUIREMENT, "req:rock");
    assert!(!says_both_intent_and_delivery(&rock));

    let kept = kept_of(&design);
    let readings = Readings::of(&design, Some(&kept)).unwrap();
    assert!(!readings.of_a_claim("req:wall").unwrap().is_empty());
    let said = |of: serde_json::Result<serde_json::Value>| of.unwrap().to_string();
    let step = readings.of_a_step("inf:wall").unwrap().unwrap();
    assert!(said(serde_json::to_value(&step)).contains("req:rock"));
    assert!(readings.of_a_step("inf:none").unwrap().is_none());
    // The step's own record says what the step reads.
    let of_the_record = readings.of_a_record(&held(record::INFERENCE, "inf:wall"));
    assert!(said(serde_json::to_value(of_the_record.unwrap())).contains("req:rock"));
    let link = design.link(link::SATISFIES, "cap:dam", "req:wall").unwrap();
    let of_the_link = readings.of_a_link(&link.unwrap()).unwrap().unwrap();
    assert!(said(serde_json::to_value(&of_the_link)).contains("req:wall"));
    let plain = design
        .link(link::CONCLUDES, "inf:wall", "req:wall")
        .unwrap();
    assert!(readings.of_a_link(&plain.unwrap()).unwrap().is_none());

    let whole = |claim: &'static str| {
        let asked = Asked {
            claim: Some(claim),
            limit: None,
            offset: None,
        };
        reasoning_report(&design, &kept, asked).unwrap()
    };
    let report = said(serde_json::to_value(whole("req:wall").unwrap()));
    assert!(report.contains("req:rock"), "{report}");
    assert!(whole("req:none").is_none());

    let seeds = ["req:rock".to_string()];
    let radius = propagate_from(&design, &kept, "here", &seeds, 3).unwrap();
    let broken: Vec<&str> = radius.reasoning.steps_and_conclusions().collect();
    assert_eq!(broken, ["inf:wall", "req:wall"]);
}
