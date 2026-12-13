//! The gap checks brought over so far find what reflow2 0.105.0 finds, with the same ids and words.
//!
//! `captured/findings_phase_coverage.json` holds, for ten designs made for the purpose, each design as reflow2
//! 0.105.0 exported it and its `detect_gaps` reply with room for everything, captured from its program on 2026-12-12
//! with the design in memory (one schema stamp is kept for all ten). Each design is imported here, the gap checks
//! run on it, the acknowledged findings set apart, and the open ones cut to the same size; reflow2's reply, kept to
//! the names the checks here can raise, must equal it row for row. Each later part of build 5 adds its checks and its
//! designs: `captured/findings_unsatisfied_to_unit_sweep.json` holds part 3's twenty-eight, captured the same way on
//! 2026-12-12.

use std::time::Duration;

use exchange::{ExportDocument, ImportOptions};
use graph::WriterFacts;
use serde_json::Value;
use tools::assemble::{Assembled, key_spaces, put_together};
use tools::on_checks::{findings, names_raised};

const PHASE_COVERAGE: &str = include_str!("captured/findings_phase_coverage.json");
const UNSATISFIED_TO_UNIT_SWEEP: &str =
    include_str!("captured/findings_unsatisfied_to_unit_sweep.json");

/// reflow2's words that flo2-core says otherwise in a finding, each a named difference (interface 10, section 8),
/// applied to reflow2's rows before they are compared.
const SAID_OTHERWISE: &[(&str, &str)] = &[
    (
        "One `allocate` call (this capability -> its component)",
        "One `draw_edges` item `allocate` (this capability -> its component)",
    ),
    // `propose_allocation` and `evaluate_allocation` are not kept: the sentence about them is left out.
    (
        " `propose_allocation` mechanises the PERFORMANCE answer only, and clusters capability-to-capability \
         `DEPENDS_ON`, which most designs have never declared — check it has edges to work with before trusting \
         it, and `evaluate_allocation` reports `modularity: null` when it has nothing to run on.",
        "",
    ),
    // `complies_with`, `violates_rule` and `constrains` are run here as `draw_edges` items.
    (
        "Say which element complies (complies_with, carrying the evidence when it was demonstrated), or flag what \
         does not (violates_rule).",
        "Say which element complies (a `draw_edges` item `complies_with`, carrying the evidence when it was \
         demonstrated), or flag what does not (a `draw_edges` item `violates_rule`).",
    ),
    (
        "For each, either complies_with the standard",
        "For each, either a `draw_edges` item `complies_with` to the standard",
    ),
    (
        "or violates_rule saying what format",
        "or a `draw_edges` item `violates_rule` saying what format",
    ),
    (
        "constrains with `unit` for a contribution",
        "a `draw_edges` item `constrains` with `unit` for a contribution",
    ),
    // `add_environment_rule` is not kept: a standard is recorded with `create_node`.
    (
        "Record it with add_environment_rule (rule_type `standard`, with `authority`, `reference` and `checker`) \
         and say the Project complies_with it.",
        "Record it with create_node with type `EnvironmentRule` (rule_type `standard`, with `authority`, \
         `reference` and `checker`) and say the Project complies with it (a `draw_edges` item `complies_with`).",
    ),
    // `set_violation_status` is not kept: a violation is triaged by drawing its link again (the owner's word of
    // 2026-12-12).
    (
        "Triage it with set_violation_status: `confirmed`",
        "Triage it by drawing the link again with create_edge, its `status` set and its other properties sent \
         again: `confirmed`",
    ),
];

/// The names whose rows reflow2's `detect_gaps` marks `parks: true`, a ruling that parks being the way to say their
/// state is deliberate (`heal::PARKING_READERS`, read by `lift_parks_route`). The mark is the tool's, not a check's:
/// it is checked here and taken off, and is carried with `detect_gaps`.
const PARKS_MARKED: &[&str] = &[
    "decision_overtaken_by_promotion",
    "defect_overtaken_by_change",
    "fix_without_recorded_cause",
    "open_breach",
    "orphan_node",
    "prohibition_in_prose",
    "settled_decision_named_open",
    "unallocated_component",
    "unlinked_intent",
    "unreviewed_ideas",
    "unsatisfied_requirement",
];

fn as_flo2_core_says(mut row: Value) -> Value {
    let name = row["gap_source"].as_str().unwrap().to_string();
    let marked = row
        .as_object_mut()
        .unwrap()
        .remove("parks")
        .is_some_and(|v| v == Value::Bool(true));
    assert_eq!(
        marked,
        PARKS_MARKED.contains(&name.as_str()),
        "{name}: parks"
    );
    for field in ["title", "description", "evidence"] {
        if let Some(text) = row[field].as_str() {
            let mut text = text.to_string();
            for (theirs, ours) in SAID_OTHERWISE {
                text = text.replace(theirs, ours);
            }
            row[field] = Value::from(text);
        }
    }
    row
}

fn imported(stamp: &Value, export: &Value) -> Assembled {
    let mut doc = export.clone();
    doc["stamp"] = stamp.clone();
    let doc: ExportDocument = serde_json::from_value(doc).unwrap();
    let store = store::Store::open(
        &store::Place::Memory,
        &key_spaces(),
        store::OpenMode::MakeNew,
    )
    .unwrap();
    let open = put_together(
        &store::Place::Memory,
        store,
        Some(("5555555555555555".into(), "findings".into())),
    )
    .unwrap();
    exchange::import(
        open.design(),
        &doc,
        ImportOptions::default(),
        &tools::on_exchange::settling(),
        WriterFacts::nobody("findings"),
        Duration::from_secs(10),
    )
    .unwrap();
    open
}

fn compare(captured: &str) -> usize {
    let captured: Value = serde_json::from_str(captured).unwrap();
    let raised: Vec<&str> = names_raised().iter().map(|n| n.as_str()).collect();
    let mut compared = 0;
    for d in captured["designs"].as_array().unwrap() {
        let name = d["design"].as_str().unwrap();
        let open = imported(&captured["stamp"], &d["export"]);
        let view = open.design().view();
        let found = findings(&view, open.views()).unwrap();
        assert!(found.not_computed.is_empty(), "{name}");
        let ours = checks::cut_to_size(found.open, 10_000_000, checks::size::NARROW_WITH_SCOPE);
        let ours: Vec<Value> = ours
            .items
            .iter()
            .map(|r| serde_json::to_value(r).unwrap())
            .collect();
        let theirs: Vec<Value> = d["detect_gaps"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|i| raised.contains(&i["gap_source"].as_str().unwrap()))
            .cloned()
            .map(as_flo2_core_says)
            .collect();
        for (i, (o, t)) in ours.iter().zip(&theirs).enumerate() {
            for field in [
                "gap_source",
                "id",
                "affected_ids",
                "title",
                "description",
                "evidence",
            ] {
                assert_eq!(o[field], t[field], "{name}, row {i}: {field}");
            }
        }
        assert_eq!(ours, theirs, "{name}");
        compared += theirs.len();
    }
    compared
}

#[test]
fn the_phase_coverage_check_finds_what_reflow2_finds() {
    // Ten designs: empty, structure only, concept only, built without conventions, every phase, a flow as the
    // structure, two lines of reasoning (by their steps, and by a project's domain), a reasoning domain beside a
    // capability, and a finding acknowledged in reflow2.
    // Every check brought over so far is compared on them: 36 of reflow2's rows carry a name raised here.
    assert_eq!(compare(PHASE_COVERAGE), 36);
}

#[test]
fn the_checks_from_unsatisfied_requirements_to_the_unit_sweep_find_what_reflow2_finds() {
    // Twenty-eight designs, a few for each of the thirteen checks, made to reach each of their branches: what is
    // left alone (met, dropped, parked, concluded, withdrawn, deferred, a statement of reasoning, a mirror), what
    // a check waits for before it asks, and each wording of each finding.
    assert_eq!(compare(UNSATISFIED_TO_UNIT_SWEEP), 154);
}
